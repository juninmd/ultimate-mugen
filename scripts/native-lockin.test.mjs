import test from 'node:test';
import assert from 'node:assert/strict';
import { fighterAsset, lockins, repositoryLockins } from './native-lockin.mjs';

const IDS = ['kaito', 'ichigo3d'];
const check = (path, source) => lockins([path], IDS, () => source);

test('the engine does not depend on an original fighter', () => {
  assert.deepEqual(repositoryLockins(), []);
});

test('runtime code that names a fighter is reported', () => {
  assert.equal(check('src/session/awakening.rs', 'if id == "umf:kaito" {}').length, 1);
  assert.equal(check('src/model3d/active.rs', 'id == "ichigo3d"').length, 1);
});

test('tests, QA tours and campaign content may name fighters', () => {
  assert.deepEqual(check('src/session.rs', 'fn a() {}\n#[cfg(test)]\nmod tests {\n    const ID: &str = "kaito";\n}\n'), []);
  assert.deepEqual(check('src/qa/shots.rs', '"kaito"'), []);
  assert.deepEqual(check('src/modes/story/stages.rs', '"kaito"'), []);
});

test('fighter files cannot come back to the repository', () => {
  assert.ok(fighterAsset('assets/chars/kaito.json', IDS));
  assert.ok(fighterAsset('assets/model3d/kaito.glb', IDS));
  assert.ok(!fighterAsset('assets/chars/README.md', IDS));
  assert.ok(!fighterAsset('assets/model3d/airport.glb', IDS));
});
