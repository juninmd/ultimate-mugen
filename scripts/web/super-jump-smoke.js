const assert = require('node:assert/strict');
const { openMatch } = require('./match-driver');

const dir = process.argv[2] || 'web/dist';
const shotDir = process.env.WEB_SMOKE_SHOTS;
const STAGE = process.env.SUPER_JUMP_STAGE || '0';

(async () => {
  const match = await openMatch({
    dir,
    query: `e2e=1&p1=kfm&p2=kfm&cenario=${STAGE}&modo=treino&luta=1`,
    settings: { mute: 1 },
    shotDir,
    label: 'super-jump',
  });
  const hero = async () => (await match.state())?.fighters?.find(fighter => fighter.side === 0);
  const standing = () => match.page.waitForFunction(() => {
    const state = JSON.parse(window.__ume_state || 'null');
    const player = state?.fighters?.find(fighter => fighter.side === 0);
    return state?.screen === 'fight' && state.clock?.round_state === 2 && player?.state === 0 && player.y === 0;
  }, null, { timeout: 90000 });
  const jump = async (label, crouch) => {
    await standing();
    if (crouch) {
      await match.setKeys(new Set(['ArrowDown']));
      await match.frames(3);
    }
    await match.setKeys(new Set(['ArrowUp']));
    await match.frames(1);
    await match.setKeys(new Set());
    let top = 0, shown = false;
    for (let frame = 0; frame < 400; frame++) {
      await match.frames(1);
      const now = await hero();
      top = Math.max(top, -now.y);
      if (!shown && top > 40 && -now.y > top * 0.6) {
        await match.shot(`${label}-${Math.round(top)}`);
        shown = !crouch || top > 300;
      }
      if (top > 0 && now.y === 0) break;
    }
    await match.shot(`${label}-landed`);
    return top;
  };

  try {
    const plain = await jump('plain', false);
    const up = await jump('super', true);
    console.log(`plain ${plain.toFixed(0)}, super ${up.toFixed(0)}, ${(up / plain).toFixed(1)}x`);
    assert.ok(plain > 40, `the plain jump reached ${plain}`);
    assert.ok(up > plain * 3 && up < plain * 11, `the super jump reached ${up} from ${plain}`);
    assert.deepEqual(match.problems, []);
    console.log('SUPER JUMP OK');
  } finally {
    await match.close();
  }
})().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
