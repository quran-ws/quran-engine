package ws.quran.qvp.rn

import com.facebook.react.bridge.Arguments
import com.facebook.react.bridge.ReadableArray
import com.facebook.react.bridge.ReadableMap
import com.facebook.react.bridge.WritableArray
import com.facebook.react.bridge.WritableMap
import ws.quran.qvp.*
import ws.quran.qvp.Target

/**
 * Marshalling only: JS shapes (docs/API.md) ↔ Kotlin library types. No hit-testing, layout or
 * styling decisions live here — every call goes to [QvpPage] / [QvpAtlas], which go to the engine.
 *
 * Targets from JS: "page" | "2:255" | "2:255:3" | "2:255-257" | "line:7" | "surah:2" | word index |
 * [word indices] | {target, a, b, c, words} (target = QVP_TARGET_* or its name in [Codes]).
 * Selectors from JS: {selector, a, b, c} (selector = QVP_SELECTOR_* or its name in [Codes]). Colours: '#rgb' | '#rrggbb' | '#rrggbbaa'.
 * Letter queries from JS: {scope, text, mark, part} (scope a target as above, text a character or a code point, mark a name or an id).
 */
object Marshal {
    // ── colours ──
    fun color(v: Any?, default: Int): Int = when (v) {
        null -> default
        is String -> if (v.isBlank()) default else runCatching { QvpColor.parse(v) }.getOrDefault(default)
        is Number -> v.toLong().toInt()
        else -> default
    }
    fun colorOrNull(v: Any?): Int? = if (v == null) null else color(v, 0).let { if (it == 0) null else it }

    private fun num(v: Any?): Int? = (v as? Number)?.toInt() ?: (v as? String)?.toIntOrNull()
    private fun flt(v: Any?, d: Float): Float = (v as? Number)?.toFloat() ?: (v as? String)?.toFloatOrNull() ?: d
    private fun bool(v: Any?, d: Boolean): Boolean = (v as? Boolean) ?: (v as? Number)?.let { it.toInt() != 0 } ?: d
    private fun ints(v: Any?): IntArray = when (v) {
        is Iterable<*> -> v.mapNotNull { num(it) }.toIntArray()
        is IntArray -> v
        is Number -> intArrayOf(v.toInt())
        else -> IntArray(0)
    }

    /** A code given as a number, or by its name in [names] (or as a numeral); -1 when neither. */
    private fun codeOf(v: Any?, names: Map<String, Int>): Int = when (v) {
        is Number -> v.toInt()
        is String -> names[v] ?: v.toIntOrNull() ?: -1
        else -> -1
    }

    /** JS target (already converted with toHashMap/toArrayList or a plain value) → [Target]. Unknown → empty word list. */
    fun target(v: Any?, page: QvpPage?): Target = when (v) {
        null -> Target.page()
        is String -> runCatching { Target.parse(v, page) }.getOrElse { Target.words(IntArray(0)) }
        is Number -> Target.word(v.toInt())
        is Iterable<*> -> Target.words(ints(v))
        is IntArray -> Target.words(v)
        is Map<*, *> -> {
            val a = num(v["a"]) ?: 0; val b = num(v["b"]) ?: 0; val c = num(v["c"]) ?: 0
            when (codeOf(v["target"], Codes.TARGETS)) {
                Codes.TARGET_PAGE -> Target.page()
                Codes.TARGET_WORD -> Target.word(a)
                Codes.TARGET_WORDS -> Target.words(ints(v["words"] ?: v["a"]))
                Codes.TARGET_AYAH -> Target.ayah(a, b)
                Codes.TARGET_AYAH_RANGE -> Target.ayahRange(a, b, c)
                Codes.TARGET_LINE -> Target.line(a)
                Codes.TARGET_SURAH -> Target.surah(a)
                Codes.TARGET_RANGE -> Target.range(a, b)
                else -> Target.words(IntArray(0))
            }
        }
        else -> Target.words(IntArray(0))
    }

