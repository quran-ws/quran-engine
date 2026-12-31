package ws.quran.qvp

import android.graphics.RectF
import kotlin.math.roundToInt

/** Constants mirroring qvp.h. Colours everywhere are 0xRRGGBBAA (see [QvpColor]). */
object QvpKind { const val BODY = 0; const val MARK = 1; const val AYAH_NUMBER = 2; const val AYAH_MARK_ORNAMENT = 3; const val HEADER_INK = 4; const val ORNAMENT = 5; const val PAGE_NUMBER = 6; const val RUNNING_HEAD = 7; const val OTHER = 255 }
/** The mark families (QVP_FAMILY_*) that a theme colours as one. */
object QvpFamily { const val NONE = 0; const val DIACRITIC = 1; const val TANWIN = 2; const val DOTS = 3; const val WAQF = 4; const val SIFR = 5; const val SAJDAH = 6; const val READING_SIGN = 7 }
/** The mark categories (QVP_CATEGORY_*). [QvpEngine.markCategory] gives a mark's. */
object QvpCategory { const val NONE = 0; const val HARAKAH = 1; const val TANWIN = 2; const val LETTER_DOT = 3; const val ORTHOGRAPHIC = 4; const val DABT = 5; const val WAQF = 6; const val READING_SIGN = 7; const val STANDALONE = 8 }
/** The decoration kinds (QVP_DECORATION_*): the page's ornaments and furniture. */
object QvpDecorationKind { const val AYAH_MARK = 0; const val SURAH_NAME = 1; const val BASMALAH = 2; const val DIVISION_MARK = 3; const val SAJDAH_MARK = 4; const val PAGE_NUMBER = 5; const val RUNNING_HEAD = 6; const val OTHER = 255 }
/** The style layers (QVP_LAYER_*). A rule on a higher layer wins over one below it. */
object QvpLayer { const val BASE = 0; const val THEME = 10; const val HIGHLIGHT = 50; const val SELECTION = 60; const val TOP = 100 }
/** What a sign written beside a word is (QVP_SIGN_*), in the order of the codes. */
enum class QvpSignKind { DIVISION, WAQF, SAJDAH, SAJDAH_LINE }

/** On which side of its word a sign is written. */
enum class QvpSignSide { BEFORE, AFTER }

/** A sign written beside a word ([QvpPage.wordSigns]); [sign] is its character. */
data class QvpSign(val kind: QvpSignKind, val side: QvpSignSide, val sign: String)

/** The sign a path draws ([QvpPage.pathSign]): [index] as [QvpPage.wordSigns] counts them. */
data class QvpPathSign(val word: Int, val index: Int)
/** How a search matches a word: it contains the query, equals it, or starts with it. */
enum class SearchMode(val id: Int) { INCLUDES(0), EXACT(1), PREFIX(2) }
/** What a highlight paints: the words' ink, a band behind them, or both. */
enum class HighlightMode(val id: Int) { INK(0), BAND(1), BOTH(2) }
/** How tall a highlight band is: the printed line spacing, or the words' ink. */
enum class BandHeight(val id: Int) { LINE_SPACING(0), INK(1) }
/** How a mask covers a word: it hides the ink, or draws a block or a blur over it. */
enum class MaskMode(val id: Int) { HIDE(0), BLOCK(1), BLUR(2) }
/** The divisions of the mushaf (QVP_DIVISION_*). */
enum class Division(val id: Int) { JUZ(0), HIZB(1), NISF(2), RUBU_AL_HIZB(3) }

/** The defaults every wrapper shares (QVP_DEFAULT_* in qvp.h; the parity check compares them). Colours 0xRRGGBBAA. */
object QvpDefaults {
    const val INK = 0x231f20ff.toInt(); const val HIGHLIGHT_INK = 0x1a73e8ff.toInt(); const val HIGHLIGHT_BAND = 0xd6a3264d.toInt()
    const val HIGHLIGHT_PAD_X = 1.2f; const val HIGHLIGHT_PAD_Y = 0f; const val HIGHLIGHT_SEAM = 0.25f
    const val SELECTION_BAND = 0x2d6fd640; const val SELECTION_PAD_X = 0.6f; const val GAP_BIAS = 0.6f; const val TAP_DISTANCE = 6f
    const val GRID_LINES = 15; const val ASPECT_SLACK = 1.15f
    const val MASK_BLOCK = 0xd9d4c8ff.toInt(); const val MASK_PAD = 0.6f; const val MASK_RADIUS = 0.8f
    const val REVEAL_LIT = 1; const val REVEAL_GREY = 0xc9c4b8ff.toInt(); const val CROP_PAD = 2f
    const val AYAH_MARK_SCALE_SCAN = 1.5f; const val BORDER_GAP = 12f; const val BORDER_GAP_Y = 1f
    // the reader's pinch and swipe: the engine's own limits, which every platform holds to
    const val MIN_ZOOM = 0.5f; const val MAX_ZOOM = 12f; const val ZOOMED_THRESHOLD = 1.02f
    const val SWIPE_AXIS_RATIO = 1.5f; const val SWIPE_DISTANCE = 40f; const val SWIPE_VELOCITY = 500f
    const val ZOOM_SNAP_HYSTERESIS = 0.03f; const val ZOOM_QUANTUM = 0.01f
    const val REFLOW_RELAX = 0.5f; const val REFLOW_MAX_STRETCH = 2f
    /** The tallest band of ink a view draws at once, in viewport px: what [QvpPage.layoutInkBand] holds a band to by default. */
    const val MAX_INK_HEIGHT = 4096f
    /** How long a view takes to fade the surround of an enlarged page out, and back, and the ink
     * the text has at the start of it. */
    const val SURROUND_FADE_MS = 220; const val SURROUND_FADE_INK = 0.4f

    /** Every default by its camelCase name, for a host that reads the table whole (the React Native
     * module's constants). Member references only: the numbers live above, where the parity check
     * reads them, and [TypesTest] checks that no constant is missing here. */
    val all: Map<String, Number> = mapOf(
        "ink" to INK, "highlightInk" to HIGHLIGHT_INK, "highlightBand" to HIGHLIGHT_BAND,
        "highlightPadX" to HIGHLIGHT_PAD_X, "highlightPadY" to HIGHLIGHT_PAD_Y, "highlightSeam" to HIGHLIGHT_SEAM,
        "selectionBand" to SELECTION_BAND, "selectionPadX" to SELECTION_PAD_X, "gapBias" to GAP_BIAS, "tapDistance" to TAP_DISTANCE,
        "gridLines" to GRID_LINES, "aspectSlack" to ASPECT_SLACK,
        "maskBlock" to MASK_BLOCK, "maskPad" to MASK_PAD, "maskRadius" to MASK_RADIUS,
        "revealLit" to REVEAL_LIT, "revealGrey" to REVEAL_GREY, "cropPad" to CROP_PAD,
        "ayahMarkScaleScan" to AYAH_MARK_SCALE_SCAN, "borderGap" to BORDER_GAP, "borderGapY" to BORDER_GAP_Y,
        "minZoom" to MIN_ZOOM, "maxZoom" to MAX_ZOOM, "zoomedThreshold" to ZOOMED_THRESHOLD,
        "swipeAxisRatio" to SWIPE_AXIS_RATIO, "swipeDistance" to SWIPE_DISTANCE, "swipeVelocity" to SWIPE_VELOCITY,
        "zoomSnapHysteresis" to ZOOM_SNAP_HYSTERESIS, "zoomQuantum" to ZOOM_QUANTUM,
        "reflowRelax" to REFLOW_RELAX, "reflowMaxStretch" to REFLOW_MAX_STRETCH, "maxInkHeight" to MAX_INK_HEIGHT,
        "surroundFadeMs" to SURROUND_FADE_MS.toFloat(), "surroundFadeInk" to SURROUND_FADE_INK)

