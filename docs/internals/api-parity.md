# API parity

One row per C symbol in `crates/qvp-ffi/include/qvp.h`, one column per wrapper. `yes`
means the wrapper binds the symbol under the name `docs/standards/NAMING.md` prescribes.
`gap (…)` means the wrapper does not bind it and the gap is declared below with an issue.
`**missing**` means an undeclared gap, which fails CI.

`scripts/check-parity.py` regenerates the table between the markers; `--check` verifies
it. A second table lists platform-level gaps.

All wrappers accept the printed break mode (C: `QVP_BREAKS_PRINTED`, Swift:
`QvpBreaks.printed`, Kotlin: `QvpBreaks.PRINTED`, web and Flutter: `printed`).
React Native forwards its `reflowBreaks` prop to the native view.

## Declared gaps

A gap is one of four kinds. Each row says which, so the reader can tell whether anything
is owed.

- `issue #N`: a binding is owed; the issue tracks it.
- `native: …`: the symbol is a rendering or lifetime call the wrapper's own view makes;
  the app never needs it.
- `declarative: …`: the wrapper exposes the behaviour through props that reconcile
  handles natively.
- `list form: …`, `other shape: …` and `not applicable: …`: the same operation under
  another shape, or a symbol that exists for one host only.

| symbol | wrapper | why |
|---|---|---|
| `qvp_alloc` | android | not applicable: the host allocates; `qvp_alloc` serves the wasm host |
| `qvp_hit_areas_view` | react-native | other shape: JavaScript hit-tests in view dp with `hitTestView` and `hitTestExactView`. The page-unit `qvp_hit_areas` does not reach JavaScript either |
| `qvp_hit_options_default` | web | other shape: the wrapper's own option object starts at the defaults |
| `qvp_hit_options_default` | android | other shape: the wrapper's own option object starts at the defaults |
| `qvp_hit_options_default` | flutter | other shape: the wrapper's own option object starts at the defaults |
| `qvp_hit_options_default` | ios | other shape: the wrapper's own option object starts at the defaults |
| `qvp_hit_options_default` | react-native | other shape: the wrapper's own option object starts at the defaults |
| `qvp_layout_spec_default` | web | other shape: the wrapper's own option object starts at the defaults |
| `qvp_layout_spec_default` | android | other shape: the wrapper's own option object starts at the defaults |
| `qvp_layout_spec_default` | flutter | other shape: the wrapper's own option object starts at the defaults |
| `qvp_layout_spec_default` | ios | other shape: the wrapper's own option object starts at the defaults |
| `qvp_layout_spec_default` | react-native | other shape: the wrapper's own option object starts at the defaults |
| `qvp_highlight_style_default` | web | other shape: the wrapper's own option object starts at the defaults |
| `qvp_highlight_style_default` | android | other shape: the wrapper's own option object starts at the defaults |
| `qvp_highlight_style_default` | flutter | other shape: the wrapper's own option object starts at the defaults |
| `qvp_highlight_style_default` | ios | other shape: the wrapper's own option object starts at the defaults |
| `qvp_highlight_style_default` | react-native | other shape: the wrapper's own option object starts at the defaults |
| `qvp_passage_spec_default` | web | other shape: the wrapper's own option object starts at the defaults |
| `qvp_passage_spec_default` | android | other shape: the wrapper's own option object starts at the defaults |
| `qvp_passage_spec_default` | flutter | other shape: the wrapper's own option object starts at the defaults |
| `qvp_passage_spec_default` | ios | other shape: the wrapper's own option object starts at the defaults |
| `qvp_passage_spec_default` | react-native | other shape: the wrapper's own option object starts at the defaults |
| `qvp_dress_spec_default` | web | other shape: the wrapper's own option object starts at the defaults |
| `qvp_dress_spec_default` | android | other shape: the wrapper's own option object starts at the defaults |
| `qvp_dress_spec_default` | flutter | other shape: the wrapper's own option object starts at the defaults |
| `qvp_dress_spec_default` | ios | other shape: the wrapper's own option object starts at the defaults |
| `qvp_dress_spec_default` | react-native | other shape: the wrapper's own option object starts at the defaults |
| `qvp_dress_spec_style` | web | other shape: the wrapper's dress spec takes a style name |
| `qvp_dress_spec_style` | android | other shape: the wrapper's dress spec takes a style name |
| `qvp_dress_spec_style` | flutter | other shape: the wrapper's dress spec takes a style name |
| `qvp_dress_spec_style` | ios | other shape: the wrapper's dress spec takes a style name |
| `qvp_dress_spec_style` | react-native | other shape: the wrapper's dress spec takes a style name |
| `qvp_last_error` | react-native | other shape: a load that fails rejects its promise with the reason in the message |
| `qvp_ornament_style` | react-native | native: the kit calls it for `styles()`, and `ornamentStyles` hands the answer to JavaScript |
| `qvp_ornament_style_count` | react-native | native: the kit calls it for `styles()`, and `ornamentStyles` hands the answer to JavaScript |
| `qvp_page_label_with_atlas` | react-native | native: the kit calls it for `pageLabel`, which takes the atlas as its third argument |
| `qvp_tajweed_class` | react-native | native: the kit calls it when a scheme loads, and `tajweedInfo` hands the answer to JavaScript |
| `qvp_tajweed_legend` | react-native | native: the kit calls it when a scheme loads, and `tajweedInfo` hands the answer to JavaScript |
| `qvp_tajweed_legend_classes` | react-native | native: the kit calls it when a scheme loads, and `tajweedInfo` hands the answer to JavaScript |
| `qvp_tajweed_text` | react-native | native: the kit calls it when a scheme loads, and `tajweedInfo` hands the answer to JavaScript |
| `qvp_layout_current` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_layout_draw_list` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_layout_draw_revision` | react-native | native: `QvpRnPageView` calls it through the platform view while rendering; no drawing happens in JavaScript |
| `qvp_layout_groups` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_layout_ink_band` | react-native | native: `QvpRnPageView` calls it through the Kotlin `QvpPageView` while rendering; no drawing happens in JavaScript |
| `qvp_layout_omitted_paths` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_layout_path_groups` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_layout_placements` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_layout_repeats` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_layout_row_words` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_layout_word_row` | ios | native: `QvpPageView` calls it while rendering; the app sets the size through the zoom control |
| `qvp_layout_word_row` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_reflow_max_zoom` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_sideways_drag` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_swipe_pages` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_view_anchor` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_view_clamp` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_view_pan` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_view_swipe` | ios | native: `QvpPageView` calls it while rendering; the app sets the size through the zoom control |
| `qvp_view_swipe` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_view_zoom_about` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_word_bands_view` | react-native | other shape: JavaScript places its own overlay with `wordBoundsView`, a word's box in view dp. The page-unit `qvp_word_bands` does not reach JavaScript either |
| `qvp_zoom_at_step` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_zoom_carried` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_zoom_is_zoomed` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_zoom_level_candidates` | ios | not applicable: the steps a page ships with are `qvp_zoom_steps`; these two are the search behind them, which the lab drives |
| `qvp_zoom_level_candidates` | react-native | not applicable: the steps a page ships with are `qvp_zoom_steps`; these two are the search behind them, which the lab drives |
| `qvp_zoom_levels` | ios | not applicable: the steps a page ships with are `qvp_zoom_steps`; these two are the search behind them, which the lab drives |
| `qvp_zoom_levels` | react-native | not applicable: the steps a page ships with are `qvp_zoom_steps`; these two are the search behind them, which the lab drives |
| `qvp_zoom_pinch` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_zoom_spec` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_alloc` | ios | not applicable: the host allocates; `qvp_alloc` serves the wasm host |
| `qvp_alloc` | react-native | not applicable: the host allocates; `qvp_alloc` serves the wasm host |
| `qvp_dealloc` | android | not applicable: the host allocates; `qvp_alloc` serves the wasm host |
| `qvp_dealloc` | ios | not applicable: the host allocates; `qvp_alloc` serves the wasm host |
| `qvp_dealloc` | react-native | not applicable: the host allocates; `qvp_alloc` serves the wasm host |
| `qvp_color_parse` | react-native | other shape: JavaScript checks the colour itself (`css`, held to `conformance/parsing.tsv`) before it crosses to the native side |
| `qvp_target_parse` | react-native | other shape: JavaScript checks the target string itself (`checkTarget`) and the native side parses it |
| `qvp_page_grid` | react-native | other shape: bound as `grid()` |
| `qvp_page_line_spacing` | react-native | other shape: `info().lineSpacing` |
| `qvp_page_load` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript (`pageUri` prop) |
| `qvp_page_free` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_geometry` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_tick` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_colors` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_styled_paths` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_color_of` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_highlight_boxes_view` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_mask_boxes_view` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_hit_areas` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_line_bands` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_word_bands` | react-native | native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript |
| `qvp_highlight_add` | react-native | declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript |
| `qvp_highlight_move` | react-native | declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript |
| `qvp_highlight_restyle` | react-native | declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript |
| `qvp_highlight_remove` | react-native | declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript |
| `qvp_style_hide` | react-native | declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript |
| `qvp_atlas_surah_count` | react-native | list form: bound as `atlasSurahs()` |
| `qvp_style_add` | react-native | declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript |
| `qvp_style_add_target` | react-native | declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript |
| `qvp_style_add_letters` | react-native | declarative: the `styles` prop takes a rule with `letters` |
| `qvp_style_remove` | react-native | declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript |
| `qvp_style_recolor` | react-native | declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript |
| `qvp_style_clear` | react-native | declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript |
| `qvp_style_clear_layer` | react-native | declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript |
| `qvp_mask_remove` | react-native | declarative: the `mask` prop; a change or removal of the prop removes the old mask natively |
| `qvp_style_default_color` | react-native | declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript |
| `qvp_highlight_clear` | react-native | declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript |
| `qvp_highlight_words` | react-native | declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript |
| `qvp_surah_at` | react-native | list form: bound as `surahs()` |
| `qvp_surah_count` | react-native | list form: bound as `surahs().length` |
| `qvp_atlas_surah_at` | react-native | list form: bound as `atlasSurahs()` |
| `qvp_word_info` | react-native | list form: bound as `word(i)` and `words()` |
| `qvp_ayah_info` | react-native | list form: bound as `ayahs()` |
| `qvp_line_info` | react-native | list form: bound as `lines()` |
| `qvp_decoration_info` | react-native | list form: bound as `decorations()` |
| `qvp_letter_count` | react-native | list form: bound as `letters()`, which gives each letter of a word with its members and marks |
| `qvp_letter_info` | react-native | list form: bound as `letters()`, which gives each letter of a word with its members and marks |
| `qvp_letter_members` | react-native | list form: bound as `letters()`, which gives each letter of a word with its members and marks |
| `qvp_text` | react-native | list form: `text(target)` takes a target |
| `qvp_alloc` | flutter | not applicable: the host allocates; `qvp_alloc` serves the wasm host |
| `qvp_dealloc` | flutter | not applicable: the host allocates; `qvp_alloc` serves the wasm host |
| `qvp_zoom_level_candidates` | flutter | not applicable: the steps a page ships with are `qvp_zoom_steps`; these two are the search behind them, which the lab drives |
| `qvp_zoom_levels` | flutter | not applicable: the steps a page ships with are `qvp_zoom_steps`; these two are the search behind them, which the lab drives |
| `qvp_layout_groups` | flutter | other shape: `qvp_layout_draw_list` and `qvp_layout_placements` carry the same placements, and the draw list leaves out what the layout omits |
| `qvp_layout_repeats` | flutter | other shape: `qvp_layout_draw_list` and `qvp_layout_placements` carry the same placements, and the draw list leaves out what the layout omits |
| `qvp_layout_path_groups` | flutter | other shape: `qvp_layout_draw_list` and `qvp_layout_placements` carry the same placements, and the draw list leaves out what the layout omits |
| `qvp_layout_omitted_paths` | flutter | other shape: `qvp_layout_draw_list` and `qvp_layout_placements` carry the same placements, and the draw list leaves out what the layout omits |
| `qvp_passage_load` | react-native | native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout` |
| `qvp_passage_load_basmalah` | react-native | native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout` |
| `qvp_passage_load_ayah_mark` | react-native | native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout` |
| `qvp_passage_styled_draw_list` | react-native | not applicable: `QvpRnPassageView` opens its own pages, with no letter layer and no rules, so the styled list is its draw list |
| `qvp_passage_dress` | react-native | native: `QvpRnPassageView` takes the `dress` prop, the page view's spec, and draws the medallions behind the ink |
| `qvp_passage_undress` | react-native | native: `QvpRnPassageView` takes the `dress` prop, the page view's spec, and draws the medallions behind the ink |
| `qvp_passage_dress_draw_list` | react-native | native: `QvpRnPassageView` takes the `dress` prop, the page view's spec, and draws the medallions behind the ink |
| `qvp_passage_dress_outline` | react-native | native: `QvpRnPassageView` takes the `dress` prop, the page view's spec, and draws the medallions behind the ink |
| `qvp_dress_draw_list` | react-native | native: `QvpRnPageView` takes the `dress` prop and draws the ornaments and the labels behind the ink; no drawing happens in JavaScript |
| `qvp_dress_outline` | react-native | native: `QvpRnPageView` takes the `dress` prop and draws the ornaments and the labels behind the ink; no drawing happens in JavaScript |
| `qvp_passage_free` | react-native | native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout` |
| `qvp_passage_ayah_count` | react-native | native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout` |
| `qvp_passage_ayah_text` | react-native | native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout` |
| `qvp_passage_line_spacing` | react-native | native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout` |
| `qvp_passage_layout` | react-native | native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout` |
| `qvp_passage_rows` | react-native | native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout` |
| `qvp_passage_words` | react-native | native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout` |
| `qvp_passage_ayahs` | react-native | native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout` |
| `qvp_passage_draw_list` | react-native | native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout` |
| `qvp_passage_placements` | react-native | native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout` |

## Platform-level gaps

| gap | wrappers | issue |
|---|---|---|
| no CI job builds the iOS, macOS, Windows or web targets | flutter | #129 |

## Page views

Web has no page view. `CanvasRenderer.draw(page)` fits a page to its canvas as the views do;
zoom, pan and touch stay the app's.

The C table above covers the engine. A page view is a platform convenience
(`docs/standards/API-DESIGN.md`), so the views differ where the platforms differ. This table
names every known difference.

| difference | wrappers | why |
|---|---|---|
| no page view: the app draws with `CanvasRenderer` and reads the pointer itself | web | the DOM owns layout and events |
| the view takes an address (`pageUri`, `pageBase64`) and loads the page itself, and so has `onPageLoad` and `onError`; elsewhere the app loads the page and the load call throws | react-native | a JavaScript app cannot hand a native page to a native view |
| `onDressChanged` and `onRevealChanged` | react-native only | elsewhere the app calls `dress` and `reveal` itself and has the answer |
| dress, theme, styles, highlights, mask and reveal are props of the view; elsewhere they are calls on the page | react-native | declarative |
| hit distance is `hitOptions` in Android, iOS and macOS, `hitMaxDistance` in Flutter and React Native | all | the views name the one option they let through |
| pinch and pan are `zoomEnabled` in Android, iOS, macOS and React Native, `panZoomEnabled` in Flutter | flutter | |
| padding, line spacing and fill height are fields of `layout` (`QvpViewLayout`); elsewhere they are properties of the view | flutter | one value object rebuilds the widget once |
| no `maxZoom` | react-native | not bound |
| `onDoubleTap` and `onLongPress` replace what the view does on those gestures | iOS and macOS only | not bound elsewhere; the views reset the zoom and select |
| `zoomSpringsBack` and `longPressDuration` | iOS and macOS only | not bound elsewhere |
| `QvpError` carries no message: read `QvpError.lastReason` in the `catch`; the web error, the Kotlin and Dart exceptions and React Native's `onError` carry the reason | iOS and macOS | |

## Renames for 1.0

These ship without aliases. This table is the migration guide and the changelog repeats it.

| before | 1.0 |
|---|---|
| C `qvp_unmask` | `qvp_mask_remove` |
| `page.unmask()` (web, Kotlin, Swift, Dart, React Native) | `page.removeMask()` |
| Rust `Page::unmask` | `Page::remove_mask` |
| `ms`, the transition time: web, Dart and React Native options and arguments | `transitionMs` |
| C `qvp_mask_transition(page, ms)`, the parameter name | `transition_ms` |
| Dart `layoutRowWords`, `layoutWordRow` | `rowWords`, `wordRow` |
| `QvpGrid.lines` (C), `grid.lines` (wrappers), Rust `Grid::lines` | `n_lines`, `nLines` |
| theme `numeral`, `headers` | `ayah_number` / `ayahNumber`, `surah_header` / `surahHeader` |
| ayah mark `numeral_path` / `numeralPath` | `ayah_number_path` / `ayahNumberPath` |
| surah `has_banner` / `hasBanner` | `has_surah_header` / `hasSurahHeader` |
| surah `banner_decoration` / `bannerDecoration` | `surah_header_decoration` / `surahHeaderDecoration` |
| layout `surah_frames` / `surahFrames` | `surah_header_frames` / `surahHeaderFrames` |
| line `centre` | `center` |
| reflow fill `centred` (`Fill::Centred`, `QvpFill.CENTRED`, `.centred`) | `centered` (`Fill::Centered`, `CENTERED`, `.centered`); `'centred'` is no longer accepted |
| Rust `Page::line_centre`, `slot_centre` | `line_center`, `slot_center` |
| atlas JSON, surah key `"n"` | `"number"`; `"n"` is still written, deprecated, through 1.x |

## Renames for 0.2

The header cleanup `docs/standards/NAMING.md` calls for. 0.2.0 is pre-1.0, so the old
names go without aliases; this table is the migration guide and the changelog repeats it.
Wrapper spellings are the reference wrapper's (`web/qvp.js`); the others use the same names
in their own casing. The `_view` suffix, `_count`, `_of`, `is_` and the full-word rule apply
to every language.

### Functions

| cluster | old C | new C | old wrapper | new wrapper | why |
|---|---|---|---|---|---|
| rectangles | `qvp_hit_boxes` | `qvp_hit_areas` | `page.hitBoxes` | `page.hitAreas` | a partition of each line, not a rectangle the app draws |
| rectangles | `qvp_highlight_boxes` | `qvp_highlight_boxes_view` | `page.highlightBoxes` | `page.highlightBoxesView` | viewport pixels, so `_view` |
| rectangles | `qvp_mask_boxes` | `qvp_mask_boxes_view` | `page.maskBoxes` | `page.maskBoxesView` | viewport pixels, so `_view` |
| rectangles | `qvp_band_boxes` | `qvp_word_bands` | `page.bandBoxes` | `page.wordBands` | the band of each word, page units |
| rectangles | `qvp_crop_box` | `qvp_crop_bounds` | `page.cropBox` | `page.cropBounds` | an extent you read |
| rectangles | `qvp_word_box_view` | `qvp_word_bounds_view` | `page.wordBoxView` | `page.wordBoundsView` | an extent you read, viewport pixels |
| hit tests | `qvp_hit_test` | `qvp_hit_test_exact` | `page.hitTest` | `page.hitTestExact` | the exact-outline variant is the special case |
| hit tests | `qvp_hit_test_view` | `qvp_hit_test_exact_view` | `page.hitTestView` | `page.hitTestExactView` |  |
| hit tests | `qvp_hit_test_ex` | `qvp_hit_test` | `page.hitTestEx` | `page.hitTest` | gap-aware is the common case; `_ex` is banned |
| hit tests | `qvp_hit_test_view_ex` | `qvp_hit_test_view` | `page.hitTestViewEx` | `page.hitTestView` |  |
| hide and reveal | `qvp_hide` | `qvp_style_hide` | `page.hide` | `page.hide` | the style prefix, like every subsystem |
| hide and reveal | `qvp_hide_word` | `qvp_mask_word` | `page.hideWord` | `page.maskWord` | the mask prefix pairs `mask` with `unmask` |
| hide and reveal | `qvp_hide_all` | `qvp_mask_all` | `page.hideAll` | `page.maskAll` |  |
| hide and reveal | `qvp_hide_back` | `qvp_mask_back` | `page.hideBack` | `page.maskBack` |  |
| hide and reveal | `qvp_reveal_word` | `qvp_unmask_word` | `page.revealWord` | `page.unmaskWord` | `reveal` is the greyed-page subsystem only |
| hide and reveal | `qvp_reveal_all` | `qvp_unmask_all` | `page.revealAll` | `page.unmaskAll` |  |
| hide and reveal | `qvp_reveal_next` | `qvp_unmask_next` | `page.revealNext` | `page.unmaskNext` |  |
| hide and reveal | `qvp_reveal_at` | `qvp_reveal_position` | `page.revealAt` | `page.revealPosition` | `_at(i)` means by index |
| hide and reveal | `qvp_reveal_steps` | `qvp_reveal_step_count` | `page.revealSteps` | `page.revealStepCount` | a plural is a list; a count is `_count` |
| highlight verbs | `qvp_highlight` | `qvp_highlight_add` | `page.highlight` | `page.highlight` | prefix first, verb second |
| highlight verbs | `qvp_rehighlight` | `qvp_highlight_move` | `page.rehighlight` | `page.moveHighlight` |  |
| highlight verbs | `qvp_restyle_highlight` | `qvp_highlight_restyle` | `page.restyleHighlight` | `page.restyleHighlight` |  |
| highlight verbs | `qvp_unhighlight` | `qvp_highlight_remove` | `page.unhighlight` | `page.removeHighlight` |  |
| highlight verbs | `qvp_clear_highlights` | `qvp_highlight_clear` | `page.clearHighlights` | `page.clearHighlights` |  |
| lookup verbs | `qvp_resolve` | `qvp_target_words` | `page.resolve` | `page.targetWords` | named for what it returns |
| lookup verbs | `qvp_atlas_find_surah` | `qvp_atlas_search_surahs` | `atlas.findSurah` | `atlas.searchSurahs` | `find` is an exact key; this is a text search |
| lookup verbs | `qvp_atlas_division_at` | `qvp_atlas_division_of` | `atlas.divisionAt / juzAt` | `atlas.divisionOf / juzOf` | `_of(surah, ayah)` is containment |
| plural or count | `qvp_surahs_count` | `qvp_surah_count` | `page.surahs().length` | `page.surahs().length` | wrappers keep the list form |
| plural or count | `qvp_atlas_pages` | `qvp_atlas_page_count` | `atlas.pages()` | `atlas.pageCount()` |  |
| plural or count | `qvp_atlas_surahs` | `qvp_atlas_surah_count` | `atlas.surahs()` | `atlas.surahs()` | the C count feeds the wrapper's list |
| plural or count | `qvp_styled` | `qvp_styled_paths` | `page.styled()` | `page.styledPaths()` |  |
| text twins | `qvp_text_target` | `qvp_text` | `page.text(target)` | `page.text(target)` | one `qvp_text` taking a target; the word-list form is `QVP_TARGET_WORDS` |
| colours | `qvp_paint` | `qvp_colors` | `page.paint()` | `page.colors()` | nouns for reads |
| colours | `qvp_style_repaint` | `qvp_style_recolor` | `page.restyle` | `page.recolorStyle` | verbs for writes |
| colours | `qvp_style_default` | `qvp_style_default_color` | `page.setDefaultInk` | `page.setDefaultColor` | `set` writes one value |
| colours | `qvp_style_remove` | `qvp_style_remove` | `page.unstyle` | `page.removeStyle` | wrapper only: `un-` is not a verb in the vocabulary |
| abbreviations | `qvp_deco_info` | `qvp_decoration_info` | `page.decos[i]` | `page.decorations[i]` |  |
| abbreviations | `qvp_natural_pitch` | `qvp_page_line_spacing` | `page.naturalPitch` | `page.lineSpacing` | the owning noun carries the meaning |
| layout | `qvp_gap_to_fill` | (removed) | `engine.gapToFill(pageW, …)` | (removed) | `qvp_layout_line_spacing_to_fill` covers it from a spec |
| layout | `qvp_layout_gap_to_fill` | `qvp_layout_line_spacing_to_fill` | `page.layoutGapToFill` | `page.layoutLineSpacingToFill` | returns the multiplier, not a gap: `line_gap` is gone |
| layout | `qvp_wasted_fraction` | `qvp_layout_wasted_fraction` | `engine.wastedFraction(pageW, …)` | `page.layoutWastedFraction(spec)` | takes the page and a spec |
| layout | (new) | `qvp_page_grid` |  | `page.grid` | `{n_lines, line_spacing}` of the mushaf's design grid; replaces `QvpLayoutSpec.nominal_lines` |
| layout | (new) | `qvp_layout_printed_height` |  | `page.layoutPrintedHeight(spec)` | the page's height at the printed pitch for a spec, before fill-height adds leading |
| version | `qvp_version` | `qvp_format_version` | `engine.version` | `engine.formatVersion` | the page format version |
| version | (new) | `qvp_version` |  | `engine.version` | the engine version as a string, `0.2.0` |

### Types, fields, enums and parameters

| cluster | old | new | why |
|---|---|---|---|
| rectangles | `QvpHitBox` | `QvpHitArea` |  |
| rectangles | `QvpCropBox` | `QvpCropBounds` |  |
| hit tests | `QvpHitEx` | `QvpHit` | one struct: `word, path, decoration, line, distance, is_exact`; the exact variants fill it too |
| hit tests | `QvpHitOptions.exact_first` | `QvpHitOptions.prefer_exact` | an option is named after the behaviour |
| kind | `QvpDecoInfo.kind` | `QvpDecorationInfo.decoration` | a discriminator takes its enum's name |
| kind | `QvpDivision.kind` | `QvpDivision.division` |  |
| kind | `QvpTarget.kind` | `QvpTarget.target` |  |
| kind | `QvpSelector.kind` | `QvpSelector.selector` |  |
| kind | `qvp_arabic(kind)` | `qvp_arabic(op)` | `QVP_ARABIC_STRIP`, `FOLD`, `NORMALIZE`, `LOOSE`, `SEARCH_KEY` |
| kind | `QVP_DECO_*` | `QVP_DECORATION_*` |  |
| kind | `QVP_SEL_*` | `QVP_SELECTOR_*` |  |
| kind | `QVP_DIV_*` | `QVP_DIVISION_*` |  |
| kind | `QVP_HL_*` | `QVP_HIGHLIGHT_*` |  |
| kind | `QVP_BAND_PITCH` | `QVP_BAND_LINE_SPACING` |  |
| loose | `qvp_search(loose)` | `qvp_search(loose_match)` |  |
| loose | `QvpMatch.loose` | `QvpMatch.is_loose_match` |  |
| abbreviations | `QvpDecoInfo` | `QvpDecorationInfo` |  |
| abbreviations | `QvpPageInfo.n_decos` | `QvpPageInfo.n_decorations` |  |
| abbreviations | `QvpWordInfo.line_no / ayah_idx / line_idx` | `QvpWordInfo.line_number / ayah_index / line_index` |  |
| abbreviations | `QvpAyahInfo.ayah_mark_deco` | `QvpAyahInfo.ayah_mark_decoration` |  |
| abbreviations | `QvpLineInfo.line_no` | `QvpLineInfo.line_number` |  |
| abbreviations | `QvpHit.deco` | `QvpHit.decoration` |  |
| abbreviations | `QvpLineBand.line_no` | `QvpLineBand.line_number` |  |
| abbreviations | `QvpLayout.ox / oy` | `QvpLayout.offset_x / offset_y` |  |
| abbreviations | `QvpSurahInfo.banner_deco` | `QvpSurah.surah_header_decoration` |  |
| abbreviations | `QvpDivision.n / ayah_idx` | `QvpDivision.number / ayah_index` |  |
| abbreviations | `QvpAyahMark.deco` | `QvpAyahMark.decoration` |  |
| abbreviations | `QvpRosette.deco` | `QvpRosette.decoration` |  |
| abbreviations | `QvpSajdah.deco` | `QvpSajdah.decoration` |  |
| abbreviations | `QvpCropBox.ayah_mark_deco` | `QvpCropBounds.ayah_mark_decoration` |  |
| abbreviations | `QvpAtlasSurah.n` | `QvpAtlasSurah.number` |  |
| abbreviations | parameters `idx`, `wi`, `ai`, `vx`, `vy` | `index`, `word_index`, `ayah_index`, `view_x`, `view_y` |  |
| Info suffix | `QvpSurahInfo` | `QvpSurah` | a metadata record is a plain noun |
| layout | `QvpLayout.pitch` | `QvpLayout.line_spacing` |  |
| layout | `QvpLayoutSpec.line_gap` | (removed) | spacing is one multiplier |
| layout | `QvpLayoutSpec.nominal_lines` | `QvpLayoutSpec.grid_lines` | 0 means the page's own grid (`qvp_page_grid`); pass a count to lay a page out on another grid |
| layout | `QVP_DEFAULT_NOMINAL_LINES` | `QVP_DEFAULT_GRID_LINES` |  |
| booleans | every bool field and parameter | `uint8_t` | `fill_height`, `prefer_exact`, `is_exact`, `is_loose_match`, `normalize`, `loose_match`, `keep_ayah_marks`, `by_ayah`, `ayah_marks`, `reverse` |
| booleans | `qvp_ayah_word_count(complete)` | `qvp_ayah_word_count(is_complete)` |  |
| booleans | `qvp_selection_text(citation)` | `qvp_selection_text(include_citation)` |  |

### Wrapper fields

The object fields every wrapper exposes follow the C fields:

| old | new |
|---|---|
| `word.lineIdx / ayahIdx / lineNo` | `word.lineIndex / ayahIndex / lineNumber` |
| `line.lineNo` | `line.lineNumber` |
| `hit.deco` | `hit.decoration` |
| `page.decos / nDecos` | `page.decorations / nDecorations` |
| `deco.kind` | `decoration.decoration` |
| `division.kind / n` | `division.division / number` |
| `ayah.ayahMarkDeco` | `ayah.ayahMarkDecoration` |
| `surah.bannerDeco` | `surah.surahHeaderDecoration` |
| `layout.ox / oy / pitch` | `layout.offsetX / offsetY / lineSpacing` |
| `LayoutSpec.lineGap / nominalLines` | (removed) |
| `HitOptions.exactFirst` | `HitOptions.preferExact` |
| `hit.exact` | `hit.isExact` |
| `SearchOptions.loose / match.loose` | `SearchOptions.looseMatch / match.isLooseMatch` |
| `highlight style height 'pitch'` | `'lineSpacing'` |
| `onDecoTap` | `onDecorationTap` |

## Platform conveniences

Members a wrapper adds in its own idiom. Each is view state or a host service; none of them
makes a decision the engine could make (`docs/standards/API-DESIGN.md`, the three tiers).

| convenience | where | note |
|---|---|---|
| pan and pinch transform | every page view | the engine's view calls on every platform (`viewZoomAbout`, `viewPan`, `viewClamp`, `viewToLayout`), with the fitted page as the floor of a magnifying pinch and the engine's `MAX_ZOOM` as its ceiling; a page view or controller may lower the ceiling (`maxZoom`) and reports the glass factor (`peekScale`), on iOS, Android and Flutter, for host overlays that scale with it. `conformance/scenarios/zoom.json` holds the engine's answers that every wrapper test replays |
| view policy helpers | iOS, `QvpViewPolicy` | `maxZoom`, `clampZoom(_:fit:ceiling:)` and `swipeDirection` hand the engine's answers on: `QVP_DEFAULT_MAX_ZOOM`, `qvp_view_zoom_about` and `qvp_swipe_pages`. The zoomed threshold is the engine's `zoomIsZoomed` |
| zoom spring | iOS, `QvpZoomSpring` | eases a released pinch back to the fitted transform on a display link of its own |
| ornament painter | iOS, `OrnamentDraw.paint(in:)` | paints one draw of `dressDrawList()` into a `CGContext`, as the page views do. The transform, the colour and the gradient are the engine's |
| page cache | iOS, `QvpPageCache` | the policy in [the example app](example-app.md); the other platforms follow it in their examples |
| long press, double tap, tap callbacks | every page view | gesture recognition only. The hit comes from `qvp_hit_test`. `onWordTap` passes the word and the hit, and `onDecorationTap` the decoration and the hit, on Android, iOS and Flutter. React Native carries the same pair in one event. On iOS, `onLongPressAt` passes the point of the press with the hit, for `letterAt` (`qvp_hit_test_letter_view`) |

## Matrix

<!-- parity:begin -->
220 symbols in the header, 220 Rust exports. web: 214 bound, android: 212 bound, flutter: 206 bound, ios: 208 bound, react-native: 114 bound.

| symbol | web | android | flutter | ios | react-native |
|---|---|---|---|---|---|
| `qvp_alloc` | yes | gap (not applicable: the host allocates; `qvp_alloc` serves the wasm host) | gap (not applicable: the host allocates; `qvp_alloc` serves the wasm host) | gap (not applicable: the host allocates; `qvp_alloc` serves the wasm host) | gap (not applicable: the host allocates; `qvp_alloc` serves the wasm host) |
| `qvp_arabic` | yes | yes | yes | yes | yes |
| `qvp_atlas_division` | yes | yes | yes | yes | yes |
| `qvp_atlas_division_of` | yes | yes | yes | yes | yes |
| `qvp_atlas_free` | yes | yes | yes | yes | yes |
| `qvp_atlas_json` | yes | yes | yes | yes | yes |
| `qvp_atlas_load` | yes | yes | yes | yes | yes |
| `qvp_atlas_page_count` | yes | yes | yes | yes | yes |
| `qvp_atlas_page_of` | yes | yes | yes | yes | yes |
| `qvp_atlas_page_range` | yes | yes | yes | yes | yes |
| `qvp_atlas_pages_of_juz` | yes | yes | yes | yes | yes |
| `qvp_atlas_search_surahs` | yes | yes | yes | yes | yes |
| `qvp_atlas_surah` | yes | yes | yes | yes | yes |
| `qvp_atlas_surah_at` | yes | yes | yes | yes | gap (list form: bound as `atlasSurahs()`) |
| `qvp_atlas_surah_count` | yes | yes | yes | yes | gap (list form: bound as `atlasSurahs()`) |
| `qvp_attach_letters` | yes | yes | yes | yes | yes |
| `qvp_ayah_info` | yes | yes | yes | yes | gap (list form: bound as `ayahs()`) |
| `qvp_ayah_keys` | yes | yes | yes | yes | yes |
| `qvp_ayah_label` | yes | yes | yes | yes | yes |
| `qvp_ayah_marks` | yes | yes | yes | yes | yes |
| `qvp_ayah_marks_view` | yes | yes | yes | yes | yes |
| `qvp_ayah_word_count` | yes | yes | yes | yes | yes |
| `qvp_category_name` | yes | yes | yes | yes | yes |
| `qvp_citation` | yes | yes | yes | yes | yes |
| `qvp_color_of` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_color_parse` | yes | yes | yes | yes | gap (other shape: JavaScript checks the colour itself (`css`, held to `conformance/parsing.tsv`) before it crosses to the native side) |
| `qvp_colors` | yes | yes | yes | yes | yes |
| `qvp_crop_bounds` | yes | yes | yes | yes | yes |
| `qvp_crop_svg` | yes | yes | yes | yes | yes |
| `qvp_dealloc` | yes | gap (not applicable: the host allocates; `qvp_alloc` serves the wasm host) | gap (not applicable: the host allocates; `qvp_alloc` serves the wasm host) | gap (not applicable: the host allocates; `qvp_alloc` serves the wasm host) | gap (not applicable: the host allocates; `qvp_alloc` serves the wasm host) |
| `qvp_decoration_info` | yes | yes | yes | yes | gap (list form: bound as `decorations()`) |
| `qvp_decoration_placement` | yes | yes | yes | yes | yes |
| `qvp_divisions` | yes | yes | yes | yes | yes |
| `qvp_dress` | yes | yes | yes | yes | yes |
| `qvp_dress_draw_list` | yes | yes | yes | yes | gap (native: `QvpRnPageView` takes the `dress` prop and draws the ornaments and the labels behind the ink; no drawing happens in JavaScript) |
| `qvp_dress_info` | yes | yes | yes | yes | yes |
| `qvp_dress_labels` | yes | yes | yes | yes | yes |
| `qvp_dress_outline` | yes | yes | yes | yes | gap (native: `QvpRnPageView` takes the `dress` prop and draws the ornaments and the labels behind the ink; no drawing happens in JavaScript) |
| `qvp_dress_spec_default` | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) |
| `qvp_dress_spec_style` | gap (other shape: the wrapper's dress spec takes a style name) | gap (other shape: the wrapper's dress spec takes a style name) | gap (other shape: the wrapper's dress spec takes a style name) | gap (other shape: the wrapper's dress spec takes a style name) | gap (other shape: the wrapper's dress spec takes a style name) |
| `qvp_engine_name` | yes | yes | yes | yes | yes |
| `qvp_family_name` | yes | yes | yes | yes | yes |
| `qvp_find_letters` | yes | yes | yes | yes | yes |
| `qvp_find_word` | yes | yes | yes | yes | yes |
| `qvp_format_version` | yes | yes | yes | yes | yes |
| `qvp_geometry` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_has_letters` | yes | yes | yes | yes | yes |
| `qvp_highlight_add` | yes | yes | yes | yes | gap (declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript) |
| `qvp_highlight_boxes_view` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_highlight_clear` | yes | yes | yes | yes | gap (declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript) |
| `qvp_highlight_handles` | yes | yes | yes | yes | yes |
| `qvp_highlight_move` | yes | yes | yes | yes | gap (declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript) |
| `qvp_highlight_remove` | yes | yes | yes | yes | gap (declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript) |
| `qvp_highlight_restyle` | yes | yes | yes | yes | gap (declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript) |
| `qvp_highlight_style_default` | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) |
| `qvp_highlight_words` | yes | yes | yes | yes | gap (declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript) |
| `qvp_hit_areas` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_hit_areas_view` | yes | yes | yes | yes | gap (other shape: JavaScript hit-tests in view dp with `hitTestView` and `hitTestExactView`. The page-unit `qvp_hit_areas` does not reach JavaScript either) |
| `qvp_hit_options_default` | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) |
| `qvp_hit_test` | yes | yes | yes | yes | yes |
| `qvp_hit_test_exact` | yes | yes | yes | yes | yes |
| `qvp_hit_test_exact_view` | yes | yes | yes | yes | yes |
| `qvp_hit_test_letter` | yes | yes | yes | yes | yes |
| `qvp_hit_test_letter_view` | yes | yes | yes | yes | yes |
| `qvp_hit_test_view` | yes | yes | yes | yes | yes |
| `qvp_kind_name` | yes | yes | yes | yes | yes |
| `qvp_last_error` | yes | yes | yes | yes | gap (other shape: a load that fails rejects its promise with the reason in the message) |
| `qvp_layout` | yes | yes | yes | yes | yes |
| `qvp_layout_current` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_layout_draw_list` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_layout_draw_revision` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it through the platform view while rendering; no drawing happens in JavaScript) |
| `qvp_layout_groups` | yes | yes | gap (other shape: `qvp_layout_draw_list` and `qvp_layout_placements` carry the same placements, and the draw list leaves out what the layout omits) | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_layout_ink_band` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it through the Kotlin `QvpPageView` while rendering; no drawing happens in JavaScript) |
| `qvp_layout_line_spacing_to_fill` | yes | yes | yes | yes | yes |
| `qvp_layout_omitted_paths` | yes | yes | gap (other shape: `qvp_layout_draw_list` and `qvp_layout_placements` carry the same placements, and the draw list leaves out what the layout omits) | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_layout_path_groups` | yes | yes | gap (other shape: `qvp_layout_draw_list` and `qvp_layout_placements` carry the same placements, and the draw list leaves out what the layout omits) | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_layout_placements` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_layout_printed_height` | yes | yes | yes | yes | yes |
| `qvp_layout_repeats` | yes | yes | gap (other shape: `qvp_layout_draw_list` and `qvp_layout_placements` carry the same placements, and the draw list leaves out what the layout omits) | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_layout_row_words` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_layout_spec_default` | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) |
| `qvp_layout_wasted_fraction` | yes | yes | yes | yes | yes |
| `qvp_layout_word_row` | yes | yes | yes | gap (native: `QvpPageView` calls it while rendering; the app sets the size through the zoom control) | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_letter_at_offset` | yes | yes | yes | yes | yes |
| `qvp_letter_count` | yes | yes | yes | yes | gap (list form: bound as `letters()`, which gives each letter of a word with its members and marks) |
| `qvp_letter_info` | yes | yes | yes | yes | gap (list form: bound as `letters()`, which gives each letter of a word with its members and marks) |
| `qvp_letter_members` | yes | yes | yes | yes | gap (list form: bound as `letters()`, which gives each letter of a word with its members and marks) |
| `qvp_line_bands` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_line_info` | yes | yes | yes | yes | gap (list form: bound as `lines()`) |
| `qvp_mark_category` | yes | yes | yes | yes | yes |
| `qvp_mark_from_name` | yes | yes | yes | yes | yes |
| `qvp_mark_name` | yes | yes | yes | yes | yes |
| `qvp_mask` | yes | yes | yes | yes | yes |
| `qvp_mask_all` | yes | yes | yes | yes | yes |
| `qvp_mask_back` | yes | yes | yes | yes | yes |
| `qvp_mask_boxes_view` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_mask_from` | yes | yes | yes | yes | yes |
| `qvp_mask_hidden` | yes | yes | yes | yes | yes |
| `qvp_mask_options` | yes | yes | yes | yes | yes |
| `qvp_mask_remove` | yes | yes | yes | yes | gap (declarative: the `mask` prop; a change or removal of the prop removes the old mask natively) |
| `qvp_mask_transition` | yes | yes | yes | yes | yes |
| `qvp_mask_word` | yes | yes | yes | yes | yes |
| `qvp_mask_words` | yes | yes | yes | yes | yes |
| `qvp_name` | yes | yes | yes | yes | yes |
| `qvp_name_count` | yes | yes | yes | yes | yes |
| `qvp_name_id` | yes | yes | yes | yes | yes |
| `qvp_ornament_count` | yes | yes | yes | yes | yes |
| `qvp_ornament_find` | yes | yes | yes | yes | yes |
| `qvp_ornament_info` | yes | yes | yes | yes | yes |
| `qvp_ornament_part` | yes | yes | yes | yes | yes |
| `qvp_ornament_style` | yes | yes | yes | yes | gap (native: the kit calls it for `styles()`, and `ornamentStyles` hands the answer to JavaScript) |
| `qvp_ornament_style_count` | yes | yes | yes | yes | gap (native: the kit calls it for `styles()`, and `ornamentStyles` hands the answer to JavaScript) |
| `qvp_ornaments_add` | yes | yes | yes | yes | yes |
| `qvp_ornaments_free` | yes | yes | yes | yes | yes |
| `qvp_ornaments_load` | yes | yes | yes | yes | yes |
| `qvp_page_free` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_page_grid` | yes | yes | yes | yes | gap (other shape: bound as `grid()`) |
| `qvp_page_info` | yes | yes | yes | yes | yes |
| `qvp_page_label` | yes | yes | yes | yes | yes |
| `qvp_page_label_with_atlas` | yes | yes | yes | yes | gap (native: the kit calls it for `pageLabel`, which takes the atlas as its third argument) |
| `qvp_page_line_spacing` | yes | yes | yes | yes | gap (other shape: `info().lineSpacing`) |
| `qvp_page_load` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript (`pageUri` prop)) |
| `qvp_passage_ayah_count` | yes | yes | yes | yes | gap (native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout`) |
| `qvp_passage_ayah_text` | yes | yes | yes | yes | gap (native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout`) |
| `qvp_passage_ayahs` | yes | yes | yes | yes | gap (native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout`) |
| `qvp_passage_draw_list` | yes | yes | yes | yes | gap (native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout`) |
| `qvp_passage_dress` | yes | yes | yes | yes | gap (native: `QvpRnPassageView` takes the `dress` prop, the page view's spec, and draws the medallions behind the ink) |
| `qvp_passage_dress_draw_list` | yes | yes | yes | yes | gap (native: `QvpRnPassageView` takes the `dress` prop, the page view's spec, and draws the medallions behind the ink) |
| `qvp_passage_dress_outline` | yes | yes | yes | yes | gap (native: `QvpRnPassageView` takes the `dress` prop, the page view's spec, and draws the medallions behind the ink) |
| `qvp_passage_free` | yes | yes | yes | yes | gap (native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout`) |
| `qvp_passage_layout` | yes | yes | yes | yes | gap (native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout`) |
| `qvp_passage_line_spacing` | yes | yes | yes | yes | gap (native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout`) |
| `qvp_passage_load` | yes | yes | yes | yes | gap (native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout`) |
| `qvp_passage_load_ayah_mark` | yes | yes | yes | yes | gap (native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout`) |
| `qvp_passage_load_basmalah` | yes | yes | yes | yes | gap (native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout`) |
| `qvp_passage_placements` | yes | yes | yes | yes | gap (native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout`) |
| `qvp_passage_rows` | yes | yes | yes | yes | gap (native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout`) |
| `qvp_passage_spec_default` | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) | gap (other shape: the wrapper's own option object starts at the defaults) |
| `qvp_passage_styled_draw_list` | yes | yes | yes | yes | gap (not applicable: `QvpRnPassageView` opens its own pages, with no letter layer and no rules, so the styled list is its draw list) |
| `qvp_passage_undress` | yes | yes | yes | yes | gap (native: `QvpRnPassageView` takes the `dress` prop, the page view's spec, and draws the medallions behind the ink) |
| `qvp_passage_words` | yes | yes | yes | yes | gap (native: `QvpRnPassageView` loads, lays out and draws the passage; JS sees the layout through `onPassageLayout`) |
| `qvp_path_letter` | yes | yes | yes | yes | yes |
| `qvp_path_sign` | yes | yes | yes | yes | yes |
| `qvp_recite_map` | yes | yes | yes | yes | yes |
| `qvp_reflow_max_zoom` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_reveal_goto` | yes | yes | yes | yes | yes |
| `qvp_reveal_position` | yes | yes | yes | yes | yes |
| `qvp_reveal_start` | yes | yes | yes | yes | yes |
| `qvp_reveal_step_count` | yes | yes | yes | yes | yes |
| `qvp_reveal_step_of` | yes | yes | yes | yes | yes |
| `qvp_reveal_stop` | yes | yes | yes | yes | yes |
| `qvp_rosettes` | yes | yes | yes | yes | yes |
| `qvp_sajdahs` | yes | yes | yes | yes | yes |
| `qvp_search` | yes | yes | yes | yes | yes |
| `qvp_select` | yes | yes | yes | yes | yes |
| `qvp_selection` | yes | yes | yes | yes | yes |
| `qvp_selection_band` | yes | yes | yes | yes | yes |
| `qvp_selection_text` | yes | yes | yes | yes | yes |
| `qvp_sideways_drag` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_style_add` | yes | yes | yes | yes | gap (declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript) |
| `qvp_style_add_letters` | yes | yes | yes | yes | gap (declarative: the `styles` prop takes a rule with `letters`) |
| `qvp_style_add_tajweed` | yes | yes | yes | yes | yes |
| `qvp_style_add_target` | yes | yes | yes | yes | gap (declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript) |
| `qvp_style_clear` | yes | yes | yes | yes | gap (declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript) |
| `qvp_style_clear_layer` | yes | yes | yes | yes | gap (declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript) |
| `qvp_style_default_color` | yes | yes | yes | yes | gap (declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript) |
| `qvp_style_handles` | yes | yes | yes | yes | yes |
| `qvp_style_hide` | yes | yes | yes | yes | gap (declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript) |
| `qvp_style_recolor` | yes | yes | yes | yes | gap (declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript) |
| `qvp_style_remove` | yes | yes | yes | yes | gap (declarative: the `styles`, `highlights`, `theme` and `defaultInk` props reconcile handles natively; no handle reaches JavaScript) |
| `qvp_styled_paths` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_surah_at` | yes | yes | yes | yes | gap (list form: bound as `surahs()`) |
| `qvp_surah_count` | yes | yes | yes | yes | gap (list form: bound as `surahs().length`) |
| `qvp_surah_headers` | yes | yes | yes | yes | yes |
| `qvp_surah_headers_view` | yes | yes | yes | yes | yes |
| `qvp_swipe_pages` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_tajweed_class` | yes | yes | yes | yes | gap (native: the kit calls it when a scheme loads, and `tajweedInfo` hands the answer to JavaScript) |
| `qvp_tajweed_class_at` | yes | yes | yes | yes | yes |
| `qvp_tajweed_class_color` | yes | yes | yes | yes | yes |
| `qvp_tajweed_class_count` | yes | yes | yes | yes | yes |
| `qvp_tajweed_free` | yes | yes | yes | yes | yes |
| `qvp_tajweed_header` | yes | yes | yes | yes | yes |
| `qvp_tajweed_info` | yes | yes | yes | yes | yes |
| `qvp_tajweed_legend` | yes | yes | yes | yes | gap (native: the kit calls it when a scheme loads, and `tajweedInfo` hands the answer to JavaScript) |
| `qvp_tajweed_legend_classes` | yes | yes | yes | yes | gap (native: the kit calls it when a scheme loads, and `tajweedInfo` hands the answer to JavaScript) |
| `qvp_tajweed_load` | yes | yes | yes | yes | yes |
| `qvp_tajweed_text` | yes | yes | yes | yes | gap (native: the kit calls it when a scheme loads, and `tajweedInfo` hands the answer to JavaScript) |
| `qvp_target_parse` | yes | yes | yes | yes | gap (other shape: JavaScript checks the target string itself (`checkTarget`) and the native side parses it) |
| `qvp_target_words` | yes | yes | yes | yes | yes |
| `qvp_text` | yes | yes | yes | yes | yes |
| `qvp_theme` | yes | yes | yes | yes | yes |
| `qvp_tick` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_undress` | yes | yes | yes | yes | yes |
| `qvp_unmask_all` | yes | yes | yes | yes | yes |
| `qvp_unmask_next` | yes | yes | yes | yes | yes |
| `qvp_unmask_word` | yes | yes | yes | yes | yes |
| `qvp_version` | yes | yes | yes | yes | yes |
| `qvp_view_anchor` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_view_clamp` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_view_pan` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_view_swipe` | yes | yes | yes | gap (native: `QvpPageView` calls it while rendering; the app sets the size through the zoom control) | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_view_to_layout` | yes | yes | yes | yes | yes |
| `qvp_view_zoom_about` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_word_bands` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_word_bands_view` | yes | yes | yes | yes | gap (other shape: JavaScript places its own overlay with `wordBoundsView`, a word's box in view dp. The page-unit `qvp_word_bands` does not reach JavaScript either) |
| `qvp_word_bounds_view` | yes | yes | yes | yes | yes |
| `qvp_word_info` | yes | yes | yes | yes | gap (list form: bound as `word(i)` and `words()`) |
| `qvp_word_label` | yes | yes | yes | yes | yes |
| `qvp_word_signs` | yes | yes | yes | yes | yes |
| `qvp_word_text_standard` | yes | yes | yes | yes | yes |
| `qvp_zoom_at_step` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_zoom_carried` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_zoom_is_zoomed` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_zoom_level_candidates` | yes | yes | gap (not applicable: the steps a page ships with are `qvp_zoom_steps`; these two are the search behind them, which the lab drives) | gap (not applicable: the steps a page ships with are `qvp_zoom_steps`; these two are the search behind them, which the lab drives) | gap (not applicable: the steps a page ships with are `qvp_zoom_steps`; these two are the search behind them, which the lab drives) |
| `qvp_zoom_levels` | yes | yes | gap (not applicable: the steps a page ships with are `qvp_zoom_steps`; these two are the search behind them, which the lab drives) | gap (not applicable: the steps a page ships with are `qvp_zoom_steps`; these two are the search behind them, which the lab drives) | gap (not applicable: the steps a page ships with are `qvp_zoom_steps`; these two are the search behind them, which the lab drives) |
| `qvp_zoom_mode` | yes | yes | yes | yes | yes |
| `qvp_zoom_pinch` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_zoom_spec` | yes | yes | yes | yes | gap (native: `QvpRnPageView` calls it while rendering; no drawing happens in JavaScript) |
| `qvp_zoom_steps` | yes | yes | yes | yes | yes |
| `qvp_zoom_to_step` | yes | yes | yes | yes | yes |
<!-- parity:end -->
