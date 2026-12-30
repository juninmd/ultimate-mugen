// HUD opacity smoke: opens Settings -> Accessibility, drops HUD opacity to 30%, starts a CPU fight and checks the live HUD frame.
// Usage: node scripts/web/hud-opacity-smoke.js [web/dist]   (WEB_SMOKE_SHOTS=<dir> keeps the screenshots)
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
  const key = async (k, wait = 800) => { await page.keyboard.down(k); await frames(2); await page.keyboard.up(k); await frames(3); await page.waitForTimeout(wait); };
  const screen = () => page.evaluate(() => JSON.parse(window.__ume_state || 'null')?.screen);
  await key('Enter', 1600);
  for (let i = 0; i < 7; i++) await key('ArrowDown', 250);
  await key('Enter', 1500);
  for (let i = 0; i < 5; i++) await key('ArrowRight', 350);
  for (let i = 0; i < 7; i++) await key('ArrowDown', 350);
  await frames(6);
  const full = await snap('settings-hud-opacity-100');
  await key('ArrowRight', 800);
  const dim = await snap('settings-hud-opacity-30');
  const tweaks = await page.evaluate(() => localStorage.getItem('ume.tweaks.toml') || '');
  if (!/hud_opacity\s*=\s*0\.3/.test(tweaks)) problems.push(`hud_opacity was not saved as 0.3: ${tweaks.slice(0, 200)}`);
  if (Buffer.compare(full, dim) === 0) problems.push('changing HUD opacity did not repaint the settings screen');
  await key('Escape', 1400);
  for (let i = 0; i < 4; i++) await key('ArrowUp', 250);
  await key('Enter', 1500);
  await key('Enter', 1500);
  await key('Enter', 1500);
  await key('Enter', 800);
  for (let attempt = 0; attempt < 4; attempt++) {
    const state = await page.evaluate(() => JSON.parse(window.__ume_state || 'null'));
    if (state?.screen === 'fight' && state.clock?.round_state === 2) break;
    await key('Enter', 800);
  }
  await page.waitForFunction(() => {
    const state = JSON.parse(window.__ume_state || 'null');
    return state?.screen === 'fight' && state.clock?.round_state === 2;
  }, null, { timeout: 90000 });
  await page.waitForTimeout(2500);
  const fight = await snap('fight-hud-opacity-30');
  if (!fight || fight.length < 1000) problems.push('fight screenshot is missing or empty');
  await browser.close(); server.close();
  if (problems.length) { console.error(`HUD OPACITY SMOKE FAILED\n${problems.join('\n')}`); process.exit(1); }
  console.log('HUD OPACITY SMOKE OK');
})().catch(e => { console.error(e); process.exit(2); });
