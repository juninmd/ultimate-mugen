// Survival smoke: menu -> Survival -> select -> round 1 win -> round 2, asserting the carried P1 life bar.
// Usage: node scripts/web/survival-smoke.js [web/dist]   (WEB_SMOKE_SHOTS=<dir> keeps the screenshots)
const fs = require('fs'), path = require('path');
const { staticServer } = require('./smoke-server');
const { chromium } = require('playwright');
const dir = path.resolve(process.argv[2] || path.join(__dirname, '..', '..', 'web', 'dist'));
const shotDir = process.env.WEB_SMOKE_SHOTS;
const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.json': 'application/json', '.webmanifest': 'application/manifest+json', '.zip': 'application/zip', '.png': 'image/png' };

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
  await page.goto(`http://127.0.0.1:${server.address().port}/index.html?e2e=1&e2e_survival_ko=1`);
  await page.locator('#boot').waitFor({ state: 'detached', timeout: 45000 }).catch(() => {});
  await page.waitForTimeout(10000);
  await page.locator('#glcanvas').focus();
  const frames = n => page.evaluate(n => new Promise(done => { const step = i => (i ? requestAnimationFrame(() => step(i - 1)) : done()); step(n); }), n);
  const state = () => page.evaluate(() => { try { return JSON.parse(window.__ume_state || 'null'); } catch { return null; } });
  const key = async (k, wait = 800) => { await page.keyboard.down(k); await frames(2); await page.keyboard.up(k); await frames(4); await page.waitForTimeout(wait); };
  const until = async (fn, ms, what) => {
    const end = Date.now() + ms;
    while (Date.now() < end) {
      if (await fn()) return true;
      await page.waitForTimeout(150);
    }
    problems.push(`timeout waiting for ${what}`);
    return false;
  };
  await key('Enter', 1500);
  if ((await state())?.screen !== 'menu') problems.push(`expected menu after title, got ${(await state())?.screen}`);
  for (let guard = 0; guard < 12; guard++) {
    const s = await state();
    if (s?.screen === 'menu' && s.menu_cur === 2) break;
    await key('ArrowDown', 200);
  }
  if ((await state())?.menu_cur !== 2) problems.push(`could not select Survival in the menu, cur=${(await state())?.menu_cur}`);
  await snap('survival-menu');
  await key('Enter', 1200);
  if (!await until(async () => (await state())?.screen === 'select', 5000, 'select screen')) { await browser.close(); server.close(); console.error(`SURVIVAL SMOKE FAILED\n${problems.join('\n')}`); process.exit(1); }
  await snap('survival-select');
  await key('Enter', 1200);
  if (!await until(async () => (await state())?.screen === 'stages', 5000, 'stage select')) { await browser.close(); server.close(); console.error(`SURVIVAL SMOKE FAILED\n${problems.join('\n')}`); process.exit(1); }
  await snap('survival-stages');
  await key('Enter', 1200);
  const round2 = async () => {
    const s = await state();
    if (s?.screen === 'vs') await key('Enter', 300);
    return s?.screen === 'fight' && s.survival?.round === 2 && Array.isArray(s.fighters) && s.fighters.some(f => f.side === 0);
  };
  const reached = await until(round2, 90000, 'round 2 fight after the round 1 win');
  if (reached) {
    await snap('survival-round2');
    const s = await state();
    const p1 = s.fighters.find(f => f.side === 0);
    const ratio = p1 ? p1.life / p1.max : 0;
    if (s.survival.life < 0.65 || s.survival.life > 0.75) problems.push(`carried survival life should be ~70% after 35% + 35%, got ${s.survival.life}`);
    if (!(ratio > 0.4 && ratio < 0.99)) problems.push(`round 2 P1 life bar must start below 100% and near 70%, got ${(ratio * 100).toFixed(0)}%`);
    console.log(`SURVIVAL CARRY round=${s.survival.round} carried=${(s.survival.life * 100).toFixed(0)}% p1=${(ratio * 100).toFixed(0)}%`);
  }
  await browser.close(); server.close();
  if (problems.length) { console.error(`SURVIVAL SMOKE FAILED\n${problems.join('\n')}`); process.exit(1); }
  console.log('SURVIVAL SMOKE OK');
})().catch(e => { console.error('SCRIPT FAIL', e); process.exit(2); });
