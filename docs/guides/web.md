# Web

The `@quran.ws/engine` package draws a page on a canvas. It holds code only: the app loads the
page files from the [CDN](cdn.md) or from its own server.

```sh
npm install @quran.ws/engine
```

## Show a page

<!-- snippet: web/page.mjs#page -->
```js
import { QvpEngine, CanvasRenderer, wasmUrl } from '@quran.ws/engine'

export async function showPage(canvas, base = 'https://cdn.quran.ws/qvp/v1.0.0/hafs-kfgqpc-1441') {
  const bytes = async url => {
    const response = await fetch(url)
    if (!response.ok) throw new Error(`${url}: ${response.status}`)
    return new Uint8Array(await response.arrayBuffer())
  }
  const engine = await QvpEngine.init(await bytes(wasmUrl))
  const page = engine.loadPage(await bytes(`${base}/042.qvp`))

  new CanvasRenderer(canvas).draw(page)
  return page
}
```
<!-- /snippet -->

## Work with the page

The samples below share these names.

<!-- snippet: web/snippets.mjs#import -->
```js
import { QvpEngine, CanvasRenderer, wasmUrl, T, Sel, LAYER } from '@quran.ws/engine'
```
<!-- /snippet -->


### Load the engine and a page

`bytes` is your own function that returns the bytes of a URL as a `Uint8Array`.

<!-- snippet: web/snippets.mjs#load -->
```js
// `base` is where one mushaf's files are: <base>/042.qvp, <base>/ornaments.qvo
const engine = await QvpEngine.init(await bytes(wasmUrl))
const page = engine.loadPage(await bytes(`${base}/042.qvp`))
```
<!-- /snippet -->

### Draw

<!-- snippet: web/snippets.mjs#draw -->
```js
const renderer = new CanvasRenderer(canvas)
renderer.draw(page) // the whole page, fitted; call it again after a resize

// your own zoom and scroll: size the canvas yourself and pass the view
const { fitScale, fitX, fitY } = page.currentLayout
const view = { scale: fitScale, offsetX: fitX, offsetY: fitY }
renderer.draw(page, view)
```
<!-- /snippet -->

### Colour and highlight

<!-- snippet: web/snippets.mjs#style -->
```js
page.style(Sel.kind('mark'), '#1a73e8', { layer: LAYER.THEME })
const handle = page.highlight(T.ayah(2, 255), { mode: 'band', band: '#d6a3264d' })
```
<!-- /snippet -->

### Touch

<!-- snippet: web/snippets.mjs#hit -->
```js
// x and y are CSS px from the canvas's top left corner, such as a pointer event's offsetX
// and offsetY. `view` is the zoom and scroll the page was drawn with: undo it first.
const at = page.viewToLayout(view, x, y)
const found = page.hitTestView(at.x, at.y, { maxDistance: 6 })
if (found) page.select(found.word)
```
<!-- /snippet -->

### Hide for memorisation

<!-- snippet: web/snippets.mjs#hide -->
```js
page.mask(T.page(), 'hide')
page.removeMask()
```
<!-- /snippet -->

### Letters

<!-- snippet: web/snippets.mjs#letters -->
```js
page.attachLetters(await bytes(`${base}/042.qvl`))
const letter = page.letter(0, 0)
```
<!-- /snippet -->

### One line, word or letter alone

