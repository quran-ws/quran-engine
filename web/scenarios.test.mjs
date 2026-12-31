// Replay conformance/scenarios/layout.json, dress.json (its pages and passages), zoom.json,
// hit.json and ink-band.json through the reference wrapper and compare every number with the
// engine's recorded answer. Needs web/qvp_ffi.wasm and dist/pages/042.qvp.
import assert from 'node:assert/strict'
import { existsSync, readFileSync } from 'node:fs'
import { QvpEngine, CanvasRenderer, css, wasmUrl } from './index.mjs'

const root = new URL('..', import.meta.url)
const pagePath = new URL('dist/pages/042.qvp', root)
if (!existsSync(pagePath)) {
  if (process.env.QVP_REQUIRE_DATA) throw new Error('dist/pages/042.qvp is missing; run scripts/sync-test-data.sh')
  console.log('skip  dist/pages/042.qvp is missing; run scripts/sync-test-data.sh')
  process.exit(0)
}
const scenarios = JSON.parse(readFileSync(new URL('conformance/scenarios/layout.json', root), 'utf8'))
const engine = await QvpEngine.init(readFileSync(wasmUrl))
const page = engine.loadPage(readFileSync(pagePath))

const close = (a, b, what) => assert.ok(Math.abs(a - b) <= scenarios.tolerance * Math.max(1, Math.abs(b)), `${what}: got ${a}, engine says ${b}`)
let n = 0
for (const c of scenarios.cases) {
  const L = page.layout(c.spec)
  const tag = `${c.spec.viewportW}x${c.spec.viewportH} fill=${c.spec.fillHeight} slack=${c.spec.maxAspectSlack} crop=${c.spec.cropLeft}`
  for (const k of ['scale', 'offsetX', 'offsetY', 'contentW', 'contentH', 'lineSpacing', 'fitScale', 'fitX', 'fitY']) close(L[k], c.layout[k], `${tag} ${k}`)
  close(L.lineDy[0], c.layout.lineDy0, `${tag} lineDy[0]`)
  close(L.lineDy[L.lineDy.length - 1], c.layout.lineDyLast, `${tag} lineDy[last]`)
  close(page.layoutLineSpacingToFill(c.spec), c.lineSpacingToFill, `${tag} lineSpacingToFill`)
  close(page.layoutWastedFraction(c.spec), c.wastedFraction, `${tag} wastedFraction`)
  n++
}
console.log(`ok  ${n} layout scenarios match the engine`)

