// A range of complete ayahs, or a surah's basmalah, laid out on rows away from its page, over the
// C ABI in qvp.h. The engine measures and places every word; this file marshals the calls.
// Mirrors packages/ios/QvpKit/Sources/QvpKit/QvpPassage.swift. See docs/API.md.
package ws.quran.qvp

import android.graphics.Canvas
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.RectF

/**
 * A contiguous range of complete ayahs, ready to lay out at any width. It copies what it needs
 * from its pages, so the pages can be closed after it is made. Call [close] when done.
 */
class QvpPassage private constructor(handle: Long, surah: Int, from: Int) : AutoCloseable {
    private val nativeHandle = NativeHandle("QvpPassage", handle, QvpNative::passageFree)
    private val h: Long get() = nativeHandle.get()

    /** The ayahs in reading order. A basmalah has none. */
    val ayahs: List<QvpPassageText>
    /** The printed line spacing of the passage's first word, in page units. Every word of the
     * passage has that size. */
    val lineSpacing: Float
    /** The last layout. */
    var currentLayout: QvpPassageLayout? = null; private set

    init {
        ayahs = List(QvpNative.passageAyahCount(h)) { i -> QvpPassageText(surah, from + i, QvpNative.passageAyahText(h, i)) }
        lineSpacing = QvpNative.passageLineSpacing(h)
    }

    companion object {
        private const val MAX_U16 = 0xffff

        /** Load the ayahs [from] to [to] of [surah] from the pages that print them, in any order.
         * Throws when an ayah is missing or incomplete, a page is given twice, or the range has more
         * than 4,096 words. */
        fun load(pages: List<QvpPage>, surah: Int, from: Int, to: Int = from): QvpPassage {
            // Every engine call on a closed page traps; the engine checks the range itself.
            require(pages.all { it.isOpen }) { "every page of a passage must be open" }
            require(surah in 1..MAX_U16 && from in 1..MAX_U16 && to in 1..MAX_U16) { "bad passage range $surah:$from-$to" }
            val handle = QvpNative.passageLoad(LongArray(pages.size) { pages[it].handle }, surah, from, to)
            require(handle != 0L) { "qvp_passage_load failed: ${QvpNative.lastError()}" }
            return QvpPassage(handle, surah, from)
        }

        /** Load the basmalah printed above [surah] from whichever of the pages prints it. It lays out
         * as one piece on one row and has no ayahs and no words. Its line spacing is its page's, so
         * it is sized by the printed line as an ayah is. Throws for surah 1, whose basmalah is its
         * first ayah, for surah 9, which has none, and when no page given prints it. */
        fun basmalah(pages: List<QvpPage>, surah: Int): QvpPassage {
            require(pages.all { it.isOpen }) { "every page of a passage must be open" }
            require(surah in 1..MAX_U16) { "bad surah $surah" }
            val handle = QvpNative.passageLoadBasmalah(LongArray(pages.size) { pages[it].handle }, surah)
            require(handle != 0L) { "qvp_passage_load_basmalah failed: ${QvpNative.lastError()}" }
            return QvpPassage(handle, surah, 1)
        }

        /** Load the medallion that closes ayah [ayah] of [surah] from whichever of the pages prints
         * it. It lays out as one piece on one row and has no ayahs and no words. It sits on the
         * baseline of the line its ayah ends on, so at the scale of the ayah's own layout it has the
         * size it has after the ayah's last word. Lay the ayah out with
         * [QvpPassageSpec.omitAyahMarks] to show it apart. It is the page's printed medallion, or
         * the design [dress] puts on it. Throws when no page given prints it. */
        fun ayahMark(pages: List<QvpPage>, surah: Int, ayah: Int): QvpPassage {
            require(pages.all { it.isOpen }) { "every page of a passage must be open" }
            require(surah in 1..MAX_U16 && ayah in 1..MAX_U16) { "bad ayah $surah:$ayah" }
            val handle = QvpNative.passageLoadAyahMark(LongArray(pages.size) { pages[it].handle }, surah, ayah)
            require(handle != 0L) { "qvp_passage_load_ayah_mark failed: ${QvpNative.lastError()}" }
            return QvpPassage(handle, surah, ayah)
        }
    }

