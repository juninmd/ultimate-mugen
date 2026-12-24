(() => {
  const DATA_CACHE = 'ume-data-v1';
  const DATA_BUDGET = 160 * 1024 * 1024;
  const BYTES = 'x-ume-bytes';
  const STORED = 'x-ume-stored';
  const DATA = /\/assets\/(chars\/sprites\/[^/]+\.pack|(stages|ui)\/.+\.png|arena3d\/[^/]+\.(glb|png))$/;

  const isData = (path) => DATA.test(path) && !path.endsWith('.menu.pack');

  const planEviction = (entries, incoming, budget = DATA_BUDGET) => {
    const sorted = [...entries].sort((a, b) => a.stored - b.stored);
    let total = sorted.reduce((sum, e) => sum + e.bytes, 0) + incoming;
    const out = [];
    for (const e of sorted) {
      if (total <= budget) break;
      out.push(e.key);
      total -= e.bytes;
    }
    return out;
  };

  const sameVersion = (cached, fresh) => {
    const tag = (r) => r.headers.get('etag') || r.headers.get('last-modified') || '';
    return !!cached && tag(cached) !== '' && tag(cached) === tag(fresh);
  };

  const store = async (cache, req, res) => {
    const body = await res.clone().blob();
    if (body.size > DATA_BUDGET / 4) return;
    const entries = await Promise.all((await cache.keys()).map(async (key) => {
      const hit = await cache.match(key);
      return { key, bytes: Number(hit && hit.headers.get(BYTES)) || 0, stored: Number(hit && hit.headers.get(STORED)) || 0 };
    }));
    await Promise.all(planEviction(entries.filter((e) => e.key.url !== req.url), body.size).map((key) => cache.delete(key)));
    const headers = new Headers(res.headers);
    headers.delete('content-encoding');
    headers.delete('content-length');
    headers.set(BYTES, String(body.size));
    headers.set(STORED, String(Date.now()));
    await cache.put(req, new Response(body, { status: res.status, statusText: res.statusText, headers }));
  };

  const serve = async (req, background = (p) => p) => {
    const cache = await caches.open(DATA_CACHE).catch(() => null);
    if (!cache) return fetch(req);
    let res;
    try {
      res = await fetch(req);
    } catch (err) {
      const hit = await cache.match(req, { ignoreSearch: true }).catch(() => null);
      if (hit) return hit;
      throw err;
    }
    if (res.status === 200) {
      const copy = res.clone();
      background((async () => {
        const cached = await cache.match(req, { ignoreSearch: true }).catch(() => null);
        if (!sameVersion(cached, copy)) await store(cache, req, copy);
      })().catch(() => {}));
    }
    return res;
  };

  const api = { DATA_CACHE, DATA_BUDGET, isData, planEviction, sameVersion, serve };
  if (typeof module !== 'undefined') module.exports = api;
  else self.umeOfflineData = api;
})();
