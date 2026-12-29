const assert = require('node:assert/strict');
const { openMatch, wait } = require('./match-driver');

const SCENE = { before: 1, ally: 8, rival: 10, verdict: 50, answer: 51, fork: 52, pact: 53, throne: 54, spared: 55, seized: 56, respected: 58, refused: 61, crowned: 62, usurper: 64, dethroned: 65 };
const CHOICES = [SCENE.verdict, SCENE.answer, SCENE.fork, SCENE.pact, SCENE.throne];

async function play(label, query, story) {
  const session = await openMatch({ dir: process.argv[2] || 'web/dist', query, settings: { mute: 1 }, shotDir: process.env.WEB_SMOKE_SHOTS, label: `choices-${label}` });
  const until = async (what, test, ms = 120000) => {
    const started = Date.now();
    let last = null;
    while (Date.now() - started < ms) {
      last = await session.state().catch(() => null);
      if (last && test(last)) return last;
      await wait(100);
    }
    throw new Error(`${label}: timed out waiting for ${what}, last ${last?.screen} ${JSON.stringify(last?.arcade)} ${JSON.stringify(last?.fate)}`);
  };
  const arcade = async () => {
    await until('menu', s => s.screen === 'menu');
    await wait(600);
    await session.tap('ArrowDown');
    await session.tap('Enter');
    await until('select', s => s.screen === 'select');
    await wait(900);
    await session.tap('Enter');
  };
  const scene = async (name, move) => {
    await until(`scene ${name}`, s => s.arcade?.kind === SCENE[name]);
    await wait(CHOICES.includes(SCENE[name]) ? 4500 : 2500);
    if (!CHOICES.includes(SCENE[name])) {
      await session.shot(name);
      return session.tap('Escape');
    }
    for (let step = 0; step < move; step++) await session.tap('ArrowDown');
    await session.shot(name);
    const seen = await session.state();
    assert.equal(seen.arcade.page, move, `${name} moves its cursor`);
    await session.tap('Enter');
    return seen;
  };
  const fight = (what, test = () => true) => until(what, s => s.screen === 'fight' && s.clock?.round_state === 2 && test(s));
  try {
    await until('title', s => s.screen === 'title');
    await session.tap('Enter');
    await arcade();
    await story({ session, until, scene, fight });
    assert.deepEqual(session.problems, []);
  } finally {
    await session.close();
  }
}

async function oath({ session, until, scene, fight }) {
  await scene('verdict', 0);
  await scene('spared');
  const first = (await session.state()).fate;
  assert.equal(first.sworn.length, 1, 'the spared rival swears to help');
  await scene('pact', 0);
  await scene('refused');
  assert.equal((await session.state()).fate.life, 10, 'saying no to the pact gives life');
  for (const kind of [SCENE.before, SCENE.ally]) {
    await until('the hall of the boss', s => s.arcade?.kind === kind);
    await wait(900);
    await session.tap('Escape');
  }
  const boss = await fight('the fight against the boss', s => s.clock.rounds_to_win === 2 && s.fate.left > 0);
  await session.shot('faces');
  assert.equal(boss.fate.left, 1);
  const saved = await until('the rescue', s => s.fate?.kept === 1);
  assert.ok(saved.fighters[0].life > 0, 'the hero is back on their feet');
  await wait(700);
  await session.shot('rescue');
  assert.equal(saved.clock.round_state, 2, 'the round goes on');
}

async function duel({ session, until, scene, fight }) {
  await scene('verdict', 1);
  await scene('seized');
  const next = await until('the next rival', s => [SCENE.rival, SCENE.answer].includes(s.arcade?.kind));
  if (next.arcade.kind === SCENE.rival) await scene('rival');
  await scene('answer', 1);
  await scene('respected');
  const met = await fight('the duel of honor');
  await session.shot('duel');
  assert.equal(met.fate.attack, 8, 'the strength was taken');
  assert.ok(met.fate.edges.every(([, , power]) => power > 1000), 'both start with energy');
}

async function throne({ session, until, scene }) {
  await until('the fall of the boss', s => s.arcade?.kind === 5);
  await wait(900);
  await session.tap('Escape');
  await scene('throne', 1);
  await scene('crowned');
  const crowned = await session.page.evaluate(() => localStorage.getItem('ume.usurper.json'));
  assert.match(crowned || '', /"id":"[^"]+"/);
}

async function usurper({ session, scene, fight }) {
  await scene('usurper');
  const met = await fight('the usurper', s => s.fate.usurper);
  await session.shot('usurper-fight');
  assert.equal(met.fighters[1].possessed, true, 'the usurper wears the colors of the throne');
  await scene('dethroned');
  assert.equal((await session.state()).fate.throne, null, 'the throne is empty again');
}

const RUNS = {
  oath: ['e2e=1&e2e_arcade_beaten=3&e2e_arcade_rivals=5&e2e_fall=200&e2e_hero_falls=60', oath],
  duel: ['e2e=god&e2e_arcade_beaten=1&e2e_arcade_rivals=3', duel],
  throne: ['e2e=god&e2e_arcade_clear=0', throne],
  usurper: ['e2e=god&e2e_arcade_beaten=3&e2e_arcade_rivals=3&e2e_usurper=1&e2e_fall=400', usurper],
};

async function main() {
  const wanted = (process.env.CHOICES || Object.keys(RUNS).join(',')).split(',');
  for (const name of wanted) {
    const [query, story] = RUNS[name];
    await play(name, query, story);
    console.log(`CHOICES ${name} OK`);
  }
}

main().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