    /** JS selector {selector, a, b, c} → [Selector], or null when malformed. */
    fun selector(v: Any?): Selector? {
        val m = v as? Map<*, *> ?: return null
        val a = num(m["a"]) ?: 0; val b = num(m["b"]) ?: 0; val c = num(m["c"]) ?: 0
        return when (codeOf(m["selector"], Codes.SELECTORS)) {
            Codes.SELECTOR_PAGE -> Selector.page()
            Codes.SELECTOR_PATH -> Selector.path(a)
            Codes.SELECTOR_WORD_PATH -> Selector.wordPath(a, b)
            Codes.SELECTOR_WORD_MARK -> Selector.wordMark(a, b)
            Codes.SELECTOR_WORD_MARK_NAMED -> Selector.wordMarkNamed(a, (m["mark"] as? String) ?: QvpEngine.markName(b), c)
            Codes.SELECTOR_WORD_BODY -> Selector.wordBody(a)
            Codes.SELECTOR_WORD_MARKS -> Selector.wordMarks(a)
            Codes.SELECTOR_WORD -> Selector.word(a)
            Codes.SELECTOR_AYAH -> Selector.ayah(a, b)
            Codes.SELECTOR_LINE -> Selector.line(a)
            Codes.SELECTOR_MARK -> (m["mark"] as? String)?.let { Selector.mark(it) } ?: Selector.mark(a)
            Codes.SELECTOR_CATEGORY -> Selector.category(a)
            Codes.SELECTOR_FAMILY -> Selector.family(a)
            Codes.SELECTOR_KIND -> Selector.kind(a)
            Codes.SELECTOR_DECORATION -> Selector.decoration(a)
            Codes.SELECTOR_DECORATION_INDEX -> Selector.decorationIndex(a)
            Codes.SELECTOR_LETTER -> Selector.letter(a, b, c)
            Codes.SELECTOR_LETTER_MARK -> Selector.letterMark(a, b, c)
            Codes.SELECTOR_LETTER_MARK_NAMED -> (m["mark"] as? String)?.let { Selector.letterMarkNamed(a, b, it) } ?: Selector.letterMarkNamed(a, b, c)
            Codes.SELECTOR_WORD_CHARS -> Selector.wordChars(a, b, c)
            else -> null
        }
    }

    /**
     * JS letter query → [QvpLetterQuery]. `scope` is a target (the page when missing). `text` is
     * the letter's character, one Unicode scalar, or its code point as a number; missing or ""
     * is any letter, and a string of more than one character throws an
     * [IllegalArgumentException], which rejects the call. `mark` is a mark id, or a name the
     * engine resolves; none is any. `part` is a QVP_LETTER_PART_* code, [QvpLetterPart.ALL]
     * when missing.
     */
    fun letterQuery(v: Any?, page: QvpPage?): QvpLetterQuery {
        val m = v as? Map<*, *> ?: return QvpLetterQuery()
        val scope = target(m["scope"], page)
        val mark = when (val x = m["mark"]) { is Number -> x.toInt(); is String -> if (x.isEmpty()) 0 else markId(x); else -> 0 }
        val part = num(m["part"]) ?: QvpLetterPart.ALL
        return when (val t = m["text"]) {
            is String -> QvpLetterQuery(scope, t, mark, part)
            is Number -> QvpLetterQuery(scope, t.toInt(), mark, part)
            else -> QvpLetterQuery(scope, 0, mark, part)
        }
    }

    /** The constant of [entries] that [v] names, in any of its spellings: the constant's own
     * (RASM_IMLAI), snake case (rasm_imlai) or the camelCase of the TypeScript types (rasmImlai). */
    private fun <E : Enum<E>> named(entries: List<E>, v: String): E? {
        val key = v.replace("_", "")
        return entries.firstOrNull { it.name.replace("_", "").equals(key, ignoreCase = true) }
    }
    /** A constant's name as the TypeScript types spell it: RASM_IMLAI is rasmImlai. */
    fun jsName(e: Enum<*>): String {
        val parts = e.name.lowercase().split('_')
        return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
    }

