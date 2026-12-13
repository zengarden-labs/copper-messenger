/*
 * copper: the phone's Copper look (discussion 2026-12-12-phone-shapes, the user's answers of
 * 2026-12-12): two styles, chosen in Settings → appearance → shape.
 *
 * - Slanted (the default): parallelograms leaning forward, 12° for buttons, avatars and
 *   chips, 6° for bubbles and cards; text stays upright (only the background leans).
 *   Buttons, avatars, chips and bubbles are torn, medium strength, each its own way: the
 *   tear comes from a seed (a message's or a contact's id), so it stays the same each time.
 *   A hard ink shadow under buttons, avatars and your bubbles.
 * - Round: circles and soft corners, no tear, no shadow.
 *
 * The tears are the mock-up's (the Copper Phone Shapes page): bites taken out of the
 * edges, and a little roughness all round, in dp.
 */
package cx.ring.copper

import android.content.Context
import android.graphics.Canvas
import android.graphics.ColorFilter
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.Path
import android.graphics.PixelFormat
import android.graphics.RectF
import android.graphics.drawable.Drawable
import android.os.SystemClock
import android.util.TypedValue
import android.view.View
import cx.ring.R
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.floor
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt
import kotlin.math.sin
import kotlin.math.tan

object CopperShape {
    private const val PREFS = "copper_theme"
    private const val SHAPE = "shape"
    /** The tear's strength: the mock-up's "medium" (user, 2026-12-12: no option to change it). */
    const val TEAR = 0.6f

    enum class Kind(val slant: Float, val torn: Boolean) {
        BUTTON(12f, true),
        AVATAR(12f, true),
        CHIP(12f, true),
        BADGE(12f, true),
        BUBBLE(6f, true),
        CARD(6f, false),
    }

    @Volatile private var cached: Boolean? = null

    /** Slanted (default) or round. */
    @JvmStatic
    fun slanted(c: Context): Boolean = cached ?: (c.getSharedPreferences(PREFS, Context.MODE_PRIVATE).getString(SHAPE, "slant") != "round").also { cached = it }

    fun setSlanted(c: Context, on: Boolean) {
        c.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().putString(SHAPE, if (on) "slant" else "round").apply()
        cached = on
    }

    fun attr(c: Context, id: Int): Int = TypedValue().also { c.theme.resolveAttribute(id, it, true) }.data

    // ---- The mock-up's random numbers (mulberry32) and tears ----------------------------

    private class Rnd(var s: Int) {
        fun next(): Float {
            s += 0x6D2B79F5
            var t = (s xor (s ushr 15)) * (1 or s)
            t = (t + ((t xor (t ushr 7)) * (61 or t))) xor t
            return ((t xor (t ushr 14)).toLong() and 0xFFFFFFFFL).toFloat() / 4294967296f
        }
    }

    @JvmStatic
    fun seedOf(key: String?): Int = (key ?: "").hashCode()

    /** The outline of a w×h box (dp) torn with strength q: points along the edges, some
     *  pulled in (bites), clockwise from the top left. */
    private fun rectTear(w: Float, h: Float, q: Float, r: Rnd): List<FloatArray> {
        val len = floatArrayOf(w, h, w, h)
        val starts = floatArrayOf(0f, w, w + h, 2 * w + h)
        val perimeter = 2 * (w + h)
        val ev = mutableListOf<FloatArray>()
        for (s in starts) ev += floatArrayOf(s, 0f)
        val k = max(1, ((1 + floor(r.next() * 3) + if (w * h > 2500) 1 else 0) * if (q < 1) 0.6f else 1f).roundToInt())
        val m = min(w, h)
        repeat(k) {
            val e = floor(r.next() * 4).toInt().coerceIn(0, 3)
            val l = len[e]
            val bw = min(l * 0.5f, (5 + r.next() * max(6f, l * 0.22f)) * (0.5f + q * 0.5f))
            val st = bw * 0.3f + r.next() * (l - bw * 1.6f)
            val s0 = starts[e] + max(0.5f, st)
            val d = min(m * 0.3f, (2 + r.next() * m * 0.22f) * q)
            ev += floatArrayOf(s0, 0f)
            ev += floatArrayOf(s0 + bw * 0.3f, d * (0.5f + r.next() * 0.4f))
            ev += floatArrayOf(s0 + bw * 0.55f, d)
            ev += floatArrayOf(s0 + bw * 0.8f, d * (0.3f + r.next() * 0.5f))
            ev += floatArrayOf(s0 + bw, 0f)
        }
        repeat(10) { ev += floatArrayOf(r.next() * perimeter, r.next() * 1.4f * q) }
        ev.sortBy { it[0] }
        return ev.map { (s0, d) ->
            var s = min(s0, perimeter - 0.01f)
            var e = 0
            while (e < 3 && s > len[e]) { s -= len[e]; e++ }
            when (e) {
                0 -> floatArrayOf(s, d)
                1 -> floatArrayOf(w - d, s)
                2 -> floatArrayOf(w - s, h - d)
                else -> floatArrayOf(d, h - s)
            }
        }
    }

