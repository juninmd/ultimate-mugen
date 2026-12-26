const assert = require('node:assert/strict');
const { openMatch, wait } = require('./match-driver');

const PROLOGUE = 0, BOSS_PICK = 9;
const bare = id => id.replace(/^umf:/, '');

async function main() {
  const session = await openMatch({ dir: process.argv[2] || 'web/dist', query: 'e2e=1', settings: { mute: 1, lang: process.env.UME_LANG || 'en' }, shotDir: process.env.WEB_SMOKE_SHOTS, label: 'boss-choice' });
  const until = async (what, test, ms = 60000) => {
    const started = Date.now();
    let last = null;
    while (Date.now() - started < ms) {
      last = await session.state().catch(() => null);
      if (last && test(last)) return last;
      await wait(150);
    }
    throw new Error(`timed out waiting for ${what}, last ${last?.screen} ${JSON.stringify(last?.arcade)}`);
  };
  const pick = page => until(`boss ${page}`, s => s.arcade?.kind === BOSS_PICK && s.arcade.page === page);
  const chosen = id => until(`prologue against ${id}`, s => s.arcade?.kind === PROLOGUE && s.arcade.boss === id);
  const toFighters = async () => {
    await until('fighter select', s => s.screen === 'select');
    await wait(900);
    await session.tap('Enter');
    await until('boss pick', s => s.arcade?.kind === BOSS_PICK);
    await wait(900);
  };
  try {
    await until('title', s => s.screen === 'title');
    await session.tap('Enter');
    await until('menu', s => s.screen === 'menu');
    await wait(600);
    await session.tap('ArrowDown');
    await session.tap('Enter');
    await toFighters();
    const { arcade } = await pick(0);
    assert.deepEqual(arcade.bosses.map(bare), ['oboro', 'garan', 'valdric', 'suzume', 'sylene', 'kaname', 'marlow', 'byakuren', 'shion']);
    for (let page = 0; page < arcade.bosses.length; page++) {
      await pick(page);
      await wait(1500);
      await session.shot(bare(arcade.bosses[page]));
      await session.tap('ArrowRight');
    }
    await pick(0);
    await session.tap('Escape');
    await toFighters();
    await session.tap('ArrowRight');
    await session.tap('ArrowRight');
    await pick(2);
    await session.tap('Enter');
    await chosen(arcade.bosses[2]);
    await wait(600);
    await session.page.mouse.click(1060, 20);
    const first = await until('arcade vs or fight without stage select', s => s.screen === 'vs' || (s.screen === 'fight' && s.clock?.round_state === 2), 90000);
    assert.notEqual(first.screen, 'stages', 'arcade skips stage select');
    const rival = await until('first fight', s => s.screen === 'fight' && s.clock?.round_state === 2, 90000);
    assert.equal(rival.arcade.boss, arcade.bosses[2], 'the chosen boss stays for the whole run');
    assert.ok(rival.arcade.stage, 'the first stage is picked automatically');
    assert.equal(rival.clock.rounds_to_win, 1, 'an opponent of the ladder falls in one round');
    await session.shot('first-fight');
    assert.deepEqual(session.problems, []);
    console.log(`BOSS CHOICE OK ${arcade.bosses.map(bare).join(', ')}; went back once, then chose ${bare(arcade.bosses[2])}; first opponent in ${rival.clock.rounds_to_win} round`);
  } finally {
    await session.close();
  }
}

main().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