    /** [all] as the decimals the header states, for a bridge that carries doubles. A `Float` widened
     * with `toDouble()` arrives as 0.6000000238418579, so it goes through its shortest decimal
     * string instead; a colour is unsigned 0xRRGGBBAA. */
    val decimal: Map<String, Double> = all.mapValues { (_, v) ->
        when (v) { is Float -> v.toString().toDouble(); is Int -> (v.toLong() and 0xffffffffL).toDouble(); else -> v.toDouble() }
    }
}

/** A mark id by its name, from the engine. Throws [IllegalArgumentException] for a name it does not have. */
fun markId(name: String): Int = QvpEngine.markFromName(name).also {
    require(it != UNKNOWN_MARK || name == "unknown") { "no mark is called '$name'" }
}
private const val UNKNOWN_MARK = 255

/** 0xRRGGBBAA ↔ Android ARGB. */
object QvpColor {
    /** Convert 0xRRGGBBAA to an Android ARGB colour. */
    fun argb(rgba: Int): Int = (rgba shl 24) or (rgba ushr 8)
    /** Convert an Android ARGB colour to 0xRRGGBBAA. */
    fun rgba(argb: Int): Int = (argb shl 8) or (argb ushr 24)
    /** 0..1 → 0..255, rounded to the nearest step, as in every wrapper. NaN and out-of-range values clamp
     * first, so a bad alpha is 0 or 255, never a throw. */
    fun alpha8(alpha: Float): Int = ((if (alpha.isNaN()) 0f else alpha.coerceIn(0f, 1f)) * 255f).roundToInt()
    /** '#rgb', '#rgba', '#rrggbb' or '#rrggbbaa' → 0xRRGGBBAA; [alpha] applies to the forms without one.
     * Throws [IllegalArgumentException] for any other string. */
    fun parse(hex: String, alpha: Float = 1f): Int {
        val read = QvpNative.colorParse(hex)
        require(read >= 0) { "bad colour '$hex': '#rgb', '#rgba', '#rrggbb' or '#rrggbbaa'" }
        val rgba = read.toInt()
        return if (read shr 32 != 0L) rgba else withAlpha(rgba, alpha)
    }
    /** Replace the alpha of a 0xRRGGBBAA colour with [alpha], 0 to 1. */
    fun withAlpha(rgba: Int, alpha: Float): Int = (rgba and 0xffffff00.toInt()) or alpha8(alpha)
}

/** What a style rule applies to (mirrors Sel in web/qvp.js). */
class Selector private constructor(internal val arr: IntArray) {
    companion object {
        /** Every path of the page. */
        fun page() = Selector(intArrayOf(0, 0, 0, 0))
        /** One path, by its index on the page. */
        fun path(i: Int) = Selector(intArrayOf(1, i, 0, 0))
        /** The nth path of a word, counting from 0. */
        fun wordPath(w: Int, nth: Int) = Selector(intArrayOf(2, w, nth, 0))
        /** nth mark of the word (0-based, marks only) */
        fun wordMark(w: Int, nth: Int) = Selector(intArrayOf(3, w, nth, 0))
        /** The nth mark of a word that has this name, counting from 0. */
        fun wordMarkNamed(w: Int, mark: String, nth: Int = 0) = Selector(intArrayOf(4, w, markId(mark), nth))
        /** The letters of a word, without its marks. */
        fun wordBody(w: Int) = Selector(intArrayOf(5, w, 0, 0))
        /** Every mark of a word. */
        fun wordMarks(w: Int) = Selector(intArrayOf(6, w, 0, 0))
        /** Every path of a word. */
        fun word(w: Int) = Selector(intArrayOf(7, w, 0, 0))
        /** Every path of the words of an ayah, by surah and ayah number. */
        fun ayah(s: Int, a: Int) = Selector(intArrayOf(8, s, a, 0))
        /** Every path on a printed line, by its number from 1. */
        fun line(n: Int) = Selector(intArrayOf(9, n, 0, 0))
        /** Every mark of one kind, by its name. */
        fun mark(mark: String) = Selector(intArrayOf(10, markId(mark), 0, 0))
        /** Every mark of one kind, by its id. */
        fun mark(id: Int) = Selector(intArrayOf(10, id, 0, 0))
        /** Every mark of a category ([QvpCategory]). */
        fun category(c: Int) = Selector(intArrayOf(11, c, 0, 0))
        /** Every mark of a family ([QvpFamily]). */
        fun family(f: Int) = Selector(intArrayOf(12, f, 0, 0))
        /** Every path of a kind ([QvpKind]). */
        fun kind(k: Int) = Selector(intArrayOf(13, k, 0, 0))
        /** Every path of the decorations of a kind ([QvpDecorationKind]). */
        fun decoration(k: Int) = Selector(intArrayOf(14, k, 0, 0))
        /** Every path of one decoration, by its index on the page. */
        fun decorationIndex(i: Int) = Selector(intArrayOf(15, i, 0, 0))
        /** A letter of word [w], by its index in the word, and which [part] of it ([QvpLetterPart]).
         * The letter selectors read the letter layer ([QvpPage.attachLetters]). With no layer they
         * select nothing, and the rule takes the layer when it comes. */
        fun letter(w: Int, letter: Int, part: Int = QvpLetterPart.ALL) = Selector(intArrayOf(16, w, letter, part))
        /** The nth mark of a letter, in text order, counting from 0. Dots count; a body never does. */
        fun letterMark(w: Int, letter: Int, nth: Int) = Selector(intArrayOf(17, w, letter, nth))
        /** Every member of a letter whose path has this mark, by its name. A body that the page
         * stores as a mark counts too. */
        fun letterMarkNamed(w: Int, letter: Int, mark: String) = letterMarkNamed(w, letter, markId(mark))
        /** The same, by the mark's id. 0 selects nothing. */
        fun letterMarkNamed(w: Int, letter: Int, markId: Int) = Selector(intArrayOf(18, w, letter, markId))
        /** The paths that draw sign [index] of a word, as [QvpPage.wordSigns] counts them. */
        fun wordSign(word: Int, index: Int) = Selector(intArrayOf(20, word, index, 0))
        /** The ink of the characters of its `text` [from] to [to] of word [w], both included, by
         * code-point offset. A word-level mark counts. [from] after [to] is a bad selector. */
        fun wordChars(w: Int, from: Int, to: Int) = Selector(intArrayOf(19, w, from, to))
    }
}

