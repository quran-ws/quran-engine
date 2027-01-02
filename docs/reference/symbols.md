# Every symbol

One row per C function, in the order of `qvp.h`, with its spelling in the reference wrapper
(`web/qvp.js`; the other wrappers use the same names in their own casing) and what it does.
[API parity](../internals/api-parity.md) says which wrapper binds which. `scripts/check-parity.py` fails when a
function in the header has no row here, or a row names a function the header lacks.

| section | C | reference wrapper | what it does |
|---|---|---|---|
| memory | `qvp_alloc` | engine internal | Allocate `len` bytes inside the engine's memory, for hosts without their own allocator (wasm). |
| memory | `qvp_dealloc` | engine internal | Free bytes from `qvp_alloc`. |
| memory | `qvp_hit_options_default` | the defaults of `page.hitTest(x, y, options)` | Fill a C hit options with the engine's defaults, as far as its `struct_size` goes; 0 for a struct too small. A wrapper's own option object has these defaults already. |
| memory | `qvp_layout_spec_default` | the defaults of `page.layout(spec)` | Fill a C layout spec with the engine's defaults, as far as its `struct_size` goes; 0 for a struct too small. A wrapper's own option object has these defaults already. |
| memory | `qvp_highlight_style_default` | the defaults of `page.highlight(target, style)` | Fill a C highlight style with the engine's defaults, as far as its `struct_size` goes; 0 for a struct too small. A wrapper's own option object has these defaults already. |
| memory | `qvp_passage_spec_default` | the defaults of `passage.layout(spec)` | Fill a C passage spec with the engine's defaults, as far as its `struct_size` goes; 0 for a struct too small. A wrapper's own option object has these defaults already. |
| memory | `qvp_dress_spec_default` | the defaults of `page.dress(set, spec)` | Fill a C dress spec with the engine's defaults, as far as its `struct_size` goes; 0 for a struct too small. A wrapper's own option object has these defaults already. |
| memory | `qvp_last_error` | `engine.lastError()` | Why the last load on this thread failed, in English; empty when it did not. The wrappers put it in the load's error. |
| page | `qvp_page_load` | `engine.loadPage(bytes)` | Decode a page file into a page handle; null on a malformed file; the bytes are copied. |
| page | `qvp_page_free` | `page.free()` | Free the page handle. |
| page | `qvp_page_info` | `page.width`, `.height`, `.page`, `.nLines`, `.nAyahs`, `.nWords`, `.nPaths`, `.nDecorations` | Return the page's dimensions and element counts. `n_paths` counts a letter layer's pieces. |
| page | `qvp_page_label` | `page.pageLabel(language)` | What a page view says of itself to a screen reader, in English or Arabic. |
| page | `qvp_page_label_with_atlas` | `page.pageLabel(language, atlas)` | The page label, then the surahs and the juz of the running head, the surahs named by the atlas. |
| page | `qvp_geometry` | `page.paths`, `page.buildPaths()` | Return the outline streams and the per-path table a renderer draws from; they live as long as the page, or until `qvp_attach_letters` returns 0. With a letter layer the table holds its pieces after the page's own paths. Ink outside the page's box gets no outline, so a host draws the page and not what the artwork left beyond it. |
| page | `qvp_word_info` | `page.words[i]` | Return one word: key, line, ayah fragment, bounds, text and its path range. |
| page | `qvp_word_text_standard` | `page.wordTextStandard(i)` | Return a word in standard Unicode, without signs. |
| page | `qvp_word_signs` | `page.wordSigns(i)` | Return the signs written beside a word, in printed order. |
| page | `qvp_path_sign` | `page.pathSign(path)` | Return the word and the sign that a path draws, or none. |
| page | `qvp_ayah_info` | `page.ayahs[i]` | Return one ayah fragment: key, fragment index and count, flags, word range, ayah-mark decoration, bounds. |
| page | `qvp_line_info` | `page.lines[i]` | Return one printed line: number, header flag, word range, bounds, band and centre. |
| page | `qvp_decoration_info` | `page.decorations[i]` | Return one decoration: its `QVP_DECORATION_*` value, key, line, bounds, text and its path range. |
| page | `qvp_find_word` | `page.findWord(surah, ayah, word)` | Return the page index of a word by its key, or −1 when the word is not on this page. |
| page | `qvp_target_words` | `page.targetWords(target)` | Expand a target (page, word, ayah, range, line, surah) into word indices in reading order. |
| page | `qvp_page_line_spacing` | `page.lineSpacing` | Return the printed line spacing of this page, in page units. |
| page | `qvp_page_grid` | `page.grid` | Return the grid the page is laid out inside: the mushaf's line count and the printed line spacing. |
| metadata | `qvp_surah_count` | `page.surahs().length` | Return how many surahs have text on this page. |
| metadata | `qvp_surah_at` | `page.surahs()[i]` | Return the i-th surah on the page: number, ayah count, banner and basmalah flags, place, names. |
| metadata | `qvp_divisions` | `page.divisions()` | Return the juz, hizb, nisf and rubu_al_hizb divisions that start on this page. |
| metadata | `qvp_surah_headers` | `page.surahHeaders()` | Return the box each surah frame on the page fills and the title ink inside it, in page units. |
| metadata | `qvp_surah_headers_view` | `page.surahHeadersView()` | The same in viewport pixels through the current layout. |
| metadata | `qvp_ayah_marks` | `page.ayahMarks()` | Return the ayah-mark medallions on the page with their centres and radii. |
| metadata | `qvp_ayah_marks_view` | `page.ayahMarksView()` | The same for the ayah-mark medallions, in viewport pixels through the current layout. |
| metadata | `qvp_rosettes` | `page.rosettes()` | Return the drawn hizb rosettes with the division numbers they mark. |
| metadata | `qvp_sajdahs` | `page.sajdahs()` | Return the sajdah signs on the page. |
| metadata | `qvp_ayah_keys` | `page.ayahKeys()` | Return the ayah keys on the page in reading order, packed as surah in the high 16 bits and ayah in the low 16. |
| metadata | `qvp_ayah_word_count` | `page.ayahWordCount(surah, ayah)` | Return how many of an ayah's words are on this page and whether the ayah is complete here. |
| metadata | `qvp_recite_map` | `page.reciteMap(surah, ayah, nSegments)` | Map an ayah's words onto `nSegments` recitation timings, or −1 when the counts disagree. |
| metadata | `qvp_word_label` | `page.wordLabel(i)` | Return an accessibility label for a word. |
| metadata | `qvp_ayah_label` | `page.ayahLabel(i)` | Return an accessibility label for an ayah fragment. |
| text and search | `qvp_text` | `page.text(target, {standard, signs, wordSep, lineSep})` | Return the text of a target (the page by default), with or without signs, with the given separators. |
| text and search | `qvp_search` | `page.search(query, …)` | Search the page's words with Arabic normalisation; returns matches with their word index. |
| text and search | `qvp_arabic` | `engine.strip()`, `.fold()`, `.normalize()`, `.looseKey()` | Apply one of the Arabic text transforms of the search fold to a string. |
| text and search | `qvp_citation` | `page.citation(words)` | Return a citation such as `2:255-257, 3:1` for a word list. |
| letters | `qvp_attach_letters` | `page.attachLetters(bytes)` | Attach the letter layer of the page, and add its pieces to the path table. Returns −1, and changes nothing, for one of these: a bad file, damaged bytes, a layer of another page, a layer built for other page bytes, a file over 1 MiB, a page whose words share paths. A second attach replaces the first; there is no detach. |
| letters | `qvp_has_letters` | `page.hasLetters()` | Return whether a letter layer is attached. |
| letters | `qvp_letter_count` | `page.letterCount(word)` | Return how many letters a word has. 0 with no layer. |
| letters | `qvp_letter_info` | `page.letter(word, i)` | Return one letter: its offset, character, member and mark counts, the other offset its body draws, and its box. |
| letters | `qvp_letter_members` | `page.letterMembers(word, i)`, `page.letters(word)[i].members` | Return the paths of one letter: the bodies first, then the marks in text order. |
| letters | `qvp_path_letter` | `page.pathLetter(path)` | Return the letter, the offset and the sign that a path draws. A word-level mark has no letter. |
| letters | `qvp_letter_at_offset` | `page.letterAtOffset(word, at)` | Return the letter that draws the character at an offset, or holds a mark at it. |
| letters | `qvp_find_letters` | `page.findLetters(query)` | Return the letters of a scope with a given character, mark, or both, as word and letter pairs. |
| hit testing | `qvp_hit_test` | `page.hitTest(x, y, options)` | Gap-aware: resolve a point to the nearest word by line band and gap bias, with the distance and whether the hit was exact. |
| hit testing | `qvp_hit_test_view` | `page.hitTestView(viewX, viewY, options)` | The same for viewport pixels. |
| hit testing | `qvp_hit_test_exact` | `page.hitTestExact(x, y)` | Return the word, path or decoration whose exact outline contains a point in page units. |
| hit testing | `qvp_hit_test_exact_view` | `page.hitTestExactView(viewX, viewY)` | The same for a point in viewport pixels through the current layout. |
| hit testing | `qvp_hit_test_letter` | `page.hitTestLetter(x, y, options)` | Return the letter, or the mark, under a point in page units. It prefers ink: on ink, an exact hit in the ink's word; in a letter's counter, that letter; elsewhere, the nearest letter of the word that `qvp_hit_test` finds. |
| hit testing | `qvp_hit_test_letter_view` | `page.hitTestLetterView(viewX, viewY, options)` | The same for a point in viewport pixels through the current layout. |
| hit testing | `qvp_line_bands` | `page.lineBands()` | Return every line's vertical band in page units. |
| hit testing | `qvp_hit_areas` | `page.hitAreas(gapBias)` | Return the gap-aware rectangle of every word, a partition of each line with no dead zone. |
| hit testing | `qvp_hit_areas_view` | `page.hitAreasView(gapBias)` | The same for the gap-aware word rectangles, in viewport pixels; a reflowed page gives its rows. |
| layout | `qvp_view_zoom_about` | `engine.viewZoomAbout(view, focalX, focalY, factor, {min, max})` | Zoom a view about a point of the viewport, such as the point between two fingers; clamps the scale. |
| layout | `qvp_view_pan` | `engine.viewPan(view, dx, dy)` | Move a view by a drag, in viewport pixels. |
| layout | `qvp_view_clamp` | `engine.viewClamp(view, contentW, contentH, viewportW, viewportH)` | Hold the content against the viewport: centre what does not fill it, cover what does. |
| layout | `qvp_view_anchor` | `page.viewAnchor(view, word, nx, ny, toX, toY, viewportW, viewportH)` | Return the view that keeps one point of a word at a place on screen across a new layout. |
| layout | `qvp_view_to_layout` | `page.viewToLayout(view, vx, vy)` | Map a viewport point to layout pixels through a view. |
| layout | `qvp_view_swipe` | `engine.viewSwipe(dx, dy, vx, vy)` | Return +1 or −1 when a released drag is a page swipe, 0 when it is not. |
| layout | `qvp_swipe_pages` | `engine.swipePages(dx, dy, vx, vy)` | Return how many pages a released drag turns, in reading order; a mushaf runs right to left. |
| layout | `qvp_zoom_mode` | `page.zoomMode(spec, zoom, mode)` | Switch the zoom control to another policy (stepped, continuous or magnify), keeping the size the reader is at. |
| layout | `qvp_zoom_pinch` | `page.zoomPinch(spec, zoom, view, factor, x, y)` | Apply a pinch: pick the zoom, lay the page out again and hold the word under the fingers. |
| layout | `qvp_zoom_to_step` | `page.zoomToStep(spec, zoom, step, view)` | Zoom to a named step; step 0 is the printed page. |
| layout | `qvp_zoom_spec` | `page.zoomSpec(spec, zoom)` | Return the layout spec that a zoom control asks for. |
| layout | `qvp_zoom_carried` | `page.zoomCarried(spec, zoom)` | Return the same zoom control on this page, which is what a page turn keeps. |
| layout | `qvp_zoom_at_step` | `page.zoomAtStep(spec, step)` | Return the reflow zoom that a step means; 0 is the printed page. |
| layout | `qvp_zoom_is_zoomed` | `engine.zoomIsZoomed(zoom, view, fitScale)` | Return whether the reader has zoomed in, by either road: a magnified view or a reflow above the printed size. |
| layout | `qvp_sideways_drag` | `page.sidewaysDrag(zoom, view, fitScale)` | Return what a sideways drag means: pan or turn the page. |
| layout | `qvp_layout` | `page.layout(spec)` | Lay the page out for a viewport: scale, per-line shifts, slots, content size and the fit transform. |
| layout | `qvp_layout_current` | `page.layoutCurrent()` | Return the layout the page already has without computing one; 0 when it has none. |
| layout | `qvp_layout_groups` | `layout.groups` | Return where each group of paths is placed, as dx, dy, kx, ky per group. |
| layout | `qvp_layout_repeats` | `layout.repeats` | Return the paths drawn again elsewhere, such as a sajdah line over two rows, with their placements. |
| layout | `qvp_layout_path_groups` | `layout.pathGroup` | Return the group of every path; empty unless the page is reflowed. |
| layout | `qvp_layout_omitted_paths` | `layout.omitted` | Return the paths this layout does not draw: sheet furniture, and a native surah frame when reflowed. |
| layout | `qvp_layout_draw_list` | `page.layoutDrawList(bandTop, bandBottom)` | Return every path that the layout draws inside a band, with its placement, in drawing order. A cut path whose letters differ in colour is listed as its pieces. |
| layout | `qvp_layout_draw_revision` | `page.layoutDrawRevision()` | Return a number that counts up when the draw list can change with the same layout and band. Key a cached draw list on it. |
| layout | `qvp_layout_ink_band` | `page.layoutInkBand(view, viewportW, viewportH, {maxHeight, maxPixels})` | Return the band of the layout to keep drawn for a view: the whole page when it fits, otherwise two screens around the reader, with a top that moves in steps. |
| layout | `qvp_layout_placements` | `page.layoutPlacements()` | Return what a draw list's placement indexes: the groups, then the repeats. |
| layout | `qvp_decoration_placement` | `page.decorationPlacement(i)` | Where the current layout put a decoration, on a printed page and on a reflowed one. |
| layout | `qvp_layout_row_words` | `page.rowWords(row)` | Return the words of a reflowed row, in reading order. |
| layout | `qvp_layout_word_row` | `page.wordRow(word)` | Return the row a word landed on, or null when it is on none. |
| layout | `qvp_reflow_max_zoom` | `page.reflowMaxZoom(spec)` | Return the largest reflow zoom whose rows still hold every word. |
| layout | `qvp_zoom_levels` | `page.zoomLevels(spec, nominals, band)` | Return the zoom that each step of a zoom control lands on. |
| layout | `qvp_zoom_steps` | `page.zoomSteps(spec)` | Return the zoom steps that this page ships with. |
| layout | `qvp_zoom_level_candidates` | `page.zoomLevelCandidates(spec, nominal, band, floor)` | Return every zoom that the search weighs for one step, with its cost. |
| layout | `qvp_layout_line_spacing_to_fill` | `page.layoutLineSpacingToFill(spec, max)` | Return the `lineSpacing` multiplier that fills the padded viewport of a spec when fitted to width. |
| layout | `qvp_layout_wasted_fraction` | `page.layoutWastedFraction(spec)` | Return the share of the padded viewport of a spec left empty when the page is fitted to width. |
| layout | `qvp_layout_printed_height` | `page.layoutPrintedHeight(spec)` | Return the page's height laid out for a spec at the printed pitch, in viewport px: `contentH` before fill-height adds any leading. |
| layout | `qvp_word_bounds_view` | `page.wordBoundsView(i)` | Return a word's bounds in viewport pixels through the current layout. |
| styles | `qvp_style_add` | `page.style(selector, colour, transitionMs, layer)` | Add a colour rule for a selector on a layer; returns a handle, 0 for a bad selector. |
| styles | `qvp_style_add_letters` | `page.styleLetters(query, colour, {transitionMs, layer})` | Add one colour rule for the letters that a query finds. Returns a handle, or 0 for a bad query. |
| styles | `qvp_style_add_target` | `page.styleTarget(target, colour, transitionMs, layer)` | Add a colour rule for a target's words. |
| styles | `qvp_style_remove` | `page.removeStyle(handle)` | Remove a rule by handle; returns how many rules were removed. |
| styles | `qvp_style_recolor` | `page.recolorStyle(handle, colour, ms)` | Change a rule's colour in place, with a transition. |
| styles | `qvp_style_clear` | `page.clearStyles()` | Remove every rule. |
| styles | `qvp_style_clear_layer` | `page.clearLayer(layer)` | Remove every rule on one layer. |
| styles | `qvp_style_default_color` | `page.setDefaultColor(colour)` | Set the ink colour a path has when no rule applies. |
| styles | `qvp_style_hide` | `page.hide(selector)` | Add an alpha-0 rule on the top layer; returns its handle. |
| styles | `qvp_theme` | `page.theme(theme)` | Apply a theme (ink, mark families, headers) as one rule set with one handle. |
| styles | `qvp_style_handles` | `page.styleHandles()` | Return the handles of every live rule. |
| clock and colours | `qvp_tick` | `page.tick(nowMs)` | Advance transitions to a time; returns 1 while anything is still animating. |
| clock and colours | `qvp_colors` | `page.colors()` | Return the current colour of every path, mid-transition included, a letter layer's pieces too; valid until `qvp_attach_letters` returns 0. |
| clock and colours | `qvp_styled_paths` | `page.styledPaths()` | Return the (path, colour) pairs whose colour differs from the default ink, leaving out what the draw list does not hold now: a cut path drawn as its pieces, and a piece whose path draws whole. |
| clock and colours | `qvp_color_of` | `page.colorOf(path)` | Return one path's current colour. |
| highlights | `qvp_highlight_add` | `page.highlight(target, style)` | Add a highlight (ink, band or both) for a target; returns a handle. |
| highlights | `qvp_highlight_move` | `page.moveHighlight(handle, target)` | Move a highlight to another target: the band slides, the ink cross-fades. |
| highlights | `qvp_highlight_restyle` | `page.restyleHighlight(handle, style)` | Change a highlight's style in place. |
| highlights | `qvp_highlight_remove` | `page.removeHighlight(handle)` | Fade a highlight out and remove it. |
| highlights | `qvp_highlight_clear` | `page.clearHighlights()` | Remove every highlight. |
| highlights | `qvp_highlight_handles` | `page.highlightHandles()` | Return the handles of every live highlight. |
| highlights | `qvp_highlight_words` | `page.highlightWords(handle)` | Return the words a highlight covers. |
| highlights | `qvp_highlight_boxes_view` | `page.highlightBoxesView()` | Return every highlight's band rectangles in viewport pixels; draw each id as one nonzero path behind the ink. |
| highlights | `qvp_word_bands` | `page.wordBands(words, options)` | Return band rectangles for an arbitrary word list, in page units. |
| highlights | `qvp_word_bands_view` | `page.wordBandsView(words, options)` | The same band rectangles, in viewport pixels through the current layout. |
| selection | `qvp_select` | `page.select(anchor, focus)` | Select the whole words between two word indices; `QVP_NONE` clears. |
| selection | `qvp_selection_band` | `page.selectionBand(style)` | Set the band that follows the selection: the engine draws it, moves it and takes it away. Null takes it off. |
| selection | `qvp_selection` | `page.selection()` | Return the selected word indices. |
| selection | `qvp_selection_text` | `page.selectionText({standard, signs, citation})` | Return the selected text, with its citation when asked. |
| memorisation | `qvp_mask` | `page.mask(target, mode)` | Mask a target's words: hide, block or blur. |
| memorisation | `qvp_mask_from` | `page.maskFrom(word, mode)` | Mask every word from a word index to the end of the page. |
| memorisation | `qvp_mask_options` | `page.maskOptions(options)` | Set the block colour, padding, radius and direction of the mask. |
| memorisation | `qvp_mask_transition` | `page.maskTransition(transitionMs)` | Set the fade time of a hide in milliseconds; 0 is instant, and removing the mask resets it. |
| memorisation | `qvp_unmask_next` | `page.unmaskNext(n)` | Unhide the next `n` hidden words, in mask order (from the end when the mask is reversed); returns how many it unhid. |
| memorisation | `qvp_mask_back` | `page.maskBack(n)` | Hide again the last `n` shown words of the mask, walking back from its end (from its start when reversed); returns how many it hid. The position in the mask decides, not the order the words were shown in. |
| memorisation | `qvp_unmask_word` | `page.unmaskWord(i)` | Unhide one word. |
| memorisation | `qvp_mask_word` | `page.maskWord(i)` | Hide one word again. |
| memorisation | `qvp_unmask_all` | `page.unmaskAll()` | Unhide every masked word. |
| memorisation | `qvp_mask_all` | `page.maskAll()` | Hide every word in the mask again. |
| memorisation | `qvp_mask_remove` | `page.removeMask()` | Remove the mask. |
| memorisation | `qvp_mask_hidden` | `page.maskHidden()` | Return the words currently hidden. |
| memorisation | `qvp_mask_words` | `page.maskWords()` | Return the words in the mask's scope. |
| memorisation | `qvp_mask_boxes_view` | `page.maskBoxesView()` | Return the block or blur rectangles in viewport pixels for the host to draw. |
| memorisation | `qvp_reveal_start` | `page.revealStart(options)` | Grey the page and light a moving window of steps; returns the step count. |
| memorisation | `qvp_reveal_goto` | `page.revealGoto(at)` | Light the window ending at a step; −1 when nothing is lit yet. |
| memorisation | `qvp_reveal_position` | `page.revealPosition()` | Return the current step, −2 when no reveal is running. |
| memorisation | `qvp_reveal_step_count` | `page.revealStepCount()` | Return the number of steps in the running reveal. |
| memorisation | `qvp_reveal_step_of` | `page.revealStepOf(i)` | Return the step that lights a word. |
| memorisation | `qvp_reveal_stop` | `page.revealStop()` | End the reveal and restore the page. |
| crop | `qvp_crop_bounds` | `page.cropBounds(target, options)` | Return the crop rectangle of a target with padding, and whether the ayah mark is inside it. |
| crop | `qvp_crop_svg` | `page.cropSvg(target, options)` | Return a standalone SVG of a target with the current colours applied. |
| dress | `qvp_ornaments_load` | `engine.loadOrnaments(bytes)` | Decode an ornament set; null on a malformed file; the bytes are copied. |
| dress | `qvp_ornaments_add` | `set.add(bytes)` | Add the ornaments of another file, such as one kind of a mushaf or a style's decorated opening frame, to a set, at any time. What the set has already is left as it is. 0 for a file it refuses. |
| dress | `qvp_ornaments_free` | `set.free()` | Free the ornament set. |
| dress | `qvp_ornament_count` | `set.count` | Return how many ornaments the set holds. |
| dress | `qvp_ornament_info` | `set.list[i]` | Return one ornament: kind, lineage, style, riwayah, licence, part count, and whether it holds labels inside itself. |
| dress | `qvp_ornament_find` | `set.find(kind, style)` | Return the ornament of one kind in one style, or null. The C call returns its index, or −1. |
| dress | `qvp_ornament_style_count` | `set.styles()` | Return how many styles a set has. |
| dress | `qvp_ornament_style` | `set.styles()` | Return one style: the ornaments drawn to go together, by index. |
| dress | `qvp_dress_spec_style` | `page.dress(set, {style})` | Name one style's medallion, band, border and margin frame in a C dress spec. A wrapper's dress spec takes the style's name itself. |
| dress | `qvp_ornament_part` | `set.list[i].parts[k]` | Return one printed colour of an ornament: colour, stroke flag and name. |
| dress | `qvp_dress` | `page.dress(set, spec)` | Put the chosen ornaments and labels on the page, and lay it out again with them. Returns 0 for a spec it refuses. |
| dress | `qvp_undress` | `page.undress()` | Take the ornaments and the labels off, and lay the page out again. The printed rings and bands come back. |
| dress | `qvp_dress_info` | `page.dressInfo()` | Return the readout: the chosen ornaments and lettering, the counts, the revision and the page box with the border and the labels. |
| dress | `qvp_dress_draw_list` | `page.dressDrawList()` | Return the ornament display list in drawing order: an outline number, a colour or a gradient, a transform and a layout placement for each draw. |
| dress | `qvp_dress_outline` | `page.dressDrawList()[i].path` | Return the path of an outline by its number. |
| dress | `qvp_dress_labels` | `page.dressLabels()` | Return the labels of the page from the top down, in viewport px: what each one says, its place, its side, its ink box and its baseline. |
| tajweed | `qvp_tajweed_load` | `engine.loadTajweed(bytes)` | Decode a tajweed scheme (`draws/<scheme>.qtd`); null on a malformed file; the bytes are copied. |
| tajweed | `qvp_tajweed_free` | `tajweed.free()` | Free the scheme. |
| tajweed | `qvp_tajweed_header` | `tajweed.header` | Return the header JSON: the scheme, the text its offsets count in, and the classes with their labels and colours. |
| tajweed | `qvp_tajweed_class_count` | `tajweed.classCount` | Return how many classes the scheme has. |
| tajweed | `qvp_tajweed_class_color` | `tajweed.classColor(i)` | Return the colour of a class, or 0 for a class the scheme lacks. |
| tajweed | `qvp_tajweed_info` | `tajweed.scheme`, `.riwayah`, `.legend` | Return the scheme id, the riwayah, and the numbers of classes and legend entries. |
| tajweed | `qvp_tajweed_class` | `tajweed.classes` | Return one class: its id, colour and priority. |
| tajweed | `qvp_tajweed_legend` | `tajweed.legend` | Return one legend entry: its colour and how many classes it covers. |
| tajweed | `qvp_tajweed_legend_classes` | `tajweed.legend[i].classes` | Return the classes a legend entry covers. |
| tajweed | `qvp_tajweed_text` | `tajweed.name`, `.shortName`, `.label` | Return the names and labels of a scheme by language. |
| tajweed | `qvp_tajweed_class_at` | `page.tajweedClassAt(tajweed, w, at)` | Return the class that colours one character of the `text` of a word, or none. |
| tajweed | `qvp_style_add_tajweed` | `page.styleTajweed(tajweed, {classIndex, color, transitionMs, layer})` | Colour the page as the scheme does, under one handle: every class or one, in the scheme's colours or one colour. Returns 0 for a class the scheme lacks. |
| atlas | `qvp_atlas_load` | `engine.loadAtlas(bytes)` | Decode the atlas file; null on a malformed file. |
| atlas | `qvp_atlas_free` | `atlas.free()` | Free the atlas. |
| atlas | `qvp_atlas_page_of` | `atlas.pageOf(surah, ayah)` | Return the page an ayah is on. |
| atlas | `qvp_atlas_page_range` | `atlas.pageRange(page)` | Return the first and last ayah keys of a page. |
| atlas | `qvp_atlas_page_count` | `atlas.pageCount()` | Return how many pages the atlas covers. |
| atlas | `qvp_atlas_surah_count` | `atlas.surahs()` | Return how many surahs the atlas covers. |
| atlas | `qvp_atlas_surah` | `atlas.surah(n)` | Return a surah by number: first page, ayah count, place, names. |
| atlas | `qvp_atlas_surah_at` | `atlas.surahs()[i]` | Return the i-th surah record. |
| atlas | `qvp_atlas_division` | `atlas.juz(n)`, `.hizb(n)`, `.nisf(n)`, `.rubuAlHizb(n)` | Return where a division starts: surah, ayah, page. |
| atlas | `qvp_atlas_division_of` | `atlas.juzOf(surah, ayah)`, `.divisionOf(division, surah, ayah)` | Return the number of the division that contains an ayah. |
| atlas | `qvp_atlas_pages_of_juz` | `atlas.pagesOfJuz(n)` | Return the first and last page of a juz. |
| atlas | `qvp_atlas_search_surahs` | `atlas.searchSurahs(text)` | Search the surah names in Arabic, Latin or English, or by number. |
| atlas | `qvp_atlas_json` | `atlas.json()` | Return the atlas as JSON. |
| passage | `qvp_passage_load` | `engine.loadPassage(pages, surah, from, to)` | Load a range of complete ayahs from the pages that print them; null when an ayah is missing or incomplete. |
| passage | `qvp_passage_load_basmalah` | `engine.loadBasmalah(pages, surah)` | Load the basmalah printed above a surah, from whichever of the pages prints it; null for surahs 1 and 9, and when no page prints it. |
| passage | `qvp_passage_load_ayah_mark` | `engine.loadAyahMark(pages, surah, ayah)` | Load the medallion that closes an ayah, from whichever of the pages prints it, as a passage of one piece; null when no page prints it. |
| passage | `qvp_passage_free` | `passage.free()` | Free the passage. |
| passage | `qvp_passage_ayah_count` | `passage.ayahs.length` | Return how many ayahs the passage has. |
| passage | `qvp_passage_ayah_text` | `passage.ayahs[i].text` | Return an ayah's text, from the page's own word records. |
| passage | `qvp_passage_line_spacing` | `passage.lineSpacing` | Return the printed line spacing of the passage's first word, in page units. Every word of the passage has that size. |
| passage | `qvp_passage_layout` | `passage.layout(spec)` | Lay the passage out at a width and keep the layout; 0 when the spec is out of range. |
| passage | `qvp_passage_rows` | `layout.rows` | Return the rows of the last layout. |
| passage | `qvp_passage_words` | `layout.words` | Return the words that the last layout shows, with the box of each and its signs, and the box of the word alone (`word_x0` to `word_y1`), which leaves out the signs. |
| passage | `qvp_passage_ayahs` | `layout.ayahs` | Return the bounds of each ayah that the last layout shows. |
| passage | `qvp_passage_draw_list` | `layout.draws` | Return every path that the last layout draws, as page, path and placement. |
| passage | `qvp_passage_styled_draw_list` | `passage.styledDrawList(pages)` | Return the same list as the given pages style it now: a cut path whose pieces differ in colour on its page is listed as its pieces. |
| passage | `qvp_passage_placements` | `layout.placements` | Return what a passage draw list's placement indexes. |
| passage | `qvp_passage_dress` | `passage.dress(set, spec)` | Put the ayah medallion of another mushaf on the passage, from the spec a page takes; 0 when the spec names no medallion, which leaves the passage undressed. A change of dress drops the layout. |
| passage | `qvp_passage_undress` | `passage.undress()` | Take the dress off: the printed medallions come back. |
| passage | `qvp_passage_dress_draw_list` | `layout.ornaments` | Return the medallions of a dressed passage's last layout, as `qvp_dress_draw_list` lists a page's, each under a placement of the layout. |
| passage | `qvp_passage_dress_outline` | `layout.ornaments[i].path` | Return the path of an outline by its number, as `qvp_dress_outline` does. |
| names | `qvp_name_count` | `engine.nameCount(table)` | Return how many ids a name table has. |
| names | `qvp_name` | `engine.name(table, id)` | Return the name of an id in a table; empty outside the table. |
| names | `qvp_name_id` | `engine.nameId(table, name)` | Return the id of a name in a table; 255 when the table has no such name. |
| names | `qvp_mark_name` | `engine.markName(id)` | Return a mark's name. |
| names | `qvp_family_name` | `engine.familyName(id)` | Return a mark family's name. |
| names | `qvp_kind_name` | `engine.kindName(id)` | Return a path kind's name. |
| names | `qvp_category_name` | `engine.categoryName(id)` | Return a mark category's name. |
| names | `qvp_mark_from_name` | `engine.markFromName(name)` | Return a mark's id by name; 255 when unknown. |
| names | `qvp_mark_category` | `engine.markCategory(id)` | Return the category a mark belongs to. |
| names | `qvp_version` | `engine.version()` | Return the engine version as a string, `0.2.0`. |
| names | `qvp_format_version` | `engine.formatVersion()` | Return the page format version the engine reads. |
| names | `qvp_engine_name` | `engine.engineName()` | Return the engine's name, `qvp`. |
| names | `qvp_color_parse` | `engine.parseColor(text)` | Read `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa` into `0xRRGGBBAA`; 0 for any other string, 1 when the string states its alpha, 2 when it does not. |
| names | `qvp_target_parse` | `engine.parseTarget(text)` | Read a target string; 0 when it names none, 2 for a word key. |
