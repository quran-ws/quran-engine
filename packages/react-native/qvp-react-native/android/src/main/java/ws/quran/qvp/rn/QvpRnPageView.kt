package ws.quran.qvp.rn

import android.util.Base64
import android.util.Log
import com.facebook.react.bridge.Arguments
import com.facebook.react.uimanager.ThemedReactContext
import android.widget.FrameLayout
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.locks.ReentrantReadWriteLock
import kotlin.concurrent.read
import kotlin.concurrent.write
import ws.quran.qvp.*
import ws.quran.qvp.Target

/**
 * The React Native host of [QvpPageView]. It owns the loaded [QvpPage], loads bytes from the prop-given
 * URI, and reconciles the declarative props (theme / styles / highlights / mask / reveal) against engine
 * handles so JS never sees a handle. Every decision (hit-test, layout, style resolution, bands, masks)
 * is the engine's; this class only marshals and forwards.
 *
 * The module reads the page from its query thread while this view draws on the UI thread (see
 * [read]). Those reads touch only what the page fixed when it loaded, so the two do not meet,
 * except where the page is closed, replaced, or given a words sidecar or a letter layer: each of
 * these holds [lock] for writing, and waits for a query in progress to finish.
 *
 * A page with a letter layer is different. Its draw list and draw revision bring the engine's
 * style state up to date while the view draws, so a draw changes the page, and the engine allows
 * one thread at a time per page. The module's queries on such a page run on the UI thread
 * instead ([readShared]).
 */
