# How the engine works

This page describes the engine's components and data flow for a developer who is new to
the project. A glossary at the end defines the project and domain terms.

## The one-paragraph version

A mushaf page starts as a drawing in which every letter, dot and mark is a vector outline. The
converter turns that drawing into a small binary page file. The engine loads a page file,
indexes the position of every word and mark, and computes answers from that index: the
word under a touch point, the line positions that fill a tall screen, the colour of each
outline at the current moment. Your app renders the outlines with its own graphics API and
passes touch events to the engine. The engine computes geometry, layout and colours, and the
app renders them.

A passage is a range of complete ayahs shown away from its page: a card, a tooltip, a list row. The core lays it out (`qvp_passage_*`): each word keeps its outline and the signs that go with it, and the words move onto rows of the width the app asks for. See [API reference](../reference/README.md).

For a browser that must not load Wasm, the lite decoder draws printed pages directly. Its optional passage module is a JavaScript port of the core's passage layout, checked against the core's scenarios. This is a scoped exception to the shared Rust core, not another full page reader. See [lite passages](../guides/web.md#lite-passages).

## From a drawing to pixels

```
source SVG ──converter──▶ page file ──engine──▶ outlines + colours ──your app──▶ screen
 (pages/)   qvp-convert    (.qvp)     qvp-core                        Canvas, CoreGraphics,
                                                                      Skia, Canvas2D
```

1. **The source.** One SVG per page from the `quran-svg-elements` release, the Madani
   mushaf in the Hafs reading. Every word is a group of vector outlines (paths made of lines and curves)
   tagged with its key, `surah:ayah:word`. Marks such as vowels and pause signs are
   separate outlines with their own names.
2. **The converter** (`crates/qvp-convert`) reads the SVG and writes a page file. It is
   lossless: no curve is simplified, no point is dropped. A test renders the source and the
   page file back to pixels and compares them. All 604 pages must match. The page SVGs
   draw no arcs. Only the optional ornament set has them, and the converter writes those
   arcs as close cubic curves ([page data](../guides/data.md)).
3. **The page file** (`.qvp`, Quran Vector Page) holds the outlines, plus tables that say
   which outline belongs to which word, which word to which line and ayah, and where each
   one sits on the page. A page is about 134 KB, a fifth of the SVG. Coordinates are
   *page units*: the printed page's own coordinate space, 345 by 550 for this mushaf.
4. **The engine** (`crates/qvp-core`, written in Rust) loads a page file and holds its
   tables and outlines in memory. It exposes about 190 functions through a C header, and
   `crates/qvp-ffi/include/qvp.h` is the list. So the same engine runs inside iOS, Android,
   Flutter and React Native, and in the browser through WebAssembly.
5. **The wrapper** is a thin layer in each language. It passes your calls to the engine,
   and it renders what the engine returns with the platform's own canvas. It computes
   nothing itself.

Three kinds of generated data travel with the pages. The **atlas** (`atlas.qva`) indexes
the whole mushaf: the page that holds ayah 2:255, the ayah where each juz starts. The
**words sidecar**
(`NNN.words.json`) carries the other spellings of each word, such as the plain modern
spelling used for search. The **surah-name assets** under `surah-names/` contain only the
calligraphic title ink, for reuse in a list without loading its full page. A host can choose
individual or combined QVP and SVG files, or one WOFF2 font. The same engine that draws a
page loads the QVP forms. The page file still owns the frame. Printed layouts render it by default; a host
that supplies its own frame sets `surahHeaderFrames: false`.

The converter can also build a **letter layer** (`NNN.qvl`) from the letters archive of
`quran-svg-elements`. For each word it lists the letters and the page paths that draw each
one. Some page paths are one outline that joins several letters. Such a path is a **cut
path**: the converter cuts it where the letters archive divides it, and the layer holds one
**piece** for each letter. The page file does not change. A layer codes each piece against
the cut path it came from, so it is about a tenth of the size of the page file. It holds a
digest of the paths of the page it was built for, and the engine refuses it for a page whose
paths differ.

The layer is optional. An app attaches it to a loaded page when it colours, reads or taps
single letters. The engine then adds the pieces to the page's path table, after the page's
own paths, so no page path changes its number. [page data](../guides/data.md) says where the layer comes from
and states its limits, and [measurements](measured.md) gives its size and what its gates measured.

## Load, draw, tap

The whole common case in the reference web wrapper:

```js
const page = engine.loadPage(bytes);          // a .qvp file's bytes
draw(page);                                    // your paint routine over page.paths
const hit = page.hitTestView(x, y);          // the word under a finger, or null
```

The features below are optional and reachable from the same page object.

## What the engine computes

### Which word is under a finger

Words on a printed line do not sit in neat boxes: one word's tail often reaches into the
next word's space. The engine first tests the exact outlines. If the finger missed the ink,
it finds the line by its **band** (the horizontal strip a line occupies) and then the
nearest word, splitting the gap between two words 60/40 towards the preceding word,
because that is where the trailing ink goes in this print. There is no dead zone on a
line. This is *gap-aware* hit testing. The exact-only variant exists for when you need
it.

### Which letter is under a finger

With a letter layer, the engine also finds the letter under a finger. It tests ink first.
On the ink of a word, the hit is the letter or the mark that draws that ink, in the word that
owns the ink. On a cut path it tests the pieces, so a tap on a joined outline names one
letter. Off the ink, a point inside the hole of a letter, such as the loop of a waw, names that
letter. Anywhere else, the gap-aware word test picks the word, and the hit is the nearest
letter of that word. The hit says whether it found the letter's body or a mark on it.

### How the lines spread on a tall screen

A printed page fitted to a phone's width leaves empty paper above and below. The engine can
distribute that space by moving each line further down than the last: line one stays, line two
moves down by *d*, line three by *2d*, and so on. Every gap grows by the same amount and no
line is reshaped. Printed lines are not equally tall, and ink often reaches into the line
above, so the engine snaps nothing to a grid. Spacing only opens up: the printed spacing is the
floor, and the width is always the screen's width.

### What colour each outline is

Styles are rules on layers: base, theme, highlight, selection, top. A rule says "these
outlines, this colour, fade over this many milliseconds". A rule can address a whole page,
a line, an ayah, a word, or one diacritic of one word. Every rule returns a **handle**;
removing the handle undoes exactly that rule. The engine resolves all rules into one colour
per outline, and your app renders those colours.

With a letter layer, a rule can also address one letter, one mark of a letter, or a range of
the word's characters. The engine keeps drawing a cut path whole while all its letters have
one colour. When one letter of it gets a different colour, the engine draws the path's
pieces in its place, each in its own colour, and goes back to the whole path when the colours
agree again. The draw list says which to draw. A number, the draw revision, changes each time
the engine swaps, so an app that keeps its draw list knows when to ask again.

Mark colouring is one such rule set: colour the diacritics blue, the dots red, the pause
marks green.

**Tajweed colours** are another. A printed tajweed mushaf, such as the one of Dar
al-Maʿrifa, colours the letters of each ruling in its own colours. A scheme file (`.qtd`)
holds those colours for one mushaf: for each word of the Quran, which characters each colour
takes. It holds no Quranic text. quran-tajweed builds the schemes from its rule corpus and
publishes them on npm and on `cdn.quran.ws/tajweed/`. The engine reads a scheme once and
turns it into letter rules for any page, under one handle. Removing the handle restores the
ink. A mark that the mushaf colours apart from its letter, such as a dagger alef, takes its
colour alone. An app that does not show tajweed loads no scheme. See [API reference](../reference/README.md) "Tajweed".

### Another mushaf's frame

The page file holds the ornaments of one mushaf. An **ornament set** (`ornaments.qvo`) holds
those of others: ayah medallions, surah bands, page borders, the labels a printed mushaf sets
around its text, and the ornament around the marks in its margin. A page is **dressed** in any of
them, each on or off by itself.

The engine measures the page and places each ornament: a medallion on the printed ring, a band
around the surah title, a border around the text. A border is a pattern, so the engine builds
each side from whole repeats between two corners. It looks for the counts that keep the pattern
close to its printed size and the air around the text even. The ornament never stretches: what
the counts leave over stays blank around it. So one design goes around a phone page, a tablet
page and a long page of large text.

The border and the labels are part of the laid-out page. The page's fit, its scroll height and
the reader's pan and zoom include them, and an app needs no code for them. The engine returns a
list of outlines, each with a transform and a colour, and the app paints it behind the text.

### Following a recitation

A **highlight** is a rule plus, optionally, a band: one shape behind the words that covers
every line they occupy, with a small overlap at the seams so a six-line ayah renders as one
continuous band. Move a highlight to the next word and the band slides, the ink
cross-fades. A clock call each frame reports whether anything is still animating.

### Selecting

A long press and a drag select whole words between an anchor and a focus. The engine returns
the words, their text, and a citation such as `2:255-257`.

### Memorising

A **mask** hides words: keep the page's shape but paint them invisible, or cover them with
a block or a blur that your app draws. **Reveal** greys the page and lights a moving window
of words, step by step, ayah marks lighting with the ayah they close.

### Searching

Search runs over the words on a page, in any of the stored spellings, with Arabic
normalisation so a plain typed query matches the `rasm_uthmani` spelling. Matches come back as word
indices, ready to highlight.

### Cutting out an ayah

Crop returns a standalone SVG of any target with the current colours applied, for sharing.

### Finding a page

The atlas resolves cross-page lookups without a database: which page holds an ayah, the
page range of a surah, the ayah where juz 30 starts, a surah by name in Arabic or English.

## What the app does

Your app controls the screen. It loads bytes, keeps the page object, renders the outlines
with the colours the engine returns, and forwards taps, drags and pinches. The app also
implements zooming and panning. The engine computes every number that affects the position
or the colour of an outline.

## Units and coordinates

- **Page units**: the printed page's space, y down. Every geometric answer is in page units
  unless the name says *view*.
- **View**: viewport pixels through the current layout. `hitTestView` takes them. The
  highlight and mask boxes come back in them, ready to draw.

## Glossary

| term | meaning |
|---|---|
| mushaf | the Quran as a printed and bound volume. This engine renders the Madani mushaf, Hafs reading |
| rasm | the letters of a word without vowels and marks. `rasm_uthmani` is the Quranic spelling, `rasm_imlai` the modern one |
| mark | a vowel sign, a dot, a pause sign or a similar small outline attached to a word |
| waqf | a pause sign in the text |
| juz, hizb, `rubu_al_hizb` | the mushaf's thirtieths, sixtieths and quarters of a hizb, marked in the margin |
| ayah mark | the medallion that closes an ayah and carries its number |
| decoration | any drawn element that is not a word: ayah marks, surah banners, basmalah, division rosettes, sajdah signs, page numbers |
| page units | the printed page's coordinate space, 345 × 550 for this mushaf |
| band | the horizontal strip a printed line occupies |
| layer | a level in the style stack. Higher layers win |
| handle | the number a style or highlight call returns. Removing it undoes that call |
| atlas | the whole-mushaf index: pages, surahs, divisions |
| words sidecar | the JSON file with each word's other spellings |
| letter layer | the optional file per page (`NNN.qvl`) that lists each word's letters and the paths that draw each one |
| cut path | a page path that joins several letters in one outline. The letter layer divides it into pieces |
| piece | the part of a cut path that draws one letter. The engine numbers the pieces after the page's own paths |
| counter | the hole inside the body of a letter, such as the loop of a waw or a meem |
| ornament set | the optional file (`ornaments.qvo`) with the medallions, surah bands, page borders, margin frames and labels of other mushafs |
| dress | what a page wears of an ornament set: up to one ornament of each kind, and the labels around the text |
| repeat | one period of a border's pattern, from flower to flower. A side is a whole number of them |
| lettering | the names, digits and margin marks of one printed mushaf, as outlines |
| plaque | a place for a label inside a border |
| margin frame | the ornament around the words of a margin mark |
| tajweed scheme | the colours of one printed tajweed mushaf, as a `.qtd` file: for each word, the characters each colour takes |
| draw revision | a number that changes when the draw list changes while the layout stays the same, such as when a cut path starts or stops drawing its pieces |