// conformance/scenarios/dress.json: page 042 in the ornament set of plain shapes, which the
// generator wrote as hex. Every field of the layout, the readout, the labels and the draw list
// is compared. A stand-in Path2D keeps the box of the points the wrapper builds a path from.
const dressed = JSON.parse(readFileSync(new URL('conformance/scenarios/dress.json', root), 'utf8'))
const hex = readFileSync(new URL(`conformance/${dressed.ornaments}`, root), 'utf8').replace(/\s+/g, '')
const near = (a, b, what) => assert.ok(Math.abs(a - b) <= dressed.tolerance * Math.max(1, Math.abs(b)), `${what}: got ${a}, engine says ${b}`)
class BoxPath {
  constructor() { this.box = [Infinity, Infinity, -Infinity, -Infinity] }
  add(...v) { for (let i = 0; i < v.length; i += 2) { const b = this.box; this.box = [Math.min(b[0], v[i]), Math.min(b[1], v[i + 1]), Math.max(b[2], v[i]), Math.max(b[3], v[i + 1])] } }
  moveTo(...v) { this.add(...v) }
  lineTo(...v) { this.add(...v) }
  quadraticCurveTo(...v) { this.add(...v) }
  bezierCurveTo(...v) { this.add(...v) }
  addPath(p) { this.add(...p.box) }
  closePath() {}
}
const hadPath2D = globalThis.Path2D
globalThis.Path2D = BoxPath
const set = engine.loadOrnaments(Uint8Array.from(hex.match(/../g), b => parseInt(b, 16)))
const KINDS = ['ayah_mark', 'surah_header', 'page_frame', 'margin_frame', 'lettering']
const MARKS = ['rubu_al_hizb', 'nisf_al_hizb', 'thalathat_arba_al_hizb', 'hizb', 'juz', 'sajdah', 'saktah']
// a row is [placement, colour, flags, stroke width, part, matrix × 6, box × 4, (offset, colour) × stops]
const sameDraws = (got, rows, tag) => {
  assert.equal(got.length, rows.length, `${tag}: draws`)
  got.forEach((o, i) => {
    const [placement, color, flags, strokeWidth, part, ...rest] = rows[i], what = `${tag} draw ${i}`
    assert.equal(o.placement === null ? 0xffffffff : o.placement, placement, `${what} placement`)
    assert.equal(o.color, color, `${what} colour`)
    assert.equal(o.kind, KINDS[flags & 0xff], `${what} kind`)
    assert.deepEqual([o.evenOdd, o.stroke, o.mitre], [!!(flags & 0x100), !!(flags & 0x200), !!(flags & 0x400)], `${what} flags`)
    near(o.strokeWidth, strokeWidth, `${what} stroke width`)
    assert.equal(o.part, part, `${what} part`)
    o.transform.forEach((v, k) => near(v, rest[k], `${what} transform[${k}]`))
    o.path.box.forEach((v, k) => near(v, rest[6 + k], `${what} outline box[${k}]`))
    const stops = rest.slice(10)
    if (!stops.length) return assert.equal(o.gradient, null, `${what} is flat`)
    assert.equal(o.gradient.kind, flags & 0x1000 ? 'radial' : 'linear', `${what} gradient`)
    assert.equal(o.gradient.stops.length * 2, stops.length, `${what} stops`)
    o.gradient.stops.forEach((s, k) => { near(s.offset, stops[2 * k], `${what} stop ${k}`); assert.equal(s.color, stops[2 * k + 1], `${what} stop ${k} colour`) })
  })
}
const pageInk = page.colors()[0]
let m = 0
for (const c of dressed.cases) {
  const tag = `dress, ${c.name}`
  page.undress()
  page.layout(c.spec)
  assert.ok(page.dress(set, c.dress), `${tag}: the engine refused the dress`)
  // a new ink comes after the dress, as a theme's does: the labels and the line art follow it
  page.setDefaultColor(c.ink || pageInk)
  const L = page.currentLayout
  for (const k of Object.keys(c.layout)) near(L[k], c.layout[k], `${tag} ${k}`)
  near(page.layoutPrintedHeight(c.spec), c.printedHeight, `${tag} layoutPrintedHeight`)
  const { viewBox, revision, ...info } = page.dressInfo(), { viewBox: wantBox, ...wantInfo } = c.info
  assert.deepEqual(info, wantInfo, `${tag} dressInfo`)
  assert.equal(revision, page.dressRevision(), `${tag} revision`)
  viewBox.forEach((v, i) => near(v, wantBox[i], `${tag} viewBox[${i}]`))
  const labels = page.dressLabels()
  assert.equal(labels.length, c.labels.length, `${tag} labels`)
  labels.forEach((l, i) => {
    const want = c.labels[i], what = `${tag} label ${i}`
    assert.equal(l.label, want.label, what)
    assert.equal(l.number, want.label === 'margin_mark' ? MARKS[want.number] : want.number, `${what} number`)
    assert.deepEqual([l.side, l.isDrawn], [want.side, want.isDrawn], what)
    ;[l.x0, l.y0, l.x1, l.y1].forEach((v, k) => near(v, want.place[k], `${what} place[${k}]`))
    ;[l.ink.x0, l.ink.y0, l.ink.x1, l.ink.y1].forEach((v, k) => near(v, want.ink[k], `${what} ink[${k}]`))
    near(l.baseline, want.baseline, `${what} baseline`)
  })
  const draws = page.dressDrawList()
  sameDraws(draws, c.draws, tag)
  assert.equal(page.dressDrawList(), draws, `${tag}: the list is kept until the dress changes`)
  m++
}
page.setDefaultColor(pageInk)
page.undress()
assert.deepEqual([page.dressInfo(), page.dressDrawList(), page.dressLabels()], [null, [], []], 'undressed')

