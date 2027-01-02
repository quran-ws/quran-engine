package ws.quran.qvp

import android.graphics.Path

/** Engine-wide helpers (names, Arabic text tools, layout maths). */
object QvpEngine {
    /** The engine version, e.g. `0.2.0`. */
    fun version() = QvpNative.version()
    /** The page format version the engine reads. */
    fun formatVersion() = QvpNative.formatVersion()
    fun engineName() = QvpNative.engineName()
    /** A tajweed colour scheme (a QTD1 file), as `engine.loadTajweed` in web/qvp.js: the same as
     * `QvpTajweed(bytes)`. Throws [IllegalArgumentException] for bytes that are no scheme. */
    fun loadTajweed(bytes: ByteArray) = QvpTajweed(bytes)
    fun markName(m: Int) = QvpNative.markName(m)
    fun familyName(f: Int) = QvpNative.familyName(f)
    fun kindName(k: Int) = QvpNative.kindName(k)
    fun categoryName(c: Int) = QvpNative.categoryName(c)
    fun markFromName(name: String) = QvpNative.markFromName(name)
    fun markCategory(m: Int) = QvpNative.markCategory(m)
    /** The engine's name tables (QVP_NAMES_*): no wrapper carries a table of its own. */
    object Names { const val MARK = 0; const val KIND = 1; const val FAMILY = 2; const val CATEGORY = 3; const val DECORATION = 4; const val DIVISION = 5; const val PLACE = 6 }
    fun nameCount(table: Int) = QvpNative.nameCount(table)
    fun name(table: Int, id: Int) = QvpNative.name(table, id)
    /** 255 when the table has no such name. */
    fun nameId(table: Int, name: String) = QvpNative.nameId(table, name)
    /** Every name of a table, index = id. */
    fun names(table: Int): List<String> = (0 until nameCount(table)).map { name(table, it) }
    fun decorationName(k: Int) = name(Names.DECORATION, k)
    fun divisionName(d: Int) = name(Names.DIVISION, d)
    fun placeName(p: Int) = name(Names.PLACE, p)
    fun strip(s: String) = QvpNative.arabic(0, s)
    fun fold(s: String) = QvpNative.arabic(1, s)
    fun normalize(s: String) = QvpNative.arabic(2, s)
    fun looseKey(s: String) = QvpNative.arabic(3, s)

    // ── the reader's pan and zoom: the engine owns the arithmetic, the host owns the gesture ──
    /** [view] zoomed by [factor] about a point of the viewport, with the scale held between [min]
     * and [max]: the point under the fingers stays under them. A limit of 0 is the engine's own,
     * and a ceiling under the floor is the floor. A host hands this the view and the focal point
     * the pinch began on and the factor of the whole gesture. */
    fun viewZoomAbout(view: QvpView, focalX: Float, focalY: Float, factor: Float, min: Float = 0f, max: Float = 0f): QvpView =
        QvpView.of(QvpNative.viewZoomAbout(view.floats(), focalX, focalY, factor, min, max))
    /** [view] moved by a drag, in viewport px. */
    fun viewPan(view: QvpView, dx: Float, dy: Float): QvpView = QvpView.of(QvpNative.viewPan(view.floats(), dx, dy))
    /** [view] held against the viewport: an axis the content does not fill is centred, and on an
     * axis it overflows the content keeps the viewport covered. */
    fun viewClamp(view: QvpView, contentW: Float, contentH: Float, viewportW: Float, viewportH: Float): QvpView =
        QvpView.of(QvpNative.viewClamp(view.floats(), contentW, contentH, viewportW, viewportH))
    /** True once the reader has zoomed in, by either road: the view magnified past [fitScale], or
     * the page reflowed above the printed size. 0 means the view is in fitted units already. */
    fun zoomIsZoomed(zoom: QvpZoom, view: QvpView, fitScale: Float = 0f): Boolean =
        QvpNative.zoomIsZoomed(zoom.floats(), view.floats(), fitScale)
}

/**
 * One loaded page. Geometry is copied out of the engine once; everything that decides
 * (hit-testing, layout, styles, highlights, masks, search) stays inside the engine.
 * Mirrors web/qvp.js — see docs/API.md. Call [close] when done.
 */
class QvpPage(bytes: ByteArray) : AutoCloseable {
    private val nativeHandle = NativeHandle("QvpPage", QvpNative.pageLoad(bytes), QvpNative::pageFree)
    private val h: Long get() = nativeHandle.get()
    /** The engine's handle, for a passage that loads from this page. Throws once the page is closed. */
    internal val handle: Long get() = h
    /** False once [close] has been called. Every call into the engine needs an open page. */
    val isOpen: Boolean get() = nativeHandle.isOpen
    init { require(isOpen) { "qvp_page_load failed: ${QvpNative.lastError()}" } }

    val isClosed: Boolean get() = !isOpen

    val width: Float; val height: Float; val pageNo: Int
    val nLines: Int; val nAyahs: Int; val nWords: Int; val nDecorations: Int
    /** The paths of the page, a letter layer's pieces included: [attachLetters] adds them after
     * the page's own paths, so the count grows then and no index below it changes. */
    var nPaths: Int; private set
    /** The geometry of every path. [attachLetters] replaces these arrays: read them again after it. */
    var ops: ByteArray; private set
    /** The points of every path, x and y in turn, in page units. */
    var pts: FloatArray; private set
    /** stride 8 per path: opStart, opCount, ptStart, ptCount, flags, word, line, extra */
    var table: IntArray; private set
    /** The page's own path count, before any letter layer. A path below it never changes. */
    private val pagePaths: Int
    val words: List<QvpWord>; val ayahs: List<QvpAyah>; val lines: List<QvpLine>; val decorations: List<QvpDecoration>
    val lineSpacing: Float
    var currentLayout: QvpLayout? = null; private set
    var defaultInk: Int = QvpDefaults.INK; private set

    /** Counts the calls that can change what the page draws: a style, a highlight, a mask, a
     * reveal, a dress or a layout. A renderer asks the engine again only when this moved. */
    internal var revision = 0; private set
    /** Counts the ticks that moved a colour or a band, and the tick after them that settles
     * the last of it. */
    internal var clockRevision = 0; private set
    private var clockMoving = false
    private fun touch() { revision++ }
    /** Tells this page from every other one in the key of a cached bitmap: two pages of one number
     * count their dress and draw revisions apart. */
    internal val serial = serials.incrementAndGet()
    /** True once a letter layer is attached: the view then reads the draw revision each time it
     * reads the colours. The engine keeps the layer from then on. */
    internal var letterLayer = false; private set

