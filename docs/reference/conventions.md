# Conventions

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
  name (division, mask, highlight, search, zoom or reflow mode, path kind, mark), a colour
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
  `Sel.letterMarkNamed(i, l, 'hamzah')`, `Sel.wordChars(i, first, last)` ([Letters](letters.md)).
- **Freed objects.** A call on a freed page, atlas, ornament set or passage throws the
  platform's ordinary error with the object's name (`Error` in JavaScript, a rejected promise in
  React Native, `IllegalStateException` in Kotlin, `StateError` in Dart in every build mode, a
  fatal error in Swift, whose calls do not throw), and no wrapper passes a null handle to the engine.
  In Swift this is deliberate: a use after `close()` is a programming error, as an index past
  the end of an array is, so it stops the program with a message that names the object.
- **An index the page does not have.** `colorOf` answers 0, which is no colour, and `wordLabel`
  and `ayahLabel` answer an empty string. This is the engine's answer, the same on every
  platform.
- **Free twice.** A second `free`, `close` or `dispose` does nothing, and the Kotlin handle is
  atomic, so two threads that close the same object free it once.
- **Array results.** Every array getter reads the total count the engine returns and asks again
  with a larger buffer when the first one was too small, so no wrapper cuts a result short.
- **The engine computes, the host renders.** Hit-testing, layout, styling, highlight bands,
  masks and search are engine calls. A wrapper marshals the calls and renders the results.
- **Data is separate from code.** Pages (`NNN.qvp`), the atlas (`atlas.qva`), the optional
  letter layers (`NNN.qvl`) and reusable title-only assets under `surah-names/` are loaded
  by the app; no package bundles them. Titles are published as individual and combined QVP
  and SVG files, plus a WOFF2 font and its map.
