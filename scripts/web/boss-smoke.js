const assert = require('node:assert/strict');
const { openMatch } = require('./match-driver');

const STUN_STATE = 19904;
const HIT_STATES = state => state >= 5000 && state < 5200;

async function run() {
  const squadSize = Number(process.env.BOSS_SQUAD || 20);
  const match = await openMatch({
    dir: process.argv[2] || 'web/dist',
    query: `e2e=god&p1=kaito&p2=garan&modo=boss&luta=1&time=${squadSize}`,
    settings: { difficulty: 1, mute: 1 },
    shotDir: process.env.WEB_SMOKE_SHOTS,
    label: 'boss',
  });
  const until = (check, timeout = 90000) => match.page.waitForFunction(check, null, { timeout });
  try {
    await until(() => { const s = JSON.parse(window.__ume_state || 'null'); return s?.screen === 'fight' && s.clock?.round_state === 2; });
    const first = await match.state();
    assert.ok(first.clock.boss >= 0, 'the match has a boss');
    const squad = first.fighters.filter(f => f.side === 0);
    const foes = first.fighters.filter(f => f.side === 1);
    assert.equal(squad.length, squadSize);
    assert.equal(foes.length, 1, 'one boss against the whole squad');
    const boss = foes[0];
    const kinds = new Set(squad.map(f => f.char)).size;
    assert.ok(kinds >= Math.min(squadSize, 15), `CPU allies do not repeat while the roster has someone new, got ${kinds} kinds for ${squadSize}`);
    assert.ok(boss.max >= 50 * 500, `boss life is multiplied by 50, got ${boss.max}`);
    assert.ok(first.clock.arena_half >= 554 * 5, `boss arena is at least 5 tiles wide, got ${first.clock.arena_half}`);
    assert.ok(squad.every(f => f.x < boss.x), 'the squad starts on the left, the boss on the right');
    const art = await match.page.evaluate(() => performance.getEntriesByType('resource').map(r => r.name).filter(name => name.includes('assets/stages/')));
    assert.equal(new Set(art.filter(name => name.includes('/eclipse/'))).size, 7, `the boss map fetches its seven pieces, got ${art}`);
    assert.ok(!art.some(name => name.includes('/void/')), 'the boss map does not load the Power Arena art');
    await match.shot('start');
    await match.page.keyboard.down('ArrowRight');
    const states = new Set();
    const started = Date.now();
    let raf0 = first.raf;
    while (Date.now() - started < 25000) {
      const s = await match.state();
      const b = s.fighters.find(f => f.side === 1);
      if (b.alive && b.life > 0) states.add(b.state);
      if (s.clock.tick >= 1500) break;
      await match.frames(10);
    }
    await match.page.keyboard.up('ArrowRight');
    const later = await match.state();
    await match.shot('fight');
    const hit = [...states].filter(HIT_STATES);
    assert.deepEqual(hit, [], `the boss never enters hit or knockdown states, saw ${hit}`);
    if (later.clock.boss_bars < first.clock.boss_bars) assert.ok(states.has(STUN_STATE), `a lost life bar stuns the boss, saw ${[...states]}`);
    const bossLater = later.fighters.find(f => f.side === 1);
    assert.ok(bossLater.life < bossLater.max, 'the squad deals damage to the boss');
    assert.deepEqual(match.problems, []);
    const seconds = (Date.now() - started) / 1000;
    console.log(`BOSS OK ${squadSize} vs 1, ${kinds} kinds, boss ${bossLater.life.toFixed(0)}/${bossLater.max.toFixed(0)} (${later.clock.boss_bars} bars, stunned ${states.has(STUN_STATE)}), tick ${later.clock.tick}, map ${later.clock.arena_half * 2}px, ${((later.raf - raf0) / seconds).toFixed(1)} fps, wasm ${later.wasm_mb} MB`);
  } finally {
    await match.close();
  }
}

run().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