    init {
        val i = QvpNative.pageInfo(h)
        width = i[0]; height = i[1]; pageNo = i[2].toInt(); nLines = i[3].toInt(); nAyahs = i[4].toInt(); nWords = i[5].toInt(); nPaths = i[6].toInt(); nDecorations = i[7].toInt()
        pagePaths = nPaths
        ops = QvpNative.geomOps(h); pts = QvpNative.geomPts(h); table = QvpNative.geomTable(h)
        words = List(nWords) { k -> val v = QvpNative.wordInfo(h, k)!!; QvpWord(k, v[0].toInt(), v[1].toInt(), v[2].toInt(), v[3].toInt(), v[4].toInt(), v[5].toInt(), v[6], v[7], v[8], v[9], QvpNative.wordText(h, k) ?: "", v[10].toInt(), v[11].toInt()) }
        ayahs = List(nAyahs) { k -> val v = QvpNative.ayahInfo(h, k)!!; QvpAyah(k, v[0].toInt(), v[1].toInt(), v[2].toInt(), v[3].toInt(), v[4].toInt(), v[5].toInt(), v[6].toInt(), v[7].toInt(), v[8].toInt(), v[9], v[10], v[11], v[12]) }
        lines = List(nLines) { k -> val v = QvpNative.lineInfo(h, k)!!; QvpLine(k, v[0].toInt(), v[1] > 0.5f, v[2].toInt(), v[3].toInt(), v[4], v[5], v[6], v[7], v[8], v[9], v[10]) }
        decorations = List(nDecorations) { k -> val v = QvpNative.decorationInfo(h, k)!!; QvpDecoration(k, v[0].toInt(), v[1].toInt(), v[2].toInt(), v[3].toInt(), v[4], v[5], v[6], v[7], QvpNative.decorationText(h, k) ?: "", v[8].toInt(), v[9].toInt()) }
        lineSpacing = QvpNative.pageLineSpacing(h)
    }

    // ── dress: another mushaf's ornaments, and the labels around the text ──
    /**
     * Put other ornaments on the page, up to one per kind, and labels around its text, from [set].
     * The engine places each ornament from a measurement and hides only the printed ring and the
     * native band. A border and labels are part of the page: the engine lays it out again with them
     * inside its padding, and [currentLayout] is the new layout. Returns the readout, or null when
     * the engine refused the spec (an index the set does not hold, a name it does not have, an ornament of another kind, a band with
     * no slot, a border with no pieces, or nothing asked for). Replaces any previous dress.
     */
    fun dress(set: QvpOrnaments, spec: QvpDressSpec = QvpDressSpec()): QvpDressInfo? {
        val ok = QvpNative.dress(h, set.handle, spec.choices(set), spec.sizes(), spec.colorTriples())
        wornPaths = if (ok) set.paths else null; dressDraws = null
        readLayout()
        touch()
        return if (ok) dressInfo() else null
    }
    /** Take the ornaments and the labels off: the printed rings and bands come back, and the page is
     * laid out again without them. */
    fun undress() { QvpNative.undress(h); wornPaths = null; dressDraws = null; readLayout(); touch() }
    /** The readout, or null when the page is not dressed. */
    fun dressInfo(): QvpDressInfo? = QvpNative.dressInfo(h)?.let { QvpDressInfo.of(it) }
    /** [QvpDressInfo.revision], or 0 when undressed. Key a raster of the ornament layer on the page
     * and on this: each page counts its own. */
    fun dressRevision(): Int = dressInfo()?.revision ?: 0
    /** The ornament display list, in drawing order. Paint it behind the page ink. Read once per
     * [dressRevision]; empty when the page is not dressed. */
    fun dressDrawList(): List<QvpOrnamentDraw> {
        val paths = wornPaths ?: return emptyList()
        val rev = dressRevision()
        dressDraws?.let { if (dressDrawsRevision == rev) return it }
        val out = ornamentDraws(QvpNative.dressDraws(h), QvpNative.dressStops(h)) { number, evenOdd ->
            paths.path(number, evenOdd, { QvpNative.dressOutlineOps(h, it) }, { QvpNative.dressOutlinePts(h, it) })
        }
        dressDraws = out; dressDrawsRevision = rev
        return out
    }
    /** The labels around the text, from the top down. Empty when the page shows none. */
    fun dressLabels(): List<QvpPageLabel> = QvpNative.dressLabels(h).let { v -> List(v.size / 13) { QvpPageLabel.of(v, it) } }
    /** The paths of the set the page wears. The page holds them itself: closing the set takes no
     * dress off. */
    private var wornPaths: OrnamentPaths? = null
    private var dressDraws: List<QvpOrnamentDraw>? = null
    private var dressDrawsRevision = 0

    // ── geometry ──
    fun pathFlags(i: Int) = table[i * 8 + 4]
    fun pathKind(i: Int) = pathFlags(i) and 0xff
    fun pathMark(i: Int) = (pathFlags(i) shr 8) and 0xff
    fun pathFamily(i: Int) = (pathFlags(i) shr 16) and 0xff
    fun pathEvenOdd(i: Int) = ((pathFlags(i) ushr 24) and 1) == 1
    /** Whether path [i] is a letter piece cut from the same outline as the path before it. */
    fun pathContinues(i: Int) = ((pathFlags(i) ushr 24) and 4) == 4
    fun pathWord(i: Int) = table[i * 8 + 5]
    fun pathLine(i: Int) = table[i * 8 + 6]
    fun pathCategory(i: Int) = table[i * 8 + 7] and 0xff
    fun pathNthInWord(i: Int) = (table[i * 8 + 7] shr 8) and 0xff
    fun pathNthMark(i: Int) = ((table[i * 8 + 7] shr 16) and 0xff).let { if (it == 0xff) -1 else it }
    /** android.graphics.Path per engine path, in page units, built once. */
    /** Every path of the page, each one built the first time it is drawn.
     *
     * A page carries hundreds of outlines and a reader sees one screen of them, so building them
     * all before the page appears is work done in front of the reader for ink they may never
     * scroll to. Each is built once and kept.
     */
    fun buildPaths(): Array<Path> {
        lazyPaths?.let { return it }
        val out = Array(nPaths) { LAZY }
        lazyPaths = out
        return out
    }

