// Stage loading smoke: holds back every backdrop animation frame and checks that the fight still opens on the still backdrop,
// then lets the frames through and checks that the backdrop starts moving during the fight.
// Usage: node scripts/web/stage-load-smoke.js [web/dist]   (STAGE=<index>, WEB_SMOKE_SHOTS=<dir> keeps the screenshots)
const fs = require('fs'), http = require('http'), path = require('path');
const { staticServer } = require('./smoke-server');
const { chromium } = require('playwright');
const dir = path.resolve(process.argv[2] || path.join(__dirname, '..', '..', 'web', 'dist'));
const shots = process.env.WEB_SMOKE_SHOTS;
const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.json': 'application/json', '.webmanifest': 'application/manifest+json', '.png': 'image/png' };
const files = staticServer(dir, types);
const held = [];
let open = false;
const server = http.createServer((request, response) => {
  const pass = () => files.emit('request', request, response);
  if (open || !request.url.includes('/stages/animation/')) pass();
  else held.push(pass);
});

(async () => {
  if (shots) fs.mkdirSync(shots, { recursive: true });
  await new Promise(ok => server.listen(0, '127.0.0.1', ok));
  const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader', '--autoplay-policy=no-user-gesture-required'] });
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
  const problems = [];
  page.on('pageerror', e => { if (!/register_plugin/.test(e.message)) problems.push(`pageerror: ${e.message}`); });
  page.on('console', m => { if (/panicked|PanicHookInfo/.test(m.text())) problems.push(`console: ${m.text().slice(0, 200)}`); });
  const until = (what, ready, timeout) => page.waitForFunction(ready, null, { timeout }).then(() => true, () => { problems.push(what); return false; });
  const snap = async name => { if (shots) await page.screenshot({ path: path.join(shots, `${name}.png`) }); };
  await page.goto(`http://127.0.0.1:${server.address().port}/index.html?e2e=1&modo=watch&luta=1&p1=kfm&p2=kfm&cenario=${process.env.STAGE || 22}`);
  await until('the versus screen never came up', () => ['vs', 'fight'].includes(JSON.parse(window.__ume_state || '{}').screen), 60000);
  const opened = await until('the fight waited for the backdrop animation', () => JSON.parse(window.__ume_state || '{}').screen === 'fight', 20000);
  if (opened) {
    await page.waitForTimeout(3000);
    await snap('01-still');
    const early = await page.evaluate(() => JSON.parse(window.__ume_state).loop_frames);
    if (early !== 0) problems.push(`the frames were held back, but ${early} are in use`);
    if (held.length < 4) problems.push(`the frames must be asked for together, got ${held.length} requests`);
  }
  open = true;
  held.splice(0).forEach(pass => pass());
  if (opened && await until('the backdrop never started moving', () => JSON.parse(window.__ume_state).loop_frames >= 8, 30000)) await snap('02-moving');
  await browser.close();
  server.close();
  if (problems.length) { console.error(`STAGE LOAD SMOKE FAILED\n${problems.join('\n')}`); process.exit(1); }
  console.log('STAGE LOAD SMOKE OK');
})().catch(e => { console.error('SCRIPT FAIL', e); process.exit(2); });
