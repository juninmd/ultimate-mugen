const fs = require('fs'), path = require('path');
const { staticServer } = require('./smoke-server');
const { chromium } = require('playwright');
const dir = path.resolve(process.argv[2] || path.join(__dirname, '..', '..', 'web', 'dist'));
const shotDir = process.env.WEB_SMOKE_SHOTS;
const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.json': 'application/json', '.webmanifest': 'application/manifest+json', '.zip': 'application/zip', '.png': 'image/png' };
const KFM = 'mugen:bundled:chars/kfm/kfm.def';
const STAGE = 'mugenstage:bundled:stages/kfm.def';
const L = 4, R = 8, X = 128, Y = 256, PILOT = 8388608;

function buildReplay() {
  const frames = [];
  for (let i = 0; i < 560; i++) {
    let p1 = 0, p2 = 0;
    if (i < 170) { p1 = 0; p2 = 0; }
    else if (i < 340) { p1 = R; p2 = L; }
    else if (i < 370) { p1 = X | PILOT; p2 = L | X; }
    else if (i < 400) { p1 = Y | PILOT; p2 = L | Y; }
    else if (i < 440) { p1 = PILOT; p2 = L; }
    else if (i < 470) { p1 = X | PILOT; p2 = X; }
    else { p1 = R | X | PILOT; p2 = L | X; }
    frames.push([p1, p2]);
  }
  const flat = [2];
  let i = 0;
  while (i < frames.length) {
    let n = 1;
    while (i + n < frames.length && frames[i + n][0] === frames[i][0] && frames[i + n][1] === frames[i][1]) n++;
    flat.push(n, frames[i][0], frames[i][1]);
    i += n;
  }
  return {
    format: 'ultimate-mugen-replay', version: 2, label: 'Kung Fu Man vs Kung Fu Man', saved_at: 1767034800,
    mode: 'Cpu', chars: [KFM, KFM], stage: STAGE, palettes: [1, 1], member_palettes: [], seed: 12345, life: [1, 1],
    netplay: null, teams: null, simul: false, tag: false,
    rules: { rounds_to_win: 1, round_ticks: 5940, life_percent: 100, single_round: true, classic_pushbox: true, knockdown_scope: 'off', knockdown_threshold: 0, team_life_share: true, game_speed: 1, final_boss: false, grudge_first: 0, grudge_level: 0, fate: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
    inputs: flat,
  };
}

const server = staticServer(dir, types);
(async () => {
  await new Promise(ok => server.listen(0, '127.0.0.1', ok));
  const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader'] });
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
  const problems = [];
  page.on('pageerror', e => { if (!/register_plugin/.test(e.message)) problems.push(`pageerror: ${e.message.slice(0, 200)}`); });
  page.on('console', m => { if (/panicked|PanicHookInfo|unreachable executed/.test(m.text())) problems.push(`console: ${m.text().slice(0, 300)}`); });
  const replay = buildReplay();
  await page.addInitScript(list => {
    try {
      localStorage.setItem('ume.onboarding-done', '1');
      localStorage.setItem('ume.ultimate-mugen.replays', JSON.stringify(list));
    } catch (e) {}
  }, [JSON.stringify(replay)]);
  const snap = async name => {
    const buf = await page.screenshot();
    if (shotDir) { fs.mkdirSync(shotDir, { recursive: true }); fs.writeFileSync(path.join(shotDir, `${name}.png`), buf); }
    return buf;
  };
  await page.goto(`http://127.0.0.1:${server.address().port}/index.html?e2e=1`);
  await page.locator('#boot').waitFor({ state: 'detached', timeout: 60000 }).catch(() => {});
  await page.waitForTimeout(8000);
  await page.locator('#glcanvas').focus();
  const frames = n => page.evaluate(n => new Promise(done => { const step = i => (i ? requestAnimationFrame(() => step(i - 1)) : done()); step(n); }), n);
  const state = () => page.evaluate(() => { try { return JSON.parse(window.__ume_state || 'null'); } catch { return null; } });
  const key = async (k, wait = 700) => { await page.keyboard.down(k); await frames(2); await page.keyboard.up(k); await frames(4); await page.waitForTimeout(wait); };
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
    if (s?.screen === 'menu' && s.menu_cur === 8) break;
    await key('ArrowDown', 180);
  }
  await key('Enter', 1200);
  if ((await state())?.screen !== 'replays') problems.push(`expected replays screen, got ${(await state())?.screen}`);
  await frames(8);
  await snap('ghost-replays');
  if ((await state())?.ghost !== null) problems.push('ghost must be inactive before sparring');
  await key('KeyG', 400);
  const reached = await until(async () => (await state())?.screen === 'fight', 90000, 'ghost fight to start after G');
  if (!reached) {
    await browser.close(); server.close();
    console.error(`GHOST SMOKE FAILED\n${problems.join('\n')}`);
    process.exit(1);
  }
  await page.waitForFunction(() => {
    const s = JSON.parse(window.__ume_state || 'null');
    return s?.screen === 'fight' && s.ghost?.active === true && s.ghost.frame > 20;
  }, null, { timeout: 90000 }).catch(() => problems.push('ghost state never became active'));
  const g0 = (await state())?.ghost;
  if (!g0?.active) problems.push(`ghost tape must be active in the fight, got ${JSON.stringify(g0)}`);
  await page.waitForTimeout(900);
  const g1 = (await state())?.ghost;
  if (!(g1?.frame > g0?.frame)) problems.push(`ghost frame must advance with the clock (${g0?.frame} -> ${g1?.frame})`);
  await page.waitForFunction(() => JSON.parse(window.__ume_state || 'null')?.clock?.round_state === 2, null, { timeout: 60000 }).catch(() => problems.push('round never started in ghost fight'));
  await page.waitForFunction(() => (JSON.parse(window.__ume_state || 'null')?.ghost?.frame || 0) >= 190, null, { timeout: 30000 }).catch(() => {});
  const before = (await state())?.fighters || [];
  const p1Before = before.find(f => f.side === 0);
  const p2a = before.find(f => f.side === 1);
  await page.waitForFunction(() => (JSON.parse(window.__ume_state || 'null')?.ghost?.frame || 0) >= 320, null, { timeout: 40000 }).catch(() => problems.push('ghost tape did not reach frame 320'));
  const walked = (await state())?.fighters || [];
  const p2b = walked.find(f => f.side === 1);
  if (!p2a || !p2b) problems.push('missing P2 fighters in state');
  else if (Math.abs(p2b.x - p2a.x) < 6) problems.push(`P2 ghost must move from its recorded tape without P2 input (x ${p2a.x} -> ${p2b.x})`);
  await frames(3);
  await snap('ghost-badge');
  await page.keyboard.down('KeyQ');
  let humanOk = false;
  for (let i = 0; i < 16 && !humanOk; i++) {
    await frames(2);
    await page.waitForTimeout(80);
    const cur = (await state())?.fighters || [];
    const p1 = cur.find(f => f.side === 0);
    const p2 = cur.find(f => f.side === 1);
    if (p1 && p1Before && p1.state !== p1Before.state) humanOk = true;
    if (p1 && p2 && p1.state !== 0 && p1.anim !== p1Before?.anim) humanOk = true;
    if (p2 && p2a && p2.life < p2a.life) humanOk = true;
  }
  await snap('ghost-live');
  await page.keyboard.up('KeyQ');
  if (!p1Before) problems.push('missing P1 fighters in state');
  else if (!humanOk) problems.push('P1 must stay human-controlled (holding Q did not attack or change P1 state)');
  const endedOk = await until(async () => (await state())?.ghost?.ended === true, 20000, 'ghost tape to end');
  if (endedOk) {
    await snap('ghost-tape-ended');
    const ge = (await state())?.ghost;
    if (!(ge?.live > ge?.tape)) problems.push(`the spar must keep recording after the tape ends (live ${ge?.live}, tape ${ge?.tape})`);
  }
  const attacks = ['KeyQ', 'KeyW', 'KeyA', 'KeyS'];
  let swing = 0;
  const finishBy = Date.now() + 45000;
  while (Date.now() < finishBy) {
    const s = await state();
    if (!s || s.screen === 'results') break;
    if (s.screen !== 'fight') { await page.waitForTimeout(150); continue; }
    const p1 = (s.fighters || []).find(f => f.side === 0);
    const p2 = (s.fighters || []).find(f => f.side === 1);
    if (p1 && p2 && Math.abs(p2.x - p1.x) > 48) {
      const move = p2.x > p1.x ? 'ArrowRight' : 'ArrowLeft';
      await page.keyboard.down(move); await frames(2); await page.keyboard.up(move); await frames(1);
    } else {
      const atk = attacks[swing++ % attacks.length];
      await page.keyboard.down(atk); await frames(2); await page.keyboard.up(atk); await frames(2);
    }
  }
  const finished = await until(async () => (await state())?.screen === 'results', 15000, 'the spar to finish and reach results');
  if (finished) {
    await frames(6);
    await snap('ghost-results');
    const stored = await page.evaluate(() => {
      try { return JSON.parse(localStorage.getItem('ume.ultimate-mugen.replays') || '[]').map(s => JSON.parse(s)); } catch { return []; }
    });
    if (stored.length !== 2) problems.push(`the spar must be archived as a new replay (have ${stored.length})`);
    else {
      const added = stored.find(r => r.saved_at !== 1767034800);
      const frames = (added?.inputs || []).slice(1).filter((_, i) => i % 3 === 0).reduce((a, n) => a + n, 0);
      if (!added || added.mode !== 'Cpu' || frames < 300) problems.push(`archived spar replay looks incomplete: ${JSON.stringify({ mode: added?.mode, frames })}`);
    }
    await key('Enter', 900);
    const again = await until(async () => {
      const s = await state();
      return s?.screen === 'fight' && s?.ghost?.active === true;
    }, 90000, 'Spar again to restart the ghost fight');
    if (again) {
      const gf = (await state())?.ghost;
      if (!(gf?.frame < 120)) problems.push(`Spar again must restart the tape (frame ${gf?.frame})`);
    }
  }
  await key('Escape', 400);
  const back = await until(async () => (await state())?.screen === 'replays', 15000, 'Escape to return to the replays screen');
  if (back && (await state())?.ghost !== null) problems.push('ghost state must clear after leaving the spar');
  await browser.close(); server.close();
  if (problems.length) { console.error('GHOST SMOKE FAILED\n' + problems.join('\n')); process.exit(1); }
  console.log('GHOST SMOKE OK');
})().catch(e => { console.error('SCRIPT FAIL', e); process.exit(2); });