    /** The path at [i], built if this is the first time it is asked for. */
    fun path(i: Int): Path {
        val all = buildPaths()
        val kept = all[i]
        if (kept !== LAZY) return kept
        val p = buildPath(ops, table[i * 8], pts, table[i * 8 + 2], table[i * 8 + 1])
        p.fillType = if (pathEvenOdd(i)) Path.FillType.EVEN_ODD else Path.FillType.WINDING
        all[i] = p
        return p
    }

    private var lazyPaths: Array<Path>? = null
    private companion object {
        val LAZY = Path()
        val serials = java.util.concurrent.atomic.AtomicInteger()
        /** QVP_NONE as the bridge passes it. */
        const val NONE = -1
    }

    // ── words / text ──
    fun wordKey(i: Int) = words[i].wordKey
    /** The word alone as quran-text writes it, in the encoding of the KFGQPC font: it draws right
     * only with that font. The offsets of letters and tajweed count in it. "" for no such word. */
    fun wordText(i: Int): String = words.getOrNull(i)?.text ?: ""
    /** The word in standard Unicode, without signs: for labels and copying. "" for no such word. */
    fun wordTextStandard(i: Int): String = QvpNative.wordTextStandard(h, i) ?: ""
    /** The signs written beside a word, in printed order. */
    fun wordSigns(i: Int): List<QvpSign> = QvpNative.wordSigns(h, i).toList().chunked(3).map { (kind, side, sign) ->
        QvpSign(QvpSignKind.entries[kind], QvpSignSide.entries[side], sign.toChar().toString())
    }
    /** The sign a path draws, or null. */
    fun pathSign(path: Int): QvpPathSign? = QvpNative.pathSign(h, path)?.let { QvpPathSign(it[0], it[1]) }
    fun findWord(surah: Int, ayah: Int, word: Int): Int = QvpNative.findWord(h, surah, ayah, word)
    fun target(s: String) = Target.parse(s, this)
    fun targetWords(t: Target): IntArray = QvpNative.targetWords(h, t.arr)
    fun targetWords(s: String) = targetWords(target(s))
    /**
     * The text of a target. [standard] takes the words in standard Unicode, false their `text`,
     * which needs the KFGQPC font. [signs] adds the signs: with [standard], the waqf and sajdah
     * signs; without it, every sign.
     */
    fun text(t: Target, standard: Boolean = true, signs: Boolean = true, wordSep: String = " ", lineSep: String = "\n"): String =
        QvpNative.text(h, t.arr, standard, signs, wordSep, lineSep)
    /** [text] of a target string such as `2:255`. */
    fun text(s: String, standard: Boolean = true, signs: Boolean = true, wordSep: String = " ", lineSep: String = "\n") =
        text(target(s), standard, signs, wordSep, lineSep)
    /** The words of the page that match [query], at most [limit] of them (0 = all). */
    fun search(query: String, mode: SearchMode = SearchMode.INCLUDES, normalize: Boolean = true, looseMatch: Boolean = true, limit: Int = 0): List<QvpMatch> {
        val v = QvpNative.search(h, query, mode.id, normalize, looseMatch, limit)
        return List(v.size / 3) { k -> val w = v[k * 3]; QvpMatch(w, v[k * 3 + 1], v[k * 3 + 2] != 0, wordKey(w), words[w].text) }
    }
    fun citation(ws: IntArray): String = QvpNative.citation(h, ws)

    // ── letters: the optional letter layer (NNN.qvl) ──
    /**
     * Attach the page's letter layer. True when the engine took it. The layer appends the pieces
     * cut from joined outlines after the page's own paths, so [nPaths], [ops], [pts], [table] and
     * the length of [colors] grow; this reads them again. A second attach replaces the first, and
     * every rule stays and takes the new layer. False when the engine refused the bytes (another
     * page's layer, a file that does not decode, a file over 1 MiB): then nothing changes.
     */
    fun attachLetters(bytes: ByteArray): Boolean {
        if (QvpNative.attachLetters(h, bytes) != 0) return false
        readGeometry()
        letterLayer = true
        touch()
        return true
    }
    /** Read the geometry again after an attach. Built paths of the page's own paths stay: no
     * index below [pagePaths] changes. A piece is built again the next time it is drawn, since a
     * second attach can put other pieces at the same index. */
    private fun readGeometry() {
        nPaths = QvpNative.pageInfo(h)[6].toInt()
        ops = QvpNative.geomOps(h); pts = QvpNative.geomPts(h); table = QvpNative.geomTable(h)
        val built = lazyPaths ?: return
        val keep = minOf(pagePaths, built.size)
        lazyPaths = Array(nPaths) { if (it < keep) built[it] else LAZY }
    }
    /** True when a letter layer is attached. */
    fun hasLetters(): Boolean = QvpNative.hasLetters(h)
    /** The letters of word [word]: 0 with no layer. */
    fun letterCount(word: Int): Int = QvpNative.letterCount(h, word)
    /** Letter [index] of word [word], with its members, or null when there is no such letter. */
    fun letter(word: Int, index: Int): QvpLetter? =
        QvpNative.letterInfo(h, word, index)?.let { QvpLetter.of(it, letterMembers(word, index)) }
    /** Every letter of word [word], in the word's order. Empty with no layer. */
    fun letters(word: Int): List<QvpLetter> = List(letterCount(word)) { letter(word, it)!! }
    /** The paths of a letter: the bodies first, then the marks in text order. */
    fun letterMembers(word: Int, index: Int): List<QvpLetterMember> =
        QvpLetterMember.list(QvpNative.letterMembers(h, word, index), QvpEngine::markName)
    /** The letter role of a path: a letter's member, a piece included, or a word-level mark
     * (letter -1). Null for a cut path, a path with no letter role, or no layer. */
    fun pathLetter(path: Int): QvpPathLetter? = QvpNative.pathLetter(h, path)?.let { QvpPathLetter(it[0], it[1], it[2]) }
    /** The letter of word [word] that draws the character at code-point offset [at] (its own or
     * a tatweel it draws) or holds a mark there. Null when no letter has it. */
    fun letterAtOffset(word: Int, at: Int): Int? = QvpNative.letterAtOffset(h, word, at).let { if (it == NONE) null else it }
    /** The letters the query finds, as (word, letter index) pairs, in word order and then letter
     * order. The query's part does not filter. Empty for a bad query or no layer. */
    fun findLetters(query: QvpLetterQuery): List<Pair<Int, Int>> {
        val v = QvpNative.findLetters(h, query.ints())
        return List(v.size / 2) { v[it * 2] to v[it * 2 + 1] }
    }

