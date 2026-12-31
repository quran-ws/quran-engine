// The site's smoke test: build it (python3 web/demo/build.py), then
//   node web/demo/smoke.test.mjs [dist/demo]
// It serves the build, drives a headless Chrome over its DevTools protocol (no package needed),
// and checks the one view and the sections below it, on a desktop and a phone, in both
// languages and both mushafs: every pair of tools together, pages 1, 2, 50 and 604, no console
// error, no sideways overflow from 320 to 1600 px. QVP_CHROME names the browser, QVP_SHOTS a
// directory for screenshots. With no browser or build it skips, or fails when
// QVP_REQUIRE_DATA is set.
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { existsSync, readFileSync, statSync, writeFileSync, mkdtempSync, rmSync, mkdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { extname, join, normalize, resolve } from 'node:path';

const root = resolve(process.argv[2] || new URL('../../dist/demo', import.meta.url).pathname);
const chromePath = process.env.QVP_CHROME || 'google-chrome';
if (!existsSync(join(root, 'site.json'))) {
  if (process.env.QVP_REQUIRE_DATA) throw new Error(`${root} is not built`);
  console.log(`skip ${root} is not built; run python3 web/demo/build.py`); process.exit(0);
}
const types = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.json': 'application/json' };
const server = createServer((req, res) => {
  const path = normalize(decodeURIComponent(new URL(req.url, 'http://x').pathname));
  let file = join(root, path);
  if (existsSync(file) && statSync(file).isDirectory()) file = join(file, 'index.html');
  if (!file.startsWith(root) || !existsSync(file)) { res.writeHead(404); res.end(); return; }
  res.writeHead(200, { 'content-type': types[extname(file)] || 'application/octet-stream' });
  res.end(readFileSync(file));
});
await new Promise(r => server.listen(0, '127.0.0.1', r));
const base = `http://127.0.0.1:${server.address().port}/`;

const profile = mkdtempSync(join(tmpdir(), 'chrome-'));
// analytics is not part of the test, and nothing of the test goes to it
const chrome = spawn(chromePath, ['--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`, '--no-first-run', '--hide-scrollbars', '--host-resolver-rules=MAP www.googletagmanager.com 0.0.0.0', 'about:blank']);
const url = await new Promise(res => chrome.stderr.on('data', d => { const m = /DevTools listening on (ws:\S+)/.exec(d); if (m) res(m[1]); }));
const ws = new WebSocket(url); await new Promise(r => { ws.onopen = r; });
let id = 0; const waiting = new Map(); const errors = [];
ws.onmessage = m => {
  const d = JSON.parse(m.data);
  if (d.id) waiting.get(d.id)(d);
  else if (d.method === 'Runtime.exceptionThrown') errors.push(d.params.exceptionDetails.exception?.description || d.params.exceptionDetails.text);
  else if (d.method === 'Runtime.consoleAPICalled' && d.params.type === 'error') errors.push(d.params.args.map(a => a.value || a.description).join(' '));
  else if (d.method === 'Log.entryAdded' && d.params.entry.level === 'error' && !/googletagmanager/.test(d.params.entry.url || '')) errors.push(`${d.params.entry.text} ${d.params.entry.url || ''}`);
};
const send = (method, params = {}, sessionId) => new Promise(r => { waiting.set(++id, r); ws.send(JSON.stringify({ id, method, params, sessionId })); });
const sleep = ms => new Promise(r => setTimeout(r, ms));
const failures = [];
const check = (ok, what) => { if (!ok) { failures.push(what); console.log('FAIL', what); } };

async function open(query, w, h, { slow = 1 } = {}) {
  const { result: { targetId } } = await send('Target.createTarget', { url: 'about:blank' });
  const { result: { sessionId: s } } = await send('Target.attachToTarget', { targetId, flatten: true });
  await send('Runtime.enable', {}, s); await send('Log.enable', {}, s); await send('Page.enable', {}, s);
  const size = (W, H) => send('Emulation.setDeviceMetricsOverride', { width: W, height: H, deviceScaleFactor: W < 500 ? 2 : 1, mobile: W < 500 }, s);
  await size(w, h);
  if (w < 500) await send('Emulation.setTouchEmulationEnabled', { enabled: true }, s);
  if (slow > 1) await send('Emulation.setCPUThrottlingRate', { rate: slow }, s);
  await send('Page.addScriptToEvaluateOnNewDocument', { source: 'try { localStorage.clear(); } catch {}' }, s);
  const t0 = Date.now();
  await send('Page.navigate', { url: base + query }, s);
  const run = async e => {
    const r = await send('Runtime.evaluate', { expression: `(async()=>{${e}})()`, awaitPromise: true, returnByValue: true }, s);
    if (r.result.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description || r.result.exceptionDetails.text);
    return r.result.result.value;
  };
  const until = async (e, what, ms = 30000) => {
    for (const end = Date.now() + ms; Date.now() < end; await sleep(100)) if (await run(`return !!(${e})`).catch(() => false)) return true;
    check(false, `${query} ${w}: timed out on ${what}`); return false;
  };
  const settle = () => sleep(350);
  const shot = async (name, full = false) => {
    if (!process.env.QVP_SHOTS) return;
    mkdirSync(process.env.QVP_SHOTS, { recursive: true });
    const r = await send('Page.captureScreenshot', { format: 'png', captureBeyondViewport: full }, s);
    writeFileSync(join(process.env.QVP_SHOTS, name + '.png'), Buffer.from(r.result.data, 'base64'));
  };
  return { run, until, size, shot, settle, t0, close: () => send('Target.closeTarget', { targetId }) };
}
const ready = `window.MUSHAF?.book && [...document.querySelectorAll('.leaf')].filter(e=>!e.hidden).every(e=>e.dataset.ready) && document.querySelector('#lvletters .crop')`;
// ink pixels of the leaves: a blank page is a failure
const ink = `[...document.querySelectorAll('.leaf:not([hidden]) canvas')].map(c=>{const d=c.getContext('2d').getImageData(0,0,c.width,c.height).data;let n=0;for(let i=3;i<d.length;i+=4)if(d[i]>100)n++;return n})`;

const PATCHES = {
  ornaments: { frame: 'warsh-kfgqpc-1440', marker: 'font-003-regular' },
  colours: { paper: '#171b1d', ink: '#e8e4dc', marks: '#2f8f6b' },
  tajweed: { tajweed: 'dar-al-maarifa' },
  zoom: { zoom: 1.6 },
  hide: { hide: 'hide' },
};
for (const [w, h, device] of [[1440, 900, 'desktop'], [390, 844, 'phone']]) {
  for (const lang of ['ar', 'en']) for (const m of ['1441', '1405']) {
    const name = `${device}-${lang}-${m}`;
    errors.length = 0;
    const p = await open(`index.html?lang=${lang}&m=${m}`, w, h);
    if (!await p.until(ready, 'the first view')) { console.log(errors); await p.close(); continue; }
    await p.settle();
    check((await p.run(`return ${ink}`)).every(n => n > 2000), `${name}: a blank page at first`);
    await p.shot(name);
    // a tap on a word fills the panel with that word
    await p.run(`const l=MUSHAF.book.leaves[0], was=l.word; l.tap(l.el.clientWidth*0.5, l.el.clientHeight*0.3);`);
    check(await p.run(`return document.querySelectorAll('#lvletters .crop').length>0`), `${name}: no letters after a tap`);
    // every tool alone and with every other, on pages 1, 2, 50 and 604
    const keys = Object.keys(PATCHES);
    const pairs = keys.flatMap((a, i) => keys.slice(i).map(b => [a, b]));
    const pages = device === 'desktop' && lang === 'ar' ? [1, 2, 50, 604] : [50];
    for (const n of pages) {
      await p.run(`await MUSHAF.reset(); await MUSHAF.book.show(${n});`);
      for (const [a, b] of pairs) {
        const patch = { ...PATCHES[a], ...PATCHES[b] };
        await p.run(`await MUSHAF.reset(); await MUSHAF.set(${JSON.stringify(patch)});`);
        await sleep(120);
        const r = await p.run(`return { refused: MUSHAF.book.leaves.flatMap(l=>l.page?l.refused:[]), ink: ${ink}, code: TOOLS.codeText().text }`);
        check(!r.refused.length, `${name} page ${n} ${a}+${b}: refused ${r.refused}`);
        // hidden words and a night ink leave little or other ink, never none with a frame
        if (!patch.hide) check(r.ink.every(x => x > 1000), `${name} page ${n} ${a}+${b}: blank ${r.ink}`);
        check(r.code.includes('qvp') || r.code.includes('Qvp'), `${name}: no code`);
      }
    }
    await p.run(`await MUSHAF.reset(); await MUSHAF.book.show(42);`);
    for (const tool of ['ornaments', 'colours', 'tajweed', 'zoom', 'hide', 'code']) {
      await p.run(`document.querySelector('[data-tool=${tool}]').click();`);
      await p.until(`!document.getElementById('panel').hidden && document.querySelector('#panel .body').children.length`, `panel ${tool}`);
      // on a phone the sheet leaves the page free
      if (device === 'phone') {
        await sleep(500);
        const r = await p.run(`return { page: document.querySelector('.leaf').getBoundingClientRect().bottom, sheet: document.getElementById('panel').getBoundingClientRect().top, top: document.querySelector('.leaf').getBoundingClientRect().top }`);
        check(r.page <= r.sheet + 1 && r.top >= 0, `${name}: the ${tool} sheet covers the page ${JSON.stringify(r)}`);
        await p.shot(`${name}-${tool}`);
      }
    }
    await p.shot(`${name}-code`);
    // the walkthrough: seven steps, then closed
    await p.run(`document.getElementById('panel').querySelector('.phead button').click(); TOOLS.go(0);`);
    for (let i = 0; i < 7; i++) { await p.settle(); check(await p.run(`return TOOLS.step === ${i} && !document.getElementById('tour').hidden`), `${name}: step ${i + 1}`); await p.run(`document.querySelector('#tour [data-go=next]').click();`); }
    check(await p.run(`return TOOLS.step === -1 && document.getElementById('tour').hidden && !document.getElementById('tourStart').hidden`), `${name}: the walkthrough does not close`);
    // the sections below
    await p.run(`document.getElementById('depth').scrollIntoView();`);
    await p.until(`document.getElementById('lens').dataset.ready`, 'the zoom');
    await p.run(`STARTED.depth.set(1);`); await sleep(700); await p.shot(`${name}-depth`);
    check(await p.run(`return STARTED.depth.factor > 20`), `${name}: the zoom stops early`);
    // the dot fills the middle of the window: a blank middle means the zoom missed it
    check(await p.run(`const c=document.querySelector('#lens canvas'); return c.getContext('2d').getImageData(c.width/2, c.height/2, 1, 1).data[3] > 100`), `${name}: no ink in the middle at full zoom`);
    await p.run(`document.getElementById('pages').scrollIntoView();`);
    await p.until(`STARTED.pages && STARTED.pages.drawn > 8`, 'the wall');
    await sleep(600); await p.shot(`${name}-wall`);
    await p.run(`document.getElementById('prints').scrollIntoView();`);
    await p.until(`document.getElementById('twinUpper').dataset.ready && document.getElementById('twinLower').dataset.ready`, 'the two prints');
    await p.settle(); await p.shot(`${name}-prints`);
    check(await p.run(`return document.documentElement.scrollWidth - innerWidth <= 0`), `${name}: sideways overflow`);
    check(!errors.length, `${name}: console: ${errors.join(' | ')}`);
    console.log('done', name);
    await p.close();
  }
}

// every 50 px from 320 to 1600, in both languages
for (const lang of ['ar', 'en']) {
  const p = await open(`index.html?lang=${lang}`, 1600, 900);
  await p.until(ready, 'the first view');
  for (let w = 320; w <= 1600; w += 50) {
    await p.size(w, 900); await p.settle();
    const r = await p.run(`const top=document.querySelector('.top'); return { over: document.documentElement.scrollWidth - innerWidth, tall: [...top.querySelectorAll('a,button,.seg')].filter(e=>e.offsetParent && e.getBoundingClientRect().height>52).length }`);
    check(r.over <= 0 && !r.tall, `${lang} ${w}px: overflow ${r.over}, wrapped entries ${r.tall}`);
    if ([320, 820, 1120].includes(w)) await p.shot(`w${w}-${lang}`);
  }
  await p.close();
}
// a phone profile: the processor four times slower
{
  const p = await open('index.html', 390, 844, { slow: 4 });
  await p.until(ready, 'the first view', 60000);
  const first = Date.now() - p.t0;
  await p.run(`document.getElementById('depth').scrollIntoView();`);
  await p.until(`document.getElementById('lens').dataset.ready`, 'the zoom', 60000);
  const frames = await p.run(`const t=[];let last=performance.now();for(let i=0;i<=60;i++){STARTED.depth.set(i/60);await new Promise(requestAnimationFrame);const n=performance.now();t.push(n-last);last=n;}t.sort((a,b)=>a-b);return {median:t[30],p90:t[54]}`);
  console.log(`phone profile (CPU /4, local server): first view ${first} ms; zoom frame median ${frames.median.toFixed(1)} ms, p90 ${frames.p90.toFixed(1)} ms`);
  await p.close();
}

chrome.kill(); server.close(); await sleep(500); rmSync(profile, { recursive: true, force: true });
console.log(failures.length ? `${failures.length} failures` : 'ok');
process.exit(failures.length ? 1 : 0);
