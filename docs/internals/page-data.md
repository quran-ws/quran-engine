# How the page data is made

Each mushaf goes through the same steps. A data release records the exact versions in its
`VERSION.json`.

| mushaf | print of the King Fahd Complex | outlines |
|---|---|---|
| `hafs-kfgqpc-1441` | the Madinah mushaf of 1441 AH | the Complex's vector files |
| `hafs-kfgqpc-1405` | the Madinah mushaf of 1405 AH | traced by Quran.ws from a scanned print |

"The Complex" is the King Fahd Glorious Qur'an Printing Complex in Madinah. The traced outlines
of 1405 AH are not the Complex's files, and the Complex did not make or review them.

## The steps

1. **Outlines.** [quran-svg](https://github.com/quran-ws/quran-svg) holds one SVG for each
   printed page. Its [how the page data is made](page-data.md) states the source files and how each print was
   converted or traced.
2. **Words and letters.**
   [quran-svg-elements](https://github.com/quran-ws/quran-svg-elements) divides each page into
   words, letters and marks, and names each word by its key.
3. **Text.** The words and their numbers come from
   [quran-text](https://github.com/quran-ws/quran-text). `scripts/mushafs.sh` states the commit,
   and `VERSION.json` records it under `text`.
4. **Cleaning, 1405 only.** The published 1405 pages close each cut between two letters with a
   thin strip of ink, so that a browser shows no light line there. The engine colours each piece
   by itself and needs the exact cuts, so the strips are taken out before the conversion, and
   the crumbs that the cutting left are joined to their piece. No ink of a page changes.
5. **Conversion.** `qvp-convert` writes each page as QVP1 and each letter layer as QVL1
   ([file formats](format.md)). It keeps every curve and point and never changes the data. The identity
   gate renders each source page and its converted page and compares their pixels.
   A print does not draw every side mark the same hand. `qvp-convert batch --mark-hands <list>`
   writes into each page which of its marks are mirrored, and stops at a page that has another
   number of marks than the list. The list of `hafs-kfgqpc-1405` is
   `crates/qvp-convert/src/mark_hands/hafs-kfgqpc-1405.json`, sha256
   `a7d578097a18dd6f7d85838a73eacf9d39b8923adb62b636575afc91429fd3eb`, read mark by mark from a
   scan of the print; the file records the scan's sha256. Its pages are converted with it.
6. **Ornaments.** `qvp-convert ornaments` builds the set from a commit of
   [quran-assets](https://github.com/quran-ws/quran-assets), which holds the drawings and the
   evidence for each licence. `VERSION.json` records the commit under `ornaments`.
7. **The two opening pages.** Where a print was measured, `crates/qvp-convert/src/opening_print.json`
   states where its surah name and each line of its text stand in the decorated frame. The
   places were measured on scans of the print. Other frames fit the text into their windows.
8. **Zoom steps.** `scripts/zoom-tables.sh` computes them from the finished pages, one table for
   each mushaf.

[page data](../guides/data.md) describes the files. [upstream data issues](upstream-data-issues.md) lists faults that were found
in the source data and fixed there.

## Where it comes from

Both mushafs are in the Hafs reading, as vector artwork. The immediate source is the
`quran-svg-elements` release (`https://github.com/quran-ws/quran-svg-elements`): one SVG per
page with every word tagged by its key, plus an index of the text forms. From v2.0.0 that
release holds two archives, and the page data is built from the words archive. The outlines of
1441 AH are the King Fahd Complex's vector files. Those of 1405 AH are traced by Quran.ws from a
scanned print. [how the page data is made](page-data.md) states each step. [upstream data issues](upstream-data-issues.md) lists what
was found wrong in the source and fixed there; the converter never patches data.

## The ornament set

`ornaments.qvo` is built by `qvp-convert ornaments <quran-assets checkout> ornaments.qvo
--redistributable` from a pinned commit of `quran-ws/quran-assets`, recorded in
`VERSION.json` under `ornaments.source_commit`. Only assets whose catalogue licence status
is `confirmed` go in. `scripts/package-data.sh` refuses a set that holds any ornament
whose licence is not confirmed.

## The letter layer

`NNN.qvl` is the letter layer of page `NNN`, in the QVL1 format ([file formats](format.md)). It is
optional: a page file is complete without it. For each word of the page it gives the
letters, the page paths that draw each letter, and the marks of each letter. Some page
paths join several letters in one outline. For those, the layer holds pieces: parts of the
outline that the converter cut out, one for each letter. The page file does not change.

The engine loads a layer on request: an app attaches it to a loaded page
(`qvp_attach_letters`, ["Letters"](../reference/letters.md)), and the page then colours, reads and
hit-tests single letters. A page with no layer works as before.

A layer is built for one exact page file. It codes each piece against the page path it was
cut from, and its header holds a digest of what it depends on in that page: the word runs
and each path's kind, mark, family, flags and geometry. The engine refuses a layer whose page
digest differs from the digest of its page.

The layers built from `quran-svg-elements` v2.0.0 match the pages built from v2.0.0 on all
604 pages. They match the released `data-v0.5.0` pages, built from v1.1.2, on 29 pages only.
So a data release that carries the layers must carry pages built from the same source
release, and the layers are built again whenever the page data is built again.

A data release carries the layers only when its `VERSION.json` lists them. `data-v0.6.0` is
the first that does, with pages built from the same source release. `scripts/package-data.sh`
adds the layers of `dist/letters/` to a release. To build the layers and the pages from the
same source:

```sh
QVP_SYNC=letters scripts/sync-test-data.sh   # what the default sync fetches, then pages-letters/
cargo run -p qvp-convert --release -- batch pages dist/pages
cargo run -p qvp-convert --release -- letters pages-letters pages dist/letters
```

The source is the letters archive of the same `quran-svg-elements` release, which holds
the same pages as the words archive with every word divided into letters. The page ink
still comes from the words archive. The layer only says which part of that ink draws
which letter.

Three gates check the layers. `scripts/check.sh gates` runs them on 8 pages when
`pages-letters/` is present, and the nightly workflow runs them on all 604 pages. All 604
pages pass each gate. [measurements](measured.md) gives their figures.

The structure gate (`crates/qvp-convert/tests/letters.rs`) checks that every path of every
word has exactly one role and that the letter count is the count of the archive's index.
It also decodes every layer and compares each command of each piece with the converter's.

The ink gate (the same file) draws the page from the pieces and compares it with the page.
It asserts these things:

- The page drawn from its pieces passes the pixel threshold of the identity gate.
- For each cut path, the area of its pieces is within 0.0125 units × L of the area of the
  path. 0.0125 units is the edge limit that `quran-svg-elements` states. L is the length
  of the edges that a cut made again, near the outline of the path. One path is a known
  exception, with its exact difference (page 001, word 1:2:1).
- Every side of a cut has a partner: a side of another piece of the same path runs along
  it within 0.028 units.
- Where two pieces meet along a cut, they draw the cut in opposite directions.
- A subpath inside another winds the other way, so that the areas count ink.

It reports, and does not assert, the page drawn with the pieces of each path as one path,
and the result of losing, doubling or replacing each piece. It cannot see these:

- A lost piece whose cut sides lie within 0.028 units of the outline of its path (a sliver
  thinner than about 0.056 units), or whose neighbours' sides each find a partner in a
  third piece. Of all single lost pieces, 25 pass, up to 0.034 square units. No doubled or
  replaced piece passes.
- A cut side whose partner is an outline edge. The partner rule takes any side of another
  piece, so near the outline the end of a cut side can find its partner in a neighbour's
  outline edge.
- A subpath whose nesting it cannot decide. It counts 954 such subpaths and asserts nothing
  about them.
- A gap or an overlap between the pieces of two different paths.
- Where ink moved inside one path. The pixel threshold sees this at page level only.
- Whether a cut falls where a calligrapher would put it, and whether a reader can see a
  seam.

The engine gate (`crates/qvp-convert/tests/letters_engine.rs`) attaches each layer to its
page in the engine and asserts what an app relies on:

- The attach changes no drawing. With no letter rule, the draw list, the colours and every
  geometry row of the page's own paths are those of the page with no layer.
- Every letter's offset points at its own character in the `qpc` text, and the offsets that
  the engine keeps are the ones the layer stores.
- The selectors take the letter's paths. For each letter, the body and dots part takes the
  same paths as the character range over the letter's offset, and the nth mark takes the
  nth mark in text order.
- A colour on one letter draws each cut path with a piece of another letter as its pieces,
  in place, and the plain draw list comes back when the rule goes.
- The letter hit test names the right letter: at a point inside each body member, on every
  point of ink on a 0.5-unit grid, printed and reflowed, and inside each counter, the hole of
  a letter's body.

The counter check does not see a counter that a cut divides between two pieces, because
no single member holds it: of the 88,914 counters of cut paths on the 604
pages, 883 are divided, 863 of them the loop of a kaf joined to the alif or lam after it,
and a point in such a loop names the nearer of the two letters (the alif or lam for 192,775
of 555,399 points sampled). For 412 points of word 76:20:6 the answer is another word: the
word that `qvp_hit_test` gives there, with or without a layer.

Quran.ws did not measure where a joined outline divides between two letters. That
division is the output of DigitalKhatt's `medinamushafanalyzer`
(<https://github.com/DigitalKhatt/medinamushafanalyzer>) at commit `056191f`, the work of
DigitalKhatt (Amine Anane), published under the MIT licence, Copyright (c) 2023-2026
Digitalkhatt. `quran-svg-elements` uses it with the author's agreement. Its `NOTICE.md`
asks whoever republishes the letters archive to carry this line next to the Quran.ws
attribution:

```
Letter division by DigitalKhatt medinamushafanalyzer (commit 056191f),
MIT licence. https://github.com/DigitalKhatt/medinamushafanalyzer
```

`quran-svg-elements` states these limits of the division in section 10.10 of its
`schema/FORMAT.md`:

- It quotes no accuracy figure, because it measured none. Where a cut falls inside a
  connecting stroke is the analyzer's convention, not a fact of the print.
- The edge of a cut letter can differ from the artwork by less than 0.0125 units. `quran-svg-elements`
  says to use the words archive for a print-exact outline.
- Two pieces of one outline meet edge to edge. When a renderer draws them apart, the antialiased
  pixels on the cut can be lighter than on the word page. The ink is the same.

## How it is built

```sh
scripts/sync-test-data.sh                                    # the source bundle by tag, checksum verified
QVP_TEST_ALL=1 cargo test -p qvp-convert --release --test identity   # every page passes the pixel gate
cargo run -p qvp-convert --release -- batch pages dist/pages  # pages, atlas, surah-names/
scripts/package-data.sh X.Y.Z                                # VERSION.json, the tarball, its checksum
```

The batch projects each converted `SurahName` decoration into individual QVP and SVG
assets, matching combined sprite sheets, and one WOFF2 font. Every form contains only the
calligraphic `header_ink`; the page file keeps its frame. The combined QVP has one
`SurahName` decoration per row, in surah order. The combined SVG exposes matching
`surah-001` through `surah-114` views. The font maps those titles to `U+E001` through
`U+E072`; `map.json` supplies the source page, names and ayah count, and its Arabic name must
also be used as accessible text. CFF keeps the source cubic curves rather than approximating
them as TrueType quadratics. `atlas.qva` remains the aggregate lookup and search index.

The font needs no JavaScript:

```html
<link rel="stylesheet" href="surah-names/surah-names.css">
<span class="qvp-surah-name" data-surah="1" role="img" aria-label="سورة الفاتحة"></span>
```

The identity gate renders each source page and its converted page at four times the page
size and compares them pixel by pixel; the conversion keeps every curve and point, and
every page passes. A data release is tagged `data-vX.Y.Z` and is served as `qvp/vX.Y.Z/` (the first one,
`v0.1.0`, predates
that naming) and is never rewritten; a correction is a new version.