    fun form(v: Any?, d: Form = Form.RASM_UTHMANI): Form = when (v) {
        is Number -> Form.entries.getOrElse(v.toInt()) { d }
        is String -> named(Form.entries, v) ?: d
        else -> d
    }
    fun searchMode(v: Any?): SearchMode = when (v) {
        is Number -> SearchMode.entries.getOrElse(v.toInt()) { SearchMode.INCLUDES }
        is String -> named(SearchMode.entries, v) ?: SearchMode.INCLUDES
        else -> SearchMode.INCLUDES
    }
    fun maskMode(v: Any?): MaskMode = when (v) {
        is Number -> MaskMode.entries.getOrElse(v.toInt()) { MaskMode.HIDE }
        is String -> named(MaskMode.entries, v) ?: MaskMode.HIDE
        else -> MaskMode.HIDE
    }
    fun division(v: Any?): Division = when (v) {
        is Number -> Division.entries.getOrElse(v.toInt()) { Division.JUZ }
        is String -> named(Division.entries, v) ?: Division.JUZ
        else -> Division.JUZ
    }

    /** {mode, ink, band, height, padX, padY, radius, seam, transitionMs, layer} → [QvpHighlightStyle] (missing keys keep the library defaults). */
    fun highlightStyle(v: Any?): QvpHighlightStyle {
        val m = v as? Map<*, *> ?: return QvpHighlightStyle()
        val d = QvpHighlightStyle()
        val mode = when (val x = m["mode"]) { is Number -> HighlightMode.entries.getOrElse(x.toInt()) { d.mode }; is String -> named(HighlightMode.entries, x) ?: d.mode; else -> d.mode }
        val height = when (val x = m["height"]) { is Number -> BandHeight.entries.getOrElse(x.toInt()) { d.height }; is String -> named(BandHeight.entries, x) ?: d.height; else -> d.height }
        return QvpHighlightStyle(mode = mode, ink = color(m["ink"], d.ink), band = color(m["band"], d.band), height = height, padX = flt(m["padX"], d.padX), padY = flt(m["padY"], d.padY),
            radius = flt(m["radius"], d.radius), seam = flt(m["seam"], d.seam), transitionMs = num(m["transitionMs"]) ?: d.transitionMs, layer = num(m["layer"]) ?: d.layer)
    }
    /** {ink, diacritics, dots, waqf, sifr, ayahMark, ayahNumber, surahHeader, marks: {name: colour}, transitionMs} → [QvpTheme]. */
    fun theme(v: Any?): QvpTheme {
        val m = v as? Map<*, *> ?: return QvpTheme()
        val marks = (m["marks"] as? Map<*, *>)?.entries?.mapNotNull { (k, c) -> colorOrNull(c)?.let { (k as String) to it } }?.toMap() ?: emptyMap()
        return QvpTheme(ink = colorOrNull(m["ink"]), diacritics = colorOrNull(m["diacritics"]), dots = colorOrNull(m["dots"]), waqf = colorOrNull(m["waqf"]), sifr = colorOrNull(m["sifr"]),
            ayahMark = colorOrNull(m["ayahMark"]), ayahNumber = colorOrNull(m["ayahNumber"]), surahHeader = colorOrNull(m["surahHeader"]), marks = marks, transitionMs = num(m["transitionMs"]) ?: 0)
    }

