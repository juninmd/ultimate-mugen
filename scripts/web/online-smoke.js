const { openMatch, wait } = require('./match-driver');

const dir = process.argv[2] || 'web/dist';
const signal = process.argv[3] || 'ws://127.0.0.1:8787';
const shotDir = process.argv[4] || 'online-shots';
const extraArgs = ['--disable-features=WebRtcHideLocalIpsWithMdns'];
const query = `e2e=1&signal=${encodeURIComponent(signal)}`;

async function until(m, what, test, ms = 60000) {
  const end = Date.now() + ms;
  for (;;) {
    const s = await m.state();
    if (s && test(s)) return s;
    if (m.problems.length) throw new Error(`${what}: ${m.problems.join(' | ')}`);
    if (Date.now() > end) throw new Error(`${what}: timed out, last screen ${s && s.screen}`);
    await m.frames(10);
  }
}

const phase = m => m.page.evaluate(() => window.ume_online.phase());

async function untilPhase(m, want, ms = 30000) {
  const end = Date.now() + ms;
  for (let p = await phase(m); p !== want; p = await phase(m)) {
    if (p === 'error' || Date.now() > end) throw new Error(`phase ${p} (wanted ${want}): ${await m.page.evaluate(() => window.ume_online.error())}`);
    await m.frames(10);
  }
}

(async () => {
  const host = await openMatch({ dir, query, settings: {}, shotDir, label: 'host', extraArgs });
  let guest;
  try {
    await until(host, 'host title', s => s.screen === 'title');
    await host.tap('Enter');
    await until(host, 'host menu', s => s.screen === 'menu');
    await host.tap('ArrowUp');
    await host.tap('ArrowUp');
    await host.tap('ArrowUp');
    await host.tap('ArrowUp');
    await host.tap('ArrowUp');
    await until(host, 'online slot', s => s.menu_cur === 13);
    await host.shot('menu');
    await host.tap('Enter');
    await until(host, 'online screen', s => s.screen === 'online');
    await host.shot('lobby-idle');
    await host.tap('Enter');
    await untilPhase(host, 'waiting');
    const code = await host.page.evaluate(() => window.ume_online.code());
    await host.shot('room');
    guest = await openMatch({ dir, query: `${query}&sala=${code}`, settings: {}, shotDir, label: 'guest', extraArgs });
    await until(guest, 'guest online screen', s => s.screen === 'online');
    await untilPhase(host, 'open');
    await untilPhase(guest, 'open');
    if (await guest.page.evaluate(() => location.search.includes('sala='))) throw new Error('room code stayed in the URL');
    await host.tap('ArrowRight');
    await host.frames(30);
    await host.shot('lobby-open');
    await guest.shot('lobby-open');
    await guest.tap('Enter');
    await host.tap('Enter');
    const [hs, gs] = await Promise.all([until(host, 'host fight', s => s.screen === 'fight' && s.net), until(guest, 'guest fight', s => s.screen === 'fight' && s.net)]);
    if (hs.net.side !== 0 || gs.net.side !== 1) throw new Error(`sides ${hs.net.side}/${gs.net.side}`);
    const keys = [['ArrowRight', 'KeyA'], ['ArrowLeft', 'KeyS'], ['ArrowRight', 'KeyD'], ['ArrowUp'], ['KeyA', 'KeyS']];
    for (let i = 0; i < 24; i++) {
      await host.setKeys(new Set(keys[i % keys.length]));
      await guest.setKeys(new Set(keys[(i + 2) % keys.length]));
      await wait(250);
      if (i === 12) await Promise.all([host.shot('fight'), guest.shot('fight')]);
    }
    await host.setKeys(new Set());
    await guest.setKeys(new Set());
    await wait(1500);
    const [h, g] = await Promise.all([host.state(), guest.state()]);
    const report = { host: h.net, guest: g.net, fighters: [h.fighters.map(f => f.life), g.fighters.map(f => f.life)] };
    console.log(JSON.stringify(report));
    if (!h.net || !g.net) throw new Error('a side left the netplay session');
    if (h.net.lost || g.net.lost) throw new Error('connection lost during the fight');
    if (h.net.desyncs || g.net.desyncs) throw new Error('desync detected');
    if (h.net.ticks < 120 || g.net.ticks < 120) throw new Error('the fight did not advance');
    const combo = [['ArrowRight'], ['KeyE'], ['KeyD'], ['KeyW'], ['ArrowRight', 'KeyS']];
    for (let i = 0; i < 900 && (await host.state()).screen === 'fight'; i++) {
      await host.setKeys(new Set(combo[i % combo.length]));
      await wait(120);
    }
    await host.setKeys(new Set());
    await Promise.all([until(host, 'host results', s => s.screen === 'results', 60000), until(guest, 'guest results', s => s.screen === 'results', 60000)]);
    await host.shot('results');
    await host.tap('Enter');
    await guest.tap('Enter');
    await Promise.all([until(host, 'host back in the room', s => s.screen === 'online'), until(guest, 'guest back in the room', s => s.screen === 'online')]);
    if ((await phase(host)) !== 'open' || (await phase(guest)) !== 'open') throw new Error('the room closed after the fight');
    await host.shot('rematch-lobby');
    const problems = [...host.problems, ...guest.problems];
    if (problems.length) throw new Error(problems.join(' | '));
    console.log('WEB ONLINE SMOKE OK');
  } catch (e) {
    console.error('WEB ONLINE SMOKE FAILED:', e.message);
    for (const m of [host, guest].filter(Boolean)) console.error(m.consoleTail.slice(-12).join('\n'));
    process.exitCode = 1;
  } finally {
    await host.close();
    if (guest) await guest.close();
  }
})();
