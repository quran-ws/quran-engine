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
// a path served with another file's bytes, for the cases that need data that does not match
const swapped = new Map();
const server = createServer((req, res) => {
  const asked = normalize(decodeURIComponent(new URL(req.url, 'http://x').pathname));
  const path = swapped.get(asked) || asked;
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
  else if (d.method === 'Fetch.requestPaused') setTimeout(() => send('Fetch.continueRequest', { requestId: d.params.requestId }, d.sessionId), late.has(d.sessionId) ? 1000 : 0);
  else if (d.method === 'Runtime.exceptionThrown') errors.push(d.params.exceptionDetails.exception?.description || d.params.exceptionDetails.text);
  else if (d.method === 'Runtime.consoleAPICalled' && d.params.type === 'error') errors.push(d.params.args.map(a => a.value || a.description).join(' '));
  else if (d.method === 'Log.entryAdded' && d.params.entry.level === 'error' && !/ERR_BLOCKED_BY_CLIENT/.test(d.params.entry.text) && !/googletagmanager/.test(d.params.entry.url || '')) errors.push(`${d.params.entry.text} ${d.params.entry.url || ''}`);
};
const send = (method, params = {}, sessionId) => new Promise(r => { waiting.set(++id, r); ws.send(JSON.stringify({ id, method, params, sessionId })); });
const sleep = ms => new Promise(r => setTimeout(r, ms));
// sessions whose fetched files come a second late
const late = new Set();
const failures = [];
const check = (ok, what) => { if (!ok) { failures.push(what); console.log('FAIL', what); } };

async function open(query, w, h, { slow = 1, motion = false, block = null } = {}) {
  const { result: { targetId } } = await send('Target.createTarget', { url: 'about:blank' });
  const { result: { sessionId: s } } = await send('Target.attachToTarget', { targetId, flatten: true });
  await send('Runtime.enable', {}, s); await send('Log.enable', {}, s); await send('Page.enable', {}, s);
  const size = (W, H) => send('Emulation.setDeviceMetricsOverride', { width: W, height: H, deviceScaleFactor: W < 500 ? 2 : 1, mobile: W < 500 }, s);
  await size(w, h);
  if (motion) await send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: 'reduce' }] }, s);
  if (w < 500) await send('Emulation.setTouchEmulationEnabled', { enabled: true }, s);
  if (block) { await send('Network.enable', {}, s); await send('Network.setBlockedURLs', { urls: block }, s); }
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
  const CODES = { Tab: 9, Enter: 13, Escape: 27, ArrowLeft: 37, ArrowRight: 39 };
  const key = async k => { for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', { type, key: k, code: k, windowsVirtualKeyCode: CODES[k], ...(k === 'Enter' && type === 'keyDown' ? { text: '\r' } : {}) }, s); };
  const ax = async () => (await send('Accessibility.getFullAXTree', {}, s)).result.nodes;
  const delay = async patterns => { late.add(s); await send('Fetch.enable', { patterns: patterns.map(urlPattern => ({ urlPattern })) }, s); };
  return { run, until, size, delay, shot, settle, t0, key, ax, close: () => send('Target.closeTarget', { targetId }) };
}
const ready = `window.MUSHAF?.book && [...document.querySelectorAll('.leaf')].filter(e=>!e.hidden).every(e=>e.dataset.ready) && document.querySelector('#lvletters .crop')`;
// ink pixels of the leaves: a blank page is a failure
const ink = `[...document.querySelectorAll('.leaf:not([hidden]) canvas:not(.ghost)')].map(c=>{const d=c.getContext('2d').getImageData(0,0,c.width,c.height).data;let n=0;for(let i=3;i<d.length;i+=4)if(d[i]>100)n++;return n})`;

