package ws.quran.qvp.rn

import com.facebook.react.bridge.*
import com.facebook.react.module.annotations.ReactModule
import com.facebook.react.uimanager.UIManagerHelper
import java.util.concurrent.CountDownLatch
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors
import java.util.concurrent.RejectedExecutionException
import ws.quran.qvp.*
import ws.quran.qvp.Target

/**
 * Promise-based queries on the page behind a `<QvpPageView />` (looked up by react tag) plus engine-wide
 * helpers and the atlas. Names follow docs/API.md.
 *
 * Two threads run the calls. The query thread, which this module owns, runs every call that reads
 * only what a page fixed when it loaded: its words, ayahs, lines, text, search, metadata and crop
 * box. It also runs the engine-wide helpers and owns the atlases. A long query on it does not hold
 * up a frame. The view keeps the page open while a query reads it ([QvpRnPageView.read]). Every
 * call that reads or changes the layout, the view, styles, colours, the selection, the mask, the
 * reveal or the dress runs on the UI thread, where the view draws.
 *
 * A page with a letter layer changes as it draws: its draw list and draw revision bring the
 * engine's style state up to date, and the engine allows one thread at a time per page. On such
 * a page every query runs on the UI thread too, in the order the queries were queued. The letter
 * calls always run there, after the queries queued before them.
 */
@ReactModule(name = QvpModule.NAME)
class QvpModule(private val ctx: ReactApplicationContext) : ReactContextBaseJavaModule(ctx) {
    override fun getName() = NAME
    /** The query thread. The atlases below are touched only on it. */
    private val queries: ExecutorService = Executors.newSingleThreadExecutor { r -> Thread(r, "qvp-rn-query").apply { isDaemon = true } }
    private val atlases = HashMap<Int, QvpAtlas>()
    private val atlasByUri = HashMap<String, Int>()
    private var nextAtlas = 1

    private fun view(tag: Int): QvpRnPageView? = QvpRegistry.get(tag) ?: runCatching { UIManagerHelper.getUIManagerForReactTag(ctx, tag)?.resolveView(tag) as? QvpRnPageView }.getOrNull()
    // Every @ReactMethod must be `void` for the TurboModule interop layer: these helpers return Unit on purpose.
    private fun settle(promise: Promise, block: () -> Any?) {
        try { promise.resolve(Marshal.toJs(block())) } catch (e: Throwable) { promise.reject("qvp", e.message ?: e.toString(), e) }
    }
    private fun ui(promise: Promise, block: () -> Any?) { UiThreadUtil.runOnUiThread { settle(promise, block) } }
    /** Run [task] on the query thread, or reject when the module is gone. */
    private fun queue(promise: Promise, task: () -> Unit) {
        try { queries.execute(task) } catch (e: RejectedExecutionException) { promise.reject("qvp", "QvpModule was invalidated", e) }
    }
    /** An engine-wide call, or an atlas call, on the query thread. */
    private fun off(promise: Promise, block: () -> Any?) = queue(promise) { settle(promise, block) }
    /**
     * A read-only page query on the query thread, with the page held open until it returns. A view
     * the registry does not hold (not attached yet, or detached) is found through the UIManager,
     * which only the UI thread may call, so that query runs there as before.
     */
    private fun readPage(tag: Int, promise: Promise, block: (QvpRnPageView, QvpPage) -> Any?) = queue(promise) {
        val v = QvpRegistry.get(tag)
        if (v == null) { withPage(tag, promise, block); return@queue }
        val ran = v.readShared { p -> settle(promise) { block(v, p ?: throw IllegalStateException("QvpPageView $tag has no page loaded")) } }
        // The page has a letter layer, so the view's draws change it: run the query where it draws.
        if (!ran) onUiAndWait(tag, promise, block)
    }
    /**
     * A page call on the UI thread that the queries queued before it see done, and that is done
     * before the queries queued after it start: the query thread waits for it. It holds no page
     * open while it waits, so the UI thread never waits for it in turn.
     */
    private fun inOrder(tag: Int, promise: Promise, block: (QvpRnPageView, QvpPage) -> Any?) = queue(promise) { onUiAndWait(tag, promise, block) }
    /** The body of [inOrder], on the query thread: run [block] on the UI thread and wait for it. */
    private fun onUiAndWait(tag: Int, promise: Promise, block: (QvpRnPageView, QvpPage) -> Any?) {
        val done = CountDownLatch(1)
        UiThreadUtil.runOnUiThread {
            try {
                settle(promise) {
                    val v = view(tag) ?: throw IllegalStateException("no QvpPageView with tag $tag")
                    block(v, v.page ?: throw IllegalStateException("QvpPageView $tag has no page loaded"))
                }
            } finally { done.countDown() }
        }
        try { done.await() } catch (_: InterruptedException) { Thread.currentThread().interrupt() }
    }
    private fun withPage(tag: Int, promise: Promise, block: (QvpRnPageView, QvpPage) -> Any?) {
        ui(promise) {
            val v = view(tag) ?: throw IllegalStateException("no QvpPageView with tag $tag")
            val p = v.page ?: throw IllegalStateException("QvpPageView $tag has no page loaded")
            block(v, p)
        }
    }
    private fun withAtlas(id: Int, promise: Promise, block: (QvpAtlas) -> Any?) = off(promise) { block(atlases[id] ?: throw IllegalStateException("no atlas $id")) }
    private fun opt(m: ReadableMap?): Map<String, Any?> = m?.toHashMap() ?: emptyMap()
    /** A target argument as plain values. A query reads its arguments this way on the calling
     * thread, before it is queued, since the bridge's argument objects belong to the call. */
    private fun plain(d: Dynamic): Any? = when (d.type) {
        ReadableType.String -> d.asString(); ReadableType.Number -> d.asDouble(); ReadableType.Array -> d.asArray()?.toArrayList(); ReadableType.Map -> d.asMap()?.toHashMap(); else -> null }
    private fun tgt(d: Dynamic, p: QvpPage): Target = Marshal.target(plain(d), p)
    private fun ints(a: ReadableArray?): IntArray = a?.toArrayList()?.mapNotNull { (it as? Number)?.toInt() }?.toIntArray() ?: IntArray(0)

