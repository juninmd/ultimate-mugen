import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { createServer } from 'node:http';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { download, requestFor, sourceOf } from './fighter-source.mjs';

const TOKEN = 'github_pat_secretvalue', COMMIT = 'a'.repeat(40);
const PRIVATE = { repository: 'a/b', token: TOKEN }, PUBLIC = { repository: 'a/b', token: undefined };
const now = async () => {};

test('reads the repository and the token from the environment', () => {
  assert.equal(sourceOf({}), undefined);
  assert.equal(sourceOf({ UME_FIGHTERS_REPO: ' ', UME_FIGHTERS_TOKEN: TOKEN }), undefined);
  assert.deepEqual(sourceOf({ UME_FIGHTERS_REPO: 'a/b\n', UME_FIGHTERS_TOKEN: `${TOKEN}\n` }), PRIVATE);
  assert.equal(sourceOf({ UME_FIGHTERS_REPO: 'a/b', UME_FIGHTERS_TOKEN: '' }).token, undefined);
});

test('a malformed value is refused without repeating it', () => {
  for (const env of [{ UME_FIGHTERS_REPO: 'https://evil.example/a/b' }, { UME_FIGHTERS_REPO: 'a/b', UME_FIGHTERS_TOKEN: `${TOKEN}\nx` }]) {
    assert.throws(() => sourceOf(env), error => !error.message.includes(TOKEN) && !error.message.includes('evil'));
  }
});

test('the token only goes to the GitHub API, a public repository gets none', () => {
  const hidden = requestFor(PRIVATE, COMMIT, 'umf/Ryo UMF.zip'), open = requestFor(PUBLIC, COMMIT, 'umf/Ryo_UMF.zip');
  assert.equal(hidden.url, `https://api.github.com/repos/a/b/contents/umf/Ryo%20UMF.zip?ref=${COMMIT}`);
  assert.equal(hidden.headers.authorization, `Bearer ${TOKEN}`);
  assert.equal(open.url, `https://raw.githubusercontent.com/a/b/${COMMIT}/umf/Ryo_UMF.zip`);
  assert.equal(open.headers.authorization, undefined);
});

test('each refusal says what to fix, once, and never shows the token or the repository', async t => {
  const cases = [
    [PRIVATE, 401, /expired, was revoked/], [PRIVATE, 403, /Contents read-only/], [PRIVATE, 404, /must include the fighter repository/],
    [PUBLIC, 404, /needs UME_FIGHTERS_TOKEN/], [PRIVATE, 302, /never followed/],
  ];
  for (const [source, status, expected] of cases) {
    const fetched = t.mock.method(globalThis, 'fetch', async () => new Response(null, { status, headers: { location: 'https://evil.example/' } }));
    await assert.rejects(download(source, COMMIT, 'umf/Ryo_UMF.zip', now), error => {
      assert.match(error.message, expected);
      assert.doesNotMatch(error.message, /secretvalue|a\/b|evil/);
      return true;
    });
    assert.equal(fetched.mock.callCount(), 1, `status ${status} is not worth a retry`);
    fetched.mock.restore();
  }
});

test('a rate limit or a server error is retried', async t => {
  const answers = [new Response(null, { status: 403, headers: { 'x-ratelimit-remaining': '0' } }), new Response(null, { status: 503 }), new Response('zip')];
  t.mock.method(globalThis, 'fetch', async () => answers.shift());
  assert.equal((await download(PRIVATE, COMMIT, 'umf/Ryo_UMF.zip', now)).toString(), 'zip');
});

test('a redirect never carries the token to another host', async t => {
  const reached = [];
  const other = createServer((request, response) => { reached.push(request.headers); response.end('stolen'); });
  const first = createServer((_, response) => { response.writeHead(302, { location: `http://127.0.0.1:${other.address().port}/` }); response.end(); });
  for (const server of [other, first]) await new Promise(ready => server.listen(0, '127.0.0.1', ready));
  const real = globalThis.fetch;
  t.mock.method(globalThis, 'fetch', (_, options) => real(`http://127.0.0.1:${first.address().port}/`, options));
  await assert.rejects(download(PRIVATE, COMMIT, 'umf/Ryo_UMF.zip', now), /never followed/);
  for (const server of [other, first]) server.close();
  assert.deepEqual(reached, []);
});

test('only the steps that download the fighters receive the token', () => {
  const folder = join(dirname(fileURLToPath(import.meta.url)), '../.github/workflows');
  const holders = readdirSync(folder).flatMap(name => readFileSync(join(folder, name), 'utf8').split(/^ {6}- /m).slice(1).map(step => [name, step])).filter(([, step]) => step.includes('UME_FIGHTERS_TOKEN'));
  assert.deepEqual([...new Set(holders.map(([name]) => name))].sort(), ['ci.yml', 'nightly.yml', 'pages.yml', 'release.yml']);
  for (const [name, step] of holders) assert.match(step, /^run: node scripts\/fetch-fighters\.mjs[^\n]*\n {8}env:\n(?: {10}UME_FIGHTERS_(?:REPO|TOKEN): \$\{\{ secrets\.UME_FIGHTERS_(?:REPO|TOKEN) \}\}\n?){2}\s*$/, name);
});
