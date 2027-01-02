# Reflow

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
over the bands they share: `Page::words_clearance(a, b, dx)` in `qvp-core`, with
`Page::shift_for_clearance(a, b, air)` for the shift that leaves a given air. The outline is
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
between the two sets them as ordinary words. `Page::words_interlock(a, b)` reports it, and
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

A dressed page needs no rule of its own. With `keepSurround`, its border and labels are part of the content, so the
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
