import assert from 'node:assert/strict';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { deflateRawSync } from 'node:zlib';
import { fighterFiles, run, sha256 } from './fetch-fighters.mjs';
import { migrate } from './umf2-migrate.mjs';
import { zipEntries } from './zip-entries.mjs';

const COMMIT = 'a'.repeat(40);
const work = mkdtempSync(join(tmpdir(), 'fighters-'));
after(() => rmSync(work, { recursive: true }));

function zipOf(files) {
  const locals = [], directory = [];
  let at = 0;
  for (const [name, text, method = 8] of files) {
    const data = Buffer.from(text), path = Buffer.from(name), packed = method ? deflateRawSync(data) : data;
    const local = Buffer.alloc(30), central = Buffer.alloc(46);
    local.writeUInt32LE(0x04034b50, 0); local.writeUInt16LE(path.length, 26);
    central.writeUInt32LE(0x02014b50, 0); central.writeUInt16LE(method, 10);
    central.writeUInt32LE(packed.length, 20); central.writeUInt32LE(data.length, 24);
    central.writeUInt16LE(path.length, 28); central.writeUInt32LE(at, 42);
    locals.push(local, path, packed); directory.push(central, path);
    at += 30 + path.length + packed.length;
  }
  const end = Buffer.alloc(22), central = Buffer.concat(directory);
  end.writeUInt32LE(0x06054b50, 0); end.writeUInt16LE(files.length, 10); end.writeUInt32LE(at, 16);
  return Buffer.concat([...locals, central, end]);
}

const RYO = [['Ryo_UMF/ryo.json', '{"id":"ryo"}'], ['Ryo_UMF/README.txt', 'credits'], ['Ryo_UMF/sprites/01_idle.png', 'pose', 0]];

function project(name, zip, hash = sha256(zip)) {
  const root = join(work, name), assets = join(root, 'assets/chars'), source = join(root, 'source');
  mkdirSync(assets, { recursive: true }); mkdirSync(join(source, 'umf'), { recursive: true });
  writeFileSync(join(assets, 'README.md'), 'kept');
  writeFileSync(join(source, 'umf/Ryo_UMF.zip'), zip);
  writeFileSync(join(root, 'fighters.lock.json'), JSON.stringify({ commit: COMMIT, fighters: [{ id: 'ryo', file: 'umf/Ryo_UMF.zip', sha256: hash }] }));
  return { root, assets, source };
}

const quiet = { log() {}, env: { UME_FIGHTERS_REPO: 'a/b' } };

test('reads stored and deflated entries', () => {
  assert.deepEqual(zipEntries(zipOf(RYO)).map(([name, data]) => [name, data.toString()]), RYO.map(([name, text]) => [name, text]));
  assert.throws(() => zipEntries(Buffer.from('not a zip, just some text long enough')), /not a zip/);
});

test('a zip can only write its own fighter', () => {
  assert.deepEqual(fighterFiles('ryo', zipOf(RYO)).map(([name]) => name), ['ryo.json', 'sprites/ryo/01_idle.png']);
  for (const hostile of ['../evil.json', 'Ryo_UMF/sprites/../../x.png', 'Ryo_UMF/kaito.json', 'Ryo_UMF/sprites/run.sh', '/etc/ryo.json/x.png']) {
    assert.throws(() => fighterFiles('ryo', zipOf([...RYO, [hostile, 'x']])), /unexpected file/, hostile);
  }
  assert.throws(() => fighterFiles('ryo', zipOf(RYO.slice(1))), /no ryo\.json/);
  assert.throws(() => fighterFiles('../ryo', zipOf(RYO)), /invalid fighter id/);
});

test('a fighter lands in the canonical layout whatever the layout of its zip', () => {
  const ryo = { id: 'ryo', name: 'Olá "mundo"  \\', format: 'umf/2', anims: { idle: { frames: ['01_idle*4'], loop: 0 } }, boxes: Array.from({ length: 90 }, (_, i) => [i, -1 - i]) };
  const [[, data]] = fighterFiles('ryo', zipOf([['Ryo_UMF/ryo.json', JSON.stringify(ryo, null, 2)]]));
  assert.equal(data.toString(), migrate(JSON.stringify(ryo)), 'the web binary embeds this file, so a loose layout is weight for every player');
  assert.deepEqual(JSON.parse(data), ryo);
});

test('a download that does not match the lock leaves the installed fighters alone', async t => {
  const { root, assets } = project('tampered', zipOf(RYO), 'b'.repeat(64));
  writeFileSync(join(assets, 'old.json'), 'old');
  t.mock.method(globalThis, 'fetch', async () => new Response(zipOf(RYO)));
  await assert.rejects(run([], { root, ...quiet }), /does not match fighters\.lock\.json/);
  assert.equal(readFileSync(join(assets, 'old.json'), 'utf8'), 'old');
});