    // ── page facts ──
    @ReactMethod fun info(tag: Int, promise: Promise) = readPage(tag, promise) { v, p -> Marshal.pageInfo(p) + mapOf("loadMs" to v.loadMs, "bytes" to v.pageBytes) }
    @ReactMethod fun words(tag: Int, promise: Promise) = readPage(tag, promise) { v, p -> v.words(p).all() }
    @ReactMethod fun word(tag: Int, index: Int, promise: Promise) = readPage(tag, promise) { v, p -> v.words(p).word(index) }
    @ReactMethod fun ayahs(tag: Int, promise: Promise) = readPage(tag, promise) { _, p -> p.ayahs.map { Marshal.ayah(it) } }
    @ReactMethod fun lines(tag: Int, promise: Promise) = readPage(tag, promise) { _, p -> p.lines.map { Marshal.line(it) } }
    @ReactMethod fun decorations(tag: Int, promise: Promise) = readPage(tag, promise) { _, p -> p.decorations.map { Marshal.decoration(it) } }
    @ReactMethod fun findWord(tag: Int, s: Int, a: Int, w: Int, promise: Promise) = readPage(tag, promise) { _, p -> p.findWord(s, a, w) }
    @ReactMethod fun targetWords(tag: Int, target: Dynamic, promise: Promise) { val t = plain(target); readPage(tag, promise) { _, p -> p.targetWords(Marshal.target(t, p)).toList() } }
    @ReactMethod fun wordText(tag: Int, index: Int, promise: Promise) = readPage(tag, promise) { _, p -> p.wordText(index) }
    @ReactMethod fun wordTextStandard(tag: Int, index: Int, promise: Promise) = readPage(tag, promise) { _, p -> p.wordTextStandard(index) }
    @ReactMethod fun wordSigns(tag: Int, index: Int, promise: Promise) = readPage(tag, promise) { _, p -> p.wordSigns(index).map { Marshal.sign(it) } }
    @ReactMethod fun pathSign(tag: Int, path: Int, promise: Promise) = readPage(tag, promise) { _, p -> p.pathSign(path)?.let { Marshal.pathSign(it) } }

