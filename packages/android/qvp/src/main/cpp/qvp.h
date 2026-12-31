/* QVP engine C ABI. It matches the #[no_mangle] set under crates/qvp-ffi/src/, one module per
 * header section. scripts/check-parity.py checks the two agree.
 *
 * Conventions
 *  - colours are 0xRRGGBBAA; alpha 0 = hidden / "leave alone"
 *  - QVP_NONE (0xFFFFFFFF) = absent index
 *  - strings come back as QvpStr {ptr,len}: UTF-8, not NUL-terminated, valid until the next
 *    string-returning call on the same thread (QvpWordInfo.text / QvpDecorationInfo.text live as long as the page)
 *  - array outputs take (out, cap) and return the TOTAL count (may exceed cap: call again bigger)
 *  - option structs (QvpLayoutSpec, QvpHitOptions, QvpHighlightStyle, QvpTheme, QvpDressSpec, QvpPassageSpec):
 *    set struct_size = sizeof(the struct) and zero what you do not set. A later engine adds a field only at
 *    the end, reads it as zero from a shorter struct, and zero means the engine's default for that field: the
 *    behaviour the engine had before, unless the field's own comment says the default changed with it
 *    (QvpLayoutSpec.keep_surround, 1.1). A struct_size smaller than
 *    the struct at 1.0 is refused: the call fails as its comment says for bad input. Structs the engine
 *    fills never grow.
 *  - the defaults of an option struct: set struct_size, call its _default function, then change what you
 *    want. A zeroed struct is not the defaults, since zero is a value of its own in several fields.
 *    QvpTheme is the exception: zeroed, it changes nothing.
 *  - coordinates are page units (viewBox space, y down) unless the name says "view" (viewport px
 *    through the current layout: view_x = offset_x + x*scale ; view_y = offset_y + (y + dy[line])*scale)
 *  - a panic is a bug in the engine: the native libraries catch it, the call answers as it answers a failure
 *    and qvp_last_error says "the engine panicked: ...". docs/reference/c-abi.md lists what each call answers.
 *  - threads: use a page from one thread at a time. A call that takes a const QvpPage* can still update
 *    the page's caches (the draw list, pending rule changes), so two threads must not call into one page at
 *    once, not even with const calls. Different pages can be used on different threads.
 */
