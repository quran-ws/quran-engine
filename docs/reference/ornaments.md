# Dress (another mushaf's ornaments and labels)

A page carries the King Fahd Complex's own medallions, surah bands and page furniture.
`dress` puts other ornaments on it: an ayah medallion, a surah band, a page border and a margin
frame from another printed mushaf, or a medallion from a font. It also puts the labels of a
printed page around the text: the surah's name and number, the juz, the page number and the
margin marks. A margin frame is the ornament around the words of a margin mark.
The page then gives a display list to paint behind the ink.

The set must match the engine. Engine 0.13.0 and newer read `ornaments.qvo` of `data-v0.9.0`, and
engine 0.12.0 and older read the one of `data-v0.8.0`. With the other file, the load fails, so
update both together (["Which engine reads which set"](../guides/ornaments.md#which-engine-reads-which-set)).

```js
const set = engine.loadOrnaments(await fetchBytes('ornaments.qvo'));
page.layout(spec);
page.dress(set, { style: 'qalun-kfgqpc-1441' });                          // its medallion, band and border, and its margin frame
page.dress(set, { style: 'qalun-kfgqpc-1441', labels: ['surah_name', 'juz', 'page_number'] });
page.dress(set, { style: 'qalun-kfgqpc-1441', ayahMark: 'font-003-regular' });   // a kind key overrides the style
page.dress(set, { labels: true, dark: true });                       // every label, no ornament, on a dark page
page.dress(set, { labels: ['margin_mark'], marginFrame: 'warsh-kfgqpc-1440' });  // the margin marks alone, in their ornament
page.dressInfo();        // {ayahMark, surahHeader, pageFrame, marginFrame, lettering, ayahMarks, surahHeaders, frameRepeats, labels, draws, revision, viewBox}
page.dressDrawList();    // [{path, transform, color, kind, evenOdd, stroke, strokeWidth, mitre, gradient, part, placement}]
page.dressLabels();      // [{label, number, side, isDrawn, x0, y0, x1, y1, ink, baseline}]
page.undress();
```

| key | what it takes | default |
|---|---|---|
| `style` | a mushaf of the set: its medallion, band, border and margin frame together | none |
| `ayahMark`, `surahHeader`, `pageFrame`, `marginFrame` | an ornament of that kind, its index or its style name. It overrides `style` for that kind | the style's |
| `labels` | `true` for every label, or a list of `surah_name`, `surah_number`, `juz`, `page_number`, `margin_mark` | none |
| `lettering` | what the labels are drawn in: an ornament of that kind, its index or its style name | the one printed with the border; else that of the mushaf whose margin frame, header or ayah mark is worn; else that of `hafs-kfgqpc-1441` (what the mushafs with page data print); else the first by style id. It does not depend on the order of the files in the set |
| `gap` | the air beside the text, between it and the border, in page units | 12 |
| `gapY` | the same above and below the text. 0 takes the mushaf's own, and a negative value is no air. The mushaf's own is 1 on a page that states its blank, and `gap` on a page released before 1.0 | 0 |
| `bandGap` | how far a surah band stays inside the text column on each side, in page units | 0 |
| `ayahMarkScale` | the medallion's size against the printed ring | the design's own: 1.5 for a scanned mushaf, 1 for a font |
| `pageFrameScale` | the border's size against its printed proportion | the printed proportion, but no more than a narrow screen has room for |
| `labelScale` | the size of the labels outside a border, and of the margin frame, against the print's | 1 |
| `atBinding` | `true` when the page is one of an open mushaf: it stands at the binding, on the left of an odd page and on the right of an even one, with the room for the margin marks on the outer side of every page | `false`: in the middle of its room |
| `lineArt` | `true` for every kind, or a list of `ayah_mark`, `surah_header`, `page_frame`, `margin_frame` | none |
| `dark` | `true` when the page is dark | `false` |
| `colors` | `[[ornament, part, colour]]`, used as they are | the design's own |

**The running head has no surah number inside a print's frame.** No print writes one beside the
name. `surah_number` draws one only on a page with no frame, or in a plaque that has no name.

**The side texts follow the riwayah of the page.** This is a rule of the engine, applied to every
print of a riwayah, and not a reading of each print.

| riwayah | side texts |
|---|---|
| Hafs | every mark of the page; a saktah beside its five ayahs |
| Shu'bah | as Hafs, with a saktah beside 69:28 alone |
| Warsh | no saktah; the quarter's word at the third quarter too |
| Qalun | as Warsh, and the hizb named where a juz begins |
| Duri, Susi | no quarter marks and no saktah |

No page data of `warsh-kfgqpc-1442`, `qalun-kfgqpc-1443` or `shubah-kfgqpc-1443` is published,
and nobody has read their side texts: a page of one would get the rule of its riwayah. The marks
of the eighths of a hizb are never drawn, because no page file states them. A print that sets the
sajdah of a division in a box of its own below, as `hafs-kfgqpc-1405` does on pages 309, 334 and
379, has two marks there.

A print with a plate of its own for the saktah has it drawn in place of the frame around the
other marks. The plate travels with the margin frame, from the catalogue record of form
`saktah-plate` of the same style.

With labels alone, the engine does not know which mushaf the page is, and draws them as
`hafs-kfgqpc-1441` prints them, on a page of 1405 too. Name `lettering` for another.

`set.list` is every ornament of the set: `{index, kind, lineage, style, riwayah, hasPlaques,
licence, parts}`. `set.styles()` groups them by mushaf, with the ornament of each kind. A
lettering belongs to no style, because several mushafs share one: `set.ofKind('lettering')`
lists them. `parts` is the design's printed palette, and `colors` repaints any part of it.
The slot of a design is the transparent window it leaves for the number, the name or the
text. The paper of a scanned design, its pure white `c1`, is left open too, so the host's
page shows through. Repaint `c1` to put a paper colour back. The engine groups them, so every platform lists the same styles.

**The page and its dress arrive together.** A page is drawn with what it wears from the next
frame on, so dress it before you show it. When the page file and the set are loaded at the same
time, show the page once both are there: this is the recommended default, and the reader never
sees it change under their eyes. An app can choose to show the page undressed first. When the set
fails to load, show the page undressed and report the error.

On the web, in React Native and in Flutter this needs no more than the order of your calls. In the
Android and iOS views, call `resetView()` after you dress a page that a view already shows: the
border and the labels change the size of the page. `QvpPageCache` does that itself: call
`reconfigure()` when the set has arrived.

**A border is part of the page.** The padding of a layout runs from the edge of the viewport
to the edge of the artwork. `contentW`, `contentH` and the fit hold the text, the border and
the labels, so a dressed page fits, fills, scrolls and zooms like a bare one, and a host needs
no other call for it. `dress` and `undress` lay the page out again from its own spec. The web
wrapper reads that layout into `page.currentLayout`. The border goes around the text column.
The print sets that column left of the middle of the sheet, by 3.4 page units on a right page
and by 1.4 on a left one. A page with a border stands in the middle.

**The border hugs the writing of the mushaf, not of the page.** Above and below, it stands `gapY`
from the highest and the lowest ink that any page of the mushaf draws, pages 1 and 2 apart. The
page file states these two blanks (`blank_top` and `blank_bottom` in [file formats](../internals/format.md)). So the
border has one size and one place on every page, and no mark touches it. A page file that states
neither was released before 1.0: its border takes the air beside the text above and below it too,
as the engine of 0.15.0 placed it.

**An enlarged page leaves its surround out.** When the reader zooms past the printed size, the
border, the running heads, the side marks and the page number go. The text, the ayah markers, the
surah headers, the basmalah, tajweed and highlights stay. The text takes the whole width, with a
margin of 4 % on each side. At zoom 1 the page is the printed one. The page views fade the surround
out as the text grows, over 220 ms, and at once when the system asks for reduced motion. Set
`keepSurround` in the layout spec, or on the page view, to keep the surround as 1.0 did. The next
paragraph and the two notes about reflow below describe that choice.

**A kept surround has the same air on four sides.** When the reader zooms in and `gapY` is 0, the
text stands in the middle of the border by its ink, and the air above and below it becomes the air
beside it, less than the printed page's or more. It moves from the printed page's air at zoom 1 to
that at zoom 1.1. A border grows by whole repeats, and what they leave over opens the rows, so it
does not add to the air. Where the text does not fill the border of the printed page, as on pages 1
and 2 enlarged a little, the border keeps that height and only the two sides are equal. Where a set lists the sides of a border one
by one, text taller than the longest goes on the way the list grows: one more whole piece at each
side of the middle one.

**The ornament never stretches.** Each side of a border is a whole number of repeats of the
pattern between two corners. The two directions take one scale, and the second half of a side
mirrors the first. For each page the engine looks for the counts that keep the pattern close
to its printed size and the air around the text even. What the counts leave over stays blank
around the border.

- A printed page keeps its proportions, and the border goes around it.
- With `fillHeight`, the border fills the padded viewport and the lines open up inside it. A
  viewport that is too wide for that, such as a phone on its side, shows the printed page whole
  through `fitScale`. So does a viewport that only a border more than a quarter bigger would
  fill.
- Under reflow with `keepSurround`, the border and the labels keep the size they have on the printed page. The
  rows keep their width, and the border grows down by whole repeats. A band holds its title:
  the engine caps the title's growth, as `bannerZoom` does.
- With `pageFrameScale` 0, a side of the border takes at most 7.5 % of the content width up to
  430 px. The limit fades out from there to 700 px.

**Each label is on or off by itself**, with a border and without one. A border with plaques
(`hasPlaques`) holds the surah, the juz and the page number inside itself. Around every other
page they stand outside, and the layout makes room for them.

- The running head names the surah that most lines of the page belong to, and the juz of most
  lines. A page on which two or more surahs start names each of them. A lettering whose mushaf
  names hizbs gives the hizb in place of the juz (`label` is then `hizb`).
- In the plaques of a border, the two names have one size, never under three quarters of the
  size of a name of ordinary length there. As in print, no number follows a surah's name, and the
  plaque of a long name is made wider: a plaque that stretches takes room from the other one, and
  a plaque of fixed pieces takes a longer piece. Where that is not enough, a page on which three
  surahs or more begin names the first and the last, and then the first alone. A juz whose name
  still has no room is left out. A name left out is still listed, with `isDrawn` false and an
  empty place, so an app can show its own text.
- The margin marks stand in the outer margin: the right side of an odd page and the left side
  of an even one. They name the juz, the hizb and its quarters, the sajdahs and the saktahs.
  They are the marks that the lettering's mushaf prints, or all of these in a set without a
  lettering.
- A margin mark stands in the `marginFrame`. Its words set its height: the straight lines between
  its two ends get longer, and no ornament changes its shape. Without a `marginFrame`, the words
  stand in the plain medallion of the lettering. A `marginFrame` shows with `margin_mark`, and
  alone it asks for nothing.
- The marks take the same room on every page, so the text keeps one size. A page without a mark
  stands in the middle. A page with one does too when the viewport is wide enough. On a phone
  it moves aside by half of the mark's room.
- Pages 1 and 2 show no labels, and their border shows no plaques, as in the prints. The room
  for the labels stays, so the text does not jump when the reader turns the page.

`page.dressLabels()` lists the labels from the top down, in viewport px. `x0, y0, x1, y1` is
the free place a label stands in, `side` is the side of it the label is set at, and `ink` is
the box of its words. The free place of a margin mark is inside its frame, or its plain
medallion. `isDrawn` is false when the set has no drawing for a label. A host can then write that
label in a font of its own. Write nothing for a label whose place is empty: it is a name that a plaque has no room
for.

**Every ornament is placed from a measurement**, never a fixed offset: the medallion from
the printed ring's centre and radius, with the design's slot centre on the ring centre, the
band from the surah title's box across the text column, and the border and the labels from the
laid-out text. The same rules apply on every page.

**A dress the engine cannot place is refused.** `dress` returns null, and the page is left
undressed, when:

- an index is out of range;
- an ornament is of another kind than its key (a band given as `ayahMark`);
- a band has no slot, so there is no window to put the title in;
- a border or a margin frame has no pieces;
- the spec asks for nothing: no label, and no ornament but a margin frame.

**Paint the display list behind the page ink.** The engine hides only the printed ring and
the native band. The numeral inside the ring is the print's own ink and stays on top. For each
draw, a host does these steps:

1. Apply the transform of the layout placement that `placement` names, as it does for the ink.
   A medallion then follows its word onto its row under reflow, and a band follows its title.
   `placement` is null for the border, the labels and their frames: they take the layout's scale
   and offset alone.
2. Apply the draw's own `transform`, from the units of its path into page units.
3. Fill the path, with the even-odd rule when `evenOdd` is true, or stroke it when `stroke` is
   true. `strokeWidth` is in the units of the path. A stroke has round caps, and mitred joins
   up to 8 times its width when `mitre` is true, round joins otherwise.
4. Paint with `color`, or with `gradient` when the draw has one. A linear gradient runs from
   (0, 0) to (1, 0) in the units of the path, and a radial one from (0, 0) out to the unit
   circle. The end colours extend past both ends.

`CanvasRenderer` and the page views of the other packages do all of this. A host that keeps
the layer as an image keys it on the page and on `dressInfo().revision`. The revision counts up
on a new dress, on a layout that differs from the one before it, and on a new page ink. Each
page counts its own, and a new page can take the address of a freed one, so drop the image with
its page. In C, `qvp_dress_outline` gives the path of a draw by its number. A number names one
outline for as long as the set is loaded, so a host builds each native path once and shares it
between the pages that wear the set.

**Line art, dark pages and colours.** `lineArt` draws a kind as its pen lines alone, in the
page's ink. A font marker has no pen lines, so its fills are drawn as outlines. `dark` keeps
the hue of every colour of a design and changes its lightness: the pen lines turn light, the
pale tints turn dark, and the strong colours take a middle lightness. `colors` are used as
they are, on a light page and on a dark one. A lettering has two parts: 0 is the labels, in
the page's ink, and 1 is the plain medallion of a margin mark, in a tint of the colour the
border is mostly painted in.

## Where the app gets what the surround said

An enlarged page draws no running head and no page number, and `dressLabels()` lists none. An app
that shows them in its own bar asks for them. These calls work at every zoom, dressed or not.

| what | call |
|---|---|
| the page number | `page.page` |
| the surahs on the page | the `surah` of each of `page.ayahs`, in reading order |
| a surah's name | `atlas.surah(number)`, its `arabic` or `latin` |
| the juz and the hizb | `atlas.juzOf(surah, ayah)` and `atlas.divisionOf('hizb', surah, ayah)`, with an ayah of the page |

`pageLabel(language)`, which a page view reads to a screen reader, names the page number, as in 1.0.

A page view reads "Mushaf page 42" to a screen reader. Give it the atlas (`labelAtlas`) and it
reads "Mushaf page 42, Surah Baqarah, Juz 3", in English or Arabic (`labelLanguage`), with the
surahs as the atlas names them. A label that the app sets on the view takes its place.
`page.pageLabel(language, atlas)` gives the same text (Kotlin: `page.pageLabel(atlas, language)`).


## The two opening pages

Pages 1 and 2 print one short surah in a decorated frame of their own. When the reader wears a
page frame, these two pages follow it in one of two ways. The frame stands where the border of
page 3 stands, the hit tests, highlights, selection, ayah bands, tajweed colours, letters and ink
animation follow the words, and without a page frame the pages stay as printed.

**The decorated frame.** `ornaments.qvo` does not hold it: with that file alone, pages 1 and 2
wear the ordinary border. An app adds the frame of its style from the `opening/` folder of a data
package: `opening-hafs-kfgqpc-1441.qvo`, `opening-hafs-kfgqpc-1405.qvo` (or
`opening-hafs-kfgqpc-1405-coloured.qvo`) or `opening-hafs-kfgqpc-1414.qvo`. Add it to
the set, and the style's page frame brings it. A page dressed before takes it when it is dressed
again:

```js
const set = engine.loadOrnaments(await fetchBytes('ornaments.qvo'));
set.add(await fetchBytes('opening-hafs-kfgqpc-1441.qvo'));
page.dress(set, { style: 'hafs-kfgqpc-1441' });   // pages 1 and 2 wear the decorated frame
```

The same drawing is `ornaments/<style>/opening-frames.qvo` among the
[small files](../guides/ornaments.md#dress-a-page).

The file is large: 0.8 MB to 2 MB, 0.55 MB to 1.1 MB gzipped (the 1441 style is the largest).
Load it only when the reader wants that style, and only for an app that shows pages 1 and 2. A
surah band is not drawn on these pages, the surah
name stands in the drawing's own place for it, and the ayah markers are the style's. Page 2 has a
drawing of its own; it is not page 1 mirrored. The drawing is as wide as the border of page 3, to
the same outer line, and keeps its shape, so a spine band that runs off the printed sheet ends
where the drawing ends. The style `hafs-kfgqpc-1405` has two drawings, the plain one and
the coloured one of the 1984 print (`opening-hafs-kfgqpc-1405-coloured.qvo`): add one of
them.

Where the page files are those of the print the drawing was traced from, the words and the surah
name stand where that print has them. With another mushaf's pages they are fitted into the
drawing's windows. The windows are made for Hafs text.

**Without the file**, or for a style that has none, the surah name's band and the text stand as
one block in the middle of the ordinary page frame, the two pages at one scale.

**Zoom.** Magnifying (`magnify`) magnifies the drawing. Once the text is laid out again under zoom,
pages 1 and 2 leave the decorated frame for the ordinary one, and the words grow by the step from
the size the reader saw. They are never set smaller than on a page at zoom 1, so in the frame of
another mushaf the first step can grow them more.

**The ornaments are not part of the pages.** The data release carries an `ornaments.qvo`
of the assets whose licence is confirmed ([page data](../guides/data.md)). A fuller set is built from a
`quran-ws/quran-assets` checkout by `qvp-convert ornaments`. Each ornament carries its own
`licence` (`{id, status, redistributable, attribution}`) and the engine reports it so a host
can say so on screen. Read it before you publish a dressed page. The terms of the mushaf
ornaments do not allow printing inside Saudi Arabia, and `redistributable` does not say so.