// The passages of dress.json: ayahs of the page in its medallion. The layout makes room for the
// design, and each outline is drawn under the placement of its word.
let q = 0
for (const c of dressed.passages) {
  const tag = `dressed passage ${c.surah}:${c.from}-${c.to}${c.ayahMark ? ' medallion' : ''} at ${c.spec.width}`
  const passage = c.ayahMark ? engine.loadAyahMark([page], c.surah, c.from) : engine.loadPassage([page], c.surah, c.from, c.to)
  passage.layout(c.spec)
  assert.ok(passage.dress(set, c.dress), `${tag}: the engine refused the dress`)
  assert.equal(passage.currentLayout, null, `${tag}: the dress drops the layout`)
  const L = passage.layout(c.spec)
  for (const k of ['width', 'height', 'scale']) near(L[k], c.layout[k], `${tag} ${k}`)
  assert.equal(L.draws.length, c.layout.draws, `${tag} draws`)
  assert.equal(L.words.length, c.layout.words, `${tag} words`)
  assert.equal(L.placements.length, c.layout.placements, `${tag} placements`)
  sameDraws(L.ornaments, c.ornaments, tag)
  assert.ok(L.ornaments.every(o => o.kind === 'ayah_mark' && o.placement < L.placements.length), `${tag}: medallions, each under a word`)
  // drawPassage paints the medallions first, behind the ink, each in its colours under its placement
  if (!c.ayahMark) {
    const calls = []
    let at = null, through = null
    const gradient = () => ({ stops: [], addColorStop(...s) { this.stops.push(s) } })
    const ctx = {
      setTransform: (...m) => { at = m }, transform: (...m) => { through = m },
      createRadialGradient: gradient, createLinearGradient: gradient,
      fill: () => calls.push(['fill', ctx.fillStyle, at, through]), stroke: () => calls.push(['stroke', ctx.strokeStyle, at, through]),
    }
    CanvasRenderer.drawPassage(ctx, L, { 42: page }, { x: 3, y: 4 })
    assert.equal(calls.length, L.ornaments.length + L.draws.length, `${tag} drawPassage calls`)
    L.ornaments.forEach((o, i) => {
      const [what, style, m, own] = calls[i], p = L.placements[o.placement]
      assert.equal(what, o.stroke ? 'stroke' : 'fill', `${tag} drawPassage ornament ${i}`)
      if (o.gradient) assert.deepEqual(style.stops, o.gradient.stops.map(s => [s.offset, css(s.color)]), `${tag} drawPassage ornament ${i} gradient`)
      else assert.equal(style, css(o.color), `${tag} drawPassage ornament ${i} colour`)
      near(m[0], L.scale * p.kx, `${tag} drawPassage ornament ${i} scale`)
      near(m[4], 3 + L.scale * p.dx, `${tag} drawPassage ornament ${i} x`)
      assert.deepEqual(own, o.transform, `${tag} drawPassage ornament ${i} matrix`)
    })
  }
  // undressed, the printed passage comes back with no medallion outlines
  passage.undress()
  assert.equal(passage.layout(c.spec).ornaments.length, 0, `${tag} undressed`)
  passage.free()
  q++
}
globalThis.Path2D = hadPath2D
page.paths = null
console.log(`ok  ${m} dress scenarios and ${q} dressed passages match the engine`)

