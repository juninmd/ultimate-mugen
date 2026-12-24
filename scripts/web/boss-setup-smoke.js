const assert = require('node:assert/strict');
const { openMatch, wait } = require('./match-driver');

const BOSS_SLOT = 15;

async function run() {
  const session = await openMatch({ dir: process.argv[2] || 'web/dist', query: 'e2e=1', settings: { mute: 1 }, shotDir: process.env.WEB_SMOKE_SHOTS, label: 'boss-setup' });
  const until = async (what, test, ms = 90000) => {
    const started = Date.now();
    let last = null;
    while (Date.now() - started < ms) {
      last = await session.state().catch(() => null);
      if (last && test(last)) return last;
      await wait(250);
    }
    throw new Error(`timed out waiting for ${what}, last screen ${last?.screen}`);
  };
  const pick = async () => { await session.tap('Enter'); await wait(700); };
  try {
    await until('title', s => s.screen === 'title');
    await session.tap('Enter');
    await until('menu', s => s.screen === 'menu');
    await session.tap('ArrowUp');
    await session.tap('ArrowUp');
    await session.tap('ArrowUp');
    await until('boss slot', s => s.menu_cur === BOSS_SLOT);
    await wait(600);
    await session.tap('Enter');
    await wait(1500);
    for (let i = 0; i < 3; i++) await session.tap('ArrowUp');
    await session.tap('ArrowLeft');
    await wait(400);
    await session.shot('all');
    for (let i = 0; i < 3; i++) await session.tap('ArrowDown');
    await session.tap('Enter');
    await until('fighter select', s => s.screen === 'select');
    await wait(1200);
    await pick();
    await session.tap('ArrowRight');
    await pick();
    await session.shot('two-picks');
    assert.equal((await session.state()).screen, 'select', 'with everyone picked by the player, two picks of three do not start the fight');
    await session.tap('ArrowRight');
    await session.tap('ArrowRight');
    await pick();
    const fight = await until('fight', s => s.screen === 'fight' && s.clock?.round_state === 2);
    const squad = fight.fighters.filter(f => f.side === 0);
    assert.equal(squad.length, 3);
    assert.equal(new Set(squad.map(f => f.char)).size, 3, 'the squad is the three different picks');
    assert.ok(fight.clock.boss >= 0, 'the daily boss is on the other side');
    assert.deepEqual(session.problems, []);
    console.log(`BOSS SETUP OK, squad ${squad.map(f => f.char).join(', ')}, wasm ${fight.wasm_mb} MB`);
  } finally {
    await session.close();
  }
}

run().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
