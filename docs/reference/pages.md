# Pages, words and metadata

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
| `page.lines[i]` | `{lineNumber, isHeader, firstWord, nWords, bbox, bandY0, bandY1, center}` |
| `page.decorations[i]` | `{decoration, surah, ayah, line, bbox, text, firstPath, nPaths}` — ayah marks, surah banners, basmalah, division rosettes, sajdah signs, page furniture |
| `page.findWord(s,a,w)` | index or −1 |
| `page.targetWords(target)` | word indices in reading order |
| `page.wordForm(i, form)` | `'rasm_uthmani' \| 'rasm_imlai' \| 'qpc' \| 'rasm' \| 'search'` (derived forms need the sidecar; `hasForm(form)`) |
| `page.attachWords(json)` | attach `NNN.words.json` (`{"s:a:w": {rasm_uthmani, rasm_imlai, qpc, rasm, search}}`); returns words updated |
| `page.pathKind/Mark/Family/Category(p)`, `pathWord(p)`, `pathLine(p)`, `pathNthMark(p)` | per-path facts from the geometry table |

The `qpc` text of a word holds the waqf and sajdah signs that follow it (U+06D6 to U+06DB, U+06E4 and U+06E9). The rub el hizb sign U+06DE is not in it.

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