    /** A torn circle in a unit box (0..1). */
    private fun circleTear(q: Float, r: Rnd): List<FloatArray> {
        val n = 48
        val k = max(1, ((1 + floor(r.next() * 3)) * if (q < 1) 0.6f else 1f).roundToInt())
        val bites = List(k) { floatArrayOf(r.next() * 2 * PI.toFloat(), (0.18f + r.next() * 0.35f) * (0.6f + q * 0.4f), (0.05f + r.next() * 0.12f) * q) }
        return List(n) { i ->
            val a = i.toFloat() / n * 2 * PI.toFloat()
            var rad = 0.5f - r.next() * 0.012f * q
            for ((c, wd, d) in bites) {
                val x = abs(((a - c + PI.toFloat() * 3) % (PI.toFloat() * 2)) - PI.toFloat())
                if (x < wd) rad -= d * (1 - x / wd) * (0.6f + r.next() * 0.5f)
            }
            floatArrayOf(0.5f + cos(a) * rad, 0.5f + sin(a) * rad)
        }
    }

    /**
     * The shape of [kind] in a box of [w]×[h] px at [left],[top]. Slanted: a parallelogram
     * leaning forward, torn by [seed]; round: a circle for square boxes, else a rounded
     * rectangle ([radius] px, or half the height).
     */
    @JvmStatic
    fun path(c: Context, kind: Kind, left0: Float, top0: Float, w0: Float, h0: Float, seed: Int, radius: Float = -1f, torn: Boolean = kind.torn): Path {
        var left = left0; var top = top0; var w = w0; var h = h0
        val p = Path()
        if (w <= 0 || h <= 0) return p
        val density = c.resources.displayMetrics.density
        if (!slanted(c)) {
            if (kind == Kind.AVATAR) {
                // A circle on the shorter side, centred (the box is wider for the slanted look).
                val s = min(w, h)
                p.addOval(RectF(left + (w - s) / 2, top + (h - s) / 2, left + (w + s) / 2, top + (h + s) / 2), Path.Direction.CW)
                return p
            }
            val square = abs(w - h) < 2 * density
            if (square && (kind == Kind.AVATAR || kind == Kind.BUTTON || kind == Kind.BADGE)) {
                p.addOval(RectF(left, top, left + w, top + h), Path.Direction.CW)
            } else {
                val rr = if (radius >= 0) radius else when (kind) {
                    Kind.BUBBLE, Kind.CARD -> 16 * density
                    else -> h / 2
                }
                p.addRoundRect(RectF(left, top, left + w, top + h), rr, rr, Path.Direction.CW)
            }
            return p
        }
        val lean = tan(Math.toRadians(kind.slant.toDouble())).toFloat()
        if (kind == Kind.AVATAR) {
            // As high as it is wide: a square side s leaning by s·tan(12°), centred in the box.
            val s = min(h, w / (1 + lean))
            left += (w - s * (1 + lean)) / 2
            top += (h - s) / 2
            w = s * (1 + lean)
            h = s
        }
        // Tall bubbles and cards lean no more than 10 dp, so their text stays inside.
        val dx = if (kind == Kind.AVATAR) h * lean else min(min(w * 0.3f, 10 * density), h * lean)
        // The tear in dp, then onto the parallelogram: top edge shifted right by dx.
        val wd = w / density
        val hd = h / density
        val pts: List<FloatArray> = if (torn) {
            rectTear(wd, hd, TEAR, Rnd(seed)).map { floatArrayOf(it[0] * density, it[1] * density) }
        } else listOf(floatArrayOf(0f, 0f), floatArrayOf(w, 0f), floatArrayOf(w, h), floatArrayOf(0f, h))
        pts.forEachIndexed { i, (x, y) ->
            val px = left + x * (w - dx) / w + (h - y) / h * dx
            val py = top + y
            if (i == 0) p.moveTo(px, py) else p.lineTo(px, py)
        }
        p.close()
        return p
    }

