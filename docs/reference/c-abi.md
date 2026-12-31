# C ABI notes

Struct layouts, enums and every function signature are in `qvp.h`. Arrays are
returned through `(out, cap)` and the call returns the total count; strings through
`QvpStr {ptr, len}` valid until the next string-returning call on the same thread.
Use a page from one thread at a time. A call that takes a `const QvpPage*` can still update
the page's caches, such as the draw list, so two threads must not call into one page at
the same time. Different pages can be on different threads.
`qvp_alloc/qvp_dealloc` exist for hosts without `malloc` (wasm).

Each struct of options starts with `struct_size`. Zero the struct, set `struct_size` to its
`sizeof`, then set the fields that you use:

```c
QvpLayoutSpec spec = { .struct_size = sizeof spec, .viewport_w = 690, .viewport_h = 1100,
                       .line_spacing = 1, .reflow_fill = 255, .reflow_breaks = 255, .surah_header_frames = 1 };
```

The options are `QvpLayoutSpec`, `QvpHitOptions`, `QvpHighlightStyle`, `QvpTheme`,
`QvpDressSpec` and `QvpPassageSpec`. `qvp_zoom_spec` writes a `QvpLayoutSpec`, so set the
`struct_size` of its `out` before the call. The engine refuses a struct that is shorter than
its 1.0 size, and each function then does what its comment in `qvp.h` says. The wrappers set
the field for you.

## When a call panics

A panic is a bug in the engine. The native libraries catch it at the C boundary and do not
abort the app. The call then answers as it answers a failure, never as a success, and
`qvp_last_error` says `the engine panicked: …`. After `qvp_dress` or `qvp_undress`, the page is
left undressed, in the layout its spec gives. After `qvp_layout`, the page keeps the layout it
had. After `qvp_passage_dress`, the passage is undressed. Any other call that changes a page can
leave it part-way changed: free the page and load it again. The wasm build cannot catch a panic;
it traps, and the instance cannot be used again.

<!-- failure-values -->

