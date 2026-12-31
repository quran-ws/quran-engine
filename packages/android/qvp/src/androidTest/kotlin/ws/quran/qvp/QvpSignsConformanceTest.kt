// Replays conformance/scenarios/signs.json: the text of a word, the signs written beside it and
// the text of a target, through the Kotlin wrapper.

package ws.quran.qvp

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class QvpSignsConformanceTest {
    private val assets = InstrumentationRegistry.getInstrumentation().context.assets
    private fun read(name: String) = assets.open(name).use { it.readBytes() }.toString(Charsets.UTF_8)
    private fun hex(name: String) = read(name).filterNot { it.isWhitespace() }.chunked(2).map { it.toInt(16).toByte() }.toByteArray()
    private fun JSONArray.objects() = List(length()) { getJSONObject(it) }
    private fun JSONArray.ints() = List(length()) { getInt(it) }

    @Test
    fun wordsSignsAndTextAsTheEngineSays() {
        val json = JSONObject(read("signs.json"))
        val fixture = json.getJSONObject("fixture")
        QvpPage(hex(fixture.getString("page"))).use { p ->
            assertEquals(true, p.attachLetters(hex(fixture.getString("letters"))))
            val words = json.getJSONArray("words").objects()
            for ((i, w) in words.withIndex()) {
                assertEquals("wordText($i)", w.getString("text"), p.wordText(i))
                assertEquals("wordTextStandard($i)", w.getString("textStandard"), p.wordTextStandard(i))
                val signs = w.getJSONArray("signs").objects().map {
                    QvpSign(
                        QvpSignKind.valueOf(it.getString("kind").replace("sajdahLine", "sajdah_line").uppercase()),
                        QvpSignSide.valueOf(it.getString("side").uppercase()),
                        it.getInt("sign").toChar().toString(),
                    )
                }
                assertEquals("wordSigns($i)", signs, p.wordSigns(i))
            }
            assertEquals("", p.wordText(words.size))
            assertEquals("", p.wordTextStandard(words.size))
            assertEquals(emptyList<QvpSign>(), p.wordSigns(words.size))
            val paths = json.getJSONArray("pathSigns")
            for (path in 0 until paths.length()) {
                val want = paths.optJSONArray(path)?.ints()?.let { QvpPathSign(it[0], it[1]) }
                assertEquals("pathSign($path)", want, p.pathSign(path))
            }
            val all = Target.words(List(words.size) { it })
            for (t in json.getJSONArray("texts").objects()) {
                val standard = t.getBoolean("standard")
                val signs = t.getBoolean("signs")
                val value = t.getString("value").replace("|", "\n")
                assertEquals("text $standard $signs", value, p.text(all, standard, signs))
                p.select(0, words.size - 1)
                assertEquals("selectionText $standard $signs", value, p.selectionText(standard, signs))
                assertEquals("$value (${p.citation(p.selection())})", p.selectionText(standard, signs, citation = true))
            }
            val hit = json.getJSONObject("hit")
            val x = hit.getDouble("x").toFloat()
            val y = hit.getDouble("y").toFloat()
            val h = p.hitTest(x, y)!!
            assertEquals(listOf("word", "path", "sign").map { hit.getInt(it) }, listOf(h.word, h.path, h.sign))
            val l = p.hitTestLetter(x, y)!!
            assertEquals(listOf("letterWord", "letter", "letterAt", "letterSign").map { hit.getInt(it) }, listOf(l.word, l.letter, l.at, l.sign))
            val red = json.getLong("red").toInt()
            for (s in json.getJSONArray("selectors").objects()) {
                val handle = p.style(Selector.wordSign(s.getInt("word"), s.getInt("index")), red, 0, 0)
                p.tick(0.0)
                val colors = p.colors()
                assertEquals("wordSign", s.getJSONArray("red").ints(), colors.indices.filter { colors[it] == red })
                p.removeStyle(handle)
                p.tick(0.0)
            }
        }
    }
}
