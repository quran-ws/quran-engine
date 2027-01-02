# Changelog

All notable changes to the engine and its packages. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow
`docs/standards/VERSIONING.md`. Every package shares the version listed here.

## [Unreleased]

## [1.1.0] - 2027-01-02

### Upgrading from 1.0

**The web, Android, iOS, Flutter, React Native and C APIs need no code change.** No symbol is
removed or renamed, and no struct crosses the C ABI by value. `QvpLayoutSpec` grows from 80 to
84 bytes; the engine reads and writes as many bytes as `struct_size` states. What looks different:
an enlarged page leaves out its surround (`keepSurround` restores it), and with `data-v1.2.0` a few
things on a dressed page move or change size ("Changed" and "Data" below). Code of your own that
implements the Dart `QvpPage` class must add the optional `atlas` parameter of `pageLabel`.

**The Rust crates break at source level.** `docs/standards/VERSIONING.md` keeps the Rust API of
the `qvp-*` crates outside the 1.0 promise. These public structs have new fields:

| crate | struct | new fields |
|---|---|---|
| `qvp-format` | `PageData` | `riwayah`, `mark_hands` |
| `qvp-format` | `Ornament` | `opening_inks`, `ring_scale` |
| `qvp-format` | `Border` | `left_mirrored`, `own_lettering`, `printed`, `tall` |
| `qvp-format` | `MarginFrame` | `boxed`, `own_lettering`, `plate`, `window` |
| `qvp-format` | `Lettering` | `head_pages`, `head_surahs`, `mark_digits`, `mark_down`, `name_places`, `riwayah_names`, `variants` |
| `qvp-core` | `LayoutSpec` | `keep_surround` |

Code that writes one of them with every field listed stops with `error[E0063]: missing fields`.
Add the new fields, or end the literal with `..Default::default()` (every struct here but `PageData` and `Ornament` has
`Default`).

`cargo install qvp-convert@1.0.2` without `--locked` now fails with that error: it takes
`qvp-format` 1.1.0 under the 1.0.2 tool. Run `cargo install qvp-convert` for the new version, or
`cargo install qvp-convert@1.0.2 --locked` for the old one. A project that uses the 1.0.2
`qvp-convert` library keeps `qvp-format` at 1.0.2 in its `Cargo.lock`
(`cargo update -p qvp-format --precise 1.0.2`). `qvp-core` and `qvp-ffi` 1.0.2 build with
`qvp-format` 1.1.0.

From 1.1.0 each `qvp-*` crate names the others with an exact version, so a later release cannot
do the same to a 1.1.0 tool.

### Running heads and frames

- **Side marks as the 1405 print draws them.** Some of its marks have a mirrored ornament, each end
  of a juz or hizb mark on its own. Its page files now say which, and the engine mirrors them on
  the printed layout under that print's own side mark. `qvp-convert` takes the list as
  `--mark-hands`.
- **Correction: the prints of the 1405 AH family draw their own letters.** In `data-v1.1.0` their
  side marks and heads were drawn with the letters of 1441 AH. Each print now has its own, and the
  ornament archive is refused where prints that write differently have one label file, but for the
  prints named in the next line.
- **Until ornaments 0.4.0, four styles write in another print's letters,** as in `data-v1.1.0`:
  the side marks and heads of `hafs-kfgqpc-1414`, `hafs-kfgqpc-1440-large` and
  `hafs-kfgqpc-1443-premium` are those of 1441 AH, and `susi-kfgqpc-1437` takes the writing of
  `duri-kfgqpc-1443`, whose heads and page numbers are those of 1441 AH.
- **Correction: the running head has no surah number inside a print's frame.** No print writes
  one beside the name. `surah_number` still draws one on a page with no frame.
- **The labels of the 1405 AH print stand where its printed pages have them:** the sizes and
  places of the head names, the page number and the side marks, and a sajdah box alone below the
  quarter on pages 309, 334 and 379. Its page files count two marks there.
- **A page keeps room for side marks as wide as the print draws them.** The medallions of 1405 AH
  are wider than those of 1441 AH, and with no side frame they reached past the room kept for them.
- **Each riwayah has the side texts of its prints alone.** A saktah is set beside five ayahs of
  Hafs, beside 69:28 alone of Shu'bah, and beside none of Warsh, Qalun, Duri or Susi, whatever
  lettering is worn. Warsh and Qalun say the quarter's word at the third quarter, Qalun names the
  hizb where a juz begins, and Duri and Susi have no quarter marks (their prints mark eighths,
  which no page file states).
- **Correction: a sajdah beside a quarter is no longer lost.** The print of 1405 AH has no one box
  for the two and sets a sajdah box below the quarter's (pages 309, 334 and 379). Before, the
  engine drew the quarter alone. A lettering with one drawing for the two draws it as before.
- **Correction: the frame of a left page mirrors where its print's does.** On the pages of an even
  number, the frames of `hafs-kfgqpc-1441`, `hafs-kfgqpc-1443-premium`, `duri-kfgqpc-1443` and
  `susi-kfgqpc-1437` are the mirror image of the right page's, as printed. Before, both pages had
  the right page's frame. The writing does not move. This needs an ornament set that says so.

- **The names follow the text.** A page that states a riwayah takes the surah and juz names of its
  running head and plaques as that riwayah writes them, whatever frame it wears. A page that states
  none, like those of `data-v1.1.0`, takes the Hafs writing. Before, the frame's print decided.
- **A printed frame turns the rings its print turns.** At the print's own counts, the edges that
  the ornament set lists are drawn the other way round.
- **To draw the decorated opening pages,** an app adds `opening/opening-<style>.qvo` of the data
  package to its ornament set, for the style it wears: `hafs-kfgqpc-1441`, `hafs-kfgqpc-1405`,
  `hafs-kfgqpc-1405-coloured` or `hafs-kfgqpc-1414`. `ornaments.qvo` alone draws pages 1 and 2 in
  the ordinary border.
- **The demo draws its frames when a label file does not come,** and names the file in the console.
- **`data-v1.2.0`: each page file states its riwayah,** in a record among its strings. Engine 1.0,
  its web-lite reader too, opens the file as before. A page file that is cut or longer than its
  header says is refused. A tool that rewrites pages must keep the strings no table points at; the
  data packer refuses pages that lost them.
- A margin frame can carry the plate its print sets a saktah in. The converter takes it from
  the catalogue record of form `saktah-plate`; 1.0 and 1.1.0 readers step over it. No set has
  one yet: the drawings are not in the catalogue.

### Data

- **`data-v1.2.0` is built from quran-svg-elements v5.0.2.** In `hafs-kfgqpc-1405` a haa in the
  open form has its whole stroke (before, the letter before it held part of it). Against
  `data-v1.1.0`, 602 of its 604 page files differ beyond the record they now carry, 534 letter
  layers differ beyond the page hash, and 227 surah names differ. The page files of
  `hafs-kfgqpc-1441` are those of `data-v1.1.0` but for the record, and its letter layers are the
  same bytes. Engine 1.0 reads both.
- **`data-v1.2.0`: white spots closed** where two shapes cross, in written ornaments (two Warsh
  running heads, the Qalun hizb heads, the name of surah 92) and in the surah name files and font
  of surah 92 in `hafs-kfgqpc-1441`.
- **`data-v1.2.0`: the ayah markers of `warsh-kfgqpc-1440` and `qalun-kfgqpc-1441` are redrawn**
  from their prints, at the same size and place. Their palette groups changed: `slot`, `ground`,
  `line`, `c1` and `c2` replace `slot`, `c1` to `c5` (Qalun: to `c3`) and `line`. A colour a
  reader set by part number on these two markers now falls on another part or on none. `ground` is
  the pale field inside the ring. Engine 1.0 draws them.
- **`data-v1.2.0`: ornament sets of the 1.1 converter.** The sets hold the windows of the side
  marks and the boxed marks of `hafs-kfgqpc-1405`. A 1.0 engine reads them and draws as before.

### What engine 1.0 does not show

An app on 1.0 opens every file of `data-v1.2.0` and draws the pages as before. It passes over the
new records, so:

- a print of the 1405 AH family dressed with its frame keeps the writing of 1441 AH, and has no
  mirrored side marks;
- the names in the running heads are those of the frame's print, not of the page's riwayah;
- every other item under "Running heads and frames" that is the engine's work needs 1.1.

The decorated pages 1 and 2 need the `opening/opening-<style>.qvo` file of the style added to the
ornament set.

### Not tested

With `data-v1.2.0`, on emulators and simulators only:

- **No physical device was used,** and TalkBack and VoiceOver were not heard.
- The native Android and React Native examples opened page 1, on the Android emulator and, for
  React Native, on the iOS simulator.

### Known

- In `hafs-kfgqpc-1441`, nine ayah markers stand 0.4 to 0.8 pt beside the print's place (pages
  129, 142, 176, 204, 264, 342, 348, 507 and 590).
- In `hafs-kfgqpc-1441`, the name of surah 92 as page 595 draws it has a small white spot where two
  strokes cross. The surah name files and the ornaments are corrected; the page is not.

Both faults are in the source drawings and go with the next source version.

### Changed

- **An enlarged page leaves out what stands around its text.** On a dressed page at a zoom above
  1, the border, the running heads, the side marks and the page number go, and the text takes the
  whole width with a margin of 4 % on each side. The page at zoom 1 is as before. To get the 1.0
  look back, set `keepSurround: true` in the layout spec or on the page view (C: `keep_surround = 1`).
  One exception to "a zero field of an option struct keeps the old behaviour": `keep_surround` is
  0 for an app built with a 1.0 header too, so that app gets the new look.
- The page views of Android, iOS, Flutter, React Native and web fade the surround out as the text
  grows, and back in as it returns. With reduced motion the change is at once.

- **A 1405 page moves a little with the 1405 lettering.** The lettering arrives with `data-v1.2.0`. With it, a dressed page of `hafs-kfgqpc-1405` draws its running
  heads, side marks and page number in the letters and places of its own print, and they need a
  different room around the text. The text size changes by up to 1.7 %, and words move by up to
  18 px on an 800 × 900 screen. To keep the 1.0 layout, name the earlier lettering in the dress
  spec: `lettering: "hafs-kfgqpc-1441"` (web, Flutter, React Native),
  `lettering = QvpOrnamentRef.Style("hafs-kfgqpc-1441")` (Android),
  `lettering: .style("hafs-kfgqpc-1441")` (iOS). The page then lays out as with the earlier set.
  A 1.0 engine needs no change.

- **The 1405 ayah medallion is 8 % smaller.** It gets the size its print has: 1.38 times the printed
  ring, where every scanned medallion had 1.5. The size arrives with `data-v1.2.0`, and the number inside keeps its size and place. To keep the 1.0 size, set
  `ayahMarkScale: 1.5` (C: `ayah_mark_scale = 1.5`). A 1.0 engine keeps drawing it at 1.5.
- **The 1441 ayah medallion is 9 % smaller.** It is 1.36 times the printed ring, as its print
  has it, and arrives with the same data release. The same option keeps the old size.
- **The running head sets names where the print has them.** On a page with several surahs, as 603
  and 604 of `hafs-kfgqpc-1405`, each name stands at the place the print gives it, and a page takes
  the drawing of a name that lists it. Both come with the lettering of `data-v1.2.0`. A 1.0
  engine reads those sets and places the names as before.
- **A page in the frame of its own print is drawn as printed.** Where a set states where a frame
  stands on the pages of its mushaf, such a page shows the print's counts of repeats, the frame
  and the surah header have the print's places around the text, and the whole page scales as one
  piece. A layout with `fill_height` still fills its box, with the counts that fit; so do enlarged
  text, another mushaf's page, other air around the text and another `page_frame_scale` or
  `line_spacing`. The sets of `hafs-kfgqpc-1405` and `hafs-kfgqpc-1441` state it; it arrives with `data-v1.2.0`, and a 1.0 engine draws as before. In the 1405H mushaf the frame around this
  engine's text is about 1 % taller against its width than the print's own, because the text block
  is; no letter is changed.
- **A page frame takes the height its drawing states.** The converter compares the frame's
  `viewBox` with its pieces put together at the printed counts, and the border's pieces are drawn
  that much taller or shorter wherever the counts are chosen to fit. With the drawings of
  `hafs-kfgqpc-1405` that the converter was written against, the frame is 0.34 % shorter than its
  pieces make it, and the green one 0.54 % shorter. It arrives with `data-v1.2.0`. A 1.0
  engine draws the pieces as before.
- **A dressed medallion follows the printed numeral.** Its slot goes on the numeral's centre,
  not on the centre of the printed ring's box. In the 1441H Hafs pages that box is centred 1.7 %
  of its height above the numeral, so the numeral sat low in every medallion. The medallion moves
  down by that much; the numeral does not move.
- **The running head names what the print names.** A page where two surahs begin named both;
  the Hafs prints name only Infitar on page 587. The names per page come with the lettering,
  so they arrive with `data-v1.2.0`. A 1.0 engine keeps naming both.

### Added

- `keep_surround` (`keepSurround`) in the layout spec, and on the page views.
- A medallion takes the inks of its print's opening pages inside the decorated frame of those
  pages, where an ornament set states them (the catalogue's `opening`). A colour that the host gives
  wins. A 1.0 engine loads such a set and draws the medallion as on the other pages.
- A label layout can list a set with a few names of its own before the set it shares. The converter
  takes each name from the first set that has it.
- A print's own places for what stands around its text. An ornament set can set the side marks
  lower or higher, and a running head past the border. The converter reads them from the label
  layout: `margin_mark.down`, a negative `ink_inset`, and factors on the drawings
  (`running_head.<of>.scale`, `margin_mark.scale`, `margin_mark.words_scale`). A 1.0 engine loads
  such a set, leaves the marks at their lines and keeps the names inside the border.
- A lettering can have the digits of its side marks apart from the page number's, and marks with
  no medallion, at a size the label layout states. The converter refuses to write a set with a
  running head missing.
- A mushaf's frames can name the lettering of their own print for engine 1.1 alone (the catalogue's
  `label_layout_own`). A 1.0 engine keeps the lettering it had, and its pages do not move.
- Surah names of their own for the running head (`of="surah_head"`), for a print that sets the
  name there without the word of surah. A border's plaque and a 1.0 engine keep the surah's label.
- A page label with the surahs and the juz: "Mushaf page 42, Surah Baqarah, Juz 3". Give
  `pageLabel` an atlas, or a page view `labelAtlas`. Without one the label is as before.
  (C: `qvp_page_label_with_atlas`.)
- Round and rounded windows for side marks, and a plain box for a saktah mark. An ornament set
  built by the 1.1 converter carries them. A 1.0 engine loads such a set and draws it as before,
  and 1.1 reads the earlier sets. The data releases up to `data-v1.1.0` do not have them.

### Fixed

- The Android example opens its pages: it reads them where `scripts/sync-example-data.sh android`
  puts them.
- The showcase on a phone wears what a shared address sets. It opened on the print's own settings.
- The showcase gives a page with no frame a margin of 5 % at the fold and 7 % outside, so the
  running heads of two facing pages stand apart.
- The showcase draws a page in the same frame it takes a new size. Before, a change of the size of
  the window painted one empty page.
- The showcase keeps the last choice. Before, a choice that waited for a file could land after a
  later one, and the page showed a frame the reader had taken off.
- The digits of a page number stand on one baseline when their boxes differ in height, as the
  zero of the 1405 lettering does.
- React Native: a page or passage that did not load is no longer remembered as loaded, so a file
  that fails once does not leave the view empty. `retryLoad` on a page view reads it again.
- iOS: `QvpPageCache` says which pages failed and why (`failures`), and `retry(_:)` loads one
  again.
- Flutter web: a file that the server refuses is an error that names it and its status, and the
  next address is tried.

## [1.0.2] - 2027-01-01

This release has one fix. The calls are those of 1.0.0.

### Fixed

