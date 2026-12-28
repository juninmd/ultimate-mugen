const { openMatch, wait } = require('./match-driver');

const kind = process.env.STREET_LIFE || 'bikers';
const dir = process.argv[2] || 'web/dist';
const shotDir = process.env.WEB_SMOKE_SHOTS;
const checks = [];
const ok = (name, cond, detail = '') => { checks.push(`${cond ? 'PASS' : 'FAIL'} ${name}${detail ? ` (${detail})` : ''}`); if (!cond) throw new Error(`${name} ${detail}`); };

(async () => {
  const game = await openMatch({ dir, query: `e2e=god&e2e_event=drums&e2e_life=${kind}`, settings: {}, shotDir, label: `life-${kind}` });
  const until = async (name, test, ms = 60000) => {
    const end = Date.now() + ms;
    let now = null;
    while (Date.now() < end) { now = await game.state(); if (now && test(now)) return now; await wait(80); }
    throw new Error(`timeout: ${name}; state=${JSON.stringify(now)?.slice(0, 700)}`);
  };
  try {
    await until('title screen', s => s.screen === 'title', 90000);
    await wait(1500);
    const deadline = Date.now() + 180000;
    while ((await game.state()).screen !== 'fight' && Date.now() < deadline) { await game.tap('Enter'); await wait(1200); }
    await until('round running', s => s.screen === 'fight' && s.clock?.round_state === 2);
    const life = s => s.story?.street?.life;
    const begun = await until('the trouble starts', s => life(s)?.now === kind);
    ok('the asked trouble is the one on the street', true, `wasm ${begun.wasm_mb} MB`);
    const weather = ['rain', 'heat', 'wind'].includes(kind);
    const seen = await until('it reaches the street', s => weather ? life(s).sky > 0.8 : life(s).clock > life(begun).clock + 90);
    ok('it reaches the street', weather || kind === 'quake' || seen.story.street.dangers > 0, `wasm ${seen.wasm_mb} MB`);
    await wait(700);
    await game.shot('street');
    const later = await until('the fight goes on', s => life(s)?.clock > life(seen).clock + 120 || s.story?.street?.gate);
    ok('the fight goes on', later.screen === 'fight');
    ok('no page errors', game.problems.length === 0, game.problems.join(' | '));
    console.log(`${checks.join('\n')}\nWEB LIFE OK ${kind}`);
  } catch (e) {
    await game.shot('failed');
    console.log(checks.join('\n'));
    console.error(`WEB LIFE FAILED ${kind}:`, e.message, game.problems.join(' | '));
    process.exitCode = 1;
  } finally {
    await game.close();
  }
})();
