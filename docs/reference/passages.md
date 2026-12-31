# Passages

A passage is a range of complete ayahs shown away from its page: a card, a tooltip, a list
row. Each word keeps its outline and goes with its signs: a medallion and a sajdah sign with
the word that closes their ayah, a division mark with the word that it opens, and a sajdah line
with the words under it. The words move onto rows of the width the app asks for; the rows are
balanced, and the gaps stretch only when a row is justified. Bound in QvpKit, in `qvp.js`, in the
Android SDK and in the Flutter plugin; React Native shows one as `<QvpPassageView />`, laid out and
drawn natively ([API parity](../internals/api-parity.md)). Without Wasm, `@quran.ws/engine/lite/passage` is the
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
  passage. It takes the set and the spec of `page.dress` ([Dress](ornaments.md)). It uses only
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
  letter selectors, [Letters](letters.md)), draw the passage with the pages it was loaded from, each
  with its letter layer and its rules. `passage.styledDrawList(pages)` (`qvp_passage_styled_draw_list`)
  is the draw list as those pages style it now: a joined outline whose letters differ in colour
  is listed as its pieces, as the page's own draw list lists them. Fill each path in its page's
  colour, `page.colors()`. The passage then shows what the page shows, highlights and masks
  included, so give it pages that carry only the rules the passage needs.

## A card and an export

An ayah as a card with a colour of its own and its medallion, then the card as a PNG and the ayah as
an SVG document. React Native draws the card and exports the SVG; it has no PNG export.

<!-- snippet: web/snippets.mjs#passage -->
```js
// 2:255 as a card: the words of the ayah on rows of the card, with its medallion
page.style(Sel.word(page.findWord(2, 255, 1)), '#c62828', { layer: LAYER.THEME }) // a colour of your own
const passage = engine.loadPassage([page], 2, 255)
const layout = passage.layout({ width: 366, scale: 22 / passage.lineSpacing, keepAyahMark: true })
canvas.width = layout.width * 2
canvas.height = layout.height * 2
CanvasRenderer.drawPassage(canvas.getContext('2d'), layout, { [page.page]: page },
  { dpr: 2, draws: passage.styledDrawList([page]), ink: 'page' })
passage.free()
```
<!-- /snippet -->

<!-- snippet: web/snippets.mjs#export -->
```js
const png = await new Promise(done => canvas.toBlob(done, 'image/png')) // the card or the page on a canvas
const svg = page.cropSvg(T.ayah(2, 255)) // one ayah, as an SVG document
```
<!-- /snippet -->

<!-- snippet: android/PageActivity.kt#passage -->
```kotlin
// 2:255 as a card: the words of the ayah on rows of the card, with its medallion
page.style(Selector.word(page.findWord(2, 255, 1)), QvpColor.parse("#c62828")) // a colour of your own
val passage = QvpPassage.load(listOf(page), 2, 255)
val layout = passage.layout(QvpPassageSpec(width = 366f, scale = 22 / passage.lineSpacing, keepAyahMark = true))!!
val card = Bitmap.createBitmap(layout.width.toInt() + 1, layout.height.toInt() + 1, Bitmap.Config.ARGB_8888)
layout.draw(Canvas(card), mapOf(page.pageNo to page), Paint(Paint.ANTI_ALIAS_FLAG),
    draws = passage.styledDrawList(listOf(page)), pageColors = true)
passage.close()
```
<!-- /snippet -->

<!-- snippet: android/PageActivity.kt#export -->
```kotlin
card.compress(Bitmap.CompressFormat.PNG, 100, out) // the card as a PNG
return page.cropSvg(Target.ayah(2, 255)) // one ayah, as an SVG document
```
<!-- /snippet -->

<!-- snippet: ios/PageViewController.swift#passage -->
```swift
// 2:255 as a card: the words of the ayah on rows of the card, with its medallion
page.style(Selector.word(page.findWord(2, 255, 1)), 0xc62828ff) // a colour of your own
let passage = try QvpPassage(pages: [page], surah: 2, from: 255)
let layout = passage.layout(QvpPassageSpec(width: 366, scale: 22 / passage.lineSpacing, keepAyahMark: true))!
let size = CGSize(width: CGFloat(layout.width), height: CGFloat(layout.height))
let card = UIGraphicsImageRenderer(size: size).image { context in
    try? layout.draw(in: context.cgContext, pages: [page.pageNo: page],
                     draws: passage.styledDrawList(pages: [page]), pageColors: true)
}
```
<!-- /snippet -->

<!-- snippet: ios/PageViewController.swift#export -->
```swift
let png = card.pngData() // the card as a PNG
let svg = page.cropSvg(Target.ayah(2, 255)) // one ayah, as an SVG document
```
<!-- /snippet -->

<!-- snippet: flutter/page.dart#passage -->
```dart
// 2:255 as a card: the words of the ayah on rows of the card, with its medallion
page.style(
  Sel.word(page.findWord(2, 255, 1)),
  '#c62828',
); // a colour of your own
final passage = QvpPassage.load([page], 2, 255);
final layout = passage.layout(
  QvpPassageSpec(
    width: 366,
    scale: 22 / passage.lineSpacing,
    keepAyahMark: true,
  ),
)!;
final recorder = ui.PictureRecorder();
paintPassage(
  Canvas(recorder),
  layout,
  {page.page: page},
  const Color(0xff231f20),
  draws: passage.styledDrawList([page]),
  pageColors: true,
);
final card = await recorder.endRecording().toImage(
  layout.width.ceil(),
  layout.height.ceil(),
);
passage.close();
```
<!-- /snippet -->

<!-- snippet: flutter/page.dart#export -->
```dart
final png = await card.toByteData(format: ui.ImageByteFormat.png); // the card
final svg = page.cropSvg(T.ayah(2, 255)); // one ayah, as an SVG document
```
<!-- /snippet -->

<!-- snippet: react-native/Page.tsx#passage -->
```tsx
import { QvpPassageView } from '@quran.ws/qvp-react-native';

// 2:255 as a card: the words of the ayah on rows of the card's width, with its medallion
export const AyahCard = () => (
  <QvpPassageView pageUris={['asset://pages/042.qvp']} surah={2} from={255}
    lineHeight={44} ink="#3b2f1e" paperColor="#fbf5e6" />
);
```
<!-- /snippet -->

<!-- snippet: react-native/Page.tsx#export -->
```tsx
// One ayah as an SVG document, from a page view that shows it.
export function useAyahSvg() {
  const view = useRef<QvpPageViewHandle>(null);
  const svg = () => view.current?.cropSvg(T.ayah(2, 255));
  return { view, svg };
}
```
<!-- /snippet -->
