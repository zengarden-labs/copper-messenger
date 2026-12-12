/*
 * copper: Omarchy's themes on the phone, switched at runtime (android/tools/themes.py makes
 * the styles and CopperPaletteTable). The chosen one is applied to every activity before
 * it draws; "same as my Omarchy desktop" follows the theme your desktop Copper sends to
 * your own devices (an account message, application/x-copper-theme+json).
 */
package cx.ring.copper

import android.app.Activity
import android.app.Application
import android.content.Context
import android.content.res.ColorStateList
import android.os.Bundle
import android.util.TypedValue
import android.view.View
import android.widget.TextView
import androidx.appcompat.app.AppCompatDelegate
import androidx.core.content.ContextCompat
import com.google.android.material.dialog.MaterialAlertDialogBuilder
import cx.ring.R
import cx.ring.application.JamiApplication
import org.json.JSONObject

object CopperPalette {
    private const val PREFS = "copper_theme"
    /** A theme's name, "desktop" (follow your Omarchy desktop), or "" (the build's). */
    private const val CHOICE = "choice"
    /** The last theme your desktop sent. */
    private const val DESKTOP = "desktop_theme"

    private fun prefs(c: Context) = c.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    fun choice(c: Context): String = prefs(c).getString(CHOICE, "") ?: ""

    /** The theme in use: the chosen one, or the desktop's when following it. */
    fun current(c: Context): Theme? {
        val name = when (val ch = choice(c)) {
            "desktop" -> prefs(c).getString(DESKTOP, "") ?: ""
            else -> ch
        }
        return CopperPaletteTable.themes.firstOrNull { it.name == name }
    }

    /** Light or dark from the theme; the build's (Copper) is dark only for now (user,
     *  2026-12-12: "for now we only ship the dark"). */
    fun isDark(c: Context): Boolean? = current(c)?.dark ?: true