const toYours = async p => { await p.run(`WALK.go(8);`); await p.until(`WALK.at === 8`, 'the tools'); await sleep(900); };
// the walkthrough: each step sets the view, going back takes it away, and the address waits
async function walk(p, name) {
  const view = () => p.run(`const v={...MUSHAF.view}; delete v.page; return JSON.stringify(v)`);
  const plain = await view();
  const keys = await p.run(`return WALK.KEYS`);
  for (const [i, k] of keys.entries()) {
    await p.run(`WALK.go(${i});`);
    if (!await p.until(`WALK.at === ${i}`, `step ${k}`)) continue;
    await sleep(900);
    const r = await p.run(`const s=document.getElementById('step-${k}'); s.querySelector('.how').open=true; await new Promise(r=>setTimeout(r,100));
      return { code: s.querySelector('.lines').textContent.length, act: s.querySelector('.act').children.length, address: location.search.includes('page='), over: document.documentElement.scrollWidth - innerWidth, bar: getComputedStyle(document.getElementById('dock')).display }`);
    await p.run(`document.querySelector('#step-${k} .how').open=false;`);
    check(r.code > 0, `${name} step ${k}: no code line`);
    // the pictures of the chosen word are there when the step is
    if (k === 'word') check(await p.run(`return ['lvline','lvword','lvletters'].every(i => document.querySelectorAll('#'+i+' path').length)`), `${name}: the word's pictures are empty`);
    check(k === 'pen' || r.act > 0, `${name} step ${k}: nothing to do`);
    check(!r.address || name.includes('page='), `${name} step ${k}: the address is written before the tools`);
    check(r.over <= 0, `${name} step ${k}: sideways overflow ${r.over}`);
    if (k === 'pen') {
      for (const x of [0, 0.5, 0.84]) {
        await p.run(`const s=document.getElementById('step-pen').getBoundingClientRect(), l=innerHeight*(innerWidth<=860?0.8:0.5); scrollTo({top:scrollY+s.top-l+1+${x}*(s.height-innerHeight*0.4), behavior:'instant'});`);
        await sleep(900);
        check(await p.run(`const c=WALK.pen.lens.querySelector('canvas'), d=c.getContext('2d').getImageData(0,0,c.width,c.height).data; let n=0; for(let i=0;i<d.length;i+=4) if(d[i+3]>100 && d[i]+d[i+1]+d[i+2]<600) n++; return n > 200`), `${name}: the pen's view is blank at ${x}`);
        await p.shot(`${name}-pen-${x * 100}`);
      }
    } else {
      if (k !== 'hide') check((await p.run(`return ${ink}`)).every(n => n > 1000), `${name} step ${k}: a blank page`);
      await p.shot(`${name}-step-${k}`);
    }
  }
  // back up, a step at a time: each takes its own setting away
  await p.run(`WALK.go(2);`); await p.until(`WALK.at === 2`, 'back to the ornaments'); await sleep(600);
  check(await p.run(`const v=MUSHAF.view; return !v.hide && v.zoom === 1 && !v.tajweed && !v.paper && v.frame === 'hafs-kfgqpc-1414'`), `${name}: going back does not undo: ${await view()}`);
  check(await p.run(`const order = document.documentElement.classList.contains('app') ? 'walk,yours,prints,pages,compare' : 'walk,prints,yours,pages,compare'; return [...document.querySelectorAll('.step')].at(-1).dataset.step === 'zoom' && [...document.querySelectorAll('#walk, #prints, #yours, #pages, #compare')].map(e => e.id).join() === order && [...document.querySelectorAll('[data-tool]')].at(-1).dataset.tool === 'zoom'`), `${name}: the order of the sections, the steps or the tools`);
  // the last step's larger text is put back on the reader's page
  await p.run(`WALK.go(WALK.KEYS.length - 1);`); await p.until(`WALK.at === WALK.KEYS.length - 1 && MUSHAF.view.zoom > 1`, 'the last step');
  await p.run(`WALK.go(WALK.KEYS.length);`); await p.until(`WALK.at === WALK.KEYS.length && MUSHAF.view.zoom === 1`, 'the printed lines again');
  await p.run(`WALK.go(0);`); await p.until(`WALK.at === 0`, 'back to the first step'); await sleep(600);
  check(await view() === plain, `${name}: the first step is not the printed page again: ${await view()}`);
}
// the access checks, after the sizes
const PATCHES = {
  ornaments: { frame: 'warsh-kfgqpc-1440', marker: 'font-003-regular', frameScale: 1.25, frameGap: 24, markScale: 1.8, tint: { frame: { 2: '#3355aa' } } },
  colours: { paper: '#171b1d', ink: '#e8e4dc', marks: '#2f8f6b', waqf: '#d0453c' },
  parts: { dots: 'hide', band: '#3366cc', bandMode: 'ink', lines: ['header'], head: false, labelScale: 1.2 },
  tajweed: { tajweed: 'dar-al-maarifa' },
  zoom: { zoom: 1.6 },
  hide: { hide: 'hide' },
  find: { q: 'الله', sel: ['2:251:1', '2:251:5'] },
};
for (const [w, h, device] of [[1440, 900, 'desktop'], [390, 844, 'phone']]) {
  for (const lang of ['ar', 'en']) for (const m of ['1441', '1405']) {
    const name = `${device}-${lang}-${m}`;
    errors.length = 0;
    const p = await open(`index.html?lang=${lang}&m=${m}`, w, h);
    if (!await p.until(ready, 'the first view')) { console.log(errors); await p.close(); continue; }
    // a first visit writes the page once; then it is whole
    await sleep(2000);
    check((await p.run(`return ${ink}`)).every(n => n > 2000), `${name}: a blank page at first`);
    await p.shot(name);
    check(await p.run(`return getComputedStyle(document.getElementById('dock')).display === 'none'`), `${name}: the install bar is on the opening`);
    check(await p.run(`const k = MUSHAF.book.picked, w = k.leaf.page.words[k.word]; return MUSHAF.view.page === 41 && w.surah === 2 && w.ayah === 251 && w.word === 1 && k.leaf.page.letters(k.word).length === 7 && document.querySelectorAll('#lvletters .crop').length === 7`), `${name}: the example word is not on page 41 with its seven letters`);
    await walk(p, name);
    await toYours(p);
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
    await p.run(`await MUSHAF.reset(); await MUSHAF.book.show(41);`);
    for (const tool of ['custom', 'find', 'tajweed', 'zoom', 'hide', 'code']) {
      await p.run(`document.querySelector('[data-tool=${tool}]').click();`);
      await p.until(`!document.getElementById('panel').hidden && document.querySelector('#panel .body').children.length`, `panel ${tool}`);
      // nothing of the first view lies under the install bar
      // on a phone the sheet leaves the page free
      if (device === 'phone') {
        await sleep(500);
        const r = await p.run(`return { page: document.querySelector('.leaf').getBoundingClientRect().bottom, sheet: document.getElementById('panel').getBoundingClientRect().top, top: document.querySelector('.leaf').getBoundingClientRect().top }`);
        check(r.page <= r.sheet + 1 && r.top >= 0, `${name}: the ${tool} sheet covers the page ${JSON.stringify(r)}`);
        await p.shot(`${name}-${tool}`);
      }
    }
    await p.shot(`${name}-code`);
    // the sections below
    await p.run(`document.getElementById('panel').querySelector('.phead button')?.click();`);
    await p.run(`document.getElementById('pages').scrollIntoView();`);
    await p.until(`STARTED.pages && STARTED.pages.drawn > 1 && document.querySelector('#strip canvas[data-drawn]')`, 'the row of pages');
    await sleep(600); await p.shot(`${name}-wall`);
    // the pickers move the row, and all the pages open in a view of their own and close again
    await p.run(`const s = document.getElementById('wallSurah'); s.value = 18; s.dispatchEvent(new Event('change'));`);
    await p.until(`STARTED.pages.at === 293 && document.querySelector('#strip .tile[tabindex="0"] canvas[data-drawn]')`, 'surah 18 in the row');
    await p.run(`document.getElementById('openAll').click();`);
    await p.until(`document.getElementById('allPages').open && document.querySelectorAll('#wall canvas[data-drawn]').length > 8`, 'all the pages');
    await sleep(600); await p.shot(`${name}-all`);
    await p.run(`document.getElementById('allClose').click();`);
    check(await p.run(`return !document.getElementById('allPages').open && document.activeElement.id === 'openAll'`), `${name}: all the pages do not close`);
    await p.run(`document.getElementById('prints').scrollIntoView();`);
    await p.until(`document.getElementById('twinUpper').dataset.ready && document.getElementById('twinLower').dataset.ready`, 'the two prints');
    // the comparison measures the engine on this device; each platform has its line and sample
    // a passage draws with ink, gives its text, and keeps its range in the address; without a key
    // the voice says that it is off
    await p.run(`TOOLS.open('passage'); MUSHAF.set({ passage: '2:255-256' })`);
    await p.until(`PASSAGE.held && PASSAGE.held.numbers.length && document.querySelector('.passage canvas')?.width > 300`, 'the passage');
    await p.settle();
    check(await p.run(`const c = document.querySelector('.passage canvas'), d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data; let n = 0; for (let i = 0; i < d.length; i += 16) if (d[i] + d[i+1] + d[i+2] < 300) n++; return n > 100 && location.search.includes('pa=') && PASSAGE.text({ surah: 2, from: 255, to: 256 }).length > 100`), `${name}: the passage is blank, has no text or is not in the address`);
    await p.run(`TOOLS.open('hide')`); await p.until(`document.querySelector('#panel [data-hide]')`, 'the hiding tool');
    check(await p.run(`return !window.QVP_DEMO && !document.querySelector('[data-voice]') && !document.querySelector('#panel h3') && !window.QuranLab`), `${name}: reciting by voice is on the page`);
    await p.run(`TOOLS.open(null)`);
    await p.run(`document.getElementById('compare').scrollIntoView();`);
    await p.until(`document.querySelectorAll('#cmpTable tr').length === 10`, 'the comparison');
    await p.run(`document.getElementById('cmpPages').value = '1'; document.getElementById('cmpRun').click();`);
    await p.until(`!document.getElementById('cmpRun').disabled`, 'the measure');
    check(await p.run(`return [...document.querySelectorAll('#cmpTable tbody tr')].slice(-3).every(r => /\\d/.test(r.cells[1].textContent) && /\\d/.test(r.cells[3].textContent))`), `${name}: the measure gives no numbers: ${await p.run(`return document.getElementById('cmpNote').textContent`)}`);
    await p.shot(`${name}-compare`);
    await p.run(`document.getElementById('platforms').scrollIntoView();`);
    await p.until(`document.querySelectorAll('#dlList li').length === 6`, 'the downloads');
    check(await p.run(`const rows = [...document.querySelectorAll('#dlList li')]; return rows.every(r => r.querySelector('code').textContent && r.querySelectorAll('a[href^="https://"]').length === 1)`), `${name}: a package has no link of its own`);
    check(await p.run(`const t = document.getElementById('abilities'); return !!(window.ABILITIES.length) === (getComputedStyle(t).display !== 'none')`), `${name}: the ability table shows with no results`);
    await p.settle(); await p.shot(`${name}-prints`);
    check(await p.run(`return document.documentElement.scrollWidth - innerWidth <= 0`), `${name}: sideways overflow`);
    check(!errors.length, `${name}: console: ${errors.join(' | ')}`);
    console.log('done', name);
    await p.close();
  }
}