    // ── letters: the optional letter layer (NNN.qvl) ──
    // On the UI thread, in order with the queries: the attach grows the page's path table, and
    // with a layer the view's draw changes the page (see the class comment). A `styles` rule with
    // `letters` colours letters; the hosted view reads the draw revision as it draws.
    /** Attach the layer a URI names. The bytes are read on the query thread. True when the engine took it. */
    @ReactMethod fun attachLetters(tag: Int, uri: String, promise: Promise) = queue(promise) {
        val bytes = try { QvpRnBytes.read(ctx, uri) } catch (e: Exception) { promise.reject("qvp", e.message ?: e.toString(), e); return@queue }
        onUiAndWait(tag, promise) { v, p -> v.attachLetters(p, bytes, uri) }
    }
    @ReactMethod fun hasLetters(tag: Int, promise: Promise) = inOrder(tag, promise) { _, p -> p.hasLetters() }
    @ReactMethod fun letters(tag: Int, word: Int, promise: Promise) = inOrder(tag, promise) { _, p -> p.letters(word).map { Marshal.letter(it) } }
    @ReactMethod fun pathLetter(tag: Int, path: Int, promise: Promise) = inOrder(tag, promise) { _, p -> p.pathLetter(path)?.let { Marshal.pathLetter(it) } }
    @ReactMethod fun letterAtOffset(tag: Int, word: Int, at: Int, promise: Promise) = inOrder(tag, promise) { _, p -> p.letterAtOffset(word, at) }
    @ReactMethod fun findLetters(tag: Int, query: ReadableMap?, promise: Promise) { val q = opt(query)
        inOrder(tag, promise) { _, p -> Marshal.foundLetters(p.findLetters(Marshal.letterQuery(q, p))) } }
    /** The letter or mark under a point in page units. */
    @ReactMethod fun hitTestLetter(tag: Int, x: Double, y: Double, opts: ReadableMap?, promise: Promise) { val o = opt(opts)
        inOrder(tag, promise) { _, p -> p.hitTestLetter(x.toFloat(), y.toFloat(), hitOptions(o))?.let { Marshal.letterHit(it) } } }
    /** The same at a point in view dp, as [hitTestView] takes it. */
    @ReactMethod fun hitTestLetterView(tag: Int, x: Double, y: Double, opts: ReadableMap?, promise: Promise) { val o = opt(opts)
        inOrder(tag, promise) { v, p -> val d = v.resources.displayMetrics.density
            val (lx, ly) = p.viewToLayout(QvpView(v.inner.viewScale, v.inner.viewOx, v.inner.viewOy), (x * d).toFloat(), (y * d).toFloat())
            p.hitTestLetterView(lx, ly, hitOptions(o))?.let { Marshal.letterHit(it) } } }

    // ── metadata ──
    @ReactMethod fun surahs(tag: Int, promise: Promise) = readPage(tag, promise) { _, p -> p.surahs().map { Marshal.surah(it) } }
    @ReactMethod fun divisions(tag: Int, promise: Promise) = readPage(tag, promise) { _, p -> p.divisions().map { Marshal.division(it) } }
    @ReactMethod fun surahHeaders(tag: Int, promise: Promise) = withPage(tag, promise) { _, p -> p.surahHeaders().map { Marshal.surahHeader(it) } }
    @ReactMethod fun surahHeadersView(tag: Int, promise: Promise) = withPage(tag, promise) { _, p -> p.surahHeadersView().map { Marshal.surahHeader(it) } }
    @ReactMethod fun ayahMarks(tag: Int, promise: Promise) = readPage(tag, promise) { _, p -> p.ayahMarks().map { Marshal.ayahMark(it) } }
    @ReactMethod fun ayahMarksView(tag: Int, promise: Promise) = withPage(tag, promise) { _, p -> p.ayahMarksView().map { Marshal.ayahMark(it) } }
    @ReactMethod fun rosettes(tag: Int, promise: Promise) = readPage(tag, promise) { _, p -> p.rosettes().map { Marshal.rosette(it) } }
    @ReactMethod fun sajdahs(tag: Int, promise: Promise) = readPage(tag, promise) { _, p -> p.sajdahs().map { Marshal.sajdah(it) } }
    @ReactMethod fun ayahKeys(tag: Int, promise: Promise) = readPage(tag, promise) { _, p -> p.ayahKeys().map { mapOf("surah" to it.first, "ayah" to it.second, "ayahKey" to "${it.first}:${it.second}") } }
    @ReactMethod fun ayahWordCount(tag: Int, s: Int, a: Int, promise: Promise) = readPage(tag, promise) { _, p -> p.ayahWordCount(s, a).let { mapOf("count" to it.first, "isComplete" to it.second) } }
    @ReactMethod fun reciteMap(tag: Int, s: Int, a: Int, n: Int, promise: Promise) = readPage(tag, promise) { _, p -> p.reciteMap(s, a, n)?.toList() }
    @ReactMethod fun wordLabel(tag: Int, i: Int, promise: Promise) = readPage(tag, promise) { _, p -> p.wordLabel(i) }
    @ReactMethod fun ayahLabel(tag: Int, i: Int, promise: Promise) = readPage(tag, promise) { _, p -> p.ayahLabel(i) }
    @ReactMethod fun pageLabel(tag: Int, language: String, atlas: Int, promise: Promise) = readPage(tag, promise) { _, p ->
        val lang = if (language == "ar") QvpLanguage.ARABIC else QvpLanguage.ENGLISH
        val named = atlases[atlas]
        if (named == null) p.pageLabel(lang) else p.pageLabel(named, lang)
    }
    @ReactMethod fun decorationPlacement(tag: Int, i: Int, promise: Promise) = withPage(tag, promise) { _, p ->
        p.decorationPlacement(i)?.let { mapOf("dx" to it.dx, "dy" to it.dy, "kx" to it.kx, "ky" to it.ky) } }