#ifndef QVP_H
#define QVP_H
#include <stdint.h>
#include <stddef.h>
#ifdef __cplusplus
extern "C" {
#endif

#define QVP_NONE 0xFFFFFFFFu
/* Defaults the engine and every wrapper agree on (crates/qvp-core/src/defaults.rs is the source;
   the parity check compares every copy). Colours are 0xRRGGBBAA, lengths page units. */
#define QVP_DEFAULT_INK            0x231f20ffu
#define QVP_DEFAULT_HIGHLIGHT_INK  0x1a73e8ffu
#define QVP_DEFAULT_HIGHLIGHT_BAND 0xd6a3264du
#define QVP_DEFAULT_HIGHLIGHT_PAD_X 1.2f
#define QVP_DEFAULT_HIGHLIGHT_PAD_Y 0.0f
#define QVP_DEFAULT_HIGHLIGHT_SEAM 0.25f
#define QVP_DEFAULT_MIN_ZOOM       0.5f
#define QVP_DEFAULT_MAX_ZOOM       12.0f
#define QVP_DEFAULT_ZOOMED_THRESHOLD 1.02f
#define QVP_DEFAULT_ZOOM_SNAP_HYSTERESIS 0.03f
#define QVP_DEFAULT_ZOOM_QUANTUM   0.01f
#define QVP_DEFAULT_REFLOW_RELAX   0.5f    /* how far a short reflowed row opens towards its neighbours */
#define QVP_DEFAULT_REFLOW_MAX_STRETCH 2.0f /* how far a reflowed row's gaps may open, in word gaps */
#define QVP_DEFAULT_SURROUND_FADE_MS  220   /* a view fades the surround of an enlarged page out, and back, in this long */
#define QVP_DEFAULT_SURROUND_FADE_INK 0.4f  /* the ink the text has at the start of that fade */
#define QVP_DEFAULT_MAX_INK_HEIGHT 4096.0f /* the tallest band of ink qvp_layout_ink_band draws at once, in viewport px */
#define QVP_DEFAULT_SWIPE_AXIS_RATIO 1.5f
#define QVP_DEFAULT_SWIPE_DISTANCE 40.0f
#define QVP_DEFAULT_SWIPE_VELOCITY 500.0f
#define QVP_DEFAULT_SELECTION_BAND 0x2d6fd640u
#define QVP_DEFAULT_SELECTION_PAD_X 0.6f   /* side padding a view passes for the selection band */
#define QVP_DEFAULT_GAP_BIAS       0.6f
#define QVP_DEFAULT_TAP_DISTANCE   6.0f
#define QVP_DEFAULT_GRID_LINES     15u
#define QVP_DEFAULT_ASPECT_SLACK   1.15f
#define QVP_DEFAULT_MASK_BLOCK     0xd9d4c8ffu
#define QVP_DEFAULT_MASK_PAD       0.6f
#define QVP_DEFAULT_MASK_RADIUS    0.8f
#define QVP_DEFAULT_REVEAL_LIT     1u
#define QVP_DEFAULT_REVEAL_GREY    0xc9c4b8ffu
#define QVP_DEFAULT_CROP_PAD       2.0f
#define QVP_DEFAULT_AYAH_MARK_SCALE_SCAN 1.5f   /* a dressed scanned medallion's size when ayah_mark_scale is 0 */
#define QVP_DEFAULT_BORDER_GAP     12.0f   /* the air beside the text, between it and a page border */
#define QVP_DEFAULT_BORDER_GAP_Y   1.0f    /* the same above and below the text */
typedef struct QvpPage QvpPage;
typedef struct QvpAtlas QvpAtlas;
typedef struct QvpOrnaments QvpOrnaments;
typedef struct QvpTajweed QvpTajweed;
typedef struct QvpPassage QvpPassage;
typedef struct { const uint8_t* ptr; uint32_t len; } QvpStr;

/* enums --------------------------------------------------------------------------------- */
enum { QVP_KIND_BODY = 0, QVP_KIND_MARK, QVP_KIND_AYAH_NUMBER, QVP_KIND_AYAH_MARK_ORNAMENT, QVP_KIND_HEADER_INK,
       QVP_KIND_ORNAMENT, QVP_KIND_PAGE_NUMBER, QVP_KIND_RUNNING_HEAD, QVP_KIND_OTHER = 255 };
enum { QVP_FAMILY_NONE = 0, QVP_FAMILY_DIACRITIC, QVP_FAMILY_TANWIN, QVP_FAMILY_DOTS, QVP_FAMILY_WAQF, QVP_FAMILY_SIFR, QVP_FAMILY_SAJDAH, QVP_FAMILY_READING_SIGN };
enum { QVP_CATEGORY_NONE = 0, QVP_CATEGORY_HARAKAH, QVP_CATEGORY_TANWIN, QVP_CATEGORY_LETTER_DOT, QVP_CATEGORY_ORTHOGRAPHIC, QVP_CATEGORY_DABT, QVP_CATEGORY_WAQF, QVP_CATEGORY_READING_SIGN, QVP_CATEGORY_STANDALONE };
enum { QVP_DECORATION_AYAH_MARK = 0, QVP_DECORATION_SURAH_NAME, QVP_DECORATION_BASMALAH, QVP_DECORATION_DIVISION_MARK, QVP_DECORATION_SAJDAH_MARK,
       QVP_DECORATION_PAGE_NUMBER, QVP_DECORATION_RUNNING_HEAD, QVP_DECORATION_OTHER = 255 };
/* the signs beside a word (qvp_word_signs): what a sign is, and on which side of the word it is written */
enum { QVP_SIGN_DIVISION = 0, QVP_SIGN_WAQF, QVP_SIGN_SAJDAH, QVP_SIGN_SAJDAH_LINE };
enum { QVP_SIGN_BEFORE = 0, QVP_SIGN_AFTER };
enum { QVP_SEARCH_INCLUDES = 0, QVP_SEARCH_EXACT, QVP_SEARCH_PREFIX };
enum { QVP_ARABIC_STRIP = 0, QVP_ARABIC_FOLD, QVP_ARABIC_NORMALIZE, QVP_ARABIC_LOOSE, QVP_ARABIC_SEARCH_KEY };
enum { QVP_TARGET_PAGE = 0, QVP_TARGET_WORD, QVP_TARGET_WORDS, QVP_TARGET_AYAH, QVP_TARGET_AYAH_RANGE, QVP_TARGET_LINE, QVP_TARGET_SURAH, QVP_TARGET_RANGE };
enum { QVP_SELECTOR_PAGE = 0, QVP_SELECTOR_PATH, QVP_SELECTOR_WORD_PATH, QVP_SELECTOR_WORD_MARK, QVP_SELECTOR_WORD_MARK_NAMED, QVP_SELECTOR_WORD_BODY, QVP_SELECTOR_WORD_MARKS,
       QVP_SELECTOR_WORD, QVP_SELECTOR_AYAH, QVP_SELECTOR_LINE, QVP_SELECTOR_MARK, QVP_SELECTOR_CATEGORY, QVP_SELECTOR_FAMILY, QVP_SELECTOR_KIND, QVP_SELECTOR_DECORATION, QVP_SELECTOR_DECORATION_INDEX,
       QVP_SELECTOR_LETTER, QVP_SELECTOR_LETTER_MARK, QVP_SELECTOR_LETTER_MARK_NAMED, QVP_SELECTOR_WORD_CHARS,
       QVP_SELECTOR_WORD_SIGN };
/* WORD_SIGN: a = word, b = index among its signs: the paths that draw that sign. */
/* The letter selectors read a letter layer (qvp_attach_letters). With no layer they select nothing, and a rule
   added before the layer takes it when it comes. A cut path is taken only when every one of its pieces is.
   LETTER: a word, b the letter's index in the word, c a part (QVP_LETTER_PART_*; c > 2 is a bad selector).
   LETTER_MARK: a word, b a letter, c the nth mark of the letter in text order (dots count; a body never does).
   LETTER_MARK_NAMED: a word, b a letter, c a mark id: every member whose path has that mark, a body the page stores
     as a mark included. 0, or an id above 255, selects nothing. An id with no name (37 to 254 today) counts as 255,
     unknown, as it does in QVP_SELECTOR_MARK and QVP_SELECTOR_WORD_MARK_NAMED: it takes the members whose mark the
     converter did not recognise.
   WORD_CHARS: a word, b and c the first and last code-point offset in its text, both included (b > c is a bad selector; an
     offset above 0xFFFE counts as 0xFFFE): every path that draws one of those characters, a word-level mark included.
   A word or a letter past the page selects nothing, as QVP_SELECTOR_WORD does. */
/* what part of a letter a selector or a query takes. BODY_AND_DOTS: every member at the letter's own offset (the
   body, its dots, a sign that is part of the code point such as a hamzah); the same paths as WORD_CHARS(w, at, at).
   MARKS: every other member, a mark with no offset included. */
enum { QVP_LETTER_PART_ALL = 0, QVP_LETTER_PART_BODY_AND_DOTS, QVP_LETTER_PART_MARKS };
enum { QVP_HIGHLIGHT_INK = 0, QVP_HIGHLIGHT_BAND, QVP_HIGHLIGHT_BOTH };
enum { QVP_BAND_LINE_SPACING = 0, QVP_BAND_INK };
enum { QVP_BREAKS_GREEDY = 0, QVP_BREAKS_EVEN, QVP_BREAKS_FITTED, QVP_BREAKS_PRINTED };
enum { QVP_MASK_HIDE = 0, QVP_MASK_BLOCK, QVP_MASK_BLUR };
enum { QVP_LAYER_BASE = 0, QVP_LAYER_THEME = 10, QVP_LAYER_HIGHLIGHT = 50, QVP_LAYER_SELECTION = 60, QVP_LAYER_TOP = 100 };
enum { QVP_DIVISION_JUZ = 0, QVP_DIVISION_HIZB, QVP_DIVISION_NISF, QVP_DIVISION_RUBU_AL_HIZB };
/* what an ornament replaces (QvpOrnament.kind; low byte of a dress draw's `flags`) */
enum { QVP_ORNAMENT_AYAH_MARK = 0, QVP_ORNAMENT_SURAH_HEADER, QVP_ORNAMENT_PAGE_FRAME, QVP_ORNAMENT_MARGIN_FRAME /* around the words of a margin mark */, QVP_ORNAMENT_LETTERING /* the labels around the text */,
       QVP_ORNAMENT_OPENING_FRAME /* the decorated frame of the two opening pages, from a file of its own */ };
/* where an ornament's artwork came from (QvpOrnament.lineage) */
enum { QVP_LINEAGE_SCAN = 0, QVP_LINEAGE_FONT, QVP_LINEAGE_VECTOR /* the publisher's own outlines */ };
/* a dress draw's `flags`: the kind in the low byte, these above it */
enum { QVP_DRAW_EVENODD = 1 << 8, QVP_DRAW_STROKE = 2 << 8, QVP_DRAW_MITRE = 4 << 8, QVP_DRAW_LINEAR = 8 << 8, QVP_DRAW_RADIAL = 16 << 8 };
/* QvpDressSpec.line_art: which kinds are drawn as line art, their constant-width strokes alone */
enum { QVP_LINE_ART_AYAH_MARK = 1, QVP_LINE_ART_SURAH_HEADER = 2, QVP_LINE_ART_PAGE_FRAME = 4, QVP_LINE_ART_MARGIN_FRAME = 8, QVP_LINE_ART_ALL = 15 };
/* QvpDressSpec.labels: which labels the page shows. JUZ is the hizb in a mushaf that names hizbs */
enum { QVP_LABELS_SURAH_NAME = 1, QVP_LABELS_SURAH_NUMBER = 2, QVP_LABELS_JUZ = 4, QVP_LABELS_PAGE_NUMBER = 8, QVP_LABELS_MARGIN_MARK = 16, QVP_LABELS_ALL = 31 };
/* what a label says (QvpPageLabel.label), the side of its place it is set at (QvpPageLabel.side), and what a margin mark says (QvpPageLabel.number) */
enum { QVP_LABEL_SURAH_NAME = 0, QVP_LABEL_SURAH_NUMBER, QVP_LABEL_JUZ, QVP_LABEL_HIZB, QVP_LABEL_PAGE_NUMBER, QVP_LABEL_MARGIN_MARK };
enum { QVP_SIDE_LEFT = 0, QVP_SIDE_CENTER, QVP_SIDE_RIGHT };
enum { QVP_MARGIN_MARK_RUBU_AL_HIZB = 0, QVP_MARGIN_MARK_NISF_AL_HIZB, QVP_MARGIN_MARK_THALATHAT_ARBA_AL_HIZB, QVP_MARGIN_MARK_HIZB, QVP_MARGIN_MARK_JUZ, QVP_MARGIN_MARK_SAJDAH, QVP_MARGIN_MARK_SAKTAH };
/* mark ids: qvp_mark_name / qvp_mark_from_name. The names are the quran-svg
   `mark-taxonomy` v2 vocabulary (the bundle's schema/mark-taxonomy.json):
   0 none, 1 fathah, 2 kasrah, 3 dammah, 4 tanwin_al_fath, 5 tanwin_al_kasr, 6 tanwin_al_damm,
   7 shaddah, 8 sukun, 9 maddah, 10 hamzah, 11 hamzat_al_wasl, 12 omitted_alif, 13 small_waw,
   14 small_yaa, 15 small_noon, 16 dot, 17 two_dots, 18 three_dots, 19 rounded_zero,
   20 rectangular_zero, 21 waqf_jaiz_mustawi_al_tarafayn, 22 waqf_jaiz_waqf_awla,
   23 waqf_jaiz_wasl_awla, 24 waqf_lazim, 25 waqf_al_muanaqah, 26 saktah, 27 small_meem,
   28 hizb, 29 sajdah, 30 sajdah_mark, 31 sajdah_line, 32 seen_al_qiraah, 33 tashil,
   34 ishmam, 35 imalah, 36 waqf_mamnu, 255 unknown */

/* structs ------------------------------------------------------------------------------- */
/* n_paths counts a letter layer's pieces after the page's own paths, as QvpGeometry.n_paths does */
typedef struct { float width, height; uint32_t page, n_lines, n_ayahs, n_words, n_paths, n_decorations; } QvpPageInfo;
/* table: n_paths × 8 uint32: op_start, op_count, pt_start, pt_count, flags, word, line, extra
   flags = kind | mark<<8 | family<<16 | (evenodd?1:0)<<24 | (glyph_instance?2:0)<<24 | (continues?4:0)<<24
   continues: a letter piece cut from the same outline as the path before it in the table. Fill neighbours of the draw
   list that are such pieces and have one colour in ONE call, so that no light shows along the cut between them
   extra = category | nth_in_word<<8 | nth_mark<<16 (0xff = not a mark)
   ops: 0=MoveTo 1=LineTo 2=QuadTo 3=CubicTo 4=Close ; pts: x,y pairs consumed in order */
typedef struct { const uint8_t* ops; uint32_t ops_len; const float* pts; uint32_t pts_len; const uint32_t* table; uint32_t n_paths; } QvpGeometry;
typedef struct { uint16_t surah, ayah, word, line_number; uint32_t ayah_index, line_index; float x0, y0, x1, y1; QvpStr text; uint32_t first_path, n_paths; } QvpWordInfo;
typedef struct { uint16_t surah, ayah; uint8_t fragment, fragments, flags, _pad; uint16_t rubu_al_hizb; uint32_t first_word, n_words, ayah_mark_decoration; float x0, y0, x1, y1; } QvpAyahInfo;
typedef struct { uint8_t line_number, is_header; uint32_t first_word, n_words; float x0, y0, x1, y1, band_y0, band_y1, center; } QvpLineInfo;
typedef struct { uint8_t decoration /* QVP_DECORATION_* */, _pad; uint16_t surah, ayah, _pad2; uint32_t line; float x0, y0, x1, y1; QvpStr text; uint32_t first_path, n_paths; } QvpDecorationInfo;
/* one hit result for every hit test. Every hit has a line: the word's line, or the line of the
   decoration's first path. is_exact is 1 only when the point is inside an outline. A hit on
   a word's or a decoration's box, outside its ink, has is_exact 0. The exact variants report
   distance 0. */
/* sign: the index among word's signs that path draws, QVP_NONE when it draws none. A sign drawn outside its word, such as
   a rosette or a sajdah mark, gives that word too. */
typedef struct { uint32_t word, path, decoration, line, sign; float distance; uint8_t is_exact; } QvpHit;
/* max_distance <= 0 means unlimited; gap_bias < 0 means the engine default, QVP_DEFAULT_GAP_BIAS */
typedef struct { uint32_t struct_size; float max_distance /* <=0: unlimited */, gap_bias /* <0: default, 0.6 */; uint8_t prefer_exact, _pad[3]; } QvpHitOptions;
typedef struct { uint32_t id, line; float x0, y0, x1, y1; uint32_t color; float radius; } QvpBox;
typedef struct { uint32_t word, line; float x0, y0, x1, y1, ink_x0, ink_y0, ink_x1, ink_y1; } QvpHitArea;
typedef struct { uint32_t line, line_number; float y0, y1, mid, ink_y0, ink_y1; } QvpLineBand;
/* line_spacing: a multiplier on the printed spacing (1 = as printed; below 1 clamps to 1). grid_lines: the grid to lay
   the page out inside, 0 = the page's own (qvp_page_grid). crop_left/right: printed side margins to cut (page units,
   0 = none). max_aspect_slack: the page inside the padding is never wider than its height there·page_w/page_h·slack
   (0 = no bound). */
/* reflow_zoom: break the words onto rows of the page's own width, with ink reflow_zoom times the size it has at
   fit-to-width (1 or less = lay the page out as printed). The other reflow fields are read at every zoom: on a printed page they are what the
   zoom control reflows the page with. reflow_fill: 0 ragged, 1 justified, 2 centered, 255 the engine's own default. reflow_breaks: 0 greedy, 1 even, 2 fitted, 3 printed, 255 default.
   reflow_relax: how far a row much shorter than the row beside it is opened towards it, 0 to 1 (negative = default). banner_zoom: how big a banner (surah
   name, basmalah) may get as the reader zooms, as a multiple of its printed size (0 or below = uncapped, 1 = held at the print). reflow_gaps: 0 the printed gap
   between the two words, 1 the page's median gap. reflow_word_gap: multiplier on every gap (0 = 1). reflow_max_stretch: how far a justified row's gaps may stretch,
   as a multiple of what they started with (0 = the engine's default, negative = no cap). surah_header_frames: 1 draws source-native
   frames around surah names on the printed page, 0 omits them; reflow omits them.
   keep_surround: a dressed page that the reader enlarged (reflow_zoom over 1) leaves out its border and
   labels and gives the text the whole width, with an equal quiet margin on every side. 1 keeps them, 0 is
   the default, also for a caller built with a 1.0 header. At zoom 1 the page is the same either way. */
typedef struct { uint32_t struct_size; float viewport_w, viewport_h, pad_top, pad_bottom, pad_left, pad_right, line_spacing; uint8_t fill_height; uint32_t grid_lines; float crop_left, crop_right, max_aspect_slack, reflow_zoom; uint8_t reflow_fill, reflow_breaks, reflow_gaps; float reflow_word_gap, reflow_max_stretch, reflow_relax, banner_zoom; uint8_t surah_header_frames, _pad[3]; uint8_t keep_surround, _pad2[3]; } QvpLayoutSpec;
/* the grid a page is designed on: the mushaf's line count (15 here, or more when a page has more) and the printed spacing */
typedef struct { uint32_t n_lines; float line_spacing; } QvpGrid;
/* fit_*: the view transform for the content: draw at fit_x + fit_scale·view_x, fit_y + fit_scale·view_y, and the
   host's pan and zoom go on top. On a printed page, fit_scale shrinks the content to fit both the viewport width and
   height and is never more than 1, and the content is centred. On a reflowed page, fit_scale is 1 and the host scrolls:
   the content is centred across the viewport, and its top is at the top of the viewport.
   A page border and the labels around it are part of the content: the padding runs to the edge of the artwork, and
   scale, content_h and the fit follow them. qvp_dress and qvp_undress lay the page out again from its own spec: read it
   with qvp_layout_current. A border goes around the text column, so crop_left and crop_right do nothing on a page that
   has one. */
typedef struct { float scale, offset_x, offset_y, content_w, content_h, line_spacing; uint32_t n_lines; const float* lines; /* n_lines × {dy, slot_top, slot_bottom}; the rows when reflowed */ float fit_scale, fit_x, fit_y; uint32_t reflowed, n_rows; } QvpLayout;
typedef struct { uint8_t target /* QVP_TARGET_* */; uint32_t a, b, c; const uint32_t* words; uint32_t n_words; } QvpTarget;
typedef struct { uint8_t selector /* QVP_SELECTOR_* */; uint32_t a, b, c; } QvpSelector;
/* one letter of a word (qvp_letter_info). index: the letter's index in its word. at: the letter's code-point offset in the word's text
   offset. more_at: the first other offset its body draws (the tatweel of 2:97:5), QVP_NONE when none; n_more_at counts
   them and can be more than 1 (the Hafs data has at most 1). qvp_letter_at_offset gives the letter of any of them, so
   a host never needs the others from here. n_marks: the members that are not body, dots included. The box is in page units: the union of the members'
   boxes, and a piece can reach past its word's box. has_ink 0: no member has an outline (ink drawn off the page). */
typedef struct { uint32_t word, index, at, text /* code point */, n_members, n_marks, more_at, n_more_at;
                 float x0, y0, x1, y1; uint8_t has_ink, _pad[3]; } QvpLetterInfo;
/* one path of a letter (qvp_letter_members): a page path, or a piece (is_cut 1) at an index past the page's own
   paths. at: its offset, QVP_NONE when none; a body and its dots carry the letter's. mark: the mark id of the path; a
   piece has its source's, 0. */
typedef struct { uint32_t path, at; uint8_t mark, is_body, is_cut, _pad; } QvpLetterMember;
/* the letter under a point (qvp_hit_test_letter). The hit prefers ink. letter: the index in the word, QVP_NONE for a
   word-level mark. line: the printed line index of word.
   is_exact 1: the point is on the ink of a word path. word is that path's word, whatever word qvp_hit_test would pick
     there, and distance is 0. A cut path is never path: its pieces are, and a point the cut path holds but no piece
     holds (a seam between two pieces) hits the piece nearest the point. Ink the page stores as a mark wins over body
     ink, and of two of the same ink, the one drawn last wins, in any word.
   is_exact 0, in a counter: the point is on no ink, inside a counter of a letter's body (the hole of a waw or a meem).
     The hit is that letter, in that letter's word, at distance 0, even where another word's box reaches over the
     counter.
   is_exact 0, elsewhere: word is the one qvp_hit_test finds with the same options. The letter is the one whose box is
     nearest; when several boxes hold the point, the one whose body ink is nearest.
   A near hit (is_exact 0) has path the letter's first body member, distance the distance to its box in page units (0
   inside the box), mark 0 and is_body 0.
   at: the offset of the path hit, or of the letter; QVP_NONE when none. mark: the mark id of the path hit. Body ink has
   0, but a body the page stores as a mark (omitted_alif, 12) has that mark's id. is_body: 1 when path is a body member
   of its letter, 0 for a mark member, a word-level mark and a near hit. */
typedef struct { uint32_t word, letter, path, at, line, sign; float distance; uint8_t mark, is_exact, is_body, _pad; } QvpLetterHit;
/* letters by what they are (qvp_find_letters, qvp_style_add_letters). scope: the words to look in. text: a code
   point, 0 = any letter. mark: a mark id that one of the letter's members must carry, 0 = any; an id with no name
   counts as 255, unknown, as in QVP_SELECTOR_LETTER_MARK_NAMED. part:
   QVP_LETTER_PART_*, what of each letter a rule takes; it does not filter qvp_find_letters. */
typedef struct { QvpTarget scope; uint32_t text; uint8_t mark, part, _pad[2]; } QvpLetterQuery;
typedef struct { uint32_t struct_size; uint8_t mode, height; uint32_t ink, band; float pad_x, pad_y, radius, seam; uint32_t transition_ms; int32_t layer; } QvpHighlightStyle;
typedef struct { uint32_t struct_size, ink, diacritics, dots, waqf, sifr, ayah_mark, ayah_number, surah_header, transition_ms; const uint32_t* marks /* (mark,colour) pairs */; uint32_t n_marks, _pad; } QvpTheme;
typedef struct { uint16_t number, ayah_count; uint8_t has_surah_header, has_basmalah, place /* 0 makkah 1 madinah */, _pad; uint32_t surah_header_decoration; QvpStr arabic, latin, english; } QvpSurah;
typedef struct { uint8_t division /* QVP_DIVISION_* */, line; uint16_t number, surah, ayah; uint32_t ayah_index; } QvpDivision;
typedef struct { uint32_t decoration; uint16_t surah, ayah; uint32_t line; float cx, cy, r; uint32_t ornament_path, ayah_number_path; } QvpAyahMark;
typedef struct { uint32_t decoration; uint16_t surah, _pad; uint32_t line; float x0, y0, x1, y1 /* the box a frame fills */, title_x0, title_y0, title_x1, title_y1 /* the title ink in it */; } QvpSurahHeader;
typedef struct { uint32_t decoration; uint16_t surah, ayah, juz, hizb, nisf, rubu_al_hizb, rubu_al_hizb_in_hizb, _pad; } QvpRosette;
typedef struct { uint32_t decoration; uint16_t surah, ayah; uint32_t sign_path; } QvpSajdah;
typedef struct { uint32_t word, index; uint8_t is_loose_match; } QvpMatch;
typedef struct { float x0, y0, x1, y1; uint32_t n_words, ayah_mark_decoration; } QvpCropBounds;
/* ornaments: the strings live as long as the QvpOrnaments, not until the next string call */
typedef struct { uint32_t kind, lineage, n_parts, has_plaques /* the border holds the labels inside itself */, redistributable, _pad; QvpStr style, riwayah, license_id, license_status, attribution; } QvpOrnament;
/* one style of a set: the ornaments drawn to go together, by index, QVP_NONE for a kind it lacks; the
   strings live as long as the QvpOrnaments */
typedef struct { QvpStr style, riwayah; uint32_t lineage, ayah_mark, surah_header, page_frame, margin_frame; } QvpOrnamentStyle;
/* a tajweed scheme's header, read; the strings live as long as the QvpTajweed */
typedef struct { QvpStr scheme, riwayah; uint32_t n_classes, n_legend; } QvpTajweedInfo;
typedef struct { QvpStr id; uint32_t color; int32_t priority; } QvpTajweedClass;
typedef struct { uint32_t color, n_classes; } QvpTajweedLegend;
enum { QVP_TAJWEED_NAME = 0, QVP_TAJWEED_SHORT_NAME, QVP_TAJWEED_CLASS, QVP_TAJWEED_LEGEND };
enum { QVP_LANGUAGE_EN = 0, QVP_LANGUAGE_AR };
typedef struct { uint32_t color, stroke; QvpStr name; } QvpOrnamentPart;
/* what a page wears. ayah_mark, surah_header, page_frame: ornament indices, QVP_NONE for none. margin_frame: the ornament
   around the words of a margin mark; it shows with QVP_LABELS_MARGIN_MARK, and with QVP_NONE the words stand in the plain
   medallion of the lettering. lettering: the ornament the labels are drawn in; QVP_NONE takes the one printed with the
   border, or the worn mushaf's, or hafs-kfgqpc-1441's, or the first by style id. labels: QVP_LABELS_* bits, 0 for none; every label works with a border and without one,
   and pages 1 and 2 show none, as in print. gap: air between the text and the border beside it, in page units, as close as
   whole repeats of the pattern allow. gap_y: the same above and below the text: 0 = the mushaf's own, negative = none. The mushaf's own is QVP_DEFAULT_BORDER_GAP_Y on a page that states its blank, and gap on one released before 1.0.
   The text a border goes around is the room the whole mushaf draws in, so the border keeps its size and place from page to page. band_gap: how far a surah band stays inside the text column on
   each side, in page units. ayah_mark_scale: 1 = as tall as the printed ring; 0 = the design's own:
   the size the set states for it, else QVP_DEFAULT_AYAH_MARK_SCALE_SCAN for a scan and 1 for a font. page_frame_scale: 1 = the printed proportion; the pattern
   scales as a whole and nothing is stretched; 0 = the printed proportion, but no more than a narrow screen has room for.
   label_scale: the size of the labels and the margin frames against the print's, 0 = 1; labels inside a border take the
   size of their plaque. line_art: QVP_LINE_ART_* bits; those kinds take the page's ink, or the design's own pen colour on
   a passage. dark: 1 = the page is dark: every colour of a design keeps its hue, its pen lines turn light, its pale tints
   dark, and its strong colours take a middle lightness. at_binding: 1 = the page is one of an open mushaf and stands at the
   binding, on the left of an odd page and on the right of an even one: the room for the margin marks, and what a border
   leaves blank beside itself, are on the outer side of every page, with a mark or without one. 0 = it stands in the middle
   of its room. colors: (ornament, part, rgba) triples, used as they are, NULL for the designs' own. A lettering has two parts: 0 is the labels, in the page's ink, and 1 the plain medallion of a margin
   mark, in a tint of the colour the border is mostly painted in, or of the page's ink. */
typedef struct { uint32_t struct_size, ayah_mark, surah_header, page_frame, margin_frame, lettering, labels; float gap, band_gap, ayah_mark_scale, page_frame_scale, label_scale;
                 uint32_t line_art; uint8_t dark, at_binding, _pad[2]; const uint32_t* colors; uint32_t n_colors; float gap_y; } QvpDressSpec;
/* lettering: the one the labels are drawn in, QVP_NONE when the page shows none. revision: counts up on a new dress, on a
   layout that differs from the one before it, and on a new page ink, which the labels and the line art take: cache the
   ornament raster against it. Each page counts its own, and a new page can take the address of a freed one, so drop the
   raster with its page. view_box: x, y, w, h in page units, the border and the room for the labels included. */
typedef struct { uint32_t ayah_mark, surah_header, page_frame, margin_frame, lettering, n_ayah_marks, n_surah_headers, n_frame_repeats, n_labels, n_draws, revision; float view_box[4]; } QvpDressInfo;
/* one placed outline. outline: its number, for qvp_dress_outline. transform: a, b, c, d, e, f of an SVG matrix, from the
   outline's own units into page units. stroke_width: in the outline's units, 0 when filled; a stroke has round caps, and
   mitred joins up to 8 times its width with QVP_DRAW_MITRE, round joins without. n_stops > 0: a gradient, the stops from
   first_stop on. QVP_DRAW_LINEAR runs from (0, 0) to (1, 0) in the outline's units, QVP_DRAW_RADIAL from (0, 0) out to the
   unit circle; color is then its middle colour. placement: the layout's placement index, as a page draw; QVP_NONE for the
   border, the labels and their frames, which take the layout's scale and offset alone. */
typedef struct { uint32_t outline, color, flags /* QVP_ORNAMENT_* in the low byte, QVP_DRAW_* above it */; float stroke_width; uint32_t part, placement, first_stop, n_stops; float transform[6]; } QvpOrnamentDraw;
typedef struct { float offset /* 0 to 1 */; uint32_t color; } QvpGradientStop;
typedef struct { const QvpOrnamentDraw* draws; uint32_t n_draws; const QvpGradientStop* stops; uint32_t n_stops; } QvpDressDraws;
typedef struct { const uint8_t* ops; uint32_t ops_len; const float* pts; uint32_t pts_len; } QvpOutline;   /* ops and points as in QvpGeometry */
/* one label around the text, in viewport px through the current layout. number: the surah, juz, hizb or page it names, or
   a QVP_MARGIN_MARK_*. x0…y1: the free place it stands in, for a host that writes it in a font of its own; the labels on
   one side of the running head share a place, and a margin mark has the place inside its frame, or its plain medallion.
   ink_x0…ink_y1: the words alone. is_drawn 0: the set has no drawing for it, and the ink box is empty.
   baseline: the label's, or the middle of the line a margin mark is level with. */
typedef struct { uint8_t label /* QVP_LABEL_* */, side /* QVP_SIDE_* */, is_drawn, _pad; uint32_t number; float x0, y0, x1, y1, ink_x0, ink_y0, ink_x1, ink_y1, baseline; } QvpPageLabel;
typedef struct { uint16_t number, first_page, ayah_count; uint8_t place, _pad; QvpStr arabic, latin, english; } QvpAtlasSurah;
typedef struct { uint16_t rubu_al_hizb, surah, ayah, page; } QvpAtlasRubuAlHizb;

/* memory (hosts without malloc, e.g. wasm) */
uint8_t* qvp_alloc(size_t len);
void     qvp_dealloc(uint8_t* p, size_t len);
/* Why the last load on this thread failed, in English; empty when it did not. The loads are those of a page,
   an atlas, ornaments, a tajweed scheme, a passage and a letter layer. */
void     qvp_last_error(QvpStr* out);

/* page ---------------------------------------------------------------------------------- */
QvpPage* qvp_page_load(const uint8_t* bytes, size_t len);              /* NULL on error; bytes are copied */
void     qvp_page_free(QvpPage*);
void     qvp_page_info(const QvpPage*, QvpPageInfo* out);
/* What a page view says of itself to a screen reader; language = QVP_LANGUAGE_*. 0, and out is empty, for
   another language. */
uint8_t  qvp_page_label(const QvpPage*, uint8_t language, QvpStr* out);
void     qvp_geometry(const QvpPage*, QvpGeometry* out);               /* pointers live as long as the page, or until qvp_attach_letters returns 0 */
int      qvp_word_info(const QvpPage*, uint32_t index, QvpWordInfo* out);
/* QvpWordInfo.text is the word alone as quran-text writes it, in the encoding of the KFGQPC font: the offsets of letters
   and tajweed count in it. It draws right only with that font. text_standard is the same word in standard Unicode,
   without signs, for labels and copying. */
int      qvp_word_text_standard(const QvpPage*, uint32_t index, QvpStr* out);
typedef struct { uint8_t kind /* QVP_SIGN_* */, side /* QVP_SIGN_BEFORE or _AFTER */; uint16_t sign /* code point */; } QvpSign;
uint32_t qvp_word_signs(const QvpPage*, uint32_t index, QvpSign* out, uint32_t cap);   /* in printed order; returns the number */
int      qvp_path_sign(const QvpPage*, uint32_t path, uint32_t* out_word, uint32_t* out_index);   /* 0: the path draws no sign */
int      qvp_ayah_info(const QvpPage*, uint32_t index, QvpAyahInfo* out);
int      qvp_line_info(const QvpPage*, uint32_t index, QvpLineInfo* out);
int      qvp_decoration_info(const QvpPage*, uint32_t index, QvpDecorationInfo* out);
int32_t  qvp_find_word(const QvpPage*, uint32_t surah, uint32_t ayah, uint32_t word);   /* -1 = not on page */
uint32_t qvp_target_words(const QvpPage*, const QvpTarget*, uint32_t* out, uint32_t cap);   /* → word indices */
float    qvp_page_line_spacing(const QvpPage*);                                     /* the printed line spacing, page units */
void     qvp_page_grid(const QvpPage*, QvpGrid* out);

/* metadata ------------------------------------------------------------------------------ */
uint32_t qvp_surah_count(const QvpPage*);
int      qvp_surah_at(const QvpPage*, uint32_t i, QvpSurah* out);
uint32_t qvp_divisions(const QvpPage*, QvpDivision* out, uint32_t cap);   /* divisions that START on this page */
uint32_t qvp_surah_headers(const QvpPage*, QvpSurahHeader* out, uint32_t cap);      /* page units; boxes leave out a native frame */
uint32_t qvp_surah_headers_view(const QvpPage*, QvpSurahHeader* out, uint32_t cap); /* the same, in viewport px through the current layout */
uint32_t qvp_ayah_marks(const QvpPage*, QvpAyahMark* out, uint32_t cap);       /* real ayah medallions */
uint32_t qvp_ayah_marks_view(const QvpPage*, QvpAyahMark* out, uint32_t cap);  /* the same, in viewport px through the current layout */
uint32_t qvp_rosettes(const QvpPage*, QvpRosette* out, uint32_t cap);     /* drawn hizb rosettes */
uint32_t qvp_sajdahs(const QvpPage*, QvpSajdah* out, uint32_t cap);
uint32_t qvp_ayah_keys(const QvpPage*, uint32_t* out, uint32_t cap);      /* surah<<16 | ayah, reading order */
uint32_t qvp_ayah_word_count(const QvpPage*, uint32_t surah, uint32_t ayah, uint8_t* is_complete);
int32_t  qvp_recite_map(const QvpPage*, uint32_t surah, uint32_t ayah, uint32_t n_segments, uint32_t* out, uint32_t cap); /* -1 = mismatch */
void     qvp_word_label(const QvpPage*, uint32_t word_index, QvpStr* out);       /* accessibility */
void     qvp_ayah_label(const QvpPage*, uint32_t ayah_index, QvpStr* out);

/* text & search ------------------------------------------------------------------------- */
/* standard != 0: text_standard, else text. signs != 0: with standard, the waqf and sajdah signs follow their word (not
   U+06DE and not the sajdah line U+06E4); without it, every sign, in printed order, with a space after U+06DE. */
void     qvp_text(const QvpPage*, const QvpTarget* /* NULL = page */, uint8_t standard, uint8_t signs, const uint8_t* word_sep, uint32_t word_sep_len, const uint8_t* line_sep, uint32_t line_sep_len, QvpStr* out);
uint32_t qvp_search(const QvpPage*, const uint8_t* query, uint32_t query_len, uint8_t mode, uint8_t normalize, uint8_t loose_match, uint32_t limit /* 0 = all */, QvpMatch* out, uint32_t cap);
void     qvp_arabic(uint8_t op /* QVP_ARABIC_* */, const uint8_t* s, uint32_t len, QvpStr* out);
void     qvp_citation(const QvpPage*, const uint32_t* words, uint32_t n, QvpStr* out);   /* "2:255-257, 3:1" */

/* letters: the optional letter layer of a page (NNN.qvl, docs/FORMAT.md "QVL1") ------------- */
/* A layer names the letters of each word, the paths that draw each letter, and the pieces cut from an outline that
   joins letters. Attaching appends the P pieces to the path table after the page's own N paths, as paths N to
   N + P - 1: no page path changes its index, and no word range (QvpWordInfo.first_path, n_paths) holds a piece. A cut
   path draws as its pieces only while one of them differs from it in colour (qvp_layout_draw_list).
   Offsets (at, more_at) are code-point offsets in the word's text (QvpWordInfo.text); an offset at or past its length
   counts as none (QVP_NONE). A path that draws a sign has no offset.
   With no layer, or a NULL page, every call below answers 0 and writes nothing; so does an index out of range. The
   array calls return the count with a NULL out or cap 0 and write nothing. Every other out-pointer may be NULL. */
int32_t  qvp_attach_letters(QvpPage*, const uint8_t* bytes, uint32_t len);   /* 0: attached; the bytes are copied */
/* -1: a NULL page or NULL bytes, a file that does not decode, damaged bytes (the layer's own digest differs), the layer
   of another page (page number, quant, path or word count differ), a layer built for other page bytes (the page digest
   differs: the page's paths or word runs are not the ones the layer was built for), a file over 1 MiB, or a page whose
   words share paths. On -1 nothing changes: the page keeps the layer it had, and every pointer and count stays valid. A
   second attach replaces the first, and the rules stay and take the new layer. After a 0, read these again:
   qvp_geometry (its pointers and n_paths), qvp_colors (its pointer and length), qvp_page_info.n_paths,
   qvp_layout_path_groups, a cached draw list (qvp_layout_draw_revision counts up), and any per-path array the host
   sized from n_paths. The pointers qvp_geometry and qvp_colors returned before are invalid. */
uint8_t  qvp_has_letters(const QvpPage*);                                   /* 1 when a layer is attached */
uint32_t qvp_letter_count(const QvpPage*, uint32_t word);                   /* the word's letters */
int      qvp_letter_info(const QvpPage*, uint32_t word, uint32_t letter /* index in the word */, QvpLetterInfo* out);   /* 0 = no such letter */
uint32_t qvp_letter_members(const QvpPage*, uint32_t word, uint32_t letter, QvpLetterMember* out, uint32_t cap);
/* the bodies first, then the marks in text order: by offset, and a mark with no offset last. So the nth mark here is
   the one QVP_SELECTOR_LETTER_MARK n takes. */
int      qvp_path_letter(const QvpPage*, uint32_t path, uint32_t* out_letter, uint32_t* out_at, uint32_t* out_sign);
/* 1: path is a member of a letter (a page path or a piece), or a word-level mark (letter QVP_NONE); the word is the
   path's word in the geometry table. at: its offset, QVP_NONE when none. sign: the sign it draws, or QVP_NONE. 0: a cut path, a path with no letter role (a
   decoration), a path past the table. */
int      qvp_letter_at_offset(const QvpPage*, uint32_t word, uint32_t at, uint32_t* out_letter);
/* the letter that draws the character at that offset (its own or a more_at) or holds a mark at it. 0: no letter has it,
   a word-level mark's offset, QVP_NONE. */
uint32_t qvp_find_letters(const QvpPage*, const QvpLetterQuery*, uint32_t* out /* n × {word, letter} */, uint32_t cap /* pairs */);
/* in word order, then letter order; the query's text and mark filter, its part does not. 0: a NULL query, part > 2,
   or a text that is not a Unicode scalar value (a surrogate, above 0x10FFFF). */

/* hit testing --------------------------------------------------------------------------- */
int      qvp_hit_test(const QvpPage*, float x, float y, const QvpHitOptions* opt /* NULL ok */, QvpHit* out);       /* gap-aware, page units */
int      qvp_hit_test_view(const QvpPage*, float view_x, float view_y, const QvpHitOptions* opt, QvpHit* out);       /* gap-aware, viewport px */
int      qvp_hit_test_exact(const QvpPage*, float x, float y, QvpHit* out);                                /* outline, else box; no gap; page units */
int      qvp_hit_test_exact_view(const QvpPage*, float view_x, float view_y, QvpHit* out);                         /* outline, else box; no gap; viewport px */
int      qvp_hit_test_letter(const QvpPage*, float x, float y, const QvpHitOptions* opt /* NULL ok */, QvpLetterHit* out);   /* the letter or mark under a point, page units */
int      qvp_hit_test_letter_view(const QvpPage*, float view_x, float view_y, const QvpHitOptions* opt, QvpLetterHit* out);   /* the same, viewport px */
/* 0: no layer; or off ink and out of a counter, qvp_hit_test finds no word within opt's max_distance, finds a
   decoration, or finds a word with no letter that has a box. On ink, and in a counter, opt does not act: the hit is
   always found there. Elsewhere max_distance, gap_bias and prefer_exact choose the word, as in qvp_hit_test, and
   max_distance limits the distance to the word, not to the letter. A tap between words gives the nearest letter of
   that word, which can be far: check is_exact, or filter on distance. The hit does not follow the colours: the pieces
   of a cut path are tested whether it draws whole or as its pieces. The view variant takes each word's point back to
   page units through the current layout's placement of that word, printed or reflowed; with no layout the point is in
   page units. */
uint32_t qvp_line_bands(const QvpPage*, QvpLineBand* out, uint32_t cap);
uint32_t qvp_hit_areas(const QvpPage*, float gap_bias /* <0: default */, QvpHitArea* out, uint32_t cap);
uint32_t qvp_hit_areas_view(const QvpPage*, float gap_bias /* <0: default */, QvpHitArea* out, uint32_t cap);   /* the same, in viewport px; a reflowed page's rows */

/* layout -------------------------------------------------------------------------------- */
/* The reader's pan and zoom on top of a layout: a point p in layout px draws at offset + scale·p. The engine owns this
   arithmetic so every platform pinches the same; the host owns only the gesture. */
typedef struct { float scale, offset_x, offset_y; } QvpView;
void     qvp_view_zoom_about(const QvpView*, float focal_x, float focal_y, float factor, float min /* 0 = default */, float max, QvpView* out);
void     qvp_view_pan(const QvpView*, float dx, float dy, QvpView* out);
void     qvp_view_clamp(const QvpView*, float content_w, float content_h, float viewport_w, float viewport_h, QvpView* out);
void     qvp_view_anchor(const QvpPage*, const QvpView*, uint32_t word, float nx, float ny, float to_x, float to_y, float viewport_w, float viewport_h, QvpView* out);  /* hold a word's point on screen across a relayout */
void     qvp_view_to_layout(const QvpPage*, const QvpView*, float vx, float vy, float* out /* x, y */);
int32_t  qvp_view_swipe(float dx, float dy, float vx, float vy);                 /* which way the finger went: +1 right, -1 left, 0 not a swipe */
int32_t  qvp_swipe_pages(float dx, float dy, float vx, float vy);                /* how many pages that turns, in reading order: a mushaf is read right to left */

/* The reader's zoom control: what a pinch does to the page. Stepped reflows onto the page's own zoom steps and is what a
   host gets for free (a zeroed QvpZoom is stepped, on the printed page); continuous reflows to the zoom the fingers ask
   for; magnify scales the printed page and never changes a row. The engine picks the step, lays the page out and holds
   the word under the fingers; the host owns only the gesture. */
typedef struct { uint32_t mode /* 0 stepped, 1 continuous, 2 magnify */, step; float zoom; } QvpZoom;
typedef struct { QvpZoom zoom; QvpView view; uint32_t relaid; } QvpZoomChange;
void     qvp_zoom_mode(QvpPage*, const QvpLayoutSpec*, const QvpZoom*, uint32_t mode, QvpZoom* out);   /* another policy, keeping the size the reader is at */
void     qvp_zoom_pinch(QvpPage*, const QvpLayoutSpec*, const QvpZoom*, const QvpView*, float factor /* against the fingers' distance when they went down */, float focal_x, float focal_y, QvpZoomChange* out);
void     qvp_zoom_to_step(QvpPage*, const QvpLayoutSpec*, const QvpZoom*, uint32_t step /* 0 = the printed page */, const QvpView*, QvpZoomChange* out);
void     qvp_zoom_spec(QvpPage*, const QvpLayoutSpec*, const QvpZoom*, QvpLayoutSpec* out);   /* the spec this control asks for; set out->struct_size first */
void     qvp_zoom_carried(QvpPage*, const QvpLayoutSpec*, const QvpZoom*, QvpZoom* out);   /* the same control on this page: what a page turn keeps */
float    qvp_zoom_at_step(QvpPage*, const QvpLayoutSpec*, uint32_t step);        /* the reflow zoom one step means; 0 = the printed page */
int      qvp_zoom_is_zoomed(const QvpZoom*, const QvpView*, float fit_scale /* 0 = the page is at its fitted size */);   /* has the reader zoomed in, by either road */
uint32_t qvp_sideways_drag(const QvpPage*, const QvpZoom*, const QvpView*, float fit_scale);   /* what a sideways drag means: 0 pan, 1 turn the page */

void     qvp_layout(QvpPage*, const QvpLayoutSpec*, QvpLayout* out);        /* out.lines valid until next call; a refused spec gives a layout of zeros */
int      qvp_layout_current(const QvpPage*, QvpLayout* out);                /* the layout the page already has, without computing one; 0 when it has none */
uint32_t qvp_layout_groups(const QvpPage*, float* out /* n × {dx, dy, kx, ky} */, uint32_t cap);   /* where each group of paths is placed */
uint32_t qvp_layout_repeats(const QvpPage*, float* out /* n × {first_path, n_paths, dx, dy, kx, ky} */, uint32_t cap);   /* paths drawn again elsewhere (a sajdah line over two rows) */
uint32_t qvp_layout_path_groups(const QvpPage*, uint32_t* out, uint32_t cap);    /* the group of every path; empty unless reflowed */
uint32_t qvp_layout_omitted_paths(const QvpPage*, uint32_t* out, uint32_t cap);  /* paths this layout does not draw (sheet furniture and a native surah frame when reflowed) */
uint32_t qvp_layout_draw_list(const QvpPage*, float band_top, float band_bottom /* <= top = the whole page */, uint32_t* out /* n × {path, placement} */, uint32_t cap);   /* everything this layout draws inside a band of it, in drawing order: one loop draws any page */
/* With a letter layer, a cut path whose pieces differ in colour is listed as its pieces, in its place and under its
   placement, and never with them. On a page with a letter layer, this call and qvp_layout_draw_revision apply pending
   rule changes first, as qvp_colors does, so the swap they answer for holds every change made so far. On a page with
   no layer they leave the rules alone: the list does not depend on them. */
uint32_t qvp_layout_draw_revision(const QvpPage*);
/* Counts up, and wraps, when the draw list can change while the layout and the band stay the same: a letter layer is
   attached, or a cut path starts or stops drawing its pieces. It never stays the same when the drawn set changes. It
   can count up with no visible change, such as a second attach of the same layer or a swap outside the band. Colours
   that move leave it alone, and it stays 0 on a page with no layer. Key a cached draw list on it, the layout and the band.
   Per frame, after the rule: qvp_tick, then qvp_colors or qvp_styled_paths, then qvp_layout_draw_revision, then
   qvp_layout_draw_list when the revision, the layout or the band changed. */
/* Which band of the current layout to keep drawn: the whole page when it fits, otherwise two screens around the reader. Its top
   moves in steps (with under 2 px of slack it follows the reader), so a pan inside one step redraws nothing and a pan across
   one moves the band by one step. Pass top and top + height to qvp_layout_draw_list.
   The band is in layout px and sits on the screen at view.offset_y + view.scale·y. The limits are viewport px, since a texture is
   measured on the screen. max_height is the tallest band the host can draw (<= 0: QVP_DEFAULT_MAX_INK_HEIGHT), and no band passes
   it. max_pixels is the pixels the host keeps for one band, width × height (<= 0: no limit); it shrinks the band from two
   screens to no less than one screen, since a shorter band leaves part of the screen with no ink. The page is whole when it fits
   both limits read this way. The one exception: no scale, no viewport height, or a scale, viewport height or view.offset_y
   that is NaN or infinite gives the whole page however tall it is. */
typedef struct { float top, height; } QvpInkBand;
void     qvp_layout_ink_band(const QvpPage*, const QvpView*, float viewport_w, float viewport_h, float max_height, float max_pixels, QvpInkBand* out);
uint32_t qvp_layout_placements(const QvpPage*, float* out /* n × {dx, dy, kx, ky} */, uint32_t cap);   /* what a draw list's `placement` indexes: the groups, then the repeats */
/* Where the current layout put a decoration, as dx, dy, kx, ky like one entry of qvp_layout_placements.
   0, and out4 is left, with no layout, no such decoration, or one a reflow leaves out. */
uint8_t  qvp_decoration_placement(const QvpPage*, uint32_t decoration, float* out4);
uint32_t qvp_layout_row_words(const QvpPage*, uint32_t row, uint32_t* out, uint32_t cap);     /* the words of a reflowed row */
uint32_t qvp_layout_word_row(const QvpPage*, uint32_t word);                    /* the row a word landed on, or QVP_NONE */
float    qvp_reflow_max_zoom(const QvpPage*, const QvpLayoutSpec*);              /* the largest reflow zoom whose rows still hold every word */
uint32_t qvp_zoom_levels(QvpPage*, const QvpLayoutSpec*, const float* nominals, uint32_t n_nominals,
                         float band, float* out, uint32_t n_out);                 /* the zoom each step of a zoom control lands on; returns how many were written */
uint32_t qvp_zoom_steps(QvpPage*, const QvpLayoutSpec*, float* out, uint32_t n_out);  /* the zoom steps this page ships with; a page of another mushaf searches its own */
uint32_t qvp_zoom_level_candidates(QvpPage*, const QvpLayoutSpec*, float nominal, float band, float floor,
                         float* out_zoom, float* out_cost, uint32_t n_out);        /* every zoom the search weighs for one step, with its cost */
float    qvp_layout_line_spacing_to_fill(const QvpPage*, const QvpLayoutSpec*, float max /* <=0 unlimited */);   /* the multiplier that fills the padded viewport */
float    qvp_layout_wasted_fraction(const QvpPage*, const QvpLayoutSpec*);       /* share of the padded viewport left empty at fit-to-width */
float    qvp_layout_printed_height(const QvpPage*, const QvpLayoutSpec*);        /* the page's height at the printed pitch: content_h before fill-height adds leading */
int      qvp_word_bounds_view(const QvpPage*, uint32_t word_index, float out[4]);

/* styles: layered rules, handles undo exactly ------------------------------------------ */
uint32_t qvp_style_add(QvpPage*, int32_t layer, const QvpSelector*, uint32_t rgba, uint32_t transition_ms);   /* → handle (0 = bad selector: an unknown id, QVP_SELECTOR_LETTER with c > 2, QVP_SELECTOR_WORD_CHARS with b > c) */
uint32_t qvp_style_add_letters(QvpPage*, int32_t layer, const QvpLetterQuery*, uint32_t rgba, uint32_t transition_ms);
/* → one handle for one rule that takes the letters the query finds, and the query's part of each. 0: a NULL query,
   part > 2, or a text that is not a Unicode scalar value. The scope resolves to words now; the rest is matched against
   the layer each time the rules run, so with no layer the rule selects nothing until one is attached, and it takes a
   second layer too. */
uint32_t qvp_style_add_target(QvpPage*, int32_t layer, const QvpTarget*, uint32_t rgba, uint32_t transition_ms);
uint32_t qvp_style_remove(QvpPage*, uint32_t handle);                       /* rules removed */
uint32_t qvp_style_recolor(QvpPage*, uint32_t handle, uint32_t rgba, uint32_t transition_ms);
void     qvp_style_clear(QvpPage*);
void     qvp_style_clear_layer(QvpPage*, int32_t layer);
void     qvp_style_default_color(QvpPage*, uint32_t rgba);
uint32_t qvp_style_hide(QvpPage*, const QvpSelector*);                            /* alpha-0 rule on the top layer */
uint32_t qvp_theme(QvpPage*, const QvpTheme*);                              /* one handle for the whole theme */
uint32_t qvp_style_handles(const QvpPage*, uint32_t* out, uint32_t cap);

/* clock & display list ------------------------------------------------------------------ */
uint8_t  qvp_tick(QvpPage*, double now_ms);                                 /* 1 while animating: keep drawing frames */
/* The rule: after a change of rules or state (a style, a theme, a highlight, a mask, a reveal), call qvp_tick
   with the time now before any call that reads colours, styled paths, the draw revision or the draw list. Those calls
   apply a pending change at the time of the last tick, so a transition read first starts at that earlier time, and it
   can be over before the next tick shows it. qvp_tick applies the change at its own time, and the fade is seen whole. */
const uint32_t* qvp_colors(QvpPage*);                                       /* n_paths colours (current, mid-transition), a letter layer's pieces included; valid until qvp_attach_letters returns 0 */
uint32_t qvp_styled_paths(QvpPage*, uint32_t* out_pairs, uint32_t cap);          /* (path, colour) pairs ≠ default ink; leaves out what the draw list cannot hold now: a cut path drawn as its pieces, a piece whose path is drawn whole */
uint32_t qvp_color_of(QvpPage*, uint32_t path);

/* highlights: ink and/or animated bands ------------------------------------------------- */
uint32_t qvp_highlight_add(QvpPage*, const QvpTarget*, const QvpHighlightStyle* /* NULL = default band */);   /* → handle */
uint8_t  qvp_highlight_move(QvpPage*, uint32_t handle, const QvpTarget*);     /* band slides, ink fades */
uint8_t  qvp_highlight_restyle(QvpPage*, uint32_t handle, const QvpHighlightStyle*);
uint8_t  qvp_highlight_remove(QvpPage*, uint32_t handle);                       /* fades out over transition_ms */
void     qvp_highlight_clear(QvpPage*);
uint32_t qvp_highlight_handles(const QvpPage*, uint32_t* out, uint32_t cap);
uint32_t qvp_highlight_words(const QvpPage*, uint32_t handle, uint32_t* out, uint32_t cap);
uint32_t qvp_highlight_boxes_view(const QvpPage*, QvpBox* out, uint32_t cap);   /* viewport px; draw each id as ONE nonzero path, behind the ink */
uint32_t qvp_word_bands(const QvpPage*, const uint32_t* words, uint32_t n, uint8_t height, float pad_x, float pad_y, QvpBox* out, uint32_t cap);
uint32_t qvp_word_bands_view(const QvpPage*, const uint32_t* words, uint32_t n, uint8_t height, float pad_x, float pad_y, QvpBox* out, uint32_t cap);  /* the same, in viewport px */

/* selection (whole-word ranges) --------------------------------------------------------- */
void     qvp_select(QvpPage*, uint32_t anchor, uint32_t focus);             /* QVP_NONE clears */
/* The band that follows the selection: from this call on, qvp_select draws it, moves it and takes it away.
   NULL takes the band off. 0 for a style with no size, and nothing changes. */
uint8_t  qvp_selection_band(QvpPage*, const QvpHighlightStyle* style);
uint32_t qvp_selection(const QvpPage*, uint32_t* out, uint32_t cap);
void     qvp_selection_text(const QvpPage*, uint8_t standard, uint8_t signs, uint8_t include_citation, QvpStr* out);   /* standard and signs as qvp_text */

/* memorisation -------------------------------------------------------------------------- */
void     qvp_mask(QvpPage*, const QvpTarget*, uint8_t mode);
void     qvp_mask_from(QvpPage*, uint32_t word_index, uint8_t mode);
void     qvp_mask_options(QvpPage*, uint32_t block_color, float pad_x, float pad_y, float radius, uint8_t reverse);
void     qvp_mask_transition(QvpPage*, uint32_t transition_ms);                        /* hide fade; 0 = instant; reset by qvp_mask_remove */
uint32_t qvp_unmask_next(QvpPage*, uint32_t n);
uint32_t qvp_mask_back(QvpPage*, uint32_t n);
uint8_t  qvp_unmask_word(QvpPage*, uint32_t word_index);
uint8_t  qvp_mask_word(QvpPage*, uint32_t word_index);
void     qvp_unmask_all(QvpPage*);
void     qvp_mask_all(QvpPage*);
void     qvp_mask_remove(QvpPage*);
uint32_t qvp_mask_hidden(const QvpPage*, uint32_t* out, uint32_t cap);
uint32_t qvp_mask_words(const QvpPage*, uint32_t* out, uint32_t cap);
uint32_t qvp_mask_boxes_view(const QvpPage*, QvpBox* out, uint32_t cap);       /* block/blur boxes, viewport px */
uint32_t qvp_reveal_start(QvpPage*, uint32_t lit, uint8_t by_ayah, uint32_t grey, uint32_t ink, uint8_t ayah_marks, uint32_t transition_ms); /* → steps */
uint8_t  qvp_reveal_goto(QvpPage*, int64_t at);                            /* -1 = nothing lit yet */
int64_t  qvp_reveal_position(const QvpPage*);                                    /* -2 = no reveal running */
uint32_t qvp_reveal_step_count(const QvpPage*);
int64_t  qvp_reveal_step_of(const QvpPage*, uint32_t word_index);
void     qvp_reveal_stop(QvpPage*);

/* crop ---------------------------------------------------------------------------------- */
int      qvp_crop_bounds(const QvpPage*, const QvpTarget*, float pad, uint8_t keep_ayah_marks, QvpCropBounds* out);
int      qvp_crop_svg(QvpPage*, const QvpTarget*, float pad, uint8_t keep_ayah_marks, uint32_t background, QvpStr* out);   /* a cut path drawn as its pieces writes its pieces */

/* dress: another mushaf's ornaments (ornaments.qvo from the converter) ------------------- */
QvpOrnaments* qvp_ornaments_load(const uint8_t* bytes, size_t len);   /* NULL on error; the bytes are copied */
/* Add the ornaments of another file to a set, at any time: the small files of one mushaf, one kind
   each, or a style's opening-<style>.qvo. An ornament the set has already, of the same kind and style,
   is left as it is. No ornament and no outline of the set changes its number. A page or passage that
   wears the set keeps what it wears, and takes the new ornaments when it is dressed again. Strings the
   set gave before are good until this call. Run it beside no other call on the same set; pages that
   wear it can be drawn on other threads meanwhile. 0 and a reason in qvp_last_error when the bytes are
   no ornament file, and the set then stays as it was. */
int       qvp_ornaments_add(QvpOrnaments*, const uint8_t* bytes, size_t len);
void      qvp_ornaments_free(QvpOrnaments*);
uint32_t  qvp_ornament_count(const QvpOrnaments*);
int       qvp_ornament_info(const QvpOrnaments*, uint32_t i, QvpOrnament* out);                    /* 0 = no such ornament */
int32_t   qvp_ornament_find(const QvpOrnaments*, uint32_t kind, const uint8_t* style, uint32_t len);  /* -1 = none of that kind in that style */
uint32_t qvp_ornament_style_count(const QvpOrnaments*);
int      qvp_ornament_style(const QvpOrnaments*, uint32_t i, QvpOrnamentStyle* out);   /* 0 = no such style */
/* Name one style's ayah mark, surah header, page frame and margin frame in a spec filled by
   qvp_dress_spec_default, leaving the rest of it. 0 for a style the set does not hold. */
int      qvp_dress_spec_style(const QvpOrnaments*, const uint8_t* style, uint32_t len, QvpDressSpec* spec);
int       qvp_ornament_part(const QvpOrnaments*, uint32_t i, uint32_t part, QvpOrnamentPart* out);
int       qvp_dress(QvpPage*, const QvpOrnaments*, const QvpDressSpec*);   /* 0 = refused: an index out of range or of another kind, a band with no slot, a frame with no pieces, or nothing asked for; replaces any previous dress */
void      qvp_undress(QvpPage*);
int       qvp_dress_info(const QvpPage*, QvpDressInfo* out);               /* 0 = not dressed */
void      qvp_dress_draw_list(const QvpPage*, QvpDressDraws* out);         /* in drawing order: paint it BEHIND the page ink; valid until the next dress, undress or layout */
int       qvp_dress_outline(const QvpPage*, uint32_t number, QvpOutline* out);   /* the path of a draw's outline; valid as long as the draw list; 0 = no draw of this page names it */
/* A number is one outline for as long as its QvpOrnaments is loaded, on every page and passage that wears it. Make a native
   path of it once, keep it under its number and give every page that wears the set the same one. A border's outlines get
   new numbers when its sides get other counts of repeats, and a margin frame's when it gets another height, so a host that
   keeps paths drops old ones at some limit. */
uint32_t  qvp_dress_labels(const QvpPage*, QvpPageLabel* out, uint32_t cap);     /* the labels of the page, from the top down */

/* tajweed: a printed mushaf's colour scheme (draws/<scheme>.qtd of @quran.ws/tajweed-schemes) */
/* Optional, as the letter layer is: the rules take letters, so they select nothing until the page has its layer. */
QvpTajweed* qvp_tajweed_load(const uint8_t* bytes, size_t len);   /* NULL on error; the bytes are copied; share it between pages */
void      qvp_tajweed_free(QvpTajweed*);
void      qvp_tajweed_header(const QvpTajweed*, QvpStr* out);     /* JSON: the scheme, the text its offsets count in, the classes with labels and colours, the legend */
uint32_t  qvp_tajweed_class_count(const QvpTajweed*);
uint32_t  qvp_tajweed_class_color(const QvpTajweed*, uint32_t class_index);   /* 0xRRGGBBAA; 0 = no such class */
uint8_t  qvp_tajweed_info(const QvpTajweed*, QvpTajweedInfo* out);
uint8_t  qvp_tajweed_class(const QvpTajweed*, uint32_t class_index, QvpTajweedClass* out);
uint8_t  qvp_tajweed_legend(const QvpTajweed*, uint32_t entry, QvpTajweedLegend* out);
uint32_t qvp_tajweed_legend_classes(const QvpTajweed*, uint32_t entry, uint32_t* out, uint32_t cap);
/* The texts of a scheme by language; of = QVP_TAJWEED_*. Returns how many languages the text has, and writes
   language k and its text when k is below that. */
uint32_t qvp_tajweed_text(const QvpTajweed*, uint8_t of, uint32_t index, uint32_t k, QvpStr* out_language, QvpStr* out_text);
uint32_t  qvp_tajweed_class_at(const QvpPage*, const QvpTajweed*, uint32_t word, uint32_t at);   /* the class that colours character `at` of a word's text, or QVP_NONE */
uint32_t  qvp_style_add_tajweed(QvpPage*, int32_t layer, const QvpTajweed*, uint32_t class_index /* QVP_NONE = every class */,
                                uint32_t rgba /* 0 = each class's own colour */, uint32_t transition_ms);
/* → one handle for the scheme's colours on this page; 0 for a class the scheme lacks. qvp_style_remove takes it back,
   qvp_style_recolor gives it one colour. A word finds its colours by its surah, ayah and word number. */

/* atlas (cross-page lookup; atlas.qva from the converter) -------------------------------- */
QvpAtlas* qvp_atlas_load(const uint8_t* bytes, size_t len);
void      qvp_atlas_free(QvpAtlas*);
int32_t   qvp_atlas_page_of(const QvpAtlas*, uint32_t surah, uint32_t ayah);
int       qvp_atlas_page_range(const QvpAtlas*, uint32_t page, uint16_t out[4]);
uint32_t  qvp_atlas_page_count(const QvpAtlas*);
uint32_t  qvp_atlas_surah_count(const QvpAtlas*);
/* qvp_page_label, then the surahs and the juz of the page's running head, the surahs by their names
 * in the atlas: "Mushaf page 42, Surah Baqarah, Juz 3". A null atlas, or one that names none of the
 * page's surahs, gives the label of qvp_page_label. */
uint8_t   qvp_page_label_with_atlas(const QvpPage*, const QvpAtlas*, uint8_t language, QvpStr* out);
int       qvp_atlas_surah(const QvpAtlas*, uint32_t number, QvpAtlasSurah* out);
int       qvp_atlas_surah_at(const QvpAtlas*, uint32_t i, QvpAtlasSurah* out);
int       qvp_atlas_division(const QvpAtlas*, uint8_t division /* QVP_DIVISION_* */, uint32_t number, QvpAtlasRubuAlHizb* out);
int32_t   qvp_atlas_division_of(const QvpAtlas*, uint8_t division, uint32_t surah, uint32_t ayah);
int       qvp_atlas_pages_of_juz(const QvpAtlas*, uint32_t number, uint16_t out[2]);
uint32_t  qvp_atlas_search_surahs(const QvpAtlas*, const uint8_t* text, uint32_t len, uint16_t* out, uint32_t cap);
void      qvp_atlas_json(const QvpAtlas*, QvpStr* out);

/* passage ------------------------------------------------------------------------------- */
/* A contiguous range of complete ayahs, laid out on rows of a given width from the outlines of their
   pages. Each word carries its signs: a medallion and a sajdah sign go with the word that closes their
   ayah, a division mark with the word that it opens, and a sajdah line with the words under it.
   Load copies what it needs, so the pages can be freed after it. Lengths are layout px. A draw entry
   names a page number and a path index: draw that path with that page's geometry, a point (x, y) at
   scale·(kx·x + dx), scale·(ky·y + dy), with the layout's scale. The getters read the last layout. */
enum { QVP_ALIGN_RIGHT = 0, QVP_ALIGN_CENTER, QVP_ALIGN_JUSTIFIED };   /* justified: every row but the last reaches both edges; what is left over is split between the sides */
typedef struct { uint32_t struct_size; float width /* <= 0: one row, as wide as the passage */, scale /* layout px per page unit */, line_spacing /* >= 1 */, padding;
                 uint8_t align /* QVP_ALIGN_* */, keep_ayah_mark /* after a cut, the last ayah's medallion follows the ellipsis */,
                 omit_ayah_marks /* no medallions, and no room kept for them: qvp_passage_load_ayah_mark draws one alone */, _pad[1];
                 uint32_t max_rows /* 0 = every row */; float ellipsis_width /* room the host needs for its ellipsis */;
                 float max_stretch /* how far a justified row's gaps may open, times the usual air between words: 0 = the default, negative = no cap */; } QvpPassageSpec;
typedef struct { float width, height, scale, line_spacing /* page units */; uint32_t n_rows, n_words, n_ayahs, n_draws;
                 uint8_t is_truncated, _pad[3]; float ellipsis_x0, ellipsis_y0, ellipsis_x1, ellipsis_y1; /* after a cut: from the last row's top to its baseline */ } QvpPassageLayout;
typedef struct { float x0, y0, x1, y1, baseline; } QvpPassageRow;
typedef struct { uint16_t surah, ayah, word, page; uint32_t row; float x0, y0, x1, y1 /* the word and its signs */,
                 word_x0, word_y0, word_x1, word_y1 /* the word alone: no ayah medallion */; } QvpPassageWord;
typedef struct { uint16_t surah, ayah; float x0, y0, x1, y1; } QvpPassageAyah;                            /* the ayahs with a word shown */
QvpPassage* qvp_passage_load(const QvpPage* const* pages, uint32_t n_pages, uint32_t surah, uint32_t from, uint32_t to);   /* NULL: an ayah missing or incomplete, a page repeated, over 4096 words, over the measuring budget */
QvpPassage* qvp_passage_load_basmalah(const QvpPage* const* pages, uint32_t n_pages, uint32_t surah);   /* the basmalah printed above a surah, on one row; no ayahs, no words. NULL: surah 1 or 9, not on the pages, a page repeated */
QvpPassage* qvp_passage_load_ayah_mark(const QvpPage* const* pages, uint32_t n_pages, uint32_t surah, uint32_t ayah);   /* the medallion that closes an ayah, on one row; no ayahs, no words */
/* It sits on the baseline of the line its ayah ends on and has its page's line spacing, so at the scale of the ayah's layout
   it has the size it has after the ayah's last word. It is the page's printed medallion, or the design qvp_passage_dress puts
   on it. NULL: the medallion is not on the pages, a page repeated. */
void     qvp_passage_free(QvpPassage*);
uint32_t qvp_passage_ayah_count(const QvpPassage*);
void     qvp_passage_ayah_text(const QvpPassage*, uint32_t index, QvpStr* out);         /* the page's own word texts; empty outside the range */
float    qvp_passage_line_spacing(const QvpPassage*);                                    /* the printed line spacing of the first word, page units: scale = px per line / this */
int      qvp_passage_layout(QvpPassage*, const QvpPassageSpec*, QvpPassageLayout* out);   /* 0: the spec is out of range */
uint32_t qvp_passage_rows(const QvpPassage*, QvpPassageRow* out, uint32_t cap);
uint32_t qvp_passage_words(const QvpPassage*, QvpPassageWord* out, uint32_t cap);      /* the words shown, in reading order */
uint32_t qvp_passage_ayahs(const QvpPassage*, QvpPassageAyah* out, uint32_t cap);
uint32_t qvp_passage_draw_list(const QvpPassage*, uint32_t* out /* n × {page, path, placement} */, uint32_t cap);   /* in drawing order */
uint32_t qvp_passage_styled_draw_list(const QvpPassage*, const QvpPage* const* pages, uint32_t n_pages, uint32_t* out /* n × {page, path, placement} */, uint32_t cap);
/* The draw list as the pages style it now. With a letter layer, a cut path whose pieces differ in colour on its page is listed
   as its pieces, in its place and under its placement, as qvp_layout_draw_list lists them. Draw each path in its page's colour
   (qvp_colors) to show a letter coloured on its own. Pass the pages the passage was loaded from. Each page with a layer applies
   its pending rule changes first. A draw whose page is not given is listed as qvp_passage_draw_list has it; a NULL page is
   skipped. A host that keeps the list keys it on the layout and on each page's qvp_layout_draw_revision. */
uint32_t qvp_passage_placements(const QvpPassage*, float* out /* n × {dx, dy, kx, ky} */, uint32_t cap);
int      qvp_passage_dress(QvpPassage*, const QvpOrnaments*, const QvpDressSpec*);   /* 0 = refused: ayah_mark QVP_NONE, out of range or of another kind, a design over the measuring budget, or a NULL set or spec; the passage is then undressed */
void     qvp_passage_undress(QvpPassage*);
void     qvp_passage_dress_draw_list(const QvpPassage*, QvpDressDraws* out);     /* the last layout's medallions; paint them BEHIND the ink; valid until the next layout, dress, undress or free */
int      qvp_passage_dress_outline(const QvpPassage*, uint32_t number, QvpOutline* out);   /* the path of a draw's outline, numbered as qvp_dress_outline numbers it */
/* The ayah medallion of another mushaf, as qvp_dress puts it on a page. Only the medallion of the spec is used: ayah_mark,
   ayah_mark_scale, the QVP_LINE_ART_AYAH_MARK bit, dark and the colours; the rest is ignored, so the spec a page takes works.
   Each design goes on its printed ring as on the page. The ring leaves the draw lists and the numeral
   stays, on top. The layout makes room for every outline the design can draw, in colour or as line art, so line art moves
   no row break. The medallion after a cut and qvp_passage_load_ayah_mark's medallion are dressed too. A change of dress
   drops the layout: call qvp_passage_layout again. The draw list is qvp_dress_draw_list's; each draw's placement indexes
   qvp_passage_placements, and its transform goes into the page units of its medallion's page. */

/* names --------------------------------------------------------------------------------- */
/* The name tables the engine owns; ids run from 0, 255 is "unknown". A wrapper reads names from
   here and never carries a table of its own. */
enum { QVP_NAMES_MARK = 0, QVP_NAMES_KIND, QVP_NAMES_FAMILY, QVP_NAMES_CATEGORY, QVP_NAMES_DECORATION, QVP_NAMES_DIVISION, QVP_NAMES_PLACE };
uint32_t qvp_name_count(uint8_t table);
void     qvp_name(uint8_t table, uint8_t id, QvpStr* out);                 /* empty outside the table */
uint8_t  qvp_name_id(uint8_t table, const uint8_t* s, uint32_t len);       /* 255 = not in the table */
/* A colour string: #rgb, #rgba, #rrggbb or #rrggbbaa. → 0 = not a colour (out is left), 1 = a colour that states its
   alpha, 2 = an opaque colour that states none, so a host that was given an alpha beside it applies that one. */
int      qvp_color_parse(const uint8_t* s, uint32_t len, uint32_t* out_rgba);
/* A target string: page, 2:255, 2:255:3, 2:255-257, line:7, surah:2. → 0 = not a target, 1 = out is a target, 2 = a word
   key: out->a, b and c are the surah, the ayah and the word, for qvp_find_word. */
int      qvp_target_parse(const uint8_t* s, uint32_t len, QvpTarget* out);
void     qvp_mark_name(uint8_t mark, QvpStr* out);
void     qvp_family_name(uint8_t f, QvpStr* out);
void     qvp_kind_name(uint8_t k, QvpStr* out);
void     qvp_category_name(uint8_t c, QvpStr* out);
uint8_t  qvp_mark_from_name(const uint8_t* s, uint32_t len);
uint8_t  qvp_mark_category(uint8_t mark);
void     qvp_version(QvpStr* out);                                         /* the engine version, e.g. "0.2.0" */
uint32_t qvp_format_version(void);                                         /* the page format version the engine reads */
const char* qvp_engine_name(void);

/* the defaults of the option structs (see Conventions). Each writes as far as out->struct_size goes and returns 1;
   0, with nothing written, for a NULL out or a struct_size below the struct at 1.0. A layout spec still needs your
   viewport, a dress spec your ornaments. */
int      qvp_hit_options_default(QvpHitOptions* out);
int      qvp_layout_spec_default(QvpLayoutSpec* out);
int      qvp_highlight_style_default(QvpHighlightStyle* out);
int      qvp_passage_spec_default(QvpPassageSpec* out);
int      qvp_dress_spec_default(QvpDressSpec* out);

#ifdef __cplusplus
}
#endif
#endif
