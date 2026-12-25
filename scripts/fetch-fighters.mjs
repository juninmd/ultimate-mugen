#!/usr/bin/env node
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { download, sourceOf } from './fighter-source.mjs';
import { zipEntries } from './zip-entries.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const USAGE = `node scripts/fetch-fighters.mjs                       download the pinned UME fighters into assets/chars
node scripts/fetch-fighters.mjs --optional            same, but keep going without them when UME_FIGHTERS_REPO is not set
node scripts/fetch-fighters.mjs --from <dir>          unpack them from a local checkout of the fighter repository, hashes not checked
node scripts/fetch-fighters.mjs --pin <commit>        pin another commit of it, then unpack it (add --from <dir> to hash local zips)
node scripts/fetch-fighters.mjs --clean               remove them, leaving a M.U.G.E.N only engine

UME_FIGHTERS_REPO   owner/name of the fighter repository
UME_FIGHTERS_TOKEN  token with Contents read-only on it, needed while it is private`;
const KEEP = new Set(['README.md']);
const STAMP = '.fetched';
const PARALLEL = 4;
const ID = /^[a-z0-9_]+$/, COMMIT = /^[0-9a-f]{40}$/, SPRITE = /^[A-Za-z0-9_.-]+\.(png|wav|ogg|act|json|glb)$/;

export const sha256 = data => createHash('sha256').update(data).digest('hex');

export function fighterFiles(id, zip) {
  if (!ID.test(id)) throw new Error(`invalid fighter id ${id}`);
  const files = [];
  for (const [path, data] of zipEntries(zip)) {
    const parts = path.split('/');
    if (parts.length === 2 && parts[1] === `${id}.json`) files.push([`${id}.json`, data]);
    else if (parts.length === 3 && parts[1] === 'sprites' && SPRITE.test(parts[2])) files.push([`sprites/${id}/${parts[2]}`, data]);
    else if (parts.length !== 2 || !/\.(txt|md)$/.test(parts[1])) throw new Error(`unexpected file ${path}`);
  }
  if (!files.some(([name]) => name === `${id}.json`)) throw new Error(`no ${id}.json inside the zip`);
  return files;
}

export function clean(target) {
  if (!existsSync(target)) return;
  for (const name of readdirSync(target)) if (!KEEP.has(name)) rmSync(join(target, name), { recursive: true });
}

export function unpack(target, lock, zips, stamp) {
  const unpacked = lock.fighters.map(({ id }, i) => fighterFiles(id, zips[i]));
  clean(target);
  for (const [name, data] of unpacked.flat()) {
    mkdirSync(dirname(join(target, name)), { recursive: true });
    writeFileSync(join(target, name), data);
  }
  writeFileSync(join(target, 'index.json'), JSON.stringify(lock.fighters.map(f => f.id)) + '\n');
  writeFileSync(join(target, STAMP), stamp);
}

export async function zipsOf(lock, read, { verify }) {
  const zips = new Array(lock.fighters.length);
  const queue = lock.fighters.entries();
  await Promise.all(Array.from({ length: PARALLEL }, async () => {
    for (const [i, fighter] of queue) {
      const zip = await read(fighter.file);
      if (verify && sha256(zip) !== fighter.sha256) throw new Error(`${fighter.file} does not match fighters.lock.json`);
      zips[i] = zip;
    }
  }));
  return zips;
}

export async function run(args, { root = ROOT, log = console.log, env = process.env } = {}) {
  const option = name => { const at = args.indexOf(name); return at < 0 ? undefined : args[at + 1] ?? ''; };
  const known = new Set(['--from', '--pin', '--clean', '--optional']);
  const from = option('--from'), pin = option('--pin');
  const stray = args.some((arg, i) => !known.has(arg) && !['--from', '--pin'].includes(args[i - 1]));
  if (stray || from === '' || (pin !== undefined && !COMMIT.test(pin))) throw new Error(USAGE);
  const target = join(root, 'assets/chars'), lockFile = join(root, 'fighters.lock.json');
  if (args.includes('--clean')) {
    clean(target);
    return log('removed the UME fighters: the next build has M.U.G.E.N characters only');
  }
  const lock = JSON.parse(readFileSync(lockFile, 'utf8'));
  const pinned = JSON.stringify(lock);
  const local = from !== undefined && pin === undefined;
  const stampFile = join(target, STAMP);
  if (from === undefined && !pin && existsSync(stampFile) && readFileSync(stampFile, 'utf8') === sha256(pinned)) return log(`UME fighters already at ${lock.commit.slice(0, 7)}`);
  if (pin) lock.commit = pin;
  const source = from === undefined ? sourceOf(env) : undefined;
  if (from === undefined && !source) {
    const missing = 'UME_FIGHTERS_REPO is not set, so the UME fighters were not downloaded';
    if (args.includes('--optional')) return log(`${missing}: assets/chars stays as it is, and a build with it empty has M.U.G.E.N characters only`);
    throw new Error(`${missing}. Set it (and UME_FIGHTERS_TOKEN if it is private), use --from <dir>, or build without them: see docs/wiki/Content-Pack.md`);
  }
  const read = from === undefined
    ? file => download(source, lock.commit, file)
    : async file => readFileSync(join(resolve(from), file));
  const zips = await zipsOf(lock, read, { verify: !local && !pin });
  if (pin) lock.fighters.forEach((fighter, i) => { fighter.sha256 = sha256(zips[i]); });
  unpack(target, lock, zips, local ? 'local' : sha256(JSON.stringify(lock)));
  if (pin) writeFileSync(lockFile, JSON.stringify(lock, null, 2) + '\n');
  log(`${zips.length} UME fighters ready from ${local ? from : lock.commit.slice(0, 7)}`);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  run(process.argv.slice(2)).catch(error => { console.error(error.message); process.exitCode = 1; });
}
