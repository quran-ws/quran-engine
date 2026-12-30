// CanvasRenderer.draw with and without a view, on the real engine and page data, with a canvas
// that records what is drawn on it. Skipped without dist/pages unless QVP_REQUIRE_DATA is set.
// Needs web/qvp_ffi.wasm.
import assert from 'node:assert/strict'
import { existsSync, readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const root = new URL('..', import.meta.url)
const data = fileURLToPath(new URL('dist/pages', root))
if (!existsSync(`${data}/042.qvp`)) {
  if (process.env.QVP_REQUIRE_DATA) throw new Error('dist/pages is missing and QVP_REQUIRE_DATA is set')
  console.log('renderer: skipped (no dist/pages)')
  process.exit(0)
}

// every call on a context and every property set on it, in order; a path is its number
const log = []
let paths = 0
const context = name => new Proxy({}, {
  get: (_, key) => (...args) => { log.push([name, key, ...args.map(a => (a && typeof a === 'object' ? a.id ?? a.tag ?? 'object' : a))]) },
  set: (_, key, value) => { log.push([name, key, typeof value === 'object' ? 'object' : value]); return true },
})
const makeCanvas = (tag, cssW, cssH) => {
  const c = { tag, width: 300, height: 150, box: { width: cssW, height: cssH }, getBoundingClientRect: () => c.box }
  const ctx = context(tag)
  c.getContext = () => ctx
  return c
}
globalThis.window = globalThis
globalThis.devicePixelRatio = 2
globalThis.Path2D = function () { const id = `path${paths++}`; return new Proxy({ id }, { get: (t, k) => (k in t ? t[k] : () => {}) }) }
globalThis.document = { createElement: () => makeCanvas('layer', 0, 0) }

const { QvpEngine, CanvasRenderer, wasmUrl } = await import('./index.mjs')
const read = url => new Uint8Array(readFileSync(url))
const engine = await QvpEngine.init(read(wasmUrl))
const bytes = read(`${data}/042.qvp`)
const load = () => engine.loadPage(bytes)
const fitOf = L => ({ scale: L.fitScale, offsetX: L.fitX, offsetY: L.fitY })
// what one draw puts on the canvas and its layers
const drawn = (renderer, ...args) => { log.length = 0; renderer.draw(...args); return JSON.stringify(log).replace(/path\d+/g, 'path') }
// the same page drawn the long way, as an app did before draw() took no view
const byHand = (w, h, dpr, spec = {}) => {
  const page = load(), canvas = makeCanvas('screen', w, h)
  canvas.width = Math.round(w * dpr); canvas.height = Math.round(h * dpr)
  const L = page.layout({ ...spec, viewportW: w, viewportH: h })
  return { out: drawn(new CanvasRenderer(canvas), page, fitOf(L), dpr), L }
}
const check = (name, renderer, canvas, page, w, h, dpr, spec) => {
  const out = drawn(renderer, page, undefined, dpr)
  const want = byHand(w, h, dpr ?? 2, spec)
  assert.deepEqual([canvas.width, canvas.height], [Math.round(w * (dpr ?? 2)), Math.round(h * (dpr ?? 2))], `${name}: canvas size`)
  assert.deepEqual([page.currentLayout.fitScale, page.currentLayout.contentW, page.currentLayout.contentH], [want.L.fitScale, want.L.contentW, want.L.contentH], `${name}: layout`)
  assert.equal(out, want.out, `${name}: the drawing`)
  assert.ok(out.includes('"fill"'), `${name}: nothing was filled`)
}

// the first draw: the page was never laid out, and the window's pixel ratio is the default
let canvas = makeCanvas('screen', 390, 700), page = load()
let renderer = new CanvasRenderer(canvas)
check('first draw', renderer, canvas, page, 390, 700)

// after a resize only the viewport changes
canvas.box = { width: 800, height: 600 }
check('after a resize', renderer, canvas, page, 800, 600)
// a second draw of the same size lays nothing out again
const kept = page.currentLayout
renderer.draw(page)
assert.equal(page.currentLayout, kept, 'an unchanged size keeps the layout')

// padding and reflow that the app set stay, through a resize too
for (const spec of [{ padTop: 40, padBottom: 24, padLeft: 16, padRight: 8 }, { padTop: 12, reflow: { zoom: 1.6 } }]) {
  canvas = makeCanvas('screen', 390, 700); page = load(); renderer = new CanvasRenderer(canvas)
  page.layout({ ...spec, viewportW: 390, viewportH: 700 })
  check(`after ${JSON.stringify(spec)}`, renderer, canvas, page, 390, 700, undefined, spec)
  canvas.box = { width: 500, height: 900 }
  check(`resized after ${JSON.stringify(spec)}`, renderer, canvas, page, 500, 900, undefined, spec)
}

// a reflow made by the zoom control stays as well
canvas = makeCanvas('screen', 390, 700); page = load(); renderer = new CanvasRenderer(canvas)
const base = { viewportW: 390, viewportH: 700, reflow: { zoom: 1 } }
page.layout({ viewportW: 390, viewportH: 700 })
const change = page.zoomToStep(base, { mode: 'stepped', step: 0, zoom: 1 }, 1, { scale: 1, offsetX: 0, offsetY: 0 })
assert.ok(change.relaid, "the step lays the page out again")
{
  const rows = page.currentLayout.rows, reflowed = page.currentLayout.reflowed
  canvas.box = { width: 391, height: 700 }
  renderer.draw(page)
  assert.equal(page.currentLayout.reflowed, reflowed, 'the zoom step stays')
  assert.ok(Math.abs(page.currentLayout.rows - rows) <= 1)
}

// pixel ratios 1, 2 and 3
for (const dpr of [1, 2, 3]) {
  canvas = makeCanvas('screen', 412, 732); page = load()
  check(`dpr ${dpr}`, new CanvasRenderer(canvas), canvas, page, 412, 732, dpr)
}

// a canvas with no size says so, and touches neither the canvas nor the page
for (const [w, h] of [[0, 0], [390, 0], [0, 700]]) {
  canvas = makeCanvas('screen', w, h); page = load(); log.length = 0
  assert.throws(() => new CanvasRenderer(canvas).draw(page), /the canvas has no size/, `${w} × ${h}`)
  assert.deepEqual([canvas.width, canvas.height, page.currentLayout, log.length], [300, 150, null, 0])
}
canvas = makeCanvas('screen', 390, 700); delete canvas.getBoundingClientRect
assert.throws(() => new CanvasRenderer(canvas).draw(load()), /the canvas has no size/, 'an OffscreenCanvas')

// with a view nothing is sized or laid out: the call does what it did
canvas = makeCanvas('screen', 0, 0); page = load()
canvas.width = 640; canvas.height = 960
const L = page.layout({ viewportW: 320, viewportH: 480 })
new CanvasRenderer(canvas).draw(page, { scale: 1.5, offsetX: -20, offsetY: -100 }, 2)
assert.deepEqual([canvas.width, canvas.height], [640, 960])
assert.equal(page.currentLayout, L)

console.log('ok   CanvasRenderer.draw with and without a view')