    /** False once [close] has been called. */
    val isOpen: Boolean get() = nativeHandle.isOpen
    val isClosed: Boolean get() = !isOpen

    /** Lay the passage out. Null when the spec is out of range. The last layout then stays. */
    fun layout(spec: QvpPassageSpec): QvpPassageLayout? {
        if (spec.maxRows < 0) return null
        val v = QvpNative.passageLayout(h, spec.floats()) ?: return null
        val rows = QvpNative.passageRows(h)
        val words = QvpNative.passageWords(h)
        val ayahs = QvpNative.passageAyahs(h)
        val draws = QvpNative.passageDrawList(h)
        val places = QvpNative.passagePlacements(h)
        val isTruncated = v[8] != 0f
        return QvpPassageLayout(
            v[0], v[1], v[2], v[3],
            List(rows.size / 5) { k -> val o = k * 5; QvpPassageRow(rows[o], rows[o + 1], rows[o + 2], rows[o + 3], rows[o + 4]) },
            List(words.size / 13) { k ->
                val o = k * 13
                QvpPassageWord(words[o].toInt(), words[o + 1].toInt(), words[o + 2].toInt(), words[o + 3].toInt(), words[o + 4].toInt(),
                               words[o + 5], words[o + 6], words[o + 7], words[o + 8],
                               words[o + 9], words[o + 10], words[o + 11], words[o + 12])
            },
            List(ayahs.size / 6) { k -> val o = k * 6; QvpPassageAyah(ayahs[o].toInt(), ayahs[o + 1].toInt(), ayahs[o + 2], ayahs[o + 3], ayahs[o + 4], ayahs[o + 5]) },
            List(draws.size / 3) { k -> QvpPassageDraw(draws[k * 3], draws[k * 3 + 1], draws[k * 3 + 2]) },
            List(places.size / 4) { k -> QvpPlacement(places[k * 4], places[k * 4 + 1], places[k * 4 + 2], places[k * 4 + 3]) },
            isTruncated,
            if (isTruncated) RectF(v[9], v[10], v[11], v[12]) else null,
            dressDrawList(),
        ).also { currentLayout = it }
    }

    /**
     * Put the ayah medallion of another mushaf on the passage, as [QvpPage.dress] puts it on a page.
     * It takes the same set and spec and uses only the medallion: [QvpDressSpec.ayahMark] (or the
     * style's medallion), [QvpDressSpec.ayahMarkScale], line art for [QvpOrnamentKind.AYAH_MARK] and
     * the colours. Each design goes on its printed ring as on the page. The ring leaves the draw list
     * and the numeral stays. The layout makes room for the design, the same in colour and as line
     * art, so dark mode moves no row break. Returns false, and leaves the passage undressed, when the
     * spec names no medallion. A change of dress drops the layout: call [layout] again, whose
     * [QvpPassageLayout.ornaments] are the medallions to draw.
     */
    fun dress(set: QvpOrnaments, spec: QvpDressSpec = QvpDressSpec()): Boolean {
        val ok = QvpNative.passageDress(h, set.handle, spec.choices(set), spec.sizes(), spec.colorTriples())
        wornPaths = if (ok) set.paths else null
        currentLayout = null
        return ok
    }

    /** Take the dress off: the printed medallions come back. Lay the passage out again. */
    fun undress() { QvpNative.passageUndress(h); wornPaths = null; currentLayout = null }

    /** The paths of the set the passage wears. */
    private var wornPaths: OrnamentPaths? = null
    /** The medallions of a dressed passage's last layout. */
    private fun dressDrawList(): List<QvpOrnamentDraw> {
        val paths = wornPaths ?: return emptyList()
        return ornamentDraws(QvpNative.passageDressDraws(h), QvpNative.passageDressStops(h)) { number, evenOdd ->
            paths.path(number, evenOdd, { QvpNative.passageDressOutlineOps(h, it) }, { QvpNative.passageDressOutlinePts(h, it) })
        }
    }