    /** A round torn outline (round style with tears is not used; kept for badges). */
    @JvmStatic
    fun circle(left: Float, top: Float, size: Float, seed: Int, torn: Boolean): Path {
        val p = Path()
        if (!torn) { p.addOval(RectF(left, top, left + size, top + size), Path.Direction.CW); return p }
        circleTear(TEAR, Rnd(seed)).forEachIndexed { i, (x, y) ->
            if (i == 0) p.moveTo(left + x * size, top + y * size) else p.lineTo(left + x * size, top + y * size)
        }
        p.close()
        return p
    }

    // ---- Message bubbles ------------------------------------------------------------------

    /**
     * A message bubble in the shape of the app (after Jami chose its background): yours in
     * the buttons' fill with the ink shadow, theirs in their colour, each torn by its
     * message's id. Emoji (no bubble) and replies (Jami's layered bubble) keep theirs.
     */
    @JvmStatic
    fun bubble(v: View, i: net.jami.model.interaction.Interaction, replying: Boolean, deleted: Boolean) {
        if (v.background == null || replying || deleted) return
        val c = v.context
        val fill = attr(c, if (i.isIncoming) R.attr.jc_conversation_secondary_background else R.attr.jc_conversation_primary_background)
        v.background = CopperShapeDrawable(c, Kind.BUBBLE, fill, seedOf(i.messageId ?: i.id.toString()), ink = !i.isIncoming && slanted(c))
    }

    // ---- Avatars: the shape, and a 1 px rim in the edge's colours -----------------------

    /** What an avatar shows: its seed and its rim (0: none); [blink] while calling you. */
    class AvatarLook(val seed: Int, val rim: Int, val blink: Boolean = false)

    @JvmStatic
    fun setAvatarLook(v: View, look: AvatarLook?) {
        v.setTag(R.id.copper_avatar_look, look)
        v.invalidate()
    }

    private val avatarPaint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val inkPaint = Paint(Paint.ANTI_ALIAS_FLAG)

    /** An ImageView's avatar (the conversation's header) in the app's shape, with the rim. */
    @JvmStatic
    fun header(v: android.widget.ImageView, d: Drawable, key: String?) {
        v.scaleType = android.widget.ImageView.ScaleType.FIT_XY
        v.setImageDrawable(CopperShapeDrawable(v.context, Kind.AVATAR, 0, seedOf(key),
            rim = attr(v.context, R.attr.jc_copper_rim), ink = true, inner = d))
    }

