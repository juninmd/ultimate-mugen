use crate::bundle::Files;
use crate::catalog::{detect, Catalog, FileRef, Item, TreeEntry};
use crate::client::{
    check_request, file_request, interpret_file, interpret_range, interpret_tree, is_transient,
    range_request, tree_request, MarketError, RateLimit, Request, Response, TreeOutcome,
};
use crate::ops::{InstallJob, Progress, PARALLEL_DOWNLOADS};
use crate::repo::RepoRef;
use crate::safety::url_allowed;
use crate::secret::Secret;
use crate::tokens::{Source, TOKENS_KEY};
use crate::zipdir::{from_directory, from_tail, tail_range, Step};
use futures_util::future::join_all;
use js_sys::{Function, Promise, Uint8Array};
use std::sync::atomic::{AtomicBool, Ordering};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Headers, RequestInit, RequestMode, Response as WebResponse, WorkerGlobalScope};

const ATTEMPTS: usize = 3;

fn js_err(e: JsValue) -> MarketError {
    MarketError::Network(
        e.as_string()
            .or_else(|| {
                js_sys::Reflect::get(&e, &"message".into())
                    .ok()
                    .and_then(|m| m.as_string())
            })
            .unwrap_or_else(|| "request failed".into()),
    )
}

async fn sleep_ms(ms: i32) {
    let promise = Promise::new(&mut |resolve: Function, _| {
        let global = js_sys::global();
        if let Some(w) = global.dyn_ref::<web_sys::Window>() {
            let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
        } else if let Some(w) = global.dyn_ref::<WorkerGlobalScope>() {
            let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
        } else {
            let _ = resolve.call0(&JsValue::NULL);
        }
    });
    let _ = JsFuture::from(promise).await;
}

fn fetch_promise(req: &web_sys::Request) -> Promise {
    let global = js_sys::global();
    if let Some(w) = global.dyn_ref::<web_sys::Window>() {
        w.fetch_with_request(req)
    } else if let Some(w) = global.dyn_ref::<WorkerGlobalScope>() {
        w.fetch_with_request(req)
    } else {
        Promise::reject(&JsValue::from_str("fetch is not available"))
    }
}

pub async fn get(req: &Request) -> Result<Response, MarketError> {
    check_request(req)?;
    let headers = Headers::new().map_err(js_err)?;
    for (name, value) in req.headers_for(&req.url) {
        headers.set(name, &value).map_err(js_err)?;
    }
    let init = RequestInit::new();
    init.set_method("GET");
    init.set_mode(RequestMode::Cors);
    init.set_headers(&headers);
    let request = web_sys::Request::new_with_str_and_init(&req.url, &init).map_err(js_err)?;
    let resp: WebResponse = JsFuture::from(fetch_promise(&request))
        .await
        .map_err(js_err)?
        .dyn_into()
        .map_err(|_| MarketError::Network("unexpected response".into()))?;
    if !url_allowed(&resp.url()) && !resp.url().is_empty() {
        return Err(MarketError::HostNotAllowed);
    }
    let status = resp.status();
    let h = resp.headers();
    let header = |n: &str| h.get(n).ok().flatten();
    let rate = match (
        header("x-ratelimit-remaining").and_then(|v| v.parse().ok()),
        header("x-ratelimit-reset").and_then(|v| v.parse().ok()),
    ) {
        (Some(remaining), Some(reset_epoch)) => Some(RateLimit {
            remaining,
            reset_epoch,
        }),
        _ => None,
    };
    let mut out = Response {
        status,
        etag: header("etag"),
        body: Vec::new(),
        rate,
        retry_after_secs: header("retry-after").and_then(|v| v.parse().ok()),
        location: None,
    };
    if status != 200 && status != 206 {
        return Ok(out);
    }
    if header("content-length")
        .and_then(|v| v.parse::<u64>().ok())
        .is_some_and(|n| n > req.max_bytes)
    {
        return Err(MarketError::TooLarge);
    }
    let buf = JsFuture::from(resp.array_buffer().map_err(js_err)?)
        .await
        .map_err(js_err)?;
    let bytes = Uint8Array::new(&buf);
    if bytes.length() as u64 > req.max_bytes {
        return Err(MarketError::TooLarge);
    }
    out.body = bytes.to_vec();
    Ok(out)
}

async fn get_retry(req: &Request, cancel: &AtomicBool) -> Result<Response, MarketError> {
    let mut last = MarketError::Cancelled;
    for attempt in 0..ATTEMPTS {
        if cancel.load(Ordering::Relaxed) {
            return Err(MarketError::Cancelled);
        }
        match get(req).await {
            Ok(r) if (500..600).contains(&r.status) => last = MarketError::Http(r.status),
            Ok(r) => return Ok(r),
            Err(e) if is_transient(&e) => last = e,
            Err(e) => return Err(e),
        }
        sleep_ms(300 * (attempt as i32 + 1)).await;
    }
    Err(last)
}

pub enum ListOutcome {
    NotModified,
    Fresh {
        catalog: Catalog,
        etag: Option<String>,
    },
}

