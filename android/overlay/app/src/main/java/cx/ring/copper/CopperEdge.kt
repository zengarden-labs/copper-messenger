/*
 * copper: the copper wire around the screen (discussion 2026-12-12-phone-shapes, question 2):
 * a 2 px wire along the display's rounded edge, copper soft with bright reflections at rest
 * (the user's colour: copper.soft). It is the feedback for what you cannot see:
 *
 * - a message arrives (its notification shows): verdigris sweeps round twice;
 * - you send a message: copper runs round once, fast;
 * - a call runs: blue circles while it lasts;
 * - you record a voice message: it pulses red, slowly (user, 2026-12-12).
 *
 * CopperPalette.install adds one to every activity (over its content, not touchable).
 */
package cx.ring.copper

import android.animation.ValueAnimator
import android.app.Activity
import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.SweepGradient
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.view.RoundedCorner
import android.view.View
import android.view.ViewGroup
import android.view.WindowInsets
import android.view.animation.LinearInterpolator
import android.widget.FrameLayout
import cx.ring.R
import java.lang.ref.WeakReference

object CopperEdge {
    enum class Mode { REST, MSG, SENT, CALL, REC }

    private val edges = mutableListOf<WeakReference<EdgeView>>()
    private val main = Handler(Looper.getMainLooper())
    @Volatile private var calling = false
    @Volatile private var recording = false

    /** Adds the wire to [a]'s content (once). */
    fun attach(a: Activity) {
        // The whole window (the decor), so the wire runs along the screen's own edge.
        val content = a.window?.decorView as? ViewGroup ?: return
        if (content.findViewById<View>(R.id.copper_edge) != null) return
        val v = EdgeView(a).apply { id = R.id.copper_edge }
        content.addView(v, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        edges += WeakReference(v)
        v.settle()
    }

    private fun each(f: (EdgeView) -> Unit) = main.post {
        edges.removeAll { it.get() == null }
        edges.forEach { it.get()?.let(f) }
    }

    /** A message arrived somewhere you are not looking. */
    @JvmStatic
    fun messageArrived() = each { it.flash(Mode.MSG) }

    /** You sent a message. */
    @JvmStatic
    fun sent() = each { it.flash(Mode.SENT) }

    /** A call is running (or not any more). */
    @JvmStatic
    fun call(on: Boolean) {
        calling = on
        each { it.settle() }
    }

    /** A voice message is being recorded (or not any more). */
    @JvmStatic
    fun recording(on: Boolean) {
        recording = on
        each { it.settle() }
    }

    class EdgeView(c: Context) : View(c) {
        private val density = resources.displayMetrics.density
        private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE; strokeWidth = 2 * density }
        private val rect = RectF()
        private val matrix = Matrix()
        private var radius = 0f
        private var angle = 0f
        private var mode = Mode.REST
        private var anim: ValueAnimator? = null
        private var pulse = 1f

        init {
            isClickable = false
            isFocusable = false
            importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO
            elevation = 100 * density
        }

        override fun onApplyWindowInsets(insets: WindowInsets): WindowInsets {
            if (Build.VERSION.SDK_INT >= 31) {
                val r = insets.getRoundedCorner(RoundedCorner.POSITION_TOP_LEFT)?.radius ?: 0
                radius = r.toFloat()
            }
            return super.onApplyWindowInsets(insets)
        }

        private fun mix(a: Int, b: Int, t: Float): Int = Color.rgb(
            (Color.red(a) + (Color.red(b) - Color.red(a)) * t).toInt(),
            (Color.green(a) + (Color.green(b) - Color.green(a)) * t).toInt(),
            (Color.blue(a) + (Color.blue(b) - Color.blue(a)) * t).toInt())

        /** The wire's gradient round the screen: dark, colour, bright reflections. */
        private fun shader(base: Int, w: Float, h: Float): SweepGradient {
            val dark = mix(base, Color.BLACK, 0.5f)
            val light = mix(base, Color.WHITE, 0.8f)
            val colors = intArrayOf(dark, base, light, base, dark, base, light, base, dark, base, light, base, dark)
            val pos = floatArrayOf(0f, .08f, .10f, .13f, .30f, .46f, .49f, .53f, .70f, .86f, .88f, .91f, 1f)
            return SweepGradient(w / 2, h / 2, colors, pos)
        }

        private fun color(m: Mode): Int = when (m) {
            Mode.MSG -> CopperShape.attr(context, R.attr.jc_copper_verdigris)
            Mode.CALL -> CopperShape.attr(context, R.attr.jc_copper_cupric)
            Mode.REC -> CopperShape.attr(context, R.attr.jc_copper_red)
            else -> CopperShape.attr(context, R.attr.jc_copper_wire)
        }

        /** Back to what lasts: recording, a call, or rest. */
        fun settle() {
            val m = when { recording -> Mode.REC; calling -> Mode.CALL; else -> Mode.REST }
            if (m == mode && anim != null) return
            if (mode == Mode.MSG || mode == Mode.SENT) {
                if (anim?.isRunning == true) return // the flash ends first
            }
            start(m)
        }

        fun flash(m: Mode) {
            if (recording) return
            start(m)
        }

        private fun start(m: Mode) {
            anim?.cancel()
            anim = null
            mode = m
            pulse = 1f
            paint.strokeWidth = 2 * density
            val a = when (m) {
                Mode.REST -> null
                Mode.MSG -> ValueAnimator.ofFloat(0f, 720f).setDuration(2600)
                Mode.SENT -> ValueAnimator.ofFloat(0f, 360f).setDuration(700)
                Mode.CALL -> ValueAnimator.ofFloat(0f, 360f).setDuration(3200).apply { repeatCount = ValueAnimator.INFINITE }
                Mode.REC -> ValueAnimator.ofFloat(0f, 1f).setDuration(1600).apply {
                    repeatCount = ValueAnimator.INFINITE
                    repeatMode = ValueAnimator.REVERSE
                }
            }
            a?.interpolator = LinearInterpolator()
            a?.addUpdateListener {
                val v = it.animatedValue as Float
                if (m == Mode.REC) {
                    pulse = 0.35f + 0.65f * v
                    paint.strokeWidth = (2 + v) * density
                } else angle = v
                invalidate()
            }
            if (m == Mode.MSG || m == Mode.SENT) a?.addListener(object : android.animation.AnimatorListenerAdapter() {
                override fun onAnimationEnd(animation: android.animation.Animator) {
                    if (anim === animation) { anim = null; mode = Mode.REST; settle(); invalidate() }
                }
            })
            anim = a
            a?.start()
            invalidate()
        }

        override fun onDetachedFromWindow() {
            anim?.cancel()
            super.onDetachedFromWindow()
        }

        override fun onDraw(canvas: Canvas) {
            val w = width.toFloat()
            val h = height.toFloat()
            if (w <= 0 || h <= 0) return
            val half = paint.strokeWidth / 2
            rect.set(half, half, w - half, h - half)
            val s = shader(color(mode), w, h)
            matrix.setRotate(angle, w / 2, h / 2)
            s.setLocalMatrix(matrix)
            paint.shader = s
            paint.alpha = (255 * pulse).toInt()
            val r = maxOf(0f, radius - half)
            canvas.drawRoundRect(rect, r, r, paint)
        }
    }
}
