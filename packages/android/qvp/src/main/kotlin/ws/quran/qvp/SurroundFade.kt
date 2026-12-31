package ws.quran.qvp

/**
 * The fade of what stands around the text of a dressed page, its border and its labels, when the
 * reader enlarges the page past the printed size or comes back to it. The surround goes, or comes
 * back, while the text grows from the size it had to its new one. It is interruptible: a turn back
 * starts from where the fade has got to. A view asks it once a frame.
 */
internal class SurroundFade {
    /** One frame: the surround's [alpha], the size of the text against its new size ([grown]), and
     * the alpha of its ink. [comes] is true when the surround comes back, and [surroundScale] is the
     * size it is drawn at against the size it was painted at. [began] is true on the first frame,
     * when the view paints the surround: the new one when it comes, the last one when it goes. */
    data class Frame(val alpha: Float, val grown: Float, val ink: Float, val surroundScale: Float, val comes: Boolean, val began: Boolean)

    private var seen = false
    private var page: Any? = null
    private var width = 0
    private var height = 0
    private var shown = false
    private var reflowed = false
    private var unit = 1f
    private var running = false
    private var start = 0.0
    private var from = 0f
    private var to = 0f
    private var grow = 1f

    /**
     * What this frame draws, or null when nothing fades. [shown]: the page has a surround in the
     * layout in hand. [reflowed]: its text is enlarged. [unit]: the px of one page unit on the
     * screen. [still]: the reader asked for reduced motion.
     */
    fun frame(page: Any, width: Int, height: Int, shown: Boolean, reflowed: Boolean, unit: Float, nowMs: Double, still: Boolean): Frame? {
        var began = false
        if (still || !seen || this.page !== page || this.width != width || this.height != height) running = false
        else if (this.shown != shown && this.reflowed != reflowed) {
            val at = if (running) at(nowMs, false) else null
            from = at?.alpha ?: if (this.shown) 1f else 0f
            to = if (shown) 1f else 0f
            grow = this.unit * (at?.grown ?: 1f) / unit
            start = nowMs; running = true; began = true
        }
        seen = true
        this.page = page; this.width = width; this.height = height; this.shown = shown; this.reflowed = reflowed; this.unit = unit
        if (running && nowMs - start >= QvpDefaults.SURROUND_FADE_MS) running = false
        return if (running) at(nowMs, began) else null
    }

    private fun at(nowMs: Double, began: Boolean): Frame {
        val t = ((nowMs - start) / QvpDefaults.SURROUND_FADE_MS).toFloat().coerceIn(0f, 1f)
        val p = 1f - (1f - t) * (1f - t)
        val grown = grow + (1f - grow) * p
        val comes = to > 0.5f
        return Frame(from + (to - from) * p, grown, QvpDefaults.SURROUND_FADE_INK + (1f - QvpDefaults.SURROUND_FADE_INK) * p,
                     if (comes) grown else grown / grow, comes, began)
    }
}