<!-- snippet: web/snippets.mjs#alone -->
```js
// Draw one line, one word or one letter with nothing else. A letter needs the letter layer:
// page.attachLetters(bytes). `scale` is CSS px per page unit.
const pathsOfWord = w => Array.from({ length: page.words[w].nPaths }, (_, k) => page.words[w].firstPath + k)

function drawAlone(paths, box, scale = 4) {
  canvas.width = Math.ceil((box.x1 - box.x0) * scale)
  canvas.height = Math.ceil((box.y1 - box.y0) * scale)
  const ctx = canvas.getContext('2d')
  ctx.setTransform(scale, 0, 0, scale, -box.x0 * scale, -box.y0 * scale)
  const all = page.buildPaths()
  for (const i of paths) ctx.fill(all[i], page.pathEvenOdd(i) ? 'evenodd' : 'nonzero')
}

const around = words => ({
  x0: Math.min(...words.map(w => page.words[w].x0)), y0: Math.min(...words.map(w => page.words[w].y0)),
  x1: Math.max(...words.map(w => page.words[w].x1)), y1: Math.max(...words.map(w => page.words[w].y1)),
})

const onLine = page.targetWords(T.line(line))
drawAlone(onLine.flatMap(pathsOfWord), around(onLine))       // a line
drawAlone(pathsOfWord(word), page.words[word])               // a word
if (page.hasLetters()) {
  drawAlone(page.letterMembers(word, letter).map(m => m.path), page.letter(word, letter).box) // a letter
}
```
<!-- /snippet -->

### Larger text

<!-- snippet: web/snippets.mjs#reflow -->
```js
page.layout({ viewportW: width, viewportH: height, reflow: { zoom: 1.6 } })
```
<!-- /snippet -->

### A file that does not load

<!-- snippet: web/snippets.mjs#errors -->
```js
let page
try {
  page = engine.loadPage(data)
} catch (error) {
  // show the message where the page would be: an empty page tells the reader nothing
  return { page: null, message: error.message }
}
```
<!-- /snippet -->

See also [ornaments](ornaments.md), [tajweed](tajweed.md) and the [API reference](../reference/README.md).

## The lite decoder on the web

For a small Canvas-only reader that needs page drawing and word bands, import
the dependency-free QVP decoder. It loads the original page files directly and
does not load Wasm:

```js
import { loadPage } from '@quran.ws/engine/lite'

const page = await loadPage('/pages/042.qvp')
const canvas = document.querySelector('canvas')
page.draw(canvas.getContext('2d'), page.fit(canvas, 24))
```

Where the lite modules overlap the engine, they use the engine's names, default ink and
highlight band, and limits. These differences stay:

- The lite hit test takes word boxes only, with no gap bias and no distance.
- A bad input throws, where the engine answers null.
- A lite passage keeps `box` (`[x0, y0, x1, y1]`) and `wordBox` beside the engine's `x0`, `y0`,
  `x1`, `y1` and `wordX0` to `wordY1`.
- A lite passage always draws the ayah medallions. It has no `maxRows`, ellipsis,
  `keepAyahMark`, `omitAyahMarks`, basmalah, medallion alone or dress.

### Canvas resolution

Canvas2D rasterises these unhinted vector outlines. Give the canvas at least two backing
pixels per CSS pixel. Above that floor, use the display's device-pixel ratio rather than a
multiple of it. Extra supersampling makes the browser downsample the result and can leave
thin strokes and diacritics soft or uneven.

```js
const rect = canvas.getBoundingClientRect()
const pixelRatio = Math.max(2, window.devicePixelRatio || 1)
canvas.width = Math.round(rect.width * pixelRatio)
canvas.height = Math.round(rect.height * pixelRatio)
canvas.style.width = `${rect.width}px`
canvas.style.height = `${rect.height}px`
page.draw(canvas.getContext('2d'), page.fit(canvas, 24 * pixelRatio))
```

An app may cap the backing dimensions or total pixel count to control memory use. The web
example uses this rule and caps its ratio at three.

Page files are served from `cdn.quran.ws` under immutable, versioned URLs, so a
browser can load one page without shipping the data — [CDN](cdn.md):

```js
const page = await loadPage('https://cdn.quran.ws/qvp/v1.0.0/hafs-kfgqpc-1441/042.qvp')
```

`cdn.quran.ws` mirrors the signed releases of the stack. This repo publishes two
kinds of artifact, each on its own version line:

| folder | holds |
|---|---|
| `qvp/<version>/<mushaf>/` | page data, atlas, text sidecars, QVP/SVG/font surah-name assets, the brotli bundle |
| `engine/wasm/<version>/`, `engine/apple/<version>/`, `engine/android/<version>/` | engine builds |

