package ws.quran.qvp

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SurroundFadeTest {
    private val page = Any()
    private fun SurroundFade.at(ms: Double, shown: Boolean, reflowed: Boolean, unit: Float, still: Boolean = false, of: Any = page) =
        frame(of, 100, 200, shown, reflowed, unit, ms, still)

    @Test fun theSurroundFadesOutAsTheTextGrows() {
        val fade = SurroundFade()
        assertNull("a first frame", fade.at(0.0, shown = true, reflowed = false, unit = 1f))
        val start = fade.at(10.0, shown = false, reflowed = true, unit = 2f)!!
        assertTrue(start.began); assertFalse(start.comes)
        assertEquals(1f, start.alpha, 1e-6f)
        assertEquals("the text starts at its old size", 0.5f, start.grown, 1e-6f)
        assertEquals(QvpDefaults.SURROUND_FADE_INK, start.ink, 1e-6f)
        assertEquals("the surround starts where it was", 1f, start.surroundScale, 1e-6f)
        val half = fade.at(120.0, false, true, 2f)!!
        assertTrue(half.alpha < 1f && half.alpha > 0f && half.grown > 0.5f && half.grown < 1f)
        assertNull("it ends", fade.at(10.0 + QvpDefaults.SURROUND_FADE_MS, false, true, 2f))
    }

    @Test fun aTurnBackStartsFromWhereTheFadeIs() {
        val fade = SurroundFade()
        fade.at(0.0, true, false, 1f)
        fade.at(10.0, false, true, 2f)
        val before = fade.at(60.0, false, true, 2f)!!
        val turned = fade.at(60.0, true, false, 1f)!!
        assertTrue(turned.began && turned.comes)
        assertEquals(before.alpha, turned.alpha, 1e-6f)
        assertEquals("the text keeps the size it has on the screen", before.grown * 2f, turned.grown, 1e-5f)
    }

    @Test fun nothingFadesForReducedMotionANewPageOrAKeptSurround() {
        val fade = SurroundFade()
        fade.at(0.0, true, false, 1f)
        assertNull(fade.at(1.0, false, true, 2f, still = true))
        fade.at(2.0, true, false, 1f)
        assertNull(fade.at(3.0, false, true, 2f, of = Any()))
        fade.at(4.0, true, false, 1f)
        assertNull("kept", fade.at(5.0, true, true, 2f))
    }
}
