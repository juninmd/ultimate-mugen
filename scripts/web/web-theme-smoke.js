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
  const key = async (k, wait = 700) => {
    await page.keyboard.down(k);
    await page.waitForTimeout(120);
    await frames(2);
    await page.keyboard.up(k);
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
  const tweaks = () => page.evaluate(() => localStorage.getItem('ume.tweaks.toml') || '');

  await key('Enter', 1200);
  await until(async () => (await state())?.screen === 'menu', 5000, 'main menu');
  for (let i = 0; i < 16; i++) {
    const s = await state();
    if (s?.screen === 'menu' && s.menu_cur === 7) break;
    await key('ArrowDown', 250);
  }
  await key('Enter', 1000);
  await until(async () => (await state())?.screen === 'settings', 5000, 'settings screen');
  await key('ArrowLeft', 900);
  const before = await tweaks();
  if (!before.includes('[theme]')) problems.push(`default tweaks.toml missing [theme]: ${before.slice(0, 120)}`);
  await snap('theme-web-1-tab');

  await key('ArrowDown', 300);
  await key('ArrowRight', 900);
  const emerald = await tweaks();
  if (!emerald.includes('preset = "emerald"')) problems.push(`preset did not cycle to emerald: ${emerald.slice(0, 200)}`);
  if (/^\s*(background|accent|title|info|muted|text|glow_\w+|life|life_low|damage|p1_tint|p2_tint)\s*=/m.test(emerald)) {
    problems.push('stale theme colour overrides survived the emerald preset');
  }
  await key('ArrowRight', 900);
  const sunset = await tweaks();
  if (!sunset.includes('preset = "sunset"')) problems.push(`preset did not cycle to sunset: ${sunset.slice(0, 200)}`);
  await snap('theme-web-2-sunset');

  await key('ArrowDown', 300);
  await key('ArrowRight', 900);
  const accent = await tweaks();
  if (!accent.includes('preset = "sunset"') || !accent.includes('accent = "#5c7cff"')) {
    problems.push(`accent swatch did not persist with the preset: ${accent.slice(0, 260)}`);
  }
  await snap('theme-web-3-accent');

  await page.reload();
  await page.locator('#boot').waitFor({ state: 'detached', timeout: 45000 }).catch(() => {});
  await page.waitForTimeout(4000);
  const persisted = await tweaks();
  if (!persisted.includes('preset = "sunset"') || !persisted.includes('accent = "#5c7cff"')) {
    problems.push('theme did not survive a reload');
  }
  await browser.close(); server.close();
  if (problems.length) { console.error(`WEB THEME SMOKE FAILED\n${problems.join('\n')}`); process.exit(1); }
  console.log('WEB THEME SMOKE OK');
})().catch(e => { console.error('SCRIPT FAIL', e); process.exit(2); });