    // ── metadata ──
    fun surahs(): List<QvpSurah> = List(QvpNative.surahCount(h)) { i -> val n = QvpNative.surahNums(h, i)!!; val s = QvpNative.surahNames(h, i)!!
        QvpSurah(n[0].toInt(), n[1].toInt(), n[2] > 0.5f, n[3] > 0.5f, QvpEngine.placeName(n[4].toInt()), n[5].toInt(), s[0], s[1], s[2]) }
    fun divisions(): List<QvpDivision> { val v = QvpNative.divisions(h); return List(v.size / 6) { k -> QvpDivision(Division.entries[v[k * 6]], v[k * 6 + 2], v[k * 6 + 3], v[k * 6 + 4], v[k * 6 + 1], v[k * 6 + 5]) } }
    /** The surah headings in page units: the box a frame fills, and the title ink in it. */
    fun surahHeaders(): List<QvpSurahHeader> = readHeaders(QvpNative.surahHeaders(h))

    /** The same, in viewport px through the current layout: what a host frames. */
    fun surahHeadersView(): List<QvpSurahHeader> = readHeaders(QvpNative.surahHeadersView(h))

    private fun readHeaders(v: FloatArray): List<QvpSurahHeader> = List(v.size / 11) { k ->
        val o = k * 11
        QvpSurahHeader(v[o].toInt(), v[o + 1].toInt(), v[o + 2].toInt(), v[o + 3], v[o + 4], v[o + 5], v[o + 6], v[o + 7], v[o + 8], v[o + 9], v[o + 10])
    }

    fun ayahMarks(): List<QvpAyahMark> = readMarks(QvpNative.ayahMarks(h))

    /** The same marks in viewport px through the current layout: where a reflowed page put them. */
    fun ayahMarksView(): List<QvpAyahMark> = readMarks(QvpNative.ayahMarksView(h))

    private fun readMarks(v: FloatArray): List<QvpAyahMark> = List(v.size / 9) { k -> val o = k * 9; QvpAyahMark(v[o].toInt(), v[o + 1].toInt(), v[o + 2].toInt(), v[o + 3].toInt(), v[o + 4], v[o + 5], v[o + 6], v[o + 7].toInt(), v[o + 8].toInt()) }
    fun ayahMarkOf(surah: Int, ayah: Int) = ayahMarks().firstOrNull { it.surah == surah && it.ayah == ayah }
    fun rosettes(): List<QvpRosette> { val v = QvpNative.rosettes(h); return List(v.size / 8) { k -> val o = k * 8; QvpRosette(v[o], v[o + 1], v[o + 2], v[o + 3], v[o + 4], v[o + 5], v[o + 6], v[o + 7]) } }
    fun sajdahs(): List<QvpSajdah> { val v = QvpNative.sajdahs(h); return List(v.size / 4) { k -> QvpSajdah(v[k * 4], v[k * 4 + 1], v[k * 4 + 2], v[k * 4 + 3]) } }
    fun ayahKeys(): List<Pair<Int, Int>> = QvpNative.ayahKeys(h).map { (it ushr 16) to (it and 0xffff) }
    /** (count on this page, whole ayah is here) */
    fun ayahWordCount(surah: Int, ayah: Int): Pair<Int, Boolean> { val v = QvpNative.ayahWordCount(h, surah, ayah); return v[0] to (v[1] != 0) }
    /** words for n recitation segments, or null when the counts disagree (follow the ayah whole) */
    fun reciteMap(surah: Int, ayah: Int, nSegments: Int): IntArray? = QvpNative.reciteMap(h, surah, ayah, nSegments)
    fun wordLabel(i: Int) = QvpNative.wordLabel(h, i)
    fun ayahLabel(i: Int) = QvpNative.ayahLabel(h, i)

    // ── hit testing ──
    private fun hit(v: FloatArray?) = v?.let { QvpHit(it[0].toInt(), it[1].toInt(), it[2].toInt(), it[3].toInt(), it[4].toInt(), it[5], it[6] > 0.5f) }
    fun hitTestExact(x: Float, y: Float) = hit(QvpNative.hitTestExact(h, x, y))
    fun hitTestExactView(viewX: Float, viewY: Float) = hit(QvpNative.hitTestExactView(h, viewX, viewY))
    /** gap-aware: every point on a printed line resolves to the word the reader meant */
    fun hitTest(x: Float, y: Float, o: QvpHitOptions = QvpHitOptions()) = hit(QvpNative.hitTest(h, x, y, o.maxDistance, o.gapBias, o.preferExact))
    fun hitTestView(viewX: Float, viewY: Float, o: QvpHitOptions = QvpHitOptions()) = hit(QvpNative.hitTestView(h, viewX, viewY, o.maxDistance, o.gapBias, o.preferExact))
    fun lineBands(): List<QvpLineBand> { val v = QvpNative.lineBands(h); return List(v.size / 7) { k -> val o = k * 7; QvpLineBand(v[o].toInt(), v[o + 1].toInt(), v[o + 2], v[o + 3], v[o + 4], v[o + 5], v[o + 6]) } }
    fun hitAreas(gapBias: Float = QvpDefaults.GAP_BIAS): List<QvpHitArea> = readAreas(QvpNative.hitAreas(h, gapBias))
    /** The same partition in viewport px through the current layout. Not [hitAreas] transformed:
     *  a reflowed row's words have other neighbours than a printed line's, so the engine computes it again. */
    fun hitAreasView(gapBias: Float = QvpDefaults.GAP_BIAS): List<QvpHitArea> = readAreas(QvpNative.hitAreasView(h, gapBias))
    /** The letter or mark under a point, in page units. Null with no layer, or when the point is
     * off ink, outside a counter and finds no word within the options. */
    fun hitTestLetter(x: Float, y: Float, o: QvpHitOptions = QvpHitOptions()): QvpLetterHit? =
        QvpNative.hitTestLetter(h, x, y, o.maxDistance, o.gapBias, o.preferExact)?.let { QvpLetterHit.of(it, QvpEngine::markName) }
    /** The same, in viewport px through the current layout, printed or reflowed. */
    fun hitTestLetterView(viewX: Float, viewY: Float, o: QvpHitOptions = QvpHitOptions()): QvpLetterHit? =
        QvpNative.hitTestLetterView(h, viewX, viewY, o.maxDistance, o.gapBias, o.preferExact)?.let { QvpLetterHit.of(it, QvpEngine::markName) }
    private fun readAreas(v: FloatArray): List<QvpHitArea> = List(v.size / 10) { k -> val o = k * 10; QvpHitArea(v[o].toInt(), v[o + 1].toInt(), v[o + 2], v[o + 3], v[o + 4], v[o + 5], v[o + 6], v[o + 7], v[o + 8], v[o + 9]) }