    // ── text & search ──
    @ReactMethod fun text(tag: Int, target: Dynamic, opts: ReadableMap?, promise: Promise) { val t = plain(target); val o = opt(opts)
        readPage(tag, promise) { _, p -> p.text(Marshal.target(t, p), o["standard"] != false, o["signs"] != false, (o["wordSep"] as? String) ?: " ", (o["lineSep"] as? String) ?: "\n") } }
    @ReactMethod fun search(tag: Int, query: String, opts: ReadableMap?, promise: Promise) { val o = opt(opts)
        readPage(tag, promise) { _, p -> p.search(query, Marshal.searchMode(o["mode"]), o["normalize"] != false, o["looseMatch"] != false, (o["limit"] as? Number)?.toInt() ?: 0).map { Marshal.match(it) } } }
    @ReactMethod fun citation(tag: Int, words: ReadableArray, promise: Promise) { val ws = ints(words); readPage(tag, promise) { _, p -> p.citation(ws) } }
    @ReactMethod fun arabic(op: String, s: String, promise: Promise) = off(promise) { when (op) { "strip" -> QvpEngine.strip(s); "fold" -> QvpEngine.fold(s); "normalize" -> QvpEngine.normalize(s); "loose", "looseKey" -> QvpEngine.looseKey(s); else -> s } }

    // ── hit testing / layout (the view already does gestures; these are for scroll-into-view etc.) ──
    private fun hitOptions(o: Map<String, Any?>) = QvpHitOptions((o["maxDistance"] as? Number)?.toFloat() ?: QvpDefaults.TAP_DISTANCE, (o["gapBias"] as? Number)?.toFloat() ?: QvpDefaults.GAP_BIAS, o["preferExact"] != false)
    /** Exact hit at a point in page units: the outline under the point, else the box of a word or a decoration. */
    @ReactMethod fun hitTestExact(tag: Int, x: Double, y: Double, promise: Promise) = withPage(tag, promise) { _, p -> p.hitTestExact(x.toFloat(), y.toFloat())?.let { Marshal.hit(p, it) } }
    /** Gap-aware hit at a point in page units. */
    @ReactMethod fun hitTest(tag: Int, x: Double, y: Double, opts: ReadableMap?, promise: Promise) = withPage(tag, promise) { _, p -> p.hitTest(x.toFloat(), y.toFloat(), hitOptions(opt(opts)))?.let { Marshal.hit(p, it) } }
    /** Exact hit at a point in view dp (density and pan/zoom removed here, the layout in the engine). */
    @ReactMethod fun hitTestExactView(tag: Int, x: Double, y: Double, promise: Promise) = withPage(tag, promise) { v, p -> val d = v.resources.displayMetrics.density
        val (lx, ly) = p.viewToLayout(QvpView(v.inner.viewScale, v.inner.viewOx, v.inner.viewOy), (x * d).toFloat(), (y * d).toFloat())
        p.hitTestExactView(lx, ly)?.let { Marshal.hit(p, it) } }
    @ReactMethod fun hitTestView(tag: Int, x: Double, y: Double, opts: ReadableMap?, promise: Promise) = withPage(tag, promise) { v, p ->
        val o = opt(opts); val d = v.resources.displayMetrics.density
        val (lx, ly) = p.viewToLayout(QvpView(v.inner.viewScale, v.inner.viewOx, v.inner.viewOy), (x * d).toFloat(), (y * d).toFloat())
        p.hitTestView(lx, ly, hitOptions(o))?.let { Marshal.hit(p, it) } }
    @ReactMethod fun wordBoundsView(tag: Int, i: Int, promise: Promise) = withPage(tag, promise) { v, p -> val d = v.resources.displayMetrics.density
        p.wordBoundsView(i)?.let { b -> mapOf("x0" to (v.inner.viewOx + b[0] * v.inner.viewScale) / d, "y0" to (v.inner.viewOy + b[1] * v.inner.viewScale) / d, "x1" to (v.inner.viewOx + b[2] * v.inner.viewScale) / d, "y1" to (v.inner.viewOy + b[3] * v.inner.viewScale) / d) } }
    @ReactMethod fun currentLayout(tag: Int, promise: Promise) = withPage(tag, promise) { _, p -> p.currentLayout?.let { Marshal.layout(it) } }
    @ReactMethod fun relayout(tag: Int, promise: Promise) = withPage(tag, promise) { v, _ -> v.inner.relayout(); v.resetView(); null }
    @ReactMethod fun resetView(tag: Int, promise: Promise) = withPage(tag, promise) { v, _ -> v.resetView(); null }
    /** The leading that fills this view's viewport, from the spec the view lays out with. */
    @ReactMethod fun layoutLineSpacingToFill(tag: Int, max: Double, promise: Promise) = withPage(tag, promise) { v, p -> p.layoutLineSpacingToFill(v.inner.layoutSpec(), max.toFloat()) }
    @ReactMethod fun layoutWastedFraction(tag: Int, promise: Promise) = withPage(tag, promise) { v, p -> p.layoutWastedFraction(v.inner.layoutSpec()) }
    /** The page's height at the printed pitch for the spec this view lays out with. */
    @ReactMethod fun layoutPrintedHeight(tag: Int, promise: Promise) = withPage(tag, promise) { v, p -> p.layoutPrintedHeight(v.inner.layoutSpec()) }
    @ReactMethod fun grid(tag: Int, promise: Promise) = readPage(tag, promise) { _, p -> mapOf("nLines" to p.grid.nLines, "lineSpacing" to p.grid.lineSpacing) }
    @ReactMethod fun stats(tag: Int, promise: Promise) = ui(promise) { view(tag)?.stats() }
    @ReactMethod fun invalidate(tag: Int, promise: Promise) = ui(promise) { view(tag)?.inner?.invalidate(); null }

