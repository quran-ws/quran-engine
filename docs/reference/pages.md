# Pages, words and metadata

## Loading

```js
const engine = await QvpEngine.init(wasmBytes);           // native: QvpEngine(library path)
const page   = engine.loadPage(await fetchBytes('pages/042.qvp'));
const atlas  = engine.loadAtlas(await fetchBytes('pages/atlas.qva'));   // optional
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
| `page.lines[i]` | `{lineNumber, isHeader, firstWord, nWords, bbox, bandY0, bandY1, center}` |
| `page.decorations[i]` | `{decoration, surah, ayah, line, bbox, text, firstPath, nPaths}` — ayah marks, surah banners, basmalah, division rosettes, sajdah signs, page furniture |
| `page.findWord(s,a,w)` | index or −1 |
| `page.targetWords(target)` | word indices in reading order |
| `page.wordText(i)` | the word alone, in the encoding of the KFGQPC font (`words[i].text`) |
| `page.wordTextStandard(i)` | the word alone, in standard Unicode |
| `page.wordSigns(i)` | the signs written beside the word: `[{kind, side, sign}]`, in printed order |
| `page.pathSign(p)` | the sign a path draws, `{word, index}`, or null |
| `page.pathKind/Mark/Family/Category(p)`, `pathWord(p)`, `pathLine(p)`, `pathNthMark(p)` | per-path facts from the geometry table |

### Word text and signs

A word has two texts of the same letters, and its signs apart from both.

- `text` is the word as [quran-text](https://github.com/quran-ws/quran-text) writes it, in the
  encoding of the KFGQPC font. It draws right only with that font (UthmanicHafs), so do not put
  it in a label or in copied text of an app that does not ship the font. The offsets of the
  letters and of tajweed count in it.
- `textStandard` is the word in standard Unicode. Use it for labels, lists and copied text.
- `signs` holds the signs written beside the word. `kind` is `division` (the rub el hizb sign,
  written before its word), `waqf`, `sajdah` or `sajdahLine` (written after it); `side` is
  `before` or `after`; `sign` is the character. A saktah sign (U+06DC) at the end of a word is
  a waqf sign; inside a word it is part of the text.

To join a word and its signs yourself, keep the order of `signs`:

<!-- snippet: web/snippets.mjs#join-signs -->
```js
// a word with its waqf and sajdah signs, as copied text has it
const signs = page.wordSigns(i).filter(s => s.kind === 'waqf' || s.kind === 'sajdah')
const word = page.wordTextStandard(i) + signs.map(s => s.sign).join('')
```
<!-- /snippet -->

`text` and `textStandard` hold no sign. `page.text` and `page.selectionText` join the signs on
request ([Text and search](search.md)). A sign is addressed by its word and its index in
`signs`: `Sel.wordSign(word, index)` selects the paths that draw it, and `pathSign`, `pathLetter`
and every hit report that index, -1 when the path draws no sign. A tap on a sign drawn outside
its word, such as the division rosette, gives that word.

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
