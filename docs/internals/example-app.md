# The example app

Every platform ships the same example app so the four can be compared side by side and so a
developer who has used one can use the others. This page is its specification. The web
example is the reference.

## Data

The example shows both mushafs, `hafs-kfgqpc-1441` and `hafs-kfgqpc-1405`. One setting,
`QVP_BASE`, says where their files are. It is one constant in the example's source, and its
folders are those of the CDN ([CDN](../guides/cdn.md)):

```
<QVP_BASE>/qvp/<data version>/<mushaf>/   042.qvp  042.words.json  042.qvl  atlas.qva
                                          ornaments.qvo  opening/opening-<mushaf>.qvo
<QVP_BASE>/tajweed/<scheme version>/<mushaf>/dar-al-maarifa.qtd
```

The two versions are constants beside `QVP_BASE`.

- An `http:` or `https:` value reads the files from that server. A release of the example sets
  `https://cdn.quran.ws`.
- An empty value reads the same folders from the files that ship with the app.
  `scripts/sync-example-data.sh <platform>` puts them there, gitignored. The web example has no
  files of its own, and an empty value there means the folder of the page.

The mobile examples ship 29 pages of each mushaf:

```
001 to 021, 440 to 445, 582, 604
```

A letter layer attaches only to the page file it was built with, so build the pages and the
layers from the same source. An example works without a letter layer, an ornament set, an
opening file or a tajweed scheme: the controls that need it are then disabled, and a line says
which file is missing. `QVP_PAGES_DIR` and `QVP_LETTERS_DIR` name other directories than the
ones of `scripts/sync-test-data.sh`.

## Errors

A reader never sees an empty page. When the example cannot read a page, or the engine refuses
it, the place of the page shows one sentence with the address of the file and the reason, and a
"try again" button. A control that fails says why beside itself. Nothing fails only in a log.

## Features, in the order the screen shows them

0. **Mushaf**: `hafs-kfgqpc-1441` (the default) or `hafs-kfgqpc-1405`. A change opens the same
   page of the other mushaf and takes its atlas, ornament set, opening file and tajweed scheme.
   No file of one mushaf is used with a page of the other.
1. **Page navigation**: previous, next, go to page, go to surah:ayah through the atlas.
2. **Tap a word**: the gap-aware hit test. The word's key and text shown.
3. **Search**: a text field, matches listed, tapping a match highlights it.
4. **Selection**: long-press and drag selects whole words. A panel shows the citation and
   the selected text, with copy.
5. **Highlight**: a mode picker (band and ink, band, ink) and a fade slider. "follow words"
   moves the highlight word by word on a timer.
6. **Marks**: toggle mark colours (diacritics, dots, waqf, sifr), hide marks, gold ayah
   markers.
7. **Themes**: light, sepia, dark. The three palettes are the same on every platform:

   | theme | paper | ink | background |
   |---|---|---|---|
   | light | `#FFFDF7` | `#231F20` | `#F6F1E7` |
   | sepia | `#F3E7CF` | `#3B2A14` | `#E9DCC3` |
   | dark | `#1E2126` | `#E8E4DC` | `#15171B` |

      | use | colour |
   |---|---|
   | selection highlight | `#1A73E8` |
   | ayah highlight | `#0A7D32` |
   | search highlight | `#C62828` |
   | band alpha | 0.12 to 0.18 |
   | diacritics, dots, waqf, sifr | `#1A73E8`, `#C62828`, `#0A7D32`, `#EF6C00` |
   | gold ayah markers | `#B8860B` |