- A medallion that the print draws at the start of the next line, as the mushaf of 1405 AH does,
  stays beside that line when the lines move apart (`fillHeight`, `lineSpacing`). Before, it moved
  with the line above and stood between the two. 566 ayahs on 350 pages of `hafs-kfgqpc-1405` have
  such a medallion. No page of `hafs-kfgqpc-1441` changes, and no page file changes.

## [1.0.1] - 2026-12-31

This release changes the packaging only. The engine and its calls are those of 1.0.0.

- Flutter: `qvp_flutter` 1.0.0 did not reach pub.dev, because the example of the package had
  tracked files that its own ignore rules left out. 1.0.1 is the first 1.x version there.
- The checks of a pull request now include the pub.dev dry run and the local Maven publication.

## [1.0.0] - 2026-12-31

### Moving from 0.15 to 1.0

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

The other breaking changes, the names among them, are under "Changed".

### Added

- **Test data, documents and examples read `data-v1.1.0`.** Its page files are those of `data-v1.0.0`.
- **Small ornament files.** A data release can hold one file for each kind of each style
  (`ornaments/<style>/<kind>.qvo`) and a manifest, beside the mushaf folders. An app loads what its
  page wears and adds the rest later. `scripts/package-ornaments.sh` writes them, and
  `qvp-convert ornaments` has `--kind`.
- **Labels without a named lettering** are drawn in the one the worn border names, else that of the
  mushaf whose margin frame, header or ayah mark is worn, else that of `hafs-kfgqpc-1441`, else the
  first by style id. It no longer depends on the order of the set.

- **Web, `CanvasRenderer.draw(page)`:** with no view, the call sizes the canvas to its CSS size
  times the pixel ratio, lays the page out again only when that size changed, keeps the rest of the
  last layout spec (padding, reflow), and draws the page fitted. A canvas with no size is an error.
  `dpr` now defaults to the window's ratio. A call with a view draws as before.
- The tajweed schemes on the CDN have a folder for each mushaf, from schemes 0.6.0:
  `tajweed/v<version>/hafs-kfgqpc-1441/` and `.../hafs-kfgqpc-1405/`. The paths directly in
  the version folder stay as they were.
- The decorated frames of the two opening pages. `set.add(bytes)` (`qvp_ornaments_add`) puts a
  style's `opening-<style>.qvo` in an ornament set, and pages 1 and 2 wear it with that style's
  page frame, with the words where the style's print has them. Ornament kind `opening_frame`.
  `qvp-convert ornaments <checkout> <out> --opening --style <style>` builds the file. The
  converter fits curves to the traced drawings within 0.006 of 100 units of frame height, and
  stores page 2 as a mirror of page 1 where the drawing is one.
- Page frames whose sides have pieces of their own: `mushaf-hafs-jaib`, `mushaf-hafs-wasat`,
  `mushaf-hafs-madinah-mumtaza-1414`, `mushaf-hafs-juz-tabarak`, `mushaf-hafs-juz-qad-sami` and
  `mushaf-hafs-rub-yasin`. `docs/FORMAT.md`, "Border
  with units", has the record. `qvp-convert` now stops with an error on a page frame that it
  cannot read or has a key it does not know; it no longer leaves the frame out.
- Page frames whose upright sides differ from the top (`mushaf-shubah`, `mushaf-sousi`) are drawn with their
  own edge, joint and repeat.
- Line art of the `standard-blue` page frame keeps the outlines of its flowers open.
- The two names at the top of a page framed with plaques are drawn at one size, never under
  three quarters of the size of a name of ordinary length. As in print, the surah's number is not
  set after its name there, and the plaque of a long name is made wider. Where that is not enough,
  a page on which three surahs or more begin names the first and the last, or the first alone. A
  name left out is still in the labels, with `is_drawn` false and an empty place.
- The medallion of the 1405 green print, which is wider than the others, is drawn smaller, so it
  does not reach into the words beside it.
- C: `qvp_dress_spec_style` names one style's ornaments in a dress spec.
- A mushaf is named by its riwayah, publisher and year: `hafs-kfgqpc-1441` (until now
  `hafs-kfgqpc` in archive names) and `hafs-kfgqpc-1405`. The page archives are
  `quran-engine-pages-<mushaf>.tar.gz`, and `VERSION.json` and the manifest state the id under
  `mushaf`. The scripts accept `hafs-kfgqpc` and `hafs-1441` when they read an older release, and
  write the new id only.
- On the CDN each mushaf has a folder, `qvp/<version>/<mushaf>/`, with its own manifest, and
  names its newest version in `qvp/<mushaf>/latest.json` (`docs/CDN.md`, "The mushafs"). Data
  before 1.0 stays where it is. `qvp/latest.json` is not written any more: no package reads it.
  An app that reads it to learn of new data reads the file of its mushaf instead.
- C: `qvp_hit_options_default`, `qvp_layout_spec_default`, `qvp_highlight_style_default`,
  `qvp_passage_spec_default` and `qvp_dress_spec_default` fill an option struct with the
  engine's defaults. A zeroed struct is not the defaults.
- Zoom steps are shipped for the Hafs mushaf of 1405 AH too, so its pages do not search for
  them at a page turn.
- In the engine, with one answer on every platform: `page.selectionBand(style)`,
  `page.pageLabel(language)` (English and Arabic), `page.decorationPlacement(i)`, typed tajweed
  `classes`, `legend`, `name` and `shortName`, and the reason of a failed load
  (`engine.lastError()`, C `qvp_last_error`). `set.styles()` is now the engine's. The C functions
  are in `docs/API.md`, "Every symbol".
- `labelLanguage` on the page views of Android, iOS, Flutter and React Native.
- `gapY` in a dress (`gap_y` in `QvpDressSpec`): the air above and below the text. The default, 0,
  takes the mushaf's own: 1 page unit on a page that states its blank. `gap` is the air beside the text. On a
  page released before 1.0 a border stands where the engine of 0.15.0 put it.
- On enlarged text in a border, the air above and below grows from the printed page's to the air
  beside the text, measured from the ink, unless `gapY` is set. It is full at zoom 1.1, under the
  first zoom step. The text is centred between the sides by its ink, and the rows take what the
  border's whole repeats leave over. The padding of a layout is outside the border and is not changed by this.
- The page file states the blank that its mushaf leaves above and below its writing (`blank_top`,
  `blank_bottom`). `qvp-convert batch` writes the two values. An older engine ignores them.
- The mark `waqf_mamnu` (id 36, category waqf): the pause sign that forbids a stop. An engine before
  this version reads it as `unknown` (255).
- `maskTransition(transitionMs)` in the web, Android and Flutter wrappers, and `transitionMs` in the `mask` prop of
  React Native: a hide can fade on every platform. Before, only iOS had it.

### Fixed

- **A set that a page had worn refused to take more ornaments**, so a decorated opening frame
  added after page 42 wore its border was refused and pages 1 and 2 kept the ordinary one.
  `add` now works at any time, in every wrapper. An ornament the set has already is left as it
  is, and no index changes. In React Native, `styles()` also answers what was added.
- **The web example showed the ordinary border on pages 1 and 2 without saying why** when the
  decorated frame did not load. It says so on the page now, and asks again.

- **A C call that panicked could answer success.** `qvp_dress` answered -1, which every wrapper
  read as dressed, over a page that had lost its layout. After a panic every call now answers its
  failure value and leaves the reason in `qvp_last_error`, and a dress or an undress that panics
  leaves the page undressed in its layout. `docs/reference/c-abi.md` lists the values.
- **iOS: `QvpPageCache.reconfigure` fits a page that its dress moved.** With an ornament set that
  arrived after the pages, `reconfigure` drew each dressed page at the view of the undressed one
  until the reader reset it.
- **The web example showed pages 1 and 2 without their dress** while the decorated opening frame
  was loading. The page in view now stays until the next one is ready.
- The air between two words is no longer measured wider than it is. A nearly level outline is now
  marked in every band it crosses, so reflowed pages and passages set some words a little further
  apart, and some lines break at another word. `words_clearance` can still answer less than the
  true distance.
- Flutter web: with more than about ten styled paths, such as tajweed colours, the page view could
  keep a stale picture of the plain ink and draw a newly coloured word twice.
- A border whose set lists its sides (hafs-kfgqpc-1414) ended above enlarged text that was taller
  than its longest side. Its sides now go on with whole pieces as far as the text does.
- Web: a freed page, atlas, passage, ornament set or tajweed scheme refuses every method with
  `<name> was freed`, also the methods that answered from JavaScript's copy.
- An index past the end in `colorOf`, `wordLabel` or `ayahLabel` answers 0 or nothing, where it
  stopped the wasm engine.
- Lite passage (`@quran.ws/engine/lite/passage`): a medallion printed at the start of the next
  line, as the mushaf of 1405 sets some, goes after its word again.
- Flutter: the zoom goes with the reader to the next page, held to that page's own steps.
- **Flutter, `QvpPageView`:** a style or highlight with a transition, set on a page before the
  view had it, never ran, so a page an app coloured as it loaded it (tajweed, for one) stayed
  uncoloured.
- Flutter: a fade keeps its time when a page is shown again in another view.
- iOS (UIKit): a swipe turns the page by the engine's distance and speed rules, like every other
  view.
- The border of a dressed page hugs the writing as the print does. Before, it left almost one line
  spacing blank above the first line and below the last on the Hafs mushaf of 1405 AH.
- A medallion that the print draws at the start of the next line, as the mushaf of 1405 AH does,
  follows its word on a reflowed page and in a passage. Before, it stayed at the far side of the
  row, and it could stand outside the layout.
- A free pinch no longer goes past the page's largest zoom by the rounding of the zoom step.
- A reflowed page whose last line is a surah name no longer crashes. The engine read one line past
  the end of the page.
- No faint light line shows along a cut between two letter pieces of one colour. Every renderer and
  `crop_svg` fill the pieces of one outline and one colour in one call; bit 2 of the top byte of a
  geometry row's `flags` marks such a piece (`pathContinues` in the wrappers).
- The border of a page reflowed at a large zoom grows as far as its rows. Before, a side stopped at
  240 repeats of its pattern, and the last rows of a long page stood outside the border.
- The shipped zoom steps apply only to the mushaf they were searched on. A page of another mushaf
  read the steps of the page with the same number; it now searches its own.

### Changed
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
- Page view callbacks fire by one rule on every platform (`docs/API.md`). Flutter's
  `onSelectionChanged` fires during the drag, not only when the finger lifts. The SwiftUI
  `QvpCanvasController` gets `onZoomChanged`.
- **Breaking, C ABI and source.** `QvpLayoutSpec`, `QvpHitOptions`, `QvpHighlightStyle`,
  `QvpTheme`, `QvpDressSpec` and `QvpPassageSpec` start with a new field, `uint32_t
  struct_size`. Set it to `sizeof` the struct, also on the `out` of `qvp_zoom_spec`. A later
  version can then add an option at the end and keep older callers. The engine refuses a struct
  with no size. The wrappers set the field, so their APIs do not change.
- The descriptions and keywords of `@quran.ws/engine` and `@quran.ws/qvp-react-native` on npm use
  the words that developers search for. The README of the React Native package starts with a short
  example, and both READMEs say which package to use for which task. No code changed.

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
- `conformance/scenarios/dress.json` has eight dressed pages and five passages, and
  `conformance/qvo2-dress.hex` is the ornament set they wear. Every wrapper replays them.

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
- **Breaking.** Web: `page.dressDrawList()` replaces `page.dressGeometry()`, and
  `page.dressClamp` and `page.dressView` are gone.
- **Breaking.** Swift: `dressDrawList()` replaces `dressGeometry()`. `dressClamp`, `dressView`,
  `QvpDressView` and `DressOverflow` are gone. `OrnamentDraw` has a `transform`, a `gradient` and
  `mitre`. `hostPageSize` is the size of the laid-out page.
- **Breaking.** Android: `dressDrawList()` replaces `dressGeometry()`. `dressClamp`, `dressView`,
  `QvpDressView` and `QvpInsets` are gone. `QvpOrnamentDraw` has a `transform`, a `gradient` and
  `mitre`.
- **Breaking.** Flutter: `dressDrawList()` replaces `dressGeometry()`. `dressClamp`, `dressView`
  and `QvpDressView` are gone. `QvpDressDraw` has a `transform`, a `gradient` and `mitre`.
- **Breaking.** React Native: `dressClamp` and `dressView` are gone. `viewClamp` holds a dressed
  page.
- The King Fahd Complex permits all use of its ornaments except printing inside Saudi Arabia. The
  documentation and the notice of the data releases excluded all printing before
  (`docs/DATA.md`).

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
- Flutter: a broken ornament set on the web throws a `FormatException`, as on the other
  platforms. A pan over a dressed page draws the ornament layer from an image, so it costs about
  as much as over a bare one. A page magnified far on a large screen draws the curves.
- React Native: a change of the `dress` prop that does not move the text keeps the reader's zoom
  and place.
