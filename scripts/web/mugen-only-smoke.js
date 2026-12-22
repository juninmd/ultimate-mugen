const { openMatch, wait } = require('./match-driver');

const dir = process.argv[2] || 'web/dist';
const shotDir = process.env.WEB_SMOKE_SHOTS;
const MODES = (process.env.MUGEN_ONLY_MODES || 'story:0,arcade:1,survival:2,versus:3,arena:10,tower:11,tournament:12,boss:15').split(',').map(m => m.split(':'));
const FROM_MUGEN = /^mugen:/;

(async () => {
  const problems = [];
  for (const [mode, item] of MODES) {
    const game = await openMatch({ dir, query: 'e2e=1', settings: { mute: 1, gamespeed: 2, mugen_only: 1, skip_intros: 1 }, shotDir, label: mode });
    const screen = async () => (await game.state())?.screen;
    const until = async (want, ms) => {
      const end = Date.now() + ms;
      for (; Date.now() < end; await wait(400)) {
        const now = await screen();
        if (now === want) return true;
        if (now) await game.tap('Enter');
        if (now === 'select') await game.tap('ArrowRight');
      }
      return false;
    };
    if (!await until('menu', 40000)) game.problems.push('never reached the menu');
    if (mode === MODES[0][0]) await game.shot('menu');
    for (let guard = 0; guard < 20 && (await game.state()).menu_cur !== Number(item); guard++) await game.tap('ArrowDown');
    await game.tap('Enter');
    await wait(900);
    await game.shot('opened');
    const reached = await until('fight', 45000);
    await wait(1500);
    await game.shot('fight');
    const state = await game.state();
    const ids = [...new Set((state?.fighters || []).map(f => f.char))];
    if (!reached) game.problems.push(`stopped at ${state?.screen}`);
    if (!ids.length || ids.some(id => !FROM_MUGEN.test(id))) game.problems.push(`unexpected fighters: ${ids.join(', ') || 'none'}`);
    console.log(`${game.problems.length ? 'FAIL' : 'PASS'} ${mode}: ${state?.screen} with ${ids.join(', ')}`);
    problems.push(...game.problems.map(p => `${mode}: ${p}`));
    await game.close();
  }
  if (problems.length) console.error(problems.join('\n'));
  process.exit(problems.length ? 1 : 0);
})().catch(e => { console.error('SCRIPT FAIL', e); process.exit(2); });
