const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

function loader(fetch, expire = false) {
  let cleared = false;
  let timeout;
  const scope = {
    window: {}, document: { baseURI: 'https://example.test/game/index.html' },
    URL, Uint8Array, AbortController, fetch,
    setTimeout: fn => { timeout = fn; return 1; },
    clearTimeout: () => { cleared = true; },
  };
  vm.runInNewContext(fs.readFileSync(path.join(__dirname, '../../web/assets.js'), 'utf8'), scope);
  const result = scope.window.ume_fetch_asset('assets/stages/dojo.png');
  if (expire) timeout();
  return { result, cleared: () => cleared };
}

test('fetches the selected asset relative to the deployed page', async () => {
  const run = loader(async (url) => {
    assert.equal(url.href, 'https://example.test/game/assets/stages/dojo.png');
    return { ok: true, arrayBuffer: async () => new Uint8Array([1, 2, 3]).buffer };
  });
  assert.deepEqual(Array.from(await run.result), [1, 2, 3]);
  assert.equal(run.cleared(), true);
});

test('rejects HTTP errors and clears the timeout', async () => {
  const run = loader(async () => ({ ok: false, status: 404 }));
  await assert.rejects(run.result, /HTTP 404/);
  assert.equal(run.cleared(), true);
});

test('aborts stalled downloads and clears the timeout', async () => {
  const run = loader((url, { signal }) => new Promise((resolve, reject) => {
    signal.addEventListener('abort', () => reject(new Error('aborted')));
  }), true);
  await assert.rejects(run.result, /aborted/);
  assert.equal(run.cleared(), true);
});

test('streams the body and rearms the stall timer on every chunk', async () => {
  const timers = [];
  const cleared = new Set();
  const scope = {
    window: {}, document: { baseURI: 'https://example.test/game/index.html' },
    URL, Uint8Array, AbortController,
    fetch: async () => {
      const parts = [new Uint8Array([1]), new Uint8Array([2, 3])];
      return { ok: true, body: { getReader: () => ({ read: async () => (parts.length ? { done: false, value: parts.shift() } : { done: true }) }) } };
    },
    setTimeout: fn => { timers.push(fn); return timers.length - 1; },
    clearTimeout: id => cleared.add(id),
  };
  vm.runInNewContext(fs.readFileSync(path.join(__dirname, '../../web/assets.js'), 'utf8'), scope);
  assert.deepEqual(Array.from(await scope.window.ume_fetch_asset('assets/chars/sprites/x.pack')), [1, 2, 3]);
  assert.equal(timers.length, 3);
  assert.deepEqual([...cleared].sort(), [0, 1, 2]);
});

function decoder(Worker) {
  const calls = [];
  const scope = { window: {}, document: { baseURI: 'https://example.test/' }, URL, Uint8Array, AbortController, setTimeout, clearTimeout, Worker, umeDecodeOpaque: async (bytes) => { calls.push(bytes); return 'page'; } };
  vm.runInNewContext(fs.readFileSync(path.join(__dirname, '../../web/assets.js'), 'utf8'), scope);
  return { decode: scope.window.ume_decode_image, calls };
}

test('decodes stage art off the page thread and matches answers that come back out of order', async () => {
  const posted = [];
  let worker;
  const { decode, calls } = decoder(class { constructor() { worker = this; } postMessage(message) { posted.push(message); } });
  const [first, second] = [decode('a'), decode('b')];
  for (const { id, bytes } of posted.reverse()) worker.onmessage({ data: { id, image: bytes.toUpperCase() } });
  assert.deepEqual([await first, await second], ['A', 'B']);
  assert.deepEqual(calls, []);
});

test('a decoder that cannot start or dies hands its pictures back to the page', async () => {
  const blocked = decoder(class { constructor() { throw new Error('blocked'); } });
  assert.equal(await blocked.decode('a'), 'page');
  let worker;
  const dying = decoder(class { constructor() { worker = this; } postMessage() {} });
  const pending = dying.decode('b');
  worker.onerror();
  assert.equal(await pending, 'page');
  assert.equal(await dying.decode('c'), 'page');
  assert.deepEqual(dying.calls, ['b', 'c']);
});
