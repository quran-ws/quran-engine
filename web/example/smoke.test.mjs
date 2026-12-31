// The web example's UI smoke test (docs/standards/TESTING.md, docs/EXAMPLE-APP.md): open page
// 440, click a word, and check that the app highlights it. Then the letter controls: a letter
// tap when the page has a letter layer, the disabled state when it has none. Then, on each
// mushaf that has data: page 2 is dressed, tajweed colours the page, and an address that serves
// nothing shows a sentence in place of the page. Chromium runs the built example from dist/web.
//
// Run:
//   python3 web/example/build.py dev        # dist/web, with pages/ linked to dist/pages
//   cd web/example && npm ci && npx playwright install chromium && npm test
//
// The test reads the app through the handle it already sets, window.__qvp, and through the
// pixels of the canvas. Without dist/web or dist/pages it skips with a hint. With
// QVP_REQUIRE_DATA set, as in CI, it fails instead.
import { createServer } from 'node:http';
import { existsSync, readFileSync, statSync } from 'node:fs';
import { extname, join, normalize } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const root = fileURLToPath(new URL('../../dist/web/', import.meta.url));
for (const need of ['index.html', 'qvp_ffi.wasm', 'qvp/v1.0.0/hafs-kfgqpc-1441/440.qvp']) {
  if (existsSync(join(root, need))) continue;
  const what = `dist/web/${need} is missing; run scripts/sync-test-data.sh and python3 web/example/build.py dev`;
  if (process.env.QVP_REQUIRE_DATA) throw new Error(what);
  console.log(`skip ${what}`);
  process.exit(0);
}

// A static server for dist/web. It follows the pages/ link that build.py makes.
const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.json': 'application/json' };
const server = createServer((req, res) => {
  const path = normalize(decodeURIComponent(new URL(req.url, 'http://x').pathname)).replace(/^(\.\.[/\\])+/, '');
  const file = join(root, path === '/' ? 'index.html' : path);
  if (!file.startsWith(root) || !existsSync(file) || !statSync(file).isFile()) { res.writeHead(404); res.end(); return; }
  res.writeHead(200, { 'content-type': types[extname(file)] || 'application/octet-stream' });
  res.end(readFileSync(file));
});
await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
const base = `http://127.0.0.1:${server.address().port}/`;

// The pixels of the canvas that are the selection colour #1a73e8: the highlighted ink, or the
// band over the paper. Light paper and dark ink have blue at most a few levels above red.
// The count, or 0 when it is not above `min`, so that waitForFunction can poll it.
const bluePixels = min => {
  const cv = document.getElementById('cv');
  const d = cv.getContext('2d').getImageData(0, 0, cv.width, cv.height).data;
  let n = 0;
  for (let i = 0; i < d.length; i += 4) if (d[i + 2] - d[i] > 25 && d[i + 2] >= d[i + 1]) n++;
  return n > min ? n : 0;
};

