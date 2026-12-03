const fs = require('fs'), path = require('path');
const { staticServer } = require('./smoke-server');
const { chromium } = require('playwright');
const dir = path.resolve(process.argv[2] || path.join(__dirname, '..', '..', 'web', 'dist'));
const shotDir = process.env.WEB_SMOKE_SHOTS;
const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.json': 'application/json', '.webmanifest': 'application/manifest+json', '.zip': 'application/zip' };
const server = staticServer(dir, types);
const bandLuminance = (page, buffer) => page.evaluate(async base64 => {
  const bitmap = await createImageBitmap(await (await fetch(`data:image/png;base64,${base64}`)).blob());
  const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
  const ctx = canvas.getContext('2d');
  ctx.drawImage(bitmap, 0, 0);
  const y0 = Math.floor(bitmap.height * 0.8), y1 = Math.floor(bitmap.height * 1.0);
  const data = ctx.getImageData(0, y0, bitmap.width, y1 - y0).data;
  let sum = 0;
  for (let i = 0; i < data.length; i += 4) sum += (data[i] + data[i + 1] + data[i + 2]) / 3;
  return sum / (data.length / 4);
}, buffer.toString('base64'));
(async () => {
  await new Promise(ok => server.listen(0, '127.0.0.1', ok));
  const url = `http://127.0.0.1:${server.address().port}/index.html?e2e=1`;
  const b = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader'] });
  const p = await b.newPage({ viewport: { width: 1280, height: 720 } });
  const problems = [];
  const stripRequests = [];
  p.on('request', r => { if (/\/assets\/stages\/story\/[^/]+\.png$/.test(new URL(r.url()).pathname)) stripRequests.push(r.url()); });
  p.on('pageerror', e => { if (!/register_plugin/.test(e.message)) problems.push(`pageerror: ${e.message}`); });
  p.on('console', m => { if (/panicked|PanicHookInfo/.test(m.text())) problems.push(`console: ${m.text().slice(0, 200)}`); });
  await p.goto(url);
  await p.locator('#boot').waitFor({ state: 'detached', timeout: 45000 }).catch(() => {});
  await p.waitForTimeout(12000);
  await p.locator('#glcanvas').focus();
  if (shotDir) fs.mkdirSync(shotDir, { recursive: true });
  const frames = n => p.evaluate(n => new Promise(done => { const step = i => (i ? requestAnimationFrame(() => step(i - 1)) : done()); step(n); }), n);
  const key = async (k, wait = 1000) => { await p.keyboard.down(k); await frames(2); await p.keyboard.up(k); await frames(5); await p.waitForTimeout(wait); };
  await key('Enter');
  await key('Enter', 1500);
  await key('Enter', 1500);
  const deadline = Date.now() + 120000;
  while (!stripRequests.length && Date.now() < deadline) { await key('Enter', 2000); }
  if (!stripRequests.length) problems.push('story strip was never requested');
  await p.waitForTimeout(25000);
  let shot, mean = 0;
  const paintDeadline = Date.now() + 90000;
  do {
    if (shot) await p.waitForTimeout(5000);
    shot = await p.screenshot();
    mean = await bandLuminance(p, shot);
  } while (mean < 12 && Date.now() < paintDeadline);
  if (shotDir) fs.writeFileSync(path.join(shotDir, process.env.WEB_SMOKE_NAME || 'story-fight.png'), shot);
  const state = await p.evaluate(() => { try { return JSON.parse(globalThis.__ume_state || 'null'); } catch { return null; } });
  if (!state || state.screen !== 'fight' || !state.objects || state.objects.breakables < 1) problems.push(`story fight has no breakable objects (${JSON.stringify(state && { screen: state.screen, objects: state.objects })})`);
  await b.close(); server.close();
  if (mean < 12) problems.push(`story stage background is black (mean luminance ${mean.toFixed(1)})`);
  if (problems.length) { console.error('WEB STORY SMOKE FAILED\n' + problems.join('\n')); process.exit(1); }
  console.log(`WEB STORY SMOKE OK background luminance ${mean.toFixed(1)}`);
})().catch(e => { console.error('SCRIPT FAIL', e); process.exit(2); });