# Changelog

This package shares the engine version. Entries are copied from the root `CHANGELOG.md`.

## [Unreleased]

## [1.1.0] - 2027-01-02

### Running heads and frames

These are the engine's work. Most need the page files or the ornament set of `data-v1.2.0`.

- Side marks as the 1405 AH print draws them, and each print of that family writes in its own
  letters. A running head in a print's frame has no surah number.
- The names in the running heads follow the riwayah that the page states.
- The frame of a left page mirrors where its print's does, and a printed frame turns the rings its
  print turns.
- A sajdah beside a quarter is drawn. Each riwayah has the side texts of its own prints.
- The decorated pages 1 and 2 need `opening/opening-<style>.qvo` of the data package in the
  ornament set.
- The ayah markers of `warsh-kfgqpc-1440` and `qalun-kfgqpc-1441` are redrawn; their palette
  groups changed.

### Changed

- **An enlarged page leaves out what stands around its text.** On a dressed page at a zoom above
  1, the border, the running heads, the side marks and the page number go, and the text takes the
  whole width. To get the 1.0 look back, set `keepSurround: true`. An app built with 1.0 gets the
  new look too.
- The page view fades the surround out as the text grows, and back in as it returns. With reduced
  motion the change is at once.

### Added

- `keepSurround` in the layout spec and on the page view.
- `labelAtlas` on the page view, and an atlas for `pageLabel`: the label a screen reader reads
  says the surahs and the juz as well as the page.
- The round and the rounded windows of the side marks of the Hafs mushaf of 1405 AH, and its
  saktah marks in a plain box. They come with ornament sets built by the 1.1 converter.

### Fixed

- The digits of a page number stand on one baseline when their boxes differ in height.
- `QvpPageCache` says which pages failed and why (`failures`), and `retry(_:)` loads one again.

## [1.0.2] - 2027-01-01

- A medallion that the print draws at the start of the next line, as the mushaf of 1405 AH does,
  stays beside that line when the lines move apart (`fillHeight`, `lineSpacing`). Before, it moved
  with the line above and stood between the two. 566 ayahs on 350 pages of `hafs-kfgqpc-1405` have
  such a medallion. No page of `hafs-kfgqpc-1441` changes, and no page file changes.

## [1.0.1] - 2026-12-31

- No change in this package. The version follows the engine.

## [1.0.0] - 2026-12-31

**Breaking changes.** 1.0 has new names, gives an error where 0.x took a default, and
`word.text` has a new content. Read "Moving from 0.15 to 1.0" in the
[root changelog](https://github.com/quran-ws/quran-engine/blob/v1.0.0/CHANGELOG.md) first.

- Ornaments can be added to a set that a page has worn, and a data release has one small file
  for each kind of each style.
- Decorated frames for pages 1 and 2.
- Enlarged text in a page border has the same air on all four sides.
- `labelLanguage` on the page view, `maskTransition` for a hide that fades, and `gapY` in a dress.
- `QvpPageCache.reconfigure` fits a page that its dress moved.
- A swipe in UIKit turns the page by the same rules as the other views.
- `QvpPassageLayout.draw` now `throws`, and `lineTransform` returns an optional.

## [0.15.0] - 2026-12-26

### Added
- `DressSpec.atBinding` in every wrapper (`at_binding` in the C ABI). The page is one of an open
  mushaf and stands at the binding, on the left of an odd page and on the right of an even one. The
  room for the margin marks, and what a border leaves blank beside itself, are on the outer side of
  every page, with a mark or without one. So a mark needs the free width of the two sides together,
  and the text keeps its place as the reader turns the pages. A page without the option stands in
  the middle of its room, as before.
- `conformance/scenarios/dress.json` has a ninth page, at the binding, which every wrapper replays.

## [0.14.0] - 2026-12-26

### Added
- iOS: `OrnamentDraw.paint(in:)` is public. A host that draws a dressed page itself, for example a
  small picture of a page, paints each draw of `dressDrawList()` with the steps the page views use.

### Changed
- iOS: `QvpCanvasController` lays the page out again only when `cropLeft`, `cropRight` or
  `fillHeight` gets a new value. A host that sets its style again, on a theme change for example,
  no longer lays out every open page three more times.

## [0.13.0] - 2026-12-25

**If your app shows ornaments, update the engine and `ornaments.qvo` together.** Each engine
reads one format of that file and refuses the other:

- Engine 0.13.0 needs the file of `data-v0.9.0`:
  `https://cdn.quran.ws/qvp/v0.9.0/ornaments.qvo`.
- Engine 0.12.0 and older need the file of `data-v0.8.0`:
  `https://cdn.quran.ws/qvp/v0.8.0/ornaments.qvo`.

With the other file, the load fails with an error, and the app has no ornaments to show.
`https://cdn.quran.ws/qvp/latest.json` names the newest data release, which an older engine
cannot use for its ornaments. If your app reads its data version from there, write `v0.8.0` into
the app until you update the engine.

The pages are not affected. The page files of the two data releases are byte-identical, and an
app that shows no ornaments can keep its data. `docs/DATA.md` has the table of versions.

### Added
- A page can show labels around its text: the surah's name and number, the juz, the page number
  and the marks in the margin. `labels` in the dress spec turns each one on by itself, with a
  page border and without one. The border of the large Madinah mushaf holds the names and the
  page number in plaques (`has_plaques`). Around every other page they stand outside, and the
  layout makes room for them. The drawings are the outlines of the King Fahd Complex's own page
  files. An ornament set holds them as letterings, one for each printed mushaf, and `lettering`
  chooses one.
- `qvp_dress_labels` lists the labels of a page, from the top down: what each one says, its free
  place, and the box of its words. A host can write a label that the set does not draw in a font
  of its own. Bound in every wrapper as `dressLabels()`.
- `dark` in the dress spec draws the designs for a dark page. Each colour keeps its hue, pen
  lines turn light, pale tints dark, and the strong colours take a middle lightness.
- The margin marks stand in the ornament that a printed mushaf has around them. An ornament set
  holds it as a margin frame (`QVP_ORNAMENT_MARGIN_FRAME`), and each of the nine mushafs has one.
  `margin_frame` in the dress spec chooses it, and a wrapper's `style` takes the mushaf's own. The
  words set the height of the frame, and no ornament changes its shape. Without a margin frame, the
  words stand in a plain medallion.
- `mushaf-hafs-madinah-mumtaza-1414`, the ornaments of the Mumtaza mushaf printed in 1414 AH: the
  medallion, the surah band, the page border and the margin frame.
- A draw of the ornament layer can have a gradient or mitred joins (`QVP_DRAW_LINEAR`,
  `QVP_DRAW_RADIAL`, `QVP_DRAW_MITRE`).
- `QVP_DEFAULT_BORDER_GAP`, 12 page units: the air between the text and a page border. Each
  wrapper has it beside its other defaults.

### Changed
- **Breaking.** The page borders are drawn again from the prints, and the engine puts a border
  together from pieces: a corner, an edge that repeats and, in one design, a plaque. Each side is
  a whole number of repeats, and both directions take one scale. Nothing is stretched or cut on
  any screen. The engine looks for the counts that keep the pattern near its printed size and
  the air around the text even. What they leave over stays blank around the border.
  `pageFrameScale` 0, now the default, is the printed size, and slimmer on a phone.
- **Breaking.** A page border and the labels are part of the page. The padding of a layout runs
  to the edge of the artwork, `content_w` and `content_h` hold it, and `fit_*` and
  `qvp_view_clamp` work as on a page with no border. So `qvp_dress_view`, `qvp_dress_clamp`, and
  `overflow` and `frame_stretched` of the dress info are gone. Call the ordinary fit and clamp
  in their place. `crop_left` and `crop_right` do nothing on a page with a border.
- **Breaking.** `qvp_dress_draw_list` and `qvp_dress_outline` replace `qvp_dress_geometry`, and
  `qvp_passage_dress_draw_list` and `qvp_passage_dress_outline` replace
  `qvp_passage_dress_geometry`. A draw names an outline by its number and carries the transform
  that places it, so a host builds each path once and keeps it for every page.
- **Breaking.** An ornament set is a `QVO2` file (`docs/FORMAT.md`). The engine refuses the
  `QVO1` file of the data releases up to `data-v0.8.0`. The start of this section says which file
  to take.
- Line art takes the ink of the page. `gap` is 12 page units by default, and `bandGap` is 0: a
  band is as wide as the text column.
- `revision` of the dress info counts up on a new dress, on a layout that differs from the one
  before it and on a new page ink. The same layout again keeps it, so a host keeps its raster.
- **Breaking.** Swift: `dressDrawList()` replaces `dressGeometry()`. `dressClamp`, `dressView`,
  `QvpDressView` and `DressOverflow` are gone. `OrnamentDraw` has a `transform`, a `gradient` and
  `mitre`. `hostPageSize` is the size of the laid-out page.

### Fixed
- The borders of `mushaf-qalon`, `mushaf-hafs-adi`, `mushaf-hafs-madinah-mumtaza` and
  `mushaf-shubah` have their printed colours. The converter painted some parts in the colour of
  another part: the blue of Qalun came out pink.
- A page border stands around the middle of the text. It was centred on the printed sheet, whose
  text column is 3.4 page units left of the middle on a right page and 1.4 on a left one.
- A page border stays inside the padding. It was drawn outside the content, so a notch, a status
  bar or a toolbar could cover it.
- `max_aspect_slack` bounds the page inside the padding. It bounded the page with its padding, so
  on a phone on its side the safe area at both sides made the page much smaller.
- iOS: `QvpPageView.prepare` draws the next page with its dress, in its own place. It was drawn
  bare.

## [0.12.0] - 2026-12-21

### Added
- QvpKit: `QvpPassage.dress(_:_:)` and `undress()` put the ayah medallion of another mushaf on a
  passage, from the `DressSpec` a page takes. `QvpPassageLayout.ornaments` are the medallions of
  the layout, and `QvpPassageLayout.draw(in:pages:x:y:)` paints them behind the ink.
  `OrnamentDraw` is `Equatable`.
- QvpKit: tajweed. `QvpTajweed` loads a scheme (`<scheme>.qtd` of `@quran.ws/tajweed-schemes`)
  and gives its header, classes and legend. `page.styleTajweed(_:classIndex:rgba:)` colours a
  page that has its letter layer, under one handle. `page.tajweedClassAt(_:word:at:)` gives the
  class of a letter.

### Fixed
- A highlight that spans lines fills as one shape. A line-spacing band now fills its line's
  laid-out slot, so it meets the band of the next line.

## [0.11.0] - 2026-11-24

### Added
- QvpKit: `QvpPassage.styledDrawList(pages:)`, and `draws:` and `pageColors:` on
  `QvpPassageLayout.draw(in:pages:x:y:)`, to fill a passage in its pages' colours, a letter
  coloured on its own included. `QvpPassageSpec.omitAyahMarks` and
  `QvpPassage(ayahMarkOf:surah:pages:)` lay an ayah out with no medallion and give its
  medallion alone.
- QvpKit: `onLongPressAt` on `QvpCanvasController` and `QvpPageView` gives the point of a long
  press with its hit. Pass it to `letterAt(_:)` for the letter under the finger. Either
  callback installs the canvas's long-press recognizer.

## [0.10.0] - 2026-11-23

### Added
- QvpKit: `QvpPage.attachLetters(_:)`, `hasLetters`, `letters(_:)`, `letter(_:_:)`,
  `letterCount(_:)`, `letterMembers(_:_:)`, `pathLetter(_:)`, `letterAtOffset(_:_:)`,
  `findLetters(_:)`, `styleLetters(_:_:)`, `hitTestLetter`, `hitTestLetterView`,
  `layoutDrawRevision()`, `Selector.letter`, `letterMark`, `letterMarkNamed` and `wordChars`,
  the types `QvpLetter`, `QvpLetterMember`, `QvpLetterHit`, `QvpLetterQuery` and
  `QvpLetterPart`, and `letterAt(_:)` on `QvpPageView` and `QvpCanvasController`. Both views
  key their kept draw list and ink on the draw revision.
- With a letter layer and no letter rule, every view draws what it drew before. A page with no
  layer makes no new engine call per frame in any wrapper.
- Every wrapper gives a letter the same names. A letter's `text` is its character, and
  `codePoint` is the same as a number. A member and a letter hit give the mark as its id,
  `mark`, and its name, `markName`. A letter's `marks` are its members that are not body, in
  the engine's order. Every letter also gives `nMembers` and `nMarks`. The web letter gives
  its box as `box`, and the other wrappers as `x0`, `y0`, `x1` and `y1`. A query's `text`
  takes one character, or `''` for any letter. A string of more than one character is an
  error in the wrapper's usual form. After an attach that succeeds, each array that a host
  got from the page before it is stale: geometry, colours, built paths and each array sized
  from the path count. In React Native, the letter hit tests take `DEFAULTS.TAP_DISTANCE` as
  the default `maxDistance`, as its `hitTest` does.

### Changed
- `qvp.h` states three rules that hosts must follow. After a change of rules or state,
  call `qvp_tick` before any call that reads colours, styled paths, the draw revision or the
  draw list, or a transition starts at the time of the last tick. That was already how
  `qvp_colors` worked, and the header now says so. Use a page from one thread at a time,
  const calls included, because a const call can update the page's caches. Each frame, call
  `qvp_tick`, then `qvp_colors` or `qvp_styled_paths`, then `qvp_layout_draw_revision`, then
  `qvp_layout_draw_list` when the revision, the layout or the band changed.
- An attach of a letter layer makes stale what the host read before it. The pointers that
  `qvp_geometry` and `qvp_colors` returned are invalid after `qvp_attach_letters` returns 0,
  and `n_paths` of `qvp_page_info` and `qvp_geometry`, the length of `qvp_colors` and
  `qvp_layout_path_groups` grow by the pieces. On a page with a layer, `qvp_layout_draw_list`
  and `qvp_layout_draw_revision` apply pending rule changes before they answer, as
  `qvp_colors` does. On a page with no layer they do not.
- The geometry of a page is now read again after an attach in Kotlin, Swift and Dart:
  `nPaths`, `ops`, `pts` and `table` of `QvpPage` are `var` with a private setter in Kotlin,
  `public private(set) var` in Swift, and getters in Dart. Code that reads them is unchanged.
  An array that an app copied from them before an attach does not hold the pieces.

### Removed

### Fixed

- The block and blur boxes of a memorisation mask have one height in a printed line: the
  top and the bottom of the tallest ink of the line's words.
## [0.9.1] - 2026-11-23

### Fixed
- A pinch or a step on a page dressed in a border lands on the new layout's resting scale. The
  printed page rests shrunk so its border fits across the width, and a reflowed page rests at
  scale 1 because its rows are narrowed instead. The zoom control kept the view's scale across
  the relayout, so a pinch in drew the reflowed page narrower than the screen and a pinch out
  cut the printed page's border off (page 584: scale 0.708 carried into a layout that rests at
  1, and back). The view now keeps its size against the width the page spans. An undressed
  page rests at scale 1 in every layout and is unchanged.