// ── the customise tool: every part has a setting that shows on the page and goes back ──
// a number made of the drawn pixels, so that a change of anything changes it
const PRINT = `[...document.querySelectorAll('#book .leaf:not([hidden])')].map(l=>{const c=l.querySelector('canvas'),d=c.getContext('2d').getImageData(0,0,c.width,c.height).data;let h=0;for(let i=0;i<d.length;i+=28)h=(h*31+d[i]+d[i+1]*3+d[i+2]*7+d[i+3]*11)|0;return h+l.style.backgroundColor}).join()`;
for (const m of ['1441', '1405']) {
  errors.length = 0;
  const p = await open(`index.html?m=${m}&page=41`, 1440, 900);
  await p.until(ready, 'the first view'); await p.settle();
  await p.run(`document.querySelector('[data-tool=custom]').click();`); await sleep(1500);
  // A leaf that takes a new size is empty until its next animation frame, so a read after a
  // fixed time can find a blank page on a slow machine. The page is read when it is drawn: no
  // frame asked for, no fading copy over it.
  const drawn = `MUSHAF.book.leaves.every(l => !l.raf) && !document.querySelector('#book .ghost')`;
  const print = async () => { await sleep(350); await p.until(drawn, 'the drawing'); return p.run(`return ${PRINT}`); };
  // A change that takes long passes, and is printed: a page that became slow does not hide
  // behind the wait. These pages run unthrottled.
  const timed = async (what, wait) => {
    const start = Date.now(), ok = await wait();
    if (Date.now() - start > 5000) console.log(`SLOW ${what}: ${Date.now() - start} ms`);
    return ok;
  };
  // waits for the drawn page to be, or to stop being, `was`; false when it never does
  const comes = (was, same, what) => timed(what, async () => {
    for (const end = Date.now() + 30000; Date.now() < end; await sleep(100)) if (await p.run(`return ${drawn} && ((${PRINT}) === ${JSON.stringify(was)}) === ${same}`)) return true;
    return false;
  });
  const plain = await print();
  // a change for each part
  const changes = { frame: { frame: '' }, header: { bandGap: 8 }, marker: { marker: 'font-003-regular' }, paper: { paper: '#f3e7cf' }, ink: { ink: '#3b2a14' },
    highlight: { band: '#3366cc' }, word: 'hide', letter: '#c02020', dots: { dots: 'hide' }, marks: { marks: '#c02020' }, waqf: { waqf: 'hide' },
    head: { head: false }, number: { number: false }, margin: { margin: false } };
  for (const [part, change] of Object.entries(changes)) {
    await p.run(`await CUSTOM.choose('${part}');`);
    if (part === 'header') await p.run(`await MUSHAF.book.show(604);`);
    const from = part === 'header' ? await print() : plain;
    if (part === 'word' || part === 'letter') await p.run(`const k=MUSHAF.book.picked, w=k.leaf.page.words[k.word], key=w.surah+':'+w.ayah+':'+w.word; await MUSHAF.set(${part === 'word' ? "{ wordFx: { key, value: 'hide' } }" : "{ letterFx: { key, index: 0, value: '#c02020' } }"});`);
    else await p.run(`await MUSHAF.set(${JSON.stringify(change)});`);
    check(await comes(from, false, `custom ${m}: ${part} shows`), `custom ${m}: ${part} does not show on the page`);
    check(await p.run(`return !document.querySelector('[data-reset=part]').disabled`), `custom ${m}: ${part} cannot be reset`);
    await p.run(`document.querySelector('[data-reset=part]').click();`);
    check(await comes(from, true, `custom ${m}: ${part} goes back`), `custom ${m}: ${part} does not go back`);
    if (part === 'header') await p.run(`await MUSHAF.book.show(41);`);
  }
  // the looks, and the address that carries a look
  for (const look of ['sepia', 'night', 'oneInk', 'large', 'tajweed', 'plain']) {
    await p.run(`document.querySelector('[data-look=${look}]').click();`);
    // the panel is built again when the page has taken the look, which takes its own time
    await timed(`custom ${m}: the look ${look}`, () => p.until(`document.querySelector('[data-look=${look}]')?.getAttribute('aria-pressed') === 'true' && ${drawn}`, `custom ${m}: the look ${look} to be marked`));
    check(await p.run(`return ${ink}.every(n=>n>1000)`), `custom ${m}: the look ${look} leaves a blank page`);
    await p.shot(`look-${look}-${m}`);
  }
  await p.run(`await MUSHAF.set({ tint: { frame: { 2: '#3355aa' } }, lines: ['marker'], dots: 'hide', frameScale: 1.25 });`);
  const [kept, address] = [await p.run(`return JSON.stringify(MUSHAF.view)`), await p.run(`return location.search`)];
  const q = await open(`index.html${address}`, 1440, 900); await q.until(ready, 'the shared look');
  check(await q.run(`return JSON.stringify(MUSHAF.view)`) === kept, `custom ${m}: the address does not carry the look ${address}`);
  await q.close();
  // parts touched on the page, outlined and named
  await p.run(`await MUSHAF.reset();`); await sleep(500);
  const found = await p.run(`const seen = new Set(), l = MUSHAF.book.leaves.find(x => x.n === MUSHAF.view.page);
    for (let y = 4; y < l.el.clientHeight; y += 9) for (let x = 4; x < l.el.clientWidth; x += 9) { CUSTOM.parts.hover(l, x, y); const tag = l.el.querySelector('.partbox span'); if (tag) seen.add(tag.textContent); }
    return [...seen]`);
  check(found.length >= 10, `custom ${m}: only ${found} can be touched`);
  await p.run(`CUSTOM.outline('marker');`); await p.shot(`outline-${m}`);
  check(!errors.length, `custom ${m}: console: ${errors.join(' | ')}`);
  console.log('done custom', m);
  await p.close();
}

