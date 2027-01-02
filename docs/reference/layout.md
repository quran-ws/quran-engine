# Layout

```js
const L = page.layout({viewportW, viewportH, padTop, padBottom, padLeft, padRight,
                       lineSpacing: 1.0, fillHeight: false, gridLines: 0,
                       cropLeft: 0, cropRight: 0, maxAspectSlack: 0, bannerZoom: 0,
                       surahHeaderFrames: true});
// L = {scale, offsetX, offsetY, contentW, contentH, lineSpacing, lineDy[], slots[], fitScale, fitX, fitY}
page.layoutLineSpacingToFill(spec)   // the lineSpacing multiplier that fills the padded viewport of spec
page.layoutWastedFraction(spec)      // the share of the padded viewport left empty at fit-to-width
page.layoutPrintedHeight(spec)       // the page's height at the printed pitch: contentH before fill-height adds leading
page.grid                            // {nLines, lineSpacing}: the mushaf's line count and the printed spacing
page.lineSpacing                     // the printed line spacing of this page, in page units
```

**The fit.** `fitScale`, `fitX`, `fitY` is the view transform for the laid-out content. A
host draws at `fitX + fitScale·viewX`, `fitY + fitScale·viewY` and applies its own pan and
zoom on top. A printed page shows whole: `fitScale` shrinks the content to fit both the
viewport width and height (it is never more than 1), and the content is centred. A reflowed
page is scrolled, not shrunk: `fitScale` is 1, the content is centred across the viewport,
and its top is at the top of the viewport. The content of a dressed page includes its border
and its labels (see [Dress](ornaments.md)). An enlarged page leaves the border and the labels out,
unless `keepSurround` is set. `maxAspectSlack` bounds the width of the page
inside the padding to `(viewportH - padTop - padBottom)·pageW/pageH·slack`, so a landscape
screen does not stretch the lines (0 = no bound; the examples use 1.15). `cropLeft`/`cropRight`
cut the printed side margins (page units) so the ink spans the padded width. On a dressed page
a crop never cuts into a medallion: a crop that would is narrowed to the medallion's edge. On a
page with a border the crops do nothing, because the border goes around the text column.
Wrappers compute none of this; the engine's answers for forty viewport cases are in
`conformance/scenarios/layout.json`.

**`bannerZoom` caps how big a surah name or a basmalah gets as the reader zooms in**, as a
multiple of its PRINTED size. 0 (the default) leaves it uncapped: the drawing grows with the
words around it until it fills the row, which for a surah name is about five times the print.
1 holds it at the printed size however far the reader zooms — what a host that draws its own
frame around the printed name wants, since the frame has a shape to keep. Only a reflowed page
grows a banner at all.

**`surahHeaderFrames` controls the source-native frame around a surah name.** It defaults to
`true`, preserving the printed page. Set it to `false` when the host supplies its own frame.
The native frame is then omitted from drawing and from exact hit testing. Reflowed titles and
the reusable title assets are frameless either way.

**Drawing your own frame.** `page.surahHeadersView()` gives each heading two boxes in
viewport px: `x0, y0, x1, y1` is the box a frame fills, the page's text block wide and the
heading's row tall, and `titleX0 … titleY1` is the title ink inside it. Both leave out a
native frame, whether the layout draws one or not, so the numbers do not change when the
reader turns the frame off. `page.surahHeaders()` is the same in page units.

```js
page.layout({ ...spec, surahHeaderFrames: false, bannerZoom: 1 });
for (const h of page.surahHeadersView()) {
  ctx.strokeRect(h.x0, h.y0, h.x1 - h.x0, h.y1 - h.y0);   // your frame
}
```

`bannerZoom: 1` belongs with this: it holds the title at its printed size as the reader zooms,
so a frame with a fixed shape still fits it.

Read the boxes from `surahHeadersView()` rather than mapping `decorationInfo` yourself. That
box is the one stored in the file, so it covers the native frame you just hid, and it is in
page units: the layout moves a heading's line by `L.lineDy[line]`, and a mapping that leaves
that term out draws the frame about eight px above the title on a printed page.

**What this is for.** A printed mushaf page is squatter than a phone screen: fitted to the
width of a tall viewport it leaves a band of empty paper top and bottom. The layout knobs
exist to fill that empty band with leading, so the lines drift apart until the page fills
the screen, and for nothing else. They are an expansion control, never a compression one.

Horizontal placement is as printed; each line moves by `lineDy[line]`. The one exception is page 1
or 2 in a page frame (["The two opening pages"](ornaments.md#the-two-opening-pages)): there each line also has a scale, and
`layoutPlacements()[line]` is what maps it. Lines are never
re-spread onto a grid (printed lines are not equally tall or equally spaced, and ink
crosses into neighbouring lines): every line keeps its printed position and the same
delta is added between each pair of consecutive lines. One name covers the concept at
every level: `page.lineSpacing` is the printed spacing, the spec's `lineSpacing` is the
multiplier you ask for, `L.lineSpacing` is the spacing the layout produced. The delta is
`page.lineSpacing·(lineSpacing − 1)`; `fillHeight` picks the delta that makes the page fill
the padded viewport instead. A short page (fewer lines than the grid, pages 1 and 2) has no
height of its own to fill, so under `fillHeight` it takes the rows a full page gets,
`(viewportH − pads)/gridLines` each, centred. Leading only opens up: the printed spacing
is the floor, and a page that cannot fit at it reports a `contentH` taller than the
viewport. `slots[]` boundaries sit halfway between neighbouring lines, except beside a
header line (surah name, basmalah), where they stop half a line spacing from the line's
centre: the banner on pages 1 and 2 sits several line spacings above the text, and that
gap is not the first line's.

**Spacing only opens up.** The delta is clamped at 0, so `lineSpacing < 1` or a
`fillHeight` that would need to tighten lays the page out exactly as printed. Lines can
never be pulled closer together than the mushaf prints them. The text width is not
adjustable either: the page is always fitted to the padded viewport width
(`scale = (viewportW − padLeft − padRight) / pageW`), so the only layout knob a reader gets
is more leading, never a narrower or wider line.

`gridLines` is the grid the page is laid out inside, not the page's own line count. 0
means the page's grid (`page.grid.nLines`: 15 for this mushaf, or more when a page has
more), clamped up to `page.nLines`, never down. A short page laid out on 15 lines,
Fatihah's 7 for instance, is therefore centred in a full-page box: without `fillHeight` it
draws at under half the height with the rest of the viewport left empty; with it, its lines
take full-page rows. That is the spec working, not a rendering bug. Pass
`gridLines: page.nLines` when you want the page to fill what you gave it, and keep the
default only when several pages must share one grid.

`wordBoundsView(i)` gives a word's box in viewport px for scroll-into-view.

## CanvasRenderer (web)

`renderer.draw(page)` shows the whole page. It sizes the canvas to its CSS size times `dpr`,
and it lays the page out again only when that size changed. It keeps the rest of the last layout
spec (padding, reflow, the zoom control's), and draws the page fitted. `page.currentLayout` then
holds `fitScale`, `fitX` and `fitY`, the view to hit test with. A canvas with no CSS size
(hidden, or an `OffscreenCanvas`) throws.

`renderer.draw(page, view, dpr)` draws your own zoom and scroll and sizes nothing. `dpr` defaults
to the window's.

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
