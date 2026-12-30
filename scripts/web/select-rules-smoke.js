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
  await page.goto(`http://127.0.0.1:${server.address().port}/index.html?e2e=1`);
  await page.locator('#boot').waitFor({ state: 'detached', timeout: 45000 }).catch(() => {});
  await page.waitForTimeout(10000);
  await page.locator('#glcanvas').focus();
  const frames = n => page.evaluate(n => new Promise(done => { const step = i => (i ? requestAnimationFrame(() => step(i - 1)) : done()); step(n); }), n);
  const state = () => page.evaluate(() => { try { return JSON.parse(window.__ume_state || 'null'); } catch { return null; } });
  const key = async (k, wait = 700) => { await page.keyboard.down(k); await frames(2); await page.keyboard.up(k); await frames(4); await page.waitForTimeout(wait); };
  const click = async (x, y, wait = 350) => {
    await page.mouse.move(x, y);
    await frames(2);
    await page.mouse.down();
    await frames(2);
    await page.mouse.up();
    await frames(4);
    await page.waitForTimeout(wait);
  };
  const until = async (fn, ms, what) => {
    const end = Date.now() + ms;
    while (Date.now() < end) {
      if (await fn()) return true;
      await page.waitForTimeout(150);
    }
    problems.push(`timeout waiting for ${what}`);
    return false;
  };

  await key('Enter', 1400);
  if ((await state())?.screen !== 'menu') problems.push(`expected menu after title, got ${(await state())?.screen}`);
  for (let guard = 0; guard < 12; guard++) {
    const s = await state();
    if (s?.screen === 'menu' && s.menu_cur === 3) break;
    await key('ArrowDown', 200);
  }
  await key('Enter', 1200);
  await until(async () => (await state())?.screen === 'select', 6000, 'character select');
  await snap('select-rules-1-chip');

  await click(605, 221);
  await snap('select-rules-2-sheet');
  await click(850, 186);
  await click(850, 186);
  await click(850, 306);
  await snap('select-rules-3-changed');
  const saved = await page.evaluate(() => localStorage.getItem('ume.ultimate-mugen.cfg') || '');
  if (!/round_time=2/.test(saved)) problems.push(`round time not saved in config: ${saved.slice(0, 200)}`);
  if (!/life=3/.test(saved)) problems.push(`life setting not saved in config: ${saved.slice(0, 200)}`);
  await key('Enter', 400);
  if ((await state())?.screen !== 'select') problems.push('closing the rules sheet left the select screen');

  await key('Enter', 700);
  await key('Enter', 700);
  await until(async () => (await state())?.screen === 'stages', 6000, 'stage select');
  await snap('select-rules-4-stages');
  await key('Enter', 600);
  for (let guard = 0; guard < 60; guard++) {
    const s = await state();
    if (s?.screen === 'fight' && s.clock?.round_state === 2) break;
    if (s?.screen === 'vs') await key('Enter', 600);
    else await page.waitForTimeout(500);
  }
  const reached = await until(async () => {
    const s = await state();
    return s?.screen === 'fight' && s.clock?.round_state === 2 && Array.isArray(s.fighters) && s.fighters.some(f => f.side === 0);
  }, 30000, 'fight after applying rules');
  if (reached) {
    await snap('select-rules-5-fight');
    const s = await state();
    const p1 = s.fighters.find(f => f.side === 0);
    if (!p1) problems.push('missing P1 fighter in state');
    else if (Math.abs(p1.max - 1500) > 1) problems.push(`expected P1 max life 1500 from 150%, got ${p1.max}`);
    if (!(s.clock.timer <= 1800 && s.clock.timer > 900)) problems.push(`expected 30 s round timer (<=1800 ticks), got ${s.clock.timer}`);
    console.log(`SELECT RULES timer=${s.clock.timer} p1_max=${p1?.max}`);
  }
  await browser.close(); server.close();
  if (problems.length) { console.error(`SELECT RULES SMOKE FAILED\n${problems.join('\n')}`); process.exit(1); }
  console.log('SELECT RULES SMOKE OK');
})().catch(e => { console.error('SCRIPT FAIL', e); process.exit(2); });