/** What part of a letter a selector or a query takes (QVP_LETTER_PART_*). [BODY_AND_DOTS] is
 * every member at the letter's own offset, the same paths as [Selector.wordChars] of that
 * offset; [MARKS] is every other member. */
object QvpLetterPart { const val ALL = 0; const val BODY_AND_DOTS = 1; const val MARKS = 2 }

/** One path of a letter: a page path, or a piece cut from a joined outline ([isCut]), at an
 * index past the page's own paths. [at] is its code-point offset in the word's `text`, -1
 * when it has none. [mark] is the mark id of the path and [markName] its name; body ink has 0
 * and the name "". */
data class QvpLetterMember(val path: Int, val at: Int, val mark: Int, val markName: String, val isBody: Boolean, val isCut: Boolean) {
    internal companion object {
        /** The members from the bridge's record, 5 ints each: path, at, mark, isBody, isCut. */
        fun list(v: IntArray, name: (Int) -> String): List<QvpLetterMember> = List(v.size / 5) { k ->
            val o = k * 5
            QvpLetterMember(v[o], v[o + 1], v[o + 2], name(v[o + 2]), v[o + 3] != 0, v[o + 4] != 0)
        }
    }
}

/**
 * One letter of a word, from the letter layer. [index] is the letter's index in its word, [at]
 * its code-point offset in the word's `text`, [text] its character and [codePoint] the
 * same as a number. [moreAt] is the first other offset its body draws (a tatweel), -1 when
 * none, and [nMoreAt] counts them. The box is in page units: the union of its members' boxes.
 * [hasInk] is false when no member has an outline. [members] holds the bodies first, then the
 * marks in text order, as the engine gives them; [marks] holds the marks alone, so `marks[n]`
 * is the path [Selector.letterMark] `n` takes.
 */
data class QvpLetter(val word: Int, val index: Int, val at: Int, val codePoint: Int, val text: String, val moreAt: Int, val nMoreAt: Int,
                     val nMembers: Int, val nMarks: Int, val x0: Float, val y0: Float, val x1: Float, val y1: Float, val hasInk: Boolean,
                     val members: List<QvpLetterMember>) {
    /** The members that are not body, dots included, in text order. */
    val marks: List<QvpLetterMember> = members.filter { !it.isBody }

    internal companion object {
        /** The letter from the bridge's record, 13 ints: word, index, at, text, nMembers, nMarks,
         * moreAt, nMoreAt, x0, y0, x1, y1 (float bits), hasInk; and its members. */
        fun of(v: IntArray, members: List<QvpLetterMember>): QvpLetter =
            QvpLetter(v[0], v[1], v[2], v[3], String(Character.toChars(v[3])), v[6], v[7], v[4], v[5],
                      Float.fromBits(v[8]), Float.fromBits(v[9]), Float.fromBits(v[10]), Float.fromBits(v[11]), v[12] != 0, members)
    }
}

/** What role a path has in the letter layer ([QvpPage.pathLetter]): the letter's index in the
 * path's word, -1 for a word-level mark, the path's offset, -1 when none, and the index among
 * the word's signs that it draws, -1 when none. */
data class QvpPathLetter(val letter: Int, val at: Int, val sign: Int)

/**
 * The letter under a point ([QvpPage.hitTestLetter]). [letter] is its index in [word], -1 for a
 * word-level mark. [isExact] is true when the point is on ink; then [distance] is 0. A near hit
 * names the letter's first body member as [path], and [distance] is the distance to the
 * letter's box in page units. [at] is the offset of the path hit or of the letter, -1 when none.
 * [mark] is the mark id of the path hit and [markName] its name. [isBody] is true when the path
 * is a body member of its letter.
 */
data class QvpLetterHit(val word: Int, val letter: Int, val path: Int, val at: Int, val line: Int, val sign: Int, val distance: Float,
                        val mark: Int, val markName: String, val isExact: Boolean, val isBody: Boolean) {
    internal companion object {
        /** The hit from the bridge's record, 9 ints: word, letter, path, at, line, distance (float
         * bits), mark, isExact, isBody. */
        fun of(v: IntArray, name: (Int) -> String): QvpLetterHit =
            QvpLetterHit(v[0], v[1], v[2], v[3], v[4], v[5], Float.fromBits(v[6]), v[7], name(v[7]), v[8] != 0, v[9] != 0)
    }
}

/**
 * Letters by what they are ([QvpPage.findLetters], [QvpPage.styleLetters]). [scope] is the words
 * to look in. [text] is the letter's character, "" for any letter, and [codePoint] the same as
 * a number, 0 for any letter. [mark] is a mark id that one of the letter's members must carry,
 * 0 for any. [part] ([QvpLetterPart]) is what of each letter a rule takes; it does not filter
 * [QvpPage.findLetters].
 */
data class QvpLetterQuery(val scope: Target = Target.page(), val codePoint: Int = 0, val mark: Int = 0, val part: Int = QvpLetterPart.ALL) {
    /** A query by the letter's character: [text] is one Unicode scalar, or "" for any letter.
     * Anything else throws an [IllegalArgumentException], as a bad target does. */
    constructor(scope: Target = Target.page(), text: String, mark: Int = 0, part: Int = QvpLetterPart.ALL) :
        this(scope, letterCodePoint(text), mark, part)

    /** The letter's character: [codePoint] as a string, "" for 0 and for a number that is no
     * code point. The engine refuses a query whose code point is no Unicode scalar. */
    val text: String get() = if (codePoint == 0 || !Character.isValidCodePoint(codePoint)) "" else String(Character.toChars(codePoint))

    /** The record the bridge reads: {text, mark, part}, then the scope's target record. */
    internal fun ints(): IntArray = intArrayOf(codePoint, mark, part) + scope.arr

    companion object {
        /** A query by a character and a mark name: [text] is one Unicode scalar, null or "" for
         * any letter; [mark] a mark name, null for any. A [text] of more than one character
         * throws an [IllegalArgumentException]. */
        fun of(scope: Target = Target.page(), text: String? = null, mark: String? = null, part: Int = QvpLetterPart.ALL) =
            QvpLetterQuery(scope, text ?: "", mark?.let { markId(it) } ?: 0, part)
    }
}

/** The code point of a letter query's [text]: one Unicode scalar, or 0 for "". */
internal fun letterCodePoint(text: String): Int {
    if (text.isEmpty()) return 0
    val cp = text.codePointAt(0)
    require(Character.charCount(cp) == text.length && cp !in SURROGATES) { "a letter query's text is one character, not \"$text\"" }
    return cp
}
private val SURROGATES = 0xD800..0xDFFF

