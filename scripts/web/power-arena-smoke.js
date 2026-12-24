const assert = require('node:assert/strict');
const { openMatch } = require('./match-driver');

async function run() {
  const match = await openMatch({
    dir: process.argv[2] || 'web/dist',
    query: 'e2e=1&p1=kaito&p2=shion&modo=arena&luta=1',
    settings: { difficulty: 1, mute: 1 },
    shotDir: process.env.WEB_SMOKE_SHOTS,
    label: 'power-arena',
  });
  const wait = (step, height = 0) => match.page.waitForFunction(({ step, height }) => {
    const state = JSON.parse(window.__ume_state || 'null');
    const clock = state?.clock;
    const player = state?.fighters?.find(f => f.side === 0);
    if (state?.screen !== 'fight' || !clock?.arena || !player) return false;
    switch (step) {
      case 'start': return clock.round_state === 2;
      case 'approach': return player.x < -184 && player.x > -250;
      case 'touch': return player.ground <= height && player.y === player.ground;
      case 'land': return player.ground <= height && player.y === player.ground && player.state === 0;
      case 'edge': return player.x < -clock.arena_half + 44 && clock.round_state === 2;
      case 'fall': return player.state === 19903 && player.alive && player.y > 12;
      case 'result': return clock.winner === 1 && !player.alive && player.x < -clock.arena_half && player.y >= 184;
      default: return false;
    }
  }, { step, height }, { timeout: 35000 });
  const hop = async () => {
    await match.page.keyboard.down('ArrowUp');
    await match.page.waitForFunction(() => {
      const state = JSON.parse(window.__ume_state || 'null');
      const player = state?.fighters?.find(f => f.side === 0);
      return !!player && player.y < player.ground - 2;
    }, null, { timeout: 8000 });
    await match.page.keyboard.up('ArrowUp');
  };
  const rise = (y) => match.page.waitForFunction((y) => {
    const state = JSON.parse(window.__ume_state || 'null');
    const player = state?.fighters?.find(f => f.side === 0);
    return !!player && player.y < y;
  }, y, { timeout: 8000 });
  const doubleJumpRight = async () => {
    await match.page.keyboard.down('ArrowRight');
    await hop();
    await rise(-132);
    await match.page.keyboard.press('ArrowUp', { delay: 90 });
  };
  const shot = async (name) => {
    await match.page.keyboard.press('Escape');
    await match.page.waitForFunction(() => JSON.parse(window.__ume_state || 'null')?.paused === true, null, { timeout: 5000 });
    await match.shot(name);
    await match.page.keyboard.press('Escape');
    await match.page.waitForFunction(() => JSON.parse(window.__ume_state || 'null')?.paused === false, null, { timeout: 5000 });
  };

  try {
    await wait('start');
    await shot('start');
    await match.page.keyboard.down('ArrowLeft');
    await wait('approach');
    await match.page.keyboard.up('ArrowLeft');
    await hop();
    await wait('land', -64);
    await shot('platform');
    await doubleJumpRight();
    await wait('touch', -128);
    await match.page.keyboard.up('ArrowRight');
    await wait('land', -128);
    await shot('second-tier');
    await match.page.keyboard.down('ArrowLeft');
    await wait('edge');
    await shot('edge');
    await wait('fall');
    await shot('fall');
    await wait('result');
    await match.page.keyboard.up('ArrowLeft');
    await shot('ring-out');
    assert.deepEqual(match.problems, []);
    console.log('POWER ARENA OK platform ascent, arena edge, ring-out');
  } finally {
    await match.close();
  }
}

run().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
