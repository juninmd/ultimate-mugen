import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const offline = require('../../web/offline-data.js');
const MB = 1024 * 1024;

test('fighter packs and stage art are offline data, the menu pack and shell are not', () => {
  assert.ok(offline.isData('/ultimate-mugen/assets/chars/sprites/kaito.pack'));
  assert.ok(offline.isData('/ultimate-mugen/assets/stages/dojo.png'));
  assert.ok(offline.isData('/ultimate-mugen/assets/stages/animation/dojo/0.png'));
  assert.ok(offline.isData('/ultimate-mugen/assets/ui/arcade-menu.png'));
  assert.ok(offline.isData('/ultimate-mugen/assets/arena3d/alvor.glb'));
  assert.ok(!offline.isData('/ultimate-mugen/assets/chars/sprites/kaito.menu.pack'));
  assert.ok(!offline.isData('/ultimate-mugen/ultimate-mugen_bg.wasm'));
  assert.ok(!offline.isData('/ultimate-mugen/index.html'));
});

test('eviction drops the oldest entries until the new file fits the budget', () => {
  const entries = [
    { key: 'new', bytes: 40 * MB, stored: 3 },
    { key: 'old', bytes: 40 * MB, stored: 1 },
    { key: 'mid', bytes: 40 * MB, stored: 2 },
  ];
  assert.deepEqual(offline.planEviction(entries, 50 * MB, 160 * MB), ['old']);
  assert.deepEqual(offline.planEviction(entries, 90 * MB, 160 * MB), ['old', 'mid']);
  assert.deepEqual(offline.planEviction(entries, 10 * MB, 160 * MB), []);
  assert.deepEqual(offline.planEviction([], 10 * MB, 160 * MB), []);
});

test('a cached copy is rewritten only when the server version changes', () => {
  const res = (headers) => ({ headers: new Map(Object.entries(headers)) });
  assert.ok(offline.sameVersion(res({ etag: '"a"' }), res({ etag: '"a"' })));
  assert.ok(!offline.sameVersion(res({ etag: '"a"' }), res({ etag: '"b"' })));
  assert.ok(!offline.sameVersion(null, res({ etag: '"a"' })));
  assert.ok(!offline.sameVersion(res({}), res({})), 'no validator means always refresh');
});