/** What resolves to a word list (mirrors T in web/qvp.js). Strings: "page", "2:255", "2:255:3", "2:255-257", "line:7", "surah:2". */
class Target private constructor(internal val arr: IntArray) {
    companion object {
        /** Every word of the page. */
        fun page() = Target(intArrayOf(0, 0, 0, 0))
        /** One word, by its index on the page. */
        fun word(i: Int) = Target(intArrayOf(1, i, 0, 0))
        /** A list of words, by their indices on the page. */
        fun words(ws: IntArray) = Target(intArrayOf(2, 0, 0, 0) + ws)
        /** A list of words, by their indices on the page. */
        fun words(ws: List<Int>) = words(ws.toIntArray())
        /** The words of an ayah on this page, by surah and ayah number. */
        fun ayah(s: Int, a: Int) = Target(intArrayOf(3, s, a, 0))
        /** The words of the ayahs [a] to [b] of a surah on this page. */
        fun ayahRange(s: Int, a: Int, b: Int) = Target(intArrayOf(4, s, a, b))
        /** The words of a printed line, by its number from 1. */
        fun line(n: Int) = Target(intArrayOf(5, n, 0, 0))
        /** The words of a surah on this page. */
        fun surah(s: Int) = Target(intArrayOf(6, s, 0, 0))
        /** The words from index [a] to index [b], both included, in either order. */
        fun range(a: Int, b: Int) = Target(intArrayOf(7, a, b, 0))
        /** parse a string key; word keys need the page to resolve, see [QvpPage.target].
         * Throws [IllegalArgumentException] for a string that names no target. */
        fun parse(s: String, page: QvpPage? = null): Target {
            val t = requireNotNull(QvpNative.targetParse(s)) { "bad target $s" }
            if (t[0] != 2) return Target(intArrayOf(t[1], t[2], t[3], t[4]))
            val i = page?.findWord(t[2], t[3], t[4]) ?: -1
            return if (i >= 0) word(i) else words(IntArray(0))
        }
    }
}

/** One word of the page. The box is in page units; [ayahIndex] and [lineIndex] index the page's records. */
data class QvpWord(val index: Int, val surah: Int, val ayah: Int, val word: Int, val line: Int, val ayahIndex: Int, val lineIndex: Int,
                   val x0: Float, val y0: Float, val x1: Float, val y1: Float, val text: String, val firstPath: Int, val nPaths: Int) {
    val wordKey get() = "$surah:$ayah:$word"
    val ayahKey get() = "$surah:$ayah"
}
/** The part of one ayah that is on this page: [fragment] of [fragments], with its words and its box in page units. */
data class QvpAyah(val index: Int, val surah: Int, val ayah: Int, val fragment: Int, val fragments: Int, val flags: Int, val rubuAlHizb: Int, val firstWord: Int, val nWords: Int,
                   val ayahMarkDecoration: Int, val x0: Float, val y0: Float, val x1: Float, val y1: Float)
/** One printed line: its words, its box, and its band, in page units. */
data class QvpLine(val index: Int, val lineNumber: Int, val isHeader: Boolean, val firstWord: Int, val nWords: Int, val x0: Float, val y0: Float, val x1: Float, val y1: Float,
                   val bandY0: Float, val bandY1: Float, val center: Float)
/** One decoration of the page: an ayah mark, a surah name, a basmalah or other furniture. The box is in page units. */
data class QvpDecoration(val index: Int, val decoration: Int, val surah: Int, val ayah: Int, val line: Int, val x0: Float, val y0: Float, val x1: Float, val y1: Float,
                         val text: String, val firstPath: Int, val nPaths: Int)
/** The one hit shape for every hit test; the exact variants report distance 0. `isExact` is true only when the point is inside an outline. Indices are -1 when absent. */
data class QvpHit(val word: Int, val path: Int, val decoration: Int, val line: Int, val sign: Int, val distance: Float, val isExact: Boolean)
/** How a gap-aware hit test resolves a point: the farthest distance (0 for no bound), the gap bias, and whether an exact hit wins. */
data class QvpHitOptions(val maxDistance: Float = 0f, val gapBias: Float = QvpDefaults.GAP_BIAS, val preferExact: Boolean = true)
/** One rectangle to draw: its line and corner radius, and for a highlight or mask box the id it belongs to and its colour (0xRRGGBBAA). A word band from [QvpPage.wordBands] or `wordBandsView` has id 0 and colour 0. [QvpPage.wordBands] gives it in page units, and the calls that end in `View` give it in viewport px. */
data class QvpBox(val id: Int, val line: Int, val x0: Float, val y0: Float, val x1: Float, val y1: Float, val color: Int, val radius: Float)
/** The gap-aware rectangle of one word, with the box of its ink: in page units from [QvpPage.hitAreas], in viewport px from [QvpPage.hitAreasView]. */
data class QvpHitArea(val word: Int, val line: Int, val x0: Float, val y0: Float, val x1: Float, val y1: Float, val inkX0: Float, val inkY0: Float, val inkX1: Float, val inkY1: Float)
/** The vertical band of one line, and its ink, in page units. */
data class QvpLineBand(val line: Int, val lineNumber: Int, val y0: Float, val y1: Float, val mid: Float, val inkY0: Float, val inkY1: Float)
/** How a reflowed row fills the width. */
enum class QvpFill(val id: Int) { RAGGED(0), JUSTIFIED(1), CENTERED(2) }
/** How a reflow breaks the words onto rows. */
enum class QvpBreaks(val id: Int) { GREEDY(0), EVEN(1), FITTED(2), PRINTED(3) }
/** Where the air between two reflowed words comes from: the print, or one width for every gap. */
enum class QvpGapMode(val id: Int) { PRINTED(0), UNIFORM(1) }

/** Ask for a reflowed page: the same page width with bigger ink, so fewer words fit a row and the
 * rest move down. [zoom] is the ink size as a multiple of fit-to-width; 1 is the printed page.
 * Every other field has a default the engine picked and a reader never needs to change. */
data class QvpReflowSpec(val zoom: Float, val fill: QvpFill = QvpFill.CENTERED, val breaks: QvpBreaks = QvpBreaks.FITTED,
                         val gaps: QvpGapMode = QvpGapMode.UNIFORM, val wordGap: Float = 1f,
                         val relax: Float = QvpDefaults.REFLOW_RELAX, val maxStretch: Float = QvpDefaults.REFLOW_MAX_STRETCH)