    // ── selection ──
    @ReactMethod fun select(tag: Int, anchor: Int, focus: Int, promise: Promise) = withPage(tag, promise) { v, p -> p.select(anchor, focus); v.inner.invalidate(); Marshal.selection(p) }
    @ReactMethod fun retryLoad(tag: Int, promise: Promise) = ui(promise) {
        val v = view(tag) ?: throw IllegalStateException("no QvpPageView with tag $tag")
        v.commit()
        v.page != null
    }
    @ReactMethod fun clearSelection(tag: Int, promise: Promise) = withPage(tag, promise) { v, _ -> v.inner.clearSelection(); null }
    @ReactMethod fun selection(tag: Int, promise: Promise) = withPage(tag, promise) { _, p -> Marshal.selection(p) }
    @ReactMethod fun selectionText(tag: Int, opts: ReadableMap?, promise: Promise) { val o = opt(opts)
        withPage(tag, promise) { _, p -> p.selectionText(o["standard"] != false, o["signs"] != false, o["citation"] == true) } }

    // ── memorisation (stepwise ops; `mask` / `reveal` props hold the declarative part) ──
    @ReactMethod fun unmaskNext(tag: Int, n: Int, promise: Promise) = withPage(tag, promise) { v, p -> p.unmaskNext(n).also { v.inner.invalidate() } }
    @ReactMethod fun maskBack(tag: Int, n: Int, promise: Promise) = withPage(tag, promise) { v, p -> p.maskBack(n).also { v.inner.invalidate() } }
    @ReactMethod fun unmaskWord(tag: Int, i: Int, promise: Promise) = withPage(tag, promise) { v, p -> p.unmaskWord(i).also { v.inner.invalidate() } }
    @ReactMethod fun maskWord(tag: Int, i: Int, promise: Promise) = withPage(tag, promise) { v, p -> p.maskWord(i).also { v.inner.invalidate() } }
    @ReactMethod fun unmaskAll(tag: Int, promise: Promise) = withPage(tag, promise) { v, p -> p.unmaskAll(); v.inner.invalidate(); null }
    @ReactMethod fun maskAll(tag: Int, promise: Promise) = withPage(tag, promise) { v, p -> p.maskAll(); v.inner.invalidate(); null }
    @ReactMethod fun maskHidden(tag: Int, promise: Promise) = withPage(tag, promise) { _, p -> p.maskHidden().toList() }
    @ReactMethod fun maskWords(tag: Int, promise: Promise) = withPage(tag, promise) { _, p -> p.maskWords().toList() }
    @ReactMethod fun revealStepCount(tag: Int, promise: Promise) = withPage(tag, promise) { _, p -> p.revealStepCount() }
    @ReactMethod fun revealPosition(tag: Int, promise: Promise) = withPage(tag, promise) { _, p -> p.revealPosition()?.toDouble() }
    @ReactMethod fun revealStepOf(tag: Int, i: Int, promise: Promise) = withPage(tag, promise) { _, p -> p.revealStepOf(i).toDouble() }

    // ── crop ──
    @ReactMethod fun cropBounds(tag: Int, target: Dynamic, opts: ReadableMap?, promise: Promise) { val t = plain(target); val o = opt(opts)
        readPage(tag, promise) { _, p -> p.cropBounds(Marshal.target(t, p), (o["pad"] as? Number)?.toFloat() ?: QvpDefaults.CROP_PAD, o["keepAyahMarks"] != false)?.let { Marshal.cropBounds(it) } } }
    @ReactMethod fun cropSvg(tag: Int, target: Dynamic, opts: ReadableMap?, promise: Promise) = withPage(tag, promise) { _, p ->
        val o = opt(opts); p.cropSvg(tgt(target, p), (o["pad"] as? Number)?.toFloat() ?: QvpDefaults.CROP_PAD, o["keepAyahMarks"] != false, Marshal.color(o["background"], 0)) }