// conformance/scenarios/zoom.json: the reader's pan and zoom, from the fit through a pinch
// under each reflowing control, and the spec each pinch asks for.
const zoomed = JSON.parse(readFileSync(new URL('conformance/scenarios/zoom.json', root), 'utf8'))
const about = (a, b, what) => assert.ok(Math.abs(a - b) <= zoomed.tolerance * Math.max(1, Math.abs(b)), `${what}: got ${a}, engine says ${b}`)
const sameView = (v, want, what) => { for (const k of ['scale', 'offsetX', 'offsetY']) about(v[k], want[k], `${what} ${k}`) }
const zspec = zoomed.spec
const ZL = page.layout(zspec)
for (const k of ['fitScale', 'fitX', 'fitY', 'contentW', 'contentH']) about(ZL[k], zoomed.fit[k], `fit ${k}`)
for (const c of zoomed.zoomAbout) sameView(engine.viewZoomAbout(c.view, c.focalX, c.focalY, c.factor, { min: c.min, max: c.max }), c.result, `zoomAbout ×${c.factor} max ${c.max}`)
sameView(engine.viewPan(zoomed.pan.view, zoomed.pan.dx, zoomed.pan.dy), zoomed.pan.result, 'pan')
for (const c of zoomed.clamp) sameView(engine.viewClamp(c.view, ZL.contentW, ZL.contentH, zspec.viewportW, zspec.viewportH), c.result, `clamp of ${c.view.offsetX}, ${c.view.offsetY}`)
for (const [vx, vy, x, y] of zoomed.viewToLayout.points) {
  const q = page.viewToLayout(zoomed.viewToLayout.view, vx, vy)
  about(q.x, x, `viewToLayout(${vx}, ${vy}) x`); about(q.y, y, `viewToLayout(${vx}, ${vy}) y`)
}
for (const c of zoomed.isZoomed) assert.equal(page.zoomIsZoomed(c.zoom, c.view, c.fitScale), c.result, `isZoomed at scale ${c.view.scale}`)
const fitted = { scale: ZL.fitScale, offsetX: ZL.fitX, offsetY: ZL.fitY }
for (const c of zoomed.pinches) {
  const tag = `${c.mode} pinch`
  // each pinch starts from the printed layout, as the generator did
  page.layout(zspec)
  const got = page.zoomPinch(zspec, c.start, fitted, c.factor, c.focalX, c.focalY)
  assert.equal(got.zoom.mode, c.zoom.mode, tag); assert.equal(got.zoom.step, c.zoom.step, tag); about(got.zoom.zoom, c.zoom.zoom, `${tag} zoom`)
  sameView(got.view, c.view, tag)
  assert.equal(got.relaid, c.relaid, tag)
  assert.equal(page.zoomIsZoomed(got.zoom, got.view, ZL.fitScale), c.zoomedAfter, `${tag} zoomed after`)
  // the spec the control asks for comes back whole: the zoom in force and the host's knobs
  const asks = page.zoomSpec(zspec, got.zoom)
  about(asks.viewportW, c.spec.viewportW, `${tag} spec viewportW`); about(asks.padTop, c.spec.padTop, `${tag} spec padTop`)
  assert.equal(asks.surahHeaderFrames, c.spec.surahHeaderFrames, `${tag} spec surahHeaderFrames`)
  about(asks.reflow.zoom, c.spec.reflowZoom, `${tag} spec reflow zoom`)
  assert.equal(asks.reflow.fill, c.spec.fill, `${tag} spec fill`)
  about(asks.reflow.wordGap, c.spec.wordGap, `${tag} spec wordGap`); about(asks.reflow.maxStretch, c.spec.maxStretch, `${tag} spec maxStretch`)
}

// On the printed page the control reflows nothing, and the host's knobs come back as it set them
{
  const want = zoomed.printedSpec.spec
  const asks = page.zoomSpec(zspec, zoomed.printedSpec.zoom)
  assert.ok(asks.reflow, 'printed spec keeps the reflow knobs')
  about(asks.viewportW, want.viewportW, 'printed spec viewportW'); about(asks.padTop, want.padTop, 'printed spec padTop')
  assert.equal(asks.surahHeaderFrames, want.surahHeaderFrames, 'printed spec surahHeaderFrames')
  about(asks.reflow.zoom, want.reflowZoom, 'printed spec reflow zoom')
  assert.equal(asks.reflow.fill, want.fill, 'printed spec fill')
  about(asks.reflow.wordGap, want.wordGap, 'printed spec wordGap'); about(asks.reflow.maxStretch, want.maxStretch, 'printed spec maxStretch')
}

// A pinch whose fingers drift, replayed as a page view runs it: the engine works from the
// control and the focal point the gesture began on, with the factor of the whole gesture; the
// magnifying glass zooms the view the pinch began on, and the reflowing controls take the view
// the last frame returned. The host pans the answer by the drift and holds it.
for (const g of zoomed.drifts) {
  page.layout(zspec)
  let base = g.view
  g.frames.forEach((f, i) => {
    const tag = `${g.mode} drifting pinch, frame ${i}`
    const c = page.zoomPinch(zspec, g.start, g.start.mode === 'magnify' ? g.view : base, f.factor, g.focalX, g.focalY)
    base = c.view
    const L = page.currentLayout
    const drawn = engine.viewClamp(engine.viewPan(c.view, f.focalX - g.focalX, f.focalY - g.focalY), L.contentW, L.contentH, zspec.viewportW, zspec.viewportH)
    assert.equal(c.zoom.mode, f.zoom.mode, tag); assert.equal(c.zoom.step, f.zoom.step, tag); about(c.zoom.zoom, f.zoom.zoom, `${tag} zoom`)
    assert.equal(c.relaid, f.relaid, `${tag} relaid`)
    sameView(drawn, f.view, tag)
  })
}
page.free()
const driftFrames = zoomed.drifts.reduce((n, g) => n + g.frames.length, 0)
console.log(`ok  ${zoomed.zoomAbout.length + zoomed.clamp.length + zoomed.isZoomed.length + zoomed.pinches.length + 3 + driftFrames} zoom scenarios match the engine`)