/** Ask for a layout of the page in a viewport, lengths in viewport px. Spacing only opens up: `lineSpacing` < 1 is clamped by the engine. `gridLines` 0 = the page's own grid. */
data class QvpLayoutSpec(val viewportW: Float, val viewportH: Float, val padTop: Float = 0f, val padBottom: Float = 0f, val padLeft: Float = 0f, val padRight: Float = 0f,
                         val lineSpacing: Float = 1f, val fillHeight: Boolean = false, val gridLines: Int = 0,
                         /** Printed side margins to cut, page units (0 = keep). */ val cropLeft: Float = 0f, val cropRight: Float = 0f,
                         /** The page inside the padding is never wider than its height there·pageW/pageH·slack (0 = no bound). */ val maxAspectSlack: Float = 0f,
                         /** Break the words onto rows of the page's own width; null lays it out as printed. */ val reflow: QvpReflowSpec? = null,
                         /** How big a banner (surah name, basmalah) may get as the reader zooms in, as a multiple of
                          * its printed size. 0 = uncapped (it grows until it fills the row); 1 = held at the print.
                          * It lives here, not on [reflow], because a host that pinches never builds a reflow spec —
                          * the zoom control does, from this one. */
                         val bannerZoom: Float = 0f,
                         /** Draw source-native frames around surah names on the printed page. Reflow stays frameless. */
                         val surahHeaderFrames: Boolean = true,
                         /** Keep a dressed page's border and labels when the reader enlarges it. By default an enlarged
                          * page leaves them out and the text takes the whole width. */
                         val keepSurround: Boolean = false) {
    internal fun floats(): FloatArray {
        val base = floatArrayOf(viewportW, viewportH, padTop, padBottom, padLeft, padRight, lineSpacing, if (fillHeight) 1f else 0f, gridLines.toFloat(), cropLeft, cropRight, maxAspectSlack)
        val r = reflow
        // The reflow slots are always written, with the engine's own defaults where there is no
        // reflow spec (zoom 0 = the printed page, 255 = "ask the engine"), so a knob that
        // outlives the reflow — bannerZoom — reaches the engine on a printed page too.
        return base + floatArrayOf(r?.zoom ?: 0f, (r?.fill?.id ?: 255).toFloat(), (r?.breaks?.id ?: 255).toFloat(),
                                   (r?.gaps?.id ?: 1).toFloat(), r?.wordGap ?: 1f, r?.maxStretch ?: 0f, r?.relax ?: -1f, bannerZoom,
                                   if (surahHeaderFrames) 1f else 0f, if (keepSurround) 1f else 0f)
    }
}

/** What a pinch does to the page. */
enum class QvpZoomMode(val id: Int) { STEPPED(0), CONTINUOUS(1), MAGNIFY(2) }
/** Where the reader's zoom control stands. The default is what a page opens on: stepped, printed. */
data class QvpZoom(val mode: QvpZoomMode = QvpZoomMode.STEPPED, val step: Int = 0, val zoom: Float = 1f) {
    internal fun floats() = floatArrayOf(mode.id.toFloat(), step.toFloat(), zoom)
    internal companion object {
        fun of(v: FloatArray) = QvpZoom(QvpZoomMode.entries.firstOrNull { it.id == v[0].toInt() } ?: QvpZoomMode.STEPPED, v[1].toInt(), v[2])
    }
}
/** Pan and zoom over a laid-out page: a point p draws at offset + scale·p. */
data class QvpView(val scale: Float = 1f, val offsetX: Float = 0f, val offsetY: Float = 0f) {
    internal fun floats() = floatArrayOf(scale, offsetX, offsetY)
    internal companion object { fun of(v: FloatArray) = QvpView(v[0], v[1], v[2]) }
}
/** [QvpPage.layoutInkBand]: the band of the layout a host keeps drawn, in layout px. It sits on the
 * screen at `view.offsetY + view.scale·y`. */
data class QvpInkBand(val top: Float, val height: Float)
/** What a gesture produced: the control to keep, the view to draw with, and whether the page was
 * laid out again under it. */
data class QvpZoomChange(val zoom: QvpZoom, val view: QvpView, val relaid: Boolean)
/** What a sideways drag on a page means. */
enum class QvpSideways { PAN, TURN_PAGE }
/** One drawing of one path: the path, and which of the layout's placements it goes under. */
data class QvpDraw(val path: Int, val placement: Int)
/** Where one group of paths is placed: a point p is drawn at (kx·p.x + dx, ky·p.y + dy), page units. */
data class QvpPlacement(val dx: Float, val dy: Float, val kx: Float, val ky: Float) {
    companion object { val IDENTITY = QvpPlacement(0f, 0f, 1f, 1f) }
}
/** The grid a page is laid out inside: the mushaf's line count and the printed line spacing (page units). */
data class QvpGrid(val nLines: Int, val lineSpacing: Float)
/** Page → viewport. On a printed page, viewX = offsetX + x*scale ; viewY = offsetY + (y + lineDy[line])*scale, except on an opening page in a
 *  page frame, whose lines are bigger too: there [QvpPage.layoutPlacements]`[line]` maps a line. A reflowed
 *  page ([reflowed]) moves words, not lines, so [lineDy] places no path there: draw through [QvpPage.layoutDrawList] and
 *  [QvpPage.layoutPlacements], and ask [QvpPage.wordBoundsView] where a word is. [lineDy] and the slots then hold the rows.
 *  Draw at fitX + fitScale*viewX, fitY + fitScale*viewY, and put the host's pan and zoom on top. On a printed page
 *  [fitScale] shrinks the content to fit both the viewport width and height (never above 1), and the content is centred.
 *  On a reflowed page [fitScale] is 1 and the host scrolls: the content is centred across the viewport, and its top is at
 *  the top of the viewport. A page border and the labels around it are part of the content ([QvpPage.dress]). */
class QvpLayout(val scale: Float, val offsetX: Float, val offsetY: Float, val contentW: Float, val contentH: Float, val lineSpacing: Float, val lineDy: FloatArray, val slotTop: FloatArray, val slotBottom: FloatArray,
                val fitScale: Float = 1f, val fitX: Float = 0f, val fitY: Float = 0f,
                /** True when this layout broke the words onto rows of its own, and how many it made. */
                val reflowed: Boolean = false, val rows: Int = 0)
/** How a highlight looks. Colours are 0xRRGGBBAA, the paddings and radius page units, and [transitionMs] the fade time. */
data class QvpHighlightStyle(val mode: HighlightMode = HighlightMode.BAND, val ink: Int = QvpDefaults.HIGHLIGHT_INK, val band: Int = QvpDefaults.HIGHLIGHT_BAND, val height: BandHeight = BandHeight.LINE_SPACING,
                             val padX: Float = QvpDefaults.HIGHLIGHT_PAD_X, val padY: Float = QvpDefaults.HIGHLIGHT_PAD_Y, val radius: Float = 0f, val seam: Float = QvpDefaults.HIGHLIGHT_SEAM, val transitionMs: Int = 0, val layer: Int = QvpLayer.HIGHLIGHT) {
    internal fun ints() = intArrayOf(mode.id, height.id, ink, band, transitionMs, layer)
    internal fun floats() = floatArrayOf(padX, padY, radius, seam)
}
/** Colours with alpha 0 (or null) leave that colour alone. */
data class QvpTheme(val ink: Int? = null, val diacritics: Int? = null, val dots: Int? = null, val waqf: Int? = null, val sifr: Int? = null, val ayahMark: Int? = null, val ayahNumber: Int? = null,
                    val surahHeader: Int? = null, val marks: Map<String, Int> = emptyMap(), val transitionMs: Int = 0)
/** One surah with text on the page: its ayah count, its banner and basmalah flags, its place and its names. */
data class QvpSurah(val number: Int, val ayahCount: Int, val hasSurahHeader: Boolean, val hasBasmalah: Boolean, val place: String, val surahHeaderDecoration: Int, val arabic: String, val latin: String, val english: String)
/** A division that starts on this page, and the ayah and line it starts at. */
data class QvpDivision(val division: Division, val number: Int, val surah: Int, val ayah: Int, val line: Int, val ayahIndex: Int)
/** A surah heading: the box a frame fills, and the title ink inside it. */
data class QvpSurahHeader(
    val decoration: Int, val surah: Int, val line: Int,
    val x0: Float, val y0: Float, val x1: Float, val y1: Float,
    val titleX0: Float, val titleY0: Float, val titleX1: Float, val titleY1: Float,
)

