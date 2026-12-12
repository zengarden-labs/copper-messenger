/*
 * copper: a voice message's transcript under it, as on the desktop (discussion
 * 2026-12-01-android-look, question 5). The desktop sends it as a reply starting with
 * "📝 " (any Jami app shows that reply); here the reply's row is hidden and its text sits
 * inside the voice message's bubble, cut after a few lines with "more" to show it all.
 * android/tools/look.py calls these from Jami's ConversationAdapter.
 */
package cx.ring.copper

import android.graphics.Typeface
import android.util.TypedValue
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.TextView
import androidx.core.content.res.ResourcesCompat
import cx.ring.R
import net.jami.model.interaction.Interaction
import net.jami.model.interaction.TextMessage

object CopperTranscripts {
    const val MARK = "📝 "
    private const val SHORT = 220
    private val open = mutableSetOf<String>()
    private val fetched = mutableSetOf<String>()

    /** A voice message is fetched by itself (once), so it shows as the player with its
     *  transcript instead of a file to download. */
    @JvmStatic
    fun shouldFetch(key: String?, audio: Boolean, size: Long): Boolean =
        audio && key != null && size in 1..(32L shl 20) && fetched.add(key)

    @JvmStatic
    fun isTranscript(i: Interaction): Boolean =
        i is TextMessage && !i.replyToId.isNullOrEmpty() && i.body?.startsWith(MARK) == true

    /** The transcript replying to [messageId], if any (newest wins). */
    @JvmStatic
    fun find(items: List<Interaction>, messageId: String?): String? {
        if (messageId.isNullOrEmpty()) return null
        return items.lastOrNull { isTranscript(it) && it.replyToId == messageId }?.body?.removePrefix(MARK)?.trim()
    }

    /** Hides a transcript's own row (true), or shows a row hidden before (false). */
    @JvmStatic
    fun hideRow(row: View, i: Interaction): Boolean {
        if (isTranscript(i)) {
            row.setTag(R.id.copper_hidden, true)
            row.visibility = View.GONE
            row.layoutParams = row.layoutParams?.apply { height = 0 }
            return true
        }
        if (row.getTag(R.id.copper_hidden) == true) {
            row.setTag(R.id.copper_hidden, false)
            row.visibility = View.VISIBLE
            row.layoutParams = row.layoutParams?.apply { height = ViewGroup.LayoutParams.WRAP_CONTENT }
        }
        return false
    }

    /** Puts [text] (or nothing) under the content of a voice message's bubble. */
    @JvmStatic
    fun show(bubble: View?, key: String?, text: String?) {
        val box = bubble as? LinearLayout ?: return
        var label = box.getTag(R.id.copper_transcript) as? TextView
        if (text.isNullOrEmpty()) {
            label?.visibility = View.GONE
            return
        }
        if (label == null) {
            // The bubble lays its parts out in a row: move them into an inner row, so the
            // transcript can go under them.
            if (box.orientation == LinearLayout.HORIZONTAL) {
                val row = LinearLayout(box.context).apply {
                    orientation = LinearLayout.HORIZONTAL
                    gravity = box.gravity
                }
                while (box.childCount > 0) {
                    val c = box.getChildAt(0)
                    box.removeViewAt(0)
                    row.addView(c)
                }
                box.orientation = LinearLayout.VERTICAL
                box.addView(row)
            }
            label = TextView(box.context).apply {
                textSize = 14f
                typeface = ResourcesCompat.getFont(context, R.font.copper_sans) ?: Typeface.MONOSPACE
                setTextColor(TypedValue().also { context.theme.resolveAttribute(R.attr.jc_copper_bright, it, true) }.data)
                val p = (8 * resources.displayMetrics.density).toInt()
                setPadding(p, p / 2, p, p)
            }
            box.addView(label, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            box.setTag(R.id.copper_transcript, label)
        }
        label.visibility = View.VISIBLE
        val long = text.length > SHORT
        val full = !long || (key != null && key in open)
        label.text = if (full) text else text.take(SHORT).trimEnd() + "… more"
        label.setOnClickListener(if (!long || key == null) null else View.OnClickListener {
            if (!open.remove(key)) open.add(key)
            show(bubble, key, text)
        })
    }

    /** The list's last line for a transcript: the voice message it belongs to. */
    @JvmStatic
    fun summary(i: Interaction): String? = if (isTranscript(i)) "🎤 " + i.body!!.removePrefix(MARK).trim() else null
}