    /** The draw list of the last layout as its pages style it now. With a letter layer, a cut path
     * whose pieces differ in colour on its page is listed as its pieces, in its place and under its
     * placement. Draw each path in its page's colour ([QvpPage.colors]) to show a letter coloured on
     * its own: [QvpPassageLayout.draw] with `pageColors = true` does. [pages] are the open pages the
     * passage was loaded from; a draw whose page is not given is listed as the layout has it. */
    fun styledDrawList(pages: List<QvpPage>): List<QvpPassageDraw> {
        require(pages.all { it.isOpen }) { "every page of a passage must be open" }
        val v = QvpNative.passageStyledDrawList(h, LongArray(pages.size) { pages[it].handle })
        return List(v.size / 3) { k -> QvpPassageDraw(v[k * 3], v[k * 3 + 1], v[k * 3 + 2]) }
    }

    /** Free the native passage. A second call does nothing. */
    override fun close() = nativeHandle.close()
}

/**
 * Draw the layout on [canvas] with its top-left corner at ([x], [y]), in [paint]'s colour. [pages] maps a
 * page number to the open page it was loaded from, which holds the outlines. Throws
 * [IllegalArgumentException], with nothing drawn, when a draw's page is not in the map or is closed:
 * an excerpt is never shown with words left out. The ellipsis after a cut is the host's to draw, at
 * [QvpPassageLayout.ellipsis]. [draws] replaces the layout's own list: pass
 * [QvpPassage.styledDrawList] with [pageColors] true to fill each path in its page's colour, so the
 * letters the pages colour show in the passage. [paint] keeps its other settings. A dressed passage's
 * medallions ([QvpPassageLayout.ornaments]) are painted first, behind the ink, in their own colours.
 */
fun QvpPassageLayout.draw(canvas: Canvas, pages: Map<Int, QvpPage>, paint: Paint, x: Float = 0f, y: Float = 0f,
                          draws: List<QvpPassageDraw> = this.draws, pageColors: Boolean = false) {
    var seen = -1
    for (d in draws) if (d.page != seen) {
        seen = d.page
        require(pages[seen]?.isOpen == true) { "draw: page $seen of the passage is missing or closed" }
    }
    val m = Matrix()
    var cur = -1
    val colors = HashMap<Int, IntArray>()
    val ink = paint.color
    canvas.save()
    if (ornaments.isNotEmpty()) {
        val op = Paint(paint)
        for (o in ornaments) {
            val place = o.placement ?: continue
            if (place != cur) {
                val q = placements.getOrElse(place) { QvpPlacement.IDENTITY }
                m.setScale(scale * q.kx, scale * q.ky)
                m.postTranslate(x + scale * q.dx, y + scale * q.dy)
                canvas.restore(); canvas.save(); canvas.concat(m); cur = place
            }
            o.paint(canvas, op)
        }
        canvas.restore(); canvas.save(); cur = -1
    }
    val fill = InkFiller(canvas, paint)
    var drawn = -1
    for (d in draws) {
        val page = pages.getValue(d.page)
        // a fill ends with its page and its placement
        if (d.page != drawn || d.placement != cur) fill.flush()
        drawn = d.page
        if (pageColors) {
            val c = colors.getOrPut(d.page) { page.colors() }
            paint.color = if (d.path < c.size) QvpColor.argb(c[d.path]) else ink
        }
        if (d.placement != cur) {
            // A point p of a path lands at scale · (k · p + d): the placement first, then the scale.
            val q = placements.getOrElse(d.placement) { QvpPlacement.IDENTITY }
            m.setScale(scale * q.kx, scale * q.ky)
            m.postTranslate(x + scale * q.dx, y + scale * q.dy)
            canvas.restore(); canvas.save(); canvas.concat(m); cur = d.placement
        }
        fill.add(page, d.path, paint.color)
    }
    fill.flush()
    canvas.restore()
    paint.color = ink
}