/** One ayah-mark medallion: its centre and radius, and its ornament and numeral paths. The centre and radius are in page units from [QvpPage.ayahMarks], in viewport px from [QvpPage.ayahMarksView]. */
data class QvpAyahMark(val decoration: Int, val surah: Int, val ayah: Int, val line: Int, val cx: Float, val cy: Float, val r: Float, val ornamentPath: Int, val ayahNumberPath: Int)
/** One drawn hizb rosette, with the division numbers it marks. */
data class QvpRosette(val decoration: Int, val surah: Int, val ayah: Int, val juz: Int, val hizb: Int, val nisf: Int, val rubuAlHizb: Int, val rubuAlHizbInHizb: Int)
/** One sajdah sign on the page, and the ayah it belongs to. */
data class QvpSajdah(val decoration: Int, val surah: Int, val ayah: Int, val signPath: Int)
/** One search match. [isLooseMatch] is true when only the loose pass found it, and a UI should say so. */
data class QvpMatch(val word: Int, val index: Int, val isLooseMatch: Boolean, val wordKey: String, val text: String)
/** The crop rectangle of a target in page units, and how many words it holds. */
data class QvpCropBounds(val x0: Float, val y0: Float, val x1: Float, val y1: Float, val nWords: Int, val ayahMarkDecoration: Int)
/** One surah of the atlas: the page it starts on, its ayah count, its place and its names. */
data class QvpAtlasSurah(val number: Int, val page: Int, val ayahCount: Int, val place: String, val arabic: String, val latin: String, val english: String)
/** Where a division starts: the ayah and the page. */
data class QvpAtlasRubuAlHizb(val rubuAlHizb: Int, val surah: Int, val ayah: Int, val page: Int) { val ayahKey get() = "$surah:$ayah" }

// ── passage ──
/** Where the rows of a passage start. */
enum class QvpPassageAlign(val id: Int) {
    /** At the right edge, as Arabic text starts. */
    RIGHT(0),
    /** In the middle of the width. */
    CENTER(1),
    /** Across the width: every row but the last opens its word gaps until it reaches both edges,
     * never past [QvpPassageSpec.maxStretch]. What is left over is split between the two sides,
     * so the last row, a one-word row and a capped row are centred. */
    JUSTIFIED(2),
}
/** What a layout of a passage asks for. Lengths are layout px. The defaults put the passage on
 * one row at the printed size. */
data class QvpPassageSpec(
    /** The width of the rows. Zero or less puts the whole passage on one row, as wide as it is. */
    val width: Float = 0f,
    /** Layout px per page unit. It shrinks only when one word and its signs are wider than the
     * rows. To size a passage by its printed line, divide by [QvpPassage.lineSpacing]. */
    val scale: Float = 1f,
    /** The distance between two rows' baselines, as a multiple of the printed one. At least 1. */
    val lineSpacing: Float = 1f,
    /** The empty margin on every side. */
    val padding: Float = 2f,
    /** Where each row starts. */
    val align: QvpPassageAlign = QvpPassageAlign.RIGHT,
    /** The most rows to show. Zero shows every row. */
    val maxRows: Int = 0,
    /** After a cut, place the medallion of the passage's last ayah after the ellipsis. */
    val keepAyahMark: Boolean = false,
    /** The width that the host needs for its ellipsis after a cut. */
    val ellipsisWidth: Float = 0f,
    /** How far a justified row's gaps may open, as a multiple of the passage's usual air between
     * two words. A negative value lifts the cap. */
    val maxStretch: Float = QvpDefaults.REFLOW_MAX_STRETCH,
    /** Lay the words out with no ayah medallions, and no room kept for them. A division mark and
     * a sajdah sign stay. [QvpPassage.ayahMark] gives the medallion of an ayah alone. */
    val omitAyahMarks: Boolean = false,
) {
    internal fun floats() = floatArrayOf(width, scale, lineSpacing, padding, align.id.toFloat(), if (keepAyahMark) 1f else 0f,
                                         maxRows.toFloat(), ellipsisWidth, maxStretch, if (omitAyahMarks) 1f else 0f)
}
/** One row of a laid-out passage, in layout px: the box of its ink, and the height its words sit on. */
data class QvpPassageRow(val x0: Float, val y0: Float, val x1: Float, val y1: Float, val baseline: Float)
/** One word of a laid-out passage with the signs that go with it, in layout px: its key, the page it
 * is printed on, the row it is on (from 0), the box of the word and its signs, and the box of the word
 * alone ([wordX0] to [wordY1]), which leaves out the signs: the word that closes an ayah leaves its
 * medallion out. */
data class QvpPassageWord(val surah: Int, val ayah: Int, val word: Int, val page: Int, val row: Int,
                          val x0: Float, val y0: Float, val x1: Float, val y1: Float,
                          val wordX0: Float, val wordY0: Float, val wordX1: Float, val wordY1: Float) {
    val wordKey get() = "$surah:$ayah:$word"
}
/** The bounds of one ayah that a layout shows, in layout px: the ayah, and the box of its shown words. */
data class QvpPassageAyah(val surah: Int, val ayah: Int, val x0: Float, val y0: Float, val x1: Float, val y1: Float)
/** One ayah of a passage, with its text from the page's own word records. */
data class QvpPassageText(val surah: Int, val ayah: Int, val text: String)
/** One path that a passage layout draws: its page, its index on that page (draw it with that page's
 * [QvpPage.path]), and which of [QvpPassageLayout.placements] it goes under. */
data class QvpPassageDraw(val page: Int, val path: Int, val placement: Int)
/** A laid-out passage. A point (x, y) of a path draws at `scale · (kx · x + dx), scale · (ky · y + dy)`
 * under the path's placement. [width] and [height] include the padding. [lineSpacing] is the distance
 * between two rows' baselines, in page units, before a row moves down for its ink. */
class QvpPassageLayout(
    val width: Float, val height: Float, val scale: Float, val lineSpacing: Float,
    /** The rows, top to bottom. */
    val rows: List<QvpPassageRow>,
    /** The words shown, in reading order. */
    val words: List<QvpPassageWord>,
    /** The ayahs with at least one word shown. */
    val ayahs: List<QvpPassageAyah>,
    /** Every path to draw, in drawing order. */
    val draws: List<QvpPassageDraw>,
    /** What [QvpPassageDraw.placement] indexes. */
    val placements: List<QvpPlacement>,
    /** The layout shows fewer words than the passage has. */
    val isTruncated: Boolean,
    /** Where the host draws its ellipsis after a cut, from the last row's top to its baseline. Null
     * when nothing was cut. */
    val ellipsis: RectF?,
    /** A dressed passage's medallions ([QvpPassage.dress]): paint them behind the ink, each under
     * the placement its [QvpOrnamentDraw.placement] indexes. Empty when undressed. */
    val ornaments: List<QvpOrnamentDraw> = emptyList(),
)