class QvpRnPageView(private val ctx: ThemedReactContext) : FrameLayout(ctx) {
    private val density = ctx.resources.displayMetrics.density
    /** The Kotlin library's renderer (final class, so hosted rather than subclassed). */
    val inner = QvpPageView(ctx).also { addView(it, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT)) }
    var page: QvpPage?
        get() = inner.page
        private set(v) { inner.page = v }

    /** Read by the module's queries, written where the page closes, changes, or takes a sidecar. */
    private val lock = ReentrantReadWriteLock()
    /** Run [block] on the page in view, held open until the block returns: null when no page is loaded.
     * The block must not wait for the UI thread, which can be waiting for this lock. */
    fun <T> read(block: (QvpPage?) -> T): T = lock.read { block(page) }
    /** The page in view while it has a letter layer, else null. Written under [lock]. */
    private var lettersOn: QvpPage? = null
    /** As [read], while the page in view has no letter layer. True when [block] ran; false, with
     * [block] not run, when the page has a layer: the caller then runs it on the UI thread. */
    fun readShared(block: (QvpPage?) -> Unit): Boolean = lock.read {
        val p = page
        if (p != null && p === lettersOn) false else { block(p); true }
    }
    /** Attach a letter layer to [p]: true when the engine took it. Queries in progress finish
     * first, since the attach grows the page's path table. The view draws the pieces next frame. */
    fun attachLetters(p: QvpPage, bytes: ByteArray): Boolean =
        lock.write { p.attachLetters(bytes).also { if (it) lettersOn = p } }.also { inner.invalidate() }
    /** The module's attach of the layer [uri] names, on the UI thread. On success [uri] is the
     * applied `lettersUri`, so the prop set back to an earlier value attaches that one again. */
    fun attachLetters(p: QvpPage, bytes: ByteArray, uri: String): Boolean =
        attachLetters(p, bytes).also { if (it) appliedLetters = uri }
    /** Attach a words sidecar. Queries in progress finish first, and the word records built
     * before it are dropped, since the forms they hold have changed. */
    fun attachWords(p: QvpPage, json: String): Int = lock.write { p.attachWords(json).also { dropWords() } }

    private val wordsLock = Any()
    private var words: QvpRnWords? = null
    /** The word records of [p], built on first use and kept until the page changes or takes a sidecar. */
    fun words(p: QvpPage): QvpRnWords = synchronized(wordsLock) { words?.takeIf { it.page === p } ?: QvpRnWords(p).also { words = it } }
    private fun dropWords() = synchronized(wordsLock) { words = null }
    var paperColor: Int get() = inner.paperColor; set(v) { inner.paperColor = v; inner.invalidate() }
    var selectionBand: Int get() = inner.selectionBand; set(v) { inner.selectionBand = v }
    var selectionEnabled: Boolean get() = inner.selectionEnabled; set(v) { inner.selectionEnabled = v }
    var zoomEnabled: Boolean get() = inner.zoomEnabled; set(v) { inner.zoomEnabled = v }
    var hitOptions: QvpHitOptions get() = inner.hitOptions; set(v) { inner.hitOptions = v }

    /** React Native sizes this host directly (no measure pass), so size the child by hand. */
    override fun onLayout(changed: Boolean, l: Int, t: Int, r: Int, b: Int) {
        val w = r - l; val h = b - t
        inner.measure(MeasureSpec.makeMeasureSpec(w, MeasureSpec.EXACTLY), MeasureSpec.makeMeasureSpec(h, MeasureSpec.EXACTLY))
        inner.layout(0, 0, w, h)
        // A size change reaches the child's onSizeChanged, which lays the page out again and
        // fits it; a pass that changed nothing leaves the reader's view where it is.
    }
    /** Fit and centre, as the engine's layout says. */
    fun resetView() { inner.resetView() }

    // ── desired props (set by the manager) ──
    var pageUri: String? = null
    var pageBase64: String? = null
    var wordsUri: String? = null
    var lettersUri: String? = null
    var defaultInkProp: String? = null
    var themeProp: Map<String, Any?>? = null
    var stylesProp: List<Any?>? = null
    var highlightsProp: List<Any?>? = null
    var maskProp: Map<String, Any?>? = null
    var revealProp: Map<String, Any?>? = null
    var dressProp: Map<String, Any?>? = null
    var layoutDirty = true

    // ── applied state ──
    private var loadedKey: String? = null
    /** The `lettersUri` the page in view last took, attached or refused. */
    private var appliedLetters: String? = null
    private var appliedTheme: Map<String, Any?>? = null
    private var themeHandle = 0
    private class Rule(val handle: Int, val entry: Map<*, *>)
    private val styleHandles = LinkedHashMap<String, Rule>()
    private val highlightHandles = LinkedHashMap<String, Rule>()
    private var appliedMask: Map<String, Any?>? = null
    private var appliedReveal: Map<String, Any?>? = null   // without "at"
    private var appliedRevealAt: Long? = null
    private var appliedDress: Map<String, Any?>? = null
    private var appliedInk: Int? = null
    var revealStepCount = 0; private set
    var loadMs = 0.0; private set
    var pageBytes = 0; private set

    init {
        inner.onWordTap = { w, h -> page?.let { p -> emit("onWordTap", mapOf("word" to words(p).word(w.index), "hit" to Marshal.hit(p, h))) } }
        inner.onDecorationTap = { d, h -> page?.let { p -> emit("onDecorationTap", mapOf("decoration" to Marshal.decoration(d), "hit" to Marshal.hit(p, h))) } }
        inner.onEmptyTap = { emit("onEmptyTap", emptyMap()) }
        // The engine says a flick turns the page and by how many, in reading order. Which page
        // that is belongs to the app, so this is an event and not a page change.
        inner.onSwipe = { pages -> emit("onSwipe", mapOf("pages" to pages)) }
        inner.onZoomChanged = { z -> emit("onZoomChanged", mapOf("mode" to z.mode.name.lowercase(), "step" to z.step, "zoom" to z.zoom)) }
        inner.onSelectionChanged = { page?.let { p -> emit("onSelectionChanged", Marshal.selection(p)) } }
    }

    override fun onAttachedToWindow() { super.onAttachedToWindow(); QvpRegistry.register(this) }
    override fun onDetachedFromWindow() { QvpRegistry.unregister(this); super.onDetachedFromWindow() }

    fun destroy() { QvpRegistry.unregister(this); lock.write { page?.close(); page = null; lettersOn = null; dropWords() }; loadedKey = null }

    /** Padding props arrive in dp. */
    fun setPadTopDp(v: Float) { inner.padTop = v * density; layoutDirty = true }
    fun setPadBottomDp(v: Float) { inner.padBottom = v * density; layoutDirty = true }
    fun setPadSideDp(v: Float) { inner.padSide = v * density; layoutDirty = true }
    fun setReflowBreaksProp(v: String?) {
        inner.reflowBreaks = QvpBreaks.entries.find { it.name.equals(v, ignoreCase = true) } ?: QvpBreaks.FITTED
        layoutDirty = true
    }
    fun setLineSpacingProp(v: Float) { inner.lineSpacing = v; layoutDirty = true }

    // ── the reader's zoom control ──
    // What a pinch does to the page: reflow onto the page's own steps (the default), reflow to
    // the zoom the fingers ask for, or magnify the printed page. The engine owns the policy;
    // these props only say which one the app wants and which step to sit on.
    var zoomModeProp: String? = null
    var zoomStepProp: Int = -1
    /** The zooms this page's steps land on, for an app drawing its own size control. */
    val zoomSteps: FloatArray get() = page?.zoomSteps(inner.layoutSpec()) ?: FloatArray(0)

    private fun commitZoom() {
        val p = page ?: return
        if (!p.isOpen) return
        zoomModeProp?.let { name ->
            val mode = when (name) {
                "continuous" -> QvpZoomMode.CONTINUOUS
                "magnify" -> QvpZoomMode.MAGNIFY
                else -> QvpZoomMode.STEPPED
            }
            if (mode != inner.zoomMode) inner.zoomMode = mode
        }
        if (zoomStepProp >= 0 && zoomStepProp != inner.zoom.step) inner.zoomToStep(zoomStepProp)
    }
    fun setFillHeightProp(v: Boolean) { inner.fillHeight = v; layoutDirty = true }
    fun setSurahHeaderFramesProp(v: Boolean) { inner.surahHeaderFrames = v; layoutDirty = true }

    private fun readUri(uri: String): ByteArray = QvpRnBytes.read(ctx, uri)

    /** Called by the manager after every prop batch. */
    fun commit() {
        try {
            ensurePage()
            val p = page
            if (p != null) {
                applyLetters(p)
                applyInk(p); applyTheme(p); applyStyles(p); applyHighlights(p); applyMask(p); applyReveal(p)
            }
            var fit = false
            if (layoutDirty) { layoutDirty = false; inner.relayout(); fit = true }
            // After the layout: the engine places the ornaments on the layout in force.
            if (p != null && applyDress(p)) fit = true
            if (fit) resetView()
            commitZoom()
            inner.invalidate()
        } catch (e: Exception) {
            Log.e("QvpRn", "commit failed", e)
            emit("onError", mapOf("message" to (e.message ?: e.toString())))
        }
    }

    private fun ensurePage() {
        val key = pageBase64?.let { "b64:" + it.hashCode() } ?: pageUri
        if (key == loadedKey) return
        // drop everything bound to the old page: handles die with it
        themeHandle = 0; appliedTheme = null; styleHandles.clear(); highlightHandles.clear(); appliedMask = null; appliedReveal = null; appliedRevealAt = null; appliedInk = null; appliedDress = null; revealStepCount = 0
        loadedKey = key
        if (key == null) { lock.write { page?.close(); page = null; lettersOn = null; dropWords() }; appliedLetters = null; return }
        // Load the new page before the swap, so a query sees the old page or the new one and
        // never a view with no page. A load that fails leaves no page, as before.
        val p: QvpPage
        val bytes: ByteArray
        val ms: Double
        val letters: Boolean
        try {
            bytes = pageBase64?.let { Base64.decode(it, Base64.DEFAULT) } ?: readUri(pageUri!!)
            val t0 = System.nanoTime()
            p = QvpPage(bytes); p.buildPaths()
            ms = (System.nanoTime() - t0) / 1e6
            // No query sees the page before the swap below, so the sidecar needs no lock.
            wordsUri?.let { runCatching { p.attachWords(readUri(it)) }.onFailure { e -> Log.w("QvpRn", "words sidecar: $e") } }
            // The letter layer after the sidecar, as the sidecar's offsets check the layer's.
            // No query sees the page yet, so the layer needs no lock either.
            letters = lettersUri?.let { uri -> letterLayer(uri) { p.attachLetters(it) } } ?: false
            appliedLetters = lettersUri
        } catch (e: Exception) {
            lock.write { page?.close(); page = null; lettersOn = null; dropWords() }
            throw e
        }
        lock.write { val old = page; page = p; lettersOn = if (letters) p else null; dropWords(); loadMs = ms; pageBytes = bytes.size; old?.close() }
        layoutDirty = true
        emit("onPageLoad", Marshal.pageInfo(p, words(p).forms) + mapOf("loadMs" to loadMs, "bytes" to pageBytes, "uri" to pageUri))
    }

    /** Read the layer [uri] names and [attach] it: true when the engine took it. A layer that does
     * not load or that the engine refuses is logged, as a words sidecar is. */
    private fun letterLayer(uri: String, attach: (ByteArray) -> Boolean): Boolean {
        val ok = try { attach(readUri(uri)) } catch (e: Exception) { Log.w("QvpRn", "letter layer $uri: $e"); return false }
        if (!ok) Log.w("QvpRn", "letter layer $uri: the engine refused it")
        return ok
    }

    /**
     * The `lettersUri` prop on the page in view. A new value attaches that layer in place of the
     * one before. The engine has no detach, so a prop set to null keeps the layer until the next
     * page loads.
     */
    private fun applyLetters(p: QvpPage) {
        val uri = lettersUri
        if (uri == appliedLetters) return
        appliedLetters = uri
        if (uri == null) return
        letterLayer(uri) { attachLetters(p, it) }
    }

    private fun applyInk(p: QvpPage) {
        val ink = Marshal.color(defaultInkProp, QvpDefaults.INK)
        if (appliedInk != ink) { appliedInk = ink; p.setDefaultColor(ink) }
    }
    private fun applyTheme(p: QvpPage) {
        if (themeProp == appliedTheme) return
        if (themeHandle != 0) { p.removeStyle(themeHandle); themeHandle = 0 }
        appliedTheme = themeProp
        themeProp?.let { themeHandle = p.theme(Marshal.theme(it)) }
    }
    private fun entries(list: List<Any?>?): LinkedHashMap<String, Map<*, *>> {
        val out = LinkedHashMap<String, Map<*, *>>()
        list?.forEach { e -> (e as? Map<*, *>)?.let { m -> (m["id"]?.toString())?.let { out[it] = m } } }
        return out
    }
    private fun applyStyles(p: QvpPage) {
        val want = entries(stylesProp)
        for (id in styleHandles.keys.toList()) if (!want.containsKey(id)) { p.removeStyle(styleHandles.remove(id)!!.handle) }
        for ((id, e) in want) {
            val old = styleHandles[id]
            if (old != null && old.entry == e) continue
            val tajweed = e["tajweed"] != null
            // A tajweed rule with no colour has each class's own, which a recolour cannot give back: it is added again.
            val sameShape = old != null && !tajweed && old.entry["tajweed"] == null && old.entry["selector"] == e["selector"] && old.entry["letters"] == e["letters"] &&
                old.entry["target"] == e["target"] && old.entry["layer"] == e["layer"] && old.entry["hide"] == e["hide"] && e["hide"] != true
            if (sameShape) { p.recolorStyle(old!!.handle, Marshal.color(e["color"], 0), (e["transitionMs"] as? Number)?.toInt() ?: 0); styleHandles[id] = Rule(old.handle, e); continue }
            if (old != null) p.removeStyle(old.handle)
            val ms = (e["transitionMs"] as? Number)?.toInt() ?: 0
            val layer = (e["layer"] as? Number)?.toInt() ?: if (tajweed) QvpLayer.THEME else QvpLayer.BASE
            val color = Marshal.color(e["color"], 0)
            val h = when {
                // a scheme that is freed, or that the module never loaded, adds no rule, as a bad selector does
                tajweed -> QvpTajweedSchemes.get((e["tajweed"] as? Number)?.toInt())?.let {
                    p.styleTajweed(it, (e["classIndex"] as? Number)?.toInt(), if (color == 0) null else color, ms, layer) } ?: 0
                e["hide"] == true -> Marshal.selector(e["selector"])?.let { p.hide(it) } ?: 0
                e["selector"] != null -> Marshal.selector(e["selector"])?.let { p.style(it, color, ms, layer) } ?: 0
                // a query whose text is not one character adds no rule, as a bad selector does
                e["letters"] != null -> runCatching { Marshal.letterQuery(e["letters"], p) }.getOrNull()?.let { p.styleLetters(it, color, ms, layer) } ?: 0
                e["target"] != null -> p.styleTarget(Marshal.target(e["target"], p), color, ms, layer)
                else -> 0
            }
            if (h != 0) styleHandles[id] = Rule(h, e) else styleHandles.remove(id)
        }
    }
    private fun applyHighlights(p: QvpPage) {
        val want = entries(highlightsProp)
        for (id in highlightHandles.keys.toList()) if (!want.containsKey(id)) { p.removeHighlight(highlightHandles.remove(id)!!.handle) }
        for ((id, e) in want) {
            val old = highlightHandles[id]
            if (old != null && old.entry == e) continue
            val style = Marshal.highlightStyle(e["style"])
            if (old == null) { val h = p.highlight(Marshal.target(e["target"], p), style); if (h != 0) highlightHandles[id] = Rule(h, e); continue }
            if (old.entry["style"] != e["style"]) p.restyleHighlight(old.handle, style)
            if (old.entry["target"] != e["target"]) p.moveHighlight(old.handle, Marshal.target(e["target"], p))
            highlightHandles[id] = Rule(old.handle, e)
        }
    }
    private fun applyMask(p: QvpPage) {
        if (maskProp == appliedMask) return
        appliedMask = maskProp
        p.removeMask()
        val m = maskProp ?: return
        val paper = Marshal.color(m["blockColor"], QvpDefaults.MASK_BLOCK)
        p.maskOptions(paper, (m["padX"] as? Number)?.toFloat() ?: QvpDefaults.MASK_PAD, (m["padY"] as? Number)?.toFloat() ?: QvpDefaults.MASK_PAD, (m["radius"] as? Number)?.toFloat() ?: QvpDefaults.MASK_RADIUS, m["reverse"] == true)
        p.maskTransition((m["transitionMs"] as? Number)?.toInt() ?: 0)
        val from = m["from"] as? Number
        if (from != null) p.maskFrom(from.toInt(), Marshal.maskMode(m["mode"])) else p.mask(Marshal.target(m["target"], p), Marshal.maskMode(m["mode"]))
    }
    private fun applyReveal(p: QvpPage) {
        val r = revealProp
        val cfg = r?.filterKeys { it != "at" }
        if (cfg != appliedReveal) {
            appliedReveal = cfg; appliedRevealAt = null
            if (cfg == null) { p.revealStop(); revealStepCount = 0; emit("onRevealChanged", mapOf("steps" to 0, "at" to null)); return }
            revealStepCount = p.revealStart((cfg["lit"] as? Number)?.toInt() ?: QvpDefaults.REVEAL_LIT, cfg["byAyah"] == true, Marshal.color(cfg["grey"], QvpDefaults.REVEAL_GREY), Marshal.color(cfg["ink"], appliedInk ?: QvpDefaults.INK),
                cfg["ayahMarks"] != false, (cfg["transitionMs"] as? Number)?.toInt() ?: 0)
            emit("onRevealChanged", mapOf("steps" to revealStepCount, "at" to -1))
        }
        if (r == null) return
        val at = (r["at"] as? Number)?.toLong() ?: -1L
        if (at != appliedRevealAt) { appliedRevealAt = at; p.revealGoto(at) }
    }

    /**
     * The `dress` prop: {ornaments: set id, ...spec}. A new object dresses the page again and null
     * undresses it. The hosted [QvpPageView] paints the layer behind the ink. True when the page
     * lies elsewhere for it, and the view has to be fitted again.
     */
    private fun applyDress(p: QvpPage): Boolean {
        if (dressProp == appliedDress) return false
        appliedDress = dressProp
        val before = p.currentLayout
        val d = dressProp
        val set = d?.let { QvpOrnamentSets.get((it["ornaments"] as? Number)?.toInt()) }
        val info = when {
            d == null -> { p.undress(); null }
            set == null -> { p.undress(); emit("onError", mapOf("message" to "dress: no ornament set ${d["ornaments"]}")); null }
            else -> p.dress(set, Marshal.dressSpec(d))
        }
        emit("onDressChanged", mapOf("info" to info?.let { Marshal.dressInfo(it) }))
        return !isSamePlace(before, p.currentLayout)
    }
    /** Whether two layouts put the page in the same place at the same size. */
    private fun isSamePlace(a: QvpLayout?, b: QvpLayout?): Boolean = a != null && b != null && a.scale == b.scale && a.offsetX == b.offsetX &&
        a.offsetY == b.offsetY && a.contentW == b.contentW && a.contentH == b.contentH && a.fitScale == b.fitScale
    /** The module's imperative dress and undress. A page that lies elsewhere for it is fitted again. */
    fun dressNow(p: QvpPage, set: QvpOrnaments, spec: QvpDressSpec): QvpDressInfo? = refitted(p) { p.dress(set, spec) }
    fun undressNow(p: QvpPage) = refitted(p) { p.undress() }
    private fun <T> refitted(p: QvpPage, change: () -> T): T {
        val before = p.currentLayout
        return change().also { if (!isSamePlace(before, p.currentLayout)) resetView(); inner.invalidate() }
    }

    fun emit(name: String, payload: Map<String, Any?>) = QvpRnEvents.emit(ctx, this, name, payload)

    fun stats(): Map<String, Any?> = mapOf("loadMs" to loadMs, "bytes" to pageBytes, "baseMs" to inner.lastBaseMs, "overlayMs" to inner.lastOverlayMs, "basePaths" to inner.lastBasePaths, "overlayPaths" to inner.lastOverlayPaths,
        "bands" to inner.lastBands, "hitUs" to inner.lastHitUs, "animating" to inner.animating, "styleHandles" to (page?.styleHandles()?.size ?: 0), "highlightHandles" to (page?.highlightHandles()?.size ?: 0),
        "engineVersion" to QvpEngine.version(), "viewScale" to inner.viewScale, "layout" to page?.currentLayout?.let { Marshal.layout(it) })
}

/** Views by react tag, so the module can find the page behind a `viewTag` without going through the
 * UIManager. The UI thread registers views and the module's query thread looks them up. */
object QvpRegistry {
    private val views = ConcurrentHashMap<Int, QvpRnPageView>()
    fun register(v: QvpRnPageView) { if (v.id > 0) views[v.id] = v }
    fun unregister(v: QvpRnPageView) { views.entries.removeAll { it.value === v } }
    fun get(tag: Int): QvpRnPageView? = views[tag]
}
