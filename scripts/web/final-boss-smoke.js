const assert = require('node:assert/strict');
const { openMatch, wait } = require('./match-driver');

const SCENE = { before: 1, sun: 3, void: 4, arrival: 7, pick: 8, trial: 21, audience: 22 };
const RUNS = [
  { name: 'oboro-1', query: 'e2e_arcade_boss=0', arena: 'finale/eclipse_moon', form: 0, ally: true },
  { name: 'oboro-2', query: 'e2e_arcade_boss=0&e2e_arcade_rung=1', arena: 'finale/eclipse_sun', form: 2, scene: SCENE.sun },
  { name: 'oboro-3', query: 'e2e_arcade_boss=0&e2e_arcade_rung=2', arena: 'finale/eclipse_void', form: 3, scene: SCENE.void },
  { name: 'oboro-4', query: 'e2e_arcade_boss=0&e2e_arcade_rung=3', arena: 'finale/storm_eye', form: 5, scene: SCENE.trial, ordeal: 'Tempest' },
  { name: 'garan', query: 'e2e_arcade_boss=1', arena: 'finale/ash_gate', form: 0 },
  { name: 'garan-round-2', query: 'e2e_arcade_boss=1&e2e_round=2', arena: 'finale/ash_gate', form: 1, round: 2 },
  { name: 'garan-last-bar', query: 'e2e_arcade_boss=1&e2e_boss_bars=4', arena: 'finale/ash_gate', form: 4, climbs: true },
  { name: 'garan-2', query: 'e2e_arcade_boss=1&e2e_arcade_rung=1', arena: 'finale/ash_gate', form: 2, scene: SCENE.sun },
  { name: 'garan-3', query: 'e2e_arcade_boss=1&e2e_arcade_rung=2', arena: 'finale/caldera', form: 5, scene: SCENE.trial, ordeal: 'Caldera' },
  { name: 'marlow-3', query: 'e2e_arcade_boss=6&e2e_arcade_rung=2', arena: 'finale/ghost_deck', form: 5, scene: SCENE.trial, ordeal: 'Deck' },
  { name: 'valdric-3', query: 'e2e_arcade_boss=2&e2e_arcade_rung=2', arena: 'finale/iron_court', form: 5, scene: SCENE.audience, ordeal: 'Court' },
  { name: 'valdric-4', query: 'e2e_arcade_boss=2&e2e_arcade_rung=3', arena: 'finale/crown_fall', form: 5, scene: SCENE.trial, ordeal: 'Throne' },
  { name: 'sylene-3', query: 'e2e_arcade_boss=4&e2e_arcade_rung=2', arena: 'finale/white_court', form: 5, scene: SCENE.trial, ordeal: 'Whiteout' },
  { name: 'valdric', query: 'e2e_arcade_boss=2', arena: 'finale/crown_hall', form: 0 },
  { name: 'suzume-1', query: 'e2e_arcade_boss=3', arena: 'finale/lotus_temple', form: 0 },
  { name: 'suzume-2', query: 'e2e_arcade_boss=3&e2e_arcade_rung=1', arena: 'finale/lotus_crimson', form: 2, scene: SCENE.sun },
  { name: 'suzume-3', query: 'e2e_arcade_boss=3&e2e_arcade_rung=2', arena: 'finale/lotus_spectral', form: 3, scene: SCENE.void },
  { name: 'byakuren-3', query: 'e2e_arcade_boss=7&e2e_arcade_rung=2', arena: 'finale/petal_eye', form: 5, scene: SCENE.trial, ordeal: 'Bloom' },
  { name: 'kaname-3', query: 'e2e_arcade_boss=5&e2e_arcade_rung=2', arena: 'finale/bell_field', form: 5, scene: SCENE.trial, ordeal: 'Toll' },
  { name: 'suzume-4', query: 'e2e_arcade_boss=3&e2e_arcade_rung=3', arena: 'finale/mirror_garden', form: 5, scene: SCENE.trial, ordeal: 'Mirage' },
  { name: 'shion-3', query: 'e2e_arcade_boss=8&e2e_arcade_rung=2', arena: 'finale/moonless_shrine', form: 5, scene: SCENE.trial, ordeal: 'Moonless' },
  { name: 'sylene', query: 'e2e_arcade_boss=4', arena: 'finale/frozen_crown', form: 0 },
  { name: 'kaname', query: 'e2e_arcade_boss=5', arena: 'finale/frost_sanctum', form: 0 },
  { name: 'marlow', query: 'e2e_arcade_boss=6', arena: 'finale/tempest_deck', form: 0 },
  { name: 'byakuren', query: 'e2e_arcade_boss=7', arena: 'finale/petal_sanctum', form: 0 },
  { name: 'shion', query: 'e2e_arcade_boss=8', arena: 'finale/black_moon_altar', form: 0 },
];