// ── search and copy ──
for (const m of ['1441', '1405']) {
  errors.length = 0;
  const p = await open(`index.html?m=${m}&page=41`, 1440, 900);
  await p.until(ready, 'the first view'); await p.settle();
  await p.run(`document.querySelector('[data-tool=find]').click();`); await sleep(500);
  // typing, letter by letter, while the panel redraws
  await p.run(`const i=document.getElementById('findText'); i.focus(); for (const ch of 'الله') { i.value += ch; i.dispatchEvent(new Event('input')); await new Promise(r=>setTimeout(r,120)); }`);
  await sleep(700);
  check(await p.run(`return document.getElementById('findText').value === 'الله' && document.activeElement.id === 'findText' && document.querySelectorAll('.finds button').length > 2`), `find ${m}: typing gives no results or loses the field`);
  await p.shot(`find-${m}`);
  await p.run(`document.querySelector('.finds button').click();`); await sleep(300);
  for (const run of ['word', 'ayah', 'line']) {
    await p.run(`document.querySelector('[data-run=${run}]').click();`); await sleep(500);
    check(await p.run(`return !!document.querySelector('.selected')?.textContent.trim()`), `find ${m}: ${run} selects no text`);
  }
  await p.run(`document.querySelector('[data-run=from]').click();`); await sleep(500);
  const one = await p.run(`return document.querySelector('.selected').textContent`);
  await p.run(`const l=MUSHAF.book.picked.leaf, list=l.words(), i=list.findIndex(w=>w.index===l.word); MUSHAF.book.pick(l, list[i+6].index);`); await sleep(600);
  check(await p.run(`return document.querySelector('.selected').textContent.length`) > one.length, `find ${m}: a run does not grow to the tapped word`);
  check(await p.run(`return /\\(\\d+:\\d+/.test(document.querySelector('.selected').textContent)`), `find ${m}: no reference in the text`);
  check(!errors.length, `find ${m}: console: ${errors.join(' | ')}`);
  console.log('done find', m);
  await p.close();
}