    // ── layout ──
    fun layout(spec: QvpLayoutSpec): QvpLayout {
        val v = QvpNative.layout(h, spec.floats())
        val n = v[6].toInt()
        return QvpLayout(v[0], v[1], v[2], v[3], v[4], v[5], FloatArray(n) { v[10 + it * 3] }, FloatArray(n) { v[11 + it * 3] }, FloatArray(n) { v[12 + it * 3] }, v[7], v[8], v[9]).also { currentLayout = it; touch() }
    }
    /** Leading (page units) that makes this page fill the padded viewport of [spec]; max 0 = unlimited. */
    fun layoutLineSpacingToFill(spec: QvpLayoutSpec, max: Float = 0f): Float = QvpNative.layoutLineSpacingToFill(h, spec.floats(), max)
    /** The share of the padded viewport left empty when the page is fitted to width. */
    fun layoutWastedFraction(spec: QvpLayoutSpec): Float = QvpNative.layoutWastedFraction(h, spec.floats())
    /** The page's height laid out for [spec] at the printed pitch, in viewport px: `contentH` before
     * fill-height adds any leading, padding included. What a host asks before it sizes the canvas.
     * On a page dressed in a border or with labels it is the height that holds them too. */
    fun layoutPrintedHeight(spec: QvpLayoutSpec): Float = QvpNative.layoutPrintedHeight(h, spec.floats())
    /** Read back the layout the page already has, without computing one: what to call after the
     * engine laid the page out itself, as the zoom control does. */
    fun readLayout(): QvpLayout? {
        val v = QvpNative.layoutCurrent(h) ?: return null
        val n = v[6].toInt()
        return QvpLayout(v[0], v[1], v[2], v[3], v[4], v[5], FloatArray(n) { v[12 + it * 3] }, FloatArray(n) { v[13 + it * 3] }, FloatArray(n) { v[14 + it * 3] },
                         v[7], v[8], v[9], v[10] != 0f, v[11].toInt()).also { currentLayout = it; touch() }
    }

    // ── the reader's zoom control ──
    /** One frame of a pinch: `factor` is the distance between the fingers against their distance
     * when they went down, and (x, y) the point between them. */
    fun zoomPinch(spec: QvpLayoutSpec, zoom: QvpZoom, view: QvpView, factor: Float, x: Float, y: Float): QvpZoomChange =
        change(QvpNative.zoomPinch(h, spec.floats(), zoom.floats(), view.floats(), factor, x, y))
    /** The control moved straight to a step: a size button, a double tap, a reset. Step 0 is printed. */
    fun zoomToStep(spec: QvpLayoutSpec, zoom: QvpZoom, step: Int, view: QvpView): QvpZoomChange =
        change(QvpNative.zoomToStep(h, spec.floats(), zoom.floats(), step, view.floats()))
    /** The same control under another policy, keeping the size the reader is at. */
    fun zoomMode(spec: QvpLayoutSpec, zoom: QvpZoom, mode: QvpZoomMode): QvpZoom =
        QvpZoom.of(QvpNative.zoomMode(h, spec.floats(), zoom.floats(), mode.id))
    /** The same control on this page: what a page turn keeps. A step carries as a step. */
    fun zoomCarried(spec: QvpLayoutSpec, zoom: QvpZoom): QvpZoom =
        QvpZoom.of(QvpNative.zoomCarried(h, spec.floats(), zoom.floats()))
    /** `spec` with this control's zoom in it: what the host lays out and draws with. */
    fun zoomSpec(spec: QvpLayoutSpec, zoom: QvpZoom): QvpLayoutSpec {
        val v = QvpNative.zoomSpec(h, spec.floats(), zoom.floats())
        // The control owns the reflow zoom alone, and the engine hands every other field back as
        // the host set it. So the host's own spec carries every knob, and only the zoom is read
        // back. On the printed page the zoom is 0 and the knobs stay: dropping them there would
        // leave the pinch that leaves the printed page to lay it out with the engine's defaults.
        val given = spec.reflow
        val r = when {
            given != null -> given.copy(zoom = v[12])
            v[12] > 0f -> QvpReflowSpec(v[12])
            else -> null
        }
        return spec.copy(reflow = r)
    }
    /** Where a point of the viewport lands in the laid-out page: how a host turns a touch into a
     * [hitTestView]. The inverse of `offset + scale·p`. */
    fun viewToLayout(view: QvpView, viewX: Float, viewY: Float): Pair<Float, Float> =
        QvpNative.viewToLayout(h, view.floats(), viewX, viewY).let { it[0] to it[1] }
    /** Which band of the current layout to keep drawn for [view] and a viewport: the whole page when it
     * fits, otherwise two screens around the reader. The top moves in steps, so a pan inside one step
     * redraws nothing; pass `top` and `top + height` to [layoutDrawList]. [maxHeight] is the tallest
     * band the host can draw and [maxPixels] the pixels it keeps for one, both in viewport px; 0 takes
     * [QvpDefaults.MAX_INK_HEIGHT] and no pixel limit. The pixel limit never takes the band below
     * one screen. */
    fun layoutInkBand(view: QvpView, viewportW: Float, viewportH: Float, maxHeight: Float = 0f, maxPixels: Float = 0f): QvpInkBand =
        QvpNative.layoutInkBand(h, view.floats(), viewportW, viewportH, maxHeight, maxPixels).let { QvpInkBand(it[0], it[1]) }
    /** The reflow zoom one step of this page's control means; step 0 is the printed page. */
    fun zoomAtStep(spec: QvpLayoutSpec, step: Int): Float = QvpNative.zoomAtStep(h, spec.floats(), step)
    /** The zoom steps this page ships with, lowest first. Zoom 1, the printed page, is the step before them. */
    fun zoomSteps(spec: QvpLayoutSpec): FloatArray = QvpNative.zoomSteps(h, spec.floats())
    /** The zoom each step of a reader's control lands on for this page, searched rather than read. */
    fun zoomLevels(spec: QvpLayoutSpec, nominals: FloatArray? = null, band: Float = 0f): FloatArray = QvpNative.zoomLevels(h, spec.floats(), nominals, band)
    /** Every zoom the search weighs for one step, as {zoom, cost} pairs. */
    fun zoomLevelCandidates(spec: QvpLayoutSpec, nominal: Float, band: Float = 0f, floor: Float = 0f): FloatArray =
        QvpNative.zoomLevelCandidates(h, spec.floats(), nominal, band, floor)
    /** The largest reflow zoom at which every word of this page still fits a row. */
    fun reflowMaxZoom(spec: QvpLayoutSpec): Float = QvpNative.reflowMaxZoom(h, spec.floats())
    /** What a sideways drag on this page means: pan it, or turn the page. */
    fun sidewaysDrag(zoom: QvpZoom, view: QvpView, fitScale: Float = 0f): QvpSideways =
        if (QvpNative.sidewaysDrag(h, zoom.floats(), view.floats(), fitScale) == 1) QvpSideways.TURN_PAGE else QvpSideways.PAN
    private fun change(v: FloatArray) = QvpZoomChange(QvpZoom.of(v), QvpView(v[3], v[4], v[5]), v[6] != 0f)
        .also { if (it.relaid) readLayout() }

