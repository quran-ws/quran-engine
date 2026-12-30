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
   printed page. Its `docs/PROVENANCE.md` states the source files and how each print was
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
   (`docs/FORMAT.md`). It keeps every curve and point and never changes the data. The identity
   gate renders each source page and its converted page and compares their pixels.
   The words index of the 1405 elements lacks the small maddah or the sajdah sign in the `qpc`
   text of 39 words. The converter adds them from
   `crates/qvp-convert/src/qpc_corrections.tsv`, which holds the text of quran-text.
6. **Ornaments.** `qvp-convert ornaments` builds the set from a commit of
   [quran-assets](https://github.com/quran-ws/quran-assets), which holds the drawings and the
   evidence for each licence. `VERSION.json` records the commit under `ornaments`.
7. **The two opening pages.** Where a print was measured, `crates/qvp-convert/src/opening_print.json`
   states where its surah name and each line of its text stand in the decorated frame. The
   places were measured on scans of the print. Other frames fit the text into their windows.
8. **Zoom steps.** `scripts/zoom-tables.sh` computes them from the finished pages, one table for
   each mushaf.

`docs/DATA.md` describes the files. `docs/UPSTREAM-DATA-ISSUES.md` lists faults that were found
in the source data and fixed there.
