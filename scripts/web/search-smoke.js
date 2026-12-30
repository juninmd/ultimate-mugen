const fs = require('fs'), path = require('path');
const { staticServer } = require('./smoke-server');
const { chromium } = require('playwright');
const dir = path.resolve(process.argv[2] || path.join(__dirname, '..', '..', 'web', 'dist'));
const shotDir = process.env.WEB_SMOKE_SHOTS;
const types = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.json': 'application/json', '.webmanifest': 'application/manifest+json', '.zip': 'application/zip', '.png': 'image/png' };

const server = staticServer(dir, types);
(async () => {
  await new Promise(ok => server.listen(0, '127.0.0.1', ok));
  const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader'] });
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
  const problems = [];
  page.on('crash', () => problems.push('Chromium page crashed'));
  page.on('pageerror', e => { if (!/register_plugin/.test(e.message)) problems.push(`pageerror: ${e.message.slice(0, 200)}`); });
  page.on('console', m => { if (/panicked|PanicHookInfo|unreachable executed/.test(m.text())) problems.push(`console: ${m.text().slice(0, 300)}`); });
  const snap = async name => {
    const buf = await page.screenshot();
    if (shotDir) { fs.mkdirSync(shotDir, { recursive: true }); fs.writeFileSync(path.join(shotDir, `${name}.png`), buf); }
    return buf;
  };
  await page.addInitScript(() => localStorage.setItem('ume.onboarding-done', '1'));
  await page.goto(`http://127.0.0.1:${server.address().port}/index.html?e2e=1`);
  await page.locator('#boot').waitFor({ state: 'detached', timeout: 45000 }).catch(() => {});
  await page.waitForTimeout(10000);
  await page.locator('#glcanvas').focus();
  const frames = n => page.evaluate(n => new Promise(done => { const step = i => (i ? requestAnimationFrame(() => step(i - 1)) : done()); step(n); }), n);
  const state = () => page.evaluate(() => { try { return JSON.parse(window.__ume_state || 'null'); } catch { return null; } });
  const key = async (k, wait = 700) => { await page.keyboard.down(k); await frames(2); await page.keyboard.up(k); await frames(4); await page.waitForTimeout(wait); };
  const tap = async (k, wait = 250) => { await page.keyboard.down(k); await frames(2); await page.keyboard.up(k); await frames(4); await page.waitForTimeout(wait); };
  const type = async text => { for (const ch of text) await tap(ch, 180); await frames(4); };
  const until = async (fn, ms, what) => {
    const end = Date.now() + ms;
    while (Date.now() < end) {
      if (await fn()) return true;
      await page.waitForTimeout(150);
    }
    problems.push(`timeout waiting for ${what}`);
    return false;
  };
  const search = async () => (await state())?.select || null;

  await key('Enter', 1400);
  for (let guard = 0; guard < 12; guard++) {
    const s = await state();
    if (s?.screen === 'menu' && s.menu_cur === 3) break;
    await key('ArrowDown', 200);
  }
  await key('Enter', 1200);
  await until(async () => (await state())?.screen === 'select', 6000, 'character select');

  await tap('/');
  if (!(await until(async () => (await search())?.open === true, 4000, 'search overlay open'))) {
    const base = await state();
    if (base && !base.select) problems.push('missing select search state in e2e snapshot');
  }
  await type('zzzz');
  await snap('search-1-overlay-empty');
  const empty = await search();
  if (empty && (empty.query !== 'zzzz' || empty.hits !== 0 || empty.open !== true)) {
    problems.push(`expected zero-hit overlay, got ${JSON.stringify(empty)}`);
  }
  await tap('Enter', 400);
  await snap('search-2-enter-empty');
  const afterEnter = await search();
  if (afterEnter && afterEnter.open !== true) problems.push(`Enter on zero results closed the overlay: ${JSON.stringify(afterEnter)}`);
  await tap('Escape', 400);
  const cleared = await search();
  if (cleared && (cleared.open !== false || cleared.query !== '')) problems.push(`Escape left search state ${JSON.stringify(cleared)}`);
  await snap('search-3-cleared');

  await tap('/');
  await until(async () => (await search())?.open === true, 4000, 'search overlay reopen');
  await type('kung');
  await snap('search-4-overlay-hit');
  const hit = await search();
  if (hit && (hit.query !== 'kung' || hit.hits < 1 || hit.open !== true)) problems.push(`expected kung hits, got ${JSON.stringify(hit)}`);
  await tap('Enter', 400);
  await snap('search-5-grid-hit');
  const gridHit = await search();
  if (gridHit && (gridHit.open !== false || gridHit.query !== 'kung' || gridHit.view < 1)) problems.push(`picking a hit broke the grid: ${JSON.stringify(gridHit)}`);
  await tap('Tab', 300);
  await snap('search-6-grid-empty');
  const gridEmpty = await search();
  if (gridEmpty && (gridEmpty.view !== 0 || gridEmpty.hits !== 0 || gridEmpty.query !== 'kung')) {
    problems.push(`a filter with no matches should show the empty state, got ${JSON.stringify(gridEmpty)}`);
  }
  await tap('Escape', 400);
  await snap('search-7-grid-restored');
  const restored = await search();
  if (restored && (restored.query !== '' || restored.view < 1)) problems.push(`Esc did not clear the grid search: ${JSON.stringify(restored)}`);

  await browser.close(); server.close();
  if (problems.length) { console.error(`SELECT SEARCH SMOKE FAILED\n${problems.join('\n')}`); process.exit(1); }
  console.log('SELECT SEARCH SMOKE OK');
})().catch(e => { console.error('SCRIPT FAIL', e); process.exit(2); });
