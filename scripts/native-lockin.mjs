#!/usr/bin/env node
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');

export const CAMPAIGN = [
  'src/app/arcade.rs',
  'src/app/arena3d.rs',
  'src/app/cutscene.rs',
  'src/app/cutscene/',
  'src/app/menu_brawl.rs',
  'src/app/menu_fighters.rs',
  'src/app/results_screen.rs',
  'src/app/story/clear_preview.rs',
  'src/modes/boss.rs',
  'src/modes/boss/',
  'src/modes/story/campfire.rs',
  'src/modes/story/stages.rs',
  'src/modes/story/pact.rs',
  'src/modes/victory_word.rs',
  'src/modes/defeat_word.rs',
  'src/modes/frontline_dispatch.rs',
  'crates/devtools/src/story_npcs/',
];
const TESTS = [/^src\/qa\//, /(^|\/)tests?(\/|\.rs$)/, /_tests?\.rs$/, /^crates\/[^/]+\/(tests|examples|benches)\//];
const FIGHTER_ASSET = /^assets\/(?!chars\/README\.md$|stages\/|story\/|stageprops|props\/)/;

export function runtimeCode(source) {
  return source.split(/^#\[cfg\((?:test|all\(test, fighters\))\)\]\s*\n(?:#\[[^\n]*\]\s*\n)*mod \w+ \{/m)[0];
}

export function namedFighters(source, ids) {
  const code = runtimeCode(source);
  return ids.filter(id => code.includes(`"${id}"`) || code.includes(`"umf:${id}"`));
}

export function isExempt(path) {
  return TESTS.some(rule => rule.test(path)) || CAMPAIGN.some(entry => (entry.endsWith('/') ? path.startsWith(entry) : path === entry));
}

export function fighterAsset(path, ids) {
  return FIGHTER_ASSET.test(path) && (path.startsWith('assets/chars') || ids.some(id => path.split(/[/.]/).includes(id)));
}

export function lockins(files, ids, read) {
  const code = files.filter(path => path.endsWith('.rs') && !isExempt(path)).flatMap(path => namedFighters(read(path), ids).map(id => `${path} names the fighter "${id}"`));
  const assets = files.filter(path => fighterAsset(path, ids)).map(path => `${path} belongs in the fighter repository`);
  return [...code, ...assets];
}

export function repositoryLockins(root = ROOT) {
  const ids = JSON.parse(readFileSync(join(root, 'fighters.lock.json'), 'utf8')).fighters.map(fighter => fighter.id);
  const files = execFileSync('git', ['ls-files', 'src', 'crates', 'assets'], { cwd: root, encoding: 'utf8', maxBuffer: 1 << 26 }).split('\n').filter(path => path && existsSync(join(root, path)));
  return lockins(files, ids, path => readFileSync(join(root, path), 'utf8'));
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const found = repositoryLockins();
  for (const line of found) console.error(`native lock-in: ${line}`);
  if (found.length > 0) process.exit(1);
  console.log('native lock-in ok: no engine code depends on an original fighter');
}
