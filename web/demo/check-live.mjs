// The check after a deploy: node web/demo/check-live.mjs [https://engine.quran.ws/]
// Needs Node 22 or later and Google Chrome (CHROME names another binary). It only reads.
import { spawn } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const SITE = new URL(process.argv[2] || 'https://engine.quran.ws/');
const CDN = 'https://cdn.quran.ws/';
const MODEL = /\.(onnx|tflite|safetensors|pt|pth|ort|mlmodel|ckpt)(\?|$)|tajweedformer|quranlab/i;
// the addresses of the site before this one, and the sections it named
const ADDRESSES = ['', 'docs/', 'docs/start/', 'docs/flutter/', 'docs/react-native/', 'docs/android/', 'docs/ios/', 'docs/api/', 'docs/data/', 'docs/cdn/', 'docs/how-it-works/', 'docs/lite-passages/'];
const ANCHORS = { '#hero': '#intro', '#tajweed': '#step-tj', '#listen': '#step-recite', '#hifz': '#step-hide', '#read': '#step-zoom', '#dress': '#step-orn', '#compare': '#compare', '#platforms': '#platforms' };

let failures = 0;
const check = (ok, what) => { if (!ok) failures++; console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`); };
const get = (path, headers) => fetch(new URL(path, SITE), { headers });

for (const a of ADDRESSES) { const r = await get(a); check(r.status === 200, `/${a} answers ${r.status}`); await r.arrayBuffer(); }
const missing = await get('no-such-page');
check(missing.status === 404 && (await missing.text()).includes('الصفحة غير موجودة'), `an unknown address answers ${missing.status} with the site's own page`);
const wasm = await get('qvp_ffi.wasm', { 'Accept-Encoding': 'br, gzip' });
const type = wasm.headers.get('content-type'), encoding = wasm.headers.get('content-encoding');
check(type?.startsWith('application/wasm'), `the wasm is ${type}`);
check(['br', 'gzip'].includes(encoding), `the wasm is sent with Content-Encoding ${encoding}`);
check((await wasm.arrayBuffer()).byteLength > 100000, 'the wasm arrives whole');
check((await (await get('config.js')).text()).trim() === '', 'config.js is empty: no key');
for (const f of ['', 'app.js', 'qvp.js']) check(!/quranlabKey: *['"]\w|tajweedformer|sdk\.quranlab/i.test(await (await get(f)).text()), `no key and nothing of the voice model in /${f}`);

// ── what a reader gets ──
const profile = mkdtempSync(join(tmpdir(), 'check-live-'));
const chrome = spawn(process.env.CHROME || 'google-chrome', ['--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`, '--no-first-run', '--hide-scrollbars', 'about:blank']);
const socket = await new Promise((res, rej) => { chrome.on('error', rej); chrome.stderr.on('data', d => { const m = /DevTools listening on (ws:\S+)/.exec(d); if (m) res(m[1]); }); });
const ws = new WebSocket(socket); await new Promise(r => { ws.onopen = r; });
let id = 0, session, requests = [], errors = [];
const waiting = new Map();
ws.onmessage = m => {
  const d = JSON.parse(m.data);
  if (d.id) return waiting.get(d.id)(d);
  if (d.method === 'Network.requestWillBeSent') requests.push({ id: d.params.requestId, url: d.params.request.url });
  if (d.method === 'Network.responseReceived') { const r = requests.find(q => q.id === d.params.requestId); if (r) r.status = d.params.response.status; }
  if (d.method === 'Runtime.exceptionThrown') errors.push(d.params.exceptionDetails.exception?.description || d.params.exceptionDetails.text);
  if (d.method === 'Runtime.consoleAPICalled' && d.params.type === 'error') errors.push(d.params.args.map(a => a.value || a.description).join(' '));
};
const send = (method, params = {}, sessionId = session) => new Promise(r => { waiting.set(++id, r); ws.send(JSON.stringify({ id, method, params, sessionId })); });
const sleep = ms => new Promise(r => setTimeout(r, ms));
const { result: { targetId } } = await send('Target.createTarget', { url: 'about:blank' }, undefined);
session = (await send('Target.attachToTarget', { targetId, flatten: true }, undefined)).result.sessionId;
for (const d of ['Runtime', 'Page', 'Network']) await send(`${d}.enable`);
await send('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false });
const run = async e => (await send('Runtime.evaluate', { expression: e, returnByValue: true })).result?.result?.value;
const until = async e => { for (let i = 0; i < 150; i++) { if (await run(e)) return true; await sleep(200); } return false; };
// ink on the first leaf that shows a page
const DRAWN = `(() => { for (const c of document.querySelectorAll('#book canvas:not(.ghost)')) { if (!c.width) continue; const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data; let n = 0; for (let i = 0; i < d.length; i += 64) if (d[i + 3] > 200 && d[i] + d[i + 1] + d[i + 2] < 300) n++; if (n > 100) return true; } return false; })()`;
async function open(path) {
  await send('Page.navigate', { url: 'about:blank' });
  requests = []; errors = [];
  await send('Page.navigate', { url: new URL(path, SITE).href });
  return until(DRAWN);
}

for (const [lang, dir, path] of [['ar', 'rtl', '?lang=ar'], ['en', 'ltr', '?lang=en']]) {
  check(await open(path), `${lang}: a page is drawn`);
  await sleep(1500);
  check(await run(`document.documentElement.lang === '${lang}' && document.documentElement.dir === '${dir}'`), `${lang}: the page is in ${lang}, ${dir}`);
  const pages = requests.filter(r => /\.(qvp|qvl|qva|qvo)(\?|$)/.test(r.url));
  check(pages.length > 0 && pages.every(r => r.url.startsWith(CDN) && r.status === 200), `${lang}: ${pages.length} page and ornament files, all from ${CDN}`);
  check(!requests.some(r => MODEL.test(r.url)), `${lang}: no model file and no voice service is asked for`);
  check(!errors.length, `${lang}: no error in the console ${errors.slice(0, 3).join(' | ')}`);
}
check(await open('?tj=dar-al-maarifa'), 'tajweed: a page is drawn');
await sleep(1500);
const schemes = requests.filter(r => r.url.endsWith('.qtd'));
check(schemes.length > 0 && schemes.every(r => r.url.startsWith(`${CDN}tajweed/`) && r.status === 200), `tajweed: ${schemes.map(r => `${r.status} ${r.url}`).join(', ') || 'nothing asked for'}`);
for (const [from, to] of Object.entries(ANCHORS)) {
  await open(from);
  check(await until(`location.hash === '${to}' && !!document.querySelector('${to}')`), `${from} arrives at ${to}`);
}

chrome.kill(); ws.close(); await sleep(500); rmSync(profile, { recursive: true, force: true });
console.log(failures ? `${failures} failed` : 'all ok');
process.exit(failures ? 1 : 0);
