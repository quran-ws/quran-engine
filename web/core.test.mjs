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
// with no atlas the label of a page is what it was
assert.equal(page.pageLabel('en', null), page.pageLabel());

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

// A freed object refuses every method and accessor by name, and an index past the end of a page
// answers nothing: neither may trap the wasm engine.
{
  const fresh = engine.loadPage(hex(read('qvp1-letters.hex')));
  assert.equal(fresh.colorOf(1e6), 0);
  assert.equal(fresh.wordLabel(1e6), '');
  assert.equal(fresh.ayahLabel(1e6), '');
  const freed = [
    [fresh, 'QvpPage'], [engine.loadOrnaments(hex(read('qvo2-dress.hex'))), 'QvpOrnaments'],
    [engine.loadTajweed(hex(read('qtd1.hex'))), 'QvpTajweed'],
  ];
  for (const [object, name] of freed) {
    object.free(); object.free();
    let checked = 0;
    for (const [member, d] of Object.entries(Object.getOwnPropertyDescriptors(Object.getPrototypeOf(object)))) {
      if (member === 'constructor' || member === 'free') continue;
      const use = typeof d.value === 'function' ? () => object[member](0, 0, 0, 0) : () => object[member];
      assert.throws(use, { message: `${name} was freed` }, `${name}.${member}`);
      checked++;
    }
    assert.ok(checked > 0, name);
  }
  const closed = await QVP.QvpEngine.init(readFileSync(new URL('qvp_ffi.wasm', import.meta.url)));
  closed.free();
  assert.throws(() => closed.loadPage(hex(read('qvp1-letters.hex'))), /QvpEngine was freed/);
  console.log('ok  freed objects and indexes past the end');
}

// A change of paint runs at the longer of the old and the new duration (docs/reference/styles.md),
// so a rule with no transition fades in over one that has a transition. To change at once, give
// the old rule no duration and tick before adding the new one.
{
  const p = engine.loadPage(hex(read('qvp1-letters.hex')));
  const color = () => p.colorOf(0) >>> 0;
  const fading = p.style(QVP.Sel.path(0), '#ff0000', { transitionMs: 200 });
  p.tick(1000); p.tick(2000);
  const over = p.style(QVP.Sel.path(0), '#00ff00', { layer: QVP.LAYER.TOP });
  p.tick(2000);
  assert.equal(color(), 0xff0000ff, 'the new rule waits for the old duration, even after the old fade is over');
  p.tick(2200);
  assert.equal(color(), 0x00ff00ff);
  p.removeStyle(over); p.tick(2200); p.tick(3000);
  p.recolorStyle(fading, '#ff0000', 0);
  p.tick(3000);
  p.style(QVP.Sel.path(0), '#0000ff', { layer: QVP.LAYER.TOP });
  p.tick(3000);
  assert.equal(color(), 0x0000ffff, 'with the old duration at 0 the change is at once');
  p.free();
}
