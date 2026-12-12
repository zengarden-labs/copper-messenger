/*
 * copper: a conversation row's extras (discussion 2026-12-01-android-look, question 1):
 * a mark for how you were last in touch (a chat bubble for messages and files, a phone
 * for calls, red when missed), and on the contacts tab quick chat and call buttons.
 * android/tools/look.py calls bind() and mark() from Jami's SmartListViewHolder.
 */
package cx.ring.copper

import android.content.Intent
import android.content.res.ColorStateList
import android.util.TypedValue
import android.view.View
import androidx.core.view.isVisible
import cx.ring.R
import cx.ring.client.CallActivity
import cx.ring.databinding.ItemSmartlistBinding
import cx.ring.fragments.CallFragment
import cx.ring.utils.ConversationPath
import net.jami.model.interaction.CallHistory
import net.jami.model.Conversation
import net.jami.model.interaction.Interaction

object CopperRows {
    /** The contacts tab is open: rows show quick chat and call. */
    @JvmStatic
    var contacts = false

    private fun attr(v: View, id: Int) = TypedValue().also { v.context.theme.resolveAttribute(id, it, true) }.data

    @JvmStatic
    fun bind(b: ItemSmartlistBinding, conversation: Conversation) {
        look(b, conversation)
        val one = !conversation.isGroup()
        b.copperQuick.isVisible = contacts && one
        if (!b.copperQuick.isVisible) return
        val bright = ColorStateList.valueOf(attr(b.root, R.attr.jc_copper_bright))
        b.copperQuickChat.imageTintList = bright
        b.copperQuickCall.imageTintList = bright
        b.copperQuickChat.setOnClickListener { b.root.performClick() }
        b.copperQuickCall.setOnClickListener { v ->
            val peer = conversation.contact?.uri ?: return@setOnClickListener
            v.context.startActivity(Intent(Intent.ACTION_CALL)
                .setClass(v.context, CallActivity::class.java)
                .putExtras(ConversationPath.toBundle(conversation))
                .putExtra(Intent.EXTRA_PHONE_NUMBER, peer.uri)
                .putExtra(CallFragment.KEY_HAS_VIDEO, false))
        }
    }

    /**
     * The avatar's shape and rim, in the edge's colours (discussion 2026-12-12-phone-shapes,
     * question 8): copper at rest, verdigris with new messages, blue in a call, red and
     * blinking while calling you. A muted chat shows a struck bell after its name.
     */
    private fun look(b: ItemSmartlistBinding, conversation: Conversation) {
        val call = conversation.currentCall
        val unread = conversation.lastEvent?.let { !it.isRead && it.isIncoming } == true
        val (rim, blink) = when {
            call != null && call.isRinging && call.isIncoming -> attr(b.root, R.attr.jc_copper_red) to true
            call != null -> attr(b.root, R.attr.jc_copper_cupric) to false
            unread -> attr(b.root, R.attr.jc_copper_verdigris) to false
            else -> attr(b.root, R.attr.jc_copper_rim) to false
        }
        CopperShape.setAvatarLook(b.photo, CopperShape.AvatarLook(CopperShape.seedOf(conversation.uri.uri), rim, blink))
        val muted = !conversation.isNotificationEnabled
        val bell = if (muted) androidx.appcompat.content.res.AppCompatResources.getDrawable(b.root.context, R.drawable.copper_ic_bell_off)?.mutate()?.apply {
            val s = (14 * b.root.resources.displayMetrics.density).toInt()
            setBounds(0, 0, s, s)
            setTint(attr(b.root, R.attr.jc_copper_quiet))
        } else null
        b.convParticipant.setCompoundDrawablesRelative(null, null, bell, null)
        b.convParticipant.compoundDrawablePadding = (6 * b.root.resources.displayMetrics.density).toInt()
    }

    /** The mark beside the time: what the last event was. */
    @JvmStatic
    fun mark(b: ItemSmartlistBinding, last: Interaction) {
        val (icon, color) = when (last.type) {
            Interaction.InteractionType.CALL -> {
                val missed = (last as? CallHistory)?.isMissed == true
                R.drawable.copper_ic_phone to attr(b.root, if (missed) R.attr.jc_call_missed else R.attr.jc_copper_quiet)
            }
            Interaction.InteractionType.TEXT, Interaction.InteractionType.DATA_TRANSFER ->
                R.drawable.copper_ic_chat to attr(b.root, R.attr.jc_copper_quiet)
            else -> {
                b.copperMark.isVisible = false
                return
            }
        }
        b.copperMark.isVisible = true
        b.copperMark.setImageResource(icon)
        b.copperMark.imageTintList = ColorStateList.valueOf(color)
    }

    /** Under the name in a conversation's header: "online", "reachable", "offline", or a
     *  group's size, like the desktop (not the Jami ID). */
    @JvmStatic
    fun status(c: net.jami.smartlist.ConversationItemViewModel): String = when {
        c.contacts.size > 2 -> "${c.contacts.size} members"
        c.presenceStatus == net.jami.model.Contact.PresenceStatus.CONNECTED -> "online"
        c.presenceStatus == net.jami.model.Contact.PresenceStatus.AVAILABLE -> "reachable"
        else -> "offline"
    }
}
