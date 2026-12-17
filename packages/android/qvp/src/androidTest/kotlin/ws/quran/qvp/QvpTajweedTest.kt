// The tajweed section of the ABI through the JNI bridge, on real data: the default scheme
// (dist/tajweed/dar-al-maarifa.qtd) and page 42 with its letter layer (dist/pages/042.qvl), copied
// into the test assets as dar-al-maarifa.qtd and 042.qvl. Skipped when they are not there, or when
// the layer is not the one of the asset page.
package ws.quran.qvp

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.json.JSONObject
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeNotNull
import org.junit.Assume.assumeTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class QvpTajweedTest {
    private val assets = InstrumentationRegistry.getInstrumentation().context.assets
    private fun bytes(name: String): ByteArray? = runCatching { assets.open(name).use { it.readBytes() } }.getOrNull()

    private fun scheme(): QvpTajweed {
        val b = bytes("dar-al-maarifa.qtd")
        assumeNotNull(b)
        return QvpTajweed(b!!)
    }

    /** Page 42 with its letter layer, or the test is skipped. */
    private fun pageWithLetters(): QvpPage {
        val page = bytes("042.qvp"); val layer = bytes("042.qvl")
        assumeNotNull(page, layer)
        val p = QvpPage(page!!)
        val attached = p.attachLetters(layer!!)
        if (!attached) p.close()
        assumeTrue("042.qvl is not the layer of this 042.qvp", attached)
        return p
    }

    @Test
    fun theSchemeReadsBack() {
        scheme().use { t ->
            val header = JSONObject(t.headerJson)
            assertEquals("dar-al-maarifa", header.getString("scheme"))
            val classes = header.getJSONArray("classes")
            assertEquals(classes.length(), t.classCount)
            assertTrue(t.classCount > 0)
            assertTrue(header.getJSONArray("legend").length() > 0)
            for (i in 0 until t.classCount) {
                assertEquals(QvpColor.parse(classes.getJSONObject(i).getString("color")), t.classColor(i))
            }
            assertEquals(0, t.classColor(t.classCount))
        }
    }

    @Test
    fun badBytesAreRefused() {
        assertThrows(IllegalArgumentException::class.java) { QvpTajweed(byteArrayOf(1, 2, 3)) }
        assertThrows(IllegalArgumentException::class.java) { QvpTajweed(ByteArray(0)) }
    }

    @Test
    fun theSchemeColoursThePageAndTheHandleTakesItBack() {
        val t = scheme()
        val p = pageWithLetters()
        try {
            p.tick(0.0)
            val before = p.colors().copyOf()
            val all = p.styleTajweed(t)
            assertNotEquals(0, all)
            p.tick(0.0)
            assertFalse(before.contentEquals(p.colors()))
            p.removeStyle(all)
            p.tick(0.0)
            assertArrayEquals(before, p.colors())

            // one class, in another colour: every path it colours takes that colour
            val blue = 0x7fd1ffff
            val one = p.styleTajweed(t, classIndex = 3, rgba = blue)
            assertNotEquals(0, one)
            p.tick(0.0)
            val now = p.colors()
            assertTrue(now.indices.any { now[it] == blue })
            assertTrue(now.indices.all { now[it] == before[it] || now[it] == blue })
            p.removeStyle(one)

            // a class the scheme lacks adds nothing
            assertEquals(0, p.styleTajweed(t, classIndex = t.classCount))
        } finally {
            p.close(); t.close()
        }
    }

    @Test
    fun theClassAtACharacter() {
        val t = scheme()
        val p = pageWithLetters()
        try {
            var found = 0
            for (w in 0 until p.nWords) for (at in 0 until 40) {
                val k = p.tajweedClassAt(t, w, at) ?: continue
                assertTrue(k in 0 until t.classCount)
                found++
            }
            assertTrue("no character of page 42 has a class", found > 0)
            assertNull(p.tajweedClassAt(t, p.nWords + 100, 0))
        } finally {
            p.close(); t.close()
        }
    }

    @Test
    fun aClosedSchemeThrows() {
        val t = scheme()
        t.close()
        assertTrue(t.isClosed)
        t.close()
        QvpPage(bytes("042.qvp") ?: return).use { p ->
            assertThrows(IllegalStateException::class.java) { p.styleTajweed(t) }
        }
    }
}
