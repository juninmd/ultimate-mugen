const assert = require('node:assert/strict');
const { openMatch, wait } = require('./match-driver');

const dir = process.argv[2] || 'web/dist';
const fighter = process.argv[3] || 'cabure';
const shotDir = process.env.WEB_SMOKE_SHOTS;
const FORWARD = 'ArrowRight', DOWN = 'ArrowDown';
const forwardMotion = button => [[DOWN], [DOWN, FORWARD], [FORWARD], [FORWARD, button]];

const player = state => state?.fighters?.find(entry => entry.side === 0);

async function untilPlayer(match, accept, what) {
  for (let i = 0; i < 300; i++) {
    const state = await match.state();
    if (state?.screen === 'fight' && state.clock?.round_state === 2 && accept(player(state))) return state;
    await wait(100);
  }
  throw new Error(`${fighter}: ${what} never happened`);
}

async function energyAttack(match, button, name) {
  for (const step of forwardMotion(button)) {
    await match.setKeys(new Set(step));
    await match.frames(1);
  }
  const states = [];
  for (let i = 0; i < 6; i++) {
    states.push(player(await match.state()).state);
    await match.shot(`${name}-${i}`);
    await match.setKeys(new Set());
    await match.frames(1);
  }
  assert.ok(states.some(state => state >= 1000), `${fighter}: ${name} never came out, states ${states}`);
  await untilPlayer(match, entry => entry.state === 0, `the end of ${name}`);
  return { name, state: Math.max(...states) };
}

(async () => {
  const match = await openMatch({
    dir,
    query: `e2e=1&p1=${fighter}&p2=kaito&modo=treino&luta=1`,
    settings: { mute: 1 },
    shotDir,
    label: fighter,
  });
  try {
    await untilPlayer(match, entry => entry?.state === 0, 'the start of the fight');
    await match.shot('idle');
    const attacks = [await energyAttack(match, 'q', 'projectile'), await energyAttack(match, 's', 'volley')];
    await match.pickForm('ArrowLeft');
    await untilPlayer(match, entry => entry.form === 1 && entry.state === 0, 'the awakened form');
    await match.shot('awakened');
    const from = Date.now();
    await match.frames(90);
    const frameMs = Number(((Date.now() - from) / 90).toFixed(1));
    assert.deepEqual(match.problems, []);
    console.log(`ROSTER3D OK ${fighter} ${JSON.stringify({ attacks, frameMs })}`);
  } finally {
    await match.close();
  }
})().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
