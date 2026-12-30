// The errors every wrapper shares: conformance/parsing.tsv for colour and target strings, then
// unknown names, numbers out of range and a transform asked of a reflowed page.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as QVP from './index.mjs';

const at = path => readFileSync(new URL(path, import.meta.url));
const engine = await QVP.QvpEngine.init(at('./qvp_ffi.wasm'));

let n = 0;
for (const line of at('../conformance/parsing.tsv').toString().split('\n').filter(l => l && !l.startsWith('#'))) {
  const [kind, input, want, states] = line.split('\t');
  n++;
  const run = () => (kind === 'color' ? QVP.rgba(input) : QVP.parseTarget(input));
  if (want === '-') { assert.throws(run, line); continue; }
  if (kind === 'color') {
    const value = parseInt(want, 16) >>> 0;
    assert.equal(run(), value, line);
    assert.equal(QVP.rgba(input, 0.5), states === '1' ? value : ((value & 0xffffff00) | 128) >>> 0, line);
  } else {
    const t = run();
    const got = t.wordKey ? `word ${t.wordKey.join(' ')}` : `${t.target} ${t.a || 0} ${t.b || 0} ${t.c || 0}`;
    assert.equal(got, want, line);
  }
}
assert.equal(n, 34);

let data;
try { data = [at('../dist/pages/042.qvp'), at('../dist/pages/atlas.qva')]; }
catch (e) { if (process.env.QVP_REQUIRE_DATA) throw e; console.log('skip: no page data'); process.exit(0); }
const page = engine.loadPage(data[0]), atlas = engine.loadAtlas(data[1]);
const word = page.words[0], far = 65536;

// an unknown name is an error, never a default
for (const [what, call] of [
  ['form', () => page.wordForm(0, 'nonsense')],
  ['division', () => atlas.division('quarter', 5)],
  ['mask mode', () => page.mask(QVP.T.word(0), 'blr')],
  ['highlight mode', () => page.highlight(QVP.T.word(0), { mode: 'bnad' })],
  ['search mode', () => page.search('الله', { mode: 'contains' })],
  ['path kind', () => QVP.Sel.kind('boddy')],
  ['mark', () => QVP.Sel.mark('no_such_mark')],
  ['reflow fill', () => page.layout({ viewportW: 390, viewportH: 844, reflow: { zoom: 2, fill: 'centred' } })],
  ['colour', () => page.style(QVP.Sel.word(0), 'red')],
]) assert.throws(call, TypeError, what);
assert.deepEqual(atlas.division('rubuAlHizb', 5), atlas.division('rubu_al_hizb', 5));
assert.equal(atlas.division('rubuAlHizb', 5).rubuAlHizb, 5);

// a number out of range finds nothing: it is never cut to 16 bits
assert.equal(page.findWord(word.surah + far, word.ayah, word.word), -1);
assert.equal(page.targetWords(QVP.T.ayah(word.surah + far, word.ayah)).length, 0);
assert.equal(page.targetWords(QVP.T.surah(word.surah + far)).length, 0);
assert.equal(atlas.pageOf(word.surah + far, word.ayah), null);
assert.throws(() => engine.loadPassage([page], word.surah + far, word.ayah));

// a dress that names what the set lacks is not applied in part
const hex = at('../conformance/qvo2-dress.hex').toString().replace(/\s+/g, '');
const set = engine.loadOrnaments(Uint8Array.from(hex.match(/../g), h => parseInt(h, 16)));
const labels = ['page_number'];
assert.ok(page.dress(set, { style: 'test', labels }));
page.undress();
for (const [what, spec] of [
  ['style', { style: 'nope', labels }],
  ['ornament style', { ayahMark: 'nope', labels }],
  ['lettering style', { lettering: 'nope', labels }],
  ['index', { ayahMark: 999, labels }],
]) assert.equal(page.dress(set, spec), null, what);
assert.equal(page.dressInfo(), null);
// a label or a value of the wrong type is a mistake in the call
for (const spec of [{ style: 'test', labels: ['page'] }, { ayahMark: -1, labels }]) assert.throws(() => page.dress(set, spec), TypeError);

// a reflowed page has no printed lines to place
page.layout({ viewportW: 390, viewportH: 844, reflow: { zoom: 2.2 } });
assert.throws(() => QVP.CanvasRenderer.prototype.lineTransform.call({}, page, {}, 1, 1), /reflowed/);
console.log('parsing and errors: ok');
