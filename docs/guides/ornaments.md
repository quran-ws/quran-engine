# Ornaments: page borders and opening pages

A page can wear the ornaments of a mushaf: the ayah marker, the surah header, the page border
and the margin frame. It can also show labels around its text. The ornaments are in separate
files, so an app loads them only when the reader wants them.

## Dress a page

A data release has one file for each kind of each style, in the folder `ornaments/` beside the
mushaf folders ([cdn.quran.ws](cdn.md#the-mushafs)). Load what the page wears into one set, and
fetch the files with the first page:

<!-- snippet: web/snippets.mjs#dress -->
```js
// `ornaments` is the release's folder of ornament files, beside the mushaf folders:
// https://cdn.quran.ws/qvp/v1.1.0/ornaments. Fetch what the page wears, with the first page.
const file = kind => bytes(`${ornaments}/hafs-kfgqpc-1441/${kind}.qvo`)
const set = engine.loadOrnaments(await file('page-frames'))
for (const kind of ['surah-headers', 'ayah-markers', 'labels']) set.add(await file(kind))
page.dress(set, { style: 'hafs-kfgqpc-1441', labels: ['surah_name', 'juz', 'page_number'] })
```
<!-- /snippet -->

The page lays out again after a dress. [Dress](../reference/ornaments.md) has every option.

Take the whole `ornaments.qvo` instead when the reader can pick any style without a wait. A set
takes a file at any time; a page takes what was added when it is dressed again. For labels, add the
`labels.qvo` of the mushaf whose ornaments the page wears; a mushaf with no such file takes that of
`hafs-kfgqpc-1441`. `all.qvo` is every kind of one style but the decorated frames of pages 1 and 2,
which are `opening-frames.qvo`.

## The opening pages

Pages 1 and 2 can wear the decorated frame of their style. That frame is a file of its own,
`opening-<style>.qvo`. See [the two opening pages](../reference/ornaments.md#the-two-opening-pages).

## Which engine reads which set

**Before 1.0, update the engine and the ornament set together.** An engine up to now reads one
format of the set and refuses the other. From 1.0, the rule is in [VERSIONING.md](../standards/VERSIONING.md):

| engine | take `ornaments.qvo` from | format | what the set holds |
|---|---|---|---|
| 0.13.0 and newer | `data-v0.9.0` | `QVO2` | the ornaments of nine mushafs, five letterings and the font-derived ayah markers |
| 0.7.0 to 0.12.0 | `data-v0.8.0` | `QVO1` | the ornaments of eight mushafs and the font-derived ayah markers |

`data-v0.7.0` has the same set as `data-v0.8.0`. `data-v0.5.0` and `data-v0.6.0` have a `QVO1`
set with the markers only.

The converter of 1.1 writes `QVO2` with two things after all that 1.0 reads: the round and
rounded windows of the side marks of the Hafs mushaf of 1405 AH, and its saktah in a plain box.
A 1.0 engine loads such a set and draws it as before, and 1.1 reads a set without them.

The pages do not depend on the set. The page files of `data-v0.8.0` and `data-v0.9.0` are
byte-identical, so an app can take its pages from one release and its set from the other.

A set in the wrong format does not load. These are the errors of engine 0.13.0:

| platform | error for a set in the wrong format |
|---|---|
| web | `loadOrnaments` throws an `Error` |
| iOS, macOS | `QvpOrnaments` throws `QvpError.badOrnaments` |
| Android | `QvpOrnaments` throws an `IllegalArgumentException` |
| Flutter | `loadOrnaments` throws a `FormatException` |
| React Native | the promise of `QvpOrnaments.load` rejects |
| C | `qvp_ornaments_load` returns `NULL` |

Write the data version into the app. `https://cdn.quran.ws/qvp/<mushaf>/latest.json` names the
newest data release of a mushaf, and a new release can hold a set that an older engine refuses.

## What is in it

The set has the ayah marker, the surah header, the page border and the margin frame of nine
mushafs of the King Fahd Glorious Qur'an Printing Complex. A margin frame is the ornament around
the words of a margin mark. The set also has five letterings: the surah names, the juz and hizb
names, the page digits and the margin marks of the Hafs, Duri, Qalun, Shu'bah and Warsh mushafs.
They are the outlines of the Complex's own page files.

The designs belong to the Complex, which permits all use except printing inside Saudi Arabia. The
usage rights that it publishes also rule out the import of printed mushafs into the Kingdom for
sale. The licence id is `LicenseRef-KFGQPC`. `redistributable` is true for these ornaments, and it
does not state the exceptions. The evidence is in `sources/licenses/` of `quran-ws/quran-assets`.

The style ids are those of `quran-assets` 0.2.0. A set of an earlier release has `mushaf-` ids,
and the engine finds a style under either id (`STYLE_ALIASES` in `crates/qvp-format`).

| style | mushaf |
|---|---|
| `duri-kfgqpc-1443` | Duri |
| `hafs-kfgqpc-1441` | Hafs, the ordinary mushaf |
| `hafs-kfgqpc-1440-large` | Hafs, Madinah, large |
| `hafs-kfgqpc-1443-premium` | Hafs, Madinah, mumtaza |
| `hafs-kfgqpc-1414` | Hafs, Madinah, mumtaza, the print of 1414 AH |
| `qalun-kfgqpc-1441` | Qalun |
| `shubah-kfgqpc-1442` | Shu'bah |
| `susi-kfgqpc-1437` | Susi |
| `warsh-kfgqpc-1440` | Warsh |

A border is a set of pieces with whole repeats: the engine puts it together for each page and
never stretches it. A margin frame is a set of pieces too, and its straight lines take the length
that the words need. The catalogue draws the pieces from the prints, and draws a design once for
the mushafs that share it.

A set without a lettering still works. The engine reports the place of each label, and a host
can write it in a font of its own.

Seven font markers have unverified terms and are in no release.

The format has no arc, so the converter writes each arc, circle, ellipse and rounded
corner in an ornament as cubic curves. The cubics follow the source curve to within 0.1
asset units, too close to see, but they are an approximation, not the source curve. In the
released set this applies to four ayah markers, `font-012` in the extralight, light,
regular-black and thin weights.
