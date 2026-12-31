// The pages whose lines hold the same words in both prints, computed from the page files. The
// site lays one print over the other only on these: on any other page the two halves would join
// into a wrong reading. build.py runs it: node twin.mjs <pages of 1441> <pages of 1405>
import { readFileSync, existsSync } from 'node:fs';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const { QvpEngine } = require('../index.cjs');
const engine = await QvpEngine.init(readFileSync(new URL('../qvp_ffi.wasm', import.meta.url)));
const [first, second] = process.argv.slice(2);
const lines = file => {
  const page = engine.loadPage(readFileSync(file));
  const out = page.words.map(w => `${w.line}:${w.surah}:${w.ayah}:${w.word}`).join();
  page.free();
  return out;
};
const same = [];
for (let n = 1; n <= 604; n++) {
  const name = `${String(n).padStart(3, '0')}.qvp`, a = `${first}/${name}`, b = `${second}/${name}`;
  if (existsSync(a) && existsSync(b) && lines(a) === lines(b)) same.push(n);
}
console.log(JSON.stringify(same));
