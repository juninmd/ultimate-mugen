(function () {
  const DB = 'ultimate-mugen-market';
  const STORE = 'kv';
  const LANES = 16;
  const SMALL = ['state.json', 'tokens.json', 'digests.json'];
  let wasm = null;
  let lanes = 0;
  const waiting = [];

  function open() {
    return new Promise((resolve, reject) => {
      const r = indexedDB.open(DB, 1);
      r.onupgradeneeded = () => r.result.createObjectStore(STORE);
      r.onsuccess = () => resolve(r.result);
      r.onerror = () => reject(r.error);
    });
  }

  function request(db, mode, run) {
    return new Promise((resolve, reject) => {
      const tx = db.transaction(STORE, mode);
      const rq = run(tx.objectStore(STORE));
      tx.oncomplete = () => resolve(rq ? rq.result : undefined);
      tx.onerror = () => reject(tx.error);
      tx.onabort = () => reject(tx.error);
    });
  }

  async function lane() {
    const db = await open().catch(() => null);
    while (waiting.length) {
      const key = waiting.shift();
      const value = db && await request(db, 'readonly', (s) => s.get(key)).catch(() => null);
      wasm.ume_market_deliver(key, value ?? new Uint8Array());
    }
    if (db) db.close();
    lanes--;
  }

  function pump() {
    for (let idle = Math.min(LANES - lanes, waiting.length); wasm && idle > 0; idle--) {
      lanes++;
      lane();
    }
  }

  window.ume_market_put = (key, data) => {
    const copy = new Uint8Array(data);
    open().then((db) => request(db, 'readwrite', (s) => s.put(copy, key)).finally(() => db.close())).catch(() => {});
  };

  window.ume_market_del = (key) => {
    open().then((db) => request(db, 'readwrite', (s) => s.delete(key)).finally(() => db.close())).catch(() => {});
  };

  window.ume_market_get = (key) => {
    waiting.push(key);
    pump();
  };

  window.umeStartMarket = async function (module) {
    wasm = module;
    window.umeStartMarketAsk(module);
    try {
      const db = await open();
      const keys = await request(db, 'readonly', (s) => s.getAllKeys());
      for (const key of keys) {
        if (typeof key !== 'string' || !(SMALL.includes(key) || key.startsWith('catalog/'))) continue;
        const value = await request(db, 'readonly', (s) => s.get(key));
        if (value) wasm.ume_market_hydrate(key, new Uint8Array(value));
      }
    } catch (e) {}
    wasm.ume_market_hydrate_done();
    pump();
  };
})();
