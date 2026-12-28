const assert = require('node:assert/strict');
const { openMatch, wait } = require('./match-driver');

const SCENE = { taken: 16, pick: 17, rescue: 18, together: 19, freed: 20, climax: 4, storm: 21 };

async function main() {
  const session = await openMatch({ dir: process.argv[2] || 'web/dist', query: 'e2e=god&e2e_arcade_boss=0&e2e_arcade_won=1&e2e_fall=260', settings: { mute: 1 }, shotDir: process.env.WEB_SMOKE_SHOTS, label: 'possession' });
  const until = async (what, test, ms = 90000) => {
    const started = Date.now();
    let last = null;
    while (Date.now() - started < ms) {
      last = await session.state().catch(() => null);
      if (last && test(last)) return last;
      await wait(120);
    }
    throw new Error(`timed out waiting for ${what}, last ${last?.screen} ${JSON.stringify(last?.arcade)}`);
  };
  const scene = async (name, skip = true) => {
    const seen = await until(`scene ${name}`, s => s.arcade?.kind === SCENE[name]);
    await wait(2500);
    await session.shot(name);
    if (skip) await session.tap('Escape');
    return seen.arcade;
  };
  const fight = (what, rivals) => until(what, s => s.screen === 'fight' && s.clock?.round_state === 2 && s.fighters.filter(f => f.side === 1).length === rivals);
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
    const { hero, boss } = await scene('taken');
    await until('the pick', s => s.arcade?.kind === SCENE.pick);
    await wait(900);
    await session.tap('Escape');
    await wait(400);
    assert.equal((await session.state()).arcade.kind, SCENE.pick, 'the player has to choose somebody');
    await session.tap('ArrowRight');
    await wait(900);
    await session.shot('pick');
    await session.tap('Enter');
    const rescue = await scene('rescue');
    assert.equal(rescue.puppet, hero);
    assert.ok(![hero, boss].includes(rescue.hero), 'the champion is a third fighter');

    const alone = await fight('the fight against the hero', 1);
    await session.shot('alone');
    assert.deepEqual(alone.fighters.map(f => f.char), [rescue.hero, hero]);
    assert.equal(alone.fighters[1].possessed, true);
    assert.equal(alone.clock.rounds_to_win, 1);

    await scene('together');
    const both = await fight('the fight against both', 2);
    await session.shot('both');
    const rivals = both.fighters.filter(f => f.side === 1);
    assert.deepEqual(rivals.map(f => f.char), [boss, hero]);
    assert.deepEqual(rivals.map(f => f.bars), [5, 1], 'only the villain has the life of a boss');
    assert.deepEqual(rivals.map(f => f.possessed), [false, true]);
    assert.equal(rivals[0].form, 2);

    const back = await scene('freed');
    assert.equal(back.hero, hero, 'the player gets the first fighter back');
    assert.equal(back.puppet, null);
    await scene('climax');
    const third = await fight('the third phase', 1);
    await session.shot('third');
    assert.deepEqual(third.fighters.map(f => f.char), [hero, boss]);
    assert.equal(third.arcade.ordeal, null);
    await scene('storm');
    const last = await fight('the storm', 1);
    await session.shot('storm-fight');
    assert.notEqual(last.arcade.ordeal, null, 'the freed fighter faces the storm');
    assert.deepEqual(last.fighters.map(f => f.char), [hero, boss]);
    assert.ok(last.fighters.every(f => !f.possessed));
    assert.deepEqual(session.problems, []);
    console.log(`POSSESSION OK: ${rescue.hero} freed ${hero} from ${boss}, wasm ${both.wasm_mb} MB against both, ${last.wasm_mb} MB in the last phase`);
  } finally {
    await session.close();
  }
}

main().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
