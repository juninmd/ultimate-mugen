// Fatal-error smoke: an uncaught wasm trap (panic, OOM abort) must show a message and a reload button, not a frozen canvas.
// Usage: node scripts/web/fatal-smoke.js [web/dist]   (build first with ./scripts/build-web.sh; WEB_SMOKE_SHOTS=<dir> keeps the screenshots)
const path = require('path');
const { staticServer } = require('./smoke-server');
const { chromium } = require('playwright');
const dir = path.resolve(process.argv[2] || path.join(__dirname, '..', '..', 'web', 'dist'));
const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.json': 'application/json', '.webmanifest': 'application/manifest+json', '.zip': 'application/zip' };
const shots = process.env.WEB_SMOKE_SHOTS;
const server = staticServer(dir, types);
(async () => {
  await new Promise(ok => server.listen(0, '127.0.0.1', ok));
  const url = `http://127.0.0.1:${server.address().port}/index.html`;
  const b = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader'] });
  const cases = [
    { name: 'trap', query: '', detail: /unreachable/, trap: true },
    { name: 'panic', query: '?panic=frame', detail: /MiB · panicked at .*panic reporter probe in a frame/ },
    { name: 'memory', query: '?panic=memory', message: /ran out of memory\. Turn off/, detail: /allocation of \d+ bytes failed/ },
  ];
  const failures = [];
  for (const { name, query, message = /./, detail, trap } of cases) {
    const p = await b.newPage({ viewport: { width: 1280, height: 720 } });
    await p.goto(url + query);
    if (trap) {
      await p.waitForSelector('#boot', { state: 'detached', timeout: 120000 });
      await p.evaluate(() => setTimeout(() => { throw new WebAssembly.RuntimeError('unreachable'); }, 0));
    }
    await p.waitForSelector('#fatal.on', { timeout: 60000 }).catch(() => {});
    const text = id => p.evaluate(id => document.getElementById(id)?.textContent || '', id);
    const seen = { name, message: await text('fataltx'), detail: await text('fataldetail'), button: await text('fatalbtn') };
    console.log(JSON.stringify(seen));
    if (shots) await p.screenshot({ path: path.join(shots, `fatal-${name}.png`) });
    if (!(await p.isVisible('#fatal')) || !seen.button || !message.test(seen.message) || !detail.test(seen.detail)) failures.push(name);
    await p.close();
  }
  await b.close();
  server.close();
  if (failures.length) { console.error(`FAIL: the overlay did not explain the error: ${failures.join(', ')}`); process.exit(1); }
  console.log('OK: every fatal error shows its cause and a reload button');
})().catch(e => { console.error(e); process.exit(1); });