    // ── atlas ──
    @ReactMethod fun loadAtlas(uri: String, promise: Promise) = off(promise) {
        atlasByUri[uri] ?: run {
            val bytes = when {
                uri.startsWith("asset://") -> ctx.assets.open(uri.removePrefix("asset://")).use { it.readBytes() }
                uri.startsWith("asset:") -> ctx.assets.open(uri.removePrefix("asset:")).use { it.readBytes() }
                uri.startsWith("file://") -> java.io.File(uri.removePrefix("file://")).readBytes()
                uri.startsWith("/") -> java.io.File(uri).readBytes()
                uri.startsWith("base64:") -> android.util.Base64.decode(uri.removePrefix("base64:"), android.util.Base64.DEFAULT)
                else -> ctx.assets.open(uri).use { it.readBytes() }
            }
            val id = nextAtlas++; val atlas = QvpAtlas(bytes); atlases[id] = atlas; atlasByUri[uri] = id
            UiThreadUtil.runOnUiThread { QvpViewAtlases.add(id, atlas) }
            id
        }
    }
    @ReactMethod fun freeAtlas(id: Int, promise: Promise) = off(promise) {
        val atlas = atlases.remove(id); atlasByUri.entries.removeAll { it.value == id }
        // closed on the main thread, where a view may be naming its page with it
        atlas?.let { UiThreadUtil.runOnUiThread { QvpViewAtlases.remove(id); it.close() } }
        null
    }
    @ReactMethod fun atlasPageOf(id: Int, s: Int, a: Int, promise: Promise) = withAtlas(id, promise) { it.pageOf(s, a) }
    @ReactMethod fun atlasPageRange(id: Int, page: Int, promise: Promise) = withAtlas(id, promise) { it.pageRange(page)?.let { r -> mapOf("first" to mapOf("surah" to r.first.first, "ayah" to r.first.second), "last" to mapOf("surah" to r.second.first, "ayah" to r.second.second)) } }
    @ReactMethod fun atlasPageCount(id: Int, promise: Promise) = withAtlas(id, promise) { it.pageCount() }
    @ReactMethod fun atlasSurah(id: Int, n: Int, promise: Promise) = withAtlas(id, promise) { it.surah(n)?.let { s -> Marshal.atlasSurah(s) } }
    @ReactMethod fun atlasSurahs(id: Int, promise: Promise) = withAtlas(id, promise) { it.surahs().map { s -> Marshal.atlasSurah(s) } }
    @ReactMethod fun atlasPageOfSurah(id: Int, n: Int, promise: Promise) = withAtlas(id, promise) { it.pageOfSurah(n) }
    @ReactMethod fun atlasDivision(id: Int, division: String, n: Int, promise: Promise) = withAtlas(id, promise) { it.division(Marshal.division(division), n)?.let { r -> Marshal.atlasRubuAlHizb(r) } }
    @ReactMethod fun atlasDivisionOf(id: Int, division: String, s: Int, a: Int, promise: Promise) = withAtlas(id, promise) { it.divisionOf(Marshal.division(division), s, a) }
    @ReactMethod fun atlasJuzOf(id: Int, s: Int, a: Int, promise: Promise) = withAtlas(id, promise) { it.juzOf(s, a) }
    @ReactMethod fun atlasPagesOfJuz(id: Int, n: Int, promise: Promise) = withAtlas(id, promise) { it.pagesOfJuz(n)?.let { r -> listOf(r.first, r.second) } }
    @ReactMethod fun atlasSearchSurahs(id: Int, text: String, promise: Promise) = withAtlas(id, promise) { it.searchSurahs(text).map { s -> Marshal.atlasSurah(s) } }

