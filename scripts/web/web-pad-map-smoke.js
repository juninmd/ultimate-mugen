const fs = require('fs'), path = require('path'), zlib = require('zlib');
const { staticServer } = require('./smoke-server');
const { chromium } = require('playwright');
const dir = path.resolve(process.argv[2] || path.join(__dirname, '..', '..', 'web', 'dist'));
const shotDir = process.env.WEB_SMOKE_SHOTS;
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
const ROWS = [
  ['move', 160, 36, 0], ['punch', 196, 48, 0], ['kick', 244, 48, 0], ['special', 292, 36, 2048],
  ['super', 328, 36, 2048 | 4096], ['awaken', 364, 36, 16384], ['guard', 400, 36, 0],
  ['charge', 436, 36, 1024], ['tag', 472, 36, 16384], ['taunt', 508, 36, 0], ['pause', 544, 36, 0],
];
const rowGold = img => Object.fromEntries(ROWS.map(([name, y, h]) => [name, goldIn(img, 50, y + 4, 54, y + h - 6)]));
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
  await page.addInitScript(() => {
    localStorage.setItem('ume.onboarding-done', '1');
    const buttons = Array.from({ length: 16 }, () => ({ pressed: false, value: 0 }));
    const pad = { connected: false, id: 'Xbox Wireless Controller', index: 0, mapping: 'standard', axes: [0, 0, 0, 0], buttons, timestamp: 0 };
    window.__fakePad = pad;
    const getGamepads = () => [pad];
    try { Object.defineProperty(navigator, 'getGamepads', { configurable: true, value: getGamepads }); }
    catch (e) { Object.defineProperty(Navigator.prototype, 'getGamepads', { configurable: true, value: getGamepads }); }
    if (navigator.getGamepads !== getGamepads) Object.defineProperty(Navigator.prototype, 'getGamepads', { configurable: true, value: getGamepads });
  });
  await page.goto(`http://127.0.0.1:${server.address().port}/index.html?e2e=1`);
  await page.locator('#boot').waitFor({ state: 'detached', timeout: 45000 }).catch(() => {});
  await page.waitForTimeout(10000);
  await page.locator('#glcanvas').focus();
  const frames = n => page.evaluate(n => new Promise(done => { const step = i => (i ? requestAnimationFrame(() => step(i - 1)) : done()); step(n); }), n);
  const key = async (k, wait = 800) => { await page.keyboard.down(k); await frames(2); await page.keyboard.up(k); await frames(3); await page.waitForTimeout(wait); };
  const screen = () => page.evaluate(() => JSON.parse(window.__ume_state || 'null')?.screen);
  const setPad = async (buttons, axes = [0, 0]) => {
    await page.evaluate(({ buttons, axes }) => {
      const pad = window.__fakePad;
      pad.connected = true;
      pad.axes = [...axes, 0, 0];
      pad.buttons.forEach((b, i) => { const on = buttons.includes(i); b.pressed = on; b.value = on ? 1 : 0; });
    }, { buttons, axes });
    await frames(10);
    await page.waitForTimeout(120);
  };
  const state = () => page.evaluate(() => window.ume_gp_state(0));
  await key('Enter', 1600);
  for (let i = 0; i < 7; i++) await key('ArrowDown', 250);
  await key('Enter', 1500);
  await key('ArrowRight', 500);
  await key('ArrowRight', 500);
  for (let i = 0; i < 2; i++) await key('ArrowDown', 350);
  await key('Enter', 1400);
  if ((await screen()) !== 'controls') problems.push(`expected the controls screen, got ${await screen()}`);
  await frames(12);
  await setPad([]);
  const cases = [
    { name: 'pad-start', buttons: [9], bits: 2048, lit: ['special'], dark: ['charge'] },
    { name: 'pad-select', buttons: [8], bits: 16384, lit: ['awaken', 'tag'], dark: ['special'] },
    { name: 'pad-super', buttons: [8, 9], bits: 2048 | 4096, lit: ['super', 'special'], dark: ['awaken'] },
    { name: 'pad-r3', buttons: [11], bits: 1024, lit: ['charge'], dark: ['special', 'awaken'] },
  ];
  const report = [];
  for (const c of cases) {
    await setPad(c.buttons);
    const bits = await state();
    const gold = rowGold(readPng(await snap(c.name)));
    report.push(`${c.name}: bits=${bits} ${JSON.stringify(gold)}`);
    if (bits !== c.bits) problems.push(`${c.name}: expected bits ${c.bits}, got ${bits}`);
    for (const row of c.lit) if ((gold[row] || 0) < 30) problems.push(`${c.name}: ${row} row did not light (gold ${gold[row] || 0})`);
    for (const row of c.dark) if ((gold[row] || 0) >= 10) problems.push(`${c.name}: ${row} row lit unexpectedly (gold ${gold[row]})`);
  }
  await setPad([10, 11]);
  const both = await state();
  if (both !== 16384) problems.push(`pad-l3-r3: expected bits 16384, got ${both}`);
  await setPad([], [1, -1]);
  const axis = await state();
  const axisGold = rowGold(readPng(await snap('pad-stick')));
  if (axis !== (1 | 8)) problems.push(`pad-stick: expected up+right bits 9, got ${axis}`);
  if ((axisGold.move || 0) < 30) problems.push(`pad-stick: move row did not light (gold ${axisGold.move || 0})`);
  report.push(`pad-l3-r3: bits=${both}`, `pad-stick: bits=${axis} move=${axisGold.move}`);
  console.log(report.join('\n'));
  await browser.close(); server.close();
  if (problems.length) { console.error(`PAD MAP SMOKE FAILED\n${problems.join('\n')}`); process.exit(1); }
  console.log('PAD MAP SMOKE OK');
})().catch(e => { console.error(e); process.exit(2); });
