# QVP engine API

One engine, one contract. The C ABI in `crates/qvp-ffi/include/qvp.h` is the source of
truth; every wrapper (`web/qvp.js`, Kotlin, Dart, React Native, Swift) exposes the same
names in the platform's own casing, so this page documents once and applies everywhere.
Examples are JavaScript; the same call is `page.hitTest(...)` in Dart, Kotlin and Swift
and `qvp_hit_test(...)` in C.

**Conventions**

- **Colours** are `0xRRGGBBAA`. Alpha 0 means *hidden* in a style and *leave alone* in a theme.
  Wrappers also accept `'#rgb'`, `'#rgba'`, `'#rrggbb'` and `'#rrggbbaa'`, read by the engine
  (`qvp_color_parse`). Any other string is an error.
- **Page units** are the printed page's viewBox space (345 × 550 for this mushaf, y down).
  Anything named `…View` is in *viewport pixels through the current layout*.
- **Defaults.** Every default a wrapper applies (ink, highlight colours and padding, gap bias,
  tap distance, mask and reveal colours, crop padding, the reflow defaults
  `QVP_DEFAULT_REFLOW_RELAX` and `QVP_DEFAULT_REFLOW_MAX_STRETCH`, the selection band's side
  padding `QVP_DEFAULT_SELECTION_PAD_X`, the ink band's ceiling `QVP_DEFAULT_MAX_INK_HEIGHT`) is a `QVP_DEFAULT_*` value in `qvp.h`,
  defined once in the engine (`crates/qvp-core/src/defaults.rs`) and mirrored as `QvpDefaults`
  in each wrapper; the parity check keeps every copy equal.
- **Errors.** A wrong argument is an error on every platform, never a silent default: an unknown
  name (form, division, mask, highlight, search, zoom or reflow mode, path kind, mark), a colour
  or target string that does not parse, and a reflow `fill`, `breaks` or `gaps` that the engine
  does not know. JavaScript throws `TypeError`, Kotlin `IllegalArgumentException`, Dart
  `ArgumentError`, React Native rejects or throws in JavaScript. In Swift the typed values make
  most of these impossible; a bad colour or mark name stops the program.
- **Numbers out of range** (a surah, ayah, word or page above 65535 or not in the data) find
  nothing or are refused. The engine never cuts them to 16 bits.
- **Dress.** A style the set does not have, or an index it does not hold, refuses the whole
  dress: nothing is applied and the call answers null, nil or false. A style that has no ornament
  of one kind leaves that kind off.
- **Passages** are drawn whole. When a page of the passage is not given to the draw call, the call
  fails and draws nothing (`Error`, `IllegalArgumentException`, `ArgumentError`,
  `QvpError.missingPage`).
- **Lines of a reflowed page.** A reflowed page has rows of words, not the printed lines, so
  `lineTransform` and `lineMatrix` fail on it (web and Kotlin throw; Swift returns nil). Use
  `decorationTransform` or the layout's placements.
- **Page views** start the same on every platform: no padding, no width cap, no shadow and a
  transparent paper. A host that wants margins sets them.
- **Page view callbacks.** `onSelectionChanged` is called when the selected words change, during
  the drag and on clearing, with an empty list after a clear. `onZoomChanged` is called when the
  reader's zoom changes (mode, step or size), by a gesture or a call. A zoom that is carried to
  the next page is not a change and calls nothing.
- **Handles.** Every mutating style/highlight call returns a handle; removing the handle
  undoes exactly that call and nothing else. There is a `clear`, but you never need it.
- **Targets** resolve to a word list: `'page'`, `'2:255'` (ayah), `'2:255:3'` (word),
  `'2:255-257'`, `'line:7'`, `'surah:2'`, a word index, an array of word indices, or a
  `T.*` constructor.
- **Selectors** say what a style rule applies to, from a whole page down to *the second
  diacritic of one word*: `Sel.page()`, `Sel.word(i)`, `Sel.ayah(s,a)`, `Sel.line(n)`,
  `Sel.wordBody(i)`, `Sel.wordMarks(i)`, `Sel.wordMark(i, nth)`, `Sel.wordMarkNamed(i, 'fathah', nth)`,
  `Sel.wordPath(i, nth)`, `Sel.path(p)`, `Sel.mark('shaddah')`, `Sel.category('harakah')`,
  `Sel.family('dots')`, `Sel.kind('mark')`, `Sel.decoration('ayah-mark')`, `Sel.decorationIndex(d)`.
  With a letter layer: `Sel.letter(i, l, part)`, `Sel.letterMark(i, l, nth)`,
  `Sel.letterMarkNamed(i, l, 'hamzah')`, `Sel.wordChars(i, first, last)` ("Letters" below).
- **Freed objects.** A call on a freed page, atlas, ornament set or passage throws the
  platform's ordinary error with the object's name (`Error` in JavaScript, a rejected promise in
  React Native, `IllegalStateException` in Kotlin, `StateError` in Dart in every build mode, a
  fatal error in Swift, whose calls do not throw), and no wrapper passes a null handle to the engine.
- **Free twice.** A second `free`, `close` or `dispose` does nothing, and the Kotlin handle is
  atomic, so two threads that close the same object free it once.
- **Array results.** Every array getter reads the total count the engine returns and asks again
  with a larger buffer when the first one was too small, so no wrapper cuts a result short.
- **The engine computes, the host renders.** Hit-testing, layout, styling, highlight bands,
  masks and search are engine calls. A wrapper marshals the calls and renders the results.
- **Data is separate from code.** Pages (`NNN.qvp`), the atlas (`atlas.qva`), optional text
  sidecars (`NNN.words.json`) and reusable title-only assets under `surah-names/` are loaded
  by the app; no package bundles them. Titles are published as individual and combined QVP
  and SVG files, plus a WOFF2 font and its map.

## Loading

```js
const engine = await QvpEngine.init(wasmBytes);           // native: QvpEngine(library path)
const page   = engine.loadPage(await fetchBytes('pages/042.qvp'));
const atlas  = engine.loadAtlas(await fetchBytes('pages/atlas.qva'));   // optional
page.attachWords(await fetchJson('pages/042.words.json'));               // optional forms
page.free(); atlas.free();
engine.free();                                            // web: frees what is still open, then the engine's scratch memory
```

`free()` is safe to call twice. On a freed page, atlas, ornament set, passage or engine, any
call that reaches the engine throws an error that names it, such as `QvpPage was freed`.
Cached arrays such as `page.words`, `page.lines` and `page.currentLayout` stay readable.
`engine.free()` frees every handle still open; `free()` on one of them afterwards does
nothing.

A load that fails throws the platform's error with the engine's reason, such as
`qvp_page_load failed: not this kind of file`. `engine.lastError()` (C `qvp_last_error`, Swift
`QvpError.lastReason`) gives the reason of the last load on the thread, or an empty string.
React Native rejects the promise with the reason in its message.

`page.pageLabel(language)` is what a page view says of itself to a screen reader:
`Mushaf page 42`, or `صفحة المصحف 42`. The views of Android, iOS and Flutter read it, in
English unless their `labelLanguage` says Arabic. A label an app sets itself on an Android or
UIKit view takes its place.

`page.width/height/page/nLines/nAyahs/nWords/nPaths/nDecorations`, `page.lineSpacing`,
`page.grid`.

## Words, ayahs, lines, decorations

| | |
|---|---|
| `page.words[i]` | `{index, surah, ayah, word, line, lineIndex, ayahIndex, x0,y0,x1,y1, text, firstPath, nPaths}` |
| `page.ayahs[i]` | one **fragment** per printed line: `{surah, ayah, fragment, fragments, flags, rubuAlHizb, firstWord, nWords, ayahMarkDecoration, bbox}` |
| `page.lines[i]` | `{lineNumber, isHeader, firstWord, nWords, bbox, bandY0, bandY1, centre}` |
| `page.decorations[i]` | `{decoration, surah, ayah, line, bbox, text, firstPath, nPaths}` — ayah marks, surah banners, basmalah, division rosettes, sajdah signs, page furniture |
| `page.findWord(s,a,w)` | index or −1 |
| `page.targetWords(target)` | word indices in reading order |
| `page.wordForm(i, form)` | `'rasm_uthmani' \| 'rasm_imlai' \| 'qpc' \| 'rasm' \| 'search'` (derived forms need the sidecar; `hasForm(form)`) |
| `page.attachWords(json)` | attach `NNN.words.json` (`{"s:a:w": {rasm_uthmani, rasm_imlai, qpc, rasm, search}}`); returns words updated |
| `page.pathKind/Mark/Family/Category(p)`, `pathWord(p)`, `pathLine(p)`, `pathNthMark(p)` | per-path facts from the geometry table |

An ayah is several fragments. `targetWords('2:255')` gives all its words on the page;
`ayahWordCount(s,a)` returns `{count, isComplete}`; `isComplete` is false when the ayah
continues on another page.

**Word tokenization.** The mushaf holds **77,432** words, keyed `surah:ayah:word` — the
quran-ws shared word identity (the same keys quran-svg, quran-svg-elements and the tajweed
spans use). A host app with its own word table may tokenize an edge case differently (a
compound written as one word split into two, or the reverse); map at the boundary with
`findWord(s,a,w)` / `words[i].wordKey`, and treat a per-ayah word-count mismatch as
"skip, don't guess" — the engine's numbering follows the standard, never a host table.

## Metadata (no database needed)

`surahs()` → `{number, arabic, latin, english, place, ayahCount, hasSurahHeader, hasBasmalah}`;
`divisions()` → juz/hizb/nisf/`rubu_al_hizb` that **start** on the page; `rosettes()` (drawn division
marks); `sajdahs()`; `ayahMarks()` → real ayah medallions with centre/radius and the
ornament/numeral path indices (swap or recolorStyle them); `ayahKeys()`; `wordLabel(i)`,
`ayahLabel(i)` for screen readers.

## Text and search

```js
page.text('2:255')                                   // with the mushaf's own line breaks
page.text('page', {form: 'search', wordSep: ' '})
page.search('الرحمان', {mode: 'includes'})            // [{word, wordKey, text, index, isLooseMatch}]
page.citation([12, 13, 14])                           // "2:255" / "2:255-257" / "2:286, 3:1"
engine.strip(s); engine.fold(s); engine.normalize(s); engine.looseKey(s)
```

Search normalises both sides (strip marks + fold) and, when the strict pass finds
nothing, retries with the loose key so a typed `الرحمان` finds the printed `الرحمن`.
Modes: `includes`, `exact`, `prefix`. Without a sidecar it searches the stripped `rasm_uthmani`.

## Hit testing

```js
page.hitTestView(viewX, viewY, {maxDistance: 6, gapBias: 0.6})
// → {word, path, decoration, line, distance, isExact, wordKey, ayahKey} | null
```

Exact outline first, then **nearest with direction**: the point is resolved to a line
by its line spacing band, then to a word, with a gap between two words split 60/40 towards the
preceding (right-hand) word — trailing ink is drawn *into* the following gap in this
print. `hitAreas()` returns the same partition as boxes (no dead zones on a line);
`lineBands()` the line spacing bands. `hitTestExact`/`hitTestExactView` are the exact-only variants.
They find the outline under the point, else the box of a word or a decoration, and do not use
the gaps. Every hit has a `line`: the word's line, or the line of a decoration. `isExact` is true
only when the point is inside an outline, so a hit on a box alone has `isExact` false.
A negative `gapBias` means the engine default, 0.6, in the hit tests and in `hitAreas()`, as a
`maxDistance` of 0 or less means no limit. For the letter or the mark under a point, use
`hitTestLetter` and `hitTestLetterView` with a letter layer ("Letters" below).

## Layout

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
and its labels (see the dress section below). `maxAspectSlack` bounds the width of the page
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
or 2 in a page frame ("The two opening pages" below): there each line also has a scale, and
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

## Reflow

```js
const L = page.layout({viewportW, viewportH, padLeft, padRight,
                       reflow: {zoom: 1.6, fill: 'ragged' | 'justified' | 'centered', gaps: 'printed',
                                wordGap: 1, maxStretch: 1.6}});
// L.reflowed, L.rows, L.groups (dx, dy, kx, ky per group)
// L.pathGroup (qvp_layout_path_groups): the group of every path, null until the page reflows
page.reflowMaxZoom(spec)   // the largest zoom whose rows still hold every word of this page
L.omitted                  // (qvp_layout_omitted_paths) paths this layout does not draw
page.rowWords(row)         // the words of a reflowed row, in reading order
page.wordRow(word)         // the row a word landed on, or null
```

Reflow keeps the page width and breaks the words onto rows of that width. A row is the page's
printed text block, not the whole sheet, so the print's side margins stay. `zoom` is the ink
size as a multiple of fit-to-width, so a row holds `blockW/zoom` page units and the page grows
taller than the viewport: `fitScale` stays 1 and the host scrolls `contentH`. Without `reflow`
the layout above is unchanged.

**Zoom 1 is the printed page.** A `reflow` of `zoom: 1` or less lays the page out as printed:
`reflowed` is 0, there are no rows, and every knob above — leading, `fillHeight`, the grid a
short page sits on, the crops, the aspect bound — behaves exactly as it does without `reflow`.
A reader returning to 1 gets the printed page back, whatever else they have set. Rows appear
once the ink is bigger than the print, and text flows from one line into the next only once
the rows are narrower than the printed lines.

The running head (surah name and juz) and the page number are printed outside the page box.
They belong to the sheet, and a reflowed page has none, so they are left out and their paths
are listed in `L.omitted` for renderers to skip. `qvp_layout_omitted_paths` is that list. Once
the page reflows, the native frame around a surah name joins it, because a reflowed title is
frameless (see `surahHeaderFrames` above). A host that needs the sheet's furniture draws its own,
from `page.pageNumber` and the atlas.

What the engine holds to: a word is placed whole and is never reshaped or resized, an ayah
keeps the medallion that closes it on the same row, a sajdah line travels with its word, a
surah name or basmalah keeps a row of its own and text never flows across it, and no word
moves to another page.

**How the rows come out.** `breaks` picks where the words are cut into rows. `greedy` fills
each row until the next word does not fit, which is what leaves one row full and the next half
empty when a long word falls at a boundary. `even` weighs every row of a block together and
takes the cuts that leave them closest in width, costing a row the square of what it is left
short. `fitted`, the default, weighs a row by the width it can reach once its gaps have opened
as far as `maxStretch` allows, so a shortfall the spacing can absorb costs little and one it
cannot moves the cut; it also charges for the step between a row and the row above it, and for
the spacing spent, which makes a better cut worth more than a wider gap.

`printed` keeps each printed line on one row, in its own word order. It uses the full page
width instead of keeping the printed text block's side margins. Fill, gaps and vertical
stacking work as in other reflow modes; the printed line positions do not come back.
`reflowMaxZoom(spec)` returns the zoom at which the widest row, with the requested gaps,
reaches the page width. A larger zoom is clamped rather than breaking the row.
Reflow sizes a banner's row from its ink and normal line spacing, without carrying over a large printed gap.

Over all 604 pages at zoom 1.3, 1.8 and 2.4, counting every row that does not end a block,
because a row that ends a block is short only because the text ran out:

| breaks | median fill | standard deviation | rows under 60% | 95th step | worst step |
|---|---:|---:|---:|---:|---:|
| greedy | 92.6% | 10.48 pp | 2.40% | 29.1 pp | 87.1 pp |
| even | 91.3% | 8.71 pp | 1.03% | 21.2 pp | 87.1 pp |
| fitted | 90.6% | 8.45 pp | 0.92% | 19.5 pp | 64.8 pp |

The step is the difference in fill between a row and the row above it. `fitted` adds 7 rows
over the whole mushaf and costs 0.05 ms a page on a warm layout: 0.25 ms against 0.20 ms at
the median, 0.32 ms against 0.27 ms at the 95th percentile.

**The zoom steps a reader gets.** `page.zoomLevels(spec)` returns the zoom each step of a
reader's zoom control lands on for this page. The rows only rearrange at certain zooms, so a
zoom that breaks a page well can sit beside one that breaks it badly. The engine searches a
band around each nominal step and returns the zoom whose rows come out best, counting how
short the rows are, how much each differs from the row above, how tall the page grows, and how
far the zoom is from the step asked for. Each returned zoom is at least 8% above the one
before it. Zoom 1, the printed page, is the step every control starts from and is not
returned.

Over all 604 pages, against the same three steps taken at their nominal zoom:

| steps | median fill | standard deviation | rows under 60% | 95th step |
|---|---:|---:|---:|---:|
| nominal ×1.4, ×1.8, ×2.2 | 91.1% | 7.54 pp | 0.47% | 17.5 pp |
| searched | 92.4% | 6.79 pp | 0.17% | 15.7 pp |

The zooms chosen for a page differ from its neighbours' by 2.2% to 3.3% at the median and at
most 12.4%, so the ink changes size a little from page to page. Widening the band finds better
rows and makes that change larger. The search takes about 40 ms a page. Its answer depends only on the page: the same zooms come
back at every viewport measured, from 360x1200 to 820x1180, so a generator can work the table
out once and ship it.

`page.zoomSteps(spec)` reads this page's steps out of the table the engine carries, which is
what a reader's zoom control uses: the search runs once, at release time, and the engine ships
the answer. A lookup takes about 0.02 ms against about 40 ms for the search.

The table holds one mushaf: the Hafs KFGQPC pages of the data release. The engine reads a row
only for the page it was searched on, which it knows by the page's number and a fingerprint of
its size and of where its words and decorations stand. A page of another mushaf, or a redrawn
page, searches its own steps with the spec of the first call, and does not weigh them against
its neighbours.

The steps were chosen for the whole mushaf at once, weighing a page's own rows against how much
the ink changes size at the page turn, so no page turn changes the text size by more than 7%
and half change it by about 1%. They were chosen for the engine's own breaking and spacing: a
reader who changes a spacing knob keeps these steps and gets a page laid out with the settings
they asked for, so a spacing knob never resizes the text.

| steps | median fill | standard deviation | rows under 60% | 95th step |
|---|---:|---:|---:|---:|
| nominal ×1.4, ×1.8, ×2.2 | 90.5% | 7.49 pp | 0.47% | 17.1 pp |
| the shipped table | 91.3% | 6.90 pp | 0.21% | 15.8 pp |

`page.zoomLevels(spec, nominals, band)` runs the search itself, and
`page.zoomLevelCandidates(spec, nominal, band, floor)` returns every zoom it weighs with its
cost. These are what the generator uses; a reader does not need them.

`cargo run -p qvp-convert --release -- zoom-levels dist/pages crates/qvp-core/src/zoom_table.rs`
writes the table, and `--check` reports whether the committed one is still what the page data
and the layout produce. `scripts/check.sh gates` runs the check, and the table carries what it
was built from, so a change to the artwork or to the spacing defaults is caught rather than
left to drift.

`fill` is `centered` (the default), `ragged` (the row starts at the right margin) or `justified`
(gaps stretch to both margins; a row that cannot reach them, the row that ends a block or one
whose gaps would stretch past `maxStretch`, is centred). `gaps` is `uniform` (the
default) or `printed`, and `wordGap` scales whichever it picked. The knobs are read on the
printed page too, with `zoom` 0: they are what the zoom control reflows the page with, so a
host's fill holds from the first pinch. Every wrapper's `zoomSpec` keeps them at the printed size,
and its canvas takes the fill and the cap as `reflowFill` and `reflowMaxStretch`.

`relax` opens a row that still comes out short. Each row is opened a share of the way towards
the widest row within three rows of it, because those are the rows a reader sees beside it and
compares it with. The window slides, so a row is measured against its own neighbours rather
than against whichever group of rows it fell in, and it holds a fixed number of rows, so the
same page is set the same way on any screen. The row is never justified by this, and
`maxStretch` caps how far a gap may open, as a multiple of the air the page keeps between two
words. That cap is why a row of few words opens less than a row of many: fewer gaps, less room,
before the words stand apart. Half way (`relax: 0.5`) is where a page comes out most even —
past it only the rows with many gaps keep moving, and the page reads less even, not more.

**Words are spaced by the air between their strokes.** Not by the distance between their
boxes: the calligraphy interlocks one word's opening stroke with the one before it, so the
boxes of `سَاحِرٌ` and `كَذَّابٌ` overlap by 12 page units while the strokes stay 5 apart. Space
that pair by its boxes and it comes apart, leaving a hole where the strokes used to interleave.

The engine traces every word's outline into bands counted from its line's baseline
(`defaults::SLICES_PER_LINE`, 96 of them) and measures the narrowest distance between two words
over the bands they share: `page.wordsClearance(a, b, dx)`, with
`page.shiftForClearance(a, b, air)` for the shift that leaves a given air. The outline is
walked, not its points: a curve's control points stand far apart, so bands between them would
read as empty and a pair would be measured against ink that is not facing it. The tracing waits
until a reflow asks for it, because loading a page is otherwise three times faster.

The trace holds a word's marks as well as its letters, because a mark reaching past the letters
still has to clear the next word, and a band knows the height it reaches at. A medallion is
traced with the word it closes, so the next word is spaced from the medallion.

The shape decides what a pair may do: a final `م` written round lets the next word tuck under it
in 83% of pairs, the same letter written with a tail in 47%, and the engine reads that off the
ink rather than off a list of letters. Across the mushaf the print leaves ink clear of ink in
6,699 of 6,700 neighbouring pairs, and a reflowed row holds to that: of 37,788 placed pairs the
only ink that meets is the `ٱلرَّحْمَٰنِ ٱلرَّحِيمِ` the print draws as one piece. A reflowed row leaves every pair the air the print keeps on
that page, which across the 604 pages holds the placed air to a median of 4.2 page units and a
spread of 0.5, against a box gap that varies by 2.7.

Marks are not in this measure. A word's box holds them, two words in three carry ink that
reaches past their letters, and spacing to those would set such pairs tighter than the rest.

**One word drawn inside another.** Strokes almost never meet: 10 of this mushaf's 68,612
neighbouring pairs. Three of those are `ٱلرَّحْمَٰنِ ٱلرَّحِيمِ`, where `ٱلرَّحِيمِ` is set in the bowl
of `ٱلرَّحْمَٰنِ`, overlapping by 19 to 26 page units where the next deepest reaches 3.8. Such a
pair keeps the place the print gave it and justification does not stretch it; only a row break
between the two sets them as ordinary words. `page.wordsInterlock(a, b)` reports it, and
`defaults::INTERLOCK_DEPTH` is where the line is drawn.

**Where each mark goes.** What a mark is for decides which word it travels with, and the rows
then hold to what a reader expects of the page:

- The medallion that closes an ayah runs with that ayah's last word, so no row opens with it.
  Where the next word shares its row, the medallion is set midway between the two, measured as
  the air on either side, rather than at the distance the print gave it on a line it is no
  longer on.
- A sajdah mark closes the word before it and runs with that word, so no row opens with it
  either. It is followed by the medallion of its own ayah, and the two are read as one sign, so
  the engine gives them the same word whatever their geometry says.
- A rubu_al_hizb opens a division, so it runs with the word it opens and no row closes with it.

A mark printed inside the text block claims its own room on the row and keeps the distance the
print put between it and its word. In this mushaf every rubu_al_hizb and sajdah mark is printed
in the text. A mark printed out in the sheet's margin, where a reflowed row has no room, keeps
the margin and the side the print gives it and follows its word down to the new row.
The sajdah line is drawn over the words it marks, wherever they now are: when the span breaks
across rows, the stroke is drawn once per row, stretched along x to cover that row's part of
the span, and carrying the same shift as those words so it keeps the height above them the
print gave it. It is the one piece of ink the layout stretches, and only along x. A word is
always placed with `kx == ky == 1`.

One decoration can hold more than one mark: the sajdah of 16:50 on page 272 is a single
record holding the stroke over its words *and* the sign printed in the margin. They are placed
apart — the sign keeps its size and is drawn once, beside the word it stands next to — so a
path's group follows the job it does, not only the record it belongs to.

**What a renderer draws.** `page.layoutDrawList(bandTop, bandBottom)` is every drawing this
layout makes, in drawing order: `{path, placement}` pairs into `page.layoutPlacements()`. A
path the layout leaves out — sheet furniture, or a native surah frame once the page reflows — never appears, a sajdah
line stroked over the two rows its words landed on appears twice, and a printed page hands back
each path under its own line. So one loop draws any page, and no host has to know which case it
is in:

```js
for (const {path, placement} of drawList) { setTransform(places[placement]); fill(paths[path]); }
```

To put something of your own over a decoration, such as a frame over a surah name, read
`page.decorationPlacement(i)`: `{dx, dy, kx, ky}` in the current layout, on a printed page and
on a reflowed one. It is null with no layout, for an index with no decoration, and for one a
reflow leaves out.

The band holds it to a part of the laid-out page, in viewport px, as `L.slots` and every
`…View` answer are; a band no taller than nothing means the whole page.

A reflowed page is several screens of ink, so a renderer draws it into an image once and lets
the reader scroll that image, rather than drawing again on every frame. That is what the band
argument is for. On iOS the image is the content of a `UIScrollView`, so the scroll itself — the
deceleration, the rubber band at the ends, the indicator — is the platform's own.

**Which band to draw.** `page.layoutInkBand(view, viewportW, viewportH, {maxHeight, maxPixels})`
picks the band, so no host computes it. It returns `{top, height}` in layout px, the space of
`layoutDrawList`, and the band sits on the screen at `view.offsetY + view.scale · y`:

```js
const band = page.layoutInkBand(view, viewportW, viewportH, { maxPixels: inkBudget / 4 })
const drawList = page.layoutDrawList(band.top, band.top + band.height)
```

The band is the whole page when the page fits. Otherwise it is two screens tall around the
reader, and its top moves in steps: half a screen while the limits leave room for two. A pan
inside one step returns the same band, so the image in hand stays valid. A pan across a step
moves the band by exactly one step. With less than 2 px between the band and the screen, no
step of a whole pixel fits, so the top follows the reader. Put `band.top` in the image's cache
key.

The two limits are in viewport px, because a texture is measured on the screen, not in the
layout:

- `maxHeight` is the tallest band the host can draw. 0 takes `QVP_DEFAULT_MAX_INK_HEIGHT`
  (4096), a height that every GPU these wrappers run on can draw. No band is taller than
  `maxHeight`, and a screen taller than it gets a band of exactly `maxHeight`.
- `maxPixels` is how many pixels the host keeps for one band, its width times its height. 0
  means no limit. A host with a byte budget passes the budget divided by its bytes per pixel.
  The budget can shrink the band from two screens down to one screen, but not below: a band
  shorter than the screen leaves part of the screen with no ink. So a band can hold more
  pixels than `maxPixels` when one screen does.

The limits are in the unit of the viewport the host passes. A host that measures its view in
points, as iOS does, divides a limit in device pixels by the screen scale: a bitmap of 16384
rows at 3 pixels to the point is a `maxHeight` of 5461 points.

The page is whole when it fits under both limits, read this way. One case ignores both limits:
a view with no scale, a viewport with no height, or a scale, viewport height or `offsetY` that
is NaN or infinite has no screen to put a band around, so the band is the whole page however
tall it is.

A dressed page needs no rule of its own. Its border and labels are part of the content, so the
band that holds the ink holds them too, and a host draws the ornaments into the same band.

A host that draws in device pixels passes the view, the viewport and the limits in device
pixels, as `CanvasRenderer` does. The band comes back in layout px either way.

`reflowMaxZoom(spec)` is the largest zoom at which every word still fits a row (2.44 on page
121, whose longest word is 121 of 345 page units). Clamp a pinch to it; past it the engine
still lays the page out, but ink wider than a row runs past the margin. With `breaks: 'printed'`,
the limit measures whole printed rows instead, and the engine clamps to it.

**Groups.** A reflowed page shifts words, not lines, so `L.lineDy[line]` no longer places a
path. `L.groups` holds one `{dx, dy, kx, ky}` per group and `L.pathGroup[i]` the group of path
`i`: draw the path's points at `(kx·p.x + dx, ky·p.y + dy)` in page units, then apply `scale`
and the offsets as before. Without reflow there is one group per printed line, `dx` is 0, both
scales are 1 and `dy` is that line's `lineDy`, so one code path serves both.
`qvp_layout_path_groups` fills `L.pathGroup`. It returns nothing on a printed page, so there
`L.pathGroup` is `null` and a path's group is the index of its printed line. `slots[]` holds
the rows. `L.repeats` lists paths to draw a second time (`{firstPath, nPaths, dx, dy, kx,
ky}`), which is how one sajdah line covers two rows; a renderer draws them after the main
pass, in the same colour the path already has.

## The reader's pan and zoom

```js
let view = {scale: 1, offsetX: 0, offsetY: 0};
view = engine.viewZoomAbout(view, focalX, focalY, factor);   // a pinch, clamped
view = engine.viewPan(view, dx, dy);                          // a drag
view = engine.viewClamp(view, L.contentW, L.contentH, viewportW, viewportH);
view = page.viewAnchor(view, word, nx, ny, toX, toY, viewportW, viewportH);
const {x, y} = page.viewToLayout(view, touchX, touchY);       // a touch → the laid-out page
engine.viewSwipe(dx, dy, vx, vy)                              // +1, -1 or 0
engine.swipePages(dx, dy, vx, vy)                             // pages turned, in reading order
```

A layout places the page's ink; the reader pans and zooms on top of it. That arithmetic is the
engine's, so the platforms cannot drift apart: a host reads the gesture from its own recognizer
and asks for the view it produces. `viewZoomAbout` keeps the point under two fingers under
them, `viewClamp` centres an axis the content does not fill and covers the viewport on one it
overflows.

Every page view follows one rule for a pinch. On each frame the engine zooms about the focal
point the gesture began on, by the factor of the whole gesture. The host then pans the answer
by the drift of the focal point since the gesture began (`viewPan`), so two fingers also drag
the page, and holds the result with `viewClamp`. The view that the engine zooms is different for each control:

- Under `magnify`, `viewZoomAbout` or `zoomPinch` takes the view the gesture began on, because
  the factor already covers the whole gesture.
- Under `stepped` and `continuous`, `zoomPinch` takes the control the gesture began on and the
  view that its previous frame returned, before the drift. A step committed earlier in the
  gesture moved the page, and the engine finds the word under the fingers on the current layout.

`conformance/scenarios/zoom.json` holds the engine's answers for a drifting pinch under each
of the two kinds of control, and every wrapper's test suite replays them.

`viewAnchor` is the one reflow needs. A relayout moves a word to another row, so a host cannot
hold the page still by remembering pixels: it remembers the word under the fingers and the
point inside it (`nx`, `ny` from 0 to 1) and asks for the view that brings that point back to a
place on the screen. A word that moved rows cannot hold both axes on a page of fixed width —
its new row decides its x — so the vertical place is the one this keeps.

`viewSwipe` says which way the finger went: +1 right, −1 left, 0 when the drag is not a swipe.
`swipePages` (`qvp_swipe_pages`) says how many pages that turns, in reading order. The pages run
right to left, so a flick to the right is the page after this one, +1, and a flick to the left
the page before it, −1. Add the result to the page in hand. The engine holds this sign so no
host turns the book backwards.

## The reader's zoom control

```js
let zoom = {};                                           // stepped, on the printed page
const c = page.zoomPinch(spec, zoom, view, factor, x, y); // one frame of a pinch
zoom = c.zoom; view = c.view;                             // c.relaid: the page moved under it
spec = page.zoomSpec(spec, zoom);                         // the spec to lay out and hit-test with
page.zoomToStep(spec, zoom, 2, view);                     // a size button, a double tap, a reset
page.zoomMode(spec, zoom, 'continuous');                  // another policy, same size
zoom = next.zoomCarried(spec, zoom);                      // the same control on the page turned to
next.zoomAtStep(spec, step)                               // the reflow zoom a step means; 0 is the printed page
page.zoomIsZoomed(zoom, view, L.fitScale)                 // true once the reader has zoomed in
page.sidewaysDrag(zoom, view, L.fitScale)                 // 'pan' or 'turnPage'
```

A pinch means two different things on a muṣḥaf page. It can scale the printed page, the way it
scales a photograph, and leave the reader panning across lines that no longer fit. Or it can
ask for bigger ink at the same page width, which is reflow: fewer words to a row, the rest
moved down. Which of those it means, where it lands, when it commits and what holds the
reader's place across the relayout is one policy, and it is the engine's — a host reads the
gesture from its own recognizer and asks what it produced.

`factor` is the distance between the fingers against their distance when they went down: the
whole gesture every time, not the change since the last frame. There is no call when the
fingers lift.

**Three modes.** `stepped` is what a reader gets unless a host says otherwise: the pinch lands
on one of the page's own steps (`zoomSteps`) and the page breaks its rows again at that size,
so a reader never ends up at a zoom that breaks the page badly. `continuous` reflows to
whatever the fingers ask for, between the printed page and `reflowMaxZoom`, quantized to 0.01
so a pinch never asks for a layout that moves no word. `magnify` scales the laid-out page and
never changes a row. A zeroed control is `stepped` on the printed page, so a host that sets
nothing gets the reader's behaviour.

**Where a step commits.** Two neighbouring steps meet at their geometric mean, because a zoom
is a ratio and not a distance, and the commit is held off by 3% either way so a finger resting
on the boundary does not flicker between two layouts. The steps are at least 1.08 apart
(`zoomLevels`), and `1.03² < 1.08`, which is what keeps the two thresholds of one step clear of
each other. The commit happens mid-gesture, one step per crossing: the reflow is the loud
event, and a pinch that does nothing until release reads as broken.

**Holding the reader's place.** On every commit the engine hit-tests the point between the
fingers against the layout in hand, lays the page out at the new size, and anchors that point
back under them with `viewAnchor`. The word is found again on each commit rather than
remembered from the start of the gesture: `viewAnchor` can only promise the vertical place, so
a remembered word slides sideways out from under the fingers while the word found now is the
one they are on. The host never sees the word.

The control owns one field of the spec and leaves the reader's spacing knobs alone, so
`zoomSpec` is what a host lays out, draws and hit-tests with. `zoomPinch` and `zoomToStep` lay
the page out themselves when they commit, and the wrapper reads that layout back — a host does
not lay out again after `relaid`.

**Across a page turn.** `zoomCarried(spec, zoom)` (`qvp_zoom_carried`) is the same control on
the page the reader turned to. A step carries as a step, because every page has its own steps.
Rounding a size onto them would lose a step whenever the new page's step sits a little higher,
and a reader turning pages would walk back to the printed size. A `continuous` zoom carries as a
size, held between 1 and the new page's `reflowMaxZoom`. A `magnify` control carries unchanged.

`zoomAtStep(spec, step)` (`qvp_zoom_at_step`) is the reflow zoom one step of this page's control
means. Step 0 is the printed page.

**What a drag means.** `zoomIsZoomed(zoom, view, fitScale)` (`qvp_zoom_is_zoomed`) is true once
the reader has zoomed in by either road. One road is the view, scaled more than 2% past the
scale the page is fitted at. The other is reflow, the page laid out more than 2% above the
printed size. `fitScale` is `L.fitScale`. 0 means the view is in fitted units already, so a
`scale` of 1 is the fitted page.

`sidewaysDrag(zoom, view, fitScale)` (`qvp_sideways_drag`) turns that into a decision. A
reflowed page is the screen's own width and an unzoomed page is fitted to it, so neither has
sideways travel and the drag means `'turnPage'`. Only a magnified page answers `'pan'`. A host
reads this and does not decide for itself, so every platform answers the same gesture the
same way.

## Page view callbacks

The page views (Android, Flutter, UIKit and SwiftUI, and React Native through them) call these
at the same moments. Each view keeps its platform's gestures and timings.

| callback | when it is called |
|---|---|
| `onWordTap`, `onDecorationTap` | A single tap lands on a word or a decoration. A tap on a word is a word tap. |
| `onEmptyTap` | A single tap lands on neither. |
| `onSelectionChanged` | The selected words change: when a long press starts a selection, at each word the finger reaches, and on clearing, with an empty list. The same words again call nothing. |
| `onZoomChanged` | The reader's zoom control changes: its mode, step or size, by a pinch or by a call. A pinch calls it as it commits each step. Setting the mode calls it. A zoom carried to another page is not a change and calls nothing. |
| `onSwipe` | A released drag turns the page, by the engine's swipe rule, on a page that is not magnified. The value is the number of pages to move. |
| `onDoubleTap` | UIKit and SwiftUI: a double tap, with what it hit. The other views reset the view on a double tap and call nothing. |
| `onLongPress`, `onLongPressAt` | UIKit and SwiftUI: a long press while selection is off. |

## Where geometry is answered

Every call named `…View` answers in viewport pixels through the current layout:
`wordBoundsView`, `wordBandsView`, `hitAreasView`, `ayahMarksView`, `highlightBoxesView`,
`maskBoxesView`, `hitTestView`, `hitTestExactView`, and `L.slots`. A host drawing its own
overlay uses these and never places ink itself.

The calls without `View` answer in page units, as the print has them: `wordBands`, `hitAreas`,
`lineBands`, `ayahMarks`, `hitTest`, `hitTestExact`, `cropBounds` and `cropSvg`. They describe
the printed page, which is what a crop exports and what a reflowed page no longer looks like.
`hitAreasView` is not `hitAreas` transformed: a row's words have other neighbours than a
printed line's, so the partition is computed again.

## Styles

```js
const h = page.style(Sel.wordMark(w, 1), '#1a73e8', {transitionMs: 200});     // the 2nd diacritic only
page.styleTarget('2:255', '#0a7d32', {layer: LAYER.HIGHLIGHT});
page.hide(Sel.kind('mark'));                                          // reading view without tashkil
page.theme({ink: '#e8e4dc', diacritics: '#7fb0e8', dots: '#ff8a80', ayahMark: '#b8860b', transitionMs: 300});
page.recolorStyle(h, '#ff0000', 100); page.removeStyle(h); page.setDefaultColor('#231f20');
```

Rules live in **layers** (`LAYER.BASE 0`, `THEME 10`, `HIGHLIGHT 50`, `SELECTION 60`,
`TOP 100`, or any integer). Resolution per path: highest layer wins, then the most
specific selector, then the newest rule. Every rule carries a `transitionMs` transition; colours
fade on the engine clock. Precedence around rules: masked words are hidden above
everything; the greyed-page reveal sits below rules and above the default ink.

## Clock and display list

```js
function frame(now) {
  const moving = page.tick(now);          // advance fades and band slides
  renderer.draw(page, view, dpr);         // bands → base ink → styled ink → mask boxes
  if (moving) requestAnimationFrame(frame);
}
```

`Renderer.draw()` calls `page.buildPaths()` for you, and `buildPaths()` memoises, so a
consumer using the supplied renderer never calls it directly. Call it yourself only when
you write your own renderer on top of `colors()`/`styledPaths()`: it turns the page's op/point
arrays into the path objects those lists index, and drawing without it has nothing to
fill.

`buildPaths()` constructs `Path2D`, and so does `drawBoxes()` — `Path2D` is a DOM
interface, so **everything from `buildPaths()` down is browser-only**. In Node or in a
worker without a DOM the call fails at its first path:

```console
$ node -e 'new Path2D()'
ReferenceError: Path2D is not defined
```

Everything above drawing is pure wasm and runs anywhere: loading, `words`/`ayahs`/`lines`,
hit-testing, `layout()`, styles, `colors()` and `styledPaths()` themselves. So a server-side or
worker consumer can use the engine for everything except the final fill, and should stop
at the display list. The native bindings build paths against their own platform types
(`CGPath`, `android.graphics.Path`, `ui.Path`) and have no such restriction.

`colors()` is the full display list (a colour per path); `styledPaths()` lists only the
paths that differ from the default ink, which is what the cached-base-layer renderer
repaints. `highlightBoxesView()` and `maskBoxesView()` are viewport-px rectangles.

A renderer draws what `layoutDrawList` holds, and nothing else. With a letter layer the list
can change while the layout and the band stay the same, so key a kept list on
`layoutDrawRevision()` too. "Letters" below gives the order of calls in a frame.

## Letters

A page can take an optional letter layer, `NNN.qvl` (`docs/FORMAT.md` "QVL1",
`docs/DATA.md`). The layer names the letters of each word, the paths that draw each letter,
and the marks of each letter. Where one outline of the page joins two or more letters, the
layer holds that outline cut into pieces, one piece for each letter. The outline is a *cut
path*, and each part of it is a *piece*.

Attach a layer when the app colours, reads or taps single letters: a tajweed colour on one
letter, the letter under a finger, the ink of a range of characters. A page with no layer does
everything else on this page, and it draws, colours and hit-tests exactly as it did before
letters existed.

```js
page.attachLetters(await fetchBytes('letters/042.qvl'));  // true, or false when the engine refuses the file
page.letters(w)                // [{word, index, at, codePoint, text, nMembers, nMarks, moreAt, nMoreAt, box, hasInk, members, marks}]
page.letterMembers(w, 1)       // [{path, at, mark, markName, isBody, isCut}]: mark is the id, markName its name
page.style(Sel.letter(w, 1), '#d02020');                  // the second letter of word w
page.style(Sel.wordChars(w, 2, 4), '#d02020');            // the ink of qpc characters 2 to 4
page.styleLetters({scope: 'page', text: 'ن', mark: 'shaddah'}, '#0a7d32');
page.hitTestLetterView(viewX, viewY)
// → {word, letter, path, at, line, distance, mark, markName, isExact, isBody, wordKey} | null
```

Every wrapper uses the same names. A letter's `text` is its character, and `codePoint` is the
same as a number. A letter's `marks` are its members that are not body, in the engine's
order. The web letter gives its box as `box`, and the other wrappers as `x0`, `y0`, `x1` and
`y1`. A member and a hit give the mark as its id, `mark`, and its name, `markName`. A query's
`text` takes one character, or `''` for any letter. A wrapper that takes a code point there
also takes 0 for any letter. A string of more than one character is an error in the
wrapper's usual form.

### Attaching a layer

`qvp_attach_letters` copies the bytes and returns 0, or −1 when it refuses the layer. It
refuses these:

- A NULL page or NULL bytes.
- A file over 1 MiB (`MAX_LETTER_LAYER_BYTES`). The engine checks the size before it decodes.
- A file that does not decode, or that breaks a limit of the format (`docs/FORMAT.md`, "Limits").
- Damaged bytes: the layer's own digest differs.
- The layer of another page: the page number, `quant`, path count or word count differs.
- A layer built for other bytes of this page: the page digest differs. The page's paths or
  word runs are not the ones the layer was built for.
- A page whose words share paths (overlapping word runs).

A layer belongs to one exact page file. Of the 604 layers built from `quran-svg-elements`
v2.0.0, all attach to the pages built from v2.0.0, and 29 attach to the `data-v0.5.0` pages.
Load the layers that were built with the pages you load.

On −1 nothing changes. The page keeps the layer it had, and every pointer and count stays
valid.

A second attach replaces the first: the engine drops the old pieces and adds the new
ones at the same index. The rules stay, and they take the new layer. There is no detach. To
drop a layer, load the page again.

You can attach a layer at any time: before or after a layout, the words sidecar, styles,
highlights, a mask or a reveal. Nothing moves on the screen. A piece starts at its cut path's
colour state, so only a letter rule makes a piece look different from its path.

**The path table.** The attach adds the pieces to the path table after the page's own paths.
A page with `N` paths and a layer with `P` pieces has the paths `0` to `N + P - 1`. No page path
changes its index. No word range (`firstPath`, `nPaths`) holds a piece, so every word loop
stays on the page's own paths. `qvp_letter_members` gives the pieces.

**What an attach makes stale.** After `qvp_attach_letters` returns 0, read these again:

- `qvp_geometry`: its pointers and `n_paths`.
- `qvp_colors`: its pointer and its length.
- `n_paths` of `qvp_page_info`.
- `qvp_layout_path_groups`, when the page is reflowed.
- A draw list that you keep. `qvp_layout_draw_revision` counts up.
- Each array that you sized from `n_paths`.

The pointers that `qvp_geometry` and `qvp_colors` gave before the attach are not valid after
it. Each wrapper reads them again in its `attachLetters`. An app that uses a wrapper must not
keep its own copy of `ops`, `pts`, `table` or `nPaths` across an attach. The same is true for
the built paths (`buildPaths()` and its equivalents), the colours (`colors()`), and each array
that the app sized from `nPaths`: read them again after an attach that returns true.

### Reading letters

`qvp_letter_count` gives the letters of a word. `qvp_letter_info` gives one letter, by its
index in the word:

- `at`: the letter's offset. An offset is a code-point offset in the word's `qpc` text.
- `text`: the letter's character, as a code point.
- `more_at`: the first other offset that the letter's body draws, such as a tatweel that the
  body stretches into (2:97:5). `QVP_NONE` when there is none. `n_more_at` counts these
  offsets. In the Hafs data a letter has at most one. `qvp_letter_at_offset` finds the letter
  from any of them.
- `n_members` and `n_marks`: the letter's paths, and how many of them are not body. Dots
  count as marks here.
- The box, in page units: the union of the members' boxes. A piece can reach past the box of
  its word.
- `has_ink` 0: no member has an outline, because the artwork draws it off the page.

`qvp_letter_members` gives the paths of a letter in the engine's order: the body members
first, then the marks in text order. Text order is by offset, then by the layer's order, and a
mark with no offset comes last. So the nth mark in this list is the one that
`QVP_SELECTOR_LETTER_MARK` n takes.

Each member has its path (a piece has `is_cut` 1), its offset (`QVP_NONE` when it has none),
its mark id, and `is_body`. A body and its dots carry the letter's offset. A piece has the
mark of its cut path, 0.

Some marks belong to a word and to no letter of it, such as a waqf sign. `qvp_path_letter`
gives such a *word-level mark* the letter `QVP_NONE` and its own offset. For every other path
it gives the letter and the offset. It returns 0 for a cut path (its pieces have the letter
role), for a path with no letter role, such as a decoration, and for a path past the table.

`qvp_letter_at_offset` gives the letter that draws the character at an offset, as its own
offset or a `more_at`, or that holds a mark at it. It returns 0 for an offset no letter has,
for the offset of a word-level mark, and for `QVP_NONE`.

**Offsets and the words sidecar.** When the words sidecar gives the word's `qpc` text, an
offset at or past its length counts as no offset, `QVP_NONE`. The engine checks again when the
sidecar comes after the layer. Without the sidecar, the engine uses each offset as the layer
stores it. A letter keeps its index either way, so `QVP_SELECTOR_LETTER` still takes it.

**No layer.** With no layer, each letter call returns 0 and writes nothing. The same is true
for a word or a letter that does not exist. A letter rule still gets a handle, and it selects
nothing until a layer is attached.

### Addressing letters

The canonical address of a letter's ink is a word and a `qpc` character offset. Four
selectors and one query address letters:

| address | `a`, `b`, `c` | what it takes |
|---|---|---|
| `QVP_SELECTOR_LETTER` (16) | word, letter, part | A part of one letter. `QVP_LETTER_PART_ALL` takes every member. `QVP_LETTER_PART_BODY_AND_DOTS` takes each member at the letter's own offset: the body, its dots, and a sign that is part of the code point, such as a hamzah or a `hamzat_al_wasl` sign. These are the paths of `WORD_CHARS` over that one offset. `QVP_LETTER_PART_MARKS` takes the other members, a mark with no offset included. |
| `QVP_SELECTOR_LETTER_MARK` (17) | word, letter, n | The nth mark of the letter, in text order. Dots count, and a body never does. A mark at the letter's own offset counts too. |
| `QVP_SELECTOR_LETTER_MARK_NAMED` (18) | word, letter, mark id | Each member whose path has that mark, a body that the page stores as a mark included, such as `omitted_alif` (12). Mark id 0, or an id above 255, takes nothing. An id with no name (37 to 254) counts as 255, `unknown`, as in `QVP_SELECTOR_MARK`. |
| `QVP_SELECTOR_WORD_CHARS` (19) | word, first, last | Every path that draws one of the `qpc` characters from `first` to `last`, both included. |
| `qvp_style_add_letters` | a `QvpLetterQuery` | The letters of a scope that are one character, carry one mark, or both, and the query's part of each. |

`WORD_CHARS` in detail:

- A member is taken when its offset is in the range. A body is also taken when one of its
  letter's `more_at` offsets is in the range. A word-level mark is taken by its own offset.
- A character that no path draws takes nothing. A mark with no offset is never taken.
- `first` above `last` is a bad selector: `qvp_style_add` returns 0. An offset above 0xFFFE
  counts as 0xFFFE.
- With the words sidecar, an offset at or past the end of the text takes nothing, because no
  member has one. Without the sidecar, the stored offsets decide.

`qvp_style_add` also returns 0 for `QVP_SELECTOR_LETTER` with a part above 2. A word or a
letter past the page selects nothing, as `QVP_SELECTOR_WORD` does.

A selector takes a cut path only when it takes each piece of the path. So a rule over every
letter of a joined outline draws the outline whole, with no seam. In the order of rules, the
four letter selectors are as specific as `QVP_SELECTOR_WORD_MARK`, and a query rule is as
specific as `QVP_SELECTOR_WORD_BODY`.

**The letter query.** `QvpLetterQuery` has a scope, a text, a mark and a part:

- `scope`: a target. It resolves to words when the rule is added.
- `text`: a code point, or 0 for any letter.
- `mark`: a mark id that one member of the letter carries, or 0 for any. An id with no name
  counts as 255, `unknown`.
- `part`: `QVP_LETTER_PART_*`, what of each letter a rule takes.

`qvp_find_letters` returns the letters as (word, letter) pairs, in word order and then letter
order. Its text and mark filter, and its part does not.

`qvp_style_add_letters` adds one rule
for the letters the query finds, and returns one handle. The engine matches the text, mark and
part against the layer each time it applies the rules. So a query rule added with no layer
takes the layer when it comes, and it takes a second layer too. Both calls return 0 for a NULL
query, a part above 2, or a text that is not a Unicode scalar value.

### What is drawn

With a layer and no letter rule, the draw list is the list of the page with no layer: each
cut path draws whole, as word ink. A cut path draws as its pieces only while its pieces differ
from it in colour, now or as the target of a running transition. Then the draw list holds the
pieces in the place of the path, under its placement, and leaves out the path. When the
pieces agree again and their transitions end, the path draws whole again.

`qvp_styled_paths` leaves out what the draw list does not hold now: a cut path drawn as its
pieces, and a piece whose path draws whole. `qvp_crop_svg` writes the pieces of a cut path
that draws as its pieces, never both. `qvp_colors` covers every path and every piece, drawn or
not. A cut path whose pieces all resolve to one colour has that colour.

**Seams.** Two pieces filled one by one leave a faint light line along the cut between them.
So a renderer fills the pieces of one outline that have one colour in one call. Bit 2 of the
top byte of a geometry row's `flags` (`page.pathContinues(i)`) marks a piece cut from the same
outline as the path before it. The wrappers' renderers and `crop_svg` do this. A host that
draws the list itself does the same: add each such path to the path of its colour, and fill
when the outline or the placement changes. Where two colours meet, the faint line stays.

A host draws a page only through the draw list. It never decides itself which of a cut path
and its pieces to draw.

**The draw revision.** `qvp_layout_draw_revision` counts up, and wraps, when the draw list
can change while the layout and the band stay the same: a layer is attached, or a cut path
starts or stops drawing its pieces. It never stays the same when the drawn set changes.

It can
count up with no visible change, for example on a second attach of the same layer or a swap
outside the band. Colours that move leave it alone. On a page with no layer it stays 0. Key a
draw list that you keep on the revision, the layout and the band.

**Tick first.** After you change the rules or the state (a style, a theme, a highlight, a
mask, a reveal), call `qvp_tick` with the time now before any call that reads colours, styled
paths, the draw revision or the draw list. Those calls apply a pending change at the time of
the last tick. If one of them comes first, a transition starts at that earlier time, and it
can be over before the next tick shows it. This is how `qvp_colors` always worked.

**Each frame.** Call these in this order:

1. `qvp_tick`.
2. `qvp_colors` or `qvp_styled_paths`.
3. `qvp_layout_draw_revision`.
4. `qvp_layout_draw_list`, when the revision, the layout or the band is different from the
   list that you keep.

On a page with a layer, the draw list and the revision apply the rule changes that are
pending, as `qvp_colors` does. So the swap in their answers holds each change made before the
call. On a page with no layer, they do not touch the rules, because the list does not depend
on them, and a host needs no new call per frame.

### The letter under a point

`qvp_hit_test_letter` takes a point in page units, and `qvp_hit_test_letter_view` a point in
viewport px through the current layout, printed or reflowed. Both prefer ink.

- **On ink.** A point on the ink of a word path gives an exact hit (`is_exact` 1) on that
  path, in that path's word, at distance 0. Ink that the page stores as a mark wins over body
  ink, and of two paths of the same ink, the one drawn last wins, in any word. The engine
  tests the pieces of a cut path, never the cut path, whether it draws whole or as its pieces.
  A point that the cut path holds and no piece holds (a seam between two pieces) is an exact
  hit on the nearest piece.
- **In a counter.** A counter is the hole in the body of a letter, such as a waw or a meem.
  A point in a counter, on no ink, gives a near hit (`is_exact` 0) on that letter, in its
  word, at distance 0. The counter decides the word, also where the box of another word
  reaches over it.
- **Anywhere else.** The word is the one `qvp_hit_test` finds with the same options. The hit
  is near, on the letter of that word with the nearest box. When several boxes hold the
  point, the letter whose body ink is nearest wins. `path` is the letter's first body member.

The options act only off ink and out of a counter. There, `max_distance`, `gap_bias` and
`prefer_exact` choose the word, as in `qvp_hit_test`. `max_distance` limits the distance to the
word, not to the letter. `distance` is the distance to the letter's box in page units, 0 inside
the box.

A tap between words gives the nearest letter of the chosen word, which can be far. A
host that wants only close letters checks `is_exact` or filters on `distance`.

The word of a letter hit can differ from the word of `qvp_hit_test` at the same point. On ink
it is the ink's word. The gap-aware word hit test can pick a neighbouring word on ink, for
example under reflow, or with `prefer_exact` 0, where it goes by the word boxes and the gaps
alone.

In a counter it is the counter's word. Everywhere else the two agree.

The hit returns 0 with no layer. Off ink and out of a counter it also returns 0 when
`qvp_hit_test` finds no word within `max_distance`, finds a decoration, or finds a word with no
letter that has a box.

`letter` is `QVP_NONE` for a word-level mark. `at` is the offset of the path hit, or of the
letter, `QVP_NONE` when none. `mark` is the mark id of the path that the point hit. Body ink
has 0, but a body that the page stores as a mark, such as `omitted_alif` (12), has that id.

`is_body` is 1 when the path is a body member of its letter. It is 0 for a mark member, a
word-level mark and a near hit. So a host tells the letter itself from a mark on it by
`is_body`, not by `mark`.

### Limits and threads

The engine refuses a file over 1 MiB before it decodes it. The largest of the 604 layers built
from `quran-svg-elements` v2.0.0 is 17,057 bytes. The format limits the commands, operations
and pieces of a layer (`docs/FORMAT.md`, "Limits"), so the work and memory of an attach are
bounded.

Use a page from one thread at a time, const calls included. On a page with a layer, the draw
list and the draw revision apply pending rule changes, so they write to the page although they
take a `const QvpPage*`.

A host that runs queries on another thread must not let them overlap
a frame on the same page. Different pages can be on different threads.

### Example in C

```c
QvpPage* page = qvp_page_load(page_bytes, page_len);
qvp_attach_words(page, words_json, words_len);           /* optional: checks the offsets */
if (qvp_attach_letters(page, qvl_bytes, qvl_len) != 0) {
  /* refused: the page draws and hit-tests as before, with no letters */
}
QvpGeometry g; qvp_geometry(page, &g);                   /* read again: the pieces are in it */

/* colour the second letter of word 5, body and dots, over 200 ms */
QvpSelector sel = { QVP_SELECTOR_LETTER, 5, 1, QVP_LETTER_PART_BODY_AND_DOTS };
uint32_t h = qvp_style_add(page, QVP_LAYER_HIGHLIGHT, &sel, 0xd02020ff, 200);

/* each frame */
uint8_t moving = qvp_tick(page, now_ms);
const uint32_t* colors = qvp_colors(page);
uint32_t rev = qvp_layout_draw_revision(page);
if (rev != kept_rev || layout_changed || band_changed) {
  kept_n = qvp_layout_draw_list(page, band_top, band_bottom, kept, kept_cap /* pairs */);
  kept_rev = rev;
}
/* draw kept[i] = {path, placement} with colors[path] and g's outlines */

/* a tap, in viewport px */
QvpHitOptions opt = { .struct_size = sizeof opt, .max_distance = 6.0f, .gap_bias = -1.0f, .prefer_exact = 1 };
QvpLetterHit hit;
if (qvp_hit_test_letter_view(page, tap_x, tap_y, &opt, &hit) && hit.is_exact) {
  /* hit.word, hit.letter (QVP_NONE for a word-level mark), hit.is_body */
}
qvp_style_remove(page, h);
```

## Highlights

```js
const h = page.highlight('2:255', {mode: 'both', ink: '#0a7d32', band: '#0a7d3224',
                                   height: 'lineSpacing', padX: 1.2, radius: 1.5, seam: 0.25, transitionMs: 250});
page.moveHighlight(h, '2:256');      // the band slides to the new words, ink cross-fades
page.restyleHighlight(h, {...});   // recolour in place
page.removeHighlight(h);               // fades out, then disappears
```

`mode` is `ink`, `band` or `both`. A band is **one path per highlight** covering every
printed line the words occupy. Height is the line spacing or the words' ink. A line-spacing
band fills its line's laid-out slot, so the bands of neighbouring lines meet at any line
spacing, and a `seam` overlap hides the hairline between them. A six-line ayah fills as one
shape. Use one handle
and `moveHighlight` for word-by-word following.

## Selection

`select(anchor, focus)` snaps to whole words; `selection()`, `selectionText(form, withCitation)`.
`selectionBand(style)` gives the page a band that follows the selection: the engine draws it
when words are selected, moves it with them and removes it when the selection is cleared, by
whatever call. `selectionBand(null)` turns it off. Use `LAYER.SELECTION` for its layer; see
`web/example/app.js` for drag-to-select. The views of Android, iOS and Flutter set their own
band, with their `selectionBand` colour, when the reader first selects on a page.

## Memorisation

```js
page.mask('2:255', 'hide' | 'block' | 'blur'); page.unmaskNext(1); page.maskBack(1);
page.unmaskWord(i); page.unmaskAll(); page.maskAll(); page.removeMask(); page.maskHidden()
const steps = page.revealStart({lit: 2, byAyah: false, grey: '#c9c4b8', ink: '#231f20', ayahMarks: true, transitionMs: 150});
page.revealGoto(at); page.revealStop();
```

`hide` keeps the page's shape (ink alpha 0). `block`/`blur` keep the ink and hand the
host `maskBoxesView()` to draw over. The boxes of one printed line have the same top and
bottom, those of the tallest ink of the line's words, so a box does not show how tall its
word is. `qvp_mask_transition(transition_ms)` (`page.maskTransition(transitionMs)`; in React Native the `transitionMs` of the
`mask` prop) fades
`hide` words in and out on the engine clock instead of switching at once — the ink keeps
its colour and only its alpha moves; `removeMask()` resets it like the other mask options.
The greyed-page reveal lights a window of `lit` steps
ending at `at`; a medallion lights with the ayah it closes.

## Recitation

`reciteMap(s, a, nSegments)` returns the words to pair with `nSegments` timings, or
`null` when the counts disagree — then follow the ayah whole rather than drift.
Drive the highlight with `moveHighlight(h, T.word(i))`.

## Crop and export

`cropBounds(target, {pad, keepAyahMarks})`; `cropSvg(target, {pad, keepAyahMarks, background})`
returns a standalone SVG string with the current colours (masks, themes and highlights'
ink applied). The medallion is kept only when the whole ayah is inside the crop.

## Dress (another mushaf's ornaments and labels)

A page carries the King Fahd Complex's own medallions, surah bands and page furniture.
`dress` puts other ornaments on it: an ayah medallion, a surah band, a page border and a margin
frame from another printed mushaf, or a medallion from a font. It also puts the labels of a
printed page around the text: the surah's name and number, the juz, the page number and the
margin marks. A margin frame is the ornament around the words of a margin mark.
The page then gives a display list to paint behind the ink.

The set must match the engine. Engine 0.13.0 and newer read `ornaments.qvo` of `data-v0.9.0`, and
engine 0.12.0 and older read the one of `data-v0.8.0`. With the other file, the load fails, so
update both together (`docs/DATA.md`, "Which engine reads which set").

```js
const set = engine.loadOrnaments(await fetchBytes('ornaments.qvo'));
page.layout(spec);
page.dress(set, { style: 'qalun-kfgqpc-1441' });                          // its medallion, band and border, and its margin frame
page.dress(set, { style: 'qalun-kfgqpc-1441', labels: ['surah_name', 'juz', 'page_number'] });
page.dress(set, { style: 'qalun-kfgqpc-1441', ayahMark: 'font-003-regular' });   // a kind key overrides the style
page.dress(set, { labels: true, dark: true });                       // every label, no ornament, on a dark page
page.dress(set, { labels: ['margin_mark'], marginFrame: 'warsh-kfgqpc-1440' });  // the margin marks alone, in their ornament
page.dressInfo();        // {ayahMark, surahHeader, pageFrame, marginFrame, lettering, ayahMarks, surahHeaders, frameRepeats, labels, draws, revision, viewBox}
page.dressDrawList();    // [{path, transform, color, kind, evenOdd, stroke, strokeWidth, mitre, gradient, part, placement}]
page.dressLabels();      // [{label, number, side, isDrawn, x0, y0, x1, y1, ink, baseline}]
page.undress();
```

| key | what it takes | default |
|---|---|---|
| `style` | a mushaf of the set: its medallion, band, border and margin frame together | none |
| `ayahMark`, `surahHeader`, `pageFrame`, `marginFrame` | an ornament of that kind, its index or its style name. It overrides `style` for that kind | the style's |
| `labels` | `true` for every label, or a list of `surah_name`, `surah_number`, `juz`, `page_number`, `margin_mark` | none |
| `lettering` | what the labels are drawn in: an ornament of that kind, its index or its style name | the one printed with the border, or the first of the set |
| `gap` | the air beside the text, between it and the border, in page units | 12 |
| `gapY` | the same above and below the text. 0 takes the mushaf's own, and a negative value is no air. The mushaf's own is 1 on a page that states its blank, and `gap` on a page released before 1.0 | 0 |
| `bandGap` | how far a surah band stays inside the text column on each side, in page units | 0 |
| `ayahMarkScale` | the medallion's size against the printed ring | the design's own: 1.5 for a scanned mushaf, 1 for a font |
| `pageFrameScale` | the border's size against its printed proportion | the printed proportion, but no more than a narrow screen has room for |
| `labelScale` | the size of the labels outside a border, and of the margin frame, against the print's | 1 |
| `atBinding` | `true` when the page is one of an open mushaf: it stands at the binding, on the left of an odd page and on the right of an even one, with the room for the margin marks on the outer side of every page | `false`: in the middle of its room |
| `lineArt` | `true` for every kind, or a list of `ayah_mark`, `surah_header`, `page_frame`, `margin_frame` | none |
| `dark` | `true` when the page is dark | `false` |
| `colors` | `[[ornament, part, colour]]`, used as they are | the design's own |

`set.list` is every ornament of the set: `{index, kind, lineage, style, riwayah, hasPlaques,
licence, parts}`. `set.styles()` groups them by mushaf, with the ornament of each kind. A
lettering belongs to no style, because several mushafs share one: `set.ofKind('lettering')`
lists them. `parts` is the design's printed palette, and `colors` repaints any part of it.
The slot of a design is the transparent window it leaves for the number, the name or the
text. The paper of a scanned design, its pure white `c1`, is left open too, so the host's
page shows through. Repaint `c1` to put a paper colour back. The engine groups them, so every platform lists the same styles.

**A border is part of the page.** The padding of a layout runs from the edge of the viewport
to the edge of the artwork. `contentW`, `contentH` and the fit hold the text, the border and
the labels, so a dressed page fits, fills, scrolls and zooms like a bare one, and a host needs
no other call for it. `dress` and `undress` lay the page out again from its own spec. The web
wrapper reads that layout into `page.currentLayout`. The border goes around the text column.
The print sets that column left of the middle of the sheet, by 3.4 page units on a right page
and by 1.4 on a left one. A page with a border stands in the middle.

**The border hugs the writing of the mushaf, not of the page.** Above and below, it stands `gapY`
from the highest and the lowest ink that any page of the mushaf draws, pages 1 and 2 apart. The
page file states these two blanks (`blank_top` and `blank_bottom` in `docs/FORMAT.md`). So the
border has one size and one place on every page, and no mark touches it. A page file that states
neither was released before 1.0: its border takes the air beside the text above and below it too,
as the engine of 0.15.0 placed it.

**The ornament never stretches.** Each side of a border is a whole number of repeats of the
pattern between two corners. The two directions take one scale, and the second half of a side
mirrors the first. For each page the engine looks for the counts that keep the pattern close
to its printed size and the air around the text even. What the counts leave over stays blank
around the border.

- A printed page keeps its proportions, and the border goes around it.
- With `fillHeight`, the border fills the padded viewport and the lines open up inside it. A
  viewport that is too wide for that, such as a phone on its side, shows the printed page whole
  through `fitScale`. So does a viewport that only a border more than a quarter bigger would
  fill.
- Under reflow, the border and the labels keep the size they have on the printed page. The
  rows keep their width, and the border grows down by whole repeats. A band holds its title:
  the engine caps the title's growth, as `bannerZoom` does.
- With `pageFrameScale` 0, a side of the border takes at most 7.5 % of the content width up to
  430 px. The limit fades out from there to 700 px.

**Each label is on or off by itself**, with a border and without one. A border with plaques
(`hasPlaques`) holds the surah, the juz and the page number inside itself. Around every other
page they stand outside, and the layout makes room for them.

- The running head names the surah that most lines of the page belong to, and the juz of most
  lines. A page on which two or more surahs start names each of them. A lettering whose mushaf
  names hizbs gives the hizb in place of the juz (`label` is then `hizb`).
- In the plaques of a border, the two names have one size, never under three quarters of the
  size of a name of ordinary length there. As in print, no number follows a surah's name, and the
  plaque of a long name is made wider: a plaque that stretches takes room from the other one, and
  a plaque of fixed pieces takes a longer piece. Where that is not enough, a page on which three
  surahs or more begin names the first and the last, and then the first alone. A juz whose name
  still has no room is left out. A name left out is still listed, with `isDrawn` false and an
  empty place, so an app can show its own text.
- The margin marks stand in the outer margin: the right side of an odd page and the left side
  of an even one. They name the juz, the hizb and its quarters, the sajdahs and the saktahs.
  They are the marks that the lettering's mushaf prints, or all of these in a set without a
  lettering.
- A margin mark stands in the `marginFrame`. Its words set its height: the straight lines between
  its two ends get longer, and no ornament changes its shape. Without a `marginFrame`, the words
  stand in the plain medallion of the lettering. A `marginFrame` shows with `margin_mark`, and
  alone it asks for nothing.
- The marks take the same room on every page, so the text keeps one size. A page without a mark
  stands in the middle. A page with one does too when the viewport is wide enough. On a phone
  it moves aside by half of the mark's room.
- Pages 1 and 2 show no labels, and their border shows no plaques, as in the prints. The room
  for the labels stays, so the text does not jump when the reader turns the page.

`page.dressLabels()` lists the labels from the top down, in viewport px. `x0, y0, x1, y1` is
the free place a label stands in, `side` is the side of it the label is set at, and `ink` is
the box of its words. The free place of a margin mark is inside its frame, or its plain
medallion. `isDrawn` is false when the set has no drawing for a label. A host can then write that
label in a font of its own. Write nothing for a label whose place is empty: it is a name that a plaque has no room
for.

**Every ornament is placed from a measurement**, never a fixed offset: the medallion from
the printed ring's centre and radius, with the design's slot centre on the ring centre, the
band from the surah title's box across the text column, and the border and the labels from the
laid-out text. The same rules apply on every page.

**A dress the engine cannot place is refused.** `dress` returns null, and the page is left
undressed, when:

- an index is out of range;
- an ornament is of another kind than its key (a band given as `ayahMark`);
- a band has no slot, so there is no window to put the title in;
- a border or a margin frame has no pieces;
- the spec asks for nothing: no label, and no ornament but a margin frame.

**Paint the display list behind the page ink.** The engine hides only the printed ring and
the native band. The numeral inside the ring is the print's own ink and stays on top. For each
draw, a host does these steps:

1. Apply the transform of the layout placement that `placement` names, as it does for the ink.
   A medallion then follows its word onto its row under reflow, and a band follows its title.
   `placement` is null for the border, the labels and their frames: they take the layout's scale
   and offset alone.
2. Apply the draw's own `transform`, from the units of its path into page units.
3. Fill the path, with the even-odd rule when `evenOdd` is true, or stroke it when `stroke` is
   true. `strokeWidth` is in the units of the path. A stroke has round caps, and mitred joins
   up to 8 times its width when `mitre` is true, round joins otherwise.
4. Paint with `color`, or with `gradient` when the draw has one. A linear gradient runs from
   (0, 0) to (1, 0) in the units of the path, and a radial one from (0, 0) out to the unit
   circle. The end colours extend past both ends.

`CanvasRenderer` and the page views of the other packages do all of this. A host that keeps
the layer as an image keys it on the page and on `dressInfo().revision`. The revision counts up
on a new dress, on a layout that differs from the one before it, and on a new page ink. Each
page counts its own, and a new page can take the address of a freed one, so drop the image with
its page. In C, `qvp_dress_outline` gives the path of a draw by its number. A number names one
outline for as long as the set is loaded, so a host builds each native path once and shares it
between the pages that wear the set.

**Line art, dark pages and colours.** `lineArt` draws a kind as its pen lines alone, in the
page's ink. A font marker has no pen lines, so its fills are drawn as outlines. `dark` keeps
the hue of every colour of a design and changes its lightness: the pen lines turn light, the
pale tints turn dark, and the strong colours take a middle lightness. `colors` are used as
they are, on a light page and on a dark one. A lettering has two parts: 0 is the labels, in
the page's ink, and 1 is the plain medallion of a margin mark, in a tint of the colour the
border is mostly painted in.

### The two opening pages

Pages 1 and 2 print one short surah in a decorated frame of their own. When the reader wears a
page frame, these two pages follow it in one of two ways. The frame stands where the border of
page 3 stands, the hit tests, highlights, selection, ayah bands, tajweed colours, letters and ink
animation follow the words, and without a page frame the pages stay as printed.

**The decorated frame.** Each style can have a file of its own, `opening-<style>.qvo`. Add it to
the set before the set is worn, and the style's page frame brings it:

```js
const set = engine.loadOrnaments(await fetchBytes('ornaments.qvo'));
set.add(await fetchBytes('opening-hafs-kfgqpc-1441.qvo'));
page.dress(set, { style: 'hafs-kfgqpc-1441' });   // pages 1 and 2 wear the decorated frame
```

The file is large: 2.6 MB to 8.9 MB, 1.5 MB to 4.4 MB gzipped (the 1405 style 1.5 MB, the
'Adi style 2.0 MB, Kabir 2.9 MB, Mumtaza 3.0 MB). Load it only when the reader wants that style,
and only for an app that shows pages 1 and 2. A surah band is not drawn on these pages, the surah
name stands in the drawing's own place for it, and the ayah markers are the style's. Page 2 has a
drawing of its own; it is not page 1 mirrored. The drawing is as wide as the border of page 3, to
the same outer line, and keeps its shape, so a spine band that runs off the printed sheet ends
where the drawing ends. The style `hafs-kfgqpc-1405` has two drawings, the plain one and
the coloured one of the 1984 print (`opening-hafs-kfgqpc-1405-coloured.qvo`): add one of
them.

Where the page files are those of the print the drawing was traced from, the words and the surah
name stand where that print has them. With another mushaf's pages they are fitted into the
drawing's windows. The windows are made for Hafs text.

**Without the file**, or for a style that has none, the surah name's band and the text stand as
one block in the middle of the ordinary page frame, the two pages at one scale.

**Zoom.** Magnifying (`magnify`) magnifies the drawing. Once the text is laid out again under zoom,
pages 1 and 2 leave the decorated frame for the ordinary one, and the words grow by the step from
the size the reader saw. They are never set smaller than on a page at zoom 1, so in the frame of
another mushaf the first step can grow them more.

**The ornaments are not part of the pages.** The data release carries an `ornaments.qvo`
of the assets whose licence is confirmed (`docs/DATA.md`). A fuller set is built from a
`quran-ws/quran-assets` checkout by `qvp-convert ornaments`. Each ornament carries its own
`licence` (`{id, status, redistributable, attribution}`) and the engine reports it so a host
can say so on screen. Read it before you publish a dressed page. The terms of the mushaf
ornaments do not allow printing inside Saudi Arabia, and `redistributable` does not say so.

## Tajweed (a printed mushaf's colours)

A tajweed scheme colours the letters of a page as one printed tajweed mushaf does: Dar
al-Maʿrifa, Lafz-e-Noor or Quran.com, for example. `quran-ws/quran-tajweed` publishes one
file for each scheme in the npm package `@quran.ws/tajweed-schemes`, as
`draws/<scheme>.qtd` (QTD1, `docs/FORMAT.md`). The same files are on the CDN, with a
manifest that names each scheme: `https://cdn.quran.ws/tajweed/<version>/<mushaf>/<scheme>.qtd`
(from schemes 0.6.0; `tajweed/<version>/<scheme>.qtd` is the `hafs-kfgqpc-1441` file), and
`https://cdn.quran.ws/tajweed/latest.json` names the current version (`docs/CDN.md`). Each release of that
package carries the fixes of its rules and schemes. A file says which characters of which
word of an ayah take which class of the scheme. It holds no Quranic text.

| Scheme | Short name | The print |
| --- | --- | --- |
| `dar-al-maarifa` | Dar al-Maʿrifa | Dar al-Maʿrifa, Damascus: the default in the examples |
| `dar-al-maarifa-tahfeez` | Dar al-Maʿrifa: Tajweed and Memorisation | its memorisation edition, which also colours the heavy letters |
| `lafz-e-noor` | Lafz-e-Noor, 13 lines | a 13-line Indo-Pak print |
| `tajweed-quran-16-line` | 16 Line Tajweed Quran | a 16-line Indo-Pak print |
| `qurancom` | Quran.com | the tajweed classes of Quran.com |

Before schemes 0.3, `lafz-e-noor` was `indo-pak` and `tajweed-quran-16-line` was
`indo-pak-16-line`. Show `header.shortName` in a list or on a button, and `header.name` as the
title. Every class on each print's legend is coloured: `header.missing` is empty in 0.3.

`classes` and `legend` are what the engine reads from the file, the same on every platform:
`color` is 0xRRGGBBAA. `header` and `headerJson` keep the file's own header, with its colour
strings.

The scheme is optional. An app that does not colour tajweed loads no file, and an app that
offers one scheme ships one file of 140 to 340 KiB. The colours take single letters, so the
page needs its letter layer ("Letters" above). With no layer, the rules select nothing
until one is attached.

```js
const tajweed = engine.loadTajweed(await fetchBytes('https://cdn.quran.ws/tajweed/v0.3.0/dar-al-maarifa.qtd'));
tajweed.name.ar                 // the mushaf's name
tajweed.shortName.en            // its short name, for a button or a list (schemes 0.3 and later)
tajweed.classes                 // [{index, id, label: {ar, en}, color, priority}]
tajweed.legend                  // [{label, color, classes}]: the printed legend
page.attachLetters(await fetchBytes('letters/042.qvl'));
const all = page.styleTajweed(tajweed);                     // every class in its own colour
page.removeStyle(all);
const one = page.styleTajweed(tajweed, {classIndex: 3});    // one class: a legend that turns classes on and off
page.styleTajweed(tajweed, {classIndex: 3, color: '#7fd1ff'});   // the same class in a dark theme's colour
const hit = page.hitTestLetterView(x, y);
if (hit) page.tajweedClassAt(tajweed, hit.word, hit.at);    // the class of the letter under a finger, or null
```

- `styleTajweed` adds the rules on `LAYER.THEME` by default, under one handle.
  `removeStyle(handle)` takes them back. `recolorStyle(handle, colour)` gives them one
  colour.
- A record covers whole letters with their marks, or marks alone. Marks alone, such as the
  dagger alif of ذَٰلِكَ, leave the letter that carries them in its own colour. A mark
  that the page draws in one outline with its letter cannot be coloured alone, and keeps
  the ink.
- Waqf and sajdah signs keep the ink, as the printed mushafs do.
- A word finds its colours by its surah, ayah and word number. The file counts the words
  of the KFGQPC text that `quran-svg-elements` draws, and its header names that text by
  its digest. Use it with the pages of this repository.
- Free a scheme with `tajweed.free()`. One scheme serves every page.
- In the «الله» ligature, the letter layer does not yet give the two tall strokes to their
  lāms, so a scheme that colours the lām of Allah (`dar-al-maarifa-tahfeez`,
  `tajweed-quran-16-line`) colours its lower part and marks only
  ([quran-svg-elements#49](https://github.com/quran-ws/quran-svg-elements/issues/49)).

## Atlas (cross-page)

`atlas.pageOf(s,a)`, `pageRange(page)`, `surah(n)`, `surahs()`, `pageOfSurah(n)`,
`juz(n)/hizb(n)/rubuAlHizb(n)` → `{surah, ayah, page}`, `juzOf(s,a)`, `divisionOf(division, s, a)`,
`pagesOfJuz(n)`, `searchSurahs('cow' | 'البقرة' | '2')`.

## Passages

A passage is a range of complete ayahs shown away from its page: a card, a tooltip, a list
row. Each word keeps its outline and goes with its signs: a medallion and a sajdah sign with
the word that closes their ayah, a division mark with the word that it opens, and a sajdah line
with the words under it. The words move onto rows of the width the app asks for; the rows are
balanced, and the gaps stretch only when a row is justified. Bound in QvpKit, in `qvp.js`, in the
Android SDK and in the Flutter plugin; React Native shows one as `<QvpPassageView />`, laid out and
drawn natively (`docs/API-PARITY.md`). Without Wasm, `@quran.ws/engine/lite/passage` is the
JavaScript port.

```swift
let passage = try QvpPassage(pages: [page], surah: 2, from: 255)   // the pages can close after this
let layout = passage.layout(QvpPassageSpec(width: 366, scale: 22 / passage.lineSpacing,
                                           maxRows: 2, keepAyahMark: true, ellipsisWidth: 12))
for draw in layout!.draws {   // draw page draw.page's path draw.path under placements[draw.placement]
}
// the last layout's draws as the page styles them: the letters it colours, in their colours
try layout!.draw(in: ctx, pages: [42: page], draws: passage.styledDrawList(pages: [page]), pageColors: true)
let basmalah = try QvpPassage(basmalahOf: 2, pages: [page])          // a surah's basmalah, sized like an ayah
let bare = passage.layout(QvpPassageSpec(width: 366, scale: 22 / passage.lineSpacing, omitAyahMarks: true))
let mark = try QvpPassage(ayahMarkOf: 255, surah: 2, pages: [page])  // 2:255's medallion alone
mark.layout(QvpPassageSpec(scale: bare!.scale))                      // the size it has after the words
passage.dress(ornaments, DressSpec(style: "font-003-regular"))       // the reader's medallion, as on the page
let dressed = passage.layout(spec)!                                  // lay out again: it makes room for the design
try dressed.draw(in: ctx, pages: [42: page])                           // the designs behind the ink
```

```js
const passage = engine.loadPassage([page], 2, 255)       // the pages can be freed after this
const layout = passage.layout({ width: 366, scale: 22 / passage.lineSpacing, maxRows: 2, keepAyahMark: true, ellipsisWidth: 12 })
CanvasRenderer.drawPassage(ctx, layout, { 42: page }, { dpr })   // every draw under its placement
// the letters the page colours, in their colours
CanvasRenderer.drawPassage(ctx, layout, { 42: page }, { dpr, draws: passage.styledDrawList([page]), ink: 'page' })
const basmalah = engine.loadBasmalah([page], 2)
const mark = engine.loadAyahMark([page], 2, 255)   // with passage.layout({ ..., omitAyahMarks: true })
passage.dress(ornaments, { ayahMark: 'font-003-regular', lineArt: ['ayah_mark'] })   // the page's spec works
CanvasRenderer.drawPassage(ctx, passage.layout(spec), { 42: page }, { dpr })   // layout.ornaments go behind the ink
```

- `width` ≤ 0 puts the passage on one row, as wide as it is.
- `align` places each row: `right` (the default), `center`, or `justified`. A justified row
  but the last opens its word gaps, in equal shares, until it reaches both edges, by at most
  `maxStretch` times the passage's usual air between two words (2 by default; negative lifts
  the cap). Two words the print draws as one piece of calligraphy keep their distance. What a
  row has left over is split between its two sides, so the last row, the cut row with its
  ellipsis, a one-word row and a capped row are centred.
- `scale` is layout points per page unit. It shrinks only when one word and its signs are wider
  than the rows, or when a cut row has no room for one word, the ellipsis and the medallion. To
  size a passage by its printed line, divide by `passage.lineSpacing`: pages 1 and 2 print
  smaller lines than the rest.
- A passage draws every word at the size of its first word. When a passage runs from page 2
  into page 3, the words of page 3 are resized to the size of page 2, and `lineSpacing` is the
  line spacing of page 2 however many ayahs follow.
- `maxRows` cuts the passage: the rows fill in turn, and the last one ends after a whole word
  with room for the host's ellipsis (`ellipsisWidth`, returned as `layout.ellipsis`). With
  `keepAyahMark`, the medallion of the last ayah follows the ellipsis.
- A point of a path draws at `scale · (kx · x + dx), scale · (ky · y + dy)`. Only a sajdah line
  is stretched (`kx ≠ ky`). A resized word has `kx = ky ≠ 1`. Pick each path's ink from its
  page's `pathKind`.
- A missing or incomplete ayah, a repeated page or more than 4,096 words fail the load.
- A surah's basmalah loads from the page that prints it (`qvp_passage_load_basmalah`) and lays
  out like any passage, on one row; it has no ayahs and no words. Its `lineSpacing` is its
  page's, so it is sized by the printed line as an ayah is. Surah 1, whose basmalah is its first
  ayah, and surah 9, which has none, fail the load, as does a page list that does not print it.
- `omitAyahMarks` lays the words out with no ayah medallions. A word that closes an ayah keeps no
  room for its medallion, and no medallion is drawn. A division mark and a sajdah sign stay with
  their words. With it, `keepAyahMark` has no medallion to keep.
- An ayah's medallion loads alone from the page that prints it (`qvp_passage_load_ayah_mark`),
  for a host that shows the ayah's number apart from its words. It lays out like a basmalah, on
  one row, with no ayahs and no words. It sits on the baseline of the line its ayah ends on, so
  at the scale of the ayah's own layout (`layout.scale`) it has the size it has after the words.
  It is the medallion the page prints, or the design a dress puts on it.
- `passage.dress(set, spec)` (`qvp_passage_dress`) puts the medallion of another mushaf on the
  passage. It takes the set and the spec of `page.dress` (the dress section above). It uses only
  the medallion: `ayahMark` or the style's medallion, `ayahMarkScale`, its line art, `dark` and
  its colours. Each design goes on its printed ring by the page's rule. The ring leaves the draw
  list and the numeral stays on top.
- The layout makes room for every outline that the design can draw, in colour and as line art.
  So line art in dark mode moves no row break. One row, wrapped rows, the medallion after a cut
  and a medallion alone all take the design.
- `layout.ornaments` (`qvp_passage_dress_draw_list`) holds the medallions of a dressed layout. It
  is the list of `page.dressDrawList()`, with each draw under one of `layout.placements`. Paint
  it behind the ink, as the draw helpers do.
- A spec with no medallion is refused, and the passage stays undressed. `passage.undress()`
  brings the printed medallions back. A change of dress drops the layout, so lay the passage out
  again.
- To show the letters that the pages colour (a tajweed colouring with `styleLetters` or the
  letter selectors, "Letters" above), draw the passage with the pages it was loaded from, each
  with its letter layer and its rules. `passage.styledDrawList(pages)` (`qvp_passage_styled_draw_list`)
  is the draw list as those pages style it now: a joined outline whose letters differ in colour
  is listed as its pieces, as the page's own draw list lists them. Fill each path in its page's
  colour, `page.colors()`. The passage then shows what the page shows, highlights and masks
  included, so give it pages that carry only the rules the passage needs.

## Names

```js
engine.names('mark')            // every name of a table, index = id: 'mark' | 'kind' | 'family' |
                                //   'category' | 'decoration' | 'division' | 'place'
engine.name('decoration', 0)    // 'ayah-mark'
engine.nameId('mark', 'shaddah')  // 7; 255 when the table has no such name
engine.nameCount('mark')        // 37
```

The engine holds every name table. A wrapper reads them from the engine when it starts
(`Sel.mark('shaddah')`, `Sel.decoration('ayah-mark')` and the rest resolve through them) and
carries no table of its own; a name the engine does not have resolves to 255, never to 0.

## Every symbol

One row per C function, in the order of `qvp.h`, with its spelling in the reference wrapper
(`web/qvp.js`; the other wrappers use the same names in their own casing) and what it does.
`docs/API-PARITY.md` says which wrapper binds which. `scripts/check-parity.py` fails when a
function in the header has no row here, or a row names a function the header lacks.

| section | C | reference wrapper | what it does |
|---|---|---|---|
| memory | `qvp_alloc` | engine internal | Allocate `len` bytes inside the engine's memory, for hosts without their own allocator (wasm). |
| memory | `qvp_dealloc` | engine internal | Free bytes from `qvp_alloc`. |
| memory | `qvp_hit_options_default` | the defaults of `page.hitTest(x, y, options)` | Fill a C hit options with the engine's defaults, as far as its `struct_size` goes; 0 for a struct too small. A wrapper's own option object has these defaults already. |
| memory | `qvp_layout_spec_default` | the defaults of `page.layout(spec)` | Fill a C layout spec with the engine's defaults, as far as its `struct_size` goes; 0 for a struct too small. A wrapper's own option object has these defaults already. |
| memory | `qvp_highlight_style_default` | the defaults of `page.highlight(target, style)` | Fill a C highlight style with the engine's defaults, as far as its `struct_size` goes; 0 for a struct too small. A wrapper's own option object has these defaults already. |
| memory | `qvp_passage_spec_default` | the defaults of `passage.layout(spec)` | Fill a C passage spec with the engine's defaults, as far as its `struct_size` goes; 0 for a struct too small. A wrapper's own option object has these defaults already. |
| memory | `qvp_dress_spec_default` | the defaults of `page.dress(set, spec)` | Fill a C dress spec with the engine's defaults, as far as its `struct_size` goes; 0 for a struct too small. A wrapper's own option object has these defaults already. |
| memory | `qvp_last_error` | `engine.lastError()` | Why the last load on this thread failed, in English; empty when it did not. The wrappers put it in the load's error. |
| page | `qvp_page_load` | `engine.loadPage(bytes)` | Decode a page file into a page handle; null on a malformed file; the bytes are copied. |
| page | `qvp_page_free` | `page.free()` | Free the page handle. |
| page | `qvp_page_info` | `page.width`, `.height`, `.page`, `.nLines`, `.nAyahs`, `.nWords`, `.nPaths`, `.nDecorations` | Return the page's dimensions and element counts. `n_paths` counts a letter layer's pieces. |
| page | `qvp_page_label` | `page.pageLabel(language)` | What a page view says of itself to a screen reader, in English or Arabic. |
| page | `qvp_geometry` | `page.paths`, `page.buildPaths()` | Return the outline streams and the per-path table a renderer draws from; they live as long as the page, or until `qvp_attach_letters` returns 0. With a letter layer the table holds its pieces after the page's own paths. Ink outside the page's box gets no outline, so a host draws the page and not what the artwork left beyond it. |
| page | `qvp_word_info` | `page.words[i]` | Return one word: key, line, ayah fragment, bounds, text and its path range. |
| page | `qvp_word_form` | `page.wordForm(i, form)` | Return one of a word's text forms; the derived forms need the words sidecar. |
| page | `qvp_ayah_info` | `page.ayahs[i]` | Return one ayah fragment: key, fragment index and count, flags, word range, ayah-mark decoration, bounds. |
| page | `qvp_line_info` | `page.lines[i]` | Return one printed line: number, header flag, word range, bounds, band and centre. |
| page | `qvp_decoration_info` | `page.decorations[i]` | Return one decoration: its `QVP_DECORATION_*` value, key, line, bounds, text and its path range. |
| page | `qvp_find_word` | `page.findWord(surah, ayah, word)` | Return the page index of a word by its key, or −1 when the word is not on this page. |
| page | `qvp_target_words` | `page.targetWords(target)` | Expand a target (page, word, ayah, range, line, surah) into word indices in reading order. |
| page | `qvp_page_line_spacing` | `page.lineSpacing` | Return the printed line spacing of this page, in page units. |
| page | `qvp_page_grid` | `page.grid` | Return the grid the page is laid out inside: the mushaf's line count and the printed line spacing. |
| metadata | `qvp_surah_count` | `page.surahs().length` | Return how many surahs have text on this page. |
| metadata | `qvp_surah_at` | `page.surahs()[i]` | Return the i-th surah on the page: number, ayah count, banner and basmalah flags, place, names. |
| metadata | `qvp_divisions` | `page.divisions()` | Return the juz, hizb, nisf and rubu_al_hizb divisions that start on this page. |
| metadata | `qvp_surah_headers` | `page.surahHeaders()` | Return the box each surah frame on the page fills and the title ink inside it, in page units. |
| metadata | `qvp_surah_headers_view` | `page.surahHeadersView()` | The same in viewport pixels through the current layout. |
| metadata | `qvp_ayah_marks` | `page.ayahMarks()` | Return the ayah-mark medallions on the page with their centres and radii. |
| metadata | `qvp_ayah_marks_view` | `page.ayahMarksView()` | The same for the ayah-mark medallions, in viewport pixels through the current layout. |
| metadata | `qvp_rosettes` | `page.rosettes()` | Return the drawn hizb rosettes with the division numbers they mark. |
| metadata | `qvp_sajdahs` | `page.sajdahs()` | Return the sajdah signs on the page. |
| metadata | `qvp_ayah_keys` | `page.ayahKeys()` | Return the ayah keys on the page in reading order, packed as surah in the high 16 bits and ayah in the low 16. |
| metadata | `qvp_ayah_word_count` | `page.ayahWordCount(surah, ayah)` | Return how many of an ayah's words are on this page and whether the ayah is complete here. |
| metadata | `qvp_recite_map` | `page.reciteMap(surah, ayah, nSegments)` | Map an ayah's words onto `nSegments` recitation timings, or −1 when the counts disagree. |
| metadata | `qvp_word_label` | `page.wordLabel(i)` | Return an accessibility label for a word. |
| metadata | `qvp_ayah_label` | `page.ayahLabel(i)` | Return an accessibility label for an ayah fragment. |
| text and search | `qvp_text` | `page.text(target, form, wordSep, lineSep)` | Return the text of a target (the page by default) in one form, with the given separators. |
| text and search | `qvp_search` | `page.search(query, …)` | Search the page's words in one text form with Arabic normalisation; returns matches with their word index. |
| text and search | `qvp_arabic` | `engine.strip()`, `.fold()`, `.normalize()`, `.looseKey()` | Apply one of the Arabic text transforms of the search fold to a string. |
| text and search | `qvp_citation` | `page.citation(words)` | Return a citation such as `2:255-257, 3:1` for a word list. |
| text and search | `qvp_attach_words` | `page.attachWords(json)` | Attach the words sidecar's text forms; returns the number of words updated, −1 on bad JSON. |
| text and search | `qvp_has_form` | `page.hasForm(form)` | Return whether a text form is available (the derived forms need the sidecar). |
| letters | `qvp_attach_letters` | `page.attachLetters(bytes)` | Attach the letter layer of the page, and add its pieces to the path table. Returns −1, and changes nothing, for one of these: a bad file, damaged bytes, a layer of another page, a layer built for other page bytes, a file over 1 MiB, a page whose words share paths. A second attach replaces the first; there is no detach. |
| letters | `qvp_has_letters` | `page.hasLetters()` | Return whether a letter layer is attached. |
| letters | `qvp_letter_count` | `page.letterCount(word)` | Return how many letters a word has. 0 with no layer. |
| letters | `qvp_letter_info` | `page.letter(word, i)` | Return one letter: its offset, character, member and mark counts, the other offset its body draws, and its box. |
| letters | `qvp_letter_members` | `page.letterMembers(word, i)`, `page.letters(word)[i].members` | Return the paths of one letter: the bodies first, then the marks in text order. |
| letters | `qvp_path_letter` | `page.pathLetter(path)` | Return the letter and the offset that a path draws. A word-level mark has no letter. |
| letters | `qvp_letter_at_offset` | `page.letterAtOffset(word, at)` | Return the letter that draws the character at an offset, or holds a mark at it. |
| letters | `qvp_find_letters` | `page.findLetters(query)` | Return the letters of a scope with a given character, mark, or both, as word and letter pairs. |
| hit testing | `qvp_hit_test` | `page.hitTest(x, y, options)` | Gap-aware: resolve a point to the nearest word by line band and gap bias, with the distance and whether the hit was exact. |
| hit testing | `qvp_hit_test_view` | `page.hitTestView(viewX, viewY, options)` | The same for viewport pixels. |
| hit testing | `qvp_hit_test_exact` | `page.hitTestExact(x, y)` | Return the word, path or decoration whose exact outline contains a point in page units. |
| hit testing | `qvp_hit_test_exact_view` | `page.hitTestExactView(viewX, viewY)` | The same for a point in viewport pixels through the current layout. |
| hit testing | `qvp_hit_test_letter` | `page.hitTestLetter(x, y, options)` | Return the letter, or the mark, under a point in page units. It prefers ink: on ink, an exact hit in the ink's word; in a letter's counter, that letter; elsewhere, the nearest letter of the word that `qvp_hit_test` finds. |
| hit testing | `qvp_hit_test_letter_view` | `page.hitTestLetterView(viewX, viewY, options)` | The same for a point in viewport pixels through the current layout. |
| hit testing | `qvp_line_bands` | `page.lineBands()` | Return every line's vertical band in page units. |
| hit testing | `qvp_hit_areas` | `page.hitAreas(gapBias)` | Return the gap-aware rectangle of every word, a partition of each line with no dead zone. |
| hit testing | `qvp_hit_areas_view` | `page.hitAreasView(gapBias)` | The same for the gap-aware word rectangles, in viewport pixels; a reflowed page gives its rows. |
| layout | `qvp_view_zoom_about` | `engine.viewZoomAbout(view, focalX, focalY, factor, {min, max})` | Zoom a view about a point of the viewport, such as the point between two fingers; clamps the scale. |
| layout | `qvp_view_pan` | `engine.viewPan(view, dx, dy)` | Move a view by a drag, in viewport pixels. |
| layout | `qvp_view_clamp` | `engine.viewClamp(view, contentW, contentH, viewportW, viewportH)` | Hold the content against the viewport: centre what does not fill it, cover what does. |
| layout | `qvp_view_anchor` | `page.viewAnchor(view, word, nx, ny, toX, toY, viewportW, viewportH)` | Return the view that keeps one point of a word at a place on screen across a new layout. |
| layout | `qvp_view_to_layout` | `page.viewToLayout(view, vx, vy)` | Map a viewport point to layout pixels through a view. |
| layout | `qvp_view_swipe` | `engine.viewSwipe(dx, dy, vx, vy)` | Return +1 or −1 when a released drag is a page swipe, 0 when it is not. |
| layout | `qvp_swipe_pages` | `engine.swipePages(dx, dy, vx, vy)` | Return how many pages a released drag turns, in reading order; a mushaf runs right to left. |
| layout | `qvp_zoom_mode` | `page.zoomMode(spec, zoom, mode)` | Switch the zoom control to another policy (stepped, continuous or magnify), keeping the size the reader is at. |
| layout | `qvp_zoom_pinch` | `page.zoomPinch(spec, zoom, view, factor, x, y)` | Apply a pinch: pick the zoom, lay the page out again and hold the word under the fingers. |
| layout | `qvp_zoom_to_step` | `page.zoomToStep(spec, zoom, step, view)` | Zoom to a named step; step 0 is the printed page. |
| layout | `qvp_zoom_spec` | `page.zoomSpec(spec, zoom)` | Return the layout spec that a zoom control asks for. |
| layout | `qvp_zoom_carried` | `page.zoomCarried(spec, zoom)` | Return the same zoom control on this page, which is what a page turn keeps. |
| layout | `qvp_zoom_at_step` | `page.zoomAtStep(spec, step)` | Return the reflow zoom that a step means; 0 is the printed page. |
| layout | `qvp_zoom_is_zoomed` | `engine.zoomIsZoomed(zoom, view, fitScale)` | Return whether the reader has zoomed in, by either road: a magnified view or a reflow above the printed size. |
| layout | `qvp_sideways_drag` | `page.sidewaysDrag(zoom, view, fitScale)` | Return what a sideways drag means: pan or turn the page. |
| layout | `qvp_layout` | `page.layout(spec)` | Lay the page out for a viewport: scale, per-line shifts, slots, content size and the fit transform. |
| layout | `qvp_layout_current` | `page.layoutCurrent()` | Return the layout the page already has without computing one; 0 when it has none. |
| layout | `qvp_layout_groups` | `layout.groups` | Return where each group of paths is placed, as dx, dy, kx, ky per group. |
| layout | `qvp_layout_repeats` | `layout.repeats` | Return the paths drawn again elsewhere, such as a sajdah line over two rows, with their placements. |
| layout | `qvp_layout_path_groups` | `layout.pathGroup` | Return the group of every path; empty unless the page is reflowed. |
| layout | `qvp_layout_omitted_paths` | `layout.omitted` | Return the paths this layout does not draw: sheet furniture, and a native surah frame when reflowed. |
| layout | `qvp_layout_draw_list` | `page.layoutDrawList(bandTop, bandBottom)` | Return every path that the layout draws inside a band, with its placement, in drawing order. A cut path whose letters differ in colour is listed as its pieces. |
| layout | `qvp_layout_draw_revision` | `page.layoutDrawRevision()` | Return a number that counts up when the draw list can change with the same layout and band. Key a cached draw list on it. |
| layout | `qvp_layout_ink_band` | `page.layoutInkBand(view, viewportW, viewportH, {maxHeight, maxPixels})` | Return the band of the layout to keep drawn for a view: the whole page when it fits, otherwise two screens around the reader, with a top that moves in steps. |
| layout | `qvp_layout_placements` | `page.layoutPlacements()` | Return what a draw list's placement indexes: the groups, then the repeats. |
| layout | `qvp_decoration_placement` | `page.decorationPlacement(i)` | Where the current layout put a decoration, on a printed page and on a reflowed one. |
| layout | `qvp_layout_row_words` | `page.rowWords(row)` | Return the words of a reflowed row, in reading order. |
| layout | `qvp_layout_word_row` | `page.wordRow(word)` | Return the row a word landed on, or null when it is on none. |
| layout | `qvp_reflow_max_zoom` | `page.reflowMaxZoom(spec)` | Return the largest reflow zoom whose rows still hold every word. |
| layout | `qvp_zoom_levels` | `page.zoomLevels(spec, nominals, band)` | Return the zoom that each step of a zoom control lands on. |
| layout | `qvp_zoom_steps` | `page.zoomSteps(spec)` | Return the zoom steps that this page ships with. |
| layout | `qvp_zoom_level_candidates` | `page.zoomLevelCandidates(spec, nominal, band, floor)` | Return every zoom that the search weighs for one step, with its cost. |
| layout | `qvp_layout_line_spacing_to_fill` | `page.layoutLineSpacingToFill(spec, max)` | Return the `lineSpacing` multiplier that fills the padded viewport of a spec when fitted to width. |
| layout | `qvp_layout_wasted_fraction` | `page.layoutWastedFraction(spec)` | Return the share of the padded viewport of a spec left empty when the page is fitted to width. |
| layout | `qvp_layout_printed_height` | `page.layoutPrintedHeight(spec)` | Return the page's height laid out for a spec at the printed pitch, in viewport px: `contentH` before fill-height adds any leading. |
| layout | `qvp_word_bounds_view` | `page.wordBoundsView(i)` | Return a word's bounds in viewport pixels through the current layout. |
| styles | `qvp_style_add` | `page.style(selector, colour, transitionMs, layer)` | Add a colour rule for a selector on a layer; returns a handle, 0 for a bad selector. |
| styles | `qvp_style_add_letters` | `page.styleLetters(query, colour, {transitionMs, layer})` | Add one colour rule for the letters that a query finds. Returns a handle, or 0 for a bad query. |
| styles | `qvp_style_add_target` | `page.styleTarget(target, colour, transitionMs, layer)` | Add a colour rule for a target's words. |
| styles | `qvp_style_remove` | `page.removeStyle(handle)` | Remove a rule by handle; returns how many rules were removed. |
| styles | `qvp_style_recolor` | `page.recolorStyle(handle, colour, ms)` | Change a rule's colour in place, with a transition. |
| styles | `qvp_style_clear` | `page.clearStyles()` | Remove every rule. |
| styles | `qvp_style_clear_layer` | `page.clearLayer(layer)` | Remove every rule on one layer. |
| styles | `qvp_style_default_color` | `page.setDefaultColor(colour)` | Set the ink colour a path has when no rule applies. |
| styles | `qvp_style_hide` | `page.hide(selector)` | Add an alpha-0 rule on the top layer; returns its handle. |
| styles | `qvp_theme` | `page.theme(theme)` | Apply a theme (ink, mark families, headers) as one rule set with one handle. |
| styles | `qvp_style_handles` | `page.styleHandles()` | Return the handles of every live rule. |
| clock and colours | `qvp_tick` | `page.tick(nowMs)` | Advance transitions to a time; returns 1 while anything is still animating. |
| clock and colours | `qvp_colors` | `page.colors()` | Return the current colour of every path, mid-transition included, a letter layer's pieces too; valid until `qvp_attach_letters` returns 0. |
| clock and colours | `qvp_styled_paths` | `page.styledPaths()` | Return the (path, colour) pairs whose colour differs from the default ink, leaving out what the draw list does not hold now: a cut path drawn as its pieces, and a piece whose path draws whole. |
| clock and colours | `qvp_color_of` | `page.colorOf(path)` | Return one path's current colour. |
| highlights | `qvp_highlight_add` | `page.highlight(target, style)` | Add a highlight (ink, band or both) for a target; returns a handle. |
| highlights | `qvp_highlight_move` | `page.moveHighlight(handle, target)` | Move a highlight to another target: the band slides, the ink cross-fades. |
| highlights | `qvp_highlight_restyle` | `page.restyleHighlight(handle, style)` | Change a highlight's style in place. |
| highlights | `qvp_highlight_remove` | `page.removeHighlight(handle)` | Fade a highlight out and remove it. |
| highlights | `qvp_highlight_clear` | `page.clearHighlights()` | Remove every highlight. |
| highlights | `qvp_highlight_handles` | `page.highlightHandles()` | Return the handles of every live highlight. |
| highlights | `qvp_highlight_words` | `page.highlightWords(handle)` | Return the words a highlight covers. |
| highlights | `qvp_highlight_boxes_view` | `page.highlightBoxesView()` | Return every highlight's band rectangles in viewport pixels; draw each id as one nonzero path behind the ink. |
| highlights | `qvp_word_bands` | `page.wordBands(words, options)` | Return band rectangles for an arbitrary word list, in page units. |
| highlights | `qvp_word_bands_view` | `page.wordBandsView(words, options)` | The same band rectangles, in viewport pixels through the current layout. |
| selection | `qvp_select` | `page.select(anchor, focus)` | Select the whole words between two word indices; `QVP_NONE` clears. |
| selection | `qvp_selection_band` | `page.selectionBand(style)` | Set the band that follows the selection: the engine draws it, moves it and takes it away. Null takes it off. |
| selection | `qvp_selection` | `page.selection()` | Return the selected word indices. |
| selection | `qvp_selection_text` | `page.selectionText(form, citation)` | Return the selected text, with its citation when asked. |
| memorisation | `qvp_mask` | `page.mask(target, mode)` | Mask a target's words: hide, block or blur. |
| memorisation | `qvp_mask_from` | `page.maskFrom(word, mode)` | Mask every word from a word index to the end of the page. |
| memorisation | `qvp_mask_options` | `page.maskOptions(options)` | Set the block colour, padding, radius and direction of the mask. |
| memorisation | `qvp_mask_transition` | `page.maskTransition(transitionMs)` | Set the fade time of a hide in milliseconds; 0 is instant, and removing the mask resets it. |
| memorisation | `qvp_unmask_next` | `page.unmaskNext(n)` | Unhide the next `n` hidden words, in mask order (from the end when the mask is reversed); returns how many it unhid. |
| memorisation | `qvp_mask_back` | `page.maskBack(n)` | Hide again the last `n` shown words of the mask, walking back from its end (from its start when reversed); returns how many it hid. The position in the mask decides, not the order the words were shown in. |
| memorisation | `qvp_unmask_word` | `page.unmaskWord(i)` | Unhide one word. |
| memorisation | `qvp_mask_word` | `page.maskWord(i)` | Hide one word again. |
| memorisation | `qvp_unmask_all` | `page.unmaskAll()` | Unhide every masked word. |
| memorisation | `qvp_mask_all` | `page.maskAll()` | Hide every word in the mask again. |
| memorisation | `qvp_mask_remove` | `page.removeMask()` | Remove the mask. |
| memorisation | `qvp_mask_hidden` | `page.maskHidden()` | Return the words currently hidden. |
| memorisation | `qvp_mask_words` | `page.maskWords()` | Return the words in the mask's scope. |
| memorisation | `qvp_mask_boxes_view` | `page.maskBoxesView()` | Return the block or blur rectangles in viewport pixels for the host to draw. |
| memorisation | `qvp_reveal_start` | `page.revealStart(options)` | Grey the page and light a moving window of steps; returns the step count. |
| memorisation | `qvp_reveal_goto` | `page.revealGoto(at)` | Light the window ending at a step; −1 when nothing is lit yet. |
| memorisation | `qvp_reveal_position` | `page.revealPosition()` | Return the current step, −2 when no reveal is running. |
| memorisation | `qvp_reveal_step_count` | `page.revealStepCount()` | Return the number of steps in the running reveal. |
| memorisation | `qvp_reveal_step_of` | `page.revealStepOf(i)` | Return the step that lights a word. |
| memorisation | `qvp_reveal_stop` | `page.revealStop()` | End the reveal and restore the page. |
| crop | `qvp_crop_bounds` | `page.cropBounds(target, options)` | Return the crop rectangle of a target with padding, and whether the ayah mark is inside it. |
| crop | `qvp_crop_svg` | `page.cropSvg(target, options)` | Return a standalone SVG of a target with the current colours applied. |
| dress | `qvp_ornaments_load` | `engine.loadOrnaments(bytes)` | Decode an ornament set; null on a malformed file; the bytes are copied. |
| dress | `qvp_ornaments_add` | `set.add(bytes)` | Add the ornaments of another file, such as a style's decorated opening frame, to a set that nothing wears yet. 0 for a file it refuses or a worn set. |
| dress | `qvp_ornaments_free` | `set.free()` | Free the ornament set. |
| dress | `qvp_ornament_count` | `set.count` | Return how many ornaments the set holds. |
| dress | `qvp_ornament_info` | `set.list[i]` | Return one ornament: kind, lineage, style, riwayah, licence, part count, and whether it holds labels inside itself. |
| dress | `qvp_ornament_find` | `set.find(kind, style)` | Return the ornament of one kind in one style, or null. The C call returns its index, or −1. |
| dress | `qvp_ornament_style_count` | `set.styles()` | Return how many styles a set has. |
| dress | `qvp_ornament_style` | `set.styles()` | Return one style: the ornaments drawn to go together, by index. |
| dress | `qvp_dress_spec_style` | `page.dress(set, {style})` | Name one style's medallion, band, border and margin frame in a C dress spec. A wrapper's dress spec takes the style's name itself. |
| dress | `qvp_ornament_part` | `set.list[i].parts[k]` | Return one printed colour of an ornament: colour, stroke flag and name. |
| dress | `qvp_dress` | `page.dress(set, spec)` | Put the chosen ornaments and labels on the page, and lay it out again with them. Returns 0 for a spec it refuses. |
| dress | `qvp_undress` | `page.undress()` | Take the ornaments and the labels off, and lay the page out again. The printed rings and bands come back. |
| dress | `qvp_dress_info` | `page.dressInfo()` | Return the readout: the chosen ornaments and lettering, the counts, the revision and the page box with the border and the labels. |
| dress | `qvp_dress_draw_list` | `page.dressDrawList()` | Return the ornament display list in drawing order: an outline number, a colour or a gradient, a transform and a layout placement for each draw. |
| dress | `qvp_dress_outline` | `page.dressDrawList()[i].path` | Return the path of an outline by its number. |
| dress | `qvp_dress_labels` | `page.dressLabels()` | Return the labels of the page from the top down, in viewport px: what each one says, its place, its side, its ink box and its baseline. |
| tajweed | `qvp_tajweed_load` | `engine.loadTajweed(bytes)` | Decode a tajweed scheme (`draws/<scheme>.qtd`); null on a malformed file; the bytes are copied. |
| tajweed | `qvp_tajweed_free` | `tajweed.free()` | Free the scheme. |
| tajweed | `qvp_tajweed_header` | `tajweed.header` | Return the header JSON: the scheme, the text its offsets count in, and the classes with their labels and colours. |
| tajweed | `qvp_tajweed_class_count` | `tajweed.classCount` | Return how many classes the scheme has. |
| tajweed | `qvp_tajweed_class_color` | `tajweed.classColor(i)` | Return the colour of a class, or 0 for a class the scheme lacks. |
| tajweed | `qvp_tajweed_info` | `tajweed.scheme`, `.riwayah`, `.legend` | Return the scheme id, the riwayah, and the numbers of classes and legend entries. |
| tajweed | `qvp_tajweed_class` | `tajweed.classes` | Return one class: its id, colour and priority. |
| tajweed | `qvp_tajweed_legend` | `tajweed.legend` | Return one legend entry: its colour and how many classes it covers. |
| tajweed | `qvp_tajweed_legend_classes` | `tajweed.legend[i].classes` | Return the classes a legend entry covers. |
| tajweed | `qvp_tajweed_text` | `tajweed.name`, `.shortName`, `.label` | Return the names and labels of a scheme by language. |
| tajweed | `qvp_tajweed_class_at` | `page.tajweedClassAt(tajweed, w, at)` | Return the class that colours one `qpc` character of a word, or none. |
| tajweed | `qvp_style_add_tajweed` | `page.styleTajweed(tajweed, {classIndex, color, transitionMs, layer})` | Colour the page as the scheme does, under one handle: every class or one, in the scheme's colours or one colour. Returns 0 for a class the scheme lacks. |
| atlas | `qvp_atlas_load` | `engine.loadAtlas(bytes)` | Decode the atlas file; null on a malformed file. |
| atlas | `qvp_atlas_free` | `atlas.free()` | Free the atlas. |
| atlas | `qvp_atlas_page_of` | `atlas.pageOf(surah, ayah)` | Return the page an ayah is on. |
| atlas | `qvp_atlas_page_range` | `atlas.pageRange(page)` | Return the first and last ayah keys of a page. |
| atlas | `qvp_atlas_page_count` | `atlas.pageCount()` | Return how many pages the atlas covers. |
| atlas | `qvp_atlas_surah_count` | `atlas.surahs()` | Return how many surahs the atlas covers. |
| atlas | `qvp_atlas_surah` | `atlas.surah(n)` | Return a surah by number: first page, ayah count, place, names. |
| atlas | `qvp_atlas_surah_at` | `atlas.surahs()[i]` | Return the i-th surah record. |
| atlas | `qvp_atlas_division` | `atlas.juz(n)`, `.hizb(n)`, `.nisf(n)`, `.rubuAlHizb(n)` | Return where a division starts: surah, ayah, page. |
| atlas | `qvp_atlas_division_of` | `atlas.juzOf(surah, ayah)`, `.divisionOf(division, surah, ayah)` | Return the number of the division that contains an ayah. |
| atlas | `qvp_atlas_pages_of_juz` | `atlas.pagesOfJuz(n)` | Return the first and last page of a juz. |
| atlas | `qvp_atlas_search_surahs` | `atlas.searchSurahs(text)` | Search the surah names in Arabic, Latin or English, or by number. |
| atlas | `qvp_atlas_json` | `atlas.json()` | Return the atlas as JSON. |
| passage | `qvp_passage_load` | `engine.loadPassage(pages, surah, from, to)` | Load a range of complete ayahs from the pages that print them; null when an ayah is missing or incomplete. |
| passage | `qvp_passage_load_basmalah` | `engine.loadBasmalah(pages, surah)` | Load the basmalah printed above a surah, from whichever of the pages prints it; null for surahs 1 and 9, and when no page prints it. |
| passage | `qvp_passage_load_ayah_mark` | `engine.loadAyahMark(pages, surah, ayah)` | Load the medallion that closes an ayah, from whichever of the pages prints it, as a passage of one piece; null when no page prints it. |
| passage | `qvp_passage_free` | `passage.free()` | Free the passage. |
| passage | `qvp_passage_ayah_count` | `passage.ayahs.length` | Return how many ayahs the passage has. |
| passage | `qvp_passage_ayah_text` | `passage.ayahs[i].text` | Return an ayah's text, from the page's own word records. |
| passage | `qvp_passage_line_spacing` | `passage.lineSpacing` | Return the printed line spacing of the passage's first word, in page units. Every word of the passage has that size. |
| passage | `qvp_passage_layout` | `passage.layout(spec)` | Lay the passage out at a width and keep the layout; 0 when the spec is out of range. |
| passage | `qvp_passage_rows` | `layout.rows` | Return the rows of the last layout. |
| passage | `qvp_passage_words` | `layout.words` | Return the words that the last layout shows, with the box of each and its signs, and the box of the word alone (`word_x0` to `word_y1`), which leaves out the signs. |
| passage | `qvp_passage_ayahs` | `layout.ayahs` | Return the bounds of each ayah that the last layout shows. |
| passage | `qvp_passage_draw_list` | `layout.draws` | Return every path that the last layout draws, as page, path and placement. |
| passage | `qvp_passage_styled_draw_list` | `passage.styledDrawList(pages)` | Return the same list as the given pages style it now: a cut path whose pieces differ in colour on its page is listed as its pieces. |
| passage | `qvp_passage_placements` | `layout.placements` | Return what a passage draw list's placement indexes. |
| passage | `qvp_passage_dress` | `passage.dress(set, spec)` | Put the ayah medallion of another mushaf on the passage, from the spec a page takes; 0 when the spec names no medallion, which leaves the passage undressed. A change of dress drops the layout. |
| passage | `qvp_passage_undress` | `passage.undress()` | Take the dress off: the printed medallions come back. |
| passage | `qvp_passage_dress_draw_list` | `layout.ornaments` | Return the medallions of a dressed passage's last layout, as `qvp_dress_draw_list` lists a page's, each under a placement of the layout. |
| passage | `qvp_passage_dress_outline` | `layout.ornaments[i].path` | Return the path of an outline by its number, as `qvp_dress_outline` does. |
| names | `qvp_name_count` | `engine.nameCount(table)` | Return how many ids a name table has. |
| names | `qvp_name` | `engine.name(table, id)` | Return the name of an id in a table; empty outside the table. |
| names | `qvp_name_id` | `engine.nameId(table, name)` | Return the id of a name in a table; 255 when the table has no such name. |
| names | `qvp_mark_name` | `engine.markName(id)` | Return a mark's name. |
| names | `qvp_family_name` | `engine.familyName(id)` | Return a mark family's name. |
| names | `qvp_kind_name` | `engine.kindName(id)` | Return a path kind's name. |
| names | `qvp_category_name` | `engine.categoryName(id)` | Return a mark category's name. |
| names | `qvp_mark_from_name` | `engine.markFromName(name)` | Return a mark's id by name; 255 when unknown. |
| names | `qvp_mark_category` | `engine.markCategory(id)` | Return the category a mark belongs to. |
| names | `qvp_version` | `engine.version()` | Return the engine version as a string, `0.2.0`. |
| names | `qvp_format_version` | `engine.formatVersion()` | Return the page format version the engine reads. |
| names | `qvp_engine_name` | `engine.engineName()` | Return the engine's name, `qvp`. |
| names | `qvp_color_parse` | `engine.parseColor(text)` | Read `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa` into `0xRRGGBBAA`; 0 for any other string, 1 when the string states its alpha, 2 when it does not. |
| names | `qvp_target_parse` | `engine.parseTarget(text)` | Read a target string; 0 when it names none, 2 for a word key. |

## C ABI notes

Struct layouts, enums and every function signature are in `qvp.h`. Arrays are
returned through `(out, cap)` and the call returns the total count; strings through
`QvpStr {ptr, len}` valid until the next string-returning call on the same thread.
Use a page from one thread at a time. A call that takes a `const QvpPage*` can still update
the page's caches, such as the draw list, so two threads must not call into one page at
the same time. Different pages can be on different threads.
`qvp_alloc/qvp_dealloc` exist for hosts without `malloc` (wasm).

Each struct of options starts with `struct_size`. Zero the struct, set `struct_size` to its
`sizeof`, then set the fields that you use:

```c
QvpLayoutSpec spec = { .struct_size = sizeof spec, .viewport_w = 690, .viewport_h = 1100,
                       .line_spacing = 1, .reflow_fill = 255, .reflow_breaks = 255, .surah_header_frames = 1 };
```

The options are `QvpLayoutSpec`, `QvpHitOptions`, `QvpHighlightStyle`, `QvpTheme`,
`QvpDressSpec` and `QvpPassageSpec`. `qvp_zoom_spec` writes a `QvpLayoutSpec`, so set the
`struct_size` of its `out` before the call. The engine refuses a struct that is shorter than
its 1.0 size, and each function then does what its comment in `qvp.h` says. The wrappers set
the field for you.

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
browser can load one page without shipping the data — `docs/CDN.md`:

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
stack publish their own folders on the same host — `docs/CDN.md` has the layout.

`qvp.quran.ws/<version>/` redirects to `cdn.quran.ws/qvp/<version>/`, so URLs
published before the move still resolve.

Decoded words include their `surah`, `ayah`, `word` and page-coordinate `box`.
`page.hitTestExact(x, y)` returns the word at a point in those same page coordinates.
`drawWords(ctx, wordIndices, options)` draws selected words with their dots,
diacritics and pause marks. `drawDecorations(ctx, options)` draws non-word page
elements such as ayah markers, surah banners, basmalahs, division and sajdah
marks, running heads and page numbers. Both accept the same `scale`, `x`, `y`
and `ink` options as `draw()` and leave clearing and sizing to the caller.

A passage is a verse excerpt that wraps to its container: the core lays it out (`qvp_passage_*`, bound as `QvpPassage` in QvpKit, `qvp.js`, the Android SDK and the Flutter plugin). For a passage without Wasm, import the optional `QvpPassage` from `@quran.ws/engine/lite/passage`, a JavaScript port of the same layout. It takes `decodeGeometry()` pages and a complete ayah range, including ranges across pages, and preserves verse medallions and sajdah signs. See [Lite passages](LITE-PASSAGES.md). The base lite import does not load this layout code.

Use the main package for full-page layout, exact hit-testing, search, styling, selection,
masks and animation. With an optional letter layer (`NNN.qvl`, `docs/API.md` "Letters"), it
also colours, reads and hit-tests single letters and marks.