// ── the switch between the two mushafs, above the page ──
for (const [w, h] of [[1440, 900], [390, 844]]) for (const lang of ['ar', 'en']) {
  errors.length = 0;
  const name = `switch ${w} ${lang}`;
  const p = await open(`index.html?lang=${lang}`, w, h);
  await p.until(ready, 'the first view'); await sleep(1500);
  const at = () => p.run(`const box = e => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map(Math.round).join() };
    const pair = [...document.querySelectorAll('#mswitch [role=radio]')], r = document.getElementById('mswitch').getBoundingClientRect();
    return { seen: r.height > 0 && r.top >= 0 && r.bottom <= innerHeight, tall: Math.min(...pair.map(b => b.offsetHeight)), checked: pair.find(b => b.getAttribute('aria-checked') === 'true')?.dataset.mushaf, stops: pair.filter(b => b.tabIndex === 0).length,
      m: SITE.state.mushaf, pages: MUSHAF.book.leaves.filter(l => !l.el.hidden && l.page).map(l => l.n).join(), of: [...new Set(MUSHAF.book.leaves.filter(l => !l.el.hidden && l.page).map(l => l.m))].join(), step: WALK.at, zoom: MUSHAF.view.zoom, history: history.length, y: Math.round(scrollY),
      layout: [document.getElementById('stagebox'), ...document.querySelectorAll('.leaf:not([hidden])')].map(box).join(' ') }`);
  const first = await at();
  // a phone shows the switch where it matters: not on the steps of the walk
  const app = w < 700;
  check(first.seen && first.tall >= 44 && first.checked === first.m && first.stops === 1, `${name}: the switch is not in the first screen, or not marked ${JSON.stringify(first)}`);
  await p.shot(`switch-${w}-${lang}-a`);
  // through a change every frame shows one mushaf only, each page in its own frame
  const change = async act => {
    // what the step before asked for has arrived
    await p.until(`MUSHAF.book.leaves.filter(l => !l.el.hidden && l.page).every(l => MUSHAF.book.bare || l.spec?.pageFrame === (MUSHAF.view.frame === 'own' ? MUSHAF.id(l.m) : MUSHAF.view.frame))`, 'the frame of the step');
    await p.run(`window.mixed = []; const look = () => { const on = MUSHAF.book.leaves.filter(l => !l.el.hidden && l.page); const bad = new Set(on.map(l => l.m)).size > 1 || !MUSHAF.book.bare && on.some(l => l.spec?.pageFrame !== (MUSHAF.view.frame === 'own' ? MUSHAF.id(l.m) : MUSHAF.view.frame)); if (bad) mixed.push(on.map(l => l.m + ':' + l.spec?.pageFrame).join(' ')); window.watching = requestAnimationFrame(look); }; look();`);
    await act();
    await p.until(`MUSHAF.book.leaves.filter(l => !l.el.hidden && l.page).every(l => l.m === SITE.state.mushaf)`, 'the other mushaf'); await sleep(600);
    const bad = await p.run(`cancelAnimationFrame(window.watching); return mixed.slice(0, 3)`);
    check(!bad.length, `${name}: page and frame did not come together: ${bad.join(' | ')}`);
    return at();
  };
  const click = m => () => p.run(`document.querySelector('#mswitch [data-mushaf="${m}"]').click();`);
  for (const where of ['intro', 'step', 'zoomed']) {
    if (where === 'step') { await p.run(`WALK.go(3);`); await p.until(`WALK.at === 3`, 'a step'); await sleep(1200); }
    if (where === 'zoomed') { await p.run(`WALK.go(8);`); await p.until(`WALK.at === 8`, 'the tools'); await p.run(`await MUSHAF.set({ zoom: 1.6 });`); await sleep(900); }
    const was = await at();
    const to = await change(click(was.m === '1441' ? '1405' : '1441'));
    check((app && where !== 'intro' || to.seen) && to.m !== was.m && to.checked === to.m && to.of === to.m, `${name} ${where}: the mushaf did not change ${JSON.stringify(to)}`);
    for (const k of ['pages', 'step', 'zoom', 'history', 'y', 'layout']) check(to[k] === was[k], `${name} ${where}: ${k} changed from ${was[k]} to ${to[k]}`);
    if (where === 'intro') await p.shot(`switch-${w}-${lang}-b`);
    if (app && where === 'step') continue;
    const back = await change(async () => { await p.run(`document.querySelector('#mswitch [aria-checked=true]').focus();`); await p.key('ArrowRight'); });
    check(back.m === was.m && back.checked === back.m, `${name} ${where}: an arrow does not take the other mushaf back`);
    check(await p.run(`return document.activeElement.dataset.mushaf === SITE.state.mushaf`), `${name} ${where}: the focus did not follow the choice`);
  }
  check(!errors.length, `${name}: console: ${errors.join(' | ')}`);
  console.log('done', name);
  await p.close();
}
// the address follows the choice, also after a step back in the history
{
  const p = await open('index.html?m=1441&page=41', 1440, 900);
  await p.until(ready, 'the first view'); await p.settle();
  await p.run(`location.hash = 'pages'; await new Promise(r => setTimeout(r, 300)); document.querySelector('#mswitch [data-mushaf="1405"]').click(); await new Promise(r => setTimeout(r, 900)); history.back();`); await sleep(900);
  check(await p.run(`return SITE.state.mushaf === '1405' && location.search.includes('m=1405')`), `switch: a step back leaves ${await p.run(`return location.search`)}`);
  await p.close();
}