    // ── a reflowed page: where the ink went ──
    /** Everything the current layout draws, in drawing order. `band` holds it to a band of the
     * laid-out page, in viewport px; null draws the whole page. */
    fun layoutDrawList(band: Pair<Float, Float>? = null): List<QvpDraw> {
        val v = QvpNative.layoutDrawList(h, band?.first ?: 0f, band?.second ?: 0f)
        return (0 until v.size / 2).map { QvpDraw(v[it * 2], v[it * 2 + 1]) }
    }
    /** Counts up when the draw list can change while the layout and the band stay the same: a
     * letter layer is attached, or a cut path starts or stops drawing as its pieces. 0 on a page
     * with no layer. Key a kept draw list on it. Per frame: [tick], then [colors] or
     * [styledPaths], then this, then [layoutDrawList] when it, the layout or the band changed. */
    fun layoutDrawRevision(): Int = QvpNative.layoutDrawRevision(h)
    /** What a draw list's placement indexes: every group, then every repeat. */
    fun layoutPlacements(): List<QvpPlacement> {
        val v = QvpNative.layoutPlacements(h)
        return (0 until v.size / 4).map { QvpPlacement(v[it * 4], v[it * 4 + 1], v[it * 4 + 2], v[it * 4 + 3]) }
    }
    /** The words of a reflowed row, in reading order. */
    fun rowWords(row: Int): IntArray = QvpNative.layoutRowWords(h, row)
    /** The row a word landed on in a reflowed layout, or null. */
    fun wordRow(word: Int): Int? = QvpNative.layoutWordRow(h, word).let { if (it == -1) null else it }

    /** The grid this page is laid out inside. */
    val grid: QvpGrid get() = QvpNative.pageGrid(h).let { QvpGrid(it[0].toInt(), it[1]) }
    fun wordBoundsView(i: Int): FloatArray? = QvpNative.wordBoundsView(h, i)

    // ── styles (handles undo exactly) ──
    /**
     * Colour the paths [sel] selects on [layer]; the handle undoes it. A change of paint runs at the longer of
     * the old and the new transition time, so a rule with none fades in over one that has one;
     * `docs/reference/styles.md` shows how to change at once. Call [tick] before a read such as [cropSvg].
     */
    fun style(sel: Selector, rgba: Int, transitionMs: Int = 0, layer: Int = QvpLayer.BASE): Int = QvpNative.styleAdd(h, layer, sel.arr, rgba, transitionMs).also { touch() }
    fun styleTarget(t: Target, rgba: Int, transitionMs: Int = 0, layer: Int = QvpLayer.BASE): Int = QvpNative.styleAddTarget(h, layer, t.arr, rgba, transitionMs).also { touch() }
    /** One rule for the letters the query finds, and the query's part of each. The scope resolves
     * to words now; the rest takes the letter layer each time the rules run, so with no layer the
     * rule waits for one. 0 for a bad query (a part above 2, a text that is no Unicode scalar). */
    fun styleLetters(query: QvpLetterQuery, rgba: Int, transitionMs: Int = 0, layer: Int = QvpLayer.BASE): Int =
        QvpNative.styleAddLetters(h, layer, query.ints(), rgba, transitionMs).also { touch() }
    /** Colour the page as a tajweed scheme does, under one handle: [removeStyle] takes it back and
     * [recolorStyle] gives it one colour. [classIndex] is one class of the scheme, null for every
     * class; [rgba] replaces the scheme's colour (a dark theme's, say), null keeps each class's own.
     * The rules take letters, so they select nothing until the page has its letter layer. 0 for a
     * class the scheme lacks. */
    fun styleTajweed(tajweed: QvpTajweed, classIndex: Int? = null, rgba: Int? = null, transitionMs: Int = 0, layer: Int = QvpLayer.THEME): Int =
        QvpNative.styleAddTajweed(h, layer, tajweed.handle, classIndex ?: NONE, rgba ?: 0, transitionMs).also { touch() }
    /** The tajweed class that colours character [at] of the `text` of word [word], as an index of the
     * scheme's classes, or null. With [hitTestLetterView]: the class of the letter under a finger. */
    fun tajweedClassAt(tajweed: QvpTajweed, word: Int, at: Int): Int? =
        QvpNative.tajweedClassAt(h, tajweed.handle, word, at).let { if (it == NONE) null else it }
    fun removeStyle(handle: Int) = QvpNative.styleRemove(h, handle).also { touch() }
    fun recolorStyle(handle: Int, rgba: Int, transitionMs: Int = 0) = QvpNative.styleRecolor(h, handle, rgba, transitionMs).also { touch() }
    fun hide(sel: Selector): Int = QvpNative.hide(h, sel.arr).also { touch() }
    fun clearStyles() = QvpNative.styleClear(h).also { touch() }
    fun clearLayer(layer: Int) = QvpNative.styleClearLayer(h, layer).also { touch() }
    fun setDefaultColor(rgba: Int) { defaultInk = rgba; QvpNative.styleDefaultColor(h, rgba); touch() }
    fun theme(t: QvpTheme): Int {
        val z = { c: Int? -> c ?: 0 }
        val base = intArrayOf(z(t.ink), z(t.diacritics), z(t.dots), z(t.waqf), z(t.sifr), z(t.ayahMark), z(t.ayahNumber), z(t.surahHeader), t.transitionMs)
        val marks = t.marks.flatMap { (m, c) -> listOf(markId(m), c) }.toIntArray()
        return QvpNative.theme(h, base + marks).also { touch() }
    }
    fun styleHandles(): IntArray = QvpNative.styleHandles(h)