/** The language of a text the engine writes for a reader (QVP_LANGUAGE_*). */
enum class QvpLanguage(val id: Int) { ENGLISH(0), ARABIC(1) }

// ── dress: another mushaf's ornaments, and the labels around the text ──
/** What an ornament replaces, or for a lettering the labels it draws (QVP_ORNAMENT_*). */
enum class QvpOrnamentKind(val id: Int) {
    AYAH_MARK(0), SURAH_HEADER(1), PAGE_FRAME(2), MARGIN_FRAME(3), LETTERING(4),
    /** The decorated frame of the two opening pages, from a file of its own: see [QvpOrnaments.add]. */
    OPENING_FRAME(5);
    /** The QVP_LINE_ART_* bit of this kind. A lettering has none. */
    internal val lineArtBit: Int get() = if (this == LETTERING || this == OPENING_FRAME) 0 else 1 shl id
}
/** Where an ornament's artwork came from (QVP_LINEAGE_*): a scan of a print, a font, or the publisher's own outlines. */
enum class QvpLineage(val id: Int) { SCAN(0), FONT(1), VECTOR(2) }
/** What an ornament may be published under. Read it before you publish a page that wears it. */
data class QvpLicence(val id: String, val status: String, val redistributable: Boolean, val attribution: String)
/** One printed colour of an ornament's design. [color] is 0xRRGGBBAA; alpha 0 is a slot the design
 * leaves open. A [stroke] part is the design's line art. */
data class QvpOrnamentPart(val index: Int, val color: Int, val stroke: Boolean, val name: String)

/** Which ornament a dress takes for one kind: an ornament of the set, its index, a style name (the
 * ornament of that kind in that mushaf), or [None]. */
sealed interface QvpOrnamentRef {
    /** An ornament of the set, by its index. */
    data class Index(val index: Int) : QvpOrnamentRef
    /** The ornament of this kind in a style, by the style's name. */
    data class Style(val style: String) : QvpOrnamentRef
    /** No ornament of this kind, even when the spec names a style. */
    data object None : QvpOrnamentRef
}

/** One ornament of a set: a medallion, a band, a border, a margin frame or a lettering. [hasPlaques]
 * is true for a border that holds the labels inside itself. */
data class QvpOrnament(val index: Int, val kind: QvpOrnamentKind, val lineage: QvpLineage, val style: String, val riwayah: String,
                       val hasPlaques: Boolean, val licence: QvpLicence, val parts: List<QvpOrnamentPart>) : QvpOrnamentRef

/** One mushaf or font of a set, with the ornament it has of each kind, or null. The letterings are no
 * part of a style: [QvpOrnaments.ofKind] lists them. */
data class QvpOrnamentStyle(val style: String, val riwayah: String, val lineage: QvpLineage,
                            val ayahMark: QvpOrnament?, val surahHeader: QvpOrnament?, val pageFrame: QvpOrnament?,
                            val marginFrame: QvpOrnament?)

/** Repaint one part of one ornament: [color] is 0xRRGGBBAA. */
data class QvpPartColor(val ornament: Int, val part: Int, val color: Int)

/** The labels a dress can show around the text (QVP_LABELS_*). [JUZ] is the hizb in a mushaf that
 * names hizbs. */
enum class QvpDressLabel(val id: Int) { SURAH_NAME(0), SURAH_NUMBER(1), JUZ(2), PAGE_NUMBER(3), MARGIN_MARK(4) }

/**
 * What a dress asks for. A border and labels are part of the page: its layout holds them inside the
 * padding, and fits, fills and scrolls with them as it does without.
 *
 * [style] names a mushaf and takes its medallion, band, border and margin frame together.
 * [ayahMark], [surahHeader], [pageFrame] and [marginFrame] override the style for their kind; null
 * keeps the style's.
 *
 * [labels] are the labels around the text. They work with a border and without one, and pages 1 and
 * 2 show none, as in print. A margin mark stands in the [marginFrame], and without one in the plain
 * medallion of the lettering. [lettering] is what the labels are drawn in: null takes the lettering
 * printed with the border, or the worn mushaf's, or the one of `hafs-kfgqpc-1441`, or the first by style id.
 *
 * [gap] is the air between the text and the border, the same on all four sides, and [bandGap] how
 * far a surah band stays inside the text column on each side, both in page units.
 *
 * [ayahMarkScale] sizes the medallion against the printed ring: 0 takes the design's own
 * ([QvpDefaults.AYAH_MARK_SCALE_SCAN] for a scan, 1 for a font). [pageFrameScale] sizes the border
 * against the printed proportion. The pattern scales as a whole, so a bigger border has fewer
 * flowers along each side, and nothing is stretched. 0 is the printed proportion, but no more than
 * a narrow screen has room for. [labelScale] sizes the labels outside a border and the margin frame
 * against the print's; 0 is 1.
 *
 * [atBinding] says that the page is one of an open mushaf: it stands at the binding, on the left of an
 * odd page and on the right of an even one. The room for the margin marks, and what a border leaves
 * blank beside itself, are then on the outer side of every page, with a mark or without one, so the
 * text keeps its place as the reader turns the pages. Otherwise a page stands in the middle of its room.
 *
 * [lineArt] draws those kinds as line art, their constant-width strokes alone, in the page's ink.
 * [dark] says that the page is dark: every colour of a design keeps its hue, its pen lines turn
 * light, its pale tints dark, and its strong colours take a middle lightness.
 *
 * [colors] repaints parts, and the colours are used as they are. Every part left out keeps the
 * design's own. A lettering has two parts: 0 is the labels, in the page's ink, and 1 the plain
 * medallion of a margin mark, in a tint of the colour the border is mostly painted in.
 */
