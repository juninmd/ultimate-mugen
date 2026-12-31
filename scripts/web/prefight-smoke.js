const fs = require('fs'), path = require('path');
const { staticServer } = require('./smoke-server');
const { chromium } = require('playwright');
const dir = path.resolve(process.argv[2] || path.join(__dirname, '..', '..', 'web', 'dist'));
const shotDir = process.env.WEB_SMOKE_SHOTS;
const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.json': 'application/json', '.webmanifest': 'application/manifest+json', '.zip': 'application/zip' };
const server = staticServer(dir, types);
(async () => {
  await new Promise(ok => server.listen(0, '127.0.0.1', ok));
  const url = `http://127.0.0.1:${server.address().port}/index.html?e2e=1&e2e_prefight=1`;
  const b = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader'] });
  const p = await b.newPage({ viewport: { width: 1280, height: 720 }, hasTouch: true });
  const problems = [];
  p.on('pageerror', e => { if (!/register_plugin/.test(e.message)) problems.push(`pageerror: ${e.message}`); });
  p.on('console', m => { if (/panicked|PanicHookInfo/.test(m.text())) problems.push(`console: ${m.text().slice(0, 200)}`); });
  await p.goto(url);
  await p.locator('#boot').waitFor({ state: 'detached', timeout: 45000 }).catch(() => {});
  await p.waitForTimeout(12000);
  await p.locator('#glcanvas').focus();
  if (shotDir) fs.mkdirSync(shotDir, { recursive: true });
  const frames = n => p.evaluate(n => new Promise(done => { const step = i => (i ? requestAnimationFrame(() => step(i - 1)) : done()); step(n); }), n);
  const key = async (k, wait = 1000) => { await p.keyboard.down(k); await frames(2); await p.keyboard.up(k); await frames(5); await p.waitForTimeout(wait); };
  const state = () => p.evaluate(() => { try { return JSON.parse(globalThis.__ume_state || 'null'); } catch { return null; } });
  const shot = async name => { const buf = await p.screenshot(); if (shotDir) fs.writeFileSync(path.join(shotDir, name), buf); };
  await key('Enter');
  await key('Enter', 1500);
  await key('Enter', 1500);
  const deadline = Date.now() + 120000;
  let s = await state();
  while ((!s || s.screen !== 'story' || !s.story || s.story.stage !== 4) && Date.now() < deadline) { await p.waitForTimeout(1500); s = await state(); }
  if (!s || !s.story || s.story.stage !== 4) problems.push(`never reached the final boss intro (${JSON.stringify(s && { screen: s.screen, story: s.story })})`);
  if (!s?.story || s.story.wave < 1 || s.story.score < 1) problems.push('last-wave victory was not recorded');
  await p.waitForTimeout(1500);
  await shot('prefight-1-boss.png');
  await p.mouse.move(640, 512);
  await p.mouse.down();
  await frames(2);
  await p.waitForTimeout(120);
  await p.mouse.up();
  await p.waitForTimeout(800);
  await shot('prefight-2-hero.png');
  await key('Enter', 800);
  await key('Enter', 800);
  await shot('prefight-4-hero.png');
  await key('Enter', 800);
  await shot('prefight-mercy.png');
  s = await state();
  if (!s || s.screen !== 'story' || s.story.phase !== 'Intro') problems.push(`mercy choice did not follow the dialogue (${JSON.stringify(s && s.story)})`);
  await p.touchscreen.tap(896, 510);
  await p.waitForFunction(() => {
    const state = JSON.parse(globalThis.__ume_state || 'null');
    return state?.story?.mercy === false && state.story.helper_pending;
  }, null, { timeout: 5000 });
  await p.waitForTimeout(800);
  await shot('prefight-helper.png');
  await key('Enter', 800);
  const saved = await p.evaluate(() => JSON.parse(localStorage.getItem('ume.story-checkpoint.json') || 'null'));
  if (!saved || saved.mercy !== false || saved.prefight !== 4 || saved.wave < 1 || saved.helper !== 'Declined' || !Array.isArray(saved.pacts)) {
    problems.push(`final-boss decisions did not reach the checkpoint (${JSON.stringify(saved && { mercy: saved.mercy, prefight: saved.prefight, wave: saved.wave, helper: saved.helper })}`);
  }
  await key('Enter', 800);
  await p.waitForFunction(() => ['vs', 'fight'].includes(JSON.parse(globalThis.__ume_state || 'null')?.screen), null, { timeout: 90000 });
  await b.close(); server.close();
  if (problems.length) { console.error('WEB PREFIGHT SMOKE FAILED\n' + problems.join('\n')); process.exit(1); }
  console.log('WEB PREFIGHT SMOKE OK');
  return;
})().catch(e => { console.error('SCRIPT FAIL', e); process.exit(2); });
