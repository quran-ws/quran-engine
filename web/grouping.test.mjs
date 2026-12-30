// The renderer gathers the pieces of a cut outline into one fill and fills every other path as
// it comes. This holds the picture, pixel for pixel, to the plain form of that rule (a map for
// every path), in headless Chrome, on several pages of one or two mushafs.
//
// Data: `dist/pages` and `dist/letters`, and a second mushaf with QVP_SECOND_DATA (a directory
// with `pages/` and `letters/`). Chrome: CHROME, or google-chrome or chromium on PATH.
import { fileURLToPath } from 'node:url';
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { existsSync, mkdtempSync, rmSync } from 'node:fs';
import { spawn, spawnSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const PAGES = ['003', '050', '255', '604'];
const root = new URL('..', import.meta.url);
const required = !!process.env.QVP_REQUIRE_DATA;
const skip = why => {
  if (required) throw new Error(why);
  console.log(`skip ${why}`);
  process.exit(0);
};

const chrome = [process.env.CHROME, 'google-chrome', 'chromium', 'chromium-browser',
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome']
  .find(c => c && spawnSync(c, ['--version']).status === 0);
if (!chrome) skip('web grouping pixels: no Chrome');
const sets = [fileURLToPath(new URL('dist/', root)), process.env.QVP_SECOND_DATA].filter(Boolean);
if (!existsSync(join(sets[0], 'pages', '003.qvp')) || !existsSync(join(sets[0], 'letters', '003.qvl')))
  skip('web grouping pixels: dist/pages or dist/letters is missing');

const source = await readFile(new URL('web/qvp.js', root), 'utf8');
const from = source.indexOf('  function inkFiller(c) {'), to = source.indexOf('\n  }\n', from) + 5;
if (from < 0 || to < 5) throw new Error('inkFiller not found in qvp.js');
/** qvp.js with another filler, its global under another name */
const variant = (name, filler) => (source.slice(0, from) + filler + source.slice(to))
  .replace('global.QVP =', `global.${name} =`);
// the rule in its plain form
const PLAIN = `  function inkFiller(c) {
    const fills = new Map();
    let last = -1;
    const joins = (page, i) => {
      if (i <= last) return false;
      for (let k = i; k > last; k--) if (!page.pathContinues(k)) return false;
      return true;
    };
    const flush = () => {
      for (const [colour, [path, , evenOdd]] of fills) { if (colour !== undefined) c.fillStyle = colour; c.fill(path, evenOdd ? 'evenodd' : 'nonzero'); }
      fills.clear();
    };
    return {
      flush,
      add(page, paths, i, colour) {
        if (!joins(page, i)) flush();
        last = i;
        const f = fills.get(colour);
        if (!f) { fills.set(colour, [paths[i], false, page.pathEvenOdd(i)]); return; }
        if (!f[1]) { const own = new Path2D(); own.addPath(f[0]); f[0] = own; f[1] = true; }
        f[0].addPath(paths[i]);
      },
    };
  }
`;
// no grouping at all: shows that the pages drawn here can tell a filler from another
const APART = `  function inkFiller(c) {
    return { flush() {}, add(page, paths, i, colour) { if (colour !== undefined) c.fillStyle = colour; c.fill(paths[i], page.pathEvenOdd(i) ? 'evenodd' : 'nonzero'); } };
  }
`;

const HTML = `<!doctype html><meta charset="utf-8">
<script src="/web/qvp.js"></script><script src="/plain.js"></script><script src="/apart.js"></script>
<script>
(async () => {
  const bytes = async url => new Uint8Array(await (await fetch(url)).arrayBuffer());
  const engine = await QVP.QvpEngine.init(await bytes('/web/qvp_ffi.wasm'));
  const results = [];
  for (let set = 0; set < ${sets.length}; set++) for (const n of ${JSON.stringify(PAGES)}) {
    const page = engine.loadPage(await bytes('/data' + set + '/pages/' + n + '.qvp'));
    page.attachLetters(await bytes('/data' + set + '/letters/' + n + '.qvl'));
    // colour every other letter of the first words, so that outlines are cut in two colours
    for (let w = 0; w < page.words.length; w++) for (const l of [0, 2]) page.style(QVP.Sel.letter(w, l), l ? '#1a73e8' : '#b00020');
    for (const [name, zoom, x, y] of [['fit', 1, 0, 0], ['zoom3', 3, -600, -400]]) {
      page.layout({ viewportW: 600, viewportH: 900 });
      page.tick(1000);
      const view = { scale: zoom, offsetX: x, offsetY: y };
      const shots = [QVP, PLAIN, APART].map(q => {
        const canvas = document.createElement('canvas');
        canvas.width = 1200; canvas.height = 1800;
        const r = new q.CanvasRenderer(canvas);
        r.draw(page, view, 2);
        return canvas.getContext('2d').getImageData(0, 0, canvas.width, canvas.height).data;
      });
      let differ = 0, apart = 0, ink = 0;
      for (let k = 3; k < shots[0].length; k += 4) {
        if (shots[0][k]) ink++;
        for (let c = k - 3; c <= k; c++) if (shots[0][c] !== shots[1][c]) { differ++; break; }
        for (let c = k - 3; c <= k; c++) if (shots[0][c] !== shots[2][c]) { apart++; break; }
      }
      results.push({ set, page: n, view: name, ink, differ, apart });
    }
    page.free();
  }
  await fetch('/result', { method: 'POST', body: 'RESULT ' + JSON.stringify(results) });
})().catch(e => fetch('/result', { method: 'POST', body: 'FAILED ' + (e && e.stack || e) }));
</script>`;

let report;
const reported = new Promise(done => (report = done));
const server = createServer(async (req, res) => {
  if (req.method === 'POST') {
    let body = '';
    for await (const chunk of req) body += chunk;
    res.end();
    return report(body);
  }
  const url = req.url.split('?')[0];
  const send = (body, type) => { res.writeHead(200, { 'content-type': type }); res.end(body); };
  try {
    if (url === '/') return send(HTML, 'text/html');
    if (url === '/plain.js') return send(variant('PLAIN', PLAIN), 'text/javascript');
    if (url === '/apart.js') return send(variant('APART', APART), 'text/javascript');
    if (url === '/web/qvp.js') return send(source, 'text/javascript');
    if (url === '/web/qvp_ffi.wasm') return send(await readFile(new URL('web/qvp_ffi.wasm', root)), 'application/wasm');
    const data = url.match(/^\/data(\d)\/(pages|letters)\/(\d{3}\.qv[pl])$/);
    if (data && sets[data[1]]) return send(await readFile(join(sets[data[1]], data[2], data[3])), 'application/octet-stream');
  } catch { /* answered below */ }
  res.writeHead(404); res.end();
});
await new Promise(done => server.listen(0, '127.0.0.1', done));
const profile = mkdtempSync(join(tmpdir(), 'qvp-grouping-'));
// the page reports its result itself: real time, however busy the machine
const child = spawn(chrome, ['--headless=new', `--user-data-dir=${profile}`, '--no-first-run',
  '--remote-debugging-port=0', `http://127.0.0.1:${server.address().port}/`], { stdio: 'ignore' });
const gone = new Promise(done => child.on('close', done));
let limit;
const out = await Promise.race([reported,
  gone.then(() => 'FAILED Chrome ended'),
  new Promise(done => (limit = setTimeout(done, 240000, 'FAILED no result in 240 s')))]);
clearTimeout(limit);
child.kill('SIGKILL');
await gone;
server.closeAllConnections();
server.close();
rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });

if (!out.startsWith('RESULT ')) throw new Error('web grouping pixels: the page did not finish: ' + out);
const results = JSON.parse(out.slice('RESULT '.length));
for (const r of results) {
  if (!r.ink) throw new Error(`set ${r.set} page ${r.page} ${r.view}: nothing was drawn`);
  if (r.differ) throw new Error(`set ${r.set} page ${r.page} ${r.view}: ${r.differ} pixels differ from the plain grouping`);
}
for (let s = 0; s < sets.length; s++)
  if (!results.some(r => r.set === s && r.apart)) throw new Error(`set ${s}: no page drawn here has a cut outline, the test shows nothing`);
console.log(`ok  grouping leaves the picture identical: ${results.length} pictures, ${sets.length} mushaf(s); ` +
  `without grouping ${results.reduce((n, r) => n + r.apart, 0)} pixels would differ`);