    // ── clock & display list ──
    /** advance animations; true while something is still moving */
    fun tick(nowMs: Double): Boolean {
        val moving = QvpNative.tick(h, nowMs)
        // the tick that ends an animation puts the colours and bands at their end, so it counts too
        if (moving || clockMoving) clockRevision++
        clockMoving = moving
        return moving
    }
    fun colors(): IntArray = QvpNative.colors(h)
    /** flat pairs [pathIdx, rgba, ...] for paths ≠ default ink */
    fun styledPaths(): IntArray = QvpNative.styledPaths(h)
    fun colorOf(path: Int) = QvpNative.colorOf(h, path)

    // ── highlights ──
    fun highlight(t: Target, style: QvpHighlightStyle = QvpHighlightStyle()): Int = QvpNative.highlight(h, t.arr, style.ints(), style.floats()).also { touch() }
    fun highlight(s: String, style: QvpHighlightStyle = QvpHighlightStyle()) = highlight(target(s), style)
    fun moveHighlight(handle: Int, t: Target) = QvpNative.moveHighlight(h, handle, t.arr).also { touch() }
    fun restyleHighlight(handle: Int, style: QvpHighlightStyle) = QvpNative.restyleHighlight(h, handle, style.ints(), style.floats()).also { touch() }
    fun removeHighlight(handle: Int) = QvpNative.removeHighlight(h, handle).also { touch() }
    fun clearHighlights() = QvpNative.clearHighlights(h).also { touch() }
    fun highlightHandles(): IntArray = QvpNative.highlightHandles(h)
    fun highlightWords(handle: Int): IntArray = QvpNative.highlightWords(h, handle)
    private fun boxes(v: IntArray): List<QvpBox> = List(v.size / 8) { k -> val o = k * 8; QvpBox(v[o], v[o + 1], Float.fromBits(v[o + 2]), Float.fromBits(v[o + 3]), Float.fromBits(v[o + 4]), Float.fromBits(v[o + 5]), v[o + 6], Float.fromBits(v[o + 7])) }
    /** animated band boxes in viewport px; draw each id as one nonzero path behind the ink */
    fun highlightBoxesView(): List<QvpBox> = boxes(QvpNative.highlightBoxesView(h))
    fun wordBands(ws: IntArray, height: BandHeight = BandHeight.LINE_SPACING, padX: Float = QvpDefaults.HIGHLIGHT_PAD_X, padY: Float = QvpDefaults.HIGHLIGHT_PAD_Y) = boxes(QvpNative.wordBands(h, ws, height.id, padX, padY))
    /** The same bands in viewport px through the current layout: one box per row the words
     *  occupy, where a reflowed page has moved them. A host that draws its own underlines or
     *  ayah marks reads these, never the printed page's boxes. */
    fun wordBandsView(ws: IntArray, height: BandHeight = BandHeight.LINE_SPACING, padX: Float = QvpDefaults.HIGHLIGHT_PAD_X, padY: Float = QvpDefaults.HIGHLIGHT_PAD_Y) = boxes(QvpNative.wordBandsView(h, ws, height.id, padX, padY))

    // ── selection ──
    fun select(anchor: Int, focus: Int = anchor) = QvpNative.select(h, anchor, focus).also { touch() }
    fun clearSelection() = QvpNative.select(h, -1, -1).also { touch() }
    /** The band that follows the selection from now on, or null for none. The engine draws it,
     * moves it and takes it away as the selection changes. */
    fun selectionBand(style: QvpHighlightStyle?) = QvpNative.selectionBand(h, style?.ints(), style?.floats()).also { touch() }
    /** What a page view says of itself to a screen reader. */
    fun pageLabel(language: QvpLanguage = QvpLanguage.ENGLISH): String = QvpNative.pageLabel(h, language.id)
    /** [pageLabel], then the surahs of the running head by their names in [atlas], and the juz:
     * "Mushaf page 42, Surah Baqarah, Juz 3". */
    fun pageLabel(atlas: QvpAtlas, language: QvpLanguage = QvpLanguage.ENGLISH): String =
        QvpNative.pageLabelWithAtlas(h, atlas.handle, language.id)
    /** Where the current layout put decoration [index], like one placement of the layout: on a
     * printed page its line's shift, on a reflowed one the place its own group landed. Null with
     * no layout, no such decoration, or one a
     * reflow leaves out. */
    fun decorationPlacement(index: Int): QvpPlacement? =
        QvpNative.decorationPlacement(h, index)?.let { QvpPlacement(it[0], it[1], it[2], it[3]) }
    fun selection(): IntArray = QvpNative.selection(h)
    /** The text of the selection, as [text] gives it; [citation] adds the ayahs it comes from. */
    fun selectionText(standard: Boolean = true, signs: Boolean = true, citation: Boolean = false) =
        QvpNative.selectionText(h, standard, signs, citation)

