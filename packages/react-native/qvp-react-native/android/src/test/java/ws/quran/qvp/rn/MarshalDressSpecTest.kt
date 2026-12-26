package ws.quran.qvp.rn

import org.junit.Assert.assertEquals
import org.junit.Test
import ws.quran.qvp.QvpDressLabel
import ws.quran.qvp.QvpDressSpec
import ws.quran.qvp.QvpLabelSide
import ws.quran.qvp.QvpMarginMark
import ws.quran.qvp.QvpOrnamentKind
import ws.quran.qvp.QvpOrnamentRef
import ws.quran.qvp.QvpPageLabel
import ws.quran.qvp.QvpPageLabelKind
import ws.quran.qvp.QvpPartColor

/**
 * [Marshal.dressSpec] on the plain values that `ReadableMap.toHashMap()` gives: a number is a
 * Double, an array is an ArrayList, a map is a HashMap.
 */
class MarshalDressSpecTest {
    private val defaults = QvpDressSpec()

    /** The QVP_LINE_ART_* bits, as the library computes them for the bridge. */
    private fun lineArtBits(s: QvpDressSpec): Int = s.lineArt.fold(0) { m, k -> m or (1 shl k.id) }

    /** The flat colour record, as the library gives it to the bridge. */
    private fun colorTriples(s: QvpDressSpec): List<Int> = s.colors.flatMap { listOf(it.ornament, it.part, it.color) }

    @Test
    fun fullSpecGivesEveryField() {
        val spec = Marshal.dressSpec(hashMapOf(
            "ayahMark" to 3.0,
            "surahHeader" to "madinah",
            "pageFrame" to 0.0,
            "marginFrame" to 5.0,
            "lettering" to "mushaf-hafs-1441",
            "labels" to arrayListOf("surah_name", "juz", "margin_mark"),
            "gap" to 7.5,
            "bandGap" to 2.0,
            "ayahMarkScale" to 1.25,
            "pageFrameScale" to 0.5,
            "labelScale" to 1.5,
            "atBinding" to true,
            "lineArt" to arrayListOf("ayah_mark", "page_frame"),
            "dark" to true,
            "colors" to arrayListOf(
                arrayListOf(3.0, 1.0, "#1a73e8"),
                arrayListOf(0.0, 2.0, "#abc"),
                arrayListOf(0.0, 4.0, "#11223344"),
                arrayListOf(1.0, 0.0, 4278190335.0),
            ),
        ))
        assertEquals(QvpOrnamentRef.Index(3), spec.ayahMark)
        assertEquals(QvpOrnamentRef.Style("madinah"), spec.surahHeader)
        assertEquals(QvpOrnamentRef.Index(0), spec.pageFrame)
        assertEquals(QvpOrnamentRef.Index(5), spec.marginFrame)
        assertEquals(QvpOrnamentRef.Style("mushaf-hafs-1441"), spec.lettering)
        assertEquals(setOf(QvpDressLabel.SURAH_NAME, QvpDressLabel.JUZ, QvpDressLabel.MARGIN_MARK), spec.labels)
        assertEquals(null, spec.style)
        assertEquals(7.5f, spec.gap, 0f)
        assertEquals(2f, spec.bandGap, 0f)
        assertEquals(1.25f, spec.ayahMarkScale, 0f)
        assertEquals(0.5f, spec.pageFrameScale, 0f)
        assertEquals(1.5f, spec.labelScale, 0f)
        assertEquals(true, spec.atBinding)
        assertEquals(true, spec.dark)
        assertEquals(setOf(QvpOrnamentKind.AYAH_MARK, QvpOrnamentKind.PAGE_FRAME), spec.lineArt)
        assertEquals(0b101, lineArtBits(spec))
        assertEquals(listOf(
            3, 1, 0x1a73e8ff,
            0, 2, 0xaabbccff.toInt(),
            0, 4, 0x11223344,
            1, 0, 0xff0000ff.toInt(),
        ), colorTriples(spec))
    }

    @Test
    fun lineArtTakesNamesInAnyCaseAndIndices() {
        val spec = Marshal.dressSpec(hashMapOf("lineArt" to arrayListOf("SURAH_HEADER", 0.0, 2.0, "margin_frame")))
        assertEquals(QvpDressSpec.ALL_LINE_ART, spec.lineArt)
        assertEquals(0b1111, lineArtBits(spec))
    }

    @Test
    fun missingKeysKeepTheDefaults() {
        val spec = Marshal.dressSpec(hashMapOf<String, Any?>())
        assertEquals(QvpOrnamentRef.None, spec.ayahMark)
        assertEquals(QvpOrnamentRef.None, spec.surahHeader)
        assertEquals(QvpOrnamentRef.None, spec.pageFrame)
        assertEquals(QvpOrnamentRef.None, spec.marginFrame)
        assertEquals(QvpOrnamentRef.None, spec.lettering)
        assertEquals(emptySet<QvpDressLabel>(), spec.labels)
        assertEquals(false, spec.dark)
        assertEquals(false, spec.atBinding)
        assertEquals(defaults.labelScale, spec.labelScale, 0f)
        assertEquals(defaults.gap, spec.gap, 0f)
        assertEquals(defaults.bandGap, spec.bandGap, 0f)
        assertEquals(defaults.ayahMarkScale, spec.ayahMarkScale, 0f)
        assertEquals(defaults.pageFrameScale, spec.pageFrameScale, 0f)
        assertEquals(0, lineArtBits(spec))
        assertEquals(emptyList<QvpPartColor>(), spec.colors)
    }

