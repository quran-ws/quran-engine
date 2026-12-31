// Runs snippets/web/snippets.mjs, the samples the documents print, on the page data. Skipped
// without dist/pages unless QVP_REQUIRE_DATA is set. Needs web/qvp_ffi.wasm.
import assert from 'node:assert/strict'
import { existsSync, readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const root = new URL('..', import.meta.url)
const base = fileURLToPath(new URL('dist/pages', root))
if (!existsSync(`${base}/042.qvp`)) {
  if (process.env.QVP_REQUIRE_DATA) throw new Error('dist/pages is missing and QVP_REQUIRE_DATA is set')
  console.log('snippets: skipped (no dist/pages)')
  process.exit(0)
}
const samples = await import('../snippets/web/snippets.mjs')
const bytes = async url => new Uint8Array(readFileSync(url))

const { engine, page } = await samples.load(bytes, base)
const ornaments = fileURLToPath(new URL('dist/ornaments', root))
if (existsSync(`${ornaments}/manifest.json`)) {
  const set = await samples.dress(engine, page, bytes, ornaments)
  assert.ok(page.dressDrawList().length > 0, 'the dress sample draws nothing')
  assert.ok(set.list.some(o => o.kind === 'page_frame'))
} else if (process.env.QVP_REQUIRE_DATA) {
  throw new Error('dist/ornaments is missing and QVP_REQUIRE_DATA is set')
}
samples.colour(page)
page.layout({ viewportW: 390, viewportH: 844 })
// a tap on a zoomed and scrolled page lands on the word drawn under it
const view = { scale: 2.5, offsetX: -230, offsetY: -610 }
for (const word of [0, 40, page.words.length - 1]) {
  const box = page.wordBoundsView(word)
  const x = (box.x0 + box.x1) / 2 * view.scale + view.offsetX
  const y = (box.y0 + box.y1) / 2 * view.scale + view.offsetY
  assert.equal(samples.hit(page, view, x, y)?.word, word, `a tap on word ${word} of a zoomed page`)
}
samples.hide(page)
samples.reflow(page, 390, 844)
if (existsSync(`${base}/042.qvl`)) await samples.letters(page, bytes, base)
// a line, a word and a letter alone: each sizes the canvas to what it draws, and fills paths
{
  const sizes = []
  let filled = 0
  const ctx = { setTransform() {}, fill() { filled++ } }
  const alone = { set width(w) { sizes.push(w) }, set height(h) {}, getContext: () => ctx }
  globalThis.Path2D ??= function () { return new Proxy({}, { get: () => () => {} }) }
  samples.alone(page, alone)
  assert.equal(sizes.length, page.hasLetters() ? 3 : 2)
  assert.ok(sizes.every(w => w > 0) && sizes[0] > sizes[1], `sizes ${sizes}`)
  assert.ok(filled > 0)
}
const nothing = new Proxy(function () {}, { get: (_, k) => (k === Symbol.toPrimitive ? () => 0 : nothing), apply: () => nothing, set: () => true })
// the samples of search, copy, undress, hide, colours and highlight
{
  const canvas = { width: 0, height: 0, style: {}, getContext: () => nothing, getBoundingClientRect: () => ({ width: 390, height: 844 }) }
  globalThis.window ??= { devicePixelRatio: 2 }
  globalThis.Path2D ??= function () { return nothing }
  globalThis.document = { createElement: () => ({ ...canvas }) }
  const { CanvasRenderer } = await import('@quran.ws/engine') // as the samples import it
  const renderer = new CanvasRenderer(canvas)
  const { found } = samples.search(page)
  assert.ok(found.length > 0, 'the search of page 42 finds a word')
  let copied = ''
  Object.defineProperty(globalThis, 'navigator', { configurable: true, value: { clipboard: { writeText: async t => { copied = t } } } })
  const text = await samples.copy(page, found[0].word, found[0].word)
  assert.equal(copied, text)
  assert.match(text, /2:2\d\d/)
  samples.undress(page, renderer)
  // an ayah as a card, then the card as a PNG and the ayah as SVG
  const card = { width: 0, height: 0, getContext: () => nothing, toBlob: done => done('png') }
  const layout = samples.passageCard(engine, page, card)
  assert.ok(card.width > 0 && layout.rows.length > 1, 'the card of 2:255 has rows')
  const exported = await samples.exportAyah(page, card)
  assert.equal(exported.png, 'png')
  assert.match(exported.svg, /^<svg[^]*<path/)
  samples.hideSelector(page, renderer)
  samples.colours(page, renderer, canvas)
  assert.equal(canvas.style.background, '#fbf5e6')
  samples.highlight(page)
  if (existsSync(`${base}/604.qvp`)) {
    for (let n = 1; n <= 604; n++) {
      const other = engine.loadPage(await bytes(`${base}/${String(n).padStart(3, '0')}.qvp`))
      for (const w of other.words) assert.equal(samples.joinSigns(other, w.index), other.text({ target: 1, a: w.index }), `page ${n} word ${w.index}`)
      other.free()
    }
    const start = performance.now()
    const all = await samples.searchMushaf(engine, await bytes(`${base}/atlas.qva`), name => bytes(`${base}/${name}`), 'الله')
    assert.ok(all.some(m => m.page === 1) && all.some(m => m.page > 500), 'the mushaf search reaches both ends')
    console.log(`     mushaf search: ${all.length} words in ${Math.round(performance.now() - start)} ms`)
  }
}
const scheme = new URL('dist/tajweed/dar-al-maarifa.qtd', root)
if (existsSync(scheme)) await samples.tajweed(engine, page, bytes, scheme)
assert.equal(samples.errors(engine, new Uint8Array(16)).page, null)
assert.ok(samples.errors(engine, new Uint8Array(16)).message)
// the shortest page: fetch and the canvas are stubs, the engine and the data are the real ones
const canvas = { width: 0, height: 0, getContext: () => nothing, getBoundingClientRect: () => ({ width: 390, height: 844 }) }
globalThis.window ??= { devicePixelRatio: 2 }
globalThis.Path2D ??= function () { return nothing }
globalThis.document ??= { createElement: () => ({ ...canvas }) }
const realFetch = globalThis.fetch
globalThis.fetch = async url => ({ ok: true, arrayBuffer: async () => readFileSync(new URL(url)) })
// the module runs the README's own lines as it loads: they ask for the CDN's page and a canvas
globalThis.document = { getElementById: () => ({ ...canvas }), createElement: () => ({ ...canvas }) }
globalThis.fetch = async url => ({ ok: true, arrayBuffer: async () => readFileSync(String(url).startsWith('https:') ? `${base}/042.qvp` : new URL(url)) })
const { showPage } = await import('../snippets/web/page.mjs')
assert.equal((await showPage(canvas, new URL('dist/pages', root).href)).page, 42)
globalThis.fetch = realFetch
console.log('ok   snippets/web runs against the package')
