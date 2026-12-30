package ws.quran.qvp

import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

/** conformance/core.tsv: what the engine answers for the things 1.0 moved into the core. */
class CoreConformanceTest {
    private val folder = generateSequence(java.io.File("").absoluteFile) { it.parentFile }
        .map { java.io.File(it, "conformance") }.first { java.io.File(it, "core.tsv").isFile }

    private fun rows(kind: String) = java.io.File(folder, "core.tsv").readLines()
        .filterNot { it.startsWith("#") }.map { it.split('\t') }.filter { it[0] == kind }.map { it.drop(1) }
    private fun bytes(hex: String) = hex.filterNot { it.isWhitespace() }.chunked(2).map { it.toInt(16).toByte() }.toByteArray()
    private fun fixture(name: String) = bytes(java.io.File(folder, name).readText())
    // `QvpPage` keeps an android.graphics.Path, which a JVM unit test cannot make. The page
    // cases go through the JNI calls the class makes.
    private fun <T> page(block: (Long) -> T): T {
        val h = QvpNative.pageLoad(fixture("qvp1-letters.hex"))
        check(h != 0L) { QvpNative.lastError() }
        try { return block(h) } finally { QvpNative.pageFree(h) }
    }

    @Test fun pageLabels() = page { h ->
        for (r in rows("label")) assertEquals(r[1], QvpNative.pageLabel(h, (if (r[0] == "ar") QvpLanguage.ARABIC else QvpLanguage.ENGLISH).id))
    }

    @Test fun theBandFollowsTheSelection() = page { h ->
        val band = QvpHighlightStyle(mode = HighlightMode.BAND)
        QvpNative.selectionBand(h, band.ints(), band.floats())
        var now = 0.0
        for (r in rows("select")) {
            if (r[0] == "-") QvpNative.select(h, -1, -1) else QvpNative.select(h, r[0].toInt(), r[1].toInt())
            now += 10_000
            QvpNative.tick(h, now)
            val under = QvpNative.highlightHandles(h).flatMap { QvpNative.highlightWords(h, it).toList() }
            assertEquals("select ${r[0]} ${r[1]}", r[2], under.joinToString(",").ifEmpty { "-" })
        }
    }

    @Test fun ornamentStyles() = QvpOrnaments(fixture("qvo2-dress.hex")).use { set ->
        val got = set.styles().map { s ->
            listOf(s.style, s.riwayah, s.lineage.name.lowercase()) +
                listOf(s.ayahMark, s.surahHeader, s.pageFrame, s.marginFrame).map { it?.index?.toString() ?: "-" }
        }
        assertEquals(rows("style"), got)
    }

    @Test fun tajweedScheme() = QvpTajweed(fixture("qtd1.hex")).use { t ->
        fun hex(c: Int) = "%08x".format(c)
        fun text(m: Map<String, String>, language: String) = m[language] ?: "-"
        assertEquals(rows("scheme")[0], listOf(t.scheme, t.riwayah, text(t.name, "ar"), text(t.name, "en"), text(t.shortName, "en")))
        assertEquals(rows("class"), t.classes.map { listOf(it.index.toString(), it.id, hex(it.color), it.priority.toString(), text(it.label, "ar"), text(it.label, "en")) })
        assertEquals(rows("legend"), t.legend.map { listOf(hex(it.color), it.classes.joinToString(","), text(it.label, "ar"), text(it.label, "en")) })
    }

    @Test fun aFailedLoadSaysWhy() {
        for (r in rows("error")) {
            val b = bytes(r[1])
            if (r[0] == "page") {
                assertEquals(0L, QvpNative.pageLoad(b))
                assertEquals(r[0], r[2], QvpNative.lastError())
                continue
            }
            val e = assertThrows(r[0], IllegalArgumentException::class.java) {
                when (r[0]) { "atlas" -> QvpAtlas(b); "ornaments" -> QvpOrnaments(b); else -> QvpTajweed(b) }
            }
            assertEquals(r[0], true, e.message!!.endsWith(": ${r[2]}"))
        }
    }
}
