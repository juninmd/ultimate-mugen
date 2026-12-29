const assert = require('node:assert/strict');
const { openMatch } = require('./match-driver');

const CHARGE_KEY = 'r', TAUNT_KEY = 'f', TAUNT_POSE = 195;
const HERO = process.env.TAUNT_HERO || 'kfm';
const CHARGES = HERO !== 'kfm';

(async () => {
  const match = await openMatch({
    dir: process.argv[2] || 'web/dist',
    query: `e2e=1&p1=${HERO}&p2=Kung Fu Man&cenario=0&modo=${CHARGES ? 'cpu' : 'treino'}&luta=1`,
    settings: { mute: 1, difficulty: 1, mugen_only: CHARGES ? 0 : 1 },
    shotDir: process.env.WEB_SMOKE_SHOTS,
    label: 'taunt',
  });
  const hero = async () => (await match.state())?.fighters?.find(fighter => fighter.side === 0);
  const standing = () => match.page.waitForFunction(() => {
    const state = JSON.parse(window.__ume_state || 'null');
    const player = state?.fighters?.find(fighter => fighter.side === 0);
    return state?.screen === 'fight' && state.clock?.round_state === 2 && player?.state === 0;
  }, null, { timeout: 90000 });
  const press = async (key, name) => {
    await standing();
    await match.setKeys(new Set([key]));
    await match.frames(4);
    const shown = await hero();
    await match.shot(name);
    await match.setKeys(new Set());
    await standing();
    return shown;
  };

  try {
    const charge = await press(CHARGE_KEY, 'charge');
    const taunt = await press(TAUNT_KEY, 'taunt');
    console.log(`charge: state ${charge.state} pose ${charge.anim}, taunt: state ${taunt.state} pose ${taunt.anim}`);
    if (CHARGES) assert.notEqual(charge.anim, TAUNT_POSE, 'charging never shows the taunt');
    assert.equal(taunt.anim, TAUNT_POSE, 'the taunt button plays the taunt');
    assert.deepEqual(match.problems, []);
    console.log('TAUNT OK');
  } finally {
    await match.close();
  }
})().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