- Android: a target key takes ASCII digits only, as on iOS, Flutter and the web. On a device, a
  key such as `"line:٧"` could resolve before. It now throws `IllegalArgumentException` (#184).

## [0.12.0] - 2026-12-21

### Added
- A passage can show the ayah medallion of another mushaf, as a dressed page does.
  `qvp_passage_dress` takes the ornament set and the spec a page takes, and uses its medallion.
  `qvp_passage_undress` takes it off, and `qvp_passage_dress_geometry` gives the medallions of
  the last layout, in the table `qvp_dress_geometry` gives a page's. Each design goes on its
  printed ring by the page's rule. The ring leaves the draw list and the numeral stays. The
  layout makes room for the design, the same in colour and as line art, so dark mode moves no
  row break. This holds on one row, on wrapped rows, after a cut and for a medallion alone. A
  change of dress drops the layout. Bound in every wrapper as `passage.dress`,
  `passage.undress` and `layout.ornaments`, and the passage drawers paint the medallions
  behind the ink. React Native's `<QvpPassageView />` takes a `dress` prop. In Rust,
  `Passage::dress`, `Passage::undress` and `Passage::dress_of` return a `PassageDress`.
- `conformance/scenarios/dress.json` has five dressed passages, which every wrapper replays.
- Tajweed colours: a page takes the colours of a printed tajweed mushaf. A scheme file
  (`QTD1`, `docs/FORMAT.md`) is published per mushaf in `@quran.ws/tajweed-schemes`:
  Dar al-Maʿrifa (the default in the examples), its memorisation edition, two Indo-Pak
  prints (Lafz-e-Noor and the 16 Line Tajweed Quran) and Quran.com; each header gives the
  scheme's `shortName` for a button or a list. An app ships only the scheme it uses, or none.
  `qvp_tajweed_load` reads one; `qvp_style_add_tajweed` colours a page with every class or
  one, under one handle; `qvp_tajweed_class_at` gives the class of a tapped character;
  `qvp_tajweed_header`, `qvp_tajweed_class_count` and `qvp_tajweed_class_color` give the
  legend. The page needs its letter layer. Bound in every wrapper as `loadTajweed`,
  `styleTajweed` and `tajweedClassAt`. `scripts/sync-tajweed.sh` fetches the latest
  schemes, and the showcase takes them on each build.

### Fixed
- A highlight that spans lines fills as one shape. A line-spacing band now fills its line's
  laid-out slot, so it meets the band of the next line. Before, a band was the printed line
  spacing tall, and a gap showed between lines when the layout added leading or the printed
  lines were not evenly spaced. `qvp_highlight_boxes_view` and `qvp_word_bands_view` change,
  so the fix reaches every platform.
- The surah names of النساء, الإسراء and سبأ have their final hamzah again (#219). The
  default page data is now `data-v0.8.0`, built from quran-svg-elements v2.0.1, which files
  those contours with the surah name instead of the basmalah below it. The test scripts and
  workflows default to `data-v0.8.0` and v2.0.1, and the ornament set comes from
  `data-v0.8.0`. Page 17 no longer carries its page number and running heads, which lay
  outside the page and showed between the lines of a reflowed page.

## [0.11.0] - 2026-11-24

### Added
- A passage shows the letters that its pages colour. `qvp_passage_styled_draw_list` gives the
  draw list of a passage's last layout as the given pages style it now: with a letter layer, a
  joined outline whose letters differ in colour is listed as its pieces, in its place and under
  its placement, as the page's own draw list lists them. Fill each path in its page's colour
  (`qvp_colors`), and a tajweed colouring on the page shows in a passage cut from it. Bound in
  every wrapper as `styledDrawList`. The passage drawers take the list and the page colours:
  `draws` and `pageColors` in QvpKit, Android and Flutter, and `draws` with `ink: 'page'` in
  `CanvasRenderer.drawPassage`.
- `QvpPassageSpec.omit_ayah_marks` lays the words out with no ayah medallions. A word that closes
  an ayah keeps no room for its medallion, and no medallion is drawn. A division mark and a
  sajdah sign stay. The field takes a padding byte, so no field of the spec moves. In Rust, a
  `PassageSpec` written out field by field takes the new field, and `PassageError` has a new
  variant, `NoAyahMark`.
- `qvp_passage_load_ayah_mark` loads the medallion of one ayah as a passage of one piece, with
  no ayahs and no words. It sits on the baseline of the line its ayah ends on, so at the scale
  of the ayah's own layout it has the size it has after the words. With `omit_ayah_marks`, a
  host shows an ayah's number apart from its words. React Native's `<QvpPassageView />` takes
  `omitAyahMarks` and `ayahMark`.
- QvpKit: `onLongPressAt` on `QvpCanvasController` and `QvpPageView` gives the point of a long
  press with its hit, so a host can name the letter under the finger with `letterAt(_:)` and
  place a popover there.
- `conformance/scenarios/passage.json` has 18 more cases: the six passages with no medallions,
  laid out whole and cut, and three medallions alone. `letters.json` has a new step,
  `passageDrawList`, that every wrapper replays.
- Flutter: `QvpPageView.onSwipe` gives a sideways swipe in pages: +1 the next page, -1 the page before
  it. A magnified page pans instead, and a touch with a second finger never turns the page.
- `data-v0.7.0` holds the ornaments of eight mushafs of the King Fahd Glorious Qur'an Printing
  Complex: ayah markers, surah headers and page frames. The Complex permits reuse and
  republication for any purpose other than printing (`docs/DATA.md`). The pages and the letter
  layers are byte-identical to `data-v0.6.0`.

### Fixed
- Flutter: the iOS, macOS, Windows and Linux builds of an app that takes `qvp_flutter` from pub.dev find
  the engine. The package carries the Windows (x64) and Linux (x64, arm64) libraries. On iOS and
  macOS, Swift Package Manager or CocoaPods downloads the XCFramework from the GitHub release
  and checks its checksum. Through 0.10.0 the package had the engine for Android and the web
  only (#211).
- The comparison of the showcase uses one timer for its five methods. Before, SVG and the
  fonts could be charged up to one frame of waiting per page, and the engine and the images
  were not.
- The showcase measures the SVG and QPC page-font methods of its comparison: the site build
  now includes the SVGs and the fonts of pages 3 to 52.

### Changed
- Each platform in the showcase links to its package.
- The player of the showcase colours the recited word red, as it does the letter.
- `scripts/sync-test-data.sh` takes `ornaments.qvo` from `QVP_ORNAMENTS_TAG`, by default
  `data-v0.7.0`, and the pages from `QVP_DATA_TAG` as before. So the dress controls of every
  example app list the eight mushafs.

## [0.10.0] - 2026-11-23

### Added
- The letter layer, an optional file per page (`NNN.qvl`) in the new `QVL1` format
  (`docs/FORMAT.md`). For each word it gives the letters, the page paths that draw each
  letter, and the pieces that the converter cut from an outline that joins several
  letters. The page file does not change. A layer codes each piece against the page path it
  was cut from, and its decoder uses integer arithmetic only. Its header holds a digest of
  what it depends on in its page, and a digest of the file itself, so a reader refuses a
  layer for other page bytes and a layer whose bytes are damaged, and `qvp-format` tells the
  two apart (`OtherPage`, `Damaged`). The 604 layers take 8,262,505 bytes, 3,926,524 bytes
  after brotli at quality 11 (`docs/MEASURED.md`). They match the pages built from the same
  `quran-svg-elements` release, v2.0.0, on 604 of 604 pages, and the released `data-v0.5.0`
  pages on 29 of 604. So a data release that carries layers must carry pages built from the
  same source. `data-v0.5.0` carries none.
- `qvp-convert letters <letters_svg_dir> <words_svg_dir> <out_dir>` builds the layers from
  the letters archive of `quran-svg-elements` v2.0.0, and `QVP_SYNC=letters
  scripts/sync-test-data.sh` fetches that archive into `pages-letters/`. The letter division
  comes from DigitalKhatt's `medinamushafanalyzer` (`docs/DATA.md`).
- Three gates check the layers, and all 604 pages pass each (`docs/DATA.md`,
  `docs/MEASURED.md`). The structure gate checks that every path of a word has exactly one
  role and that the letter count is the archive's count. The ink gate draws each page from
  its pieces and compares it with the page by the identity gate's metric, and checks each cut
  path's area, the partner of each cut side and the direction of each cut. The engine gate
  attaches each layer in the engine and checks the drawing, the offsets, the selectors, the
  swaps and the letter hit test. `scripts/check.sh gates` runs them on 8 pages when
  `pages-letters/` is present, and the nightly workflow on all 604.
- The engine loads a letter layer. `qvp_attach_letters` attaches one to a loaded page and
  adds its pieces to the path table after the page's own paths, so no page path changes its
  index and no word range holds a piece. It returns −1, and changes nothing, for a file over
  1 MiB, a file that does not decode, damaged bytes, the layer of another page, a layer built
  for other page bytes, or a page whose words share paths. A second attach replaces the
  first. There is no detach. `qvp_has_letters`, `qvp_letter_count`, `qvp_letter_info`,
  `qvp_letter_members`, `qvp_path_letter` and `qvp_letter_at_offset` read the layer.
  `qvp_letter_members` gives the bodies first, then the marks in text order. With a words
  sidecar, an offset at or past the end of the word's `qpc` text counts as none (`docs/API.md`,
  "Letters").
- Letter selectors: `QVP_SELECTOR_LETTER` (16, a letter or a part of it, with
  `QVP_LETTER_PART_ALL`, `BODY_AND_DOTS` and `MARKS`), `QVP_SELECTOR_LETTER_MARK` (17, the nth
  mark of a letter in text order), `QVP_SELECTOR_LETTER_MARK_NAMED` (18, the members with a
  mark) and `QVP_SELECTOR_WORD_CHARS` (19, the ink of a range of `qpc` characters). The parts
  go by offset: the body and dots part takes the same paths as the character range over the
  letter's own offset. `qvp_find_letters` and `qvp_style_add_letters` take a `QvpLetterQuery`
  (a scope, a character, a mark and a part). Before, `qvp_style_add` gave 0 for the ids 16 to
  19. Now it gives a handle, also on a page with no layer. A letter rule added before a layer takes it when
  it comes.
- A cut path draws whole while its letters have one colour, and as its pieces, in its place,
  while they differ or are in transition. `qvp_layout_draw_revision` counts up when the draw
  list changes with the same layout and band: key a kept draw list on it. With no layer the
  draw list, the colours, the styled paths, the crops and the hits are what they were.
- `qvp_hit_test_letter` and `qvp_hit_test_letter_view` give the letter or the mark under a
  point. The hit prefers ink: on ink it is exact, in the word that owns the ink, and a seam
  between two pieces is an exact hit on the nearest piece. A point in a letter's counter
  names that letter. Elsewhere the word is the one `qvp_hit_test` finds, and the letter is
  the nearest of that word. `QvpLetterHit.is_body` tells the letter's body from a mark on it.
- `conformance/scenarios/letters.json` holds the engine's answers for letters, selections,
  queries, hits and call sequences over synthetic pages and layers. The web, Kotlin, Swift and
  Dart tests replay it.
- Web: `page.attachLetters(bytes)` attaches a letter layer, and `nPaths`, `table`, `colors()`
  and `buildPaths()` then hold the pieces. `hasLetters`, `letterCount`, `letters`, `letter`,
  `letterMembers`, `pathLetter` and `letterAtOffset` read it. `Sel.letter`, `Sel.letterMark`,
  `Sel.letterMarkNamed` and `Sel.wordChars` select letters, marks and character ranges, and
  `findLetters` and `styleLetters` find and colour letters by character, mark and part.
  `LETTER_PART` names the parts. `hitTestLetter` and `hitTestLetterView` give the letter or
  mark under a point. `layoutDrawRevision()` binds the draw revision, and `CanvasRenderer` keys
  its kept draw list and base ink on it. `npm test` runs `web/letters.test.mjs`, which replays
  `letters.json`.
- Kotlin: `QvpPage.attachLetters`, the letter reads (`hasLetters`, `letterCount`, `letters`,
  `letter`, `letterMembers`, `pathLetter`, `letterAtOffset`, `findLetters`), `styleLetters`,
  `hitTestLetter`, `hitTestLetterView`, `layoutDrawRevision`, and `Selector.letter`,
  `letterMark`, `letterMarkNamed` and `wordChars`. New types: `QvpLetterPart`, `QvpLetter`,
  `QvpLetterMember`, `QvpPathLetter`, `QvpLetterHit` and `QvpLetterQuery`. The Android
  `QvpPageView` keys its draw list on the draw revision and sizes its per-path state after an
  attach. `QvpPageView.letterAt(x, y)` gives the letter or the mark under a point of the view,
  through the reader's pan and zoom, as `letterAt(_:)` does in QvpKit.
- Every example app has letter controls (`docs/EXAMPLE-APP.md`, feature 12): a tap target
  (word, letter, mark), four colours, "every match on the page" and "clear letters". The
  example attaches `NNN.qvl` when it opens a page. With no layer for the page, the controls
  are disabled. `scripts/sync-example-data.sh` copies the layers from `dist/letters/` when
  they are there, and `QVP_PAGES_DIR` and `QVP_LETTERS_DIR` name other directories.
- The web example shows one topic at a time in its side panel, and a strip under the page
  shows each call that the app makes to the engine, as source text to copy.
- A showcase in Arabic and English, `web/demo/`: live scenes on one page. They show a page that
  writes itself, tajweed rulings coloured on their own letters, a player whose highlight
  follows the reciter by word or by letter, memorisation, zoom with reflow, and the
  ornaments of another mushaf. A comparison sets the engine against SVG, images, page fonts
  and the Hafs font with text, and measures each on the reader's device. `web/demo/README.md`
  names the data that each scene reads at run time. `.github/workflows/showcase.yml` builds
  it as a site image for `engine.quran.ws`. In the memorisation scene the reader
  recites from any place: the page finds the one place in the Quran that matches what it
  heard, opens it, shows each word as the reader says it, and marks a word that did not come. The showcase commits no data and no key.
- QvpKit: `QvpPage.attachLetters(_:)`, `hasLetters`, `letters(_:)`, `letter(_:_:)`,
  `letterCount(_:)`, `letterMembers(_:_:)`, `pathLetter(_:)`, `letterAtOffset(_:_:)`,
  `findLetters(_:)`, `styleLetters(_:_:)`, `hitTestLetter`, `hitTestLetterView`,
  `layoutDrawRevision()`, `Selector.letter`, `letterMark`, `letterMarkNamed` and `wordChars`,
  the types `QvpLetter`, `QvpLetterMember`, `QvpLetterHit`, `QvpLetterQuery` and
  `QvpLetterPart`, and `letterAt(_:)` on `QvpPageView` and `QvpCanvasController`. Both views
  key their kept draw list and ink on the draw revision.
- Flutter: `QvpPage.attachLetters(bytes)`, `hasLetters`, `letterCount`, `letter`, `letters`,
  `letterMembers`, `pathLetter`, `letterAtOffset`, `findLetters`, `styleLetters`,
  `hitTestLetter`, `hitTestLetterView` and `layoutDrawRevision()`, on both backends.
  `Sel.letter`, `Sel.letterMark`, `Sel.letterMarkNamed` and `Sel.wordChars` select letters.
  New types: `QvpLetter`, `QvpLetterMember`, `QvpLetterHit`, `QvpLetterQuery` and
  `QvpLetterPart`. `QvpPageView` keys its draw list on the draw revision, and its base ink on
  the draw list.
- React Native: `<QvpPageView />` takes a `lettersUri` prop, which the view attaches after
  the page and its words sidecar. A new value attaches that layer in place of the one before.
  A removed prop keeps the layer until the next page, because the engine has no detach. The
  module adds `attachLetters(tag, uri)`, `hasLetters`, `letters(tag, word)` (each letter with
  its members and marks), `pathLetter`, `letterAtOffset`, `findLetters`, `hitTestLetter` and
  `hitTestLetterView`, and the page-bound forms of each. `Sel.letter`, `Sel.letterMark`,
  `Sel.letterMarkNamed` and `Sel.wordChars` make the selectors 16 to 19, and `LETTER_PART`
  holds the parts. A `styles` rule with `letters` (a letter query) colours letters. The
  Android and iOS modules have the same method names and result shapes.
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
- `qvp-convert` writes `w`, each word's number in the quran-text release, to
  `NNN.words.json` when the page source is the words archive of `quran-svg-elements`
  v2.0.0. An engine that does not know the field ignores it.
- `scripts/package-data.sh` adds the letter layers of `dist/letters/` to a data release and
  lists them in `VERSION.json`, and `scripts/publish-cdn.sh` uploads them as single objects.
  `data-v0.6.0` is the first data release with layers, with pages built from
  `quran-svg-elements` v2.0.0.
- The showcase in `web/demo/`, live at https://engine.quran.ws/, in Arabic and English.

### Changed
- **Breaking.** Rust: the letter layer adds variants to two public enums and a field to one
  public struct, so the next release is a minor version, 0.10.0. A downstream crate changes
  these:
  - `qvp_core::Selector` has five new variants: `Letter`, `LetterMark`, `LetterMarkNamed`,
    `WordChars` and `Letters`. A `match` that lists every variant needs arms for them, or
    a `_` arm.
  - `qvp_format::Error` has four new variants: `NotLetterLayer`, `LetterLayerVersion`,
    `OtherPage` and `Damaged`. A `match` that lists every variant needs arms for them, or a
    `_` arm.
  - `qvp_convert::WordText` has a new public field, `w: Option<u32>`, the word's number in
    the `quran-text` release. A struct literal of `WordText` needs `w: None`, or
    `..Default::default()`.
- The page source is the words archive of `quran-svg-elements` v2.0.0. `scripts/sync-test-data.sh`
  takes the archive name from the tag, so a tag before v2.0.0 still resolves. Upstream
  lists ink fixes on six pages. Page data built from v2.0.0 has different mark paths on
  pages 437, 470, 540 and 567. On pages 232 and 526, only the order of paths differs
  (`docs/UPSTREAM-DATA-ISSUES.md`).
- A data release built from v2.0.0 has a different `qpc` text in 4159 words. The words
  index of `quran-svg-elements` v2.0.0 takes that text from the quran-text release. Do not
  mix `qpc` strings or offsets from data built from an older source with those from v2.0.0
  (`docs/UPSTREAM-DATA-ISSUES.md`).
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
- Flutter: the `QvpBackend` interface has 13 new members for the letter layer, and a new
  type, `QvpPageGeometry`. This is a source-breaking change for a class outside the package
  that implements `QvpBackend`: it must add the members. An app that uses the package's own
  backends needs no change.
- React Native: on a page with a letter layer, the module runs the letter calls, and every
  query on that page, on the UI thread, in queue order. With a layer, the view's draw changes
  the page, and the query thread must not call into it at the same time. A page with no layer
  keeps its queries on the query thread, as before.

### Removed

### Fixed
- The block and blur boxes of a memorisation mask have one height in a printed line: the
  top and the bottom of the tallest ink of the line's words. Before, each box was as tall as
  its own word, so a row was ragged and showed how tall each hidden word is.
- The `NOTICE.txt` of a data release was empty. It now holds the third-party part of
  `LICENSE`, and the DigitalKhatt attribution when the release has letter layers.
- Android: the styled pass of `QvpPageView` draws a styled path only where the engine's draw
  list puts it. Before, it drew every styled path. It put a styled path that the list leaves
  out, such as a page number under reflow, at its printed line, and it drew a path once when
  the list holds it twice. `lastOverlayPaths` now counts the styled draws.
- Flutter: the styled pass of `QvpPageView` draws each styled entry of the draw list, in its
  order and under its own placement. It drew each styled path once, at its first placement,
  so a styled path that a reflowed layout draws twice, such as a sajdah line over two rows,
  lost its second copy. The base ink and the styled pass now draw each entry of the draw list
  once between them, and a hidden path not at all. Now every view draws only what the draw
  list holds.
- `scripts/package-data.sh` and `scripts/publish-cdn.sh` run under the bash 3.2 that macOS
  ships. Both checked the 114 surah names with `{001..114}`, which bash 3.2 expands without
  the zeros, so on a Mac they looked for `1.qvp` and stopped. They now use `seq -w 1 114`.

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
- `scripts/check.sh gates`, and so CI, runs `crates/qvp-core/tests/dress_fit.rs`, which
  needs the data release. It skipped in CI before.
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
- React Native on iOS (#41). The package has an iOS module over QvpKit with the method names
  and result shapes of the Android module, so `src/index.tsx` has no platform branch. It
  hosts QvpKit's `QvpPageView` for `<QvpPageView />` and draws `<QvpPassageView />`, with the
  same props and events as Android. View methods take and return points on iOS, where they
  take dp on Android. `qvp-react-native.podspec` compiles the module with QvpKit's Swift
  sources and links `QvpEngine.xcframework`. Inside this repository the pod takes the engine
  that `scripts/build-engine-ios.sh` writes. `QVP_ENGINE_XCFRAMEWORK` names another one.
  Otherwise `pod install` downloads the XCFramework that `Package.swift` names for the
  release and checks its SHA-256 checksum. The npm tarball holds the QvpKit sources, which
  the `prepack` script copies, and never the XCFramework. The example builds and runs on
  the iOS simulator with the same 29 pages as Android. The `ios` job of the React Native
  workflow builds the engine, installs the pods and builds the example for the simulator,
  and the `typecheck` job checks what the npm tarball holds.
- QvpKit: `QvpPageView.reflowBreaks` and `QvpPageView.onZoomChanged`, as on Android;
  `Target(parsing:page:)`, which returns nil for a key that `Target.parse` stops the program
  on; `QvpPassageLayout.draw(in:pages:x:y:)`, which fills a passage into a `CGContext`, as
  Kotlin's `QvpPassageLayout.draw`; and `QvpDefaults.decimal`, every default by its camelCase
  name, as Kotlin's `QvpDefaults.decimal`. The React Native module uses all five.
  `Target.parse` and `Target(parsing:)` read a key's numbers as ASCII digits that fit an
  Int32, as Kotlin does: `line:٧` and `2:99999999999999999999` are no keys, and the React
  Native module reads them as an empty word list, as on Android.
- Flutter: `QvpEngine.viewSwipe(dx, dy, [vx, vy])` and `QvpEngine.swipePages(dx, dy, [vx, vy])`
  read a released drag, and `QvpPage.viewAnchor(view, word, nx, ny, toX, toY, viewportW,
  viewportH)` holds a point of a word on the screen across a new layout. The generated
  bindings declared all three, but no Dart call reached them (#165). Both backends bind them.
- The viewport-px twins `ayahMarksView`, `hitAreasView(gapBias)` and `wordBandsView(words,
  height, padX, padY)` on Android (`QvpPage`) and Flutter (`QvpPage`, both backends), and
  `ayahMarksView` on React Native. Each answers its page-unit call through the current
  layout, so an app that draws its own overlay on a reflowed page reads where each word or
  mark is drawn (#82). iOS bound all three already.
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
- Flutter: Swift Package Manager support on iOS and macOS (#153). `Package.swift` in
  `ios/qvp_flutter` and `macos/qvp_flutter` links `QvpEngine.xcframework` as a binary
  target. The podspecs stay, and both builds read the same sources and framework.
- The Flutter workflow tests and builds on more platforms (#129). The `test` job also runs
  the shared public-API cases on the web backend in Chrome. A `darwin` job on macOS runs the
  `dart:ffi` suite on `libqvp_ffi.dylib` and builds the example for macOS and the iOS
  simulator, once with Swift Package Manager and once with CocoaPods.
  `scripts/check-darwin-engine-symbols.sh` then checks that each app exports the engine. A
  `windows` job builds the example for Windows and checks that `qvp_ffi.dll` is bundled.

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
- React Native: `scripts/gen-rn-enums.py` also writes `ios/QvpRnCodes.swift`, and
  `scripts/check-parity.py` checks it. `scripts/sync-example-data.sh react-native` copies
  the pages to the iOS example too. The npm release job waits until the GitHub release serves
  the XCFramework, so the file the pod downloads is public before npm holds the package.
- `docs/API-PARITY.md` declares no gap for these six symbols on Android and Flutter, and
  none for the three viewport-px twins on iOS.
  React Native keeps `qvp_hit_areas_view` and `qvp_word_bands_view` as gaps, with the reason
  that JavaScript hit-tests and places overlays through `hitTestView` and `wordBoundsView`.
- The web example has a UI smoke test, `web/example/smoke.test.mjs`. Chromium opens page 440,
  clicks a word and checks the highlight in the app's state, the engine's boxes and the
  canvas pixels. `scripts/check.sh example` runs it, and the `web example` job in CI runs
  that command (#154).
- The Flutter example has a UI smoke test, `example/test/smoke_test.dart`. A widget test on
  the host engine library opens page 1, taps a word, and checks the engine's highlight on
  that word and the word key in the selection panel. The Flutter workflow runs it (#154).
- The React Native example has a UI smoke test, `__tests__/smoke.test.tsx`. It sends the
  native view's page-load and word-tap events, and checks that the app sends one highlight
  on the tapped word in the `highlights` prop and shows the word key. The workflow's
  `npm test` step runs it (#154).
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
- Flutter: `flutter analyze` fails on a public item with no doc block. The package turns on
  the `public_member_api_docs` lint, and every public item of the API files has a block
  that gives its units, its range and what an empty or null result means. The generated
  `bindings.dart` and the three backend files are exempt, because `qvp.h` documents the
  calls they marshal. `docs/standards/CODE-STYLE.md` names the lint and the exemption (#135).
- CI checks that public items have doc blocks (#141). eslint `jsdoc/require-jsdoc` runs in
  the `standards` job for `web/qvp.js`, `web/lite*.mjs` and the React Native package. detekt
  runs in the Android workflow for the Kotlin library, and swiftlint `missing_docs` in the
  iOS workflow for QvpKit. A baseline lists the items that had no block when each check went
  in, so only a new item without one fails. `docs/standards/CODE-STYLE.md` states the scope.
- Doc blocks on the lite modules, the exports and engine calls of `web/qvp.js`, most of the
  React Native exports, the Kotlin and Swift types, selectors and targets, and Swift's
  `QvpEngine`. Three Kotlin and React Native doc blocks sat on the wrong item and now sit on
  the item they describe. The Kotlin and Swift `QvpLayout` blocks no longer say that
  `lineDy` places a path on a reflowed page, where the words move and not the lines.
- `scripts/build-engine-ios.sh` copies `QvpEngine.xcframework` into the Flutter plugin's
  `ios/qvp_flutter` and `macos/qvp_flutter`, one level below the old place.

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
- QvpKit: an index or count out of range no longer stops the program. Every call passes
  an Int to the C ABI as the parameter's unsigned width, cut from the Int as JNI's casts cut
  a jint on Android, and the engine answers: `wordLabel(-1)` is "", `findWord(-1, …)` is -1,
  `unmaskNext(-1)` unhides every word. Before, `UInt32(i)` trapped on a negative or huge
  value, and `qvp.wordLabel(-1)` from React Native stopped the iOS app.
- `docs/API.md` and the Rust doc of `mask_back`: `unmaskNext` returns how many words it
  unhid, not how many are still hidden. `maskBack` hides the last shown words by their position in the mask, not by the
  order they were shown in.
- A band of ink with less than 2 px of slack, from an ink budget of about one screen or a
  screen within 2 px of `max_height`, now follows the reader. Before, its top moved in steps
  of 1 px, more than half its slack, and the band could end up to 2 px short of the screen's
  edge (#134).
||||||| parent of 2818fd8 (feat(react-native): an iOS module over QvpKit)
- React Native example: Metro leaves `../qvp-react-native/node_modules` out of the bundle.
  After an `npm install` in the library, the bundle held a second copy of React, and the app
  stopped at its first hook.
- React Native: the npm package builds in an app outside this repository. When the app's
  build has no `:qvp` project and no `qvpAndroidDir` property, the Android module depends
  on `ws.quran:qvp-android` from Maven Central, at the version in the package's
  `package.json`. The Gradle property `qvpVersion` sets a different version. Before, the
  module compiled the Kotlin library from `../../../android/qvp`, a path that exists only
  in this repository (#42). CI resolves the library from Maven Central through the
  example's build with `-PqvpFromMaven`.
- The release workflow publishes `@quran.ws/qvp-react-native` to npm in its own job, after
  the Maven Central job. The job waits up to 60 minutes for Maven Central to serve
  `ws.quran:qvp-android` at the release version, then compiles the module against it with
  `-PqvpFromMaven`. Before, npm could hold a package version whose library Maven Central
  did not serve yet, or did not serve at all after a Maven failure (#172).
- Flutter and React Native: the path-kind and decoration-kind constants name every code in
  `qvp.h`. Flutter adds `QvpKind.ornament`, `pageNumber` and `runningHead` (5 to 7) and
  `QvpDecorationKind.pageNumber`, `runningHead` and `other` (5, 6 and 255). React Native
  adds `KIND.ORNAMENT`, `PAGE_NUMBER` and `RUNNING_HEAD` and `DECORATION.PAGE_NUMBER`,
  `RUNNING_HEAD` and `OTHER`. Before, `QvpPage.pathKind` and a decoration's kind could
  return a value that no constant named. Web, Android and iOS named every code already.
  `scripts/check-parity.py` now fails when a wrapper leaves out a `QVP_KIND_*`,
  `QVP_FAMILY_*`, `QVP_CATEGORY_*` or `QVP_DECORATION_*` code, or gives one another value.
- Flutter: doc fixes in `types.dart`. `QvpSurahHeader`, `QvpAyahMark`, `QvpHitArea`, `QvpBox`
  and `QvpLayout` name every call that fills them, the `_view` twins and
  `qvp_layout_current` included. `QvpBox.line` and `QvpHitArea.line` say which calls carry a
  row on a reflowed page. `QvpLayout.fitScale` shrinks to fit both width and height, not to
  height alone. The default `QvpZoom` is at zoom 1, not all zero. `QvpDefaults` names its
  ratios apart from its page-unit lengths.
- Flutter: on web, a `'surah:ayah:word'` target such as `'2:255:3'` named word 0 of the
  page. The web backend did not send the word key to `qvp.js`. The new web test found it.
- Flutter: on the `dart:ffi` backend, a word key that is not on the page, such as `'2:1:1'`
  on page 42, named word 0. It now names no word, as `web/qvp.js` does.
- The XCFramework's macOS slice holds arm64 and x86_64. A Flutter macOS release build is
  universal, and it failed to link against the arm64-only slice.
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
- `scripts/check-parity.py` removes the comments from a wrapper's enum block before it
  reads the codes, so a commented-out code no longer counts as named. It also fails when a
  wrapper names a code that the header does not have. A string in the block, such as
  `"https://…"`, is not read as a comment, and a `}` in a string or a comment does not end
  the block. `scripts/test_check_parity.py` tests this, and `scripts/check.sh parity` runs
  it.

## [0.8.0] - 2026-11-04

### Added
- `QVP_DEFAULT_REFLOW_RELAX`, `QVP_DEFAULT_REFLOW_MAX_STRETCH` and `QVP_DEFAULT_SELECTION_PAD_X`
  in `qvp.h`, mirrored in every wrapper's defaults table (`QvpDefaults` in Kotlin, Swift and
  Dart, `DEFAULTS` in JavaScript and React Native). The page views pass the selection pad
  from the table and the reflow specs take their defaults from it, so no wrapper copies the
  numbers by hand. `scripts/check-parity.py` compares 29 defaults where it compared 26.
- React Native: `DEFAULTS` holds every engine default under its header name, read from the
  native module, which sends the whole `QvpDefaults` table. A key the native module lacks is
  an error that names the key and says the native module is older than the package.
- Reflow can keep the print's line breaks with `breaks: 'printed'` (`QvpBreaks.printed`
  in Swift). Each line stays whole while its ink grows to fill the page width.
  `reflowMaxZoom` measures the widest row in this mode, and larger zooms clamp to it.
  Android's `QvpPageView.reflowBreaks` and the React Native `reflowBreaks` prop pick the
  breaks a pinch reflows with.
- Flutter: the package builds for iOS, macOS, Windows, Linux and web, alongside Android.
  iOS and macOS link `QvpEngine.xcframework` through a podspec and resolve symbols with
  `DynamicLibrary.process()`. `scripts/build-engine-ios.sh` copies the framework into both.
  Windows and Linux bundle `qvp_ffi.dll` and `libqvp_ffi.so` through CMake, and fail the
  build when neither the plugin directory nor the Cargo build holds one. Web runs the
  engine as WebAssembly over `dart:js_interop`, so call `await QvpEngine.initWeb()` before
  the first engine call.
- `scripts/sync-flutter-web-engine.sh` refreshes the two web assets the Flutter package
  ships. `scripts/check-parity.py` fails when its `qvp.js` copy drifts from `web/qvp.js`.
- Flutter: `QvpPage.batch(fn)` notifies listeners once however many mutations `fn` makes, and
  `QvpPage.path(i)` builds one path on demand and keeps it. `QvpPage.buildPaths()` returns the
  whole list as before. `QvpPage.ayahMarks()` holds its answer until the next mutation.

### Changed
- **Breaking.** Flutter: `QvpPageView.onWordTap` hands the host the `QvpWordInfo` where it
  passed the word's index, and `onDecorationTap` carries the `QvpHit` beside the
  decoration. Android and iOS pass the word and the hit already, so host code reads one
  shape on all three. `QvpWordTapCallback` and `QvpDecorationTapCallback` name the two
  shapes. The index is `word.index`, and a host with no use for the hit takes a second
  parameter and ignores it (issue #139).
- **Breaking.** Swift: `QvpOrnaments.find`, `QvpPage.dress` with a closed set and
  `QvpPassage.layout` on a closed passage stop the program with a fatal error that names the
  object, such as `QvpOrnaments is closed`. They returned nil, the same answer as a refused
  spec or no match. Check `isOpen` first where an object can close before its last call.
- **Breaking.** Rust: the `qvp-core` fields `Page.styles` and `Page.selection` are
  crate-private. Read them with `styles()` and `selection()`, and change them with
  `styles_mut()` and `selection_mut()`.
- CI builds the release XCFramework. `scripts/prepare-ios-release.sh` starts
  `prepare-ios-release.yml`, which builds it on macOS, attaches it to the draft release and
  pushes the commit that sets its URL, checksum and build commit in `Package.swift`.
  `release.yml` refuses a tag whose engine sources differ from that build commit.
- Flutter: `package:ffigen` generates `lib/src/bindings.dart` from `qvp.h`
  (`dart run tool/ffigen.dart`). Before, the file was written by hand.
  `scripts/check-flutter-bindings.sh` fails when the file and the header differ. The Flutter
  workflow runs it, and `scripts/check.sh parity` runs it when Flutter and libclang are
  installed. `scripts/check-parity.py` skips the generated file, so a symbol counts as bound
  in Flutter only when the package's own code names it. `docs/API-PARITY.md` lists as gaps
  the 14 symbols that the old file bound and no backend called.
  The binding object behind `QvpNativeBackend.b` follows the C names everywhere: `hide`,
  `highlight`, `moveHighlight`, `restyleHighlight`, `removeHighlight`, `clearHighlights`
  and `atlasSurahs` are now `styleHide`, `highlightAdd`, `highlightMove`,
  `highlightRestyle`, `highlightRemove`, `highlightClear` and `atlasSurahCount`.
- React Native: the Android module runs the page queries that read only the loaded page
  (`words`, `text`, `search`, the metadata calls and others), the engine-wide helpers and the
  atlas on a thread of its own, so a long query does not hold up a frame. `words` builds each
  word's record once per page and reads path names from tables it fills once. `T`, `Sel` and
  the module take the target and selector codes from one table that `scripts/gen-rn-enums.py`
  writes from `qvp.h`, and `scripts/check-parity.py` fails when the table is out of date. The
  example's lock file records the package version, and `scripts/set-version.sh` sets it.
- One composite action, `.github/actions/android-toolchain`, installs Java 17, the Android
  SDK, the pinned NDK and cmake, and cargo-ndk on request. The Android, Flutter, React Native
  and release workflows use it. It reads the NDK version from
  `scripts/build-engine-android.sh` and retries `sdkmanager` three times.
- Dependabot also updates the actions that `.github/actions/*` uses.
- The React Native workflow runs when the Android toolchain action or the NDK pin changes.
- `scripts/check-versions.sh` fails when an `ndkVersion` pin or an NDK mention in the Android
  docs and READMEs differs from `QVP_NDK_VERSION`.
- The iOS workflow runs the Demo's UI smoke test on the simulator. `docs/standards/TESTING.md`
  says which examples have one.
- The Flutter example's tool-written files are committed, so a clone stays clean after one
  build.
- The Flutter workflow runs `flutter pub get` once, before `dart format`.
- The Flutter workflow's format step passes `--language-version=latest`, so the style does
  not depend on the package's Dart floor.
- `scripts/sync-test-data.sh` takes `QVP_SYNC=pages` to fetch the data release and leave
  the SVG bundle alone. The Flutter and iOS jobs use it and cache `dist/pages` only.
  `scripts/build-engine-android.sh` and `scripts/sync-flutter-web-engine.sh` take
  `QVP_PROFILE`, `dist` by default. The Flutter example job builds its engine under
  `release`, frees the runner's unused toolchains first and caches the cargo registry
  without `target/`, after the Android build ran out of disk on main. The Flutter plugin
  and its example pin `ndkVersion` to the repository's NDK, so Gradle no longer
  downloads Flutter's default NDK beside it.
- The Flutter package's web engine assets, `assets/wasm/qvp_ffi.wasm` and `assets/js/qvp.js`,
  are build outputs and no longer tracked. The release workflow builds them from the tagged
  commit into the pub.dev package, as it does the Android libraries.
  `scripts/sync-flutter-web-engine.sh` produces them locally and the Flutter workflow runs it
  before the analyzer. `scripts/check-structure.sh` fails when either is tracked. The pubspec
  declares their directories, so a native build of a `git:` or `path:` dependency runs without
  them. A web build from such a dependency builds them first (see the package README).
- Shipped binaries build with a new cargo profile, `dist`, which holds the LTO, single
  codegen unit and `strip` settings that `release` held. `release` keeps `opt-level = 3`
  only, so `scripts/check.sh` rebuilds in seconds after one edit. The build scripts,
  `npm run build:wasm` and the Flutter desktop CMake files read `target/<triple>/dist/`.
  `Cargo.toml` declares the internal crate versions once, under `[workspace.dependencies]`,
  and `scripts/check-versions.sh` fails when a crate manifest declares its own.
- Reflow sizes a surah banner's row from its ink and normal line spacing, not its printed slot.
- The engine measures a page for reflow once and keeps the measure: the row unit of every
  word, the air between each word and the one before it, the sajdah lines, the surah frames
  and the group each path is drawn under. A reflow layout, `reflowMaxZoom` and every frame of
  a continuous pinch read it. The clock visits only the paths with a transition running, and
  `colors()` returns the kept display list without a copy. No layout or colour changes: the
  conformance scenarios are byte for byte the same. On page 042 a reflow layout takes about
  a fifth of the time it took, and an idle `tick` about a fortieth.
- `scripts/check.sh` and CI run the same commands once each: `gates` runs the web tests that
  read pages with `QVP_REQUIRE_DATA=1`, so `smoke.mjs`, `scenarios.test.mjs` and
  `passage.test.mjs` fail there without data instead of skipping; `parity` checks the
  table without rewriting it; a `shell` check runs shellcheck over every script; the
  `standards` job calls `scripts/check.sh`; `npm test` builds the wasm first and runs the
  replay tests; `scripts/check-terminology.sh` uses the pinned audit unless
  `QVP_TERMINOLOGY_SCRIPT` names another; Dependabot covers Gradle, pub and the React
  Native package.
- The prose linter that the writing rules name is in the repository, at
  `scripts/ste_lint.py`, under its own MIT notice. `scripts/check.sh docs` prints its report
  for every tracked document. The counts guide a writer and fail no check.
- The pull request template carries the lite passage layout tier, and a line for a change
  that fits no tier, such as CI. `CONTRIBUTING.md` lists four tiers. The template listed
  three.
- The test and example scripts and CI fetch `data-v0.5.0` by default. Its pages are
  byte-identical to `data-v0.4.0`. It adds `ornaments.qvo`, which holds ayah medallions only.
  The web smoke test skips its dress-by-style checks when no style in the set has all three
  ornament kinds.
- The React Native workflow compiles the Android module's Kotlin in release as well as in
  debug. It also runs when the Kotlin library's build file changes. Such a change broke the
  module once (#83) and now fails CI. The job installs the Android SDK, NDK and CMake the
  library's build reads. Gradle no longer downloads them mid-build.
- Flutter: `QvpPageView` caches the base ink and the ornament layer as `ui.Picture`
  recordings in layout units, where it recorded rasters at the current transform before. A
  pan or a pinch now replays the picture instead of redrawing the page. The ink and the
  draw-list keys carry the engine layout's offsets and the `surahFrames` flag, and the
  ornament layer is keyed on `QvpDressInfo.revision` and held per page, because a dress
  changes the colour and stroke width the picture bakes in.
- Flutter: `engine.dart` splits into `types.dart`, `page.dart`, `atlas.dart`,
  `ornaments.dart`, `passage.dart` and a backend interface. `QvpEngine` holds a
  `QvpBackend`, so the Dart API no longer names `dart:ffi` types and the same code compiles
  for web.
- Flutter: the native backend marshals input through a bump allocator over one scratch
  buffer, in place of an allocation per call. A nested call takes a slice of its own, so
  `text()` can pass two separators without the second overwriting the first.
- The Flutter package is `dart format` clean, and its workflow checks the formatting before
  it analyses. `docs/standards/CODE-STYLE.md` names the tool for Dart, and its section order
  matches the header it describes.
- `scripts/set-version.sh` stamps the default `qvpVersion` in `packages/android/build.gradle.kts`
  and `CFBundleShortVersionString` in `packages/ios/example/project.yml`.
  `scripts/check-versions.sh` checks both, and `docs/standards/VERSIONING.md` names the two
  files. The Android default was `0.1.0-SNAPSHOT` and is now the plain workspace version, so
  `publishToMavenLocal` needs no `-PqvpVersion` flag.
- The documents say what is true today. The README, the package READMEs and `docs/MEASURED.md`
  name the published version 0.7.0 and the measured wasm size. `docs/HOW-IT-WORKS.md` names the
  header as the function list. `docs/LITE-PASSAGES.md` names the npm test command. `docs/API.md`
  documents seven header symbols it left out: `qvp_layout_omitted_paths`,
  `qvp_layout_path_groups`, `qvp_sideways_drag`, `qvp_swipe_pages`, `qvp_zoom_at_step`,
  `qvp_zoom_carried` and `qvp_zoom_is_zoomed`. `docs/standards/CODE-STYLE.md` says review
  enforces the JavaScript, Kotlin and Swift doc blocks until the three linters it named are set
  up (issue #141).
- The FFI crate is one module per header section (`crates/qvp-ffi/src/page.rs`, `text.rs`,
  `hit.rs`, `view.rs`, `layout.rs`, `style.rs`, `highlight.rs`, `crop.rs`, `dress.rs`,
  `atlas.rs`, `passage.rs`, `names.rs`, with the shared structs and helpers in `types.rs`,
  `convert.rs` and `abi.rs`) instead of one file. The header and the 173 exported symbols are
  unchanged. `scripts/check-parity.py` reads every file under `crates/qvp-ffi/src/`. One
  behaviour note: `qvp_layout_groups`, `qvp_layout_repeats`, `qvp_layout_path_groups`,
  `qvp_layout_omitted_paths` and `qvp_layout_row_words` now write a truncated copy when the
  buffer is short and return the total count, as the header says every array output does.
  They wrote nothing in that case before. `cargo run -p qvp-ffi --release --example bench`
  times the getters a renderer calls every frame through the C ABI.
  `scripts/build-engine-android.sh` copies the header to the Android library, as its docs say.
- The getters a renderer calls every frame copy less and return the same numbers. A layout
  keeps the draw list it built last and the band it was for, so the fill call after a count
  call copies that list. `qvp_layout_placements` reads the groups in place.
  `qvp_highlight_boxes_view` and `qvp_mask_boxes_view` reuse one buffer and no longer copy the
  line shifts or the boxes of a highlight that is not moving. A `gap_bias` below 0 in
  `QvpHitOptions` and in `qvp_hit_areas` and `qvp_hit_areas_view` now means the engine
  default, 0.6, as a `max_distance` of 0 or less already means no limit.
- The core crate's reflow is a `reflow/` module with one file per step: row units, breaks,
  horizontal and vertical placement, banners and the sajdah line. `Page::from_data` runs
  named load steps in `load.rs`, and the words sidecar parser is in `sidecar.rs`. The unit
  tests share one fixtures module and sit in one file per area. Layouts, hits and the C ABI
  do not change.
- Android and Flutter: a page view frame where nothing changed asks the engine for the clock
  and nothing else. The views keep the styled paths, the highlight and mask boxes with their
  paths, and the dress readout until a call on the page, a new layout or the clock changes
  them. Small value keys replace the string keys of the base ink, the ornament layer and the
  draw list. On Android such a frame allocates nothing: on page 042 in the API 35 emulator it
  allocated 19 objects, or 1,071 with a highlight and a mask (`docs/MEASURED.md`). The
  numbers the views draw do not change.

### Removed
- **Breaking.** Flutter: `QvpEngine.resolveLibrary`, `QvpEngine.scratchBytes` and
  `QvpEngine.str` are gone. All three named `dart:ffi` types or the native scratch, which
  cannot sit on a platform-neutral class. `QvpNativeBackend` holds them now. Pass a library
  to `QvpEngine(library)` or a path to `QvpEngine.open(path:)` as before. Before 1.0 a
  removal takes a minor bump (`docs/standards/VERSIONING.md`), so this release is 0.8.0.
- **Breaking.** The pinch limits that each page view kept for itself are gone, because the
  engine applies them. The floor is the fitted page. Flutter: `kMinZoom` and `kMaxZoom` are
  gone. Use `QvpDefaults.maxZoom` and `QvpPageView.maxZoom`. `QvpPageView.minScale` and
  `maxScale`, which did nothing, are gone. `QvpViewController.zoomBy` takes `min` and `max`
  in place of `minScale` and `maxScale`. Android: `QvpPageView.MIN_ZOOM` is gone.
  `QvpPageView.MAX_ZOOM` stays and is `QvpDefaults.MAX_ZOOM`. iOS: `QvpViewPolicy.minZoom`,
  `zoomedThreshold`, `swipeAxisRatio`, `swipeDistance`, `swipeVelocity`, `clampZoom(_:)` and
  `clampZoom(_:fit:)` are gone. Use `QvpZoom.isZoomed(_:fitScale:)`,
  `QvpViewPolicy.swipeDirection(translation:velocity:)`, and `clampZoom(_:fit:ceiling:)` or
  `QvpView.zoomAbout`.

### Fixed
- Flutter: `flutter analyze` no longer warns on a fresh clone that the example's
  `assets/pages/` directory is missing. The directory holds a tracked `README.md`, and
  `.gitignore` keeps that file while it ignores the page data. The rule `pages/` now matches
  only the root `pages/`.
- Flutter: a call on a disposed `QvpEngine` throws `StateError('QvpEngine was disposed')` on a
  native build. A page, atlas or name call after `engine.dispose()` reached freed scratch
  memory. Freeing a page, atlas, passage or ornament set still works afterwards.
- `docs/API.md`: the "Every symbol" table has a row for each of the 173 header functions, in
  the header's order. It had 139 rows and left out the view, zoom and reflow functions and
  five layout getters. `scripts/check-parity.py` fails when a header function has no row.
- `scripts/sync-android-test-data.sh` runs under the bash 3.2 that macOS ships. It used
  `mapfile`, which that bash lacks, so the script failed on a Mac.
- The exact hit tests fill their hit with the core's conversion, as the gap-aware hit
  tests do. They are `qvp_hit_test_exact` and `qvp_hit_test_exact_view`, and `hitTestExact`
  and `hitTestExactView` in every wrapper. A hit on a decoration reports the line of the
  decoration's first path. It reported `QVP_NONE`: -1 in the wrappers, and `Int.MAX_VALUE`
  in Kotlin and in React Native on Android. A hit on the box of a word or a decoration,
  outside its ink, reports `is_exact` 0. It reported 1. `conformance/scenarios/hit.json`
  holds one point of each kind, and the web, Swift, Dart and Android tests replay it. The C
  ABI is unchanged.
- React Native: the Android module reads the camelCase names of the TypeScript types, so
  `wordForm`, `text`, `search` and `selectionText` with `'rasmImlai'` use that form, not the
  default. `rubuAlHizb` and the highlight height `'lineSpacing'` now resolve too. The snake
  and upper spellings still work. A word's `forms` and the page's `forms` use the same
  camelCase names as the `Form` type.
- Android: `QvpColor.parse` and `QvpColor.withAlpha` round alpha to the nearest of 255
  steps, as the Swift, Dart and web wrappers do. They truncated, so alpha 0.5 gave `0x7f` on
  Android and `0x80` everywhere else. A NaN alpha clamps to 0 in every wrapper, where
  Swift trapped, Dart threw and React Native returned a malformed colour.
- `scripts/check-parity.py` reads a hex colour whole. It stripped every trailing `f` as a
  suffix, so `0x231f20ffu` compared as `0x231f20` and a wrapper colour without its alpha
  byte passed. A failed default now also stops the summary from reporting agreement.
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
- Every pan, zoom and view computation in the page views goes through the engine. The views on
  iOS, Android and Flutter no longer invert the view transform for a tap, place a magnifying
  pinch or draw the zoomed line themselves: they call `viewToLayout`, `viewZoomAbout` (the
  fitted page as the floor, the host's `maxZoom` as the ceiling) and `zoomIsZoomed`, pan a
  drag with `viewPan`, and each holds the view a drag or a pinch produces with `dressClamp`.
  React Native's `hitTestView` and `hitTestExactView` invert the Android view's pan and zoom
  with `viewToLayout`. When the fingers of a stepped pinch come back to the step it began on,
  the engine lays the page out at that step again. Before, it kept the step the pinch passed
  through. Every page view and the web example follow one pinch rule, stated in `docs/API.md`:
  the engine zooms about the focal point the gesture began on, by the factor of the whole
  gesture, and the host pans the answer by the drift of the focal point. Two fingers drag the
  page on every platform again, and a step committed in the middle of a gesture anchors on the
  view the last frame returned. The Flutter view drags with one finger, which it did not do
  before, and its `QvpViewController.zoomBy`, `panBy` and `toView` call the engine. On iOS, a
  pinch that ends while the reader selects no longer leaves the one-finger drag switched off.
  `zoomSpec` keeps the host's reflow knobs on the printed page on every wrapper. Flutter's
  `QvpViewController.zoomBy` stops at the fitted page, and a controller that a host hands to a
  new view keeps working. `conformance/scenarios/zoom.json` holds the engine's answers, and
  every wrapper test replays them.
- A malformed page, atlas or ornament file is an error from the decoder, not a panic or
  an abort. On wasm32 a panic is a trap, so a damaged download could take a host app down.
  The page decoder checks the magic, the version, `quant`, every count against its
  section and every cross reference before the engine indexes by one, and `Error::Bounds`
  names the table. It bounds each allocation by the bytes that could encode it and checks
  its arithmetic. `docs/FORMAT.md` lists what a reader rejects. The words sidecar reader
  rejects a lone surrogate and brackets nested past 64 deep. In Rust, `Page::from_data`
  now returns `Result` and runs `PageData::validate` first. The C ABI is unchanged.
- Flutter: a highlight band no longer freezes part way through a transition, and a removed
  band no longer stays on the page. The engine's highlight boxes depend on the clock, so the
  band cache clears on every frame rather than on a revision change.
- The Flutter and React Native examples build from a fresh clone. The root `.gitignore`
  ignored every PNG, so git never tracked the launcher icons and launch images that their
  Android manifests and the Flutter example's iOS and macOS asset catalogs name. The rule
  now covers the repository root only, and the templates' icons are tracked. The React
  Native example also gains the template's `debug.keystore`, which its Gradle signing
  config names and its `.gitignore` already allows. The Flutter example gains the
  template's `web/` folder, and the Flutter workflow builds the example for Android and
  web, so a missing file fails CI.
- Flutter: styled paint composites with `srcOver`. With `src`, a styled colour part way
  through a fade wrote its alpha over the paper rect in the same layer and opened a
  translucent hole.
- Flutter: a styled path the layout leaves out of the draw list is skipped. The fallback
  read `pathLine()`, which mixed a printed line number into a list of placements and put the
  glyph somewhere else on a reflowed page.
- Flutter: `QvpPageViewStats.basePaths` counts the paths a replayed picture draws, not only
  the paths of a frame that recorded one.
- Web: `free()` on a page, atlas, ornament set or passage is safe to call twice, and any
  call that reaches the engine on a freed one throws `QvpPage was freed` (or the class's
  name) instead of handing the engine a null handle. Cached records such as `page.words`
  stay readable.
- Web: an input longer than its scratch region, such as a target of over 768 words, a
  separator of over 256 bytes, or a long search string, goes in a block from the engine's
  allocator for the length of the call. Before, it overwrote the struct or the separator
  behind it.
- Web: `page.layout(spec)` and the other layout calls refuse a spec with a field that is
  not a finite number, with a `TypeError` that names the field, and keep the layout in hand.
  A page or ornament set the engine loads but gives no record for fails to load instead of
  leaving a null in `page.words` or `set.list`.
- Web: the wrapper frees a read buffer it outgrows. `engine.free()` frees every page, atlas,
  ornament set and passage still open, then the scratch buffers; `free()` on one of them
  afterwards does nothing, and every call on a freed engine throws `QvpEngine was freed`.
- React Native: the package checks that the native module is linked before it reads the
  module's constants. Without the module, the error now says `QvpModule not linked` instead
  of a `TypeError`.
- Flutter: after a zoom step lays the page out again, `QvpPageView` draws the highlight
  bands and the dress overflow of the new layout. It kept those of the old layout until the
  next call on the page.
- `scripts/check-flutter-bindings.sh` runs `flutter pub get` before it generates the
  bindings, so it no longer fails on a checkout whose `.dart_tool` predates the ffigen
  dependency. It restores `example/pubspec.lock` afterwards, and its failure message says
  what to run by hand.

## [0.7.0] - 2026-10-14

### Added
- `dress`: put another mushaf's or a font's ornaments on a page. A new QVO1 ornament set
  (`docs/FORMAT.md`), built by `qvp-convert ornaments` from `quran-ws/quran-assets`, holds
  ayah medallions, surah bands and page frames. The engine places each one from the page's
  own measurements and hands the host a display list to paint behind the ink; each draw
  carries a layout placement, so a dressed page reflows. Twelve C symbols. Every wrapper
  binds them and paints the ornament layer behind the ink: web, Android, Flutter, iOS and
  React Native. A dress names a `style`, which takes that mushaf's medallion, band and border
  together, and a kind key overrides it. Line art is chosen per kind. `bandGap` sets the air
  between a band and the border, `ayahMarkScale` sizes the medallion against the printed ring,
  and `pageFrameScale` sizes the border, which scales its pattern as a whole. Under reflow a
  band holds its title inside its slot. The layout's fit includes the dress, so the border is
  in view with no host arithmetic, and `qvp_dress_clamp` keeps a pan inside the dressed box.
  A host that scrolls the page itself places it with `qvp_dress_view` (`dressView`), which
  returns the view and the size that hold the whole border. The iOS canvas places a page under
  `hostScrolls` with it and reports the size as `hostPageSize`.
  A band or a border with no slot is refused. The data release ships the redistributable
  subset as `ornaments.qvo`.
- Passages reach every wrapper: `qvp.js` (`engine.loadPassage`,
  `engine.loadBasmalah`, `QvpPassage`, `CanvasRenderer.drawPassage`), the Android SDK
  (`QvpPassage`) and the Flutter plugin (`QvpPassage`, `paintPassage`). Each replays
  `conformance/scenarios/passage.json`, and the web replay runs in the gates. React Native shows
  one as `<QvpPassageView />`, laid out and drawn natively, which closes issue #102.
- A conformance scenario for a cut row too narrow for one word, the ellipsis and the medallion:
  58 passage cases, from 52.
- The Flutter page view takes `maxZoom` and reports `peekScale`, as the iOS and Android page
  views do, and `setZoomMode` switches the pinch to magnify.
- A passage word gives the box of the word alone, without its signs: `QvpPassageWord.word_x0`,
  `word_y0`, `word_x1`, `word_y1`, and `wordX0` to `wordY1` in `qvp.js`, the Android SDK, the
  Flutter plugin, QvpKit and React Native (`wordBox` in `web/lite-passage.mjs`). The word that
  closes an ayah carries the ayah medallion, so its box with signs runs under the medallion; an
  app that underlines a word reads the word's own box instead. `QvpPassageWord` grows from 28
  to 44 bytes, so every caller must use the new header. `conformance/scenarios/passage.json`
  gives each word both boxes, and every wrapper's replay checks the second.

### Fixed
- `surah_headers_view` on a reflowed page returned the printed text block scaled by the banner's
  growth as the frame box, which was wider than the row, and the screen, as soon as the reader
  zoomed in. The frame box is now the row the heading is on; the banner's growth still sets its
  height.
- A surah name whose every path is an ornament has a title box: the decoration's, rather than
  the empty box's sentinel corners. The headings are also measured once per page, where a host
  overlay asked on every pan and zoom frame.
- A passage cut to a row with no room for one word, the ellipsis and the medallion of its last
  ayah placed them outside the layout, left of the padding. The scale now shrinks, once, so that
  every word has room for what follows the cut, and the rows are broken again.
- `zoomSpec` on web, Android and Flutter dropped the host's reflow knobs on the printed page, so
  the first pinch off it reflowed with the engine's defaults. They now keep the knobs with zoom
  0, as QvpKit has since 0.5.0.
- The magnify pinch's ceiling (`maxZoom`) is clamped by the engine, in `qvp_view_zoom_about`,
  on iOS, Android and Flutter, rather than by each platform's own arithmetic. A ceiling of 0 or
  less is now the engine's own ceiling; a ceiling under the fitted page is still the fitted
  page, which `qvp_view_zoom_about` now holds to itself: a `max` under `min` is `min`.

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

### Added
- Passages in the core: `qvp_passage_*` lays out a range of complete ayahs on rows of a given
  width, from the outlines of their pages. Each word goes with its signs: a medallion and a
  sajdah sign with the word that closes their ayah, a division mark with the word that it opens,
  and a sajdah line with the words under it. A range can span two pages. `max_rows` cuts the
  passage after a whole word, keeps room for the host's ellipsis and, with `keep_ayah_mark`,
  places the last ayah's medallion after it. A width of zero or less puts the passage on one
  row. The passage copies what it needs, so the pages can be freed after it is loaded.
- `QvpPassage` (iOS): the passage over the C ABI, with `QvpPassageSpec` and `QvpPassageLayout`.
  The other wrappers bind it next (`docs/API-PARITY.md`).
- `conformance/scenarios/passage.json`: the core's layouts of six ranges at six specs. QvpKit
  replays all of them, and `web/lite-passage.mjs` replays the ones it supports.

### Changed
- `web/lite-passage.mjs` is now a port of the core's passage layout, not a JavaScript-only
  layout. A change to the layout starts in `crates/qvp-core/src/passage.rs`.

## [0.3.1] - 2026-10-05

### Added
- `QvpPageCache.setCurrentPage(_:span:)` (iOS): a host showing several pages at once says how
  many, and the cache keeps the screen before, the screen itself and the screen after loaded
  and safe from eviction — six pages for a two-page spread — so a swipe never lands on a blank
  half. The default span of 1 is the page and its two neighbors, as before.
- `maxZoom` on `QvpCanvasController` and `QvpPageView` (iOS) and on `QvpPageView` (Android):
  a host lowers the ceiling the magnifying glass is clamped to, from the policy's twelve, for
  furniture of its own that scales with the glass. A ceiling under the fitted page is the
  fitted page — a pinch never shrinks the page inside the screen.
  `QvpViewPolicy.clampZoom(_:fit:ceiling:)` is the iOS clamp.
- `peekScale` on the same three: how far the glass is over the fitted page — 1 at rest and in
  every mode but `.magnify`. A host overlay divides it out of the view transform to draw its
  furniture once at the fitted size and let the glass scale that one raster, instead of
  drawing it again at every size a pinch passes through.

### Changed
- iOS `QvpPageCanvas` adds a reveal to its cached ink instead of drawing the page again. A
  reveal only takes paths out of the styled set, so the paths it frees are filled onto the band
  already cached, and a band the revealed word is not on is kept as it is. A memorization review
  reveals a word at a time: on a page reflowed to its top zoom step a reveal cost ~15 ms and now
  costs 4–9 ms, measured on macOS.
- iOS `QvpPageCanvas` reads the engine clock, the styled paths and the highlight and mask boxes
  once per frame and shares them between the canvases a tall page is drawn as, rather than once
  per canvas.
- npm releases use GitHub trusted publishing, as crates.io and pub.dev already did, so the
  release workflow needs no `NPM_TOKEN`.

### Fixed
- iOS `QvpPageCanvas` draws a page taller than Core Animation's 8,192-px layer limit as a stack
  of canvases, each under it and cut on a whole pixel, with the cached ink band and the draw
  list kept per slice. A reflowed page at its top step on a phone is ~8,500 px; as one layer it
  was rasterized to fit and stretched back, so every glyph went soft and a surah name read as
  bold. A page that fits is one canvas, as before.
- iOS `QvpPageCanvas` draws its cached ink at the bitmap's own size. Stretched to a band a
  fraction of a pixel shorter, the bitmap was resampled, and rows down the page came out
  blended with their neighbours.
- Code releases now fail when registry credentials are missing, skip npm and CDN artifacts
  already published during a retry, and publish verified engine artifacts to the CDN even when
  a registry fails.

## [0.3.0] - 2026-09-21

### Added
- Optional `@quran.ws/engine/lite/passage` lays out complete ayah ranges in JavaScript without Wasm, including ranges across pages. It keeps the original word outlines, every ayah medallion, and the relevant division and sajdah signs. Synthetic, Rust-fixture and 604-page checks cover it.
- The lite geometry decoder exposes line, ayah, decoration and text metadata already present in QVP files. The wire format is unchanged.
- The page-data build emits frame-free surah titles as individual and combined QVP and SVG
  assets, plus a lossless OpenType/CFF WOFF2 font, CSS and a metadata map. Frames remain in
  the page files; `atlas.qva` remains the cross-Mushaf lookup and search index.
- `qvp_surah_headers` and `qvp_surah_headers_view`: the two boxes a host needs to draw its
  own surah frame. The first is the box a frame fills, the page's text block wide and the
  heading's row tall. The second is the title ink inside it. Both leave out a native frame,
  and the view call has already applied the layout's move of the heading's line. Every
  wrapper binds them.
- `surah_frames` on the layout spec controls source-native frames around surah names. It
  defaults on for the printed page; a host that supplies its own frame can turn it off.
  Reflowed titles and the reusable title assets remain frameless.
- `qvp_layout_printed_height`: the page's height laid out for a spec at the printed pitch, in
  viewport px — `content_h` before fill-height adds any leading. A host deciding whether a page
  fits a box, or how far to shrink it to keep it whole, asks this before it sizes the canvas,
  instead of re-deriving the crop and the grid a short page sits on. The iOS controller
  answers it for a width with its own knobs (`printedHeight(forWidth:)`).
- `banner_zoom` on the layout spec caps how big a surah name or a basmalah gets as the reader
  zooms in, as a multiple of its printed size. Left at 0 a banner grows with the words around
  it until it fills the row — about five times the print for a surah name — which a host that
  draws its own frame around the printed name cannot follow. 1 holds it at the print. It is a
  layout knob, not a reflow one: the zoom control fills the reflow knobs in itself, so a host
  that pinches never gets to set one there.
- `QvpCanvasController.printedPitch` (iOS): what a PRINTED row is worth in the canvas's box,
  in page units — the print's pitch opened up by `fillHeight`. A host that sizes its own
  furniture to a printed row needs one answer whichever layout is in force, and
  `currentLayout.lineSpacing` is not it: that reports the spread pitch on a printed page and
  the printed pitch once the page has reflowed onto rows of its own.
- A reader who zooms in gets the page reflowed onto rows of the screen's own width: the ink
  grows, fewer words fit a row, the rest move down, and the page scrolls. Each page carries
  its own zoom steps, chosen so the rows break best near each nominal size.
- The reader's zoom control, which the engine owns: `qvp_zoom_pinch`, `qvp_zoom_to_step`,
  `qvp_zoom_mode`, `qvp_zoom_spec`, `qvp_zoom_carried`, `qvp_zoom_at_step` and
  `qvp_zoom_is_zoomed`. A pinch reflows onto the page's own steps by default; a free reflow
  zoom and a plain magnify are the other two modes. A step takes the same small reach to
  leave either way, and a pinch never shrinks the page inside the screen.
- `qvp_layout_draw_list` gives the whole of what a layout draws as `{path, placement}`
  pairs, so one loop draws any page, reflowed or not.
- `qvp_sideways_drag` says whether a sideways drag pans the page or turns it, and
  `qvp_swipe_pages` says how many pages a released drag turns, in reading order: a mushaf
  is read right to left, so a flick to the right turns to the next page.
- iOS and Android draw a reflowed page, cache the ink as a band of the page rather than
  redrawing on every scroll event, and turn one page per swipe. The Android demo is built
  on Material 3.
- Rust releases use crates.io trusted publishing, and Flutter releases include the Android
  engine and publish `qvp_flutter` to pub.dev.
- Every example app is built by CI: the Android example, the React Native example's
  typecheck, the Flutter example's analysis in its own package, and a parse of the web
  example. An example that stops compiling now fails the build.
- The parity check reads the published JavaScript entry points and rejects an
  abbreviation the naming standard replaced.
- `latest.json` beside each family names its current version, so a consumer can
  resolve the newest release without knowing the tag.
- The wasm, Apple and Android builds are published to `cdn.quran.ws/engine/`.
- `scripts/cdn-put.sh`, the shared upload library.

### Changed
- Page data release `data-v0.4.0` adds the surah-name assets under `surah-names/`: the 114
  titles as individual and combined QVP and SVG, and the WOFF2 font with its CSS and metadata
  map. Every page, word sidecar and atlas is byte-identical to `data-v0.3.0`. It is served as
  `cdn.quran.ws/qvp/v0.4.0/`; `scripts/sync-test-data.sh`, the wrapper page sync scripts and
  CI default to it.
- Page data is rebuilt from `quran-svg-elements` v1.1.2, which moves ink that belongs to a
  surah name out of the basmalah beside it, on pages 77, 282 and 428. The other 601 pages
  are byte-identical to the previous data release. The release is `data-v0.3.0`, served as
  `cdn.quran.ws/qvp/v0.3.0/`; `scripts/sync-test-data.sh`, the wrapper page sync scripts and
  CI default to it.
- `@quran.ws/engine/lite` returns `index`, `lineIndex` and `ayahIndex`, the names the
  main entry point already returned. It kept the abbreviations the naming standard
  replaced, because the parity check read only `web/qvp.js` and `web/index.mjs`.
- Page data is rebuilt from `quran-svg-elements` v1.1.1, which redraws the ayah
  medallions to the ones the printed mushaf uses. All 604 pages change. The
  decomposition is the same, 6,236 ayahs and 77,432 words, and every `NNN.words.json`,
  `atlas.qva` and `atlas.json` is byte-identical to the previous data release. Pages 1
  and 2 no longer carry a duplicate ornament, so the ornament count matches the marker
  count on every page. The release is `data-v0.2.0`. `scripts/sync-test-data.sh` and CI
  default to it.
- Page data is published to `cdn.quran.ws/qvp/<version>/` instead of
  `qvp.quran.ws/<version>/`. The old hostname redirects, so existing URLs still
  resolve. One host now carries the releases of the whole stack, each repository
  in its own folder (`docs/CDN.md`).

### Fixed
- iOS `QvpCanvasController` under `hostScrolls` measures the layout in `hostViewportHeight`,
  the box the host looks through, never in its own canvas — which, once the host sizes it to
  the page, is the layout's output: fill-height read it back as the viewport and grew the
  page by the host's padding on every pass. A printed page too tall for that box is no longer
  shrunk to it either, nor centred as if it had been — a printed layout's `fitX` goes with its
  `fitScale`, and applied at scale 1 it pushed the page off to one side by half the width the
  shrink would have freed. That page is what the host's scroll view is for, and `fitScale`
  stays the engine's answer for a host that would rather shrink. Both knobs lay the page out again
  when set, and the band a pinch paints follows the view transform, so a magnify peek on a
  host-scrolled page no longer leaves a blank box under the fingers.
- A native surah frame stored as `PathKind::Ornament` stays with the printed page but no
  longer freezes the title at the frame's width when the page reflows. The reflow omits the
  frame from drawing, sizing and hit testing; the title keeps growing with the reader. On the
  printed page, exact hit testing follows the visible frame ink instead of treating its large
  transparent centre as part of the title.
- `qvp_layout_line_spacing_to_fill` answers the spacing the page is really laid out at. It
  measured the full printed width and the page's own height against the viewport, while
  `qvp_layout` fits the CROPPED width and sits a short page on the grid a full page fills —
  so a host that crops the printed side margins was told a multiplier several percent above
  the one in force, and a quarter above it on a page whose margins are most of its width.
  Both read one answer now, so they cannot drift again. `conformance/scenarios/layout.json`
  carries the corrected value for every cropped case.
- The Flutter `QvpPage.zoomSpec` carries `bannerZoom` through. It rebuilds the spec field by
  field and left that one out, dropping the cap on the only layout it applies to.
- `QvpCanvasController.zoomSteps` (iOS) is empty until the canvas has a size, as
  `QvpPageView.zoomSteps` already was: `zoomToStep` refuses without one, so a host drawing a
  size control off it showed the control live over a page it could not move.
- A page draws what is inside its own box and nothing beyond it. The artwork for page 17
  puts that page's printed page number below the box and its running head above it — it is
  the only page of 604 that draws anything outside — and every host drew that ink wherever
  the layout happened to put it. The paths, their boxes and the path numbering are all
  unchanged, so a crop and an SVG export still carry every stroke the artwork drew.
- The Kotlin library module (`packages/android/qvp`) no longer applies the Maven publishing
  plugin itself; the Android SDK's root build applies and configures it. A root build that
  only needs the module to compile — the React Native example, which includes it as
  `:qvp` — configured with `Plugin [id: 'com.vanniktech.maven.publish'] was not found`
  since the plugin arrived, so the React Native Android module could not be built in this
  repository (#83). `:qvp:publishAndReleaseToMavenCentral` is unchanged.
- The React Native Android module compiles: its view manager was missing the import of
  `QvpDefaults`, and its page view called a `centre()` that does not exist. Both had
  never been through a compiler, which is what #84 is for.
- The React Native example typechecks again. It held the ayah word count as
  `complete` where the API returns `isComplete`, and called a `setLineGap` that no
  longer exists. Its lockfile recorded the linked library at 0.1.0.
- The iOS demo builds again. It read `QvpAtlasSurah.n`, which the naming standard
  renamed to `number`, and the surah sheet was one expression larger than the
  Swift type checker would finish. The iOS job piped the build into `tail`, so it
  took `tail`'s exit status and reported a failed build as a pass.
- The CDN publish verifies the bundle by its digest. It required a `br`
  Content-Encoding, which the edge never sets, because brotli is the bundle's
  file format and the client decodes it.
- Publishing documentation now reflects the packages and versions available from Maven Central,
  Swift Package Manager, npm and crates.io.

## [0.2.2] - 2026-09-14

### Added
- QvpKit can be installed from the repository as a remote Swift package. SwiftPM downloads
  the release XCFramework and verifies its checksum.

## [0.2.1] - 2026-09-14

### Added
- Android releases publish `ws.quran:qvp-android` to Maven Central when its credentials are
  configured.

### Fixed
- Android release AARs use 16 KiB-aligned 64-bit native libraries and are attached to each
  GitHub release with a SHA-256 checksum.

## [0.2.0] - 2026-09-13
### Changed
- The C header is renamed to the naming standard (`docs/standards/NAMING.md`), and every
  wrapper follows. 0.2.0 is pre-1.0, so no old name is kept as an alias; the old → new table
  at the end of this section is the migration guide. The engine version is `qvp_version`
  and the page format version, unchanged at 1, is `qvp_format_version`.
- Hit tests: `qvp_hit_test` and `qvp_hit_test_view` are the gap-aware calls (formerly `_ex`);
  the exact-outline variants are `qvp_hit_test_exact` and `qvp_hit_test_exact_view`. One
  `QvpHit` struct for all four (`word, path, deco, line, distance, is_exact`); the exact
  variants fill `line` and report `is_exact` 1. `QvpHitOptions.exact_first` is `prefer_exact`.
  Wrappers: `hitTest`, `hitTestView`, `hitTestExact`, `hitTestExactView`, `preferExact`, `isExact`.
- Rectangles: `qvp_hit_areas` (was `hit_boxes`, type `QvpHitArea`), `qvp_highlight_boxes_view`,
  `qvp_mask_boxes_view`, `qvp_word_bands` (was `band_boxes`), `qvp_crop_bounds` (type
  `QvpCropBounds`), `qvp_word_bounds_view`. Wrappers: `hitAreas`, `highlightBoxesView`,
  `maskBoxesView`, `wordBands`, `cropBounds`, `wordBoundsView`.
- Verbs: the mask calls pair `mask` with `unmask` (`qvp_mask_word`, `mask_all`, `mask_back`,
  `unmask_word`, `unmask_all`, `unmask_next`; wrappers `maskWord` … `unmaskNext`); the reveal
  readers are `qvp_reveal_position` and `qvp_reveal_step_count`; the style hide is
  `qvp_style_hide` (wrapper `hide` unchanged). Highlights: `qvp_highlight_add`, `_move`,
  `_restyle`, `_remove`, `_clear` (wrappers `highlight`, `moveHighlight`, `restyleHighlight`,
  `removeHighlight`, `clearHighlights`). Lookups: `qvp_target_words` (was `resolve`),
  `qvp_atlas_search_surahs` (was `find_surah`), `qvp_atlas_division_of` (was `_at`; wrappers
  `divisionOf`, `juzOf`). Counts: `qvp_surah_count`, `qvp_atlas_page_count`
  (`atlas.pageCount()`), `qvp_atlas_surah_count`, `qvp_styled_paths` (`styledPaths()`).
  Colours: `qvp_colors` (was `paint`; `colors()`), `qvp_style_recolor` (`recolorStyle`),
  `qvp_style_default_color` (`setDefaultColor`); `unstyle` is `removeStyle`. One `qvp_text`
  taking a target replaces the word-list and target pair.
- Discriminators take their enum's name: `QvpDecoInfo.decoration` (`QVP_DECORATION_*`, was
  `QVP_DECO_*`), `QvpDivision.division` (`QVP_DIVISION_*`, was `QVP_DIV_*`), `QvpTarget.target`,
  `QvpSelector.selector` (`QVP_SELECTOR_*`, was `QVP_SEL_*`); `QVP_HIGHLIGHT_*` was `QVP_HL_*`;
  `QVP_BAND_LINE_SPACING` was `QVP_BAND_PITCH`; `qvp_arabic(op)` takes `QVP_ARABIC_*`. The search
  option is `loose_match` and a match reports `is_loose_match` (wrappers `looseMatch`,
  `isLooseMatch`). `QvpSurahInfo` is `QvpSurah`.
- Full words: `qvp_decoration_info` and `QvpDecorationInfo` (was `deco`); fields `decoration`,
  `n_decorations`, `ayah_mark_decoration`, `banner_decoration`, `line_number`, `ayah_index`,
  `line_index`, `number` (was `n` on `QvpDivision` and `QvpAtlasSurah`); parameters `index`,
  `word_index`, `ayah_index`, `view_x`, `view_y`; `QVP_SELECTOR_DECORATION` and
  `QVP_SELECTOR_DECORATION_INDEX`. Wrappers: `decorations`, `nDecorations`, `decoration`,
  `ayahMarkDecoration`, `bannerDecoration`, `onDecorationTap`, `Sel.decoration`,
  `Sel.decorationIndex`, `index`, `lineNumber`, `ayahIndex`, `lineIndex`, `number`.
- Layout: one name for one concept. `qvp_page_line_spacing` (was `natural_pitch`;
  `page.lineSpacing`), `QvpLayout.line_spacing` (was `pitch`), `QvpLayout.offset_x` /
  `offset_y` (were `ox` / `oy`), `QVP_BAND_LINE_SPACING` (was `QVP_BAND_PITCH`).
  `QvpLayoutSpec.line_gap` is gone: leading is one multiplier, and
  `qvp_layout_line_spacing_to_fill` (was `layout_gap_to_fill`) returns that multiplier.
  `QvpLayoutSpec.nominal_lines` is `grid_lines` (0 = the page's grid) and `qvp_page_grid`
  reports the grid (`QvpGrid {lines, line_spacing}`); `QVP_DEFAULT_GRID_LINES` was
  `NOMINAL_LINES`. The free `qvp_gap_to_fill` is gone and `qvp_wasted_fraction` is
  `qvp_layout_wasted_fraction(page, spec)`. The page views drop `lineGap`; the conformance
  scenarios carry `lineSpacingToFill` and `wastedFraction`.
- Booleans are one byte: `is_exact`, `prefer_exact`, `fill_height`, `is_loose_match` are
  `uint8_t`, as are the boolean parameters (`normalize`, `loose_match`, `keep_ayah_marks`,
  `by_ayah`, `ayah_marks`, `reverse`) and the boolean returns (`qvp_has_form`, `qvp_tick`,
  `qvp_highlight_move` / `_restyle` / `_remove`, `qvp_mask_word`, `qvp_unmask_word`,
  `qvp_reveal_goto`). `qvp_ayah_word_count` reports `is_complete`; `qvp_selection_text`
  takes `include_citation`.
- `qvp_version` returns the engine version as a string (`0.2.0`); `qvp_format_version`
  returns the page format version. Wrappers: `engine.version()` and `engine.formatVersion()`.
- Highlight and mask boxes clamp their corner radius to half the box's shorter side in the
  engine, so every renderer draws the same shape.
- Zoom limits are 0.5 to 12 times the fitted scale on every platform (web and Flutter were
  0.2 to 40).
- FFI: every `qvp_*` entry point catches a panic in the engine and returns its error value
  (0, -1 or null) instead of aborting the host; the release profile no longer sets
  `panic = "abort"`.
- Every platform's demo app lives in `example/`: `packages/ios/example`,
  `packages/android/example` (Gradle module `:example`), `web/example/`. The web build
  writes `dist/web/` and reads pages from `dist/pages/`. The iOS README lives inside
  `QvpKit/`; the design spec lives in `docs/design/` with a historical banner.
- iOS: a closed page is inert. A released cache leaves a retained controller's page open.
  The cache no longer traps when pages load before `setCurrentPage`.
- Repository: one `.gitignore`; xcodegen generates `Demo.xcodeproj` and git no longer tracks it. The iOS demo
  zip's README lives beside its script. `gen-mark-table.py` writes the table and checks it.

### Added
- `QvpViewPolicy` in QvpKit: the zoom limits, zoomed threshold and swipe classifier both iOS
  renderers share. `docs/API-PARITY.md` lists every platform convenience.
- Parity: every declared gap names its kind (issue, native, declarative, list form, not
  applicable) and the platform-level gaps have issues (#40 Flutter iOS, #41 React Native
  iOS, #42 React Native tarball). New bindings: web `engine.version()`, `engineName()`,
  `markFromName()`, `atlas.pages()`, `atlas.json()`; Android `QvpEngine.engineName()` and
  `QvpPageView.layoutSpec()`; React Native `hitTest`, `hitTestEx`, `hitTestView`,
  `layoutGapToFill`, `markCategory`, `engineName`, `nameCount`, `nameId` and a `from`
  field on the `mask` prop.
- `docs/API.md` lists every C symbol with its reference-wrapper spelling and what it does;
  the 32 that no section named are documented.
- Defaults: `QVP_DEFAULT_*` in the header, defined once in `crates/qvp-core/src/defaults.rs`
  (ink, highlight colours, padding and seam, selection band, gap bias, tap distance, nominal
  lines, aspect slack, mask colour, padding and radius, reveal lit and grey, crop padding) and
  mirrored as `QvpDefaults` in every wrapper; the parity check fails when any copy differs.
- The terminology audit passes with zero findings and CI fails on any new one. Code
  comments and documents use the canonical spellings; the shared search-fold
  specification and its fixtures are excluded with a written reason, since their case ids
  belong to the cross-repository spec.
- Mask: `qvp_mask_transition(page, ms)` (iOS `maskTransition`) fades `hide` words in and out
  on the engine clock instead of switching at once; the ink keeps its colour and only its
  alpha moves, on an ease-in-out curve (other colour transitions keep easing out). 0 (the
  default) keeps the instant switch; `unmask` resets it. Bound on iOS; declared as a gap for
  web, Android, Flutter and React Native in `docs/API-PARITY.md`. iOS: `QvpPageCanvas` starts
  a transition's frames in the update that begins it, and its renderer reads the frame's date
  so every timeline tick redraws.
- Names: `qvp_name(table, id)`, `qvp_name_id(table, name)`, `qvp_name_count(table)` over the
  mark, kind, family, category, decoration, division and place tables. Every wrapper reads
  its names from the engine at start-up; the five hand-written mark tables and the place,
  division and decoration lists are gone. React Native's kind and decoration names now
  match the engine's (`ayah_number`, `ayah-mark`); an unknown name resolves to 255, not 0.
- `docs/FORMAT.md` specifies the QVP1 page format and the QVA1 atlas byte by byte;
  `docs/DATA.md` records which mushaf the data is, its source release, how it is built and
  its terms. The format crate's top comment describes the on-disk layout correctly.
- Layout: `QvpLayout.fit_scale`, `fit_x`, `fit_y` (the view transform that shows the whole
  content), `QvpLayoutSpec.crop_left`, `crop_right` (cut printed side margins) and
  `max_aspect_slack` (bound the content width by the page aspect), and
  `qvp_layout_gap_to_fill(page, spec, max)`. Every wrapper reads the fit from the engine
  instead of computing it; `conformance/scenarios/layout.json` records the engine's answers
  for 40 viewport cases and the wrapper tests replay them.
- CI: `ios.yml`, `flutter.yml`, `react-native.yml` per platform; `nightly.yml` (all 604 pages,
  benchmark); `release.yml` on `vX.Y.Z` tags; `scripts/set-version.sh`, `scripts/package-data.sh`.
- CI: `ci.yml` with the `engine`, `gates`, `standards` and `web` jobs; `scripts/check.sh`
  runs the same checks locally; `scripts/sync-test-data.sh`, `check-parity.py`,
  `check-versions.sh`, `check-structure.sh`, `check-terminology.sh`; `docs/API-PARITY.md`.
- `rust-toolchain.toml`, `rustfmt.toml`, `.editorconfig`, `.mailmap`, `CODEOWNERS`, pull
  request and issue templates, Dependabot.
- `docs/standards/`: naming, API design, code style, structure, versioning, releasing and
  testing standards. `CONTRIBUTING.md`, `AGENTS.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`.
- iOS: six page-cache lifecycle tests.

### Removed
- Three unreferenced React Native screenshots.

### Old → new

The complete rename table, copied from `docs/API-PARITY.md`.

#### Functions

| cluster | old C | new C | old wrapper | new wrapper | why |
|---|---|---|---|---|---|
| rectangles | `qvp_hit_boxes` | `qvp_hit_areas` | `page.hitBoxes` | `page.hitAreas` | a partition of each line, not a rectangle the app draws |
| rectangles | `qvp_highlight_boxes` | `qvp_highlight_boxes_view` | `page.highlightBoxes` | `page.highlightBoxesView` | viewport pixels, so `_view` |
| rectangles | `qvp_mask_boxes` | `qvp_mask_boxes_view` | `page.maskBoxes` | `page.maskBoxesView` | viewport pixels, so `_view` |
| rectangles | `qvp_band_boxes` | `qvp_word_bands` | `page.bandBoxes` | `page.wordBands` | the band of each word, page units |
| rectangles | `qvp_crop_box` | `qvp_crop_bounds` | `page.cropBox` | `page.cropBounds` | an extent you read |
| rectangles | `qvp_word_box_view` | `qvp_word_bounds_view` | `page.wordBoxView` | `page.wordBoundsView` | an extent you read, viewport pixels |
| hit tests | `qvp_hit_test` | `qvp_hit_test_exact` | `page.hitTest` | `page.hitTestExact` | the exact-outline variant is the special case |
| hit tests | `qvp_hit_test_view` | `qvp_hit_test_exact_view` | `page.hitTestView` | `page.hitTestExactView` |  |
| hit tests | `qvp_hit_test_ex` | `qvp_hit_test` | `page.hitTestEx` | `page.hitTest` | gap-aware is the common case; `_ex` is banned |
| hit tests | `qvp_hit_test_view_ex` | `qvp_hit_test_view` | `page.hitTestViewEx` | `page.hitTestView` |  |
| hide and reveal | `qvp_hide` | `qvp_style_hide` | `page.hide` | `page.hide` | the style prefix, like every subsystem |
| hide and reveal | `qvp_hide_word` | `qvp_mask_word` | `page.hideWord` | `page.maskWord` | the mask prefix pairs `mask` with `unmask` |
| hide and reveal | `qvp_hide_all` | `qvp_mask_all` | `page.hideAll` | `page.maskAll` |  |
| hide and reveal | `qvp_hide_back` | `qvp_mask_back` | `page.hideBack` | `page.maskBack` |  |
| hide and reveal | `qvp_reveal_word` | `qvp_unmask_word` | `page.revealWord` | `page.unmaskWord` | `reveal` is the greyed-page subsystem only |
| hide and reveal | `qvp_reveal_all` | `qvp_unmask_all` | `page.revealAll` | `page.unmaskAll` |  |
| hide and reveal | `qvp_reveal_next` | `qvp_unmask_next` | `page.revealNext` | `page.unmaskNext` |  |
| hide and reveal | `qvp_reveal_at` | `qvp_reveal_position` | `page.revealAt` | `page.revealPosition` | `_at(i)` means by index |
| hide and reveal | `qvp_reveal_steps` | `qvp_reveal_step_count` | `page.revealSteps` | `page.revealStepCount` | a plural is a list; a count is `_count` |
| highlight verbs | `qvp_highlight` | `qvp_highlight_add` | `page.highlight` | `page.highlight` | prefix first, verb second |
| highlight verbs | `qvp_rehighlight` | `qvp_highlight_move` | `page.rehighlight` | `page.moveHighlight` |  |
| highlight verbs | `qvp_restyle_highlight` | `qvp_highlight_restyle` | `page.restyleHighlight` | `page.restyleHighlight` |  |
| highlight verbs | `qvp_unhighlight` | `qvp_highlight_remove` | `page.unhighlight` | `page.removeHighlight` |  |
| highlight verbs | `qvp_clear_highlights` | `qvp_highlight_clear` | `page.clearHighlights` | `page.clearHighlights` |  |
| lookup verbs | `qvp_resolve` | `qvp_target_words` | `page.resolve` | `page.targetWords` | named for what it returns |
| lookup verbs | `qvp_atlas_find_surah` | `qvp_atlas_search_surahs` | `atlas.findSurah` | `atlas.searchSurahs` | `find` is an exact key; this is a text search |
| lookup verbs | `qvp_atlas_division_at` | `qvp_atlas_division_of` | `atlas.divisionAt / juzAt` | `atlas.divisionOf / juzOf` | `_of(surah, ayah)` is containment |
| plural or count | `qvp_surahs_count` | `qvp_surah_count` | `page.surahs().length` | `page.surahs().length` | wrappers keep the list form |
| plural or count | `qvp_atlas_pages` | `qvp_atlas_page_count` | `atlas.pages()` | `atlas.pageCount()` |  |
| plural or count | `qvp_atlas_surahs` | `qvp_atlas_surah_count` | `atlas.surahs()` | `atlas.surahs()` | the C count feeds the wrapper's list |
| plural or count | `qvp_styled` | `qvp_styled_paths` | `page.styled()` | `page.styledPaths()` |  |
| text twins | `qvp_text_target` | `qvp_text` | `page.text(target)` | `page.text(target)` | one `qvp_text` taking a target; the word-list form is `QVP_TARGET_WORDS` |
| colours | `qvp_paint` | `qvp_colors` | `page.paint()` | `page.colors()` | nouns for reads |
| colours | `qvp_style_repaint` | `qvp_style_recolor` | `page.restyle` | `page.recolorStyle` | verbs for writes |
| colours | `qvp_style_default` | `qvp_style_default_color` | `page.setDefaultInk` | `page.setDefaultColor` | `set` writes one value |
| colours | `qvp_style_remove` | `qvp_style_remove` | `page.unstyle` | `page.removeStyle` | wrapper only: `un-` is not a verb in the vocabulary |
| abbreviations | `qvp_deco_info` | `qvp_decoration_info` | `page.decos[i]` | `page.decorations[i]` |  |
| abbreviations | `qvp_natural_pitch` | `qvp_page_line_spacing` | `page.naturalPitch` | `page.lineSpacing` | the owning noun carries the meaning |
| layout | `qvp_gap_to_fill` | (removed) | `engine.gapToFill(pageW, …)` | (removed) | `qvp_layout_line_spacing_to_fill` covers it from a spec |
| layout | `qvp_layout_gap_to_fill` | `qvp_layout_line_spacing_to_fill` | `page.layoutGapToFill` | `page.layoutLineSpacingToFill` | returns the multiplier, not a gap: `line_gap` is gone |
| layout | `qvp_wasted_fraction` | `qvp_layout_wasted_fraction` | `engine.wastedFraction(pageW, …)` | `page.layoutWastedFraction(spec)` | takes the page and a spec |
| layout | (new) | `qvp_page_grid` |  | `page.grid` | `{lines, line_spacing}` of the mushaf's design grid; replaces `QvpLayoutSpec.nominal_lines` |
| version | `qvp_version` | `qvp_format_version` | `engine.version` | `engine.formatVersion` | the page format version |
| version | (new) | `qvp_version` |  | `engine.version` | the engine version as a string, `0.2.0` |

#### Types, fields, enums and parameters

| cluster | old | new | why |
|---|---|---|---|
| rectangles | `QvpHitBox` | `QvpHitArea` |  |
| rectangles | `QvpCropBox` | `QvpCropBounds` |  |
| hit tests | `QvpHitEx` | `QvpHit` | one struct: `word, path, decoration, line, distance, is_exact`; the exact variants fill it too |
| hit tests | `QvpHitOptions.exact_first` | `QvpHitOptions.prefer_exact` | an option is named after the behaviour |
| kind | `QvpDecoInfo.kind` | `QvpDecorationInfo.decoration` | a discriminator takes its enum's name |
| kind | `QvpDivision.kind` | `QvpDivision.division` |  |
| kind | `QvpTarget.kind` | `QvpTarget.target` |  |
| kind | `QvpSelector.kind` | `QvpSelector.selector` |  |
| kind | `qvp_arabic(kind)` | `qvp_arabic(op)` | `QVP_ARABIC_STRIP`, `FOLD`, `NORMALIZE`, `LOOSE`, `SEARCH_KEY` |
| kind | `QVP_DECO_*` | `QVP_DECORATION_*` |  |
| kind | `QVP_SEL_*` | `QVP_SELECTOR_*` |  |
| kind | `QVP_DIV_*` | `QVP_DIVISION_*` |  |
| kind | `QVP_HL_*` | `QVP_HIGHLIGHT_*` |  |
| kind | `QVP_BAND_PITCH` | `QVP_BAND_LINE_SPACING` |  |
| loose | `qvp_search(loose)` | `qvp_search(loose_match)` |  |
| loose | `QvpMatch.loose` | `QvpMatch.is_loose_match` |  |
| abbreviations | `QvpDecoInfo` | `QvpDecorationInfo` |  |
| abbreviations | `QvpPageInfo.n_decos` | `QvpPageInfo.n_decorations` |  |
| abbreviations | `QvpWordInfo.line_no / ayah_idx / line_idx` | `QvpWordInfo.line_number / ayah_index / line_index` |  |
| abbreviations | `QvpAyahInfo.ayah_mark_deco` | `QvpAyahInfo.ayah_mark_decoration` |  |
| abbreviations | `QvpLineInfo.line_no` | `QvpLineInfo.line_number` |  |
| abbreviations | `QvpHit.deco` | `QvpHit.decoration` |  |
| abbreviations | `QvpLineBand.line_no` | `QvpLineBand.line_number` |  |
| abbreviations | `QvpLayout.ox / oy` | `QvpLayout.offset_x / offset_y` |  |
| abbreviations | `QvpSurahInfo.banner_deco` | `QvpSurah.banner_decoration` |  |
| abbreviations | `QvpDivision.n / ayah_idx` | `QvpDivision.number / ayah_index` |  |
| abbreviations | `QvpAyahMark.deco` | `QvpAyahMark.decoration` |  |
| abbreviations | `QvpRosette.deco` | `QvpRosette.decoration` |  |
| abbreviations | `QvpSajdah.deco` | `QvpSajdah.decoration` |  |
| abbreviations | `QvpCropBox.ayah_mark_deco` | `QvpCropBounds.ayah_mark_decoration` |  |
| abbreviations | `QvpAtlasSurah.n` | `QvpAtlasSurah.number` |  |
| abbreviations | parameters `idx`, `wi`, `ai`, `vx`, `vy` | `index`, `word_index`, `ayah_index`, `view_x`, `view_y` |  |
| Info suffix | `QvpSurahInfo` | `QvpSurah` | a metadata record is a plain noun |
| layout | `QvpLayout.pitch` | `QvpLayout.line_spacing` |  |
| layout | `QvpLayoutSpec.line_gap` | (removed) | spacing is one multiplier |
| layout | `QvpLayoutSpec.nominal_lines` | `QvpLayoutSpec.grid_lines` | 0 means the page's own grid (`qvp_page_grid`); pass a count to lay a page out on another grid |
| layout | `QVP_DEFAULT_NOMINAL_LINES` | `QVP_DEFAULT_GRID_LINES` |  |
| booleans | every bool field and parameter | `uint8_t` | `fill_height`, `prefer_exact`, `is_exact`, `is_loose_match`, `normalize`, `loose_match`, `keep_ayah_marks`, `by_ayah`, `ayah_marks`, `reverse` |
| booleans | `qvp_ayah_word_count(complete)` | `qvp_ayah_word_count(is_complete)` |  |
| booleans | `qvp_selection_text(citation)` | `qvp_selection_text(include_citation)` |  |

#### Wrapper fields

The object fields every wrapper exposes follow the C fields:

| old | new |
|---|---|
| `word.lineIdx / ayahIdx / lineNo` | `word.lineIndex / ayahIndex / lineNumber` |
| `line.lineNo` | `line.lineNumber` |
| `hit.deco` | `hit.decoration` |
| `page.decos / nDecos` | `page.decorations / nDecorations` |
| `deco.kind` | `decoration.decoration` |
| `division.kind / n` | `division.division / number` |
| `ayah.ayahMarkDeco` | `ayah.ayahMarkDecoration` |
| `surah.bannerDeco` | `surah.bannerDecoration` |
| `layout.ox / oy / pitch` | `layout.offsetX / offsetY / lineSpacing` |
| `LayoutSpec.lineGap / nominalLines` | (removed) |
| `HitOptions.exactFirst` | `HitOptions.preferExact` |
| `hit.exact` | `hit.isExact` |
| `SearchOptions.loose / match.loose` | `SearchOptions.looseMatch / match.isLooseMatch` |
| `highlight style height 'pitch'` | `'lineSpacing'` |
| `onDecoTap` | `onDecorationTap` |

## [0.1.1] - 2026-09-13

### Changed
- Layout: leading only opens up. The printed line spacing is the floor for `lineSpacing`,
  `lineGap` and `fillHeight`. A short page under `fillHeight` takes the rows a full page
  gets. Slot boundaries stop half a pitch from a header line.
- iOS: `onDoubleTap` receives the hit under the finger (signature change). Page cache,
  zoom spring-back, long-press, side-margin crop.
- Every package version string reads 0.1.1.

## [0.1.0] - 2026-09-09

First release: the QVP1 page format and QVA1 atlas, the converter with its pixel-identity
gate, the engine and its 110-function C ABI, the web reference wrapper, and the Android,
Flutter, React Native and iOS packages with demos. Page data published as the `v0.1.0`
data release.

[Unreleased]: https://github.com/quran-ws/quran-engine/compare/v1.1.0...HEAD
[1.1.0]: https://github.com/quran-ws/quran-engine/compare/v1.0.2...v1.1.0
[1.0.1]: https://github.com/quran-ws/quran-engine/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/quran-ws/quran-engine/compare/v0.15.0...v1.0.0
[0.11.0]: https://github.com/quran-ws/quran-engine/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/quran-ws/quran-engine/compare/v0.9.1...v0.10.0
[0.9.1]: https://github.com/quran-ws/quran-engine/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/quran-ws/quran-engine/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/quran-ws/quran-engine/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/quran-ws/quran-engine/compare/v0.6.1...v0.7.0
[0.6.1]: https://github.com/quran-ws/quran-engine/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/quran-ws/quran-engine/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/quran-ws/quran-engine/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/quran-ws/quran-engine/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/quran-ws/quran-engine/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/quran-ws/quran-engine/compare/v0.2.2...v0.3.0
[0.2.2]: https://github.com/quran-ws/quran-engine/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/quran-ws/quran-engine/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/quran-ws/quran-engine/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/quran-ws/quran-engine/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/quran-ws/quran-engine/releases/tag/v0.1.0
