const assert = require('node:assert/strict');
const path = require('path');
const { openMatch, wait } = require('./match-driver');

const [dir, hero, ...packs] = process.argv.slice(2);
const forms = packs.length - 1;
const AIMS = {
  1: ['ArrowLeft'],
  2: ['ArrowLeft', 'ArrowUp'],
  7: ['ArrowDown+ArrowLeft', 'ArrowLeft', 'ArrowUp+ArrowLeft', 'ArrowUp', 'ArrowUp+ArrowRight', 'ArrowRight', 'ArrowDown+ArrowRight'],
}[forms];
const read = 'JSON.parse(window.__ume_state || "null")';

async function install(match) {
  for (const pack of packs) {
    const before = (await match.state()).roster.chars;
    await match.page.setInputFiles('#ume-file', path.resolve(pack));
    await match.page.waitForFunction(`(s => s && !s.import.busy && !s.import.queued && s.roster.chars > ${before})(${read})`, null, { timeout: 180000 });
  }
}

(async () => {
  assert.ok(AIMS, 'usage: linked-form-smoke.js <web/dist> <id of the first fighter> <its pack> <pack of each form...> (1, 2 or 7 forms)');
  const match = await openMatch({ dir, query: 'e2e=1', settings: { mute: 1 }, shotDir: process.env.WEB_SMOKE_SHOTS, label: 'linked' });
  try {
    await match.page.waitForFunction(`${read}?.roster`, null, { timeout: 90000 });
    await install(match);
    const url = new URL(match.page.url());
    url.search = `?e2e=1&p1=${hero}&modo=treino&luta=1`;
    await match.page.goto(url.href);
    await match.page.locator('#boot').waitFor({ state: 'detached', timeout: 60000 });
    await match.page.locator('#glcanvas').click();
    const wears = form => match.page.waitForFunction(`(s => s?.screen === 'fight' && s.clock?.round_state === 2 && (p => p?.form === ${form} && p.state === 0)(s.fighters.find(f => f.side === 0)))(${read})`, null, { timeout: 120000 });
    await wears(0);
    const seen = [(await match.state()).fighters[0].char];
    await match.shot('0');
    for (let form = 1; form <= forms; form++) {
      const aim = AIMS[form - 1].split('+');
      await match.setKeys(new Set(['t']));
      await match.frames(4);
      await match.setKeys(new Set(['t', ...aim]));
      await match.frames(6);
      await match.shot(`${form}-wheel`);
      await match.setKeys(new Set(aim));
      await match.frames(2);
      await match.setKeys(new Set());
      await wears(form);
      const state = await match.state();
      seen.push(state.fighters[0].char);
      await match.shot(String(form));
      console.log(`form ${form}: ${seen.at(-1)}, wasm ${state.wasm_mb} MiB`);
    }
    assert.equal(new Set(seen).size, forms + 1, `each form is another fighter: ${seen}`);
    assert.deepEqual(match.problems, []);
    console.log('LINKED FORMS OK');
  } finally {
    await match.close();
  }
})().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
