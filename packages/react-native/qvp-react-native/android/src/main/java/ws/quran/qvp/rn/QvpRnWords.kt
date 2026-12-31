package ws.quran.qvp.rn

import ws.quran.qvp.QvpPage

/**
 * The bridge record of each word of one page, built the first time the word is asked for and
 * kept. A record holds the word's texts and signs, its label and the names of its paths, none of
 * which changes while the page is loaded. The module's query thread and the UI thread can both call it.
 */
class QvpRnWords(val page: QvpPage) {
    private val records = arrayOfNulls<Map<String, Any?>>(page.nWords)

    /** The record of word [index], or null when the page has no such word. */
    @Synchronized
    fun word(index: Int): Map<String, Any?>? {
        val w = page.words.getOrNull(index) ?: return null
        return records[index] ?: Marshal.word(page, w).also { records[index] = it }
    }

    /** Every word's record, in page order. */
    fun all(): List<Map<String, Any?>> = List(page.nWords) { word(it)!! }
}
