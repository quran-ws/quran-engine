package ws.quran.qvp

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertSame
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class QvpAndroidTest {
    private fun pageBytes(): ByteArray = InstrumentationRegistry.getInstrumentation()
        .context.assets.open("001.qvp").use { it.readBytes() }

    @Test
    fun pageGeometryAndEngineOperationsConform() {
        assertTrue(QvpEngine.formatVersion() > 0); assertTrue(QvpEngine.version().isNotBlank())
        assertEquals("mark", QvpEngine.kindName(QvpKind.MARK))

        val page = QvpPage(pageBytes())
        try {
            assertEquals(1, page.pageNo)
            assertTrue(page.width > 0)
            assertTrue(page.height > 0)
            assertTrue(page.nWords > 0)
            assertTrue(page.nPaths > 0)
            assertEquals(page.nWords, page.words.size)
            assertEquals(page.nPaths * 8, page.table.size)
            assertEquals(page.nWords, page.targetWords(Target.page()).size)
            assertEquals(page.nWords, page.hitAreas().size)

            val paths = page.buildPaths()
            assertEquals(page.nPaths, paths.size)
            assertSame(paths, page.buildPaths())

            val layout = page.layout(QvpLayoutSpec(690f, 1100f, 24f, 24f, 16f, 16f))
            // the record ends with the surah frames, then the surround of an enlarged page
            assertEquals(listOf(1f, 0f), QvpLayoutSpec(690f, 1100f).floats().takeLast(2))
            assertEquals(listOf(0f, 1f), QvpLayoutSpec(690f, 1100f, surahHeaderFrames = false, keepSurround = true).floats().takeLast(2))
            assertTrue(layout.scale > 0)
            assertEquals(page.nLines, layout.lineDy.size)
            // the boxes a host draws its own surah frame around: page 1 carries one heading
            val headers = page.surahHeaders()
            assertEquals(1, headers.size)
            val h = headers[0]
            assertEquals(1, h.surah)
            assertTrue(h.x0 < h.titleX0 && h.x1 > h.titleX1)
            assertTrue(h.titleY1 > h.titleY0)
            val inView = page.surahHeadersView()
            assertEquals(headers.size, inView.size)
            assertTrue(inView[0].titleY0 > 0f && inView[0].titleY1 < layout.contentH)
            // the viewport-px twins: the same records as the page-space calls, inside the layout
            val marks = page.ayahMarks()
            val marksInView = page.ayahMarksView()
            assertTrue(marks.isNotEmpty())
            assertEquals(marks.map { it.ayah }, marksInView.map { it.ayah })
            assertTrue(marksInView.all { it.cy > 0f && it.cy < layout.contentH })
            // scaled by the layout, so a twin wired to the page-space call fails here
            assertTrue(layout.scale > 1.5f)
            marks.zip(marksInView).forEach { (m, v) -> assertEquals(m.r * layout.scale, v.r, 1e-2f) }
            val areasInView = page.hitAreasView()
            assertEquals(page.hitAreas().map { it.word }, areasInView.map { it.word })
            assertTrue(areasInView.all { it.y1 <= layout.contentH + 1f })
            val ayah = page.targetWords(Target.ayah(1, 2))
            val bands = page.wordBands(ayah)
            val bandsInView = page.wordBandsView(ayah)
            assertTrue(bands.isNotEmpty())
            assertEquals(bands.size, bandsInView.size)
            assertTrue(bandsInView.all { it.y0 >= 0f && it.y1 <= layout.contentH })
            bands.zip(bandsInView).forEach { (b, v) -> assertEquals((b.x1 - b.x0) * layout.scale, v.x1 - v.x0, 1e-2f) }

            assertFalse(page.isClosed)
        } finally {
            page.close()
        }

        assertTrue(page.isClosed)
        page.close()
        val closed = assertThrows(IllegalStateException::class.java) { page.targetWords(Target.page()) }
        assertEquals("QvpPage is closed", closed.message)
    }

    private fun page42(): ByteArray = InstrumentationRegistry.getInstrumentation()
        .context.assets.open("042.qvp").use { it.readBytes() }

    /** 1,100 highlights: more handles than the 1,024 the bridge once held. The bridge asks
     * again with room for the total, so no handle is cut off. */
    @Test
    fun arrayResultsGrowToTheTotal() {
        QvpPage(page42()).use { page ->
            val added = IntArray(1100) { page.highlight(Target.word(it % page.nWords)) }
            assertArrayEquals(added, page.highlightHandles())
            assertEquals(page.nWords, page.hitAreas().size)
        }
    }

    @Test
    fun aClosedPassageThrowsAndASecondCloseDoesNothing() {
        val passage = QvpPage(page42()).use { page -> QvpPassage.load(listOf(page), 2, 255) }
        assertTrue(passage.isOpen)
        passage.close()
        passage.close()
        val closed = assertThrows(IllegalStateException::class.java) { passage.layout(QvpPassageSpec(width = 360f)) }
        assertEquals("QvpPassage is closed", closed.message)
    }
}