test('fetches the pinned commit once and drops fighters that left the lock', async t => {
  const { root, assets } = project('pinned', zipOf(RYO));
  writeFileSync(join(assets, 'gone.json'), 'gone');
  const fetched = t.mock.method(globalThis, 'fetch', async () => new Response(zipOf(RYO)));
  await run([], { root, ...quiet });
  await run([], { root, ...quiet });
  assert.deepEqual(fetched.mock.calls.map(call => call.arguments[0]), [`https://raw.githubusercontent.com/a/b/${COMMIT}/umf/Ryo_UMF.zip`]);
  assert.equal(readFileSync(join(assets, 'sprites/ryo/01_idle.png'), 'utf8'), 'pose');
  assert.deepEqual(JSON.parse(readFileSync(join(assets, 'index.json'), 'utf8')), ['ryo']);
  assert.ok(!existsSync(join(assets, 'gone.json')) && existsSync(join(assets, 'README.md')));
});

test('pinning from a local checkout rewrites the hashes', async () => {
  const { root, source } = project('repin', zipOf(RYO), 'stale');
  await run(['--from', source, '--pin', 'c'.repeat(40)], { root, ...quiet });
  const lock = JSON.parse(readFileSync(join(root, 'fighters.lock.json'), 'utf8'));
  assert.equal(lock.commit, 'c'.repeat(40));
  assert.equal(lock.fighters[0].sha256, sha256(zipOf(RYO)));
});

test('cleaning keeps only the readme, and bad arguments change nothing', async () => {
  const { root, assets, source } = project('clean', zipOf(RYO));
  await run(['--from', source], { root, ...quiet });
  for (const bad of [['--pin', 'main'], ['--from'], ['--oops'], ['kaito']]) await assert.rejects(run(bad, { root, ...quiet }), /node scripts\/fetch-fighters/);
  assert.ok(existsSync(join(assets, 'ryo.json')));
  await run(['--clean'], { root, ...quiet });
  assert.ok(!existsSync(join(assets, 'ryo.json')) && existsSync(join(assets, 'README.md')));
});

test('without a fighter repository a strict run stops and an optional one changes nothing', async t => {
  const { root, assets } = project('unset', zipOf(RYO));
  writeFileSync(join(assets, 'old.json'), 'old');
  const fetched = t.mock.method(globalThis, 'fetch', async () => new Response(zipOf(RYO)));
  for (const env of [{}, { UME_FIGHTERS_REPO: '' }]) {
    await assert.rejects(run([], { root, log() {}, env }), /UME_FIGHTERS_REPO is not set/);
    const said = [];
    await run(['--optional'], { root, log: line => said.push(line), env });
    assert.match(said.join(), /not downloaded/);
  }
  assert.equal(fetched.mock.callCount(), 0);
  assert.equal(readFileSync(join(assets, 'old.json'), 'utf8'), 'old');
});

test('fighters fetched once need no repository or token afterwards', async t => {
  const { root } = project('later', zipOf(RYO));
  t.mock.method(globalThis, 'fetch', async () => new Response(zipOf(RYO)));
  await run([], { root, ...quiet });
  for (const args of [[], ['--optional']]) {
    const said = [];
    await run(args, { root, log: line => said.push(line), env: {} });
    assert.match(said.join(), /already at/);
  }
});

test('scripts of the lock are checked like the fighters and land in their own folder', async t => {
  const { root, assets } = project('scripts', zipOf(RYO));
  const lockFile = join(root, 'fighters.lock.json'), lock = JSON.parse(readFileSync(lockFile, 'utf8'));
  const serve = file => t.mock.method(globalThis, 'fetch', async url => new Response(url.endsWith('.zip') ? zipOf(RYO) : file));
  writeFileSync(lockFile, JSON.stringify({ ...lock, scripts: [{ file: 'tools/beam.cns', sha256: sha256('[Statedef 1]') }] }));
  serve('tampered');
  await assert.rejects(run([], { root, ...quiet }), /beam\.cns does not match/);
  serve('[Statedef 1]');
  await run([], { root, ...quiet });
  assert.equal(readFileSync(join(assets, 'scripts/beam.cns'), 'utf8'), '[Statedef 1]');
  writeFileSync(lockFile, JSON.stringify({ ...lock, scripts: [{ file: 'tools/run.sh', sha256: sha256('[Statedef 1]') }] }));
  await assert.rejects(run([], { root, ...quiet }), /unexpected script/);
});
