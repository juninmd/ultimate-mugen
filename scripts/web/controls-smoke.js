// Controls guide smoke: opens Settings -> Controls guide, checks the live tester highlights the attack row when keys are held.
// Usage: node scripts/web/controls-smoke.js [web/dist]   (WEB_SMOKE_SHOTS=<dir> keeps the screenshots, CONTROLS_MOBILE=1 uses a phone viewport)
const fs = require('fs'), path = require('path'), zlib = require('zlib');
const { staticServer } = require('./smoke-server');
const { chromium } = require('playwright');
const dir = path.resolve(process.argv[2] || path.join(__dirname, '..', '..', 'web', 'dist'));
const shotDir = process.env.WEB_SMOKE_SHOTS;
const mobile = process.env.CONTROLS_MOBILE === '1';
const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.json': 'application/json', '.webmanifest': 'application/manifest+json', '.zip': 'application/zip', '.png': 'image/png' };
const readPng = buf => {
  let pos = 8, width = 0, height = 0, bpp = 4; const idat = [];
  while (pos < buf.length) { const len = buf.readUInt32BE(pos), type = buf.toString('ascii', pos + 4, pos + 8); const data = buf.subarray(pos + 8, pos + 8 + len); if (type === 'IHDR') { width = data.readUInt32BE(0); height = data.readUInt32BE(4); bpp = data[9] === 6 ? 4 : 3; } if (type === 'IDAT') idat.push(data); pos += 12 + len; }
  const raw = zlib.inflateSync(Buffer.concat(idat)), stride = width * bpp, out = Buffer.alloc(stride * height);
  for (let y = 0; y < height; y++) {
    const f = raw[y * (stride + 1)], src = raw.subarray(y * (stride + 1) + 1, (y + 1) * (stride + 1));
    for (let x = 0; x < stride; x++) {
      const a = x >= bpp ? out[y * stride + x - bpp] : 0, b = y ? out[(y - 1) * stride + x] : 0, c = x >= bpp && y ? out[(y - 1) * stride + x - bpp] : 0;
      const p = a + b - c, pa = Math.abs(p - a), pb = Math.abs(p - b), pc = Math.abs(p - c);
      const pred = f === 0 ? 0 : f === 1 ? a : f === 2 ? b : f === 3 ? (a + b) >> 1 : pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
      out[y * stride + x] = (src[x] + pred) & 255;
    }
  }
  return { width, height, bpp, data: out };
};
const goldIn = (img, x0, y0, x1, y1) => {
  let n = 0;
  for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) {
    const i = (y * img.width + x) * img.bpp;
    if (img.data[i] > 180 && img.data[i + 1] > 130 && img.data[i + 2] < 130) n++;
  }
  return n;
};
const server = staticServer(dir, types);
(async () => {
  await new Promise(ok => server.listen(0, '127.0.0.1', ok));
  const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader'] });
  const page = mobile
    ? await browser.newPage({ viewport: { width: 844, height: 390 }, hasTouch: true, isMobile: true, deviceScaleFactor: 2 })
    : await browser.newPage({ viewport: { width: 1280, height: 720 } });
  const problems = [];
  page.on('pageerror', e => { if (!/register_plugin/.test(e.message)) problems.push(`pageerror: ${e.message.slice(0, 200)}`); });
  page.on('console', m => { if (/panicked|PanicHookInfo|unreachable executed/.test(m.text())) problems.push(`console: ${m.text().slice(0, 300)}`); });
  const snap = async name => {
    const buf = await page.screenshot();
    if (shotDir) { fs.mkdirSync(shotDir, { recursive: true }); fs.writeFileSync(path.join(shotDir, `${name}.png`), buf); }
    return buf;
  };
  await page.addInitScript(() => localStorage.setItem('ume.onboarding-done', '1'));
  await page.goto(`http://127.0.0.1:${server.address().port}/index.html?e2e=1${mobile ? '&touch=1' : ''}`);
  await page.locator('#boot').waitFor({ state: 'detached', timeout: 45000 }).catch(() => {});
  await page.waitForTimeout(10000);
  await page.locator('#glcanvas').focus();
  const frames = n => page.evaluate(n => new Promise(done => { const step = i => (i ? requestAnimationFrame(() => step(i - 1)) : done()); step(n); }), n);
  const key = async (k, wait = 800) => { await page.keyboard.down(k); await frames(2); await page.keyboard.up(k); await frames(3); await page.waitForTimeout(wait); };
  const screen = () => page.evaluate(() => JSON.parse(window.__ume_state || 'null')?.screen);
  await key('Enter', 1600);
  for (let i = 0; i < 7; i++) await key('ArrowDown', 250);
  await key('Enter', 1500);
  await key('ArrowRight', 500);
  await key('ArrowRight', 500);
  const downs = mobile ? 1 : 2;
  for (let i = 0; i < downs; i++) await key('ArrowDown', 350);
  await key('Enter', 1400);
  if ((await screen()) !== 'controls') problems.push(`expected the controls screen, got ${await screen()}`);
  await frames(12);
  const base = await snap(mobile ? 'controls-mobile' : 'controls');
  if (!mobile) {
    await page.keyboard.down('KeyQ');
    await page.keyboard.down('KeyE');
    await frames(8);
    const lit = await snap('controls-live');
    await page.keyboard.up('KeyQ');
    await page.keyboard.up('KeyE');
    const before = goldIn(readPng(base), 250, 205, 430, 248);
    const after = goldIn(readPng(lit), 250, 205, 430, 248);
    console.log('live highlight gold pixels', before, '->', after);
    if (after < before + 40) problems.push(`holding Q and E must highlight the punch keys (gold pixels ${before} -> ${after})`);
  }
  await browser.close(); server.close();
  if (problems.length) { console.error(`CONTROLS SMOKE FAILED\n${problems.join('\n')}`); process.exit(1); }
  console.log('CONTROLS SMOKE OK');
})().catch(e => { console.error(e); process.exit(2); });
