use ggrs::{Message, NonBlockingSocket};
use js_sys::{Array, Function, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Peer;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Joining,
    Waiting,
    Connecting,
    Open,
    Closed,
    Error,
}

fn bridge() -> Option<JsValue> {
    Reflect::get(&js_sys::global(), &"ume_online".into())
        .ok()
        .filter(|v| v.is_object())
}

fn call(name: &str, args: &[JsValue]) -> Option<JsValue> {
    let api = bridge()?;
    let f = Reflect::get(&api, &name.into())
        .ok()?
        .dyn_into::<Function>()
        .ok()?;
    let list: Array = args.iter().collect();
    f.apply(&api, &list).ok()
}

fn text(name: &str) -> String {
    call(name, &[])
        .and_then(|v| v.as_string())
        .unwrap_or_default()
}

pub fn available() -> bool {
    call("available", &[])
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

pub fn host() -> String {
    text("host")
}

pub fn join(code: &str) -> bool {
    call("join", &[code.into()])
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

pub fn ask_code() -> String {
    text("ask")
}

pub fn link_room() -> String {
    text("linkRoom")
}

pub fn phase() -> Phase {
    match text("phase").as_str() {
        "joining" => Phase::Joining,
        "waiting" => Phase::Waiting,
        "connecting" => Phase::Connecting,
        "open" => Phase::Open,
        "closed" => Phase::Closed,
        "error" => Phase::Error,
        _ => Phase::Idle,
    }
}

pub fn role() -> usize {
    call("role", &[])
        .and_then(|v| v.as_f64())
        .map_or(0, |r| if r >= 1.0 { 1 } else { 0 })
}

pub fn code() -> String {
    text("code")
}

pub fn error() -> String {
    text("error")
}

pub fn post(note: &str) {
    call("post", &[note.into()]);
}

pub fn inbox() -> Vec<String> {
    call("inbox", &[])
        .map(|v| {
            Array::from(&v)
                .iter()
                .filter_map(|n| n.as_string())
                .collect()
        })
        .unwrap_or_default()
}

pub fn share() {
    call("share", &[]);
}

pub fn close() {
    call("close", &[]);
}

pub struct RtcSocket;

impl NonBlockingSocket<Peer> for RtcSocket {
    fn send_to(&mut self, msg: &Message, _: &Peer) {
        if let Ok(bytes) = bincode::serialize(msg) {
            call("send", &[Uint8Array::from(bytes.as_slice()).into()]);
        }
    }

    fn receive_all_messages(&mut self) -> Vec<(Peer, Message)> {
        let Some(list) = call("recv", &[]) else {
            return Vec::new();
        };
        Array::from(&list)
            .iter()
            .filter_map(|buf| decode(&Uint8Array::new(&buf).to_vec()))
            .map(|m| (Peer, m))
            .collect()
    }
}

fn decode(bytes: &[u8]) -> Option<Message> {
    use bincode::Options;
    bincode::DefaultOptions::new()
        .with_fixint_encoding()
        .allow_trailing_bytes()
        .with_limit(MAX_PACKET)
        .deserialize(bytes)
        .ok()
}

const MAX_PACKET: u64 = 64 * 1024;
