# Renames before 1.0

Status: in 1.0. `CHANGELOG.md`, "Breaking: names", states the same names.

The rows come from `2026-12-29-public-names-review.md`.

## Aliases

`API-DESIGN.md` says that a rename before 1.0 ships without an alias, and that the changelog
carries the old and new names. These renames go in before 1.0.0, so there is no alias.
An app that uses 0.x must change its code when it takes 1.0.0.

One row is an addition and not a rename: the lite decoder keeps `number` and `box`, and they
stay until 2.0.

The C struct layouts do not change. Only the names change. The C function `qvp_unmask` gets a
new symbol name, so a program built for 0.x does not link with 1.0.0.

## Table

| old name | new name | platform | reason |
|---|---|---|---|
| `qvp_unmask` | `qvp_mask_remove` | C | it read the same as `qvp_unmask_all`, which does something else |
| `unmask()` | `removeMask()` | web, Kotlin, Swift, Dart, React Native | same |
| `unmask()` (Rust) | `remove_mask()` | Rust | same |
| `ms` in `qvp_mask_transition` | `transition_ms` | C | one value, one name |
| `ms` (style, theme, highlight, reveal, mask options and arguments) | `transitionMs` | web, Dart, React Native | Kotlin and Swift already say `transitionMs` |
| `layoutRowWords`, `layoutWordRow` | `rowWords`, `wordRow` | Dart | the other wrappers use these names |
| `QvpGrid.lines` | `n_lines` | C, Rust | it is a count, and counts start with `n_` |
| `grid.lines` | `grid.nLines` | all wrappers | same |
| theme `numeral` | `ayah_number` / `ayahNumber` | C, Rust / all wrappers | the path kind is `ayah_number` |
| theme `headers` | `surah_header` / `surahHeader` | C, Rust / all wrappers | it colours the surah header |
| `has_banner` / `hasBanner` | `has_surah_header` / `hasSurahHeader` | C, Rust / all wrappers | one word for one part of the page |
| `banner_decoration` / `bannerDecoration` | `surah_header_decoration` / `surahHeaderDecoration` | C, Rust / all wrappers | same |
| `surah_frames` / `surahFrames` | `surah_header_frames` / `surahHeaderFrames` | C, Rust / all wrappers | same |
| `QvpLineInfo.centre`, `centre` | `center` | C, all wrappers | the API uses American spelling |
| fill `centred` (value and enum case) | `centered` | Rust, web, Kotlin, Swift, Dart, React Native | same |
| `page.number` only | `page.page` (also keep `number`) | lite decoder | the engine wrappers say `page.page` |
| `box` only | `x0`, `y0`, `x1`, `y1` (also keep `box`) | lite decoder | the engine wrappers use these names |
| atlas JSON `"n"` | `"number"` | atlas JSON (`qvp_atlas_json`, `atlas.json`) | no abbreviations; the atlas file does not change |

`banner_zoom` keeps its name. `NAMING.md` now says what "banner" means.

The conformance scenario files change with the names that they carry: the call `removeMask` and
the key `surahHeaderFrames`. The `ms` keys in the scenario files are test data and do not change.
