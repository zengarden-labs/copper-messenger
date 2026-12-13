/*
 * copper: the desktop's rail as a bar at the bottom of the home screen, like the desktop's
 * compact panel (0.5.3.dev14): one icon per section in the theme's bright colour, the
 * open one a torn chip (the Copper look). android/tools/look.py adds the bar to
 * frag_home.xml and calls install() from HomeFragment.
 */
package cx.ring.copper

import android.content.res.ColorStateList
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.ImageButton
import android.widget.ImageView
import android.widget.LinearLayout
import androidx.appcompat.widget.Toolbar
import androidx.core.view.updateLayoutParams
import androidx.core.view.updatePadding
import cx.ring.R

object CopperBar {
    /** A section: its icon, its name (the long-press hint), and whether it stays chosen. */
    class Item(val icon: Int, val name: String, val keeps: Boolean, val open: () -> Unit)

    private fun attr(v: View, id: Int): Int {
        val t = TypedValue()
        v.context.theme.resolveAttribute(id, t, true)
        return t.data
    }

    /** The bar's height, and its icons' size (28dp, the mock-up's scale, was too big: user, 2026-12-13). */
    private const val BAR = 60
    private const val ICON = 25

    private fun dp(v: View, n: Int) = (n * v.resources.displayMetrics.density).toInt()

    private var avatar: ImageView? = null

    /** Your picture at the end of the bar (it opens the account picker). */
    fun setAvatar(d: android.graphics.drawable.Drawable) {
        val v = avatar ?: return
        v.setImageDrawable(CopperShapeDrawable(v.context, CopperShape.Kind.AVATAR, 0, 99, inner = d))
    }

    /** Fills [bar] with [items] and your picture; [list] keeps clear of the bar; [chosen]
     *  starts selected; [onNew] is the new chat button over the list (the Copper look). */
    fun install(bar: LinearLayout, list: View, items: List<Item>, chosen: Int = 0, onNew: (() -> Unit)? = null, onAvatar: () -> Unit = {}) {
        bar.removeAllViews()
        bar.orientation = LinearLayout.HORIZONTAL
        bar.gravity = Gravity.CENTER_VERTICAL
        bar.setBackgroundColor(attr(bar, R.attr.jc_copper_bar))
        val bright = attr(bar, R.attr.jc_copper_bright)
        val cells = mutableListOf<ImageView>()
        val ctx = bar.context
        // The open section: a torn chip in the buttons' fill with a thin wire rim (Copper look).
        fun select(i: Int) = cells.forEachIndexed { n, c ->
            val on = n == i
            c.imageTintList = ColorStateList.valueOf(bright)
            c.background = if (on) android.graphics.drawable.InsetDrawable(
                CopperShapeDrawable(ctx, CopperShape.Kind.CHIP, attr(bar, R.attr.jc_copper_fill), 7 + n * 131,
                    rim = attr(bar, R.attr.jc_copper_wire), radius = dp(bar, 14).toFloat()),
                dp(bar, 10), dp(bar, 8), dp(bar, 10), dp(bar, 8)) else null
            if (on) items.getOrNull(i)?.let { item -> if (item.keeps) title(bar, item.name) }
        }
        items.forEachIndexed { i, item ->
            val cell = ImageView(bar.context).apply {
                setImageResource(item.icon)
                contentDescription = item.name
                tooltipText = item.name
                scaleType = ImageView.ScaleType.FIT_CENTER
                val pad = dp(bar, (BAR - ICON) / 2)
                setPadding(0, pad, 0, pad)
                isClickable = true
                setOnClickListener {
                    if (item.keeps) select(i)
                    item.open()
                }
            }
            bar.addView(cell, LinearLayout.LayoutParams(0, dp(bar, BAR), 1f))
            cells += cell
        }
        avatar = ImageView(bar.context).apply {
            contentDescription = "accounts"
            tooltipText = "accounts"
            scaleType = ImageView.ScaleType.FIT_CENTER
            val pad = dp(bar, 15)
            setPadding(pad, pad, pad, pad)
            isClickable = true
            setOnClickListener { onAvatar() }
        }
        bar.addView(avatar, LinearLayout.LayoutParams(dp(bar, BAR), dp(bar, BAR)))
        select(chosen)
        onNew?.let { fab(bar, it) }
        list.updateLayoutParams<ViewGroup.MarginLayoutParams> { bottomMargin = dp(bar, BAR) }
        // The home screen keeps clear of the gesture bar with its own padding: the bar
        // reaches down over it, so the strip under the icons has the bar's fill.
        (bar.parent as? ViewGroup)?.let { parent ->
            parent.clipToPadding = false
            parent.addOnLayoutChangeListener { _, _, _, _, _, _, _, _, _ ->
                val under = parent.paddingBottom
                if (bar.paddingBottom != under) {
                    bar.updatePadding(bottom = under)
                    bar.translationY = under.toFloat()
                    list.updateLayoutParams<ViewGroup.MarginLayoutParams> { bottomMargin = dp(bar, BAR) }
                }
            }
        }
    }

