import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';

const source = fs.readFileSync(new URL('../../web/market.js', import.meta.url), 'utf8');
const tick = () => new Promise((resolve) => setTimeout(resolve, 1));

function start({ stored = {}, broken = false } = {}) {
  const seen = { reading: 0, most: 0, hydrated: [], delivered: [] };
  const store = {
    getAllKeys: () => ({ result: Object.keys(stored) }),
    get: (key) => ({ result: stored[key] }),
  };
  const db = {
    close() {},
    transaction() {
      const tx = { objectStore: () => store };
      seen.reading += 1;
      seen.most = Math.max(seen.most, seen.reading);
      setTimeout(() => { seen.reading -= 1; tx.oncomplete(); }, 1);
      return tx;
    },
  };
  const indexedDB = {
    open() {
      const request = { result: db, error: new Error('blocked') };
      setTimeout(() => (broken ? request.onerror() : request.onsuccess()), 0);
      return request;
    },
  };
  const window = { umeStartMarketAsk() {} };
  vm.runInNewContext(source, { window, indexedDB, Uint8Array });
  const wasm = {
    ume_market_hydrate: (key) => seen.hydrated.push(key),
    ume_market_hydrate_done() {},
    ume_market_deliver: (key, bytes) => seen.delivered.push([key, bytes.length]),
  };
  return { window, wasm, seen };
}

const packs = Array.from({ length: 60 }, (_, i) => `item/a/b/${i}`);

test('a big collection is read a few packs at a time and arrives complete and in order', async () => {
  const { window, wasm, seen } = start({ stored: Object.fromEntries(packs.map((key) => [key, new Uint8Array(3)])) });
  await window.umeStartMarket(wasm);
  packs.forEach((key) => window.ume_market_get(key));
  while (seen.delivered.length < packs.length) await tick();
  assert.deepEqual(seen.delivered, packs.map((key) => [key, 3]));
  assert.ok(seen.most <= 16, `${seen.most} packs were read at once`);
  window.ume_market_get(packs[0]);
  while (seen.delivered.length < packs.length + 1) await tick();
});

test('every pack gets an answer when the browser blocks storage', async () => {
  const { window, wasm, seen } = start({ broken: true });
  packs.forEach((key) => window.ume_market_get(key));
  await window.umeStartMarket(wasm);
  while (seen.delivered.length < packs.length) await tick();
  assert.ok(seen.delivered.every(([, size]) => size === 0));
});

test('the stored fighter identities are ready before the packs load', async () => {
  const { window, wasm, seen } = start({ stored: { 'state.json': new Uint8Array(1), 'digests.json': new Uint8Array(1), 'item/a/b/0': new Uint8Array(9) } });
  await window.umeStartMarket(wasm);
  assert.deepEqual(seen.hydrated, ['state.json', 'digests.json']);
});