pub async fn list_repo(
    repo: &RepoRef,
    etag: Option<&str>,
    token: Option<&Secret>,
) -> Result<ListOutcome, MarketError> {
    let resp = get_retry(&tree_request(repo, etag, token), &AtomicBool::new(false)).await?;
    match interpret_tree(&resp)? {
        TreeOutcome::NotModified => Ok(ListOutcome::NotModified),
        TreeOutcome::Fresh { tree, etag } => Ok(ListOutcome::Fresh {
            catalog: detect(&tree, &repo.subdir, &repo.name),
            etag,
        }),
    }
}

async fn download_one(
    src: &Source,
    f: &FileRef,
    cancel: &AtomicBool,
) -> Result<Vec<u8>, MarketError> {
    let limit = f.size.max(1).saturating_mul(2).max(1 << 20);
    let resp = get_retry(&file_request(src, &f.path, &f.sha, limit), cancel).await?;
    interpret_file(&resp, limit)
}

async fn fetch_range(
    src: &Source,
    f: &FileRef,
    start: u64,
    end: u64,
) -> Result<Vec<u8>, MarketError> {
    let resp = get_retry(
        &range_request(src, &f.path, &f.sha, start, end),
        &AtomicBool::new(false),
    )
    .await?;
    interpret_range(&resp, start, end)
}

pub async fn probe_zip(src: &Source, f: &FileRef) -> Result<Vec<TreeEntry>, MarketError> {
    let (start, end) =
        tail_range(f.size).ok_or_else(|| MarketError::Invalid("not a zip".into()))?;
    let tail = fetch_range(src, f, start, end).await?;
    match from_tail(&tail, start).map_err(MarketError::Invalid)? {
        Step::Done(entries) => Ok(entries),
        Step::Fetch { start, end, count } => {
            from_directory(&fetch_range(src, f, start, end).await?, count)
                .map_err(MarketError::Invalid)
        }
    }
}

pub async fn download_files(
    src: &Source,
    wanted: &[FileRef],
    cancel: &AtomicBool,
    on_file: &dyn Fn(u64),
) -> Result<Files, MarketError> {
    let mut out: Files = Vec::with_capacity(wanted.len());
    for chunk in wanted.chunks(PARALLEL_DOWNLOADS) {
        let results = join_all(chunk.iter().map(|f| download_one(src, f, cancel))).await;
        for (f, r) in chunk.iter().zip(results) {
            let data = r?;
            on_file(data.len() as u64);
            out.push((f.path.clone(), data));
        }
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(MarketError::Cancelled);
    }
    Ok(out)
}

pub async fn install_item(
    src: &Source,
    item: &Item,
    catalog: &Catalog,
    cancel: &AtomicBool,
    progress: &dyn Fn(Progress),
) -> Result<Files, MarketError> {
    let mut job = InstallJob::new(item, catalog)?;
    let (mut done_files, mut done_bytes, mut total_files, mut total_bytes) =
        (0usize, 0u64, 0usize, 0u64);
    while !job.is_done() {
        let wanted: Vec<FileRef> = job.pending().to_vec();
        total_files += wanted.len();
        total_bytes += wanted.iter().map(|f| f.size).sum::<u64>();
        let counters = std::cell::Cell::new((done_files, done_bytes));
        let (tf, tb) = (total_files, total_bytes);
        let downloaded = download_files(src, &wanted, cancel, &|n| {
            let (f, b) = counters.get();
            counters.set((f + 1, b + n));
            progress(Progress {
                done_files: f + 1,
                total_files: tf,
                done_bytes: b + n,
                total_bytes: tb,
            });
        })
        .await?;
        (done_files, done_bytes) = counters.get();
        job.accept(downloaded)?;
    }
    Ok(job.finish())
}

#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    fn ume_market_put(key: &str, data: &[u8]);
    fn ume_market_del(key: &str);
    fn ume_market_get(key: &str);
}

#[derive(Default)]
pub struct WebPersist {
    memory: crate::persist::MemPersist,
}

fn cached_in_memory(key: &str) -> bool {
    key == crate::persist::STATE_KEY
        || key == crate::persist::DIGESTS_KEY
        || key == TOKENS_KEY
        || key.starts_with("catalog/")
}

impl WebPersist {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn hydrate(&self, key: &str, data: &[u8]) {
        use crate::persist::Persist;
        if cached_in_memory(key) {
            let _ = self.memory.write(key, data);
        }
    }

    pub fn request_item(&self, key: &str) {
        ume_market_get(key);
    }
}

impl crate::persist::Persist for WebPersist {
    fn read(&self, key: &str) -> Option<Vec<u8>> {
        self.memory.read(key)
    }

    fn write(&self, key: &str, data: &[u8]) -> Result<(), String> {
        if cached_in_memory(key) {
            self.memory.write(key, data)?;
        }
        ume_market_put(key, data);
        Ok(())
    }

    fn delete(&self, key: &str) {
        self.memory.delete(key);
        ume_market_del(key);
    }
}

pub fn spawn(future: impl std::future::Future<Output = ()> + 'static) {
    wasm_bindgen_futures::spawn_local(future);
}