// conformance/scenarios/hit.json: the exact and the gap-aware hit tests at a point on a word's
// outline, on a word's box alone, on a decoration's outline and on a decoration's box alone,
// in page units and in viewport px.
const hits = JSON.parse(readFileSync(new URL('conformance/scenarios/hit.json', root), 'utf8'))
const hitPage = engine.loadPage(readFileSync(pagePath))
hitPage.layout(hits.spec)
const sameHit = (got, want, what) => {
  if (want === null) return assert.equal(got, null, `${what}: got a hit, engine says none`)
  assert.ok(got, `${what}: got no hit`)
  for (const k of ['word', 'path', 'decoration', 'line', 'isExact']) assert.equal(got[k], want[k], `${what} ${k}`)
  assert.ok(Math.abs(got.distance - want.distance) <= hits.tolerance, `${what} distance: got ${got.distance}, engine says ${want.distance}`)
}
for (const c of hits.cases) {
  const tag = `hit ${c.name} (${c.units} ${c.x}, ${c.y})`
  const view = c.units === 'view'
  sameHit(view ? hitPage.hitTestExactView(c.x, c.y) : hitPage.hitTestExact(c.x, c.y), c.exact, `${tag} exact`)
  sameHit(view ? hitPage.hitTestView(c.x, c.y) : hitPage.hitTest(c.x, c.y), c.hit, `${tag} gap-aware`)
}
hitPage.free()
console.log(`ok  ${hits.cases.length} hit scenarios match the engine`)

// conformance/scenarios/ink-band.json: the band of the page a host keeps drawn, for a page
// that fits, a magnified page drawn a band at a time, pans inside one step and across it, the
// host's own limits, and no screen at all.
const inks = JSON.parse(readFileSync(new URL('conformance/scenarios/ink-band.json', root), 'utf8'))
const inkPage = engine.loadPage(readFileSync(pagePath))
const inkLayout = inkPage.layout(inks.spec)
assert.ok(Math.abs(inkLayout.contentH - inks.contentH) <= inks.tolerance * inks.contentH, `ink band contentH: got ${inkLayout.contentH}, engine says ${inks.contentH}`)
for (const c of inks.cases) {
  const got = inkPage.layoutInkBand(c.view, c.viewportW, c.viewportH, { maxHeight: c.maxHeight, maxPixels: c.maxPixels })
  for (const k of ['top', 'height']) {
    assert.ok(Math.abs(got[k] - c.band[k]) <= inks.tolerance * Math.max(1, Math.abs(c.band[k])), `ink band ${c.name} ${k}: got ${got[k]}, engine says ${c.band[k]}`)
  }
}
assert.equal(inks.cases.length, 14)
console.log(`ok  ${inks.cases.length} ink band scenarios match the engine`)