8. **Memorisation**: mask (hide, block, blur), reveal step by step, reveal all.
9. **Layout**: sliders for line spacing and padding, a fill-height switch.
10. **Crop**: crop the selection to SVG and share it.
11. **Metadata and engine stats**: page info, surahs on the page, load and hit-test durations.
12. **Letters**: colour single letters and marks. The example attaches `NNN.qvl` when it
    opens a page. The controls, and what a tap does, are the same on every platform:

    | control | values | default |
    |---|---|---|
    | tap target | word, letter, mark | word |
    | colour | `#C62828`, `#1A73E8`, `#0A7D32`, `#EF6C00` | `#C62828` |
    | every match on the page | off, on | off |
    | clear letters | removes every letter rule of the page | |

    - **word**: a tap does what feature 2 does.
    - **letter**: a tap runs the letter hit test in view coordinates. A hit with a letter
      colours that letter's body and dots: the `letter` selector with the part `body and
      dots`. With "every match" on, the tap colours each letter of the page that has the same
      character: the letter query with scope page, that `text` and the same part.
    - **mark**: a tap on the ink of a mark colours that mark on its letter: the `letter mark
      named` selector with the hit's `mark`. A tap on a body colours all the marks of that
      letter: the `letter` selector with the part `marks`. With "every match" on, a tap on a
      mark colours that mark on each letter of the page: the letter query with scope page,
      that `mark` and the part `marks`. A tap on a body then does nothing.
    - A tap is on a mark when the hit is exact, is not on a body, and has a mark id that is
      not 0. Each other hit with a letter counts as a tap on the body.
    - A hit with no letter (a word-level mark, or no hit) colours nothing.
    - Each tap adds one rule in the chosen colour with a 200 ms transition, on the top
      style layer, so a mark theme does not cover it. The rules stay
      until "clear letters", or until the example opens another page.
    - A line of text shows the last hit: the letter's character and code point, the word
      key, the letter's index, its offset, its mark count, the mark name when the tap hit a
      mark, and whether the hit was exact.
    - When the page has no layer, or the engine refuses it, the controls are disabled and
      the line says "no letter layer for this page".
13. **Dress**: the ornaments and the labels of another printed mushaf. The example loads
    `ornaments.qvo` with the pages. The controls are the same on every platform:

    | control | values | default |
    |---|---|---|
    | mushaf | as printed, or a style of the set that has a page border | the style of the chosen mushaf |
    | medallion, band, border, margin frame | as printed (for the border: none, for the margin frame: the plain medallion), or one ornament of the kind | the mushaf's |
    | labels | surah name, surah number, juz, page number, margin marks: each off or on | off |
    | lettering | the border's own, or one of the set | the border's own |
    | line art | medallion, band, border, margin frame: each off or on | off |
    | breathing space (`gap`) | 0 to 30 page units | 12 |
    | band inset (`bandGap`) | 0 to 24 page units | 0 |
    | medallion size | 0.5 to 2.5 | the design's own |
    | border size | auto, 0.5 to 2 | auto |
    | label size | 0.6 to 2 | 1 |
    | colours | one well for each part of each chosen ornament | the design's own |
    | as printed | takes every ornament and every label off | |

    - **mushaf** sets the medallion, the band, the border and the margin frame together. It shows
      "mixed" when the four do not come from one mushaf.
    - The margin frame goes around the margin marks. While those are off, it has no colour well,
      and the readout does not name it.
    - A new ornament clears the colours. A new medallion also goes back to the design's size.
    - A kind drawn as line art has one well, which starts at the page's ink.
    - The labels work with a border and without one. A line of text says "The first two pages
      carry no labels, as in the prints."
    - The dark theme passes `dark`, so a change of theme dresses the page again.
    - A line of text shows the engine's readout: "N medallions · N bands · N border repeats · N
      labels", with "no border" for a page without one. The licence of each ornament that the
      page wears follows it.
    - Without `ornaments.qvo`, the panel says that there is no ornament set.

14. **Opening pages**: pages 1 and 2 wear the decorated frame of the worn style, from
    `opening-<style>.qvo`, and every other page wears its border. "As printed" takes both off.
    A change of mushaf changes the default style, and with it the frame and the border. The file
    is large, so the example reads it when it first opens page 1 or 2.
15. **Tajweed**: a switch, and the legend of the scheme with one toggle for each entry. The
    scheme is `dar-al-maarifa` of the chosen mushaf, and an example may offer the other schemes.
    The switch is on when the scheme and the page's letter layer are there. A tap on a letter
    names its ruling.
16. **Zoom and reflow**: a pinch steps through the page's zoom steps and reflows the lines. A
    control names the step, "printed" being the first. A second control magnifies instead.

This list is closed: a platform may add a feature only after adding it here and to the
other platforms.

## Shared behaviour

- **Navigation**: a request for a page that is not in the bundled set opens the nearest
  bundled page. An example that bundles every page clamps to the first and last page, which
  is the same rule.
- **Zoom**: pinch limits are 0.5 to 12 times the fitted scale on every platform. The
  constants live in each package's page view, not in the example.
- **Reveal slider**: the range is 0 to one less than the step count the engine returns from
  `revealStart`; the slider is disabled when there is one step or none.

## Page cache

An example that pages through the mushaf keeps one permanent controller per page and
cycles the page data through a least-recently-used cache. The current page and its two
neighbours stay resident. `QvpPageCache` on iOS implements this policy and the other
platforms follow it.

## Tests

One UI smoke test per example, on both mushafs: open page 042, tap a word, highlight an ayah,
assert the highlight boxes are non-empty. Open page 2 and assert that it is dressed. Turn
tajweed on and assert that a letter is coloured. Name a base address that serves nothing and
assert that the error sentence shows.