A `latest.json` names the current version of each mushaf's data and of each engine build. Other repositories of the
stack publish their own folders on the same host — [CDN](cdn.md) has the layout.

`qvp.quran.ws/<version>/` redirects to `cdn.quran.ws/qvp/<version>/`, so URLs
published before the move still resolve.

Decoded words include their `surah`, `ayah`, `word` and page-coordinate `box`.
`page.hitTestExact(x, y)` returns the word at a point in those same page coordinates.
`drawWords(ctx, wordIndices, options)` draws selected words with their dots,
diacritics and pause marks. `drawDecorations(ctx, options)` draws non-word page
elements such as ayah markers, surah banners, basmalahs, division and sajdah
marks, running heads and page numbers. Both accept the same `scale`, `x`, `y`
and `ink` options as `draw()` and leave clearing and sizing to the caller.

A passage is a verse excerpt that wraps to its container: the core lays it out (`qvp_passage_*`, bound as `QvpPassage` in QvpKit, `qvp.js`, the Android SDK and the Flutter plugin). For a passage without Wasm, import the optional `QvpPassage` from `@quran.ws/engine/lite/passage`, a JavaScript port of the same layout. It takes `decodeGeometry()` pages and a complete ayah range, including ranges across pages, and preserves verse medallions and sajdah signs. See [Lite passages](#lite-passages). The base lite import does not load this layout code.

Use the main package for full-page layout, exact hit-testing, search, styling, selection,
masks and animation. With an optional letter layer (`NNN.qvl`, ["Letters"](../reference/letters.md)), it
also colours, reads and hit-tests single letters and marks.

## Lite passages

`@quran.ws/engine/lite/passage` lays out a contiguous range of complete ayahs in JavaScript. It loads no Wasm. Words keep their original outlines, dots and reading signs; the layout moves them onto rows of the requested width. It includes every selected ayah medallion and the relevant division and sajdah marks. Page numbers, running heads, surah banners and unnumbered basmalahs belong to the printed page and are not part of an excerpt.

This is an optional entry point. Importing `@quran.ws/engine/lite` alone does not load the passage layout. It is not a replacement for the full engine's page reader, zoom control, selection or styles.

```js
import { decodeGeometry } from '@quran.ws/engine/lite'
import { QvpPassage } from '@quran.ws/engine/lite/passage'

const response = await fetch('https://cdn.quran.ws/qvp/v1.0.0/hafs-kfgqpc-1441/042.qvp')
if (!response.ok) throw new Error(`Page: HTTP ${response.status}`)
const page = decodeGeometry(await response.arrayBuffer())
const passage = new QvpPassage([page], { surah: 2, from: 255 })
const layout = passage.layout({ width: 366, scale: 0.9 })

const ratio = Math.max(2, window.devicePixelRatio || 1)
canvas.width = Math.ceil(layout.width * ratio)
canvas.height = Math.ceil(layout.height * ratio)
canvas.style.width = `${layout.width}px`
canvas.style.height = `${layout.height}px`
passage.draw(canvas.getContext('2d'), layout, { pixelRatio: ratio, ink: '#231f20' })
```

### Inputs and results

`new QvpPassage(pages, {surah, from, to = from})` accepts the geometry returned by `decodeGeometry()`, not `QvpLitePage`. Supply every page containing the requested range. Pages may arrive in any order. Missing ayahs, incomplete fragments, duplicate pages and passages over 4,096 words throw rather than show partial Quran text. The app decides which pages to fetch and how many ayahs to show; the module does not fetch anything. `passage.ayahs` contains `{surah, ayah, text}` in reading order, with the text from the page's own word records.

Pages 1 and 2 print their words smaller than the other pages. A passage draws every word at the size of its first word: when a range runs from page 2 into page 3, the words of page 3 are resized to the size of page 2.

`passage.layout({width, scale = 1, lineSpacing = 1, padding = 2, align = 'right', maxStretch = 2})` returns:

- `width`, `height`, `scale`: CSS-pixel canvas dimensions and the actual scale from page units. Scale shrinks only if a whole word and its attached signs would exceed the width.
- `rows`: each row's `box` and `baseline` in CSS pixels.
- Every record below also has the engine's names for its box: `x0`, `y0`, `x1`, `y1` (and
  `wordX0` to `wordY1` on a word).