    // ── dress ──
    private val ORNAMENT_KINDS = QvpOrnamentKind.entries.associateBy { it.name.lowercase() }
    private val DRESS_LABELS = QvpDressLabel.entries.associateBy { it.name.lowercase() }
    /** 'ayah_mark' | 'surah_header' | 'page_frame' | 'margin_frame' | 'lettering' (or QVP_ORNAMENT_*) → [QvpOrnamentKind], or null. */
    fun ornamentKind(v: Any?): QvpOrnamentKind? = when (v) {
        is String -> ORNAMENT_KINDS[v.lowercase()]
        is Number -> QvpOrnamentKind.entries.getOrNull(v.toInt())
        else -> null
    }
    /** 'surah_name' | 'surah_number' | 'juz' | 'page_number' | 'margin_mark' → [QvpDressLabel], or null. */
    private fun dressLabel(v: Any?): QvpDressLabel? = (v as? String)?.let { DRESS_LABELS[it.lowercase()] }
    /** One kind of a JS spec: an index, a style name, or null for none (JS has already put the style in each kind). */
    private fun ornamentRef(v: Any?): QvpOrnamentRef = when (v) {
        is Number -> QvpOrnamentRef.Index(v.toInt())
        is String -> QvpOrnamentRef.Style(v)
        else -> QvpOrnamentRef.None
    }
    /** {ayahMark, surahHeader, pageFrame, marginFrame, lettering, labels: [label], gap, bandGap, ayahMarkScale, pageFrameScale,
     * labelScale, atBinding, lineArt: [kind], dark, colors: [[ornament, part, colour]]} → [QvpDressSpec].
     * A missing number keeps the library's default. A missing kind draws none, and a missing lettering is the border's own. */
    fun dressSpec(v: Any?): QvpDressSpec {
        val m = v as? Map<*, *> ?: return QvpDressSpec()
        val d = QvpDressSpec()
        val lineArt = (m["lineArt"] as? Iterable<*>)?.mapNotNull { ornamentKind(it) }?.toSet() ?: emptySet()
        val labels = (m["labels"] as? Iterable<*>)?.mapNotNull { dressLabel(it) }?.toSet() ?: emptySet()
        val colors = (m["colors"] as? Iterable<*>)?.mapNotNull { t ->
            val l = (t as? Iterable<*>)?.toList() ?: return@mapNotNull null
            val o = num(l.getOrNull(0)) ?: return@mapNotNull null
            val part = num(l.getOrNull(1)) ?: return@mapNotNull null
            QvpPartColor(o, part, color(l.getOrNull(2), 0))
        } ?: emptyList()
        return QvpDressSpec(style = null, ayahMark = ornamentRef(m["ayahMark"]), surahHeader = ornamentRef(m["surahHeader"]), pageFrame = ornamentRef(m["pageFrame"]),
            marginFrame = ornamentRef(m["marginFrame"]), lettering = ornamentRef(m["lettering"]), labels = labels,
            gap = flt(m["gap"], d.gap), bandGap = flt(m["bandGap"], d.bandGap),
            ayahMarkScale = flt(m["ayahMarkScale"], d.ayahMarkScale), pageFrameScale = flt(m["pageFrameScale"], d.pageFrameScale),
            labelScale = flt(m["labelScale"], d.labelScale), gapY = flt(m["gapY"], d.gapY), atBinding = bool(m["atBinding"], d.atBinding), lineArt = lineArt, dark = bool(m["dark"], d.dark), colors = colors)
    }
    /** 0xRRGGBBAA as JS reads it: unsigned. */
    private fun rgbaJs(c: Int): Long = c.toLong() and 0xffffffffL
    fun ornamentPart(p: QvpOrnamentPart): Map<String, Any?> = mapOf("index" to p.index, "color" to rgbaJs(p.color), "stroke" to p.stroke, "name" to p.name)
    fun ornament(o: QvpOrnament): Map<String, Any?> = mapOf("index" to o.index, "kind" to o.kind.name.lowercase(), "lineage" to o.lineage.name.lowercase(),
        "style" to o.style, "riwayah" to o.riwayah, "hasPlaques" to o.hasPlaques,
        "licence" to mapOf("id" to o.licence.id, "status" to o.licence.status, "redistributable" to o.licence.redistributable, "attribution" to o.licence.attribution),
        "parts" to o.parts.map { ornamentPart(it) })
    fun dressInfo(i: QvpDressInfo): Map<String, Any?> = mapOf("ayahMark" to i.ayahMark, "surahHeader" to i.surahHeader, "pageFrame" to i.pageFrame,
        "marginFrame" to i.marginFrame, "lettering" to i.lettering, "ayahMarks" to i.ayahMarks, "surahHeaders" to i.surahHeaders, "frameRepeats" to i.frameRepeats, "labels" to i.labels,
        "draws" to i.draws, "revision" to i.revision,
        "viewBox" to listOf(i.viewBox.x, i.viewBox.y, i.viewBox.width, i.viewBox.height))
    /** One label, its boxes put through [x] and [y], which give view dp. A margin mark's number is what it says. */
    fun pageLabel(l: QvpPageLabel, x: (Float) -> Float, y: (Float) -> Float): Map<String, Any?> = mapOf("label" to l.label.name.lowercase(),
        "number" to (l.marginMark?.name?.lowercase() ?: l.number), "side" to l.side.name.lowercase(), "isDrawn" to l.isDrawn,
        "x0" to x(l.x0), "y0" to y(l.y0), "x1" to x(l.x1), "y1" to y(l.y1),
        "ink" to if (l.isDrawn) mapOf("x0" to x(l.inkX0), "y0" to y(l.inkY0), "x1" to x(l.inkX1), "y1" to y(l.inkY1)) else null,
        "baseline" to y(l.baseline))

