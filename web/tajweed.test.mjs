// Tajweed colours through the reference wrapper: engine.loadTajweed, page.styleTajweed and
// page.tajweedClassAt.
// Part 1 needs no data and never skips: a small scheme, written here in the QTD1 format
// (docs/FORMAT.md), coloured onto the letter fixture of conformance/scenarios/letters.json,
// the page that crates/qvp-core/src/tests/tajweed.rs uses.
// Part 2 runs each scheme in dist/tajweed/ (scripts/sync-tajweed.sh) on a page of dist/pages,
// when both are there. Needs web/qvp_ffi.wasm.
import assert from 'node:assert/strict'
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { QvpEngine, wasmUrl } from './index.mjs'

const root = new URL('..', import.meta.url)
const engine = await QvpEngine.init(readFileSync(wasmUrl))
const GREEN = 0x00aa00ff, BLUE = 0x0000ccff

/** A QTD1 file: header JSON, a colour for each class, the ayah counts, then the records. */
function encode(header, colors, surahs, ayahs) {
  let json = new TextEncoder().encode(JSON.stringify(header))
  const jsonLen = Math.ceil(json.length / 4) * 4
  const nRecords = ayahs.reduce((n, a) => n + a.length, 0)
  const surahBytes = Math.ceil(surahs.length * 2 / 4) * 4
  const size = 16 + jsonLen + colors.length * 4 + surahBytes + (ayahs.length + 1) * 4 + nRecords * 4
  const b = new Uint8Array(size), d = new DataView(b.buffer)
  b.set([0x51, 0x54, 0x44, 0x31]); b[4] = 1; b[5] = colors.length
  d.setUint16(6, surahs.length, true); d.setUint32(8, nRecords, true); d.setUint32(12, jsonLen, true)
  b.fill(0x20, 16, 16 + jsonLen); b.set(json, 16)
  let at = 16 + jsonLen
  for (const c of colors) { d.setUint32(at, c, true); at += 4 }
  surahs.forEach((n, i) => d.setUint16(at + i * 2, n, true)); at += surahBytes
  let start = 0
  for (const a of ayahs) { d.setUint32(at, start, true); at += 4; start += a.length }
  d.setUint32(at, start, true); at += 4
  for (const a of ayahs) for (const [word, first, last, cls, marksOnly] of a) { b.set([word, first, last, cls | (marksOnly ? 0x80 : 0)], at); at += 4 }
  return b
}

