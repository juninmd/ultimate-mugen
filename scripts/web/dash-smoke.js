const assert = require('node:assert/strict');
const { openMatch } = require('./match-driver');

const dir = process.argv[2] || 'web/dist';
const FIGHTER = process.env.DASH_FIGHTER || 'kfm';
const SCRIPT_SPEED = { forward: 4.6, back: 4.5 };
const PACE = Number(process.env.DASH_PACE || 2);
const SWIFT = { width: 320, height: 180 };
const SHARP = { width: 1280, height: 720 };
const KEYS = { forward: 'ArrowRight', back: 'ArrowLeft' };

(async () => {
  const match = await openMatch({
    dir,
    query: `e2e=1&p1=${FIGHTER}&p2=kfm&cenario=0&modo=treino&luta=1`,
    settings: { mute: 1 },
    shotDir: process.env.WEB_SMOKE_SHOTS,
    label: 'dash',
  });
  const read = () => match.page.evaluate(() => JSON.parse(window.__ume_state || 'null'));
  const hero = async () => {
    const now = await read();
    return { ...now.fighters.find(fighter => fighter.side === 0), tick: now.clock.tick };
  };
  const standing = () => match.page.waitForFunction(() => {
    const state = JSON.parse(window.__ume_state || 'null');
    const player = state?.fighters?.find(fighter => fighter.side === 0);
    return state?.screen === 'fight' && state.clock?.round_state === 2 && player?.state === 0 && player.y === 0;
  }, null, { timeout: 90000 });
  const dash = async label => {
    await standing();
    await match.page.setViewportSize(SWIFT);
    await match.frames(4);
    const key = KEYS[label];
    const start = await hero();
    for (const held of [[key], [], [key]]) {
      await match.setKeys(new Set(held));
      await match.frames(1);
    }
    const seen = [];
    let shown = false;
    for (let frame = 0; frame < 20; frame++) {
      await match.frames(1);
      const now = await hero();
      if ([100, 105].includes(now.state)) seen.push(now);
      if (!shown && seen.length && now.tick - seen[0].tick >= 10) {
        await match.page.setViewportSize(SHARP);
        await match.frames(1);
        await match.shot(`${label}-dash`);
        await match.page.setViewportSize(SWIFT);
        shown = true;
      }
    }
    await match.setKeys(new Set());
    await match.shot(`${label}-end`);
    return { start, seen };
  };

  try {
    await standing();
    for (const label of ['back', 'forward']) {
      const { start, seen } = await dash(label);
      assert.ok(seen.length > 2, `${label} never dashed`);
      const last = seen.findLast(at => at.tick - seen[0].tick <= 24);
      const speed = Math.abs(last.x - seen[0].x) / (last.tick - seen[0].tick);
      console.log(`${label}: ${start.x} to ${last.x}, ${speed.toFixed(2)} per tick`);
      assert.ok(Math.abs(speed / SCRIPT_SPEED[label] - PACE) < 0.1, `${label} runs at ${speed}`);
    }
    assert.deepEqual(match.problems, []);
    console.log('DASH OK');
  } finally {
    await match.close();
  }
})().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
