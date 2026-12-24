const { openMatch, wait } = require('./match-driver');
const dir = process.argv[2] || 'web/dist';
const shotDir = process.env.WEB_SMOKE_SHOTS;
const SHEETS = 14;

async function until(session, what, test, ms = 60000) {
  const started = Date.now();
  while (Date.now() - started < ms) {
    const s = await session.state().catch(() => null);
    if (s && test(s)) return s;
    await wait(250);
  }
  throw new Error(`timed out waiting for ${what}`);
}

(async () => {
  const session = await openMatch({ dir, query: 'e2e=1', settings: { mute: 1 }, shotDir, label: 'sheets' });
  const { problems } = session;
  try {
    await until(session, 'title', s => s.screen === 'title');
    await session.tap('Enter');
    await until(session, 'menu', s => s.screen === 'menu');
    await session.tap('ArrowUp');
    await session.tap('ArrowUp');
    await session.tap('ArrowUp');
    await session.tap('ArrowUp');
    await until(session, 'sheets slot', s => s.menu_cur === SHEETS);
    await wait(600);
    await session.shot('menu');
    await session.tap('Enter');
    await until(session, 'sheet screen', s => s.screen === 'mugen');
    await wait(2500);
    await session.shot('first');
    await session.tap('ArrowRight');
    await wait(2500);
    await session.shot('second');
    await session.tap('ArrowRight');
    for (let i = 0; i < 3; i++) await session.tap('ArrowDown');
    await wait(1500);
    await session.shot('move-preview');
    for (let i = 0; i < 3; i++) {
      const before = (await session.state()).roster.sheet_frames;
      await session.tap('ArrowDown');
      await wait(1500);
      const drawn = (await session.state()).roster.sheet_frames - before;
      if (drawn < 10) problems.push(`move preview drew ${drawn} frames in 1.5 s for move ${i + 1}`);
    }
    await session.tap('Escape');
    const back = await until(session, 'menu after the sheet', s => s.screen === 'menu');
    if (back.menu_cur !== SHEETS) problems.push(`back from the sheet landed on menu slot ${back.menu_cur}, expected ${SHEETS}`);
    await session.tap('Enter');
    await until(session, 'sheet screen again', s => s.screen === 'mugen');
    await wait(1500);
    await session.tap('Enter');
    await until(session, 'training select from the sheet', s => s.screen === 'select');
    await wait(1200);
    await session.shot('train-select');
  } catch (e) {
    problems.push(e.message);
  } finally {
    await session.close();
  }
  if (problems.length) { console.error(`WEB SHEETS SMOKE FAILED\n${problems.join('\n')}`); process.exit(1); }
  console.log('WEB SHEETS SMOKE OK');
})();