// ── part 1: the fixture ────────────────────────────────────────────────────────────────────
{
  const S = JSON.parse(readFileSync(new URL('conformance/scenarios/letters.json', root), 'utf8'))
  const hex = name => { const h = readFileSync(new URL(`conformance/${name}`, root), 'utf8').replace(/\s+/g, ''); return Uint8Array.from(h.match(/../g) || [], x => parseInt(x, 16)) }
  const page = () => {
    const p = engine.loadPage(hex(S.fixtures.letters.page))
    assert.equal(p.attachLetters(hex(S.fixtures.letters.letters)), true, 'the layer attaches')
    return p
  }
  // the paths whose colour is not the page's default ink, which an unstyled page has everywhere
  const ink = (() => { const q = page(), c = q.colors()[0] >>> 0; q.free(); return c })()
  const coloured = p => [...p.colors()].flatMap((c, i) => (c >>> 0) !== ink ? [[i, c >>> 0]] : [])

  // class 0 green: the ba of 1:1 word 1 and the tatweel of the lam of word 2; class 1 blue: the
  // fathah of the ba alone, and the waw of 1:2
  const header = { format: 'qvp-tajweed', scheme: 'test', classes: [{ id: 'a' }, { id: 'b' }], legend: [] }
  const bytes = encode(header, [GREEN, BLUE], [2], [[[1, 0, 0, 0, false], [1, 1, 1, 1, true], [2, 1, 1, 0, false]], [[1, 0, 0, 1, false]]])
  const t = engine.loadTajweed(bytes)
  assert.equal(t.scheme, 'test')
  assert.equal(t.classCount, 2)
  assert.equal(t.classColor(1), BLUE)
  assert.equal(t.classColor(2), 0, 'no such class')
  assert.deepEqual(t.classes.map(c => [c.index, c.color]), [[0, GREEN], [1, BLUE]])

  let p = page()
  const all = p.styleTajweed(t)
  assert.ok(all > 0, 'one handle')
  assert.deepEqual(coloured(p), [[1, GREEN], [2, BLUE], [3, GREEN], [6, BLUE], [8, GREEN]], 'every class')
  assert.equal(p.tajweedClassAt(t, 0, 0), 0, 'the ba')
  assert.equal(p.tajweedClassAt(t, 0, 1), 1, 'its fathah')
  assert.equal(p.tajweedClassAt(t, 1, 0), null, 'the lam itself is not coloured')
  p.removeStyle(all)
  assert.deepEqual(coloured(p), [], 'the handle takes every rule away')

  const blue = p.styleTajweed(t, { classIndex: 1, color: '#ff0000' })
  assert.ok(blue > 0)
  assert.deepEqual(coloured(p), [[2, 0xff0000ff], [6, 0xff0000ff]], 'one class, in the colour given')
  assert.equal(p.styleTajweed(t, { classIndex: 2 }), 0, 'a class the scheme lacks')
  p.free()

  assert.throws(() => engine.loadTajweed(new Uint8Array([1, 2, 3, 4])), 'not a scheme')
  const cut = bytes.slice(0, bytes.length - 1)
  assert.throws(() => engine.loadTajweed(cut), 'a cut file')
  t.free()
  console.log('tajweed: the fixture: ok')
}

// ── part 2: the published schemes on a real page ───────────────────────────────────────────
{
  const dir = new URL('dist/tajweed/', root), pages = new URL('dist/pages/', root)
  const n = '002'
  if (!existsSync(dir) || !existsSync(new URL(`${n}.qvl`, pages))) {
    console.log('tajweed: the published schemes: skipped (no dist/tajweed or no letter layer in dist/pages)')
  } else {
    for (const f of readdirSync(dir).filter(f => f.endsWith('.qtd')).sort()) {
      const t = engine.loadTajweed(readFileSync(new URL(f, dir)))
      assert.equal(t.scheme + '.qtd', f, `${f}: the header names the scheme`)
      assert.ok(t.classCount > 0 && t.header.legend.length > 0, `${f}: classes and a legend`)
      for (const e of t.header.legend) for (const c of e.classes) assert.ok(c >= 0 && c < t.classCount, `${f}: legend class ${c}`)
      const p = engine.loadPage(readFileSync(new URL(`${n}.qvp`, pages)))
      assert.equal(p.attachLetters(readFileSync(new URL(`${n}.qvl`, pages))), true)
      const before = [...p.colors()]
      const h = p.styleTajweed(t)
      const after = [...p.colors()]
      const changed = after.filter((c, i) => c !== before[i]).length
      assert.ok(changed > 50, `${f}: page ${n} has coloured paths (${changed})`)
      const own = new Set(t.classes.map(c => c.color))
      assert.ok(after.every((c, i) => c === before[i] || own.has(c >>> 0)), `${f}: each colour is a class's own`)
      let hits = 0
      for (let w = 0; w < p.nWords; w++) for (let at = 0; at < 16; at++) { const c = p.tajweedClassAt(t, w, at); if (c !== null) { assert.ok(c < t.classCount); hits++ } }
      assert.ok(hits > 0, `${f}: a class under some character`)
      p.removeStyle(h)
      assert.deepEqual([...p.colors()], before, `${f}: removing the handle puts the ink back`)
      p.free(); t.free()
      console.log(`tajweed: ${f}: ${changed} paths coloured on page ${n}`)
    }
  }
}
