# Review of the public names before 1.0

This is a list of proposals. No name has changed. After 1.0 a rename needs a deprecated alias,
and a removal needs 2.0 (`VERSIONING.md`), so decide each row before 1.0.

The standard is `API-DESIGN.md`, `NAMING.md` and the Quran.ws terminology standard. The audit of
`scripts/check-terminology.sh` was run with a local, older copy of the standard (snapshot
`08b74f94cde7284d`, all entries are drafts) and reports no finding. The rows below are the
result of reading the names.

"Breaking" means that code written for 0.x stops compiling or reads another value.

## Decide before 1.0

| name | where | problem | proposed name | breaking |
|---|---|---|---|---|
| `qvp_unmask`, beside `qvp_unmask_all` | C, all wrappers | `unmask` removes the mask and resets its options. `unmask_all` shows each word and keeps the mask. The names read as the same thing | `qvp_mask_remove` / `page.removeMask()` | yes |
| `transitionMs` and `ms` | Kotlin and Swift say `transitionMs`; web, Dart and React Native say `ms`; C says `transition_ms` in styles and `ms` in `qvp_mask_transition` | one value has two names across the wrappers | `transitionMs` in each wrapper and `transition_ms` in C | yes (web, Dart, React Native) |
| `layoutRowWords`, `layoutWordRow` | Dart; web, Kotlin and Swift say `rowWords`, and web and Kotlin say `wordRow` | one operation has two names | `rowWords`, `wordRow` | yes (Dart) |
| `QvpGrid.lines` | C, all wrappers | a count named as a list. `QvpLayout.lines` is a list, and counts take `n_` | `n_lines` / `nLines` | yes |
| `numeral`, `headers` in the theme | `QvpTheme`, all wrappers | the path kinds are `ayah_number` and `header_ink`, and the ornament is `surah_header` | `ayah_number`, `surah_header` | yes |
| surah name band: `has_banner`, `banner_decoration`, `banner_zoom`, `surah_frames`, `surah_headers`, `header_ink`, `QVP_DECORATION_SURAH_NAME` | C, all wrappers, lite | four words (banner, frame, header, surah name) for one part of the page, and "banner" also covers the basmalah in `banner_zoom` | `surah_header` for the band, `surah_name` for its words: `has_surah_header`, `surah_header_decoration`, `surah_header_frames`. Keep `banner_zoom` and define "banner" in `NAMING.md` | yes |
| `centre` and `center`; `colour` and `color` | `QvpLineInfo.centre`; `QVP_SIDE_CENTER`, `QVP_ALIGN_CENTER`; reflow fill takes `centred` and `centered` | two spellings in one API. The API uses `color` | `center` | yes (`centre`) |
| `page` and `number` | engine wrappers say `page.page`; the lite decoder says `page.number` | the page number has two names | `page` in the lite decoder (keep `number` as well until 2.0) | no |
| `box: [x0, y0, x1, y1]` | lite decoder records; the engine wrappers have `x0`, `y0`, `x1`, `y1` | one rectangle has two shapes | add `x0`..`y1` to the lite records | no |
| `"n"` | atlas JSON, each surah | an abbreviation, and `QvpAtlasSurah` says `number` | `"number"` | yes (JSON; the atlas file does not change) |

## Worth a change, but not a blocker

| name | where | problem | proposed name | breaking |
|---|---|---|---|---|
| `place` (`makkah`, `madinah`) | `QvpSurah`, `QvpAtlasSurah`, atlas JSON | the standard has `revelation_classification` with `makki` and `madani` | `revelation`, values `makki` and `madani` | yes |
| `QvpRosette`, `qvp_rosettes` | C, all wrappers | the standard calls this sign `division_mark`, and the engine also has `QVP_DECORATION_DIVISION_MARK` | `QvpDivisionMark`, `qvp_division_marks` | yes |
| `hizb` (mark name) | mark table | the sign marks each quarter, not only a hizb | `division_mark` | yes (name, not id) |
| `QVP_LABEL_JUZ`, `QVP_LABELS_JUZ` | dress labels | in a mushaf that names hizbs the flag also means the hizb | document it, or add `QVP_LABELS_HIZB` | no |
| `height` (`lineSpacing` or `ink`) | `QvpHighlightStyle`, `qvp_word_bands` | reads as a number; it is the choice of band | `band_height` | yes |
| `style` | dress spec (a mushaf's ornaments), highlight style, `page.style()` (a colour rule) | three meanings | dress: `ornament_style` | yes |
| `lineage` (`scan`, `font`, `vector`) | ornament info | the word does not say what it is | `source` | yes |
| `recite_map` | C, all wrappers | not a clear noun, and `recite` is in no other name | `recitation_segment_words` | yes |
| `pad_x`, `pad_top`, `pad` and `padding` | highlight, layout, crop, passage | `pad` is an abbreviation that `NAMING.md` does not allow | `padding_x`, `padding_top`, `padding` | yes, large |
| `cx`, `cy`, `r`, `nx`, `ny` | `QvpAyahMark`, `qvp_view_anchor` | abbreviations that `NAMING.md` does not allow | add them to the list of allowed geometry names | no |
| `qvp_arabic(op)` | C | no noun or verb; `QVP_ARABIC_LOOSE` is `looseKey` in the wrappers | `qvp_arabic_apply`; `QVP_ARABIC_LOOSE_KEY` | yes |
| `qvp_theme`, `qvp_text`, `qvp_search`, `qvp_citation`, `qvp_tick`, `qvp_colors` | C | not in the `qvp_<noun>_<verb>` shape | keep, and write the exception in `NAMING.md` | no |
| `qvp_mask_back` | C, all wrappers | does not say that it hides words again | `qvp_mask_previous` | yes |
| `ayah_word_count` out value `is_complete` | Swift and Dart give named fields; Kotlin gives a `Pair` | a `Pair` has no names (also `findLetters`, `viewToLayout` in Kotlin) | named Kotlin data classes | yes (Kotlin) |
| `w` | `NNN.words.json` | a one-letter key | document it; the data format stays | no |
| `qpc` | text form | a publisher's acronym in an API | document it; it is the name the source data uses | no |
| `loadPage` | lite takes a URL, the engine takes bytes | one name, two contracts | document it, or `fetchPage` in the lite decoder | yes (lite) |
| `hitTest` | lite returns the word; the engine returns a `Hit` | one name, two results | document it, or `wordAt` in the lite decoder | yes (lite) |

## Checked and kept

`rasm_uthmani`, `rasm_imlai`, `rubu_al_hizb`, `nisf`, `ayah_mark`, `sajdah`, `saktah`,
`basmalah`, `waqf_*`, `rounded_zero`, `rectangular_zero`, `tanwin_al_*`, `waqf_al_muanaqah`.
`tajweed` is a recorded exception in `.terminology.json`. `sifr` is the family of the two zeros.
