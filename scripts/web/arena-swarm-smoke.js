const assert = require('node:assert/strict');
const { openMatch } = require('./match-driver');

async function run() {
  const mobile = process.env.ARENA_MOBILE === '1';
  const field = Number(process.env.ARENA_FIELD || 0);
  const cap = field || 100;
  const match = await openMatch({
    dir: process.argv[2] || 'web/dist',
    query: `e2e=god&p1=kaito&modo=arena&luta=1&inimigos=100&time=3${field ? `&juntos=${field}` : ''}`,
    settings: { difficulty: 1, mute: 1 },
    shotDir: process.env.WEB_SMOKE_SHOTS,
    label: mobile ? 'arena-swarm-mobile' : 'arena-swarm',
  });
  if (mobile) await match.page.setViewportSize({ width: 844, height: 390 });
  const until = (check, timeout = 60000) => match.page.waitForFunction(check, null, { timeout });
  try {
    await until(() => { const s = JSON.parse(window.__ume_state || 'null'); return s?.screen === 'fight' && s.clock?.round_state === 2; });
    const first = await match.state();
    assert.equal(first.clock.foes_total, 100);
    assert.ok(first.clock.arena_half >= 1108 * 5 / 2, `map should be at least five arena tiles wide, got ${first.clock.arena_half * 2}`);
    const squad = first.fighters.filter(f => f.side === 0).length;
    const foes = first.fighters.filter(f => f.side === 1).length;
    assert.equal(squad, 3);
    assert.equal(foes, cap, `active enemies ${foes}`);
    const kinds = new Set(first.fighters.filter(f => f.side === 1).map(f => f.char)).size;
    const most = Math.max(...Object.values(first.fighters.filter(f => f.side === 1).reduce((n, f) => ({ ...n, [f.char]: (n[f.char] || 0) + 1 }), {})));
    assert.ok(kinds >= 10, `a squad of 3 meets at least 10 different enemies, got ${kinds}`);
    assert.ok(most <= Math.ceil(cap / kinds), `copies are spread evenly on the field, got ${most}`);
    assert.equal(first.clock.elixir_y, -384, 'elixir waits on the highest platform');
    assert.equal(first.clock.elixir_taken, false);
    await match.shot('start');
    await match.page.keyboard.down('ArrowRight');
    await until(() => { const s = JSON.parse(window.__ume_state || 'null'); return s?.clock?.tick >= 900; }, 90000);
    await match.page.keyboard.up('ArrowRight');
    const later = await match.state();
    await match.shot('fight');
    const alive = later.fighters.filter(f => f.side === 1 && f.alive).length;
    assert.ok(alive <= cap, `enemies on the field stay capped, got ${alive}`);
    assert.deepEqual(match.problems, []);
    console.log(`ARENA SWARM OK ${squad} vs ${later.clock.foes_total}, ${kinds} enemy kinds (max ${most} copies), tick ${later.clock.tick}, map ${later.clock.arena_half * 2}px, wasm ${later.wasm_mb} MB`);
  } finally {
    await match.close();
  }
}

run().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
