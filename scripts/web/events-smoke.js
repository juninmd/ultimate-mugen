const { openMatch, wait } = require('./match-driver');

const kind = process.env.STREET_EVENT || 'traffic';
const dir = process.argv[2] || 'web/dist';
const shotDir = process.env.WEB_SMOKE_SHOTS;
const checks = [];
const ok = (name, cond, detail = '') => { checks.push(`${cond ? 'PASS' : 'FAIL'} ${name}${detail ? ` (${detail})` : ''}`); if (!cond) throw new Error(`${name} ${detail}`); };

(async () => {
  const game = await openMatch({ dir, query: `e2e=god&e2e_event=${kind}`, settings: {}, shotDir, label: `events-${kind}` });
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
    const begun = await until('the happening starts', s => s.story?.street?.clock > 0);
    ok('the asked happening is the one on the street', begun.story.street.now === kind, begun.story.street.now);
    const foes = s => s.fighters.filter(f => f.side === 1).length;
    const effect = {
      traffic: s => s.story.street.dangers > 0,
      barrage: s => s.story.street.dangers > 0,
      blackout: s => s.story.street.dark > 0.5,
      rival: s => s.story.street.guest,
      ambush: s => foes(s) > foes(begun),
      reinforce: s => foes(s) > foes(begun),
    }[kind] || (s => s.story.street.clock > 60);
    const seen = await until('its effect reaches the street', effect);
    ok('its effect reaches the street', true, `wasm ${seen.wasm_mb} MB`);
    await wait(700);
    await game.shot('street');
    const later = await until('the fight goes on', s => s.story?.street?.clock > seen.story.street.clock + 120 || s.story?.street?.gate);
    ok('the fight goes on', later.screen === 'fight');
    ok('no page errors', game.problems.length === 0, game.problems.join(' | '));
    console.log(`${checks.join('\n')}\nWEB EVENTS OK ${kind}`);
  } catch (e) {
    await game.shot('failed');
    console.log(checks.join('\n'));
    console.error(`WEB EVENTS FAILED ${kind}:`, e.message, game.problems.join(' | '));
    process.exitCode = 1;
  } finally {
    await game.close();
  }
})();
