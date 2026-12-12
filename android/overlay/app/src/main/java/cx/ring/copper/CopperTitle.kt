/*
 * copper: a screen's title in the Copper look (discussion 2026-12-12-phone-shapes,
 * question 4): bold white capitals; slanted, torn across with an ink shadow and speed lines
 * behind on the right; round, plain bold capitals.
 */
package cx.ring.copper

import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path
import android.graphics.PorterDuff
import android.graphics.PorterDuffXfermode
import android.graphics.Typeface
import android.util.AttributeSet
import android.view.View
import androidx.core.content.res.ResourcesCompat
import cx.ring.R

class CopperTitle @JvmOverloads constructor(c: Context, attrs: AttributeSet? = null) : View(c, attrs) {
    private val density = resources.displayMetrics.density
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val clear = Paint(Paint.ANTI_ALIAS_FLAG).apply { xfermode = PorterDuffXfermode(PorterDuff.Mode.CLEAR) }
    private val lines = Paint(Paint.ANTI_ALIAS_FLAG).apply { strokeWidth = 2 * density }

    var text: String = ""
        set(v) { field = v.uppercase(); requestLayout(); invalidate() }

    init {
        attrs?.let { a -> a.getAttributeValue("http://schemas.android.com/apk/res/android", "text")?.let { text = it } }
        paint.textSize = 26 * density
        paint.letterSpacing = 0.03f
    }

    private fun typeface(): Typeface? = ResourcesCompat.getFont(context, if (CopperShape.slanted(context)) R.font.google_sans_bold_slant else R.font.google_sans_bold)

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val h = (paint.textSize * 1.25f + 14 * density).toInt() + paddingTop + paddingBottom
        setMeasuredDimension(MeasureSpec.getSize(widthMeasureSpec), resolveSize(h, heightMeasureSpec))
    }

    override fun onDraw(canvas: Canvas) {
        val slant = CopperShape.slanted(context)
        paint.typeface = typeface()
        val x = paddingLeft + 18 * density
        val base = paddingTop + 8 * density + paint.textSize
        if (slant) {
            // Speed lines behind, on the right: thin strokes in the highlight's glow.
            lines.color = (CopperShape.attr(context, R.attr.jc_copper_wire) and 0x00FFFFFF) or 0x2E000000
            val w = width.toFloat()
            val top = paddingTop + 4 * density
            val bottom = height - paddingBottom - 4 * density
            var lx = w * 0.62f
            var i = 0
            while (lx < w) {
                lines.strokeWidth = (if (i % 2 == 0) 2f else 1f) * density
                canvas.drawLine(lx + (bottom - top) * 0.18f, top, lx, bottom, lines)
                lx += (if (i % 2 == 0) 12f else 10f) * density
                i++
            }
        }
        val layer = canvas.saveLayer(0f, 0f, width.toFloat(), height.toFloat(), null)
        if (slant) {
            paint.color = CopperShape.attr(context, R.attr.jc_copper_ink)
            canvas.drawText(text, x + 2 * density, base + 2 * density, paint)
        }
        paint.color = CopperShape.attr(context, R.attr.jc_copper_bright)
        canvas.drawText(text, x, base, paint)
        if (slant) {
            // Torn across: a jagged gap a little above the middle of the letters.
            val tw = paint.measureText(text) + 4 * density
            val mid = base - paint.textSize * 0.42f
            val p = Path()
            var px = x - 2 * density
            p.moveTo(px, mid)
            var up = true
            var seed = text.hashCode()
            fun rnd(): Float { seed = seed * 1103515245 + 12345; return ((seed ushr 16) and 0x7FFF) / 32767f }
            while (px < x + tw) {
                px += (4 + rnd() * 7) * density
                p.lineTo(px, mid + (if (up) -1 else 1) * (0.6f + rnd() * 1.6f) * density)
                up = !up
            }
            px = x + tw
            while (px > x - 2 * density) {
                px -= (4 + rnd() * 7) * density
                p.lineTo(px, mid + (1.3f + rnd() * 1.4f) * density)
            }
            p.close()
            canvas.drawPath(p, clear)
        }
        canvas.restoreToCount(layer)
    }
}