// every 50 px from 320 to 1600, in both languages
for (const lang of ['ar', 'en']) {
  const p = await open(`index.html?lang=${lang}`, 1600, 900);
  await p.until(ready, 'the first view');
  for (let w = 320; w <= 1600; w += 50) {
    await p.size(w, 900); await p.settle();
    const r = await p.run(`const top=document.querySelector('.top'); return { over: document.documentElement.scrollWidth - innerWidth, tall: [...top.querySelectorAll('a,button')].filter(e=>e.offsetParent && e.getBoundingClientRect().height>52).length }`);
    check(r.over <= 0 && !r.tall, `${lang} ${w}px: overflow ${r.over}, wrapped entries ${r.tall}`);
    if ([320, 820, 1120].includes(w)) await p.shot(`w${w}-${lang}`);
  }
  await p.close();
}
// ── access: the dark theme, the keyboard, the names a screen reader hears, reduced motion ──
// every text on the page against what is behind it (WCAG AA: 4.5, or 3 for large text)
const CONTRAST = `const lum=c=>{const [r,g,b]=c.map(v=>{v/=255;return v<=0.03928?v/12.92:((v+0.055)/1.055)**2.4});return 0.2126*r+0.7152*g+0.0722*b};
const rgb=s=>{const m=s.match(/[\\d.]+/g).map(Number);return {c:m.slice(0,3),a:m[3]??1}};
const bg=e=>{for(;e;e=e.parentElement){const b=rgb(getComputedStyle(e).backgroundColor);if(b.a>0.5)return b.c}return rgb(getComputedStyle(document.body).backgroundColor).c};
const bad=[];for(const e of document.querySelectorAll('body *')){if(!e.offsetParent||e.closest('[disabled],.sr,.skip,option,svg'))continue;if(![...e.childNodes].some(n=>n.nodeType===3&&n.textContent.trim()))continue;
const st=getComputedStyle(e),f=rgb(st.color).c,b=bg(e),a=lum(f),c=lum(b),r=(Math.max(a,c)+0.05)/(Math.min(a,c)+0.05),big=parseFloat(st.fontSize)>=24||(parseFloat(st.fontSize)>=18.6&&+st.fontWeight>=700);
if(r<(big?3:4.5))bad.push((e.className||e.tagName)+' '+e.textContent.trim().slice(0,20)+' '+r.toFixed(2))}return [...new Set(bad)].slice(0,8)`;
const OPEN = tool => `document.querySelector('[data-tool=${tool}]').click();`;
for (const [theme, lang] of [['light', 'ar'], ['dark', 'ar'], ['dark', 'en']]) {
  errors.length = 0;
  const p = await open(`index.html?lang=${lang}&theme=${theme}`, 1440, 900);
  await p.until(ready, 'the first view');
  for (const tool of ['custom', 'find', 'tajweed', 'zoom', 'hide', 'code']) {
    await p.run(OPEN(tool)); await p.settle();
    const bad = await p.run(CONTRAST);
    check(!bad.length, `${theme} ${lang} ${tool}: low contrast: ${bad.join(' | ')}`);
    if (tool === 'custom') { await p.until(`[...document.querySelectorAll('.thumb')].every(c=>c.dataset.drawn)`, 'the pictures', 60000); await p.shot(`${theme}-${lang}-custom`); }
  }
  // each control has a name for a screen reader
  const tree = await p.ax();
  const nameless = tree.filter(n => !n.ignored && ['button', 'link', 'combobox', 'textbox', 'slider', 'spinbutton', 'application', 'tab', 'DisclosureTriangle', 'ColorWell'].includes(n.role?.value) && !n.name?.value?.trim()).map(n => n.role.value);
  check(!nameless.length, `${theme} ${lang}: controls with no name: ${nameless}`);
  check(!errors.length, `${theme} ${lang}: console: ${errors.join(' | ')}`);
  await p.close();
}
{
  // the keyboard alone: every stop of the Tab key shows where it is and is not under the bar
  const p = await open('index.html', 1440, 900);
  await p.until(ready, 'the first view'); await p.settle();
  const seen = new Set();
  for (let i = 0; i < 40; i++) {
    await p.key('Tab');
    const r = await p.run(`const e=document.activeElement, s=getComputedStyle(e), b=e.getBoundingClientRect(), d=document.getElementById('dock').getBoundingClientRect(); return { id: e.tagName+'.'+e.className+(e.dataset.tool||''), ring: s.outlineStyle!=='none' && parseFloat(s.outlineWidth)>=2, under: d.height > 0 && !e.closest('.dock') && b.bottom > d.top+2 && b.height < 200, leaf: e.classList.contains('leaf') }`);
    seen.add(r.id);
    check(r.ring, `keyboard: no focus ring on ${r.id}`);
    check(!r.under, `keyboard: ${r.id} is under the install bar`);
    if (r.leaf) break;
  }
  check(await p.run(`return document.activeElement.classList.contains('leaf')`), `keyboard: the page is not reached by Tab (${[...seen].join(' ')})`);
  const word = () => p.run(`return document.getElementById('ref').textContent`);
  const before = await word(); await p.key('ArrowLeft'); await p.settle(); await p.key('ArrowLeft'); await p.settle();
  check(await word() !== before, 'keyboard: the arrows do not move between words');
  await toYours(p);
  await p.run(`document.querySelector('[data-tool=custom]').focus();`); await p.key('Enter'); await p.settle();
  check(await p.run(`return TOOLS.tool === 'custom' && !!document.activeElement.closest('#panel')`), 'keyboard: Enter does not open a tool and move into it');
  await p.key('Escape'); await p.settle();
  check(await p.run(`return TOOLS.tool === null && document.activeElement.dataset.tool === 'custom'`), 'keyboard: Escape does not return to the tool button');
  await p.close();
}
{
  const p = await open('index.html', 1440, 900, { motion: true });
  await p.until(ready, 'the first view');
  check(await p.run(`return getComputedStyle(document.documentElement).scrollBehavior === 'auto'`), 'reduced motion: smooth scrolling stays');
  check(await p.run(`return document.getElementById('rewrite').hidden`), 'reduced motion: the page can write itself');
  check(await p.run(`return MUSHAF.book.leaves.every(l => !l.page || !l.page.maskHidden().length)`), 'reduced motion: the page is not whole at once');
  for (let i = 0; i < 8; i++) { await p.run(`document.querySelectorAll('.step')[${i}].scrollIntoView();`); await sleep(500); }
  check(await p.run(`return document.querySelectorAll('.step .still canvas').length === 8 && !!document.querySelector('#step-pen .still img')`), 'reduced motion: a step has no still picture');
  await p.shot('reduced-steps');
  await p.close();
}
// the page writes itself on a button, and a touch ends it
{
  const p = await open('index.html', 1440, 900);
  await p.until(ready, 'the first view'); await sleep(2000);
  const hidden = () => p.run(`return MUSHAF.book.leaves.reduce((n, l) => n + (l.page && !l.el.hidden ? l.page.maskHidden().length : 0), 0)`);
  check(await hidden() === 0, 'write: words stay hidden after the first visit writing');
  await p.run(`document.getElementById('rewrite').click();`); await sleep(120);
  check(await p.run(`return MUSHAF.book.leaves.every(l => !l.page || !l.hl)`), 'write: a word is marked before it is written');
  check(await hidden() > 0, 'write: the button does not write the page');
  await p.key('Tab'); await sleep(100);
  check(await hidden() === 0, 'write: a key press does not finish the page');
  await p.close();
}
// A new size draws the page at once: no frame is painted with an empty leaf, and the page is not
// painted at one size and then at another. An observer made after the page's own, poked from every
// animation frame, sees each leaf as the frame is about to be painted.
for (const m of ['1441', '1405']) {
  const p = await open(`index.html?m=${m}&page=41`, 1440, 900);
  await p.until(ready, 'the first view'); await sleep(1500);
  await p.run(`const small = document.createElement('canvas'); small.width = 64; small.height = 90;
    const g = small.getContext('2d', { willReadFrequently: true });
    const empty = c => { g.clearRect(0, 0, 64, 90); if (c.width && c.height) g.drawImage(c, 0, 0, 64, 90); return !g.getImageData(0, 0, 64, 90).data.some((a, i) => i % 4 === 3 && a > 20); };
    const poke = document.createElement('div'); poke.style.cssText = 'position:fixed;left:0;top:0;width:1px;height:1px;visibility:hidden'; document.body.append(poke);
    window.PAINTED = [];
    new ResizeObserver(() => {
      const leaves = MUSHAF.book.leaves.filter(l => !l.el.hidden && l.page);
      PAINTED.push({ empty: leaves.some(l => !l.el.querySelector('canvas.ghost') && empty(l.canvas)), size: leaves.map(l => l.canvas.width + 'x' + l.canvas.height).join(' ') });
    }).observe(poke);
    let odd = false;
    const tick = () => { odd = !odd; poke.style.width = odd ? '2px' : '1px'; requestAnimationFrame(tick); };
    requestAnimationFrame(tick);`);
  for (const [w, h] of [[1440, 820], [1300, 820], [1440, 900]]) {
    await p.run(`await new Promise(requestAnimationFrame); PAINTED.length = 0;`);
    await p.size(w, h); await sleep(800);
    const { frames, empty, sizes } = await p.run(`return { frames: PAINTED.length, empty: PAINTED.filter(f => f.empty).length, sizes: PAINTED.map(f => f.size).filter((s, i, a) => s !== a[i - 1]) }`);
    check(frames > 0 && !empty, `resize ${m} to ${w}x${h}: ${empty} of ${frames} painted frames have an empty page`);
    check(sizes.length <= 2, `resize ${m} to ${w}x${h}: the page is painted at ${sizes.join(', then ')}`);
  }
  await p.close();
}
// The newest change wins. A change that waits for a file must not land over a later one that
// waited for less: another frame and a tajweed colouring, whose files come a second late, and a
// change that wears no ornament at all, asked one after the other in every order.
const CHANGES = { frame: { frame: 'hafs-kfgqpc-1414' }, tajweed: { tajweed: 'dar-al-maarifa' }, none: { frame: '', header: '', marker: '', head: false, number: false, margin: false } };
for (const m of ['1441', '1405']) for (const order of ['frame tajweed none', 'frame none tajweed', 'tajweed frame none', 'tajweed none frame', 'none frame tajweed', 'none tajweed frame']) {
  const p = await open(`index.html?m=${m}&page=41`, 1440, 900);
  await p.until(ready, 'the first view'); await sleep(1200);
  await p.delay(['*.qvo*', '*.qtd*']);
  await p.run(`for (const change of ${JSON.stringify(order.split(' ').map(k => CHANGES[k]))}) { MUSHAF.set(change); await new Promise(r => setTimeout(r, 100)); }`);
  await sleep(4000);
  const worn = `JSON.stringify(MUSHAF.book.leaves.filter(l => l.page).map(l => [l.spec, !!l.tj]))`;
  const asked = `JSON.stringify(MUSHAF.book.leaves.filter(l => l.page).map(() => [MUSHAF.dressSpec(MUSHAF.book.spread), !!MUSHAF.view.tajweed]))`;
  const [shows, wants] = [await p.run(`return ${worn}`), await p.run(`return ${asked}`)];
  check(shows === wants, `${m}: ${order}: the page wears ${shows}, the last state asks ${wants}`);
  await p.close();
}
// the same for a page turn that waits for the files of a frame chosen before it
for (const m of ['1441', '1405']) {
  const p = await open(`index.html?m=${m}&page=41`, 1440, 900);
  await p.until(ready, 'the first view'); await sleep(1200);
  await p.delay(['*.qvo*']);
  // the turn starts while the frame's files are on their way, and the last change comes before them
  await p.run(`MUSHAF.set(${JSON.stringify(CHANGES.frame)}); await new Promise(r => setTimeout(r, 100)); MUSHAF.book.show(101); await new Promise(r => setTimeout(r, 400)); MUSHAF.set(${JSON.stringify(CHANGES.none)});`);
  await sleep(4000);
  const [shows, wants] = await p.run(`const l = MUSHAF.book.leaves.filter(x => x.page); return [JSON.stringify([l.map(x => x.n), l.map(x => x.spec)]), JSON.stringify([[101, 102], l.map(() => MUSHAF.dressSpec(MUSHAF.book.spread))])]`);
  check(shows === wants, `${m}: a change during a page turn: the pages wear ${shows}, the state asks ${wants}`);
  await p.close();
}
// a letter layer that is not the page file's own is refused, and the word panel says so
for (const m of ['1441', '1405']) {
  const layer = n => `/qvp/v1.2.0/hafs-kfgqpc-${m}/${n}.qvl`;
  if (!existsSync(join(root, layer('041')))) continue;
  swapped.set(layer('041'), layer('042'));
  const p = await open(`index.html?m=${m}&page=41`, 1440, 900);
  await p.until(`document.querySelector('#lvletters [role=alert]')`, 'the word about the letters');
  check(await p.run(`return !document.querySelector('#lvletters .crop') && (${ink}).every(n => n > 1000)`), `${m}: a refused letter layer: the page or the panel is wrong`);
  await p.close();
  swapped.clear();
}
// a shared address opens on the tools, whole
{
  const p = await open('index.html?m=1405&page=50&paper=f3e7cf&ink=3b2a14', 1440, 900);
  await p.until(ready, 'the first view'); await sleep(1200);
  check(await p.run(`return WALK.at === 8 && MUSHAF.view.page === 50 && MUSHAF.view.paper === '#f3e7cf' && MUSHAF.book.leaves.every(l => !l.page || !l.page.maskHidden().length)`), 'shared address: not on the tools with its state');
  await p.shot('shared');
  await p.close();
}
// without the colours of the stylesheet, or without both stylesheets, the pages still have their ink
for (const block of [['*css/theme.css*'], ['*css/*.css*']]) for (const [w, h] of [[1440, 900], [390, 844]]) {
  const p = await open('index.html', w, h, { block });
  await p.until(`window.MUSHAF?.book && [...document.querySelectorAll('.leaf')].filter(e => !e.hidden).every(e => e.dataset.ready)`, 'the first view without ' + block);
  await sleep(600);
  check(await p.run(`return !document.querySelector('.mpage-error, .failed') && (${ink}).every(n => n > 1000)`), `${w}: a leaf is empty when ${block} does not come`);
  await p.close();
}
// a phone profile: the processor four times slower
{
  const p = await open('index.html', 390, 844, { slow: 4 });
  await p.until(ready, 'the first view', 60000);
  const first = Date.now() - p.t0;
  await sleep(3000);
  await p.run(`WALK.go(1);`); await p.until(`WALK.at === 1 && WALK.pen?.views`, 'the pen', 60000); await sleep(1500);
  const frames = await p.run(`const t=[];let last=performance.now();for(let i=0;i<=60;i++){WALK.pen.draw(i/10, i < 60);await new Promise(requestAnimationFrame);const n=performance.now();t.push(n-last);last=n;}t.sort((a,b)=>a-b);return {median:t[30],p90:t[54]}`);
  console.log(`phone profile (CPU /4, local server): first page ${await p.run(`return Math.round(window.FIRST_PAGE)`)} ms, first view ${first} ms; pen frame median ${frames.median.toFixed(1)} ms, p90 ${frames.p90.toFixed(1)} ms`);
  await p.close();
}
// a label file that does not come: the frame and the medallions are drawn all the same, and the
// console says which file is missing. With the header left as printed the labels are a file alone.
{
  errors.length = 0;
  const p = await open('index.html?m=1405&page=3&head=', 1440, 900, { block: ['*hafs-kfgqpc-1405*labels*'] });
  await p.until(ready, 'the view without the labels of 1405'); await sleep(1500);
  check(await p.run(`const l = MUSHAF.book.leaves.find(l => l.page && l.n === 3), d = l?.page.dressInfo(); return !!d && d.pageFrame !== null && d.ayahMarks > 0 && !l.refused.length`), 'no labels: the frame and the medallions are not drawn');
  check(errors.some(e => /labels\.qvo did not load/.test(e)), 'no labels: the console does not say which file is missing');
  // the release holds every print's labels: none is asked for outside it
  check(!await p.run(`return performance.getEntriesByType('resource').some(e => /labels-hafs|engine\\/site\\/v1\\/labels/.test(e.name))`), 'a label file outside the release is asked for');
  await p.close();
}
// a shared address is worn on a phone as on a desktop
for (const w of [1440, 390]) {
  const p = await open('index.html?m=1405&page=3&frame=&paper=f3e7cf', w, 844);
  await p.until(ready, 'the shared view'); await sleep(1500);
  const got = await p.run(`const l = MUSHAF.book.leaves.find(l => l.page && l.n === 3); const s = l.layoutSpec(); return { frame: MUSHAF.view.frame, paper: MUSHAF.view.paper, worn: l.page.dressInfo()?.pageFrame ?? null, inner: s.padLeft / l.el.clientWidth, outer: s.padRight / l.el.clientWidth }`);
  check(got.frame === '' && got.paper === '#f3e7cf' && got.worn === null, `a shared address at ${w}: ${JSON.stringify(got)}`);
  // page 3 is a right page: its fold is on the left
  check(Math.abs(got.inner - 0.05) < 0.002 && Math.abs(got.outer - 0.07) < 0.002, `a page with no frame at ${w}: margins ${got.inner}, ${got.outer}`);
  await p.close();
}