    // ── Kotlin → JS ──
    /**
     * The engine's name of every id of the path and decoration tables, read once. A page has
     * hundreds of paths, and each names its kind, mark, category and family: a lookup here is
     * an array read, not four calls into the engine. Ids run 0..255, so the table covers every
     * id a path can hold, and an id the engine does not know gets the engine's own answer.
     */
    private class Names {
        val kind = Array(256) { QvpEngine.kindName(it) }
        val mark = Array(256) { QvpEngine.markName(it) }
        val category = Array(256) { QvpEngine.categoryName(it) }
        val family = Array(256) { QvpEngine.familyName(it) }
        val decoration = Array(256) { QvpEngine.decorationName(it).ifEmpty { "other" } }
    }
    private val names by lazy { Names() }

    /** The forms a page has: [Form.RASM_UTHMANI] always, and each other form the words sidecar gave. */
    fun forms(p: QvpPage): List<Form> = Form.entries.filter { it == Form.RASM_UTHMANI || p.hasForm(it) }

    /** One word and its paths. [forms] is [forms] of the page, read once by the caller. */
    fun word(p: QvpPage, w: QvpWord, forms: List<Form>): Map<String, Any?> {
        val n = names
        val text = LinkedHashMap<String, String>()
        for (f in forms) text[jsName(f)] = p.wordForm(w.index, f)
        val paths = (w.firstPath until w.firstPath + w.nPaths).map { i ->
            val kind = p.pathKind(i); val mark = p.pathMark(i); val cat = p.pathCategory(i); val fam = p.pathFamily(i)
            mapOf("index" to i, "kind" to kind, "kindName" to n.kind[kind], "mark" to mark, "markName" to n.mark[mark], "nthMark" to p.pathNthMark(i),
                "nthInWord" to p.pathNthInWord(i), "category" to cat, "categoryName" to n.category[cat], "family" to fam, "familyName" to n.family[fam], "line" to p.pathLine(i))
        }
        return mapOf("index" to w.index, "surah" to w.surah, "ayah" to w.ayah, "word" to w.word, "line" to w.line, "lineIndex" to w.lineIndex, "ayahIndex" to w.ayahIndex,
            "x0" to w.x0, "y0" to w.y0, "x1" to w.x1, "y1" to w.y1, "text" to w.text, "firstPath" to w.firstPath, "nPaths" to w.nPaths,
            "wordKey" to w.wordKey, "ayahKey" to w.ayahKey, "forms" to text, "label" to p.wordLabel(w.index), "paths" to paths)
    }
    fun decoration(d: QvpDecoration): Map<String, Any?> = mapOf("index" to d.index, "decoration" to d.decoration, "decorationName" to names.decoration[d.decoration and 0xff],
        "surah" to d.surah, "ayah" to d.ayah, "line" to d.line, "x0" to d.x0, "y0" to d.y0, "x1" to d.x1, "y1" to d.y1, "text" to d.text, "firstPath" to d.firstPath, "nPaths" to d.nPaths)
    fun hit(p: QvpPage, h: QvpHit): Map<String, Any?> {
        val w = if (h.word >= 0) p.words[h.word] else null
        return mapOf("word" to h.word, "path" to h.path, "decoration" to h.decoration, "line" to h.line, "distance" to h.distance, "isExact" to h.isExact, "wordKey" to w?.wordKey, "ayahKey" to w?.ayahKey)
    }
    fun letterMember(m: QvpLetterMember): Map<String, Any?> = mapOf("path" to m.path, "at" to m.at, "mark" to m.mark, "markName" to m.markName, "isBody" to m.isBody, "isCut" to m.isCut)
    /** One letter with its members and, apart, its marks, both in the engine's order. -1 is an absent offset. */
    fun letter(l: QvpLetter): Map<String, Any?> = mapOf("word" to l.word, "index" to l.index, "at" to l.at, "codePoint" to l.codePoint, "text" to l.text,
        "moreAt" to l.moreAt, "nMoreAt" to l.nMoreAt, "nMembers" to l.nMembers, "nMarks" to l.nMarks, "x0" to l.x0, "y0" to l.y0, "x1" to l.x1, "y1" to l.y1,
        "hasInk" to l.hasInk, "members" to l.members.map { letterMember(it) }, "marks" to l.marks.map { letterMember(it) })
    fun pathLetter(r: QvpPathLetter): Map<String, Any?> = mapOf("letter" to r.letter, "at" to r.at)
    fun letterHit(h: QvpLetterHit): Map<String, Any?> = mapOf("word" to h.word, "letter" to h.letter, "path" to h.path, "at" to h.at, "line" to h.line,
        "distance" to h.distance, "mark" to h.mark, "markName" to h.markName, "isExact" to h.isExact, "isBody" to h.isBody)
    /** The (word, letter) pairs of [QvpPage.findLetters] as {word, letter} records. */
    fun foundLetters(found: List<Pair<Int, Int>>): List<Map<String, Any?>> = found.map { mapOf("word" to it.first, "letter" to it.second) }
    fun ayah(a: QvpAyah): Map<String, Any?> = mapOf("index" to a.index, "surah" to a.surah, "ayah" to a.ayah, "fragment" to a.fragment, "fragments" to a.fragments, "flags" to a.flags, "rubuAlHizb" to a.rubuAlHizb, "firstWord" to a.firstWord, "nWords" to a.nWords,
        "ayahMarkDecoration" to a.ayahMarkDecoration, "bbox" to listOf(a.x0, a.y0, a.x1, a.y1))
    fun line(l: QvpLine): Map<String, Any?> = mapOf("index" to l.index, "lineNumber" to l.lineNumber, "isHeader" to l.isHeader, "firstWord" to l.firstWord, "nWords" to l.nWords, "bbox" to listOf(l.x0, l.y0, l.x1, l.y1),
        "bandY0" to l.bandY0, "bandY1" to l.bandY1, "center" to l.center)
    fun surah(s: QvpSurah): Map<String, Any?> = mapOf("number" to s.number, "ayahCount" to s.ayahCount, "hasSurahHeader" to s.hasSurahHeader, "hasBasmalah" to s.hasBasmalah, "place" to s.place, "surahHeaderDecoration" to s.surahHeaderDecoration,
        "arabic" to s.arabic, "latin" to s.latin, "english" to s.english)
    fun division(d: QvpDivision): Map<String, Any?> = mapOf("division" to d.division.name.lowercase(), "number" to d.number, "surah" to d.surah, "ayah" to d.ayah, "line" to d.line, "ayahIndex" to d.ayahIndex)
    fun surahHeader(h: QvpSurahHeader): Map<String, Any?> = mapOf("decoration" to h.decoration, "surah" to h.surah, "line" to h.line, "x0" to h.x0, "y0" to h.y0, "x1" to h.x1, "y1" to h.y1, "titleX0" to h.titleX0, "titleY0" to h.titleY0, "titleX1" to h.titleX1, "titleY1" to h.titleY1)
    fun ayahMark(m: QvpAyahMark): Map<String, Any?> = mapOf("decoration" to m.decoration, "surah" to m.surah, "ayah" to m.ayah, "line" to m.line, "cx" to m.cx, "cy" to m.cy, "r" to m.r, "ornamentPath" to m.ornamentPath, "ayahNumberPath" to m.ayahNumberPath)
    fun rosette(r: QvpRosette): Map<String, Any?> = mapOf("decoration" to r.decoration, "surah" to r.surah, "ayah" to r.ayah, "juz" to r.juz, "hizb" to r.hizb, "nisf" to r.nisf, "rubuAlHizb" to r.rubuAlHizb, "rubuAlHizbInHizb" to r.rubuAlHizbInHizb)
    fun sajdah(s: QvpSajdah): Map<String, Any?> = mapOf("decoration" to s.decoration, "surah" to s.surah, "ayah" to s.ayah, "signPath" to s.signPath)
    fun match(m: QvpMatch): Map<String, Any?> = mapOf("word" to m.word, "index" to m.index, "isLooseMatch" to m.isLooseMatch, "wordKey" to m.wordKey, "text" to m.text)
    fun passageLayoutMap(l: QvpPassageLayout, p: QvpPassage): Map<String, Any?> = mapOf("width" to l.width, "height" to l.height, "scale" to l.scale, "lineSpacing" to l.lineSpacing,
        "printedLineSpacing" to p.lineSpacing, "isTruncated" to l.isTruncated, "ellipsis" to l.ellipsis?.let { listOf(it.left, it.top, it.right, it.bottom) },
        "rows" to l.rows.map { mapOf("x0" to it.x0, "y0" to it.y0, "x1" to it.x1, "y1" to it.y1, "baseline" to it.baseline) },
        "words" to l.words.map { mapOf("surah" to it.surah, "ayah" to it.ayah, "word" to it.word, "wordKey" to it.wordKey, "page" to it.page, "row" to it.row, "x0" to it.x0, "y0" to it.y0, "x1" to it.x1, "y1" to it.y1,
            "wordX0" to it.wordX0, "wordY0" to it.wordY0, "wordX1" to it.wordX1, "wordY1" to it.wordY1) },
        "ayahs" to l.ayahs.map { mapOf("surah" to it.surah, "ayah" to it.ayah, "x0" to it.x0, "y0" to it.y0, "x1" to it.x1, "y1" to it.y1) },
        "texts" to p.ayahs.map { mapOf("surah" to it.surah, "ayah" to it.ayah, "text" to it.text) })
    fun cropBounds(c: QvpCropBounds): Map<String, Any?> = mapOf("x0" to c.x0, "y0" to c.y0, "x1" to c.x1, "y1" to c.y1, "nWords" to c.nWords, "ayahMarkDecoration" to c.ayahMarkDecoration)
    fun atlasSurah(s: QvpAtlasSurah): Map<String, Any?> = mapOf("number" to s.number, "page" to s.page, "ayahCount" to s.ayahCount, "place" to s.place, "arabic" to s.arabic, "latin" to s.latin, "english" to s.english)
    fun atlasRubuAlHizb(r: QvpAtlasRubuAlHizb): Map<String, Any?> = mapOf("rubuAlHizb" to r.rubuAlHizb, "surah" to r.surah, "ayah" to r.ayah, "page" to r.page, "ayahKey" to r.ayahKey)
    fun layout(l: QvpLayout): Map<String, Any?> = mapOf("scale" to l.scale, "offsetX" to l.offsetX, "offsetY" to l.offsetY, "contentW" to l.contentW, "contentH" to l.contentH, "lineSpacing" to l.lineSpacing, "fitScale" to l.fitScale, "fitX" to l.fitX, "fitY" to l.fitY, "lineDy" to l.lineDy.toList(),
        "slots" to l.slotTop.indices.map { listOf(l.slotTop[it], l.slotBottom[it]) })
    fun pageInfo(p: QvpPage, forms: List<Form>): Map<String, Any?> = mapOf("page" to p.pageNo, "width" to p.width, "height" to p.height, "nLines" to p.nLines, "nAyahs" to p.nAyahs, "nWords" to p.nWords, "nPaths" to p.nPaths, "nDecorations" to p.nDecorations,
        "lineSpacing" to p.lineSpacing, "forms" to forms.map { jsName(it) })
    fun selection(p: QvpPage): Map<String, Any?> {
        val ws = p.selection()
        return mapOf("words" to ws.toList(), "text" to (if (ws.isEmpty()) "" else p.text(Target.words(ws))), "citation" to (if (ws.isEmpty()) "" else p.citation(ws)),
            "textWithCitation" to (if (ws.isEmpty()) "" else p.selectionText(Form.RASM_UTHMANI, true)))
    }