| on failure | functions | |
|---|---|---|
| `0` | `qvp_atlas_page_range`, `qvp_atlas_page_count`, `qvp_atlas_surah_count`, `qvp_atlas_surah`, `qvp_atlas_surah_at`, `qvp_atlas_division`, `qvp_atlas_pages_of_juz`, `qvp_atlas_search_surahs`, `qvp_crop_bounds`, `qvp_crop_svg`, `qvp_hit_options_default`, `qvp_layout_spec_default`, `qvp_highlight_style_default`, `qvp_passage_spec_default`, `qvp_dress_spec_default`, `qvp_ornaments_add`, `qvp_ornament_count`, `qvp_ornament_info`, `qvp_ornament_part`, `qvp_dress`, `qvp_dress_info`, `qvp_dress_outline`, `qvp_dress_labels`, `qvp_dress_spec_style`, `qvp_ornament_style_count`, `qvp_ornament_style`, `qvp_highlight_add`, `qvp_highlight_move`, `qvp_highlight_restyle`, `qvp_highlight_remove`, `qvp_highlight_handles`, `qvp_highlight_words`, `qvp_highlight_boxes_view`, `qvp_word_bands`, `qvp_word_bands_view`, `qvp_selection_band`, `qvp_selection`, `qvp_unmask_next`, `qvp_mask_back`, `qvp_unmask_word`, `qvp_mask_word`, `qvp_mask_hidden`, `qvp_mask_words`, `qvp_mask_boxes_view`, `qvp_reveal_start`, `qvp_reveal_goto`, `qvp_reveal_step_count`, `qvp_hit_test_exact`, `qvp_hit_test_exact_view`, `qvp_hit_test`, `qvp_hit_test_view`, `qvp_hit_test_letter`, `qvp_hit_test_letter_view`, `qvp_line_bands`, `qvp_hit_areas`, `qvp_hit_areas_view`, `qvp_layout_current`, `qvp_layout_groups`, `qvp_layout_repeats`, `qvp_layout_path_groups`, `qvp_layout_omitted_paths`, `qvp_layout_draw_list`, `qvp_layout_draw_revision`, `qvp_layout_placements`, `qvp_layout_row_words`, `qvp_reflow_max_zoom`, `qvp_zoom_levels`, `qvp_zoom_steps`, `qvp_zoom_level_candidates`, `qvp_layout_line_spacing_to_fill`, `qvp_layout_wasted_fraction`, `qvp_layout_printed_height`, `qvp_word_bounds_view`, `qvp_decoration_placement`, `qvp_has_letters`, `qvp_letter_count`, `qvp_letter_info`, `qvp_letter_members`, `qvp_path_letter`, `qvp_letter_at_offset`, `qvp_find_letters`, `qvp_color_parse`, `qvp_target_parse`, `qvp_mark_from_name`, `qvp_name_count`, `qvp_mark_category`, `qvp_format_version`, `qvp_word_info`, `qvp_word_text_standard`, `qvp_word_signs`, `qvp_path_sign`, `qvp_ayah_info`, `qvp_line_info`, `qvp_decoration_info`, `qvp_target_words`, `qvp_page_line_spacing`, `qvp_surah_count`, `qvp_surah_at`, `qvp_divisions`, `qvp_surah_headers`, `qvp_surah_headers_view`, `qvp_ayah_marks`, `qvp_ayah_marks_view`, `qvp_rosettes`, `qvp_sajdahs`, `qvp_ayah_keys`, `qvp_ayah_word_count`, `qvp_page_label`, `qvp_page_label_with_atlas`, `qvp_passage_ayah_count`, `qvp_passage_line_spacing`, `qvp_passage_layout`, `qvp_passage_rows`, `qvp_passage_words`, `qvp_passage_ayahs`, `qvp_passage_draw_list`, `qvp_passage_styled_draw_list`, `qvp_passage_placements`, `qvp_passage_dress`, `qvp_passage_dress_outline`, `qvp_style_add`, `qvp_style_add_target`, `qvp_style_add_letters`, `qvp_style_remove`, `qvp_style_recolor`, `qvp_style_hide`, `qvp_theme`, `qvp_style_handles`, `qvp_tick`, `qvp_styled_paths`, `qvp_color_of`, `qvp_tajweed_class_count`, `qvp_tajweed_class_color`, `qvp_style_add_tajweed`, `qvp_tajweed_info`, `qvp_tajweed_class`, `qvp_tajweed_legend`, `qvp_tajweed_legend_classes`, `qvp_tajweed_text`, `qvp_search`, `qvp_view_swipe`, `qvp_swipe_pages`, `qvp_zoom_at_step`, `qvp_zoom_is_zoomed`, `qvp_sideways_drag` | also "no", "none", "not found" or a count of nothing |
| `-1` | `qvp_atlas_page_of`, `qvp_atlas_division_of`, `qvp_ornament_find`, `qvp_reveal_step_of`, `qvp_attach_letters`, `qvp_find_word`, `qvp_recite_map` | also "not found"; for `qvp_attach_letters`, "not attached" (0 is success) |
| `-2` | `qvp_reveal_position` | also "no reveal running" |
| `255` | `qvp_name_id` | "not in the table" |
| `QVP_NONE` | `qvp_layout_word_row`, `qvp_tajweed_class_at` | "none" |
| `NULL` | `qvp_atlas_load`, `qvp_ornaments_load`, `qvp_alloc`, `qvp_engine_name`, `qvp_page_load`, `qvp_passage_load`, `qvp_passage_load_basmalah`, `qvp_passage_load_ayah_mark`, `qvp_colors`, `qvp_tajweed_load` | no handle or no array |
| `zeros` | `qvp_layout` | a layout of zeros in `out`, as for a refused spec |
| `nothing` | `qvp_last_error`, `qvp_atlas_free`, `qvp_atlas_json`, `qvp_ornaments_free`, `qvp_undress`, `qvp_dress_draw_list`, `qvp_highlight_clear`, `qvp_select`, `qvp_selection_text`, `qvp_mask`, `qvp_mask_from`, `qvp_mask_options`, `qvp_mask_transition`, `qvp_unmask_all`, `qvp_mask_all`, `qvp_mask_remove`, `qvp_reveal_stop`, `qvp_layout_ink_band`, `qvp_dealloc`, `qvp_mark_name`, `qvp_family_name`, `qvp_kind_name`, `qvp_category_name`, `qvp_name`, `qvp_version`, `qvp_page_free`, `qvp_page_info`, `qvp_geometry`, `qvp_page_grid`, `qvp_word_label`, `qvp_ayah_label`, `qvp_passage_free`, `qvp_passage_ayah_text`, `qvp_passage_undress`, `qvp_passage_dress_draw_list`, `qvp_style_clear`, `qvp_style_clear_layer`, `qvp_style_default_color`, `qvp_tajweed_free`, `qvp_tajweed_header`, `qvp_text`, `qvp_arabic`, `qvp_citation`, `qvp_view_zoom_about`, `qvp_view_pan`, `qvp_view_clamp`, `qvp_view_anchor`, `qvp_view_to_layout`, `qvp_zoom_mode`, `qvp_zoom_pinch`, `qvp_zoom_to_step`, `qvp_zoom_carried`, `qvp_zoom_spec` | no return value; it writes nothing to `out` |