    /** The screen's title (CopperTitle above the search bar), "CHATS" or "CONTACTS". */
    private fun title(bar: View, name: String) {
        bar.rootView.findViewById<CopperTitle>(R.id.copper_title)?.text = name
    }

    /** The new chat button: a torn slanted (or round) button in the buttons' fill, with
     *  the ink shadow, above the bar at the end. */
    private fun fab(bar: LinearLayout, onNew: () -> Unit) {
        val parent = bar.parent as? ViewGroup ?: return
        parent.findViewById<View>(R.id.copper_fab)?.let { parent.removeView(it) }
        val ctx = bar.context
        val size = dp(bar, 58)
        val fab = ImageView(ctx).apply {
            id = R.id.copper_fab
            setImageResource(R.drawable.copper_ic_plus)
            imageTintList = ColorStateList.valueOf(attr(bar, R.attr.jc_copper_bright))
            scaleType = ImageView.ScaleType.CENTER
            background = CopperShapeDrawable(ctx, CopperShape.Kind.BUTTON, attr(bar, R.attr.jc_copper_fill), 41, ink = true)
            contentDescription = ctx.getString(R.string.start_conversation)
            elevation = dp(bar, 3).toFloat()
            outlineProvider = null
            setPadding(0, 0, dp(bar, 3), dp(bar, 3))
            setOnClickListener { onNew() }
        }
        val lp = androidx.coordinatorlayout.widget.CoordinatorLayout.LayoutParams(size, size).apply {
            gravity = Gravity.BOTTOM or Gravity.END
            marginEnd = dp(bar, 16)
            bottomMargin = dp(bar, BAR + 16)
        }
        parent.addView(fab, lp)
        parent.addOnLayoutChangeListener { _, _, _, _, _, _, _, _, _ -> fab.translationY = bar.translationY }
    }

    /** A conversation's time in the list, as on the desktop: "14:32" today, "Sat 28"
     *  this week, "12 Oct" this year, else "12 Oct 2025". */
    @JvmStatic
    fun listTime(ts: Long): String {
        if (ts == 0L) return ""
        val then = java.util.Calendar.getInstance().apply { timeInMillis = ts }
        val now = java.util.Calendar.getInstance()
        val days = ((startOfDay(now) - startOfDay(then)) / 86_400_000L).toInt()
        val pattern = when {
            days <= 0 -> "HH:mm"
            days < 7 -> "EEE d"
            then.get(java.util.Calendar.YEAR) == now.get(java.util.Calendar.YEAR) -> "d MMM"
            else -> "d MMM yyyy"
        }
        return java.text.SimpleDateFormat(pattern, java.util.Locale.ENGLISH).format(then.time)
    }

    private fun startOfDay(c: java.util.Calendar): Long = (c.clone() as java.util.Calendar).apply {
        set(java.util.Calendar.HOUR_OF_DAY, 0); set(java.util.Calendar.MINUTE, 0)
        set(java.util.Calendar.SECOND, 0); set(java.util.Calendar.MILLISECOND, 0)
    }.timeInMillis

    /** Opens what the search bar's leading button (the account avatar) opens. */
    fun clickNavigation(toolbar: Toolbar) {
        for (i in 0 until toolbar.childCount) {
            val c = toolbar.getChildAt(i)
            if (c is ImageButton && c.drawable === toolbar.navigationIcon) {
                c.performClick()
                return
            }
        }
    }
}