const browser = await chromium.launch();
const errors = [];
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, colorScheme: 'light' });
  page.on('pageerror', e => errors.push(e.message));
  await page.goto(base + '?p=440');
  await page.waitForFunction(() => window.__qvp && window.__qvp.S.n === 440 && window.__qvp.S.page, null, { timeout: 15000 });
  console.log('ok  the example opens page 440');

  const before = await page.evaluate(bluePixels, -1);
  // a border or a tajweed scheme has blue of its own, so the click is judged by what it adds

  // Halfway down the page view, right of centre. At this viewport the page fits the view's
  // height, and that point is on the fourth line of Yasin (surah 36), which starts on page 440.
  const stage = page.locator('#stage');
  const box = await stage.boundingBox();
  const at = { x: box.width * 0.7, y: box.height * 0.5 };
  await stage.click({ position: at });

  const word = await page.waitForFunction(() => {
    const { S } = window.__qvp;
    return S.selWord >= 0 && S.page.wordKey(S.selWord);
  }, null, { timeout: 5000 }).then(h => h.jsonValue());
  if (!word.startsWith('36:')) throw new Error(`the click resolved to ${word}, not a word of surah 36`);
  const shown = await page.locator('#selInfo').innerText();
  if (!shown.includes(word)) throw new Error(`the selection panel does not show ${word}: ${shown}`);
  console.log(`ok  the click selects word ${word}, and the panel shows it`);

  // The engine gives the boxes of a highlight from the next tick, so wait for a frame to pass.
  const boxes = await page.waitForFunction(() => window.__qvp.S.page.highlightBoxesView().length, null, { timeout: 5000 })
    .then(h => h.jsonValue(), () => 0);
  if (!boxes) throw new Error('the engine has no highlight boxes after the click');
  // The highlight fades in over the app's transition time; wait for the canvas to show it.
  const after = await page.waitForFunction(bluePixels, before + 200, { timeout: 5000 }).then(h => h.jsonValue());
  console.log(`ok  highlight boxes from the engine: ${boxes}; selection-blue pixels on the canvas: ${after} (${before} before)`);

  // A click on the same word clears the highlight, as on every platform.
  await stage.click({ position: at });
  await page.waitForFunction(() => window.__qvp.S.selWord === -1, null, { timeout: 5000 });
  // The highlight fades out over the app's transition time, then the engine drops its boxes.
  await page.waitForFunction(() => window.__qvp.S.page.highlightBoxesView().length === 0, null, { timeout: 5000 });
  console.log('ok  a second click on the word clears the selection and its highlight');

  // Letters (docs/EXAMPLE-APP.md, feature 12). The layer is optional data: with it, a tap in
  // letter mode adds one letter rule. Without it, the controls are disabled and say so.
  if (await page.evaluate(() => window.__qvp.S.letters)) {
    await page.click('#tapTarget [data-tap="letter"]');
    await stage.click({ position: at });
    const hit = await page.waitForFunction(() => {
      const { S } = window.__qvp;
      return S.letterHandles.length === 1 && S.letterHit && S.letterHit.letter >= 0 && S.letterHit.wordKey;
    }, null, { timeout: 5000 }).then(h => h.jsonValue());
    const shown = await page.locator('#letterInfo').innerText();
    if (!shown.includes(hit) || !/U\+[0-9A-F]{4}/.test(shown)) throw new Error(`the letter line does not show the hit in ${hit}: ${shown}`);
    if (await page.evaluate(() => window.__qvp.S.selWord) !== -1) throw new Error('a tap in letter mode selected a word');
    // the rule is in the engine: the page's style handles hold the one the app kept
    const kept = await page.evaluate(() => { const { S } = window.__qvp; return S.page.styleHandles().includes(S.letterHandles[0]); });
    if (!kept) throw new Error('the engine does not hold the letter rule');
    await page.click('#letterClear');
    await page.waitForFunction(() => window.__qvp.S.letterHandles.length === 0, null, { timeout: 5000 });
    console.log(`ok  a tap in letter mode colours one letter of ${hit}, and "Clear letters" removes the rule`);
  } else {
    const off = await page.evaluate(() => [...document.querySelectorAll('#tapTarget [data-tap="letter"], #tapTarget [data-tap="mark"], #letterEvery, #letterClear, #letterColors button')].every(el => el.disabled));
    const line = await page.evaluate(() => document.getElementById('letterInfo').textContent);
    if (!off || line !== 'no letter layer for this page') throw new Error(`with no letter layer the controls are not disabled (${off}) or the line is wrong: ${line}`);
    console.log('ok  no letter layer for page 440: the letter controls are disabled and say so');
  }

  // Both mushafs (features 0, 14 and 15). hafs-kfgqpc-1405 has its own data folder.
  for (const mushaf of ['hafs-kfgqpc-1441', 'hafs-kfgqpc-1405']) {
    if (!existsSync(join(root, `qvp/v1.0.0/${mushaf}/002.qvp`))) { console.log(`skip ${mushaf}: no data for it`); continue; }
    await page.goto(`${base}?mushaf=${mushaf}&p=2`);
    await page.waitForFunction(() => window.__qvp && window.__qvp.S.n === 2 && window.__qvp.S.page, null, { timeout: 30000 });
    if (existsSync(join(root, `qvp/v1.0.0/${mushaf}/ornaments.qvo`))) {
      await page.waitForFunction(() => window.__qvp.S.page.dressInfo()?.pageFrame != null, null, { timeout: 30000 });
      console.log(`ok  ${mushaf}: page 2 wears a page frame`);
    }
    if (existsSync(join(root, `tajweed/v0.6.0/${mushaf}/dar-al-maarifa.qtd`)) && await page.evaluate(() => window.__qvp.S.letters)) {
      await page.waitForFunction(() => window.__qvp.S.page.styleHandles().length > 0, null, { timeout: 5000 });
      console.log(`ok  ${mushaf}: tajweed colours are on page 2`);
    }
  }
  // a dressed reader turns to page 2, whose decorated frame is still on its way: no frame drawn
  // in the wait shows a page without what it wears
  if (existsSync(join(root, 'qvp/v1.0.0/hafs-kfgqpc-1441/ornaments.qvo'))) {
    await page.goto(`${base}?mushaf=hafs-kfgqpc-1441&p=440`);
    await page.waitForFunction(() => window.__qvp?.S.n === 440 && window.__qvp.S.page, null, { timeout: 30000 });
    await page.evaluate(() => {
      const style = document.getElementById('dressStyle');
      style.value = [...style.options].find(o => o.value && o.value !== 'mixed').value;
      style.dispatchEvent(new Event('change'));
    });
    await page.waitForFunction(() => window.__qvp.S.page.dressInfo()?.pageFrame != null, null, { timeout: 30000 });
    await page.route('**/opening-*.qvo', async route => { await new Promise(done => setTimeout(done, 2000)); await route.continue(); });
    await page.evaluate(() => { window.__turn = window.__qvp.loadPage(2); });
    await page.waitForTimeout(500);
    const during = await page.evaluate(() => ({ page: window.__qvp.S.n, worn: window.__qvp.S.page.dressInfo()?.pageFrame != null }));
    if (!during.worn) throw new Error(`page ${during.page} is in view without its dress while the opening frame loads`);
    await page.evaluate(() => window.__turn);
    if (await page.evaluate(() => window.__qvp.S.n !== 2 || window.__qvp.S.page.dressInfo()?.pageFrame == null)) throw new Error('page 2 did not arrive dressed');
    console.log('ok  the page in view keeps its dress until page 2 arrives with its own');
    await page.unroute('**/opening-*.qvo');

    // the reader's way: a page with its border, page 1 in its decorated frame, and back again. The
    // set takes the frame's file while it is worn
    const style = 'hafs-kfgqpc-1441';
    if (existsSync(join(root, `qvp/v1.0.0/hafs-kfgqpc-1441/opening/opening-${style}.qvo`))) {
      const worn = () => page.evaluate(() => {
        const { page } = window.__qvp.S, info = page.dressInfo();
        return { page: window.__qvp.S.n, frame: info?.pageFrame, opening: page.dressDrawList().filter(d => d.kind === 'opening_frame').length, notice: !document.getElementById('dressNotice').hidden };
      });
      const turn = async n => { await page.evaluate(n => window.__qvp.loadPage(n), n); return worn(); };
      await page.reload();
      await page.waitForFunction(() => window.__qvp?.S.page, null, { timeout: 30000 });
      await page.evaluate(style => {
        const select = document.getElementById('dressStyle');
        select.value = style;
        select.dispatchEvent(new Event('change'));
      }, style);
      const first = await turn(42), one = await turn(1), back = await turn(42);
      if (first.frame == null || first.opening || !one.opening || back.frame !== first.frame || back.opening || one.notice)
        throw new Error(`page 42, page 1 and back: ${JSON.stringify([first, one, back])}`);
      console.log('ok  page 42 in a border, page 1 in the decorated frame, and page 42 again');

      // a frame that does not come is said on the page, and asked for again
      await page.route('**/opening-*.qvo', route => route.abort());
      await page.reload();
      await page.waitForFunction(() => window.__qvp?.S.page, null, { timeout: 30000 });
      await page.evaluate(style => {
        const select = document.getElementById('dressStyle');
        select.value = style;
        select.dispatchEvent(new Event('change'));
      }, style);
      const missing = await turn(1);
      if (!missing.notice || missing.opening) throw new Error(`a frame that did not load is not said: ${JSON.stringify(missing)}`);
      await page.unroute('**/opening-*.qvo');
      await turn(42);
      const again = await turn(1);
      if (again.notice || !again.opening) throw new Error(`the frame is not asked for again: ${JSON.stringify(again)}`);
      console.log('ok  a decorated frame that does not load is said on the page');
    }
  }

  await page.goto(`${base}?base=${encodeURIComponent(base + 'nothing-here')}`);
  await page.waitForSelector('#pageError:not([hidden])', { timeout: 15000 });
  const said = await page.locator('#pageErrorText').innerText();
  if (!/nothing-here\/qvp\/.*\.qvp.*404/.test(said)) throw new Error(`the error does not name the file and the reason: ${said}`);
  console.log('ok  a base address that serves nothing is said in place of the page');

  if (errors.length) throw new Error(`the page threw: ${errors.join('; ')}`);
} finally {
  await browser.close();
  server.close();
}