// every design the release publishes has a name of its own in both languages, never its id
for (const lang of ['ar', 'en']) {
  const p = await open(`index.html?lang=${lang}`, 1440, 900);
  await p.until(ready, 'the view for the names of the designs');
  const names = await p.run(`return [...new Set([...(await MUSHAF.ornamentFiles()).keys()].filter(f => f.includes('/')).map(f => f.split('/')[0]))].map(s => [s, CUSTOM.name(s)])`);
  check(names.length > 0, `${lang}: the ornament manifest names no design`);
  const bad = names.filter(([s, n]) => (lang === 'ar' ? /[A-Za-z]/.test(n) : n === s || /kfgqpc|[\u0600-\u06ff]/.test(n)));
  check(!bad.length, `${lang}: designs with no name of their own: ${bad.map(([s, n]) => `${s} = ${n}`).join('; ')}`);
  const twice = names.filter(([s, n]) => names.some(([o, m]) => o !== s && m === n));
  check(!twice.length, `${lang}: designs with one name: ${twice.map(([s, n]) => `${s} = ${n}`).join('; ')}`);
  // and a list offers a design once, though the set can hold more than one drawing of it
  await p.run(`TOOLS.open('custom')`);
  for (const part of ['frame', 'header', 'marker']) {
    await p.run(`await CUSTOM.choose('${part}')`);
    if (!await p.until(`document.querySelectorAll('#panel [data-key=${part}].pick').length > 2`, `the ${part} list`)) continue;
    const again = await p.run(`const v = [...document.querySelectorAll('#panel [data-key=${part}].pick')].map(b => b.dataset.value); return v.filter((x, i) => v.indexOf(x) !== i)`);
    check(!again.length, `${lang}: the ${part} list offers twice: ${again.join(', ')}`);
  }
  await p.close();
}

chrome.kill(); server.close(); await sleep(500); rmSync(profile, { recursive: true, force: true });
console.log(failures.length ? `${failures.length} failures` : 'ok');
process.exit(failures.length ? 1 : 0);
