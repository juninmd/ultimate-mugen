const assert = require('node:assert/strict');
const { openMatch, wait } = require('./match-driver');

const SLOT = 16;
const ATTACKS = ['q', 'q', 'q', 'w', 's'];

async function run() {
  const session = await openMatch({
    dir: process.argv[2] || 'web/dist',
    query: 'e2e=1',
    settings: { mute: 1, ...(process.env.SMOKE_LANG ? { lang: process.env.SMOKE_LANG } : {}) },
    shotDir: process.env.WEB_SMOKE_SHOTS,
    label: 'arena3d',
  });
  const until = async (what, test, ms = 30000) => {
    const started = Date.now();
    let last = null;
    while (Date.now() - started < ms) {
      last = await session.state().catch(() => null);
      if (last && test(last)) return last;
      await wait(200);
    }
    throw new Error(`timed out waiting for ${what}, last ${JSON.stringify(last?.arena3d)} on ${last?.screen}`);
  };
  const page = name => s => s.screen === 'arena3d' && s.arena3d?.page === name;
  try {
    await until('title', s => s.screen === 'title');
    await session.tap('Enter');
    await until('menu', s => s.screen === 'menu');
    await session.tap('ArrowUp');
    await session.tap('ArrowUp');
    await until('arena slot', s => s.menu_cur === SLOT);
    await wait(600);
    await session.shot('menu');
    await session.tap('Enter');
    const setup = await until('setup', page('setup'));
    assert.equal(setup.arena3d.hero, 'Alvor');
    await wait(1500);
    await session.shot('setup');
    await session.tap('Enter');
    await until('fight', page('fight'));
    await session.tap('q');
    const start = await until('controls', s => page('fight')(s) && s.arena3d.clock > 1.5);
    await session.setKeys(new Set(['ArrowUp']));
    const near = await until('walking to the rival', s => {
      const [a, b] = s.arena3d.sides;
      return Math.hypot(a.x - b.x, a.z - b.z) < 2.4;
    });
    assert.ok(near.arena3d.clock > start.arena3d.clock);
    await session.setKeys(new Set());
    let hurt = null;
    for (let i = 0; i < 60 && !hurt; i++) {
      await session.tap(ATTACKS[i % ATTACKS.length]);
      await wait(140);
      const s = await session.state();
      if (s.arena3d.sides[1].hp < start.arena3d.sides[1].hp) hurt = s;
      const [a, b] = s.arena3d.sides;
      await session.setKeys(new Set(Math.hypot(a.x - b.x, a.z - b.z) > 2.4 ? ['ArrowUp'] : []));
    }
    assert.ok(hurt, 'blows land on the rival');
    await session.shot('behind');
    await session.setKeys(new Set());
    await session.tap('t');
    await until('side camera', s => s.arena3d.camera === 'Side');
    await wait(700);
    await session.shot('side');
    await session.tap('Escape');
    const paused = await until('pause', page('paused'));
    await wait(800);
    assert.equal((await session.state()).arena3d.clock, paused.arena3d.clock, 'the clock stops while paused');
    await session.shot('paused');
    await session.tap('Enter');
    await until('fight again', page('fight'));
    const over = await until('a champion', page('result'), Number(process.env.ARENA3D_LIMIT_MS || 600000));
    assert.equal(Math.max(...over.arena3d.sides.map(s => s.wins)), 2);
    await wait(600);
    await session.shot('result');
    await session.tap('ArrowDown');
    await session.tap('ArrowDown');
    await session.tap('Enter');
    const back = await until('menu', s => s.screen === 'menu');
    assert.equal(back.menu_cur, SLOT);
    assert.deepEqual(session.problems, []);
    console.log(`ARENA 3D OK, wasm ${back.wasm_mb} MB, wins ${over.arena3d.sides.map(s => s.wins).join(' x ')}`);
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