// CanvasRenderer draws a dressed page's ornament layer into the engine's band: the layer has the
// base ink's rows and is blitted where the base ink is, so the border is not cut off at the
// tallest canvas or the ink budget. A stub canvas records each canvas's size and every blit.
{
  assert.ok(inkPage.dress(set, dressed.cases[0].dress), 'renderer: the engine refused the dress')
  const ctx = canvas => {
    const calls = { blits: [], paints: 0 }
    return new Proxy({ canvas, calls }, {
      get(t, k) {
        if (k in t) return t[k]
        if (k === 'drawImage') return (img, x, y) => calls.blits.push({ img, h: img.height, y })
        if (k === 'createLinearGradient' || k === 'createRadialGradient') return () => ({ addColorStop() {} })
        if (k === 'fill' || k === 'stroke') return () => { calls.paints++ }
        return () => {}
      },
      set() { return true },
    })
  }
  const canvas = (width = 1, height = 1) => { const c = { width, height }; c.ctx = ctx(c); c.getContext = () => c.ctx; return c }
  const had = { document: globalThis.document, Path2D: globalThis.Path2D }
  globalThis.document = { createElement: () => canvas() }
  globalThis.Path2D = class { moveTo() {} lineTo() {} quadraticCurveTo() {} bezierCurveTo() {} closePath() {} addPath() {} rect() {} roundRect() {} }
  const L = inkPage.currentLayout
  const [W, H] = [inks.spec.viewportW, inks.spec.viewportH]
  const views = [
    ['fitted', { scale: L.fitScale, offsetX: L.fitX, offsetY: L.fitY }, 64 << 20],
    ['magnified', { scale: 8, offsetX: 0, offsetY: -2000 }, 64 << 20],
    ['magnified at the bottom', { scale: 8, offsetX: 0, offsetY: H - 8 * L.contentH }, 64 << 20],
    ['under a budget of one screen', { scale: 8, offsetX: 0, offsetY: -2000 }, 4 * W * 2 * H * 2],
    ['under a budget the bare page fits', { scale: 1, offsetX: 0, offsetY: 0 }, 4 * W * 2 * Math.ceil(L.contentH * 2 + 2)],
  ]
  let drawn = 0
  for (const dpr of [1, 2, 3]) {
    for (const [name, view, budget] of views) {
      const c = canvas(W * dpr, H * dpr)
      const r = new CanvasRenderer(c)
      r.inkBudget = budget
      r.draw(inkPage, view, dpr)
      const band = inkPage.layoutInkBand({ scale: view.scale * dpr, offsetX: view.offsetX * dpr, offsetY: view.offsetY * dpr }, W * dpr, H * dpr,
        { maxHeight: 16384, maxPixels: budget / 4 })
      const rows = Math.max(1, Math.ceil(band.height * view.scale * dpr))
      const y = Math.round(dpr * (view.offsetY + band.top * view.scale))
      const tag = `renderer ${name} at dpr ${dpr}`
      const [orn, base] = c.ctx.calls.blits
      assert.ok(orn && orn.img === r.ornamentLayer && base && base.img === r.base, `${tag}: the ornament layer, then the base ink`)
      assert.equal(orn.h, rows, `${tag}: the ornament layer is the band`)
      assert.equal(base.h, rows, `${tag}: the base ink is the band`)
      assert.equal(orn.y, y, `${tag}: the ornament layer sits at the band's top`)
      assert.equal(base.y, y, `${tag}: the base ink sits at the band's top`)
      assert.ok(rows <= 16384, `${tag}: ${rows} rows`)
      // the band covers the screen, so every row of the border on it
      assert.ok(y <= 0 && y + rows >= H * dpr || band.height * view.scale * dpr <= 16384 && band.top <= 0, `${tag}: the band covers the screen`)
      drawn++
    }
  }
  // One renderer shows a page after another. The engine can give a freed page's address to the
  // next page, whose dress has the same revision, so the raster belongs to the page object.
  let sameAddress = 0
  {
    const c = canvas(W, H), r = new CanvasRenderer(c), view = { scale: 1, offsetX: 0, offsetY: 0 }
    const paints = () => r.ornamentLayer ? r.ornamentLayer.ctx.calls.paints : 0
    for (let i = 0, address = 0; i < 12; i++) {
      // Where the allocator puts a page is its own business: hold the pages that land elsewhere,
      // so that it comes to hand out the address of the one before.
      const held = []
      let page = engine.loadPage(readFileSync(pagePath))
      while (i && page.h !== address && held.length < 16) { held.push(page); page = engine.loadPage(readFileSync(pagePath)) }
      held.forEach(p => p.free())
      page.layout(inks.spec)
      page.dress(set, dressed.cases[0].dress)
      if (page.h === address) sameAddress++
      address = page.h
      const before = paints()
      r.draw(page, view, 1)
      const after = paints()
      assert.ok(after > before, `renderer: page ${i + 1} draws its own border`)
      r.draw(page, view, 1)
      assert.equal(paints(), after, 'renderer: a frame that moves nothing keeps the border')
      page.free()
    }
    assert.ok(sameAddress > 0, 'renderer: no page took the address of the one before, so this shows nothing')
  }
  // an undressed page has no ornament layer
  inkPage.undress()
  const bare = canvas(W, H)
  const r = new CanvasRenderer(bare)
  r.draw(inkPage, { scale: 1, offsetX: 0, offsetY: 0 }, 1)
  assert.equal(r.ornamentLayer, null)
  assert.deepEqual(bare.ctx.calls.blits.map(b => b.img), [r.base])
  globalThis.document = had.document
  globalThis.Path2D = had.Path2D
  console.log(`ok  CanvasRenderer draws a dressed page's border into the engine's band (${drawn} views)`)
}
inkPage.free()
set.free()