- `words`: `{surah, ayah, word, row, box, wordBox}`. `box` includes the signs that travel with
  that word. `wordBox` is the word alone: the word that closes an ayah leaves its medallion out.
- `ayahs`: `{surah, ayah, text, box}`, suitable for an accessible text layer or scrolling to a cited ayah.

`align` accepts `right`, `center` or `justified`. A justified row but the last opens its word gaps, in equal shares, until it reaches both edges, by at most `maxStretch` times the passage's usual air between two words (0 or less lifts the cap); two words drawn as one piece of calligraphy keep their distance, and what a row has left over is split between its two sides. `lineSpacing` is a multiplier, at least 1. The rows may need more room for tall ink. The layout balances row lengths, and stretches gaps only to justify; it is intentionally not the full page reader's fitted breaking or zoom policy. A surah's basmalah is not part of this module: the engine loads it (`qvp_passage_load_basmalah`). Layout is independent of canvas resolution and can run without the DOM.

`passage.draw(context, layout, {pixelRatio = 1, ink = '#231f20'})` draws the layout made by that passage. It saves and restores the context but does not clear or resize its canvas. The caller supplies the backing ratio and caps the canvas dimensions or pixel budget as needed. Drawing requires Canvas2D and `Path2D`; decoding and layout do not.

### Geometry and lifetime

The decoder now exposes `lines`, `ayahs`, `decorations`, word `text`, and path `kind`, `mark` and `family` alongside the existing geometry. Indices are zero-based. Optional decoration and line indices are -1 when absent. Empty line/ayah/decoration bounds are `null`. The QVP wire format is unchanged.

The passage module measures outlines in thin bands rather than separating word bounding boxes. It keeps deeply interlocked adjacent words at their printed relative position. All pages share the same band height, so a range spanning a page boundary can form one row. Curves are sampled only to measure spacing: drawing uses their unchanged original operations. The reference Rust engine supplies fixtures for line spacing and ink clearance; the clearance test allows 0.75 page units because the Rust reader's band height varies with each page while the passage bands must be shared across pages.

Ayah medallions and sajdah signs travel with the word that closes their ayah. A division mark travels with the word it opens. A sajdah stroke belongs to the words geometrically underneath it, which can be in an earlier ayah than the closing sign. If those words wrap, the stroke is drawn on each affected row; only that stroke is stretched horizontally.

Decoded pages are immutable inputs. Preparation is bounded per page to two million sample points and 32,768 allocated measurement bands; exceeding either limit throws. This prevents extreme coordinates or repeated geometry from expanding an otherwise bounded QVP file into unbounded work or memory. The complete 604-page dataset is checked against these limits. Preparation and Canvas paths use weak caches keyed by those pages. Keep a bounded app-owned page cache; dropping a passage, its layouts and unused pages releases the associated data. Reuse the passage when its container changes width. Do not lay it out on every scroll event.

A canvas is not an accessible text document. Supply a Unicode text layer for screen readers and copying. The module's text is optional to the host; an app may keep its existing verified text corpus. Theme changes require drawing with a new ink colour, not recomputing the layout.

### Checks

`npm run test:lite` runs synthetic tests and the Rust codec fixture without data. With `dist/pages/` present, it also checks all 604 pages at three widths, all ayah medallions, a range spanning pages and the Rust-generated ink measurements. `scripts/check.sh gates` requires those data tests. `scripts/gen-conformance.sh` regenerates `conformance/lite-passage-metrics.json` from Rust; no Wasm is needed by passage consumers.
