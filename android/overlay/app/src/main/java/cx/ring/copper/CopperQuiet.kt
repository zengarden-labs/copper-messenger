/*
 * copper: fewer notifications (user, 2026-12-13: "troppe notifiche"; stories should notify
 * only now and then, when a new article extends a story you follow, never daily).
 *
 * - A message from a person, or @copper answering you in its chat, notifies as before.
 * - @copper's cards notify only when a story you follow gained a new article (★ in the
 *   update's log): a followed topic, research you asked for, or a story you opened in the
 *   Feed. At most one such notification every three days. News, the week's digest,
 *   recipe changes and stories you do not follow never notify: they wait, unread, in the
 *   chat and the Feed.
 * - Any chat can be muted (people's and @copper's): the conversation's menu and its
 *   details have the switch (Jami's own preference, synced with your other devices); a
 *   muted chat shows a struck bell in the list.
 */
package cx.ring.copper

import android.content.Context
import android.view.Menu
import android.view.MenuItem
import android.view.View
import com.google.android.material.snackbar.Snackbar
import cx.ring.R
import cx.ring.application.JamiApplication
import net.jami.model.Conversation
import net.jami.model.interaction.TextMessage
import java.util.TreeMap

object CopperQuiet {
    private const val PREFS = "copper_quiet"
    private const val LAST = "last_story_notification"
    /** The least time between two story notifications. */
    private const val GAP_MS = 3 * 24 * 3600 * 1000L

    /** Whether the unread [texts] of [conversation] may show a notification. */
    @JvmStatic
    fun allow(c: Context, conversation: Conversation, texts: TreeMap<Long, TextMessage>): Boolean {
        val last = texts.lastEntry()?.value ?: return true
        // Something from a person (not a card) among the new messages: notify as before.
        val fresh = texts.values.filter { !it.isNotified }
        if (fresh.any { CopperCards.parse(it.body) == null }) return true
        val cards = fresh.mapNotNull { CopperCards.parse(it.body) }.ifEmpty { listOfNotNull(CopperCards.parse(last.body)) }
        val worth = cards.any { card ->
            when (card.kind) {
                // @copper proposes a channel: it waits for your answer.
                "draft" -> true
                "story" -> followed(c, card) && card.log.any { it.startsWith("★") }
                else -> false
            }
        }
        if (!worth) return false
        val p = c.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        val now = System.currentTimeMillis()
        if (cards.all { it.kind == "story" } && now - p.getLong(LAST, 0) < GAP_MS) return false
        if (cards.any { it.kind == "story" }) p.edit().putLong(LAST, now).apply()
        return true
    }

    /** A story you follow: a topic you follow, research you asked for, or one you opened. */
    private fun followed(c: Context, card: CopperCards.Card): Boolean =
        card.origin == "topic" || card.origin == "question" ||
            c.getSharedPreferences("copper_feed", Context.MODE_PRIVATE).getLong("read_${card.story}", 0) > 0

    // ---- Muting a chat ---------------------------------------------------------------------

    /** Turns a conversation's notifications on or off (Jami's preference, as its details
     *  page does it). */
    @JvmStatic
    fun setMuted(conversation: Conversation, muted: Boolean) {
        val app = JamiApplication.instance ?: return
        val on = (!muted).toString()
        app.mConversationFacade.setConversationPreferences(conversation.accountId, conversation.uri,
            mapOf(Conversation.KEY_PREFERENCE_CONVERSATION_NOTIFICATION to on))
        // At once (the swarm's preferences come back from the daemon later, and confirm it).
        conversation.setNotification(!muted)
        if (muted) app.mNotificationService.cancelTextNotification(conversation.accountId, conversation.uri)
    }

    /** The conversation menu's item: its title follows the state. */
    @JvmStatic
    fun prepareMenu(menu: Menu, conversation: Conversation?) {
        label(menu.findItem(R.id.conv_action_copper_mute) ?: return, conversation?.isNotificationEnabled == false)
    }

    private fun label(item: MenuItem, muted: Boolean) {
        item.setTitle(if (muted) R.string.copper_unmute else R.string.copper_mute)
        item.setIcon(if (muted) R.drawable.copper_ic_bell else R.drawable.copper_ic_bell_off)
    }

    @JvmStatic
    fun toggle(anchor: View, conversation: Conversation?, item: MenuItem? = null) {
        conversation ?: return
        val mute = conversation.isNotificationEnabled
        setMuted(conversation, mute)
        item?.let { label(it, mute) }
        Snackbar.make(anchor, if (mute) R.string.copper_muted else R.string.copper_unmuted, Snackbar.LENGTH_SHORT).show()
    }
}
