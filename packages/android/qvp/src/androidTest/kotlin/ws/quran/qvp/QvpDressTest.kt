// Dress through the Kotlin wrapper: conformance/scenarios/dress.json replayed on its page and on
// its passages, and what the page view does with a page that has a border and labels. The
// ornaments are the plain shapes of conformance/qvo2-dress.hex, which every wrapper loads. The
// pages, the scenario file and the set reach the test assets through
// scripts/sync-android-test-data.sh.
package ws.quran.qvp

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class QvpDressTest {
    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val assets = instrumentation.context.assets
    private fun bytes(name: String) = assets.open(name).use { it.readBytes() }
    private val json by lazy { JSONObject(bytes("dress.json").toString(Charsets.UTF_8)) }
    private val tolerance by lazy { json.getDouble("tolerance") }

    /** The ornament set of the scenarios: a medallion, a band and two borders in the style "test",
     * the second border with plaques, a lettering and a margin frame. */
    private val ornamentBytes by lazy {
        val hex = bytes(json.getString("ornaments")).toString(Charsets.UTF_8).filterNot { it.isWhitespace() }
        ByteArray(hex.length / 2) { hex.substring(it * 2, it * 2 + 2).toInt(16).toByte() }
    }

    @Test
    fun theSetReadsBack() {
        QvpOrnaments(ornamentBytes).use { set ->
            assertEquals(6, set.count)
            val kinds = listOf(QvpOrnamentKind.AYAH_MARK, QvpOrnamentKind.SURAH_HEADER, QvpOrnamentKind.PAGE_FRAME, QvpOrnamentKind.PAGE_FRAME,
                               QvpOrnamentKind.LETTERING, QvpOrnamentKind.MARGIN_FRAME)
            assertEquals(kinds, set.list.map { it.kind })
            assertEquals(List(4) { QvpLineage.SCAN } + QvpLineage.VECTOR + QvpLineage.SCAN, set.list.map { it.lineage })
            assertEquals(listOf(false, false, false, true, false, false), set.list.map { it.hasPlaques })
            val mark = set.list[0]
            assertEquals("test", mark.style)
            assertEquals("Hafs 'an 'Asim", mark.riwayah)
            assertEquals(QvpLicence("CC0-1.0", "confirmed", true, "plain shapes for tests"), mark.licence)
            assertEquals(listOf("slot", "c1", "c2", "s1", "line"), mark.parts.map { it.name })
            assertEquals(QvpOrnamentPart(1, 0x00649bff, false, "c1"), mark.parts[1])
            assertEquals(QvpOrnamentPart(4, 0x303641ff, true, "line"), mark.parts[4])

            assertEquals(2, set.find(QvpOrnamentKind.PAGE_FRAME, "test")?.index)
            assertNull(set.find(QvpOrnamentKind.AYAH_MARK, "nope"))
            assertEquals(listOf(set.list[4]), set.ofKind(QvpOrnamentKind.LETTERING))
            // a style has up to one ornament of each kind; a lettering is no style
            val styles = set.styles()
            assertEquals(listOf("test", "test-plaques"), styles.map { it.style })
            assertEquals(listOf(set.list[0], set.list[1], set.list[2], set.list[5]), styles[0].let { listOf(it.ayahMark, it.surahHeader, it.pageFrame, it.marginFrame) })
            assertEquals(listOf(null, null, set.list[3], null), styles[1].let { listOf(it.ayahMark, it.surahHeader, it.pageFrame, it.marginFrame) })
        }
        assertThrows(IllegalArgumentException::class.java) { QvpOrnaments(byteArrayOf(1, 2, 3)) }
    }

    // ── the scenarios ──

    private fun close(got: Float, want: Double, what: String) =
        assertTrue("$what: got $got, engine says $want", Math.abs(got - want) <= tolerance * Math.max(1.0, Math.abs(want)))
    private fun JSONArray.strings() = List(length()) { getString(it) }
    private inline fun <reified E : Enum<E>> named(name: String) = enumValues<E>().first { it.name.lowercase() == name }

    /** The dress of one scenario as this wrapper takes it. */
    private fun dress(d: JSONObject): QvpDressSpec {
        val index = { k: String -> if (d.has(k)) QvpOrnamentRef.Index(d.getInt(k)) else null }
        val f = { k: String -> d.getDouble(k).toFloat() }
        val colors = d.getJSONArray("colors")
        return QvpDressSpec(ayahMark = index("ayahMark"), surahHeader = index("surahHeader"), pageFrame = index("pageFrame"),
                            marginFrame = index("marginFrame"), lettering = index("lettering"),
                            labels = d.getJSONArray("labels").strings().map { named<QvpDressLabel>(it) }.toSet(),
                            gap = f("gap"), bandGap = f("bandGap"), ayahMarkScale = f("ayahMarkScale"), pageFrameScale = f("pageFrameScale"), labelScale = f("labelScale"),
                            atBinding = d.getBoolean("atBinding"),
                            lineArt = d.getJSONArray("lineArt").strings().map { named<QvpOrnamentKind>(it) }.toSet(), dark = d.getBoolean("dark"),
                            colors = List(colors.length()) { colors.getJSONArray(it).let { c -> QvpPartColor(c.getInt(0), c.getInt(1), c.getLong(2).toInt()) } })
    }

    /** A row is placement, colour, flags, stroke width, part, the 6 numbers of the matrix, the box
     * of the outline's points, then the offset and the colour of each stop. */
    private fun same(got: List<QvpOrnamentDraw>, rows: JSONArray, tag: String) {
        assertEquals("$tag: draws", rows.length(), got.size)
        val m = FloatArray(9); val box = RectF()
        got.forEachIndexed { i, o ->
            val row = rows.getJSONArray(i); val what = "$tag draw $i"; val flags = row.getInt(2)
            assertEquals("$what placement", row.getLong(0).let { if (it == 0xffffffffL) null else it.toInt() }, o.placement)
            assertEquals("$what colour", row.getLong(1).toInt(), o.color)
            assertEquals("$what kind", flags and 0xff, o.kind.id)
            assertEquals("$what flags", listOf(flags and 0x100 != 0, flags and 0x200 != 0, flags and 0x400 != 0), listOf(o.evenOdd, o.stroke, o.mitre))
            close(o.strokeWidth, row.getDouble(3), "$what stroke width")
            assertEquals("$what part", row.getInt(4), o.part)
            o.transform.getValues(m)
            // the set's outlines are straight lines, so the path's box is the points'
            @Suppress("DEPRECATION") o.path.computeBounds(box, true)
            listOf(m[0], m[3], m[1], m[4], m[2], m[5], box.left, box.top, box.right, box.bottom).forEachIndexed { k, v -> close(v, row.getDouble(5 + k), "$what number $k") }
            val stops = (row.length() - 15) / 2
            if (stops == 0) { assertNull("$what is flat", o.gradient); return@forEachIndexed }
            assertEquals("$what gradient", flags and 0x1000 != 0, o.gradient!!.radial)
            assertEquals("$what stops", List(stops) { row.getLong(16 + 2 * it).toInt() }, o.gradient!!.stops.map { it.color })
            o.gradient!!.stops.forEachIndexed { k, s -> close(s.offset, row.getDouble(15 + 2 * k), "$what stop $k") }
        }
    }

    /**
     * Every wrapper replays the pages of conformance/scenarios/dress.json: the layout with the
     * border and the labels in it, the readout, every label with its place, and everything there is
     * to paint.
     */
    @Test
    fun dressScenariosMatchTheEngine() {
        val cases = json.getJSONArray("cases")
        assertEquals(10, cases.length())
        QvpOrnaments(ornamentBytes).use { set ->
            QvpPage(bytes("042.qvp")).use { page ->
                val ink = page.defaultInk
                for (i in 0 until cases.length()) {
                    val c = cases.getJSONObject(i); val tag = c.getString("name"); val s = c.getJSONObject("spec")
                    val f = { k: String -> s.optDouble(k, 0.0).toFloat() }
                    val spec = QvpLayoutSpec(f("viewportW"), f("viewportH"), f("padTop"), f("padBottom"), f("padLeft"), f("padRight"),
                                             fillHeight = s.optBoolean("fillHeight"), cropLeft = f("cropLeft"), cropRight = f("cropRight"), maxAspectSlack = f("maxAspectSlack"),
                                             keepSurround = s.optBoolean("keepSurround"),
                                             reflow = s.optJSONObject("reflow")?.let { QvpReflowSpec(zoom = it.getDouble("zoom").toFloat()) })
                    page.undress()
                    page.layout(spec)
                    val info = page.dress(set, dress(c.getJSONObject("dress")))
                    assertNotNull("$tag: the engine refused the dress", info)
                    // a new ink comes after the dress, as a theme's does: the labels and the line art follow it
                    val own = c.getLong("ink").toInt()
                    page.setDefaultColor(if (own == 0) ink else own)

                    val l = page.currentLayout!!; val want = c.getJSONObject("layout")
                    mapOf("scale" to l.scale, "offsetX" to l.offsetX, "offsetY" to l.offsetY, "contentW" to l.contentW, "contentH" to l.contentH,
                          "fitScale" to l.fitScale, "fitX" to l.fitX, "fitY" to l.fitY).forEach { (k, v) -> close(v, want.getDouble(k), "$tag $k") }
                    close(page.layoutPrintedHeight(spec), c.getDouble("printedHeight"), "$tag layoutPrintedHeight")

                    val read = page.dressInfo()!!; val w = c.getJSONObject("info")
                    val id = { k: String -> if (w.isNull(k)) null else w.getInt(k) }
                    assertEquals(tag, listOf("ayahMark", "surahHeader", "pageFrame", "marginFrame", "lettering").map { id(it) },
                                 listOf(read.ayahMark, read.surahHeader, read.pageFrame, read.marginFrame, read.lettering))
                    assertEquals(tag, listOf("ayahMarks", "surahHeaders", "frameRepeats", "labels", "draws").map { w.getInt(it) },
                                 listOf(read.ayahMarks, read.surahHeaders, read.frameRepeats, read.labels, read.draws))
                    assertEquals("$tag: a new ink moves nothing", info!!.viewBox, read.viewBox)
                    read.viewBox.run { listOf(x, y, width, height) }.forEachIndexed { k, v -> close(v, w.getJSONArray("viewBox").getDouble(k), "$tag viewBox[$k]") }

                    val labels = page.dressLabels(); val wantLabels = c.getJSONArray("labels")
                    assertEquals("$tag labels", wantLabels.length(), labels.size)
                    labels.forEachIndexed { k, got ->
                        val x = wantLabels.getJSONObject(k); val what = "$tag label $k"; val number = x.getInt("number")
                        assertEquals(what, x.getString("label"), got.label.name.lowercase())
                        assertEquals(what, number, got.number)
                        assertEquals(what, if (got.label == QvpPageLabelKind.MARGIN_MARK) QvpMarginMark.entries[number] else null, got.marginMark)
                        assertEquals(what, x.getString("side"), got.side.name.lowercase())
                        assertEquals(what, x.getBoolean("isDrawn"), got.isDrawn)
                        listOf(got.x0, got.y0, got.x1, got.y1).forEachIndexed { j, v -> close(v, x.getJSONArray("place").getDouble(j), "$what place[$j]") }
                        listOf(got.inkX0, got.inkY0, got.inkX1, got.inkY1).forEachIndexed { j, v -> close(v, x.getJSONArray("ink").getDouble(j), "$what ink[$j]") }
                        close(got.baseline, x.getDouble("baseline"), "$what baseline")
                    }
                    same(page.dressDrawList(), c.getJSONArray("draws"), tag)
                }
                page.undress()
                assertNull(page.dressInfo()); assertTrue(page.dressDrawList().isEmpty()); assertTrue(page.dressLabels().isEmpty())
            }
        }
    }

    /**
     * Every wrapper replays the passages of conformance/scenarios/dress.json: ayahs of page 042 in
     * the synthetic medallion, on one row, on wrapped rows, cut with the medallion kept, with no
     * medallions, and a medallion alone. The layout makes room for each design, each outline is
     * listed under the placement of its word, and `draw` paints the designs behind the ink.
     */
    @Test
    fun dressedPassagesMatchTheEngine() {
        val passages = json.getJSONArray("passages")
        assertEquals(5, passages.length())
        QvpOrnaments(ornamentBytes).use { set ->
            QvpPage(bytes("042.qvp")).use { page ->
                for (i in 0 until passages.length()) {
                    val c = passages.getJSONObject(i)
                    val (surah, from, to) = Triple(c.getInt("surah"), c.getInt("from"), c.getInt("to"))
                    val alone = c.getBoolean("ayahMark")
                    val tag = "dressed passage $surah:$from-$to${if (alone) " medallion" else ""}"
                    val s = c.getJSONObject("spec")
                    val spec = QvpPassageSpec(
                        width = s.getDouble("width").toFloat(), scale = s.getDouble("scale").toFloat(), align = named<QvpPassageAlign>(s.getString("align")),
                        maxRows = s.getInt("maxRows"), keepAyahMark = s.getBoolean("keepAyahMark"),
                        omitAyahMarks = s.getBoolean("omitAyahMarks"), ellipsisWidth = s.getDouble("ellipsisWidth").toFloat(),
                    )
                    val passage = if (alone) QvpPassage.ayahMark(listOf(page), surah, from) else QvpPassage.load(listOf(page), surah, from, to)
                    passage.use { p ->
                        p.layout(spec)
                        assertTrue("$tag: the engine refused the dress", p.dress(set, dress(c.getJSONObject("dress"))))
                        assertNull("$tag: the dress drops the layout", p.currentLayout)
                        val l = p.layout(spec)!!
                        val want = c.getJSONObject("layout")
                        close(l.width, want.getDouble("width"), "$tag width")
                        close(l.height, want.getDouble("height"), "$tag height")
                        close(l.scale, want.getDouble("scale"), "$tag scale")
                        assertEquals(tag, listOf("draws", "words", "placements").map { want.getInt(it) }, listOf(l.draws.size, l.words.size, l.placements.size))
                        same(l.ornaments, c.getJSONArray("ornaments"), tag)
                        assertTrue("$tag: medallions, each under a word", l.ornaments.all { it.kind == QvpOrnamentKind.AYAH_MARK && it.placement!! < l.placements.size })
                        // a pixel inside the first filled design, where no ink is, shows it
                        val first = l.ornaments.firstOrNull { !it.stroke && it.gradient == null }
                        if (first != null && !alone) {
                            val b = Bitmap.createBitmap(Math.ceil(l.width.toDouble()).toInt(), Math.ceil(l.height.toDouble()).toInt(), Bitmap.Config.ARGB_8888)
                            l.draw(Canvas(b), mapOf(page.pageNo to page), Paint(Paint.ANTI_ALIAS_FLAG).apply { color = Color.BLACK })
                            val box = RectF(); @Suppress("DEPRECATION") first.path.computeBounds(box, true)
                            // a point just inside the design's left edge
                            val at = floatArrayOf(box.left + box.width() * 0.08f, box.centerY()); first.transform.mapPoints(at)
                            val q = l.placements[first.placement!!]
                            near(QvpColor.argb(first.color), b.getPixel((l.scale * (q.kx * at[0] + q.dx)).toInt(), (l.scale * (q.ky * at[1] + q.dy)).toInt()), 2, "$tag: the design is behind the ink")
                        }
                        p.undress()
                        assertTrue("$tag undressed", p.layout(spec)!!.ornaments.isEmpty())
                    }
                }
            }
        }
    }

    // ── painting ──

    /** The largest difference of a channel of two ARGB colours is at most [by]. */
    private fun near(want: Int, got: Int, by: Int, what: String) {
        val d = listOf(24, 16, 8, 0).maxOf { Math.abs(((want ushr it) and 0xff) - ((got ushr it) and 0xff)) }
        assertTrue("$what: got ${Integer.toHexString(got)}, want ${Integer.toHexString(want)}", d <= by)
    }

    /**
     * A draw's gradient runs from (0, 0) to (1, 0), or out to the unit circle, in the units of its
     * path, and goes on past both ends. A pen line has mitred joins only when it says so.
     */
    @Test
    fun aDrawPaintsItsGradientAndItsPen() {
        val red = 0xffff0000.toInt(); val blue = 0xff0000ff.toInt(); val half = 0xff800080.toInt()
        fun matrix(a: Float, b: Float, c: Float, d: Float, tx: Float, ty: Float) = Matrix().apply { setValues(floatArrayOf(a, c, tx, b, d, ty, 0f, 0f, 1f)) }
        val stops = listOf(QvpOrnamentStop(0f, 0xff0000ff.toInt()), QvpOrnamentStop(1f, 0x0000ffff))
        val paint = Paint(Paint.ANTI_ALIAS_FLAG)
        fun painted(path: Path, t: Matrix, radial: Boolean? = null, stroke: Float = 0f, mitre: Boolean = false): Bitmap {
            val b = Bitmap.createBitmap(120, 120, Bitmap.Config.ARGB_8888)
            QvpOrnamentDraw(path, t, 0x112233ff, radial?.let { QvpOrnamentGradient(it, stops) }, QvpOrnamentKind.PAGE_FRAME, false, stroke > 0f, stroke, mitre, 0, null)
                .paint(Canvas(b), paint)
            return b
        }
        // across the page: the path is 3 units wide and the gradient takes the middle one
        val bar = Path().apply { addRect(-1f, 0f, 2f, 1f, Path.Direction.CW) }
        val linear = painted(bar, matrix(40f, 0f, 0f, 40f, 40f, 40f), radial = false)
        near(red, linear.getPixel(5, 60), 1, "before the start")
        near(half, linear.getPixel(60, 60), 6, "half way")
        near(blue, linear.getPixel(115, 60), 1, "past the end")
        assertEquals("nothing outside the path", 0, linear.getPixel(60, 20))
        // turned a quarter, it runs down the page
        val down = painted(bar, matrix(0f, 40f, -40f, 0f, 80f, 40f), radial = false)
        near(red, down.getPixel(60, 5), 1, "above the start"); near(blue, down.getPixel(60, 115), 1, "below the end")
        val disc = painted(Path().apply { addRect(-2f, -2f, 2f, 2f, Path.Direction.CW) }, matrix(30f, 0f, 0f, 30f, 60f, 60f), radial = true)
        near(red, disc.getPixel(60, 60), 10, "the centre"); near(half, disc.getPixel(75, 60), 10, "half way out"); near(blue, disc.getPixel(5, 5), 1, "past the circle")
        // a corner: the mitre fills its tip, a round join does not
        val corner = Path().apply { moveTo(2f, 10f); lineTo(2f, 2f); lineTo(10f, 2f) }
        val t = matrix(10f, 0f, 0f, 10f, 0f, 0f)
        near(0xff112233.toInt(), painted(corner, t, stroke = 2f, mitre = true).getPixel(11, 11), 0, "a mitred tip")
        assertEquals("a round join", 0, painted(corner, t, stroke = 2f).getPixel(11, 11))
        // a pen line can carry a gradient too
        val line = Path().apply { moveTo(-1f, 0f); lineTo(2f, 0f) }
        val shaded = painted(line, matrix(40f, 0f, 0f, 40f, 40f, 60f), radial = false, stroke = 0.5f)
        near(red, shaded.getPixel(5, 60), 1, "a shaded line"); near(blue, shaded.getPixel(115, 60), 1, "a shaded line")
        assertEquals(0, shaded.getPixel(60, 90))
    }

    // ── the page ──

    @Test
    fun aDressIsPlacedDrawnAndTakenOff() {
        val page = QvpPage(bytes("604.qvp"))
        val set = QvpOrnaments(ornamentBytes)
        try {
            assertNull(page.dressInfo())
            assertEquals(0, page.dressRevision())
            assertTrue(page.dressDrawList().isEmpty())
            val ring = (0 until page.nPaths).first { page.pathKind(it) == QvpKind.AYAH_MARK_ORNAMENT && page.colorOf(it) and 0xff != 0 }
            val spec = QvpLayoutSpec(690f, 1100f, 20f, 20f)
            val bare = page.layout(spec)

            // refused: nothing to dress, an ornament of another kind, and no such style
            assertNull(page.dress(set, QvpDressSpec()))
            assertNull(page.dress(set, QvpDressSpec(ayahMark = set.list[2])))
            assertNull(page.dress(set, QvpDressSpec(style = "nope")))
            assertNull(page.dressInfo())

            // a style fills four kinds, a label is an option of its own, and the page makes room
            val info = page.dress(set, QvpDressSpec(style = "test", labels = setOf(QvpDressLabel.PAGE_NUMBER)))!!
            assertEquals(listOf(0, 1, 2, 5, 4), listOf(info.ayahMark, info.surahHeader, info.pageFrame, info.marginFrame, info.lettering))
            assertTrue(info.ayahMarks > 0)
            assertEquals(3, info.surahHeaders)
            assertTrue(info.frameRepeats > 8)
            assertEquals(1, info.labels)
            assertEquals("the print's own ring is hidden", 0, page.colorOf(ring) and 0xff)
            assertEquals(info, page.dressInfo())
            val laid = page.currentLayout!!
            assertTrue("the text gives way to the border", laid.scale < bare.scale)
            assertEquals(bare.contentW, laid.contentW, 0.01f)
            // everything the page shows is inside its content
            val box = info.viewBox; val top = laid.offsetY + box.y * laid.scale; val left = laid.offsetX + box.x * laid.scale
            assertEquals(20f, top, 0.01f)
            assertTrue(left >= -0.01f && left + box.width * laid.scale <= laid.contentW + 0.01f)
            assertEquals(laid.contentH - 20f, top + box.height * laid.scale, 0.05f)
            val label = page.dressLabels().single()
            assertEquals(QvpPageLabelKind.PAGE_NUMBER, label.label); assertEquals(604, label.number); assertTrue(label.isDrawn)

            // the same layout keeps the list, and another one builds it again
            val draws = page.dressDrawList()
            assertEquals(info.draws, draws.size)
            page.layout(spec)
            assertEquals("nothing moved", info.revision, page.dressRevision())
            assertSame(draws, page.dressDrawList())
            page.layout(QvpLayoutSpec(500f, 1100f))
            assertNotEquals(info.revision, page.dressRevision())

            // a kind set on its own overrides the style; line art keeps the pen lines and the solid
            // shapes, in the ink of the page
            val mixed = page.dress(set, QvpDressSpec(style = "test", pageFrame = QvpOrnamentRef.None, lineArt = QvpDressSpec.ALL_LINE_ART))!!
            assertNull(mixed.pageFrame); assertEquals(5, mixed.marginFrame); assertNull(mixed.lettering)
            assertFalse(page.dressDrawList().isEmpty())
            assertTrue(page.dressDrawList().all { it.color == page.defaultInk && it.placement != null && it.gradient == null })

            // the set can go: the page keeps its dress, and draws it at a size it never had
            assertNotNull(page.dress(set, QvpDressSpec(style = "test")))
            set.close()
            assertTrue(set.isClosed)
            page.layout(QvpLayoutSpec(1200f, 1000f))
            assertFalse(page.dressDrawList().isEmpty())
            assertTrue(page.dressDrawList().none { it.path.isEmpty })
            page.undress()
            assertNull(page.dressInfo())
            assertEquals(0, page.dressRevision())
            assertNotEquals("undress brings the printed ring back", 0, page.colorOf(ring) and 0xff)
            assertEquals(1200f, page.currentLayout!!.contentW, 0.01f)
        } finally {
            set.close()
            page.close()
        }
    }

    /** The pages that wear a set share its paths, and a set keeps no more than its limit. */
    @Test
    fun pagesShareThePathsOfTheirSet() {
        QvpOrnaments(ornamentBytes).use { set ->
            QvpPage(bytes("042.qvp")).use { a ->
                QvpPage(bytes("042.qvp")).use { b ->
                    for (p in listOf(a, b)) { p.layout(QvpLayoutSpec(390f, 844f)); assertNotNull(p.dress(set, QvpDressSpec(style = "test", labels = QvpDressSpec.ALL_LABELS))) }
                    assertFalse(a.dressDrawList().isEmpty())
                    a.dressDrawList().zip(b.dressDrawList()).forEach { (x, y) -> assertSame(x.path, y.path) }
                }
            }
        }
        // outlines of more than half the limit: the set keeps one of them at a time
        val n = OrnamentPaths.LIMIT / 2 + 1
        val ops = ByteArray(n) { if (it == 0) 0 else 1 }; val pts = FloatArray(2 * n) { 1f }
        val paths = OrnamentPaths(); var asked = 0
        fun path(number: Int, evenOdd: Boolean = false) = paths.path(number, evenOdd, { asked++; ops }, { pts })
        val first = path(1)
        assertSame(first, path(1)); assertEquals(1, asked)
        path(2)
        assertEquals(1, paths.size)
        assertTrue("over the limit every path is dropped and built again", path(1) !== first)
        assertEquals(3, asked)
        assertEquals("one outline has a path for each fill rule", Path.FillType.EVEN_ODD, path(1, evenOdd = true).fillType)
    }

    // ── the view ──

    private fun frame(view: QvpPageView): Bitmap =
        Bitmap.createBitmap(view.width, view.height, Bitmap.Config.ARGB_8888).also { view.draw(Canvas(it)) }
    private fun view(w: Int, h: Int) = QvpPageView(instrumentation.targetContext).apply { padTop = 40f; padBottom = 40f; padSide = 24f; layout(0, 0, w, h) }

    /**
     * A dressed page is fitted, held and scrolled as any page is. The ornament layer is drawn once
     * and moved with the page, and a second page of the same number brings its own.
     */
    @Test
    fun aViewShowsTheWholeBorderAndKeepsItsLayer() = instrumentation.runOnMainSync {
        val red = 0xffff0000.toInt()
        // the border's ground filled red, so a probe can tell it from the ink
        fun spec(set: QvpOrnaments) = QvpDressSpec(style = "test", colors = listOf(QvpPartColor(2, 1, 0xff0000ff.toInt())))
        // the box of the red pixels: left, right, top, bottom
        fun reach(b: Bitmap): List<Int> {
            val row = IntArray(b.width); val x = sortedSetOf<Int>(); val y = sortedSetOf<Int>()
            for (j in 0 until b.height) { b.getPixels(row, 0, b.width, 0, j, b.width, 1); row.forEachIndexed { i, c -> if (c == red) { x += i; y += j } } }
            assertTrue("the border is on the screen", x.isNotEmpty())
            return listOf(x.first(), x.last(), y.first(), y.last())
        }
        QvpOrnaments(ornamentBytes).use { set ->
            val page = QvpPage(bytes("042.qvp")); val again = QvpPage(bytes("042.qvp"))
            val shown = view(W, H)
            try {
                shown.page = page
                val bare = frame(shown)
                assertNotNull(page.dress(set, spec(set)))
                shown.resetView()
                val l = page.currentLayout!!; val box = page.dressInfo()!!.viewBox
                val first = frame(shown)
                val built = shown.lastOrnamentMs
                assertTrue(built > 0.0)
                assertEquals(page.dressInfo()!!.draws, shown.lastOrnamentDraws)
                // the border stands where the engine put it, on all four sides, inside the screen
                val s = shown.viewScale * l.scale; val x0 = shown.viewOx + shown.viewScale * l.offsetX + box.x * s; val y0 = shown.viewOy + shown.viewScale * l.offsetY + box.y * s
                val (left, right, top, bottom) = reach(first)
                assertTrue("left $left, right $right, top $top, bottom $bottom of $W × $H", left >= x0 - 1 && right <= x0 + box.width * s + 1 && top >= y0 - 1 && bottom <= y0 + box.height * s + 1)
                assertEquals("the same margin on both sides", left.toDouble(), (W - 1 - right).toDouble(), 2.0)
                // a highlight draws the frame again and leaves the layer alone
                page.highlight(Target.ayah(2, 255), QvpHighlightStyle(mode = HighlightMode.BOTH))
                assertFalse(frame(shown).sameAs(first))
                assertEquals(built, shown.lastOrnamentMs, 0.0)
                page.clearHighlights()
                assertTrue(frame(shown).sameAs(first))

                // an enlarged page leaves the border out (the test runs with animations off)
                shown.zoomToStep(shown.zoomSteps.size - 1)
                val row = IntArray(W * H).also { frame(shown).getPixels(it, 0, W, 0, 0, W, H) }
                assertFalse("no border on an enlarged page", row.any { it == red })
                shown.zoomToStep(0); shown.resetView()
                // kept, a drag on the reflowed page moves the border with the text
                shown.keepSurround = true; shown.resetView()
                shown.zoomToStep(shown.zoomSteps.size - 1); shown.scrollPage(1e6f)
                val open = frame(shown)
                val from = reach(open)[2]; shown.scrollPage(-10f)
                assertEquals("the border scrolls with the page", from - 10, reach(frame(shown))[2])
                shown.scrollPage(1e6f)
                assertTrue(frame(shown).sameAs(open))
                shown.scrollPage(-1e6f)
                assertEquals("the bottom of the border is on the screen at the end", (H - 1 - from).toDouble(), reach(frame(shown))[3].toDouble(), 2.0)
                shown.zoomToStep(0); shown.resetView()
                assertTrue(frame(shown).sameAs(first))

                // the same number loaded again, dressed in the medallion alone: its own ink and no border
                shown.page = again
                assertTrue(frame(shown).sameAs(bare))
                assertNotNull(again.dress(set, QvpDressSpec(pageFrame = set.list[2])))
                shown.resetView()
                val other = frame(shown)
                assertFalse(other.sameAs(first))
                shown.page = page
                assertTrue(frame(shown).sameAs(first))
                page.undress(); shown.resetView()
                assertTrue(frame(shown).sameAs(bare))
            } finally {
                shown.page = null
                page.close(); again.close()
            }
        }
    }
    private companion object {
        const val W = 1080
        const val H = 1920
    }
}