- `QvpCanvasController` under `hostScrolls` fits the view once more when a pinch ends, so a
  pinch lands where a step button does. The last frame of a pinch could be held against a
  canvas the host had not yet resized for the new layout.
- `QvpCanvasController` under `hostScrolls` paints everything the canvas shows while a pinch
  runs. The band a pinch paints was held to the scaled content from its origin, so on a page
  dressed in a border, which rests shrunk with its border's top above that origin, the
  border's top and the page's bottom went unpainted until the fingers lifted. The band is now
  held to the canvas's rows instead; an undressed page at rest gets the band it had.

## [0.9.0] - 2026-11-22

### Added
- QvpKit: `QvpPageView.baseSpec` is public: the spec before the reader's zoom, which
  `layoutLineSpacingToFill`, `layoutWastedFraction` and `layoutPrintedHeight` measure.
  `QvpPassageWord.wordKey`, as Kotlin's.
- `qvp_layout_ink_band` picks the band of a laid-out page that a host keeps drawn: the whole
  page when it fits, otherwise two screens around the reader. The band's top moves in steps,
  so a pan inside one step redraws nothing. The band is in layout px, ready for
  `qvp_layout_draw_list`. Its two limits are in viewport px: `max_height` (0 takes the new
  `QVP_DEFAULT_MAX_INK_HEIGHT`, 4096), which no band passes, and `max_pixels`, a pixel budget
  (0 is no limit), which shrinks the band from two screens to no less than one. With no
  screen (no scale, no viewport height, or a non-finite scale, height or offset) the band is
  the whole page, however tall. A dressed page's dress overflow, and half the border's stroke
  past it, counts against both limits, rounded up to whole viewport px plus one for the
  antialiased edge. Its band is the dressed box when that fits. When neither the dressed box
  nor the bare page fits, it is the bare page's band. When only the bare page fits, it steps on
  whole viewport px, and under a screen taller than the ceiling it is the ceiling tall, holding
  the bare page whole and as much border above it as fits. That is a deliberate choice: the
  views used to cut the page's bottom rows there, and now the page's ink stays whole and the
  top of the border is clipped as needed. iOS rounds that top to whole points, so up to 2 more
  device rows of the border can be clipped there. With no screen it is the whole dressed box (#182). Bound as
  `layoutInkBand` in JavaScript, Kotlin, Dart and Swift. React Native calls it through the
  Kotlin view. `conformance/scenarios/ink-band.json` holds the engine's answers for a bare and
  a dressed page, and the web, Kotlin, Dart and Swift tests replay them (#134).
- QvpKit: `QvpPageView.reflowBreaks` and `QvpPageView.onZoomChanged`, as on Android;
  `Target(parsing:page:)`, which returns nil for a key that `Target.parse` stops the program
  on; `QvpPassageLayout.draw(in:pages:x:y:)`, which fills a passage into a `CGContext`, as
  Kotlin's `QvpPassageLayout.draw`; and `QvpDefaults.decimal`, every default by its camelCase
  name, as Kotlin's `QvpDefaults.decimal`. The React Native module uses all five.
  `Target.parse` and `Target(parsing:)` read a key's numbers as ASCII digits that fit an
  Int32, as Kotlin does: `line:٧` and `2:99999999999999999999` are no keys, and the React
  Native module reads them as an empty word list, as on Android.

### Changed
- `layoutPrintedHeight` on a page dressed in a border answers the height of the whole page,
  border included: the dressed box fitted to the viewport width, as `dressView` at scale 0
  fits it. That is the height a host that scrolls the page gives its canvas, so a host can
  plan a box for a bordered page before it sizes the canvas. With no padding the height is in
  proportion to the width. An undressed page answers `contentH` as before.
- Fill-height on a page dressed in a border fills the viewport with the border included:
  `dressView(0, viewportW).height` is `viewportH`. Before, the text filled the viewport and the
  border reached past it above and below. `layoutLineSpacingToFill` answers the same leading.
- A printed layout of a dressed page narrows `cropLeft` and `cropRight` where a medallion
  reaches past them, so the crop never cuts into a medallion. A medallion stays centred on
  its printed ring. On page 50, four font markers reached about 1 unit past a crop measured
  from the words.
- `dress` and `undress` lay a printed page out again from its own spec, as they already did
  for a reflowed page, because the crop and the fill now depend on the dress.
- The Android `QvpPageView`, the Flutter `QvpPageView`, the iOS `QvpPageView` and the web
  `CanvasRenderer` ask the engine for their band of ink. Each had its own copy of the
  arithmetic, and the copies did not agree (#134):
  - Android drew a printed page as a band. It now draws any page whole when the page fits the
    ceiling and the ink budget, as it already did for a reflowed page. Its band no longer
    passes the ceiling on a screen taller than 4096 px. The ink budget now limits the band as
    well as the whole page, down to one screen and never below.
  - Flutter measured the 4096 ceiling in layout px. It now measures it in viewport px, so a
    magnified page bands once it is taller than 4096 px on the screen. At a view scale of 1
    nothing changes.
  - The web band now stays under the tallest canvas a browser makes, and under the ink budget
    down to one screen.
  - iOS drew a printed page as a band one screen tall, from the top of the page. It now draws
    any page whole when the page fits 16384 bitmap rows and the ink budget, and a magnified
    printed page too tall for them as a band around the reader. A dressed page's bitmap is
    the engine's band, which holds the border, so the view no longer adds the overflow
    itself (#182). On a screen taller than 16384 bitmap rows the view took the overflow off
    that limit, so a page that fitted it could be cut at the bottom; the page is now whole.
  - The SwiftUI `QvpPageCanvas` steps its band in half screens as before, but asks the
    engine for it, with a budget of two screens. A page that fits in two screens is now drawn
    whole, in a bitmap no taller than the band was. A canvas taller than 16384 bitmap rows
    over two screens gets a band held to 16384 rows. On a canvas an odd number of points tall,
    the band's top could fall on half a pixel at 3x, so the ink was drawn soft; a page that fits
    in two screens is now drawn whole on whole pixels.
- The dress overflow is no longer added to the band by the views (#182). On Android the
  ornament layer was the band plus the overflow, cut at the 4096-row ceiling and the ink
  budget, so the bottom of a border could go missing. It is now the engine's band, the same
  rows as the base ink, so on any screen under the ceiling the border on it is drawn whole. On
  a screen taller than the ceiling the layer is the ceiling tall, from the border's top. The
  web `CanvasRenderer`'s ornament layer is the
  engine's band too. On a screen whose device pixel ratio is not a whole number, such as
  1.5, the web border could be drawn a device pixel off the ink, since its layer was placed by
  rounding of its own. It now sits on the ink's pixels. On both, the base ink's bitmap is now
  the dressed band, a few rows taller than the bare band on a page that fits. A page whose
  dressed box is just over a limit its bare page fits under now bands, so a pan can redraw it;
  that costs time, not pixels. Flutter and React Native need no change.
- `QvpDressInfo.overflow` and its twins in every wrapper are documented in layout px, which
  is what the engine returns. The docs said viewport px (#182).

### Fixed
- A page dressed without a border no longer grows its dressed box to the whole printed page.
  The box is the laid-out page, so a crop is kept. Before, `dressView` at scale 0 shrank a
  cropped page to show the cut margins, by about 3.5% on page 50. A reflowed page dressed
  without a border is no longer pushed off to the left: on page 50 at zoom 1.8, `fitX` was
  −170 px.
- `QvpCanvasController.relayout()` under `hostScrolls` also fits the view again when the page
  is at rest. A crop, fill or box set after `page.dress(...)` moved a bordered page's fit, and
  the view stayed where the last `resetView()` left it.
- `QvpCanvasController.resetView()` takes up a layout the engine made for a dress, as
  `relayout()` does, and both page views key their draw lists on the layout. Before, a host
  that called only `resetView()` after a dress drew the ink with the old placements.
- A band of ink with less than 2 px of slack, from an ink budget of about one screen or a
  screen within 2 px of `max_height`, now follows the reader. Before, its top moved in steps
  of 1 px, more than half its slack, and the band could end up to 2 px short of the screen's
  edge (#134).
- The docs of the layout's fit (`fit_scale`, `fit_x`, `fit_y`) say what a reflowed page
  does. On a reflowed page `fit_scale` is 1 and the host scrolls the content. `fit_x`
  centres it across the viewport, and `fit_y` puts the top of the box at the top of the viewport.
  Before, `qvp.h`, the Rust docs, `docs/API.md` and the Kotlin, Swift, Dart and React Native docs
  said that the fit shrinks every page into the viewport and centres it. `qvp.h`, the Rust docs,
  `docs/API.md`, Kotlin and Swift also said that a printed page shrinks to the viewport
  height. It shrinks to fit both the width and the height. The wrapper docs now also say
  that on a dressed page the fit shows the content plus the dress overflow, and that
  `fit_x`, `fit_y` place the content's own origin. The docs of the dress overflow in
  Kotlin, Swift and Dart told a host to fit the overflow itself. The engine's fit holds it
  already. The iOS `resetView()` docs said that the view fits the content height.
||||||| parent of 0ae7bde (fix(ios): an out-of-range Int reaches the engine as the C ABI reads it, and the defaults table is whole)
||||||| parent of 3d4fb4c (fix(ios): an out-of-range Int reaches the engine as the C ABI reads it, and the defaults table is whole)
- QvpKit: an index or count out of range no longer stops the program. Every call passes
  an Int to the C ABI as the parameter's unsigned width, cut from the Int as JNI's casts cut
  a jint on Android, and the engine answers: `wordLabel(-1)` is "", `findWord(-1, …)` is -1,
  `unmaskNext(-1)` unhides every word. Before, `UInt32(i)` trapped on a negative or huge
  value, and `qvp.wordLabel(-1)` from React Native stopped the iOS app.
- The XCFramework's macOS slice holds arm64 and x86_64. A Flutter macOS release build is
  universal, and it failed to link against the arm64-only slice.

## [0.8.0] - 2026-11-04

### Added
- `QVP_DEFAULT_REFLOW_RELAX`, `QVP_DEFAULT_REFLOW_MAX_STRETCH` and `QVP_DEFAULT_SELECTION_PAD_X`
  in `qvp.h`, mirrored in every wrapper's defaults table (`QvpDefaults` in Kotlin, Swift and
  Dart, `DEFAULTS` in JavaScript and React Native). The page views pass the selection pad
  from the table and the reflow specs take their defaults from it, so no wrapper copies the
  numbers by hand. `scripts/check-parity.py` compares 29 defaults where it compared 26.
- Reflow can keep the print's line breaks with `QvpBreaks.printed`. Each line stays whole
  while its ink grows to fill the page width. `reflowMaxZoom` measures the widest row in this
  mode, and larger zooms clamp to it.

### Changed
- **Breaking.** Swift: `QvpOrnaments.find`, `QvpPage.dress` with a closed set and
  `QvpPassage.layout` on a closed passage stop the program with a fatal error that names the
  object, such as `QvpOrnaments is closed`. They returned nil, the same answer as a refused
  spec or no match. Check `isOpen` first where an object can close before its last call.
- CI builds the release XCFramework. `scripts/prepare-ios-release.sh` starts
  `prepare-ios-release.yml`, which builds it on macOS, attaches it to the draft release and
  pushes the commit that sets its URL, checksum and build commit in `Package.swift`.
  `release.yml` refuses a tag whose engine sources differ from that build commit.

### Removed
- **Breaking.** `QvpViewPolicy.minZoom`, `zoomedThreshold`, `swipeAxisRatio`,
  `swipeDistance`, `swipeVelocity`, `clampZoom(_:)` and `clampZoom(_:fit:)` are gone, because
  the engine decides each of them. Use `QvpZoom.isZoomed(_:fitScale:)`,
  `QvpViewPolicy.swipeDirection(translation:velocity:)`, and `clampZoom(_:fit:ceiling:)` or
  `QvpView.zoomAbout`. The floor of a pinch is the fitted page.

### Fixed
- The exact hit tests fill their hit with the core's conversion, as the gap-aware hit
  tests do. They are `qvp_hit_test_exact` and `qvp_hit_test_exact_view`, and `hitTestExact`
  and `hitTestExactView` in every wrapper. A hit on a decoration reports the line of the
  decoration's first path. It reported `QVP_NONE`: -1 in the wrappers, and `Int.MAX_VALUE`
  in Kotlin and in React Native on Android. A hit on the box of a word or a decoration,
  outside its ink, reports `is_exact` 0. It reported 1. `conformance/scenarios/hit.json`
  holds one point of each kind, and the web, Swift, Dart and Android tests replay it. The C
  ABI is unchanged.
- Swift: `QvpColor.parse` and `QvpColor.withAlpha` clamp a NaN alpha to 0, where they
  trapped.
- Every wrapper handles a freed object, a second free and a large array result the same way
  (`docs/API.md`, conventions). A call on a freed page, atlas, ornament set or passage throws
  an error with the object's name: a `StateError` in Dart in every build mode, where a debug
  assert stood before, a fatal error in Swift and a rejection in React Native. The Flutter
  native backend no longer passes a freed handle's null pointer to the engine. A second
  `free`, `close` or `dispose` does nothing, Flutter's `QvpPage.dispose` included, and the
  Kotlin handle is atomic, so two threads that close the same object free it once. Every
  array getter grows its buffer to the total the engine reports, where the Android bridge,
  the web wrapper and the Flutter backend stopped at fixed caps such as 64 line bands, 1,024
  highlight handles and a 256 KB scratch.
- Every pan, zoom and view computation in `QvpPageView` and `QvpPageCanvas` goes through the
  engine: a tap is inverted with `viewToLayout`, a magnifying pinch is placed by
  `QvpView.zoomAbout` with the fitted page as the floor and `maxZoom` as the ceiling, a drag
  by `QvpView.pan`, the zoomed line by `qvp_zoom_is_zoomed`, and the view a drag or a pinch
  produces is held with `dressClamp`. A pinch follows the rule in `docs/API.md`, and in
  `QvpPageView` two fingers drag the page. A pinch that ends while the reader selects no
  longer leaves the one-finger drag switched off. `zoomSpec` keeps the host's reflow knobs on
  the printed page. The tests replay `conformance/scenarios/zoom.json`.

## [0.7.0] - 2026-10-14

### Added
- Dress: `QvpOrnaments` loads an ornament set, and `QvpPage.dress`, `undress`, `dressInfo`,
  `dressGeometry` and `dressRevision` bind the engine's dress. `QvpPageView` and
  `QvpPageCanvas` paint the ornament layer behind the ink, fit the border and keep it on
  screen when the page scrolls. The demo has a dress sheet.
- `QvpPassageWord.wordX0` to `wordY1`: the box of the word alone, without its signs. The word that
  closes an ayah leaves its medallion out, so an underline under it stops at the word.

### Fixed
- `QvpViewPolicy.clampZoom(_:fit:ceiling:)`, the magnify pinch's ceiling, is applied by the
  engine (`qvp_view_zoom_about`) rather than by the policy's own arithmetic. A ceiling of 0 or
  less is now the engine's own ceiling; a ceiling under the fitted page is still the fitted
  page.
- The engine's passage layout: a cut row with no room for one word, the ellipsis and the
  medallion shrinks the scale rather than placing them outside the layout. The conformance
  replay has 58 cases, from 52.

## [0.6.1] - 2026-10-12

### Fixed
- A passage that runs from page 2 into page 3 draws every word at one size. Page 2 prints its
  words about 20% smaller than page 3, and the passage drew each word at its own page's size, so
  its words came out at two sizes. Its line spacing, the median over its words, also jumped by
  about 20% when the words of page 3 became the majority. Now every word has the size of the
  passage's first word: a word of a page printed at another size is resized (its placement has
  `kx = ky ≠ 1`), and the line spacing is that of the first word's size, however many ayahs
  follow. A passage of pages that print at one size lays out as before. `web/lite-passage.mjs`
  follows the engine, and its `draw` now applies `ky`.

## [0.6.0] - 2026-10-08

### Added
- Justified passages: `Align::Justified` (`QVP_ALIGN_JUSTIFIED`, QvpKit `.justified`, `'justified'`
  in `web/lite-passage.mjs`). Every row but the last opens its word gaps, in equal shares, until
  it reaches both edges, by at most `max_stretch` times the passage's usual air between two words
  (2 by default). Two words the print draws as one piece of calligraphy keep their distance.
  What a row has left over is split between its two sides, so the last row, the cut row with its
  ellipsis, a one-word row and a capped row are centred.
- A surah's basmalah as a passage: `Passage::load_basmalah`, `qvp_passage_load_basmalah`, QvpKit
  `QvpPassage(basmalahOf:pages:)`. It loads from the page that prints it and lays out like any
  passage, on one row, with no ayahs and no words; its line spacing is its page's, so a host sizes
  it by the printed line as it does an ayah. Surahs 1 and 9 fail the load. The other wrappers
  bind it with passages (issue #102).
- `conformance/scenarios/passage.json`: two justified specs on every range, and the basmalahs of
  surahs 2 and 114. QvpKit replays all 52 cases, `web/lite-passage.mjs` the 36 it supports.

### Changed
- C ABI: `QvpPassageSpec` gains a last field, `float max_stretch` (0 = the default, negative = no
  cap), and grows from 28 to 32 bytes. A C host that declares the struct itself must add it.

## [0.5.0] - 2026-10-08

### Added
- `QvpCanvasController.reflowFill` (iOS): how the rows of a page the reader zoomed into fill
  the width, `centred` (the default), `justified` or `ragged`.
- `QvpCanvasController.reflowMaxStretch` (iOS): how far a justified row's gaps may open, as a
  multiple of the page's usual air between two words (2 by default, negative for no cap).

### Changed
- Under `justified`, a row that cannot reach both margins is centred instead of starting at
  the right margin: the last row of a block, a single word, or a row whose gaps would have to
  stretch past `max_stretch`. Hung off the right margin, it read as a ragged column.
- The reflow knobs of `QvpLayoutSpec` are read on a printed page too (`reflow_zoom` 0): they
  are what the zoom control reflows the page with. A C host that zeroes the spec and pinches
  now reflows ragged (fill 0), greedy (breaks 0) and with printed gaps (gaps 0); 255, 255 and 1
  ask for the engine's defaults, which every wrapper already writes.

### Fixed
- On a reflowed row, a medallion is centred between the word it closes and the next one with
  the signs each carries, such as the quarter star (۞) that opens the next ayah. Measured on the
  letters alone, it sat against the star with the space on its other side.
- A pinch keeps the host's fill, breaks and gaps from the first step. The C layer dropped the
  reflow knobs while `reflow_zoom` was 0, so the layout the zoom control made inside a pinch
  always took the engine's defaults.
- `QvpPage.zoomSpec` (iOS) keeps the host's reflow knobs and sets only the zoom, on the printed
  page too. It rebuilt the reflow from the zoom and three spacing knobs, and dropped it at the
  printed size.

## [0.4.0] - 2026-10-07

- `QvpPassage`: a range of complete ayahs laid out on rows away from its page, from the
  outlines of its pages, with `QvpPassageSpec` and `QvpPassageLayout`. A row limit cuts it
  after a whole word, with room for the host's ellipsis and, when asked, the last ayah's
  medallion after it. The pages can close after the passage is made.

## [0.3.1] - 2026-10-05

- `QvpPageCache.setCurrentPage(_:span:)`: a host showing several pages at once says how many,
  and the cache keeps the screen before, the screen itself and the screen after loaded and
  safe from eviction — six pages for a two-page spread — so a swipe never lands on a blank
  half. The default span of 1 is the page and its two neighbors, as before.
- `maxZoom` on `QvpCanvasController` and `QvpPageView`: a host lowers the ceiling the
  magnifying glass is clamped to, for furniture of its own that scales with the glass.
  `QvpViewPolicy.clampZoom(_:fit:ceiling:)` is the clamp. `peekScale` on both: how far the
  glass is over the fitted page — 1 at rest and in every mode but `.magnify`.
- `QvpPageCanvas` adds a reveal to its cached ink instead of drawing the page again, and reads
  the engine clock, the styled paths and the highlight and mask boxes once per frame rather
  than once per canvas.
- Fixed: `QvpPageCanvas` draws a page taller than Core Animation's 8,192-px layer limit as a
  stack of canvases, each under it and cut on a whole pixel, so a reflowed page at its top
  step no longer goes soft.
- Fixed: `QvpPageCanvas` draws its cached ink at the bitmap's own size, so rows down the page
  are no longer blended with their neighbours.

## [0.3.0] - 2026-09-21

- Engine 0.3.0: the reader's zoom control (`zoomPinch`, `zoomToStep`, and the mode, spec,
  carried, at-step and is-zoomed calls), a page reflowed onto rows of the screen's own width
  when the reader zooms in, `layoutDrawList`, `layoutPrintedHeight` and `sidewaysDrag`, and the `surahFrames` and `bannerZoom` layout knobs.
- `surahHeaders` and `surahHeadersView`: the box a surah frame fills and the title ink
  inside it, for a host that draws its own frame.
- `QvpCanvasController.printedPitch`, what a printed row is worth in the canvas's box, and
  `printedHeight(forWidth:)`, the page's printed height for a width with the controller's own
  knobs.
- The demo draws a reflowed page, caches the ink as a band of the page rather than redrawing
  on every scroll event, and turns one page per swipe.
- Fixed: `QvpCanvasController` under `hostScrolls` measures the layout in `hostViewportHeight`,
  never in its own canvas, and no longer shrinks or centres a printed page too tall for that
  box. Both knobs lay the page out again when set, and the band a pinch paints follows the
  view transform.
- Fixed: `QvpCanvasController.zoomSteps` is empty until the canvas has a size, as
  `QvpPageView.zoomSteps` already was.
- Fixed: the demo builds again after the naming standard's renames.

## [0.2.2] - 2026-09-14

- QvpKit can be installed from the repository as a remote Swift package. SwiftPM downloads
  the release XCFramework and verifies its checksum.

## [0.2.0] - 2026-09-13

- ABI 0.2: the header and every wrapper follow the naming standard (hit tests, rectangles,
  verbs, discriminators, full words, layout, one-byte booleans, the engine/format version split).
  No alias is kept; the old → new table is in the root `CHANGELOG.md` and `docs/API-PARITY.md`.

## [0.1.1] - 2026-09-13

- Layout: leading only opens up; the printed line spacing is the floor.

## [0.1.0] - 2026-09-09

- First release.