const bare = id => id.replace(/^umf:/, '');

async function play(run) {
  const session = await openMatch({ dir: process.argv[2] || 'web/dist', query: `e2e=god&${run.query}`, settings: { mute: 1 }, shotDir: process.env.WEB_SMOKE_SHOTS, label: `final-${run.name}` });
  const until = async (what, test, ms = 90000) => {
    const started = Date.now();
    let last = null;
    while (Date.now() - started < ms) {
      last = await session.state().catch(() => null);
      if (last && test(last)) return last;
      await wait(150);
    }
    throw new Error(`${run.name}: timed out waiting for ${what}, last ${last?.screen} ${JSON.stringify(last?.arcade)}`);
  };
  const scene = kind => until(`scene ${kind}`, s => s.arcade?.kind === kind);
  try {
    await until('title', s => s.screen === 'title');
    await session.tap('Enter');
    await until('menu', s => s.screen === 'menu');
    await wait(600);
    await session.tap('ArrowDown');
    await session.tap('Enter');
    await until('select', s => s.screen === 'select');
    await wait(900);
    await session.tap('Enter');
    await scene(run.scene || SCENE.before);
    await wait(4200);
    await session.shot('scene');
    await session.tap('Escape');
    if (!run.scene) {
      const asked = await scene(SCENE.pick);
      assert.equal(asked.arcade.ally, null, 'nobody is picked before the player answers');
      await wait(900);
      if (run.ally) {
        await session.tap('ArrowRight');
        await session.tap('ArrowRight');
        await wait(900);
        await session.shot('pick');
        await session.tap('Enter');
        await scene(SCENE.arrival);
        await wait(3600);
        await session.shot('arrival');
        await session.tap('Escape');
      } else {
        await session.shot('pick');
        await session.tap('Escape');
      }
    }
    const fight = await until('fight', s => s.screen === 'fight' && s.clock?.round_state === 2 && s.clock.round === (run.round || 1) && (!run.climbs && run.round !== 2 || s.fighters.some(f => f.side === 1 && f.form === run.form)));
    await wait(400);
    await session.shot('fight');
    const heroes = fight.fighters.filter(f => f.side === 0);
    const boss = fight.fighters.find(f => f.side === 1);
    assert.equal(fight.arcade.arena, run.arena);
    assert.equal(fight.clock.rounds_to_win, 2, 'the final boss always has a second round');
    assert.equal(boss.fury, run.round === 2, 'the boss gets stronger only from round 2 on');
    assert.equal(heroes.length, run.ally ? 2 : 1, 'the ally fights only when it was picked');
    assert.equal(boss.form, run.form, 'the boss opens the phase in its form');
    assert.equal(boss.bars, 5, 'an arcade boss has five life bars');
    assert.ok(boss.forms >= 4, `the final boss has at least four transformations, not ${boss.forms}`);
    assert.equal(fight.arcade.ordeal, run.ordeal || null, 'only the last form of a boss brings its trial');
    if (run.ally) assert.equal(bare(fight.arcade.ally), bare(heroes[1].char));
    assert.deepEqual(session.problems, []);
    console.log(`FINAL BOSS OK ${run.name}: ${heroes.map(f => f.char).join(' + ')} vs ${boss.char} form ${boss.form} in ${run.arena}, wasm ${fight.wasm_mb} MB`);
  } finally {
    await session.close();
  }
}

async function main() {
  const wanted = (process.env.FINAL_BOSS || '').split(',').filter(Boolean);
  for (const run of RUNS.filter(r => !wanted.length || wanted.includes(r.name))) await play(run);
}

main().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
