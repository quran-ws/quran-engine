package ws.quran.qvp.rn

import org.junit.Assert.assertEquals
import org.junit.Test
import ws.quran.qvp.BandHeight
import ws.quran.qvp.Division
import ws.quran.qvp.HighlightMode
import ws.quran.qvp.MaskMode
import ws.quran.qvp.QvpSign
import ws.quran.qvp.QvpSignKind
import ws.quran.qvp.QvpSignSide
import ws.quran.qvp.SearchMode

/**
 * The names the bridge reads and sends for the library's enums. JavaScript sends the camelCase
 * names of the TypeScript types (`'sajdahLine'`), and older callers send the snake or upper
 * spellings. All three name the same constant, and a sign's kind goes back in camelCase.
 */
class MarshalNamesTest {
    @Test
    fun aSignGoesToJavaScriptInTheTypeScriptNames() {
        assertEquals(listOf("division", "waqf", "sajdah", "sajdahLine"), QvpSignKind.entries.map { Marshal.jsName(it) })
        assertEquals(mapOf("kind" to "sajdahLine", "side" to "after", "sign" to "\u06e4"),
                     Marshal.sign(QvpSign(QvpSignKind.SAJDAH_LINE, QvpSignSide.AFTER, "\u06e4")))
    }

    @Test
    fun theOtherEnumsTakeTheTypeScriptNames() {
        assertEquals(Division.RUBU_AL_HIZB, Marshal.division("rubuAlHizb"))
        assertEquals(Division.HIZB, Marshal.division("hizb"))
        assertEquals(SearchMode.PREFIX, Marshal.searchMode("prefix"))
        assertEquals(MaskMode.BLUR, Marshal.maskMode("blur"))
        val style = Marshal.highlightStyle(hashMapOf("mode" to "both", "height" to "lineSpacing"))
        assertEquals(HighlightMode.BOTH, style.mode)
        assertEquals(BandHeight.LINE_SPACING, style.height)
        assertEquals(BandHeight.INK, Marshal.highlightStyle(hashMapOf("height" to "ink")).height)
    }
}
