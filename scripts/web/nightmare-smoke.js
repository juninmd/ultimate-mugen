const assert = require('node:assert/strict');
const { openMatch, wait } = require('./match-driver');

const NIGHTMARE = 12, DAWN = 23;

async function main() {
  const session = await openMatch({ dir: process.argv[2] || 'web/dist', query: 'e2e=god&e2e_arcade_beaten=4&e2e_dream=1&e2e_fall=260', settings: { mute: 1 }, shotDir: process.env.WEB_SMOKE_SHOTS, label: 'nightmare' });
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
  const scene = async (name, kind) => {
    const seen = await until(`scene ${name}`, s => s.arcade?.kind === kind);
    await wait(2500);
    await session.shot(name);
    await session.tap('Escape');
    return seen;
  };
  const fight = (what, dream) => until(what, s => s.screen === 'fight' && s.clock?.round_state === 2 && s.arcade.dream === dream);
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

    const { arcade: { fight: rung } } = await scene('dream', NIGHTMARE);
    const met = await fight('the fight against the nightmare', true);
    await session.shot('fight');
    const [hero, shade] = met.fighters;
    assert.equal(shade.char, hero.char, 'the pre-boss is the fighter of the player');
    assert.equal(shade.possessed, true);
    assert.equal(shade.bars, 5, 'the pre-boss has five life bars');
    assert.equal(shade.max, hero.max * 5);
    assert.equal(met.clock.rounds_to_win, 1);

    const woke = await scene('dawn', DAWN);
    assert.equal(woke.arcade.fight, rung, 'the dream takes no rung of the ladder');
    const next = await until('the rival who was waiting', s => s.screen === 'vs' || s.screen === 'fight' || s.arcade?.kind > 0);
    assert.equal(next.arcade.dream, false);
    for (let step = 0; step < 6; step++) {
      const now = await session.state();
      if (now.arcade?.kind < 0) break;
      await wait(4500);
      await session.tap(now.arcade.kind === 10 ? 'Escape' : 'Enter');
    }
    const rival = await fight('the rival who was waiting', false);
    await session.shot('rival');
    assert.equal(rival.arcade.fight, rung);
    assert.notEqual(rival.fighters[1].possessed, true);
    assert.equal(rival.fighters[1].bars, 1);
    assert.deepEqual(session.problems, []);
    console.log(`NIGHTMARE OK: ${hero.char} beat its own shadow (${shade.max} life against ${hero.max}), then met ${rival.fighters[1].char}, wasm ${met.wasm_mb} MB`);
  } finally {
    await session.close();
  }
}

main().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