    // ── dress ──
    // An ornament set is held here by id, like an atlas. The C calls behind each method:
    // qvp_ornaments_load, qvp_ornaments_add, qvp_ornaments_free, qvp_ornament_count, qvp_ornament_info and
    // qvp_ornament_part (one ornament and its parts), qvp_ornament_find, then on the page
    // qvp_dress, qvp_undress, qvp_dress_info and qvp_dress_labels. The page view paints the
    // ornament layer, so no draw list and no outline reaches JavaScript.
    private fun withOrnaments(id: Int, promise: Promise, block: (QvpOrnaments) -> Any?) { ui(promise) { block(QvpOrnamentSets.get(id) ?: throw IllegalStateException("no ornament set $id")) } }
    @ReactMethod fun loadOrnaments(uri: String, promise: Promise) = ui(promise) { QvpOrnamentSets.add(QvpOrnaments(QvpRnBytes.read(ctx, uri))) }
    @ReactMethod fun addOrnaments(id: Int, uri: String, promise: Promise) = withOrnaments(id, promise) { it.add(QvpRnBytes.read(ctx, uri)); null }
    @ReactMethod fun freeOrnaments(id: Int, promise: Promise) = ui(promise) { QvpOrnamentSets.free(id); null }
    @ReactMethod fun ornamentCount(id: Int, promise: Promise) = withOrnaments(id, promise) { it.count }
    @ReactMethod fun ornamentInfo(id: Int, index: Int, promise: Promise) = withOrnaments(id, promise) { it.list.getOrNull(index)?.let { o -> Marshal.ornament(o) } }
    @ReactMethod fun ornamentPart(id: Int, index: Int, part: Int, promise: Promise) = withOrnaments(id, promise) { it.list.getOrNull(index)?.parts?.getOrNull(part)?.let { q -> Marshal.ornamentPart(q) } }
    @ReactMethod fun ornamentList(id: Int, promise: Promise) = withOrnaments(id, promise) { it.list.map { o -> Marshal.ornament(o) } }
    /** Each ornament of a style as its index, or null for a kind the style lacks. */
    @ReactMethod fun ornamentStyles(id: Int, promise: Promise) = withOrnaments(id, promise) { set -> set.styles().map {
        mapOf("style" to it.style, "riwayah" to it.riwayah, "lineage" to it.lineage.name.lowercase(), "ayahMark" to it.ayahMark?.index,
            "surahHeader" to it.surahHeader?.index, "pageFrame" to it.pageFrame?.index, "marginFrame" to it.marginFrame?.index) } }
    @ReactMethod fun ornamentFind(id: Int, kind: String, style: String, promise: Promise) = withOrnaments(id, promise) { set ->
        Marshal.ornamentKind(kind)?.let { k -> set.find(k, style)?.index } ?: -1 }
    /** Dress the page behind a view. The `dress` prop does the same declaratively; this call lasts until the next page. */
    @ReactMethod fun dress(tag: Int, id: Int, spec: ReadableMap?, promise: Promise) = withPage(tag, promise) { v, p ->
        val set = QvpOrnamentSets.get(id) ?: throw IllegalStateException("no ornament set $id")
        v.dressNow(p, set, Marshal.dressSpec(opt(spec)))?.let { Marshal.dressInfo(it) } }
    @ReactMethod fun undress(tag: Int, promise: Promise) = withPage(tag, promise) { v, p -> v.undressNow(p); null }
    @ReactMethod fun dressInfo(tag: Int, promise: Promise) = withPage(tag, promise) { _, p -> p.dressInfo()?.let { Marshal.dressInfo(it) } }
    @ReactMethod fun dressRevision(tag: Int, promise: Promise) = withPage(tag, promise) { _, p -> p.dressRevision() }
    /** The labels around the text, in view dp with the pan and the zoom, as [wordBoundsView] gives a word. */
    @ReactMethod fun dressLabels(tag: Int, promise: Promise) = withPage(tag, promise) { v, p ->
        val d = v.resources.displayMetrics.density; val i = v.inner
        p.dressLabels().map { l -> Marshal.pageLabel(l, { (i.viewOx + it * i.viewScale) / d }, { (i.viewOy + it * i.viewScale) / d }) } }

    // ── tajweed ──
    // A scheme is held here by id, like an ornament set, on the UI thread. The C calls behind each
    // method: qvp_tajweed_load, qvp_tajweed_free, qvp_tajweed_header, qvp_tajweed_class_count,
    // qvp_tajweed_class_color, then on the page qvp_tajweed_class_at. A `styles` entry with
    // `tajweed` reaches qvp_style_add_tajweed through QvpRnPageView.
    private fun withTajweed(id: Int, promise: Promise, block: (QvpTajweed) -> Any?) { ui(promise) { block(QvpTajweedSchemes.get(id) ?: throw IllegalStateException("no tajweed scheme $id")) } }
    @ReactMethod fun loadTajweed(uri: String, promise: Promise) = ui(promise) { QvpTajweedSchemes.add(QvpTajweed(QvpRnBytes.read(ctx, uri))) }
    @ReactMethod fun freeTajweed(id: Int, promise: Promise) = ui(promise) { QvpTajweedSchemes.free(id); null }
    @ReactMethod fun tajweedHeader(id: Int, promise: Promise) = withTajweed(id, promise) { it.headerJson }
    @ReactMethod fun tajweedClassCount(id: Int, promise: Promise) = withTajweed(id, promise) { it.classCount }
    /** The classes and the legend as the engine reads them, colours as unsigned 0xRRGGBBAA. */
    @ReactMethod fun tajweedInfo(id: Int, promise: Promise) = withTajweed(id, promise) { t ->
        fun rgba(c: Int) = (c.toLong() and 0xffffffffL).toDouble()
        mapOf("classes" to t.classes.map { mapOf("index" to it.index, "id" to it.id, "label" to it.label, "color" to rgba(it.color), "priority" to it.priority) },
            "legend" to t.legend.map { mapOf("label" to it.label, "color" to rgba(it.color), "classes" to it.classes) })
    }
    /** 0xRRGGBBAA as an unsigned number, as iOS sends it. */
    @ReactMethod fun tajweedClassColor(id: Int, index: Int, promise: Promise) = withTajweed(id, promise) { (it.classColor(index).toLong() and 0xffffffffL).toDouble() }
    /** In order with the letter calls: the classes read the letter layer. */
    @ReactMethod fun tajweedClassAt(tag: Int, id: Int, word: Int, at: Int, promise: Promise) = inOrder(tag, promise) { _, p ->
        p.tajweedClassAt(QvpTajweedSchemes.get(id) ?: throw IllegalStateException("no tajweed scheme $id"), word, at) }

