const { openMatch, wait } = require('./match-driver');
const dir = process.argv[2] || 'web/dist';
const shotDir = process.env.WEB_SMOKE_SHOTS;
const query = 'e2e=1&p1=kaito&p2=shion&modo=cpu&luta=1';
const settings = { round_time: 0, mute: 1, rounds: 1 };

async function until(session, what, test, ms = 120000) {
  const started = Date.now();
  while (Date.now() - started < ms) {
    const s = await session.state().catch(() => null);
    if (s && test(s)) return s;
    await wait(300);
  }
  throw new Error(`timed out waiting for ${what}`);
}

const cacheReport = page => page.evaluate(async () => {
  const out = {};
  for (const name of await caches.keys()) out[name] = (await (await caches.open(name)).keys()).map(r => new URL(r.url).pathname.split('/').slice(-2).join('/'));
  return out;
});

(async () => {
  const session = await openMatch({ dir, query, settings, shotDir, label: 'offline' });
  const { page, problems } = session;
  const failed = [];
  page.on('requestfailed', r => failed.push(r.url().split('/').slice(-2).join('/')));
  try {
    await page.evaluate(async () => {
      await navigator.serviceWorker.register('sw.js');
      await navigator.serviceWorker.ready;
      if (!navigator.serviceWorker.controller) await new Promise(ok => navigator.serviceWorker.addEventListener('controllerchange', ok, { once: true }));
    });
    await page.reload();
    await until(session, 'online fight', s => s.screen === 'fight' && s.clock && s.clock.tick > 60);
    await wait(2500);
    const online = await cacheReport(page);
    const data = online['ume-data-v1'] || [];
    console.log(`caches after online fight: ${Object.entries(online).map(([k, v]) => `${k}=${v.length}`).join(', ')}`);
    for (const id of ['kaito.pack', 'shion.pack']) if (!data.some(p => p.endsWith(id))) problems.push(`${id} was not cached for offline play`);
    await page.context().setOffline(true);
    failed.length = 0;
    await page.reload();
    const s = await until(session, 'offline fight', s => s.screen === 'fight' && s.clock && s.clock.tick > 120);
    await session.shot('offline-fight');
    console.log(`offline fight reached tick ${s.clock.tick}; failed offline requests: ${failed.length ? failed.join(', ') : 'none'}`);
    if (failed.some(f => /\.(pack|wasm)$/.test(f))) problems.push(`offline fight could not load: ${failed.join(', ')}`);
  } catch (e) {
    problems.push(e.message);
  } finally {
    await session.close();
  }
  if (problems.length) { console.error(`WEB OFFLINE SMOKE FAILED\n${problems.join('\n')}`); process.exit(1); }
  console.log('WEB OFFLINE SMOKE OK');
})();
