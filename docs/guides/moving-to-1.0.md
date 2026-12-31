# Moving from 0.15 to 1.0

**Changes with no compile error. Read these first: an app looks or answers differently.**

1. **`word.text` has a new content under the same name.** In 0.15 it was the word in standard
   Unicode with its signs. In 1.0 it is the word without signs in the encoding of the KFGQPC
   font, as [quran-text](https://github.com/quran-ws/quran-text) writes it. It draws right only
   with that font (UthmanicHafs). Check every place that reads it.

   | you want | use |
   |---|---|
   | a label, a list, a dictionary key | `word.textStandard` (`page.wordTextStandard(i)`) |
   | text to copy or share | `page.text(target)` or `page.selectionText()`: as before, standard Unicode with the waqf and sajdah signs |
   | text to draw with the KFGQPC font | `word.text`, or `page.text(target, {standard: false})` with every sign |

   A word holds no sign. `page.text` joins them for you; by hand, it is the word and then its
   signs:

   ```js
   const signs = page.wordSigns(i).filter(s => s.kind === 'waqf' || s.kind === 'sajdah')
   const copied = page.wordTextStandard(i) + signs.map(s => s.sign).join('')
   ```

   `text` and `selectionText` join the division sign (U+06DE) and the sajdah line (U+06E4) only
   with `standard: false`. `page.wordSigns(i)` always gives every sign of a word.

2. **Flutter page view defaults.** `QvpPageView` now starts like the views of Android and iOS: no
   padding, no width cap, no shadow, a transparent paper.

   ```dart
   // before: the look came from the defaults
   QvpPageView(page: page)
   // 1.0: the same look
   QvpPageView(
     page: page,
     layout: const QvpViewLayout(
       padTop: 24, padBottom: 24, padSide: 16, maxAspectSlack: QvpDefaults.aspectSlack),
     paper: const Color(0xfffffdf7),
     paperShadow: true,
   )
   ```

3. **The border of a dressed page, and `gapY`.** With the page files you already have, a border
   stands where 0.15.0 put it, and you change nothing. With 1.0 page files, which state the blank
   of their mushaf, the border hugs the writing: the new option `gapY` is 0 by default, which
   means the mushaf's own air. `gapY: 12` (the value of `gap`) gives the same air above the text
   as beside it, but no option puts a border on a 1.0 page file exactly where 0.15.0 put it. To
   keep that placement, keep the page files you have. With `gapY` 0, enlarged text stands as far
   from the border above and below as beside it; a `gapY` of your own is kept at every size.

4. **Colours and targets are read strictly.** A string that is not a colour or a target is now an
   error. Before, it was read as some other value or selected nothing.

   | before | 1.0 |
   |---|---|
   | `'red'`, `'1a73e8'`, `'#12345'` | `'#rgb'`, `'#rgba'`, `'#rrggbb'` or `'#rrggbbaa'` |
   | a key such as `'line:256'` or `'2:255:x'` | `'page'`, `'2:255'`, `'2:255:3'`, `'2:255-257'`, `'line:7'`, `'surah:2'`, each number one its field holds |

5. **The band follows every selection.** Once the reader has selected on a page view (Android,
   iOS, Flutter), `page.select` and `page.clearSelection` from your code move and remove the
   band too. Before, only the view's own gesture drew it.

6. **The page label of a screen reader.** Flutter's was `Quran Mushaf page 42` and is now
   `Mushaf page 42`; a UI test that looks for the old text must change. The Android and iOS
   views had no label and now have this one.

7. **Pages 1 and 2 in a page frame.** They were set by their own short lines at the printed size,
   high in the frame, with the printed gap under the surah name. They now stand in the middle of
   the frame at a bigger size, one scale for both, and the frame is that of page 3, so page 1's
   border is not where 0.15.0 put it. With the style's `opening-<style>.qvo` added to the ornament
   set they wear the print's decorated frame instead. `lineDy` alone no longer maps a line of
   these two pages in a frame: use `layoutPlacements()[line]`. A page with no frame is as before.

**Changes that the compiler or an exception shows.**

| where | before | 1.0 |
|---|---|---|
| words sidecar | `NNN.words.json`, `page.attachWords(json)`, `page.hasForm(form)`, React Native `wordsUri` | removed: the page file holds both texts, the signs and the searched form. Delete the file and the call |
| word forms | `page.wordForm(i, form)` | `page.wordText(i)` (KFGQPC), `page.wordTextStandard(i)`, `page.wordSigns(i)`. `rasm_imlai` and `rasm` are no longer in the page data |
| text of a target | `page.text(target, {form, wordSep, lineSep})` | `page.text(target, {standard, signs, wordSep, lineSep})`, both true when left out. Flutter: the target is now required |
| selected text | `page.selectionText(form, citation)` | `page.selectionText({standard, signs, citation})`; Kotlin, Swift and Dart use named arguments |
| search | `page.search(query, {form, …})` | `page.search(query, {…})`: there is no form to choose |
| page files | format 1 | format 2: an engine of 1.0 refuses a page file of 0.x with an error that says so. Take the page files of the 1.0 data release |
| C | `qvp_word_form`, `qvp_attach_words`, `qvp_has_form`, `form` of `qvp_text`, `qvp_search`, `qvp_selection_text` | `qvp_word_text_standard`, `qvp_word_signs`, `qvp_path_sign`; `standard` and `signs`; `qvp_path_letter` has a new `out_sign`; `QvpHit` and `QvpLetterHit` have a `sign` |
| Swift passage | `layout.draw(in: ctx, pages: pages)` | `try layout.draw(in: ctx, pages: pages)` |
| Swift view and canvas | `let t = view.lineTransform(line)` | `guard let t = view.lineTransform(line) else { return }`: nil on a reflowed page |
| Swift tajweed | `scheme.header?.name` | `scheme.header.name`; `QvpTajweed(bytes:)` throws for a header it cannot read |
| tajweed classes, web and React Native | `c.rgba` (number), `c.color` (string) | `c.color` is the number; the file's string is in `header.classes[i].color` |
| tajweed legend, web and React Native | `header.legend[i].color` (string) | `legend[i].color` (number); `header.legend` keeps the string |
| tajweed, Swift | `TajweedClass.color: String`, `TajweedHeader: Decodable` | `color: UInt32` (0xRRGGBBAA), `index`; `TajweedHeader` is what the engine reads, decode `headerJson` for the rest |
| load errors | `qvp_page_load failed (not a QVP1 file?)` | `qvp_page_load failed: not this kind of file`: do not match the old text |
| C | `uint16_t` surah, ayah, word and page parameters | `uint32_t`: a plain C call compiles as before; change the type of a function pointer or a foreign binding |

`@quran.ws/engine/lite` draws its highlight band in the engine's colour (`#d6a3264d`), not
`#bedbfa`; pass `band` to keep the old one.

**Signs beside a word.** A sign is addressed by its word and its index in `wordSigns`
(`Sel.wordSign`, `page.pathSign`, the `sign` of a hit). A hit on a sign drawn outside its word,
such as the division rosette, now gives that word. A tajweed scheme does not colour a sign
that stands after its word.

**Text of 1405.** The text of 39 words of `hafs-kfgqpc-1405` now has the small maddah and
the sajdah sign that the mushaf draws, as quran-text writes them.

**Ornament style ids.** Ornament sets built from `quran-assets` 0.2.0 name a style by its mushaf,
such as `hafs-kfgqpc-1441` or `qalun-kfgqpc-1441`, where earlier sets had `mushaf-hafs-1441` and
`mushaf-qalon`. `find` and `dress` take either id with either set. `set.list` and `set.styles()`
give the ids that the file holds, so code that compares them with a fixed string needs the new id.

The other breaking changes, the names among them, are in ["Other breaking changes"](#other-breaking-changes).

## Other breaking changes

- **Breaking: names.** 1.0 has these new names, with no alias for the old ones. To move from 0.x,
  replace each name in the left column with the name in the right column.

  | before | 1.0 |
  |---|---|
  | C `qvp_unmask` | `qvp_mask_remove` |
  | `page.unmask()` (web, Kotlin, Swift, Dart, React Native) | `page.removeMask()` |
  | Rust `Page::unmask` | `Page::remove_mask` |
  | `ms`, the transition time: web, Dart and React Native options and arguments | `transitionMs` |
  | C `qvp_mask_transition(page, ms)`, the parameter name | `transition_ms` |
  | Dart `layoutRowWords`, `layoutWordRow` | `rowWords`, `wordRow` |
  | `QvpGrid.lines` (C), `grid.lines` (wrappers), Rust `Grid::lines` | `n_lines`, `nLines` |
  | theme `numeral`, `headers` | `ayah_number` / `ayahNumber`, `surah_header` / `surahHeader` |
  | ayah mark `numeral_path` / `numeralPath` | `ayah_number_path` / `ayahNumberPath` |
  | surah `has_banner` / `hasBanner` | `has_surah_header` / `hasSurahHeader` |
  | surah `banner_decoration` / `bannerDecoration` | `surah_header_decoration` / `surahHeaderDecoration` |
  | layout `surah_frames` / `surahFrames` | `surah_header_frames` / `surahHeaderFrames` |
  | line `centre` | `center` |
  | reflow fill `centred` (`Fill::Centred`, `QvpFill.CENTRED`, `.centred`) | `centered` (`Fill::Centered`, `CENTERED`, `.centered`); `'centred'` is no longer accepted |
  | Rust `Page::line_centre`, `slot_centre` | `line_center`, `slot_center` |
  | atlas JSON, surah key `"n"` | `"number"`; `"n"` is still written, deprecated, through 1.x |
- **Breaking: errors instead of silent defaults.** To move from 0.x, check these calls.
  - An unknown name is an error. Before, `division` answered
    with the juz, and `mask`, `highlight` and `reflow.fill` took their default.
  - A colour string must be `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`, and a target string a
    valid target. React Native checks both in JavaScript.
  - A surah, ayah, word or page number out of range finds nothing. Before, it was cut to 16 bits
    and could find another word. In C, those parameters are now `uint32_t`.
  - A dress that names a style the set does not have, or a number below zero in Kotlin, Swift or
    Dart, is refused whole. Before, that ornament was left off and the rest applied.
  - A passage draw call with a page missing fails and draws nothing. Before, Android, iOS and
    Flutter left out the words of that page. In Swift, `QvpPassageLayout.draw` now `throws`.
  - `lineTransform` (web, Swift; `lineMatrix` in Kotlin) fails on a reflowed page. In Swift it
    returns an optional.
  - Swift: `QvpTajweed.header` is not optional, and `init` throws for a header it cannot read.
- **Breaking: page views.** Flutter's `QvpPageView` starts with no padding, no width cap, no
  shadow and a transparent paper, like the views of Android and iOS. "Moving from 0.15 to 1.0"
  has the code that keeps the old look.
- **Breaking, C ABI and source.** `QvpLayoutSpec`, `QvpHitOptions`, `QvpHighlightStyle`,
  `QvpTheme`, `QvpDressSpec` and `QvpPassageSpec` start with a new field, `uint32_t
  struct_size`. Set it to `sizeof` the struct, also on the `out` of `qvp_zoom_spec`. A later
  version can then add an option at the end and keep older callers. The engine refuses a struct
  with no size. The wrappers set the field, so their APIs do not change.

The [changelog](../../CHANGELOG.md) lists every change of the release.