    // ── memorisation ──
    fun mask(t: Target, mode: MaskMode = MaskMode.HIDE) = QvpNative.mask(h, t.arr, mode.id).also { touch() }
    fun maskFrom(wordIndex: Int, mode: MaskMode = MaskMode.HIDE) = QvpNative.maskFrom(h, wordIndex, mode.id).also { touch() }
    fun maskOptions(blockColor: Int = QvpDefaults.MASK_BLOCK, padX: Float = QvpDefaults.MASK_PAD, padY: Float = QvpDefaults.MASK_PAD, radius: Float = QvpDefaults.MASK_RADIUS, reverse: Boolean = false) = QvpNative.maskOptions(h, blockColor, padX, padY, radius, reverse).also { touch() }
    /** Fade `HIDE` words in and out over [ms] on the engine clock; 0 = instant. [unmask] resets it. */
    fun maskTransition(transitionMs: Int) = QvpNative.maskTransition(h, transitionMs.coerceAtLeast(0)).also { touch() }
    fun unmaskNext(n: Int = 1) = QvpNative.unmaskNext(h, n).also { touch() }
    fun maskBack(n: Int = 1) = QvpNative.maskBack(h, n).also { touch() }
    fun unmaskWord(wordIndex: Int) = QvpNative.unmaskWord(h, wordIndex).also { touch() }
    fun maskWord(wordIndex: Int) = QvpNative.maskWord(h, wordIndex).also { touch() }
    fun unmaskAll() = QvpNative.unmaskAll(h).also { touch() }
    fun maskAll() = QvpNative.maskAll(h).also { touch() }
    fun removeMask() = QvpNative.removeMask(h).also { touch() }
    fun maskHidden(): IntArray = QvpNative.maskHidden(h)
    fun maskWords(): IntArray = QvpNative.maskWords(h)
    fun maskBoxesView(): List<QvpBox> = boxes(QvpNative.maskBoxesView(h))
    /** The records behind [highlightBoxesView] and [maskBoxesView], eight ints a box, for a
     * renderer that builds its paths from them without a [QvpBox] for each. */
    internal fun highlightBoxRecords(): IntArray = QvpNative.highlightBoxesView(h)
    internal fun maskBoxRecords(): IntArray = QvpNative.maskBoxesView(h)
    /** greyed page with a lit window; returns steps */
    fun revealStart(lit: Int = QvpDefaults.REVEAL_LIT, byAyah: Boolean = false, grey: Int = QvpDefaults.REVEAL_GREY, ink: Int = QvpDefaults.INK, ayahMarks: Boolean = true, transitionMs: Int = 0) = QvpNative.revealStart(h, lit, byAyah, grey, ink, ayahMarks, transitionMs).also { touch() }
    fun revealGoto(at: Long) = QvpNative.revealGoto(h, at).also { touch() }
    fun revealPosition(): Long? = QvpNative.revealPosition(h).let { if (it == -2L) null else it }
    fun revealStepCount() = QvpNative.revealStepCount(h)
    fun revealStepOf(wordIndex: Int) = QvpNative.revealStepOf(h, wordIndex)
    fun revealStop() = QvpNative.revealStop(h).also { touch() }

    // ── crop ──
    fun cropBounds(t: Target, pad: Float = QvpDefaults.CROP_PAD, keepAyahMarks: Boolean = true): QvpCropBounds? = QvpNative.cropBounds(h, t.arr, pad, keepAyahMarks)?.let { QvpCropBounds(it[0], it[1], it[2], it[3], it[4].toInt(), it[5].toInt()) }
    /** standalone SVG with the current colours; background alpha 0 = transparent */
    fun cropSvg(t: Target, pad: Float = QvpDefaults.CROP_PAD, keepAyahMarks: Boolean = true, background: Int = 0): String? = QvpNative.cropSvg(h, t.arr, pad, keepAyahMarks, background)

    /** Free the native page. A second call does nothing. */
    override fun close() = nativeHandle.close()
}

/** Cross-page lookup from atlas.qva. */
class QvpAtlas(bytes: ByteArray) : AutoCloseable {
    private val nativeHandle = NativeHandle("QvpAtlas", QvpNative.atlasLoad(bytes), QvpNative::atlasFree)
    private val h: Long get() = nativeHandle.get()
    /** The engine's handle, for the calls of a page that take an atlas. */
    internal val handle: Long get() = h
    init { require(nativeHandle.isOpen) { "qvp_atlas_load failed: ${QvpNative.lastError()}" } }
    val isClosed: Boolean get() = !nativeHandle.isOpen
    private fun surah(v: Array<String>?) = v?.let { QvpAtlasSurah(it[0].toInt(), it[1].toInt(), it[2].toInt(), QvpEngine.placeName(it[3].toIntOrNull() ?: 255), it[4], it[5], it[6]) }
    fun pageOf(surah: Int, ayah: Int): Int? = QvpNative.atlasPageOf(h, surah, ayah).let { if (it < 0) null else it }
    fun pageRange(page: Int): Pair<Pair<Int, Int>, Pair<Int, Int>>? = QvpNative.atlasPageRange(h, page)?.let { (it[0] to it[1]) to (it[2] to it[3]) }
    fun pageCount() = QvpNative.atlasPageCount(h)
    /** The whole atlas as JSON. */
    fun json(): String = QvpNative.atlasJson(h)
    fun surah(n: Int) = surah(QvpNative.atlasSurah(h, n))
    fun surahs(): List<QvpAtlasSurah> = List(QvpNative.atlasSurahCount(h)) { surah(QvpNative.atlasSurahAt(h, it))!! }
    fun pageOfSurah(n: Int) = surah(n)?.page
    fun division(division: Division, n: Int): QvpAtlasRubuAlHizb? = QvpNative.atlasDivision(h, division.id, n)?.let { QvpAtlasRubuAlHizb(it[0], it[1], it[2], it[3]) }
    fun juz(n: Int) = division(Division.JUZ, n)
    fun hizb(n: Int) = division(Division.HIZB, n)
    fun rubuAlHizb(n: Int) = division(Division.RUBU_AL_HIZB, n)
    fun divisionOf(division: Division, surah: Int, ayah: Int): Int? = QvpNative.atlasDivisionOf(h, division.id, surah, ayah).let { if (it < 0) null else it }
    fun juzOf(surah: Int, ayah: Int) = divisionOf(Division.JUZ, surah, ayah)
    fun pagesOfJuz(n: Int): Pair<Int, Int>? = QvpNative.atlasPagesOfJuz(h, n)?.let { it[0] to it[1] }
    fun searchSurahs(text: String): List<QvpAtlasSurah> = QvpNative.atlasSearchSurahs(h, text).toList().mapNotNull { n -> surah(n) }
    /** Free the native atlas. A second call does nothing. */
    override fun close() = nativeHandle.close()
}
