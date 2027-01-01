importScripts('offline-data.js');
const CACHE = 'ume-v8';
const SHELL = /(\/|\.html|\.css|\.js|\.webmanifest|\.svg|\/icon-\d+\.png|\.menu\.pack)$/;
const PRECACHE = ['./', './index.html', './ui.css', './motion.css', './manifest.webmanifest', './icon.svg'];
self.addEventListener('install', (e) => {
  e.waitUntil((async () => {
    const cache = await caches.open(CACHE).catch(() => null);
    if (cache) await cache.addAll(PRECACHE).catch(() => {});
    await self.skipWaiting();
  })());
});
self.addEventListener('activate', (e) => {
  e.waitUntil((async () => {
    for (const k of await caches.keys()) {
      if (/^ume-v\d+$/.test(k) && k !== CACHE) await caches.delete(k);
    }
    await self.clients.claim();
  })());
});
self.addEventListener('fetch', (e) => {
  const req = e.request;
  const url = new URL(req.url);
  if (req.method !== 'GET' || url.origin !== location.origin) return;
  if (self.umeOfflineData.isData(url.pathname)) {
    e.respondWith(self.umeOfflineData.serve(req, (p) => e.waitUntil(p)));
    return;
  }
  e.respondWith((async () => {
    const cache = await caches.open(CACHE).catch(() => null);
    if (!cache) return fetch(req);
    if (url.searchParams.has('v')) {
      const hit = await cache.match(req).catch(() => null);
      if (hit) return hit;
      const res = await fetch(req);
      if (res.ok) {
        const copy = res.clone();
        e.waitUntil((async () => {
          const old = (await cache.keys()).filter((k) => k.url !== req.url && new URL(k.url).pathname === url.pathname);
          await cache.put(req, copy);
          await Promise.all(old.map((k) => cache.delete(k)));
        })().catch(() => {}));
      }
      return res;
    }
    try {
      const res = await fetch(req);
      if (res.ok && SHELL.test(url.pathname)) e.waitUntil(cache.put(req, res.clone()).catch(() => {}));
      return res;
    } catch {
      const hit = await cache.match(req, { ignoreSearch: true });
      if (hit) return hit;
      throw new Error('offline');
    }
  })());
});