    @Test
    fun aValueThatIsNotAMapGivesTheDefaultSpec() {
        assertEquals(defaults, Marshal.dressSpec(null))
        assertEquals(defaults, Marshal.dressSpec("madinah"))
        assertEquals(defaults, Marshal.dressSpec(arrayListOf(1.0, 2.0)))
    }

    @Test
    fun anUnparseableColourIsZero() {
        val spec = Marshal.dressSpec(hashMapOf("colors" to arrayListOf(
            arrayListOf(0.0, 1.0, "#zzzzzz"),
            arrayListOf(0.0, 2.0, ""),
            arrayListOf(0.0, 3.0, true),
            arrayListOf(0.0, 4.0),
        )))
        assertEquals(listOf(0, 1, 0, 0, 2, 0, 0, 3, 0, 0, 4, 0), colorTriples(spec))
    }

    @Test
    fun aColourEntryWithoutAnOrnamentOrPartIsDropped() {
        val spec = Marshal.dressSpec(hashMapOf("colors" to arrayListOf(
            arrayListOf("x", 1.0, "#ffffff"),
            arrayListOf(0.0, null, "#ffffff"),
            arrayListOf(0.0),
            "#ffffff",
            null,
            arrayListOf("2", "5", "#000000"),
        )))
        assertEquals(listOf(QvpPartColor(2, 5, 0x000000ff)), spec.colors)
    }

    @Test
    fun wrongTypesFallBack() {
        val spec = Marshal.dressSpec(hashMapOf(
            "ayahMark" to true,
            "surahHeader" to hashMapOf("style" to "madinah"),
            "pageFrame" to arrayListOf(1.0),
            "gap" to true,
            "bandGap" to "3.5",
            "ayahMarkScale" to "big",
            "pageFrameScale" to arrayListOf(2.0),
            "marginFrame" to true,
            "lettering" to true,
            "labels" to "juz",
            "dark" to "yes",
            "lineArt" to "ayah_mark",
            "colors" to hashMapOf("0" to "#ffffff"),
        ))
        assertEquals(QvpOrnamentRef.None, spec.ayahMark)
        assertEquals(QvpOrnamentRef.None, spec.surahHeader)
        assertEquals(QvpOrnamentRef.None, spec.pageFrame)
        assertEquals(defaults.gap, spec.gap, 0f)
        assertEquals(3.5f, spec.bandGap, 0f)
        assertEquals(defaults.ayahMarkScale, spec.ayahMarkScale, 0f)
        assertEquals(defaults.pageFrameScale, spec.pageFrameScale, 0f)
        assertEquals(QvpOrnamentRef.None, spec.marginFrame)
        assertEquals(QvpOrnamentRef.None, spec.lettering)
        assertEquals(emptySet<QvpDressLabel>(), spec.labels)
        assertEquals(defaults.dark, spec.dark)
        assertEquals(emptySet<QvpOrnamentKind>(), spec.lineArt)
        assertEquals(emptyList<QvpPartColor>(), spec.colors)
    }

    @Test
    fun unknownLineArtKindsAndLabelsAreDropped() {
        val spec = Marshal.dressSpec(hashMapOf("lineArt" to arrayListOf("frame", 9.0, -1.0, null, "ayah_mark"),
            "labels" to arrayListOf("hizb", 2.0, null, "PAGE_NUMBER")))
        assertEquals(setOf(QvpOrnamentKind.AYAH_MARK), spec.lineArt)
        assertEquals(0b1, lineArtBits(spec))
        assertEquals(setOf(QvpDressLabel.PAGE_NUMBER), spec.labels)
    }

    /** A label as JavaScript reads it: names for the ids, the ink box only when there is ink, and
     * every length through the view's own transform. */
    @Test
    fun aPageLabelGoesOutByName() {
        fun label(kind: QvpPageLabelKind, number: Int, mark: QvpMarginMark?, isDrawn: Boolean) = Marshal.pageLabel(
            QvpPageLabel(kind, number, mark, 10f, 20f, 110f, 40f, QvpLabelSide.RIGHT, isDrawn, 70f, 22f, 108f, 36f, 34f), { it / 2 }, { it / 2 + 1 })
        assertEquals(mapOf("label" to "surah_name", "number" to 36, "side" to "right", "isDrawn" to true, "x0" to 5f, "y0" to 11f, "x1" to 55f, "y1" to 21f,
            "ink" to mapOf("x0" to 35f, "y0" to 12f, "x1" to 54f, "y1" to 19f), "baseline" to 18f), label(QvpPageLabelKind.SURAH_NAME, 36, null, true))
        val mark = label(QvpPageLabelKind.MARGIN_MARK, 1, QvpMarginMark.NISF_AL_HIZB, false)
        assertEquals("margin_mark", mark["label"])
        assertEquals("nisf_al_hizb", mark["number"])
        assertEquals(null, mark["ink"])
    }
}