    fun install(app: Application) {
        current(app)?.let { app.theme.applyStyle(it.style, true) }
        app.registerActivityLifecycleCallbacks(object : Application.ActivityLifecycleCallbacks {
            override fun onActivityPreCreated(activity: Activity, savedInstanceState: Bundle?) {
                current(activity)?.let { activity.theme.applyStyle(it.style, true) }
            }
            override fun onActivityCreated(activity: Activity, savedInstanceState: Bundle?) { live.add(activity) }
            override fun onActivityStarted(activity: Activity) {}
            // The copper wire around the screen (CopperEdge), on every screen.
            override fun onActivityResumed(activity: Activity) { CopperEdge.attach(activity) }
            override fun onActivityPaused(activity: Activity) {}
            override fun onActivityStopped(activity: Activity) {}
            override fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) {}
            override fun onActivityDestroyed(activity: Activity) { live.remove(activity) }
        })
        applyNight(app)
        (app as? JamiApplication)?.let { j ->
            try {
                j.mAccountService.copperTheme = { accountId, from, json -> fromDesktop(app, accountId, from, json) }
            } catch (_: UninitializedPropertyAccessException) {
                // Injected later: hooked again from the settings row.
            }
        }
    }

    private fun applyNight(c: Context) {
        val dark = isDark(c) ?: return
        AppCompatDelegate.setDefaultNightMode(if (dark) AppCompatDelegate.MODE_NIGHT_YES else AppCompatDelegate.MODE_NIGHT_NO)
    }

    /** A colour role through the theme (the build's value when no theme sets it). */
    @JvmStatic
    fun color(c: Context, id: Int): Int {
        val attr = CopperPaletteTable.attrOf[id] ?: return ContextCompat.getColor(c, id)
        val v = TypedValue()
        if (c.theme.resolveAttribute(attr, v, true) && v.type >= TypedValue.TYPE_FIRST_COLOR_INT && v.type <= TypedValue.TYPE_LAST_COLOR_INT) return v.data
        return ContextCompat.getColor(c, id)
    }

    @JvmStatic
    fun colors(c: Context, id: Int): ColorStateList =
        if (CopperPaletteTable.attrOf.containsKey(id)) ColorStateList.valueOf(color(c, id)) else ContextCompat.getColorStateList(c, id)!!

    /** Your desktop's theme arrived: keep it, and switch if following it. */
    fun fromDesktop(c: Context, accountId: String, from: String, json: String) {
        val j = c.applicationContext as? JamiApplication ?: return
        val own = try { j.mAccountService.getAccount(accountId)?.username } catch (_: Exception) { null }
        // Only from our own account (another of our devices).
        if (own == null || !from.contains(own.removePrefix("jami:").removePrefix("ring:"))) return
        val name = try { JSONObject(json).optString("name") } catch (_: Exception) { "" }
        val corners = try { JSONObject(json).optString("corners") } catch (_: Exception) { "" }
        val p = prefs(c)
        // Square or rounded corners follow the desktop (discussion 2026-12-08-timeline, Q15).
        if (corners.isNotEmpty() && p.getString(CORNERS, "square") != corners) {
            p.edit().putString(CORNERS, corners).apply()
            if (name.isEmpty() || p.getString(DESKTOP, "") == name) return restart(c)
        }
        if (name.isEmpty() || CopperPaletteTable.themes.none { it.name == name }) return
        if (p.getString(DESKTOP, "") == name) return
        p.edit().putString(DESKTOP, name).apply()
        if (choice(c) == "desktop") restart(c)
    }

    private const val CORNERS = "corners"

    /** Corners of copper's own cards and buttons: 0 (square, copper's look) or 6 dp when the
     *  desktop says "rounded". */
    @JvmStatic
    fun radius(c: Context): Float =
        if (prefs(c).getString(CORNERS, "square") == "rounded") 6 * c.resources.displayMetrics.density else 0f

    private fun restart(c: Context) {
        android.os.Handler(c.mainLooper).post {
            applyNight(c)
            (c.applicationContext as? JamiApplication)?.let { app -> current(app)?.let { app.theme.applyStyle(it.style, true) } }
            live.toList().forEach { it.recreate() }
        }
    }

    private val live = mutableListOf<Activity>()

    /** The settings page's shape row: slanted (default) or round (discussion
     *  2026-12-12-phone-shapes, question 1). */
    fun bindShapeRow(activity: Activity, row: View, value: TextView) {
        fun label() = activity.getString(if (CopperShape.slanted(activity)) R.string.copper_shape_slant else R.string.copper_shape_round)
        value.text = label()
        row.setOnClickListener {
            val labels = arrayOf(activity.getString(R.string.copper_shape_slant), activity.getString(R.string.copper_shape_round))
            MaterialAlertDialogBuilder(activity)
                .setTitle(R.string.copper_shape)
                .setSingleChoiceItems(labels, if (CopperShape.slanted(activity)) 0 else 1) { d, i ->
                    CopperShape.setSlanted(activity, i == 0)
                    value.text = label()
                    d.dismiss()
                    live.toList().forEach { it.recreate() }
                }
                .setNegativeButton(android.R.string.cancel, null)
                .show()
        }
    }

    private fun label(c: Context, name: String): String = when (name) {
        "" -> c.getString(R.string.copper_theme_build)
        "desktop" -> c.getString(R.string.copper_theme_desktop) + (prefs(c).getString(DESKTOP, "")?.takeIf { it.isNotEmpty() }?.let { " · $it" } ?: "")
        else -> name
    }

    /** The settings page's theme row: shows the theme, opens the list. */
    fun bindRow(activity: Activity, row: View, value: TextView) {
        (activity.application as? JamiApplication)?.let { j ->
            try { j.mAccountService.copperTheme = { a, f, json -> fromDesktop(activity.applicationContext, a, f, json) } } catch (_: Exception) {}
        }
        value.text = label(activity, choice(activity))
        row.setOnClickListener {
            // Copper (the build's) first; Omarchy's themes stay as choices.
            val names = listOf("") + listOf("desktop") + CopperPaletteTable.themes.map { it.name }.filter { it != "copper" }
            val labels = names.map { label(activity, it) }.toTypedArray()
            MaterialAlertDialogBuilder(activity)
                .setTitle(R.string.copper_theme)
                .setSingleChoiceItems(labels, names.indexOf(choice(activity)).coerceAtLeast(0)) { d, i ->
                    prefs(activity).edit().putString(CHOICE, names[i]).apply()
                    value.text = label(activity, names[i])
                    d.dismiss()
                    applyNight(activity)
                    activity.application.theme.applyStyle((current(activity) ?: return@setSingleChoiceItems).style, true)
                    activity.recreate()
                }
                .setNegativeButton(android.R.string.cancel, null)
                .show()
        }
    }
}