data class QvpDressSpec(
    val style: String? = null,
    val ayahMark: QvpOrnamentRef? = null,
    val surahHeader: QvpOrnamentRef? = null,
    val pageFrame: QvpOrnamentRef? = null,
    val marginFrame: QvpOrnamentRef? = null,
    val lettering: QvpOrnamentRef? = null,
    val labels: Set<QvpDressLabel> = emptySet(),
    val gap: Float = QvpDefaults.BORDER_GAP,
    val bandGap: Float = 0f,
    val ayahMarkScale: Float = 0f,
    val pageFrameScale: Float = 0f,
    val labelScale: Float = 0f,
    val atBinding: Boolean = false,
    val lineArt: Set<QvpOrnamentKind> = emptySet(),
    val dark: Boolean = false,
    val colors: List<QvpPartColor> = emptyList(),
    /** The air above and below the text, in page units. 0 takes the default, and a negative value is none. */
    val gapY: Float = 0f,
) {
    /** The choices record of the bridge, for [set]: a style name is resolved here, before the spec
     * goes to the engine. A name the set does not have, or an index below zero, becomes an index
     * no set holds, so the engine refuses the whole dress; a style that lacks one kind leaves
     * that kind off. */
    internal fun choices(set: QvpOrnaments) = intArrayOf(
        indexOf(set, QvpOrnamentKind.AYAH_MARK), indexOf(set, QvpOrnamentKind.SURAH_HEADER), indexOf(set, QvpOrnamentKind.PAGE_FRAME),
        indexOf(set, QvpOrnamentKind.MARGIN_FRAME), indexOf(set, QvpOrnamentKind.LETTERING), labelBits(), lineArtBits(), if (dark) 1 else 0,
        if (atBinding) 1 else 0)
    /** The sizes record of the bridge. */
    internal fun sizes() = floatArrayOf(gap, bandGap, ayahMarkScale, pageFrameScale, labelScale, gapY)
    /** The QVP_LABELS_* bits of [labels]. */
    internal fun labelBits(): Int = labels.fold(0) { m, l -> m or (1 shl l.id) }
    /** The QVP_LINE_ART_* bits of [lineArt]. */
    internal fun lineArtBits(): Int = lineArt.fold(0) { m, k -> m or k.lineArtBit }
    internal fun colorTriples(): IntArray? =
        if (colors.isEmpty()) null else IntArray(colors.size * 3) { k -> colors[k / 3].let { c -> when (k % 3) { 0 -> c.ornament; 1 -> c.part; else -> c.color } } }
    /** An index no set holds (QVP_NONE - 1). */
    private val WRONG: Int get() = -2
    /** The index of the ornament of [kind] this spec takes from [set], or -1, QVP_NONE as the bridge
     * passes it. The style takes four kinds together; a lettering is chosen by itself. */
    private fun indexOf(set: QvpOrnaments, kind: QvpOrnamentKind): Int {
        val whole = style?.let { QvpOrnamentRef.Style(it) }
        val ref = when (kind) {
            QvpOrnamentKind.AYAH_MARK -> ayahMark ?: whole
            QvpOrnamentKind.SURAH_HEADER -> surahHeader ?: whole
            QvpOrnamentKind.PAGE_FRAME -> pageFrame ?: whole
            QvpOrnamentKind.MARGIN_FRAME -> marginFrame ?: whole
            QvpOrnamentKind.LETTERING -> lettering
            QvpOrnamentKind.OPENING_FRAME -> null // the page frame of its style brings it
        }
        if (kind == QvpOrnamentKind.AYAH_MARK && style != null &&
            QvpOrnamentKind.entries.none { it != QvpOrnamentKind.LETTERING && set.find(it, style) != null }) return WRONG
        return when (ref) {
            null, QvpOrnamentRef.None -> -1
            is QvpOrnament -> ref.index
            is QvpOrnamentRef.Index -> if (ref.index < 0) WRONG else ref.index
            is QvpOrnamentRef.Style -> set.find(kind, ref.style)?.index ?: if (ref === whole) -1 else WRONG
        }
    }
    companion object {
        /** Every label. */
        val ALL_LABELS: Set<QvpDressLabel> = QvpDressLabel.entries.toSet()
        /** Every kind that has line art, as line art. */
        val ALL_LINE_ART: Set<QvpOrnamentKind> = QvpOrnamentKind.entries.filter { it.lineArtBit != 0 }.toSet()
    }
}

/** A box in page units: x, y, width, height. */
data class QvpViewBox(val x: Float, val y: Float, val width: Float, val height: Float)

/**
 * What a dress put on the page. The four ornament indices are null for a kind left as printed, and
 * [lettering] is null when the page shows no label. [ayahMarks] and [surahHeaders] count the
 * medallions and the bands placed, [frameRepeats] the repeats of the border, [labels] the labels
 * shown and [draws] the draws of the display list.
 *
 * [revision] counts up when what the ornament layer shows can have changed: a new dress, a layout
 * that differs from the one before it, or a new page ink, which the labels and the line art take.
 * Cache a raster of the layer on it. [viewBox] is the page box in page units, the border and the
 * room for the labels included.
 */
data class QvpDressInfo(val ayahMark: Int?, val surahHeader: Int?, val pageFrame: Int?, val marginFrame: Int?, val lettering: Int?,
                        val ayahMarks: Int, val surahHeaders: Int, val frameRepeats: Int, val labels: Int, val draws: Int, val revision: Int,
                        val viewBox: QvpViewBox) {
    internal companion object {
        fun of(v: IntArray): QvpDressInfo {
            val id = { x: Int -> if (x == -1) null else x }
            val f = { k: Int -> Float.fromBits(v[k]) }
            return QvpDressInfo(id(v[0]), id(v[1]), id(v[2]), id(v[3]), id(v[4]), v[5], v[6], v[7], v[8], v[9], v[10],
                                QvpViewBox(f(11), f(12), f(13), f(14)))
        }
    }
}

/** What a label around the text says (QVP_LABEL_*). */
enum class QvpPageLabelKind(val id: Int) { SURAH_NAME(0), SURAH_NUMBER(1), JUZ(2), HIZB(3), PAGE_NUMBER(4), MARGIN_MARK(5) }
/** The side of its place a label is set at (QVP_SIDE_*). */
enum class QvpLabelSide(val id: Int) { LEFT(0), CENTER(1), RIGHT(2) }
/** What a mark in the margin says (QVP_MARGIN_MARK_*). */
enum class QvpMarginMark(val id: Int) { RUBU_AL_HIZB(0), NISF_AL_HIZB(1), THALATHAT_ARBA_AL_HIZB(2), HIZB(3), JUZ(4), SAJDAH(5), SAKTAH(6) }

/**
 * One label around the text, in viewport px through the current layout. [number] is the surah, juz,
 * hizb or page it names; for a margin mark it is the id of [marginMark], which is null for every
 * other label.
 *
 * [x0] to [y1] is the free place the label stands in, for a host that writes it in a font of its
 * own, and [side] the side of the place it is set at. The labels on one side of the running head
 * share a place, and a margin mark has the place inside its frame, or its plain medallion. [inkX0]
 * to [inkY1] is the box of the words. [isDrawn] is false when the set has no drawing for the label,
 * and the ink box is then empty. [baseline] is the label's baseline, or for a margin mark the
 * middle of the line it is level with.
 */
data class QvpPageLabel(val label: QvpPageLabelKind, val number: Int, val marginMark: QvpMarginMark?,
                        val x0: Float, val y0: Float, val x1: Float, val y1: Float, val side: QvpLabelSide, val isDrawn: Boolean,
                        val inkX0: Float, val inkY0: Float, val inkX1: Float, val inkY1: Float, val baseline: Float) {
    internal companion object {
        /** The label at [k] of the bridge's records, 13 floats each. */
        fun of(v: FloatArray, k: Int): QvpPageLabel {
            val o = k * 13
            val label = QvpPageLabelKind.entries[v[o].toInt()]; val number = v[o + 3].toInt()
            return QvpPageLabel(label, number, if (label == QvpPageLabelKind.MARGIN_MARK) QvpMarginMark.entries.getOrNull(number) else null,
                                v[o + 4], v[o + 5], v[o + 6], v[o + 7], QvpLabelSide.entries[v[o + 1].toInt()], v[o + 2] != 0f,
                                v[o + 8], v[o + 9], v[o + 10], v[o + 11], v[o + 12])
        }
    }
}