    /** Any Kotlin value (maps, lists, arrays, primitives) → a bridge value. */
    fun toJs(v: Any?): Any? = when (v) {
        null -> null
        is Boolean, is String, is Int, is Double -> v
        is Float -> v.toDouble(); is Long -> v.toDouble(); is Short -> v.toInt(); is Byte -> v.toInt()
        is Map<*, *> -> toMap(v)
        is Iterable<*> -> toArray(v)
        is IntArray -> toArray(v.toList()); is FloatArray -> toArray(v.toList()); is Array<*> -> toArray(v.toList())
        is Pair<*, *> -> toArray(listOf(v.first, v.second))
        is Enum<*> -> v.name.lowercase()
        else -> v.toString()
    }
    fun toMap(m: Map<*, *>): WritableMap {
        val out = Arguments.createMap()
        for ((k, v) in m) put(out, k.toString(), toJs(v))
        return out
    }
    fun toArray(l: Iterable<*>): WritableArray {
        val out = Arguments.createArray()
        for (v in l) when (val j = toJs(v)) {
            null -> out.pushNull(); is Boolean -> out.pushBoolean(j); is Int -> out.pushInt(j); is Double -> out.pushDouble(j); is String -> out.pushString(j)
            is WritableMap -> out.pushMap(j); is WritableArray -> out.pushArray(j); else -> out.pushString(j.toString())
        }
        return out
    }
    private fun put(out: WritableMap, k: String, j: Any?) { when (j) {
        null -> out.putNull(k); is Boolean -> out.putBoolean(k, j); is Int -> out.putInt(k, j); is Double -> out.putDouble(k, j); is String -> out.putString(k, j)
        is WritableMap -> out.putMap(k, j); is WritableArray -> out.putArray(k, j); else -> out.putString(k, j.toString())
    } }
    fun plain(m: ReadableMap?): HashMap<String, Any?>? = m?.toHashMap()
    fun plain(a: ReadableArray?): ArrayList<Any?>? = a?.toArrayList()
}
