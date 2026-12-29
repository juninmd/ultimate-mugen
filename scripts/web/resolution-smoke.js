const fs = require('node:fs');
const path = require('node:path');
const { staticServer } = require('./smoke-server');
const { chromium } = require('playwright');

const dist = path.resolve(process.argv[2] || path.join(__dirname, '..', '..', 'web', 'dist'));
const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.json': 'application/json' };
const sizes = (process.env.RESOLUTIONS || '640x360 1024x768 2560x1080').split(' ').map(size => size.split('x').map(Number));
const shots = process.env.RESOLUTION_SHOTS;
const server = staticServer(dist, types);

const bordersOf = (width, height) => {
  const scale = Math.min(width / 1280, height / 720);
  const [side, top] = [(width - 1280 * scale) / 2, (height - 720 * scale) / 2];
  if (side > 1) return [{ x: 0, y: 0, width: side, height }, { x: width - side, y: 0, width: side, height }];
  if (top > 1) return [{ x: 0, y: 0, width, height: top }, { x: 0, y: height - top, width, height: top }];
  return [];
};

const shadesIn = (page, picture) => page.evaluate(async data => {
  const bitmap = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob());
  const context = new OffscreenCanvas(bitmap.width, bitmap.height).getContext('2d');
  context.drawImage(bitmap, 0, 0);
  const pixels = context.getImageData(0, 0, bitmap.width, bitmap.height).data;
  const shades = new Set();
  for (let at = 0; at < pixels.length; at += 4) shades.add((pixels[at] >> 2) << 12 | (pixels[at + 1] >> 2) << 6 | pixels[at + 2] >> 2);
  return shades.size;
}, picture.toString('base64'));

async function visit(browser, url, [width, height]) {
  const page = await browser.newPage({ viewport: { width, height } });
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  page.on('console', message => { if (/panicked|PanicHookInfo/.test(message.text())) errors.push(message.text()); });
  await page.goto(url);
  const on = screen => page.waitForFunction(name => JSON.parse(window.__ume_state || 'null')?.screen === name, screen, { timeout: 60000 });
  await on('title');
  await page.locator('#glcanvas').focus();
  await page.keyboard.press('Enter', { delay: 250 });
  await on('menu');
  await page.waitForTimeout(2500);
  const canvas = await page.locator('#glcanvas').boundingBox();
  if (canvas.width !== width || canvas.height !== height) throw new Error(`${width}x${height}: the canvas is ${canvas.width}x${canvas.height}`);
  if (shots) {
    fs.mkdirSync(shots, { recursive: true });
    await page.screenshot({ path: path.join(shots, `menu-${width}x${height}.png`) });
  }
  for (const clip of bordersOf(width, height)) {
    const shades = await shadesIn(page, await page.screenshot({ clip }));
    if (shades < 24) throw new Error(`${width}x${height}: the border at ${clip.x},${clip.y} has no picture, ${shades} shades`);
  }
  await page.close();
  if (errors.length) throw new Error(`${width}x${height}: ${errors.join('\n')}`);
}

(async () => {
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader'] });
  const url = `http://127.0.0.1:${server.address().port}/index.html?e2e=1`;
  for (const size of sizes) await visit(browser, url, size);
  await browser.close();
  server.close();
  console.log(`WEB RESOLUTION OK ${sizes.map(size => size.join('x')).join(' ')}`);
})().catch(error => {
  console.error('WEB RESOLUTION FAILED', error);
  process.exit(1);
});