    /**
     * Draws [d] (an avatar) in the shape of the app, on [v]'s canvas: true when drawn (the
     * caller draws nothing more). Every avatar gets the shape; the rim only where a list
     * row sets it ([setAvatarLook]).
     */
    @JvmStatic
    fun drawAvatar(v: View, canvas: Canvas, d: Drawable?): Boolean {
        d ?: return false
        val b = d.bounds
        if (b.width() <= 0 || b.height() <= 0) return false
        val c = v.context
        val look = v.getTag(R.id.copper_avatar_look) as? AvatarLook
        val seed = look?.seed ?: (v.id * 31 + b.width())
        val density = c.resources.displayMetrics.density
        val slant = slanted(c)
        // Room for the ink shadow under a slanted avatar.
        val ink = if (slant) 2 * density else 0f
        val w = b.width() - ink
        val h = b.height() - ink
        val outer = path(c, Kind.AVATAR, b.left.toFloat(), b.top.toFloat(), w, h, seed)
        if (slant) {
            inkPaint.color = attr(c, R.attr.jc_copper_ink)
            canvas.save()
            canvas.translate(ink, ink)
            canvas.drawPath(outer, inkPaint)
            canvas.restore()
        }
        var rim = look?.rim ?: 0
        if (look?.blink == true) {
            // Red, blinking: on for half of every second.
            if ((SystemClock.uptimeMillis() / 500) % 2 == 1L) rim = 0
            v.postInvalidateDelayed(250)
        }
        val inner: Path
        if (rim != 0) {
            avatarPaint.color = rim
            canvas.drawPath(outer, avatarPaint)
            val px = max(1f, density * 0.75f)
            inner = Path(outer).apply {
                transform(Matrix().apply {
                    setScale((w - 2 * px) / w, (h - 2 * px) / h, b.left + w / 2, b.top + h / 2)
                })
            }
        } else inner = outer
        canvas.save()
        canvas.clipPath(inner)
        d.draw(canvas)
        canvas.restore()
        return true
    }
}

/**
 * A background in the shape of the app: [fill] (and the [rim], a thin line in another
 * colour) in the slanted or round shape, torn by [seed]; [ink] adds the hard shadow (slanted
 * only); [inner] is drawn clipped to the shape (an avatar).
 */
class CopperShapeDrawable(
    private val context: Context,
    private val kind: CopperShape.Kind,
    var fill: Int,
    var seed: Int,
    var rim: Int = 0,
    private val ink: Boolean = false,
    private val inner: Drawable? = null,
    private val radius: Float = -1f,
) : Drawable() {
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val rimPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE }
    private var cache: Path? = null
    private var cacheKey = 0L

    private fun shape(): Path {
        val b = bounds
        val density = context.resources.displayMetrics.density
        val off = if (ink && CopperShape.slanted(context)) 3 * density else 0f
        val key = (b.width().toLong() shl 32) or (b.height().toLong() shl 8) or (seed.toLong() and 0xFF)
        cache?.let { if (key == cacheKey) return it }
        val p = CopperShape.path(context, kind, b.left.toFloat(), b.top.toFloat(), b.width() - off, b.height() - off, seed, radius)
        cache = p
        cacheKey = key
        return p
    }

    override fun draw(canvas: Canvas) {
        if (bounds.isEmpty) return
        val p = shape()
        val density = context.resources.displayMetrics.density
        if (ink && CopperShape.slanted(context)) {
            paint.color = CopperShape.attr(context, R.attr.jc_copper_ink)
            canvas.save()
            canvas.translate(3 * density, 3 * density)
            canvas.drawPath(p, paint)
            canvas.restore()
        }
        paint.color = fill
        paint.alpha = paint.alpha * alphaValue / 255
        canvas.drawPath(p, paint)
        inner?.let {
            canvas.save()
            canvas.clipPath(p)
            it.bounds = bounds
            it.draw(canvas)
            canvas.restore()
        }
        if (rim != 0) {
            rimPaint.color = rim
            rimPaint.strokeWidth = 1.5f * density
            canvas.drawPath(p, rimPaint)
        }
    }

    override fun onBoundsChange(bounds: android.graphics.Rect) {
        cache = null
    }

    private var alphaValue = 255
    override fun setAlpha(alpha: Int) { alphaValue = alpha; invalidateSelf() }
    override fun setColorFilter(colorFilter: ColorFilter?) { paint.colorFilter = colorFilter }
    @Deprecated("Deprecated in Java")
    override fun getOpacity(): Int = PixelFormat.TRANSLUCENT

    /** Tints from Jami (a bubble's colour) change the fill. */
    override fun setTintList(tint: android.content.res.ColorStateList?) {
        tint?.let { fill = it.defaultColor; invalidateSelf() }
    }

    override fun setTint(tintColor: Int) { fill = tintColor; invalidateSelf() }
}
