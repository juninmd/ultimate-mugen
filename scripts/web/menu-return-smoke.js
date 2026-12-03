const fs = require('fs'), path = require('path');
const { staticServer } = require('./smoke-server');
const { chromium } = require('playwright');

const dir = path.resolve(process.argv[2] || path.join(__dirname, '..', '..', 'web', 'dist'));
const shotDir = process.env.WEB_SMOKE_SHOTS;
const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.json': 'application/json' };
const server = staticServer(dir, types);

(async () => {
  await new Promise(ok => server.listen(0, '127.0.0.1', ok));
  const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader'] });
  const page = await (await browser.newContext({ viewport: { width: 1280, height: 720 } })).newPage();
  const problems = [];
  page.on('pageerror', e => problems.push(e.message));
  page.on('console', m => { if (/panicked|unreachable executed/.test(m.text())) problems.push(m.text().slice(0, 200)); });
  const state = () => page.evaluate(() => { try { return JSON.parse(window.__ume_state); } catch { return null; } });
  const until = async (name, fn, ms = 40000) => {
    const end = Date.now() + ms;
    while (Date.now() < end) { const v = await fn(); if (v) return v; await page.waitForTimeout(100); }
    throw new Error(`timeout: ${name}`);
  };
  const tap = async key => { await page.keyboard.down(key); await page.waitForTimeout(90); await page.keyboard.up(key); await page.waitForTimeout(250); };
  await page.goto(`http://127.0.0.1:${server.address().port}/index.html?e2e=1`);
  await page.mouse.click(640, 360);
  await until('menu', async () => { const s = await state(); if (s && s.screen === 'menu') return true; await tap('Enter'); return false; });
  for (let i = 0; i < 3; i++) await tap('ArrowDown');
  const before = (await state()).menu_cur;
  await tap('Enter');
  await until('select', async () => (await state())?.screen === 'select');
  await tap('Escape');
  await until('menu again', async () => (await state())?.screen === 'menu');
  await page.waitForTimeout(600);
  const after = (await state()).menu_cur;
  if (shotDir) { fs.mkdirSync(shotDir, { recursive: true }); await page.screenshot({ path: path.join(shotDir, 'menu-return.png') }); }
  await browser.close(); server.close();
  const ok = before === 3 && after === 3 && !problems.length;
  console.log(`${ok ? 'PASS' : 'FAIL'} menu cursor before=${before} after=${after} problems=${problems.length}`);
  process.exit(ok ? 0 : 1);
})().catch(e => { console.error(e.message); process.exit(1); });