    // ── names ──
    @ReactMethod fun markName(m: Int, promise: Promise) = off(promise) { QvpEngine.markName(m) }
    @ReactMethod fun markFromName(s: String, promise: Promise) = off(promise) { QvpEngine.markFromName(s) }
    @ReactMethod fun markCategory(m: Int, promise: Promise) = off(promise) { QvpEngine.markCategory(m) }
    @ReactMethod fun engineName(promise: Promise) = off(promise) { QvpEngine.engineName() }
    /** Every name table, read from the engine; the JavaScript side resolves names with these. */
    override fun getConstants(): Map<String, Any> = mapOf("version" to QvpEngine.version(), "formatVersion" to QvpEngine.formatVersion(),
        "marks" to QvpEngine.names(QvpEngine.Names.MARK), "kinds" to QvpEngine.names(QvpEngine.Names.KIND),
        "families" to QvpEngine.names(QvpEngine.Names.FAMILY), "categories" to QvpEngine.names(QvpEngine.Names.CATEGORY),
        "decorations" to QvpEngine.names(QvpEngine.Names.DECORATION), "divisions" to QvpEngine.names(QvpEngine.Names.DIVISION),
        "places" to QvpEngine.names(QvpEngine.Names.PLACE),
        // the whole defaults table by camelCase name, as the decimals the header states
        "defaults" to QvpDefaults.decimal)

    override fun invalidate() {
        // The atlases belong to the query thread: free them there, after the queries already queued.
        runCatching {
            queries.execute {
                val all = atlases.values.toList(); atlases.clear(); atlasByUri.clear()
                UiThreadUtil.runOnUiThread { QvpViewAtlases.clear(); all.forEach { it.close() } }
            }
        }
        queries.shutdown()
        QvpOrnamentSets.clear(); QvpTajweedSchemes.clear(); super.invalidate()
    }
    companion object { const val NAME = "QvpModule" }
}

/** The atlases a view names its page with, by id. Read and written on the main thread alone. */
object QvpViewAtlases {
    private val atlases = HashMap<Int, QvpAtlas>()
    fun add(id: Int, atlas: QvpAtlas) { atlases[id] = atlas }
    fun get(id: Int): QvpAtlas? = atlases[id]
    fun remove(id: Int) { atlases.remove(id) }
    fun clear() = atlases.clear()
}

/** Ornament sets by id, shared by the module and the views: the `dress` prop names its set by this id.
 * A dressed page keeps what it needs, so freeing a set never breaks a page that wears it. */
object QvpOrnamentSets {
    private val sets = HashMap<Int, QvpOrnaments>()
    private var next = 1
    fun add(set: QvpOrnaments): Int { val id = next++; sets[id] = set; return id }
    fun get(id: Int?): QvpOrnaments? = id?.let { sets[it] }
    fun free(id: Int) { sets.remove(id)?.close() }
    fun clear() { sets.values.forEach { it.close() }; sets.clear() }
}

/** Tajweed schemes by id, shared by the module and the views: a `styles` entry names its scheme by this id.
 * A page keeps the colours it has when its scheme is freed. */
object QvpTajweedSchemes {
    private val schemes = HashMap<Int, QvpTajweed>()
    private var next = 1
    fun add(t: QvpTajweed): Int { val id = next++; schemes[id] = t; return id }
    fun get(id: Int?): QvpTajweed? = id?.let { schemes[it] }
    fun free(id: Int) { schemes.remove(id)?.close() }
    fun clear() { schemes.values.forEach { it.close() }; schemes.clear() }
}
