const assert = require('node:assert/strict');
const { openMatch, wait } = require('./match-driver');

const SLOT = 16;
const ATTACKS = ['q', 'q', 'q', 'w', 'a'];

async function run() {
  const session = await openMatch({
    dir: process.argv[2] || 'web/dist',
    query: 'e2e=1',
    settings: { mute: 1, difficulty: 1, ...(process.env.SMOKE_LANG ? { lang: process.env.SMOKE_LANG } : {}) },
    shotDir: process.env.WEB_SMOKE_SHOTS,
    label: 'arena3d',
  });
  const until = async (what, test, ms = 40000) => {
    const started = Date.now();
    let last = null;
    while (Date.now() - started < ms) {
      last = await session.state().catch(() => null);
      if (last && test(last)) return last;
      await wait(200);
    }
    throw new Error(`timed out waiting for ${what}, last ${JSON.stringify(last?.arena3d)} on ${last?.screen}`);
  };
  const on = name => s => s.screen === name;
  const gap = s => Math.hypot(...[0, 1].map(axis => s.arena3d.spots[0][axis] - s.arena3d.spots[1][axis]));
  try {
    await until('title', on('title'));
    await session.tap('Enter');
    await until('menu', on('menu'));
    await session.tap('ArrowUp');
    await session.tap('ArrowUp');
    await until('arena slot', s => s.menu_cur === SLOT);
    await wait(600);
    await session.shot('menu');
    await session.tap('Enter');
    await until('fighter select', on('select'));
    await wait(1500);
    await session.shot('select');
    await session.tap('Enter');
    await wait(900);
    await session.tap('Enter');
    const start = await until('the 3D fight', s => s.screen === 'fight' && s.arena3d && s.clock?.round_state === 2 && s.fighters.length >= 2, 90000);
    assert.equal(start.fighters[0].char, 'umf:alvor', 'the mode opens on a 3D fighter');
    await wait(4000);
    await session.setKeys(new Set(['ArrowUp']));
    const far = await session.state();
    await until('walking to the rival', s => gap(s) < 110 || gap(s) < gap(far) - 60);
    await session.setKeys(new Set(['ArrowRight']));
    const before = await session.state();
    await until('circling the rival', s => Math.hypot(s.arena3d.spots[0][0] - before.arena3d.spots[0][0], s.arena3d.spots[0][1] - before.arena3d.spots[0][1]) > 40);
    await session.shot('behind');
    let hurt = false;
    const life = before.fighters[1].life;
    for (let i = 0; i < 60 && !hurt; i++) {
      await session.setKeys(new Set(gap(await session.state()) > 90 ? ['ArrowUp'] : []));
      await session.tap(ATTACKS[i % ATTACKS.length]);
      await wait(140);
      hurt = (await session.state()).fighters[1].life < life;
    }
    assert.ok(hurt, 'blows land on the rival');
    await session.setKeys(new Set());
    assert.equal((await session.state()).arena3d.side_view, false);
    await session.tap('f');
    await until('side camera', s => s.arena3d.side_view);
    await wait(700);
    await session.shot('side');
    await session.tap('Escape');
    const paused = await until('pause', s => s.paused);
    await wait(800);
    assert.equal((await session.state()).clock.tick, paused.clock.tick, 'the clock stops while paused');
    await session.shot('paused');
    assert.deepEqual(session.problems, []);
    console.log(`ARENA 3D OK, wasm ${paused.wasm_mb} MB, ${start.fighters.map(f => f.char).join(' x ')}`);
  } catch (error) {
    await session.shot('failure');
    console.error(session.problems, session.consoleTail.slice(-8));
    throw error;
  } finally {
    await session.close();
  }
}

run().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
