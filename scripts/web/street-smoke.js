const fs = require('fs'), path = require('path');
const { staticServer } = require('./smoke-server');
const { chromium, devices } = require('playwright');

const dir = path.resolve(process.argv[2] || path.join(__dirname, '..', '..', 'web', 'dist'));
const phone = process.env.STREET_DEVICE;
const shotDir = process.env.WEB_SMOKE_SHOTS;
const tag = (phone || 'keyboard').toLowerCase().replace(/[^a-z0-9]+/g, '-');
const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.json': 'application/json', '.webmanifest': 'application/manifest+json', '.png': 'image/png', '.zip': 'application/zip' };
const server = staticServer(dir, types);
const checks = [];

(async () => {
  await new Promise(ok => server.listen(0, '127.0.0.1', ok));
  const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader', '--autoplay-policy=no-user-gesture-required'] });
  const ctx = await browser.newContext(phone ? { ...devices[phone] } : { viewport: { width: 1280, height: 720 } });
  const page = await ctx.newPage();
  const cdp = await ctx.newCDPSession(page);
  const problems = [];
  page.on('pageerror', e => problems.push(`pageerror: ${e.message}`));
  page.on('console', m => { if (/panicked|PanicHookInfo|unreachable executed/.test(m.text())) problems.push(`panic: ${m.text().slice(0, 200)}`); });
  if (shotDir) fs.mkdirSync(shotDir, { recursive: true });

  const wait = ms => page.waitForTimeout(ms);
  const state = () => page.evaluate(() => { try { return JSON.parse(window.__ume_state); } catch { return null; } });
  const hero = async () => (await state()).fighters.find(f => f.side === 0);
  const frames = n => page.evaluate(n => new Promise(done => { const step = i => (i ? requestAnimationFrame(() => step(i - 1)) : done()); step(n); }), n);
  const ok = (name, cond, detail = '') => { checks.push(`${cond ? 'PASS' : 'FAIL'} ${name}${detail ? ` (${detail})` : ''}`); if (!cond) throw new Error(`${name} ${detail}`); };
  const until = async (name, fn, ms = 60000) => {
    const end = Date.now() + ms;
    while (Date.now() < end) { const v = await fn(); if (v) return v; await wait(60); }
    throw new Error(`timeout: ${name}; state=${JSON.stringify(await state())?.slice(0, 400)}`);
  };
  const shot = async name => { if (shotDir) await page.screenshot({ path: path.join(shotDir, `street-${tag}-${name}.png`) }); };
  const middle = async sel => { const b = await page.locator(sel).first().boundingBox(); return [b.x + b.width / 2, b.y + b.height / 2, b.width / 2]; };
  const touch = (type, pts) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: pts.map(([x, y]) => ({ x, y, id: 1, radiusX: 6, radiusY: 6, force: 1 })) });
  const button = label => middle(`#vp-right .vp-hit:text-is("${label}")`);
  const stick = async dy => { const [x, y, r] = await middle('#vp-base'); return [x, y + dy * r]; };
  const spot = { up: () => stick(-0.9), down: () => stick(0.9), jump: () => button('JUMP'), dodge: () => button('DODGE'), ok: () => button('OK') };
  const keys = { up: 'ArrowUp', down: 'ArrowDown', jump: 'z', dodge: 'x', ok: 'Enter' };
  const press = async what => (phone ? touch('touchStart', [await spot[what]()]) : page.keyboard.down(keys[what]));
  const release = what => (phone ? touch('touchEnd', []) : page.keyboard.up(keys[what]));
  const tap = async what => { await press(what); await frames(2); await release(what); await frames(2); };
  const free = () => until('hero in control', async () => { const f = await hero(); return f && f.y === 0 && f.state < 40 && f; });
  const attempt = async (name, move) => {
    for (let go = 0; go < 4; go++) { await free(); if (await move()) return ok(name, true, `try ${go + 1}`); await wait(400); }
    ok(name, false, JSON.stringify(await hero()));
  };

  await page.goto(`http://127.0.0.1:${server.address().port}/index.html?e2e=god`);
  await page.locator('#boot').waitFor({ state: 'detached', timeout: 90000 }).catch(() => {});
  await until('title screen', async () => (await state())?.screen === 'title');
  await wait(1500);
  if (!phone) await page.locator('#glcanvas').focus();
  const deadline = Date.now() + 180000;
  while ((await state()).screen !== 'fight' && Date.now() < deadline) { await tap('ok'); await wait(1200); }
  const opening = await state();
  ok('story fight opens', opening.screen === 'fight' && !!opening.story, opening.screen);
  await until('round running', async () => {
    const now = await state();
    if (now.paused) { await tap('ok'); await wait(600); }
    return !now.paused && now.clock?.round_state === 2;
  });
  if (phone) {
    const pad = await page.evaluate(() => {
      const rects = [...document.querySelectorAll('#vp-right .vp-hit, #vp-base')].map(e => e.getBoundingClientRect()).filter(b => b.width);
      const apart = rects.every((a, i) => rects.every((b, j) => i >= j || a.left >= b.right - 1 || b.left >= a.right - 1 || a.top >= b.bottom - 1 || b.top >= a.bottom - 1));
      return { count: rects.length, apart, inside: rects.every(b => b.left >= 0 && b.top >= 0 && b.right <= innerWidth + 0.5 && b.bottom <= innerHeight + 0.5) };
    });
    ok('the street pad fits the screen', pad.count === 16 && pad.apart && pad.inside, JSON.stringify(pad));
  }
  await shot('start');

  await attempt('one tap up takes a step up the street', async () => {
    const from = (await hero()).lane;
    await tap('up');
    await wait(500);
    const now = await hero();
    return now.lane <= from - 7.5 && now.y === 0;
  });
  await shot('up');
  await attempt('holding down keeps walking without crouching', async () => {
    const from = (await hero()).lane;
    await press('down');
    const seen = [];
    for (let i = 0; i < 14; i++) { await wait(60); seen.push(await hero()); }
    await release('down');
    return seen[13].lane >= from + 12 && seen.every(f => f.state < 10 || f.state > 12);
  });
  await shot('down');
  await attempt('the jump button jumps', async () => {
    await press('jump');
    let top = 0;
    for (let i = 0; i < 14; i++) { await wait(50); top = Math.min(top, (await hero()).y); }
    await shot('jump');
    await release('jump');
    return top < -20;
  });
  await attempt('the dodge hops across the street', async () => {
    const from = (await hero()).lane;
    await tap('dodge');
    await wait(400);
    return Math.abs((await hero()).lane - from) > 12;
  });
  ok('no page errors', problems.length === 0, problems.join(' | '));
  console.log(checks.join('\n'));
  console.log(`WEB STREET OK ${tag}`);
  await browser.close();
  server.close();
})().catch(e => {
  console.log(checks.join('\n'));
  console.error(`WEB STREET FAILED ${tag}:`, e.message);
  server.close();
  process.exit(1);
});
