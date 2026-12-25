# Page borders and the labels around the text

Date: 2026-12-25. Status: built. It replaces the page border, the overflow and the display list
of [the dress design](2026-10-12-dress-design.md). The placing of medallions and bands stays as
that design has it.

## Goal

A page in another mushaf's border looks right on every screen, from a small phone to a 5K
desktop. It can also show what a printed mushaf sets around its text: the surah, the juz, the
page number and the marks in the margin. A host turns each of these labels on or off.

## What was wrong

- A border was one traced picture of a whole page, cut into slices. The sides of one design
  were stretched to the page. The others repeated a slice, and the seams showed.
- The slices were traced one by one, each with its own palette. The converter matched the
  palettes by name, so four of the seven repeating borders were painted in wrong colours.
- The border was drawn around the content, over the padding. A notch or a toolbar covered it,
  and every host needed a second fit and a second clamp.
- The border was centred on the printed sheet. The text column stands 3.4 page units left of
  the middle of a right page and 1.4 left of the middle of a left one, so the air beside the
  text was uneven.
- A border kept its printed size on a phone, where the deepest one took a sixth of the width.
- On a dark page the design kept its paper colours, and its dark pen lines were lost.

## Decisions

### 1. A border is a kit of pieces

`quran-assets` holds a border as a corner, an edge that repeats and, for one design, a plaque.
Every piece uses one coordinate system: x runs along the side, y runs inwards from the outer
line, and the corner is at (0, 0). The upright sides are the same pieces with x and y swapped,
and the second half of a side mirrors the first. `docs/FORMAT.md`, "How a border is put
together", has the rules.

The engine joins the equal parts of all pieces into one outline, so no seam can show between
them. Pen lines are strokes with one width, and the ones that meet at a joint become one line.
Shaded areas are gradients.

### 2. Whole repeats and one scale

Nothing is stretched. The engine tries every count of repeats for the two directions and takes
the cheapest result. The price is a sum of squares, and these amounts cost the same:

| what a border gives up | amount |
|---|---|
| its printed size | 15 % |
| blank around it, when it fills a box | 1 % of the box |
| even air around a printed page | 4 page units |
| the printed length of a plaque | 20 % longer or 10 % shorter |

A small change in the size of an ornament is hard to see. Uneven air is seen at once, so it
costs more.

A box that is more than 3 % wider than the best border is not filled. The page keeps its
printed proportions and `fitScale` shows it whole. This is what a phone on its side and a
desktop get.

A box that only a much bigger border would fill is not filled either. The limit is a quarter
above the wanted size. A design of long repeats has few sizes that fit. On the shape of an
upright tablet, the size that filled the box best was 2.5 times the wanted one, and it left the
text half its size.

### 3. The border is part of the page

The padding runs from the viewport to the edge of the artwork, and the content size holds the
border and the labels. So a dressed page fits, fills, scrolls and zooms like a bare one, and
the calls for its overflow, its fit and its clamp are removed.

Under reflow the border and the labels keep their size on the screen. The sides grow by whole
repeats, and the rows open up a little to meet them.

### 4. A border takes at most 7.5 % of a phone on each side

The limit holds up to 430 px of content width and fades out at 700 px. Above that a border has
its printed size. A host that sets `pageFrameScale` gets the size it asked for.

### 5. Labels are optional, each by itself

A design with plaques holds the names and the page number inside the border. The plaques are
part of the pattern: a side has two, one or none, as the labels need. Around every other
design, and around a page with no border, the labels stand outside.

- The running head names the surah of most lines. A page on which two or more surahs begin
  names each of them. This rule gives the printed head on 601 of the 602 pages that have one.
  Page 587 begins two surahs and its print names one.
- The two opening pages carry no labels, as in the prints. Their room stays, so the text does
  not jump on the turn to page 3.
- A margin mark needs room on one side. Every page of the mushaf keeps that room, so the text
  has one size. A page without a mark splits the room evenly and stands in the middle. A page
  with one does too when the viewport has width to spare.
- The drawings come from the publisher's own page files, as outlines. A set without them still
  gives the place of each label, so a host can write the labels in a font.

### 6. A draw names an outline

The curves of a border are up to seven times those of a page. So a draw is an outline number,
a transform and a paint, and the host asks for each outline once. The numbers stay the same as
long as the set is loaded, so all pages share the native paths. The hosts also keep the layer
as an image for as long as the dress revision stays the same.

### 7. A rule for dark pages

`dark` works on the OKLab lightness of each colour. Pen lines and pale tints change places,
and the strong colours take a middle lightness. Hue and alpha stay. Colours that the host sets
are drawn as given. The other way, a second palette for each design, needs a choice for every
part of every ornament, and a set without one has no dark page.

### 8. A margin mark stands in an ornament

The publisher's page files draw a margin mark as words in a plain tinted medallion. The prints
set the words in an ornament: a cap, straight lines beside the words, and a foot or a second cap.
`quran-assets` holds that ornament as three pieces, in the colours of the print. An ornament set
has it as a kind of its own, `margin_frame`, so a host can leave it out or take another mushaf's.

- The lettering says how big the medallion of each mark is, and whether its two ends are alike.
  The frame takes that size. Words that are wider than its place for them make the whole frame
  bigger, and higher words make its straight lines longer.
- The frame is drawn at one scale. Only the straight lines are stretched, along themselves.
- The room beside the text is as wide as the widest mark of the lettering in that frame. It is
  the same on every page, so the text keeps one size.
- Without a margin frame, the words stand in the plain medallion.

### 9. A new format, and no reader for the old one

`QVO2` replaces `QVO1`. The old file holds whole pictures and slices, which the new layout
cannot use. The engine refuses it, and a host then shows its pages without a dress.

## Measurements

Curve operations on page 440. The ink of the page itself has 17,925.

| border | operations |
|---|---:|
| `mushaf-sousi` | 32,740 |
| `mushaf-hafs-adi` | 32,938 |
| `mushaf-qalon` | 33,188 |
| `mushaf-shubah` | 35,980 |
| `mushaf-douri` | 37,006 |
| `mushaf-hafs-madinah-kabir` | 39,622 |
| `mushaf-warsh` | 42,165 |
| `mushaf-hafs-madinah-mumtaza` | 73,638 |
| `mushaf-hafs-madinah-mumtaza-1414` | 123,996 |

The WebAssembly engine grew from 663 to 756 KB, and from 250 to 288 KB with gzip.

## Left open

- The licence of the four ornaments of 1414 and of the letterings is `provisional`. A set built
  with `--redistributable` leaves them out.
- The page data marks no eighths of a hizb, so the engine shows no mark for them.
