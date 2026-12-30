// conformance/core.tsv: what the engine answers for the things 1.0 moved into the core.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as QVP from './index.mjs';

const root = new URL('..', import.meta.url);
const read = name => readFileSync(new URL(`conformance/${name}`, root), 'utf8');
const hex = s => Uint8Array.from(s.replace(/\s+/g, '').match(/../g), x => parseInt(x, 16));
const rows = read('core.tsv').split('\n').filter(l => l && !l.startsWith('#')).map(l => l.split('\t'));
const of = kind => rows.filter(r => r[0] === kind).map(r => r.slice(1));
const list = s => (s === '-' ? [] : s.split(',').map(Number));
const text = (label, language) => label[language] ?? '-';

const engine = await QVP.QvpEngine.init(readFileSync(new URL('qvp_ffi.wasm', import.meta.url)));
const page = engine.loadPage(hex(read('qvp1-letters.hex')));
for (const [language, label] of of('label')) assert.equal(page.pageLabel(language), label);

page.selectionBand({ mode: 'band' });
for (const [anchor, focus, words] of of('select')) {
  if (anchor === '-') page.clearSelection(); else page.select(Number(anchor), Number(focus));
  page.tick(10_000);
  assert.deepEqual(page.highlightHandles().flatMap(h => page.highlightWords(h)), list(words), `select ${anchor} ${focus}`);
}

const set = engine.loadOrnaments(hex(read('qvo2-dress.hex')));
assert.deepEqual(set.styles().map(s => [s.style, s.riwayah, s.lineage,
  ...[s.ayahMark, s.surahHeader, s.pageFrame, s.marginFrame].map(o => (o ? String(o.index) : '-'))]), of('style'));

const tajweed = engine.loadTajweed(hex(read('qtd1.hex')));
const color = c => c.toString(16).padStart(8, '0');
const [[scheme, riwayah, ar, en, short]] = of('scheme');
assert.deepEqual([tajweed.scheme, tajweed.header.riwayah, tajweed.name.ar, tajweed.name.en, tajweed.shortName.en], [scheme, riwayah, ar, en, short]);
assert.deepEqual(tajweed.classes.map(c => [String(c.index), c.id, color(c.color), String(c.priority), text(c.label, 'ar'), text(c.label, 'en')]), of('class'));
assert.deepEqual(tajweed.legend.map(e => [color(e.color), e.classes.join(','), text(e.label, 'ar'), text(e.label, 'en')]), of('legend'));

const loads = { page: 'loadPage', atlas: 'loadAtlas', ornaments: 'loadOrnaments', tajweed: 'loadTajweed' };
for (const [kind, bytes, reason] of of('error')) {
  assert.throws(() => engine[loads[kind]](hex(bytes)), e => e.message.endsWith(`: ${reason}`), kind);
  assert.equal(engine.lastError(), reason, kind);
}
engine.loadPage(hex(read('qvp1-letters.hex')));
assert.equal(engine.lastError(), '', 'a load that works leaves no reason');

console.log('core conformance: ok');
