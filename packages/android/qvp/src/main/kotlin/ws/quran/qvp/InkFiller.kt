package ws.quran.qvp

import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path

/**
 * Fills the paths of a draw list, each in its colour. The pieces of one cut outline that have one
 * colour go into one fill: filled one by one, two pieces would leave a faint light line along the
 * cut between them. Call [add] for the entries to draw, in the list's order, and [flush] before
 * the canvas matrix changes and at the end.
 */
internal class InkFiller(private val canvas: Canvas, private val paint: Paint) {
    // one entry per colour of the outline at hand; `owned` marks a path this object made
    private val colors = ArrayList<Int>()
    private val paths = ArrayList<Path>()
    private val owned = ArrayList<Boolean>()
    private var last = -1

    /** Path [i] of [page], to be filled with the ARGB colour [argb]. */
    fun add(page: QvpPage, i: Int, argb: Int) {
        if (!joins(page, i)) flush()
        last = i
        val at = colors.indexOf(argb)
        if (at < 0) {
            colors.add(argb)
            paths.add(page.path(i))
            owned.add(false)
            return
        }
        if (!owned[at]) {
            paths[at] = Path(paths[at])
            owned[at] = true
        }
        paths[at].addPath(page.path(i))
    }

    /** Whether path [i] is a later piece of the outline the last path was cut from. */
    private fun joins(page: QvpPage, i: Int) = last >= 0 && i > last && (last + 1..i).all { page.pathContinues(it) }

    fun flush() {
        for (k in colors.indices) {
            paint.color = colors[k]
            canvas.drawPath(paths[k], paint)
        }
        colors.clear()
        paths.clear()
        owned.clear()
    }
}
