/*
 * copper: the Feed on the phone, as on the desktop (discussion 2026-12-08-timeline): @copper's
 * channels and its live chat in one place.
 *
 * - now: news and stories, newest first, a line per day; channel chips on top (tap to
 *   show one channel, long press to hide one). Swipe a card left: not for me (👎, with
 *   undo); right: dive in (a story opens here, news opens its conversation).
 * - stories: followed topics and research, then stories, then weeks; "+ ask for research"
 *   and "+ follow a topic" write to @copper's live chat, which answers with the cost first.
 * - catch up: one card at a time, not for me / later (👀) / dive in.
 * - a story: what changed since you read it, its summary, the timeline (★ new while
 *   unread, ◷ found late, ✎ corrected), its comments from every version, and the asks
 *   (expand, what came before?, other side, correct this) that send "@copper …" replies.
 *
 * Cards come from searching each conversation for the card mark; nothing is kept but
 * what was read, hidden and seen (preferences).
 */
package cx.ring.copper

import android.annotation.SuppressLint
import android.content.Context
import android.content.Intent
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.text.TextUtils
import android.util.TypedValue
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.activity.OnBackPressedCallback
import androidx.appcompat.app.AppCompatActivity
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.updatePadding
import com.google.android.material.snackbar.Snackbar
import cx.ring.R
import cx.ring.client.HomeActivity
import cx.ring.utils.ConversationPath
import cx.ring.utils.DeviceUtils
import dagger.hilt.android.AndroidEntryPoint
import io.reactivex.rxjava3.core.Observable
import io.reactivex.rxjava3.disposables.CompositeDisposable
import net.jami.model.Conversation
import net.jami.model.interaction.Interaction
import net.jami.model.interaction.TextMessage
import net.jami.services.AccountService
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.concurrent.TimeUnit
import javax.inject.Inject
import kotlin.math.abs

@AndroidEntryPoint
class CopperFeedActivity : AppCompatActivity() {
    @Inject lateinit var accountService: AccountService

    /** A card as the feed shows it: a story's newest version, with its older ones. */
    private class Item(val conv: Conversation, var msg: Interaction, var card: CopperCards.Card, val versions: MutableList<String> = mutableListOf())

    private enum class View_ { NOW, STORIES, DECK, STORY }

    companion object {
        /** Opens straight on a story's page (a story card tapped in a chat). */
        const val EXTRA_STORY = "copper_story"
        /** The swarm id of the chat the story was opened from: loaded whatever its profile says. */
        const val EXTRA_CONVERSATION = "copper_story_conversation"
    }

    private val disposables = CompositeDisposable()
    private lateinit var title: TextView
    private lateinit var tabs: LinearLayout
    private lateinit var chips: LinearLayout
    private lateinit var list: LinearLayout
    private lateinit var scroll: ScrollView
    private lateinit var input: EditText
    private val found = mutableListOf<Pair<Conversation, Interaction>>()
    private val comments = mutableMapOf<String, MutableList<Interaction>>()
    private val names = mutableMapOf<String, String>()
    private var live: Conversation? = null
    private var loading = true
    private var view = View_.NOW
    private var channel: String? = null
    private var story: String? = null
    /** When the story shown had been read before it was opened. */
    private var storySince = 0L
    private var showArchived = false
    /** Opened on a story from a chat: back goes back to the chat. */
    private var fromChat = false
    private var fromConversation: String? = null
    /** A chat loaded only for the story opened from it: none of its other cards are shown. */
    private val outside = mutableSetOf<Conversation>()

    private val prefs by lazy { getSharedPreferences("copper_feed", Context.MODE_PRIVATE) }
    private fun set(key: String): MutableSet<String> = prefs.getStringSet(key, emptySet())!!.toMutableSet()
    private fun put(key: String, s: Set<String>) = prefs.edit().putStringSet(key, s).apply()

    private fun attr(id: Int): Int = TypedValue().also { theme.resolveAttribute(id, it, true) }.data
    private fun dp(n: Int) = (n * resources.displayMetrics.density).toInt()
    private val bright by lazy { attr(R.attr.jc_copper_bright) }
    private val quiet by lazy { attr(R.attr.jc_copper_quiet) }
    private val accent by lazy { attr(R.attr.jc_copper_accent) }
    private val raised by lazy { attr(R.attr.jc_copper_raised) }
    private val panel by lazy { attr(R.attr.jc_copper_panel) }
    private val hair by lazy { attr(R.attr.jc_copper_hair) }
    private val green = 0xFF8FBF6A.toInt()
    private val lavender = 0xFFB193F7.toInt()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setBackgroundColor(attr(R.attr.jc_copper_bar)) }
        val header = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(4), 0, dp(8), 0)
            minimumHeight = dp(52)
        }
        header.addView(ImageView(this).apply {
            setImageResource(R.drawable.copper_ic_back)
            imageTintList = android.content.res.ColorStateList.valueOf(bright)
            setPadding(dp(12), dp(12), dp(12), dp(12))
            contentDescription = "back"
            setOnClickListener { back() }
        }, LinearLayout.LayoutParams(dp(48), dp(48)))
        title = text("Feed", 16f, bright, bold = true).apply { maxLines = 1; ellipsize = TextUtils.TruncateAt.END }
        header.addView(title, LinearLayout.LayoutParams(0, -2, 1f))
        root.addView(header)
        tabs = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; setPadding(dp(8), 0, dp(8), dp(4)) }
        root.addView(tabs)
        chips = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; setPadding(dp(8), dp(2), dp(8), dp(6)) }
        root.addView(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(chips) })
        root.addView(View(this).apply { setBackgroundColor(hair) }, LinearLayout.LayoutParams(-1, dp(1)))
        list = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(0, dp(4), 0, dp(24)) }
        scroll = ScrollView(this).apply { addView(list); setBackgroundColor(panel) }
        root.addView(scroll, LinearLayout.LayoutParams(-1, 0, 1f))
        input = EditText(this).apply {
            hint = "Comment, or @copper …"
            setTextColor(bright)
            setHintTextColor(quiet)
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f)
            setPadding(dp(12), dp(10), dp(12), dp(10))
            background = GradientDrawable().apply { setColor(raised); cornerRadius = CopperPalette.radius(context) }
            imeOptions = EditorInfo.IME_ACTION_SEND
            setSingleLine()
            setOnEditorActionListener { _, _, _ -> sendComment(); true }
            visibility = View.GONE
        }
        root.addView(input, LinearLayout.LayoutParams(-1, -2).apply { setMargins(dp(8), dp(6), dp(8), dp(8)) })
        setContentView(root)
        ViewCompat.setOnApplyWindowInsetsListener(root) { v, insets ->
            val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.ime())
            v.updatePadding(top = bars.top, bottom = bars.bottom)
            insets
        }
        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() = back()
        })
        intent.getStringExtra(EXTRA_STORY)?.takeIf { it.isNotEmpty() }?.let { s ->
            story = s
            storySince = readOf(s)
            view = View_.STORY
            lastTab = View_.STORIES
            fromChat = true
            fromConversation = intent.getStringExtra(EXTRA_CONVERSATION)
        }
        draw()
        load()
    }

    override fun onDestroy() {
        disposables.dispose()
        super.onDestroy()
    }

    private fun back() {
        when (view) {
            View_.STORY -> { markRead(); if (fromChat) return finish(); story = null; view = View_.STORIES.takeIf { lastTab == View_.STORIES } ?: View_.NOW; draw() }
            View_.DECK -> { view = View_.NOW; draw() }
            else -> finish()
        }
    }

    private var lastTab = View_.NOW

    // ---- Loading --------------------------------------------------------------------

    private fun load() {
        val account = accountService.currentAccount ?: run { loading = false; return draw() }
        val convs = account.getConversations().filter { it.isSwarm }
        if (convs.isEmpty()) { loading = false; return draw() }
        disposables.add(Observable.fromIterable(convs)
            .flatMap { c ->
                c.profile.take(1).timeout(3, TimeUnit.SECONDS, Observable.empty()).defaultIfEmpty(net.jami.model.Profile.EMPTY_PROFILE)
                    .flatMap { p ->
                        val desc = p.description.orEmpty()
                        // @copper's channels and its live chat only (cards in other chats stay there),
                        // and the chat a story was opened from. A profile that did not load in time
                        // keeps its chat: a story must not be "gone" because its channel was slow.
                        val known = p !== net.jami.model.Profile.EMPTY_PROFILE
                        val opened = fromConversation != null && c.uri.rawRingId == fromConversation
                        if (known && !opened && !desc.startsWith("copper channel") && !desc.startsWith("copper live")) return@flatMap Observable.empty<Pair<Conversation, List<Interaction>>>()
                        names[c.uri.uri] = p.displayName?.takeIf { it.isNotBlank() } ?: if (desc.startsWith("copper live")) "copper" else c.uri.rawRingId.take(8)
                        if (desc.startsWith("copper live")) live = c
                        if (known && opened && !desc.startsWith("copper")) outside += c
                        accountService.searchConversation(account.accountId, c.uri)
                            .map { r -> c to r.results }
                            .timeout(10, TimeUnit.SECONDS, Observable.empty())
                    }
            }
            .observeOn(DeviceUtils.uiScheduler)
            .subscribe({ (c, ms) ->
                for (m in ms) {
                    if (m !is TextMessage) continue
                    val to = m.replyToId
                    if (!to.isNullOrEmpty()) comments.getOrPut(to) { mutableListOf() }.add(m)
                    else if (m.body?.contains(CopperCards.MARK) == true) found += c to m
                }
                if (found.size % 20 == 0) draw()
            }, { loading = false; draw() }, { loading = false; draw() }))
    }

    /** Everything to show: news and the newest version of each story. */
    private fun items(): List<Item> {
        val out = mutableListOf<Item>()
        val stories = mutableMapOf<String, Item>()
        for ((c, m) in found.distinctBy { it.second.messageId }) {
            val card = CopperCards.parse((m as TextMessage).body) ?: continue
            if (card.kind != "post" && card.kind != "story") continue
            if (c in outside && card.story != story) continue
            val isLive = c == live
            if (isLive && !card.isStory) continue
            if (card.isStory) {
                val old = stories[card.story]
                if (old == null) {
                    stories[card.story] = Item(c, m, card).also { out += it }
                } else if (m.timestamp >= old.msg.timestamp) {
                    old.versions += old.msg.messageId ?: ""
                    old.msg = m
                    old.card = card
                } else old.versions += m.messageId ?: ""
            } else out += Item(c, m, card)
        }
        return out.sortedByDescending { it.msg.timestamp }
    }

    private fun ids(it: Item) = listOf(it.msg.messageId ?: "") + it.versions

    private fun hidden(it: Item) = ids(it).any { id -> id in set("hidden") } || it.msg.reactions.any { r -> r.body == CopperCards.NOT_FOR_ME && !r.isIncoming }
    private fun channelOf(it: Item) = it.conv.uri.uri

    // ---- Drawing --------------------------------------------------------------------

    private fun text(s: String, sp: Float, color: Int, bold: Boolean = false) = TextView(this).apply {
        text = s
        setTextColor(color)
        setTextSize(TypedValue.COMPLEX_UNIT_SP, sp)
        if (bold) typeface = Typeface.DEFAULT_BOLD
    }

    private fun pill(s: String, on: Boolean, click: () -> Unit) = text(s, 13f, if (on) accent else bright).apply {
        setPadding(dp(12), dp(6), dp(12), dp(6))
        background = GradientDrawable().apply { setColor(if (on) raised else 0); cornerRadius = CopperPalette.radius(context) }
        layoutParams = LinearLayout.LayoutParams(-2, -2).apply { marginEnd = dp(6) }
        setOnClickListener { click() }
    }

    private fun button(s: String, main: Boolean = false, click: () -> Unit) = text(s, 14f, if (main) 0xFF151413.toInt() else bright, main).apply {
        setPadding(dp(14), dp(8), dp(14), dp(8))
        background = GradientDrawable().apply { setColor(if (main) accent else raised); cornerRadius = CopperPalette.radius(context) }
        layoutParams = LinearLayout.LayoutParams(-2, -2).apply { marginEnd = dp(8); topMargin = dp(6) }
        setOnClickListener { click() }
    }

    private fun group(s: String) = list.addView(text(s.uppercase(), 11f, quiet).apply { letterSpacing = 0.08f; setPadding(dp(14), dp(14), dp(14), dp(4)) })
    private fun note(s: String) = list.addView(text(s, 14f, quiet).apply { setPadding(dp(14), dp(12), dp(14), dp(12)) })

    private fun draw() {
        list.removeAllViews()
        tabs.removeAllViews()
        chips.removeAllViews()
        input.visibility = if (view == View_.STORY) View.VISIBLE else View.GONE
        if (view != View_.STORY) {
            tabs.addView(pill("now", view == View_.NOW) { view = View_.NOW; lastTab = view; draw() })
            tabs.addView(pill("stories", view == View_.STORIES) { view = View_.STORIES; lastTab = view; draw() })
            val left = deck().size
            tabs.addView(pill(if (left > 0) "catch up · $left" else "catch up", view == View_.DECK) { view = View_.DECK; draw() })
        }
        when (view) {
            View_.NOW -> { title.text = "Feed"; chipBar(); now() }
            View_.STORIES -> { title.text = "Stories"; chipBar(); stories() }
            View_.DECK -> { title.text = "Catch up"; catchUp() }
            View_.STORY -> storyView()
        }
    }

    /** Channels: tap shows one, long press hides one from now on (again: back). */
    private fun chipBar() {
        val off = set("off")
        chips.addView(pill("all", channel == null) { channel = null; draw() })
        val convs = items().map { it.conv }.distinctBy { it.uri.uri }
        for (c in convs) {
            val id = c.uri.uri
            val muted = id in off
            chips.addView(pill((names[id] ?: "…") + if (muted) " (hidden)" else "", channel == id) { channel = if (channel == id) null else id; draw() }.apply {
                if (muted) setTextColor(quiet)
                setOnLongClickListener {
                    put("off", if (muted) off - id else off + id)
                    Snackbar.make(list, if (muted) "${names[id]} shows again" else "${names[id]} hidden from now", Snackbar.LENGTH_SHORT).show()
                    draw(); true
                }
            })
        }
    }

    private fun shown(): List<Item> {
        val off = set("off")
        return items().filter { (channel == null && channelOf(it) !in off || channel == channelOf(it)) }
    }

    private fun now() {
        val all = shown().filter { !hidden(it) && !it.card.archived && it.card.origin != "digest" }
        if (all.isEmpty()) return note(if (loading) "looking through @copper's channels…" else "nothing yet: @copper posts here at its channels' times")
        var lastDay = ""
        for (it in all) {
            val d = dayOf(it.msg.timestamp)
            if (d != lastDay) { group(d); lastDay = d }
            list.addView(swipeable(it, card(it, false)))
        }
    }

    private fun stories() {
        list.addView(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setPadding(dp(14), dp(6), dp(14), 0)
            addView(button("+ ask for research") { ask("research") })
            addView(button("+ follow a topic") { ask("follow") })
        })
        val all = shown().filter { it.card.isStory && it.card.archived == showArchived }
        val groups = listOf(
            "followed topics and research" to all.filter { it.card.origin == "topic" || it.card.origin == "question" },
            "stories" to all.filter { it.card.origin == "event" || it.card.origin.isEmpty() },
            "weeks" to all.filter { it.card.origin == "digest" },
        )
        for ((name, xs) in groups) {
            if (xs.isEmpty()) continue
            group(name)
            for (it in xs) list.addView(card(it, false))
        }
        if (all.isEmpty()) note(if (loading) "looking…" else if (showArchived) "no archived stories" else "no stories yet: they grow from the channels, or ask for research")
        list.addView(text(if (showArchived) "show open stories" else "show archived", 13f, quiet).apply {
            setPadding(dp(14), dp(14), dp(14), dp(14))
            setOnClickListener { showArchived = !showArchived; draw() }
        })
    }

    /** Research and followed topics go through @copper's live chat (it says the cost). */
    private fun ask(what: String) {
        val chat = live ?: run {
            Snackbar.make(list, "no @copper live chat on this account yet: set up @copper on the computer", Snackbar.LENGTH_LONG).show(); return
        }
        val field = EditText(this).apply { hint = if (what == "research") "a question" else "a topic"; setTextColor(bright) }
        com.google.android.material.dialog.MaterialAlertDialogBuilder(this)
            .setTitle(if (what == "research") "Ask @copper for research" else "Follow a topic")
            .setMessage(if (what == "research") "@copper answers with the cost first; reply \"go\" in its chat." else "@copper looks again every week.")
            .setView(FrameLayout(this).apply { setPadding(dp(20), 0, dp(20), 0); addView(field) })
            .setPositiveButton("send") { _, _ ->
                val q = field.text.toString().trim()
                if (q.isEmpty()) return@setPositiveButton
                accountService.sendConversationMessage(chat.accountId, chat.uri, "$what: $q", null)
                startActivity(Intent(Intent.ACTION_VIEW, ConversationPath.toUri(chat), this, HomeActivity::class.java))
            }
            .setNegativeButton(android.R.string.cancel, null)
            .show()
    }

    /** A card in the list: tag, title, when, summary, a story's last entries, actions. */
    private fun card(it: Item, big: Boolean): View {
        val c = it.card
        val f = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(14), dp(12), dp(14), dp(10))
            setPadding(dp(20), dp(12), dp(20), dp(10))
            // The Copper look: a card leans 6° (slanted) or has soft corners (round).
            background = CopperShapeDrawable(context, CopperShape.Kind.CARD, raised, CopperShape.seedOf(it.msg.messageId), rim = if (c.isStory && fresh(it)) green else hair)
            layoutParams = LinearLayout.LayoutParams(-1, -2).apply { setMargins(dp(10), dp(5), dp(10), dp(5)) }
        }
        val head = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        head.addView(if (c.isStory) text("◇ " + CopperCards.originName(c.origin), 11f, 0xFF151413.toInt(), true).apply {
            setPadding(dp(6), dp(1), dp(6), dp(1))
            background = GradientDrawable().apply { setColor(green); cornerRadius = CopperPalette.radius(context) }
        } else CopperCards.tag(this, c.sourceKind))
        // Dates on every card: news, when published and found; a story, its last update.
        val sub = listOfNotNull(
            names[channelOf(it)],
            CopperCards.whenLine(c).takeIf { s -> s.isNotBlank() && !c.isStory }?.let { s -> if (c.undated) s else "published $s" },
            (if (c.isStory) "updated " else "found ") + CopperCards.stamp(it.msg.timestamp),
        ).joinToString(" · ")
        head.addView(text(sub, 12f, quiet).apply { setPadding(dp(8), 0, 0, 0); maxLines = 2 }, LinearLayout.LayoutParams(0, -2, 1f))
        if (c.isStory && fresh(it)) head.addView(text("new", 12f, 0xFFE8C26A.toInt()))
        f.addView(head)
        f.addView(text(c.title, 16f, bright, true).apply { setPadding(0, dp(8), 0, 0) })
        if (c.isStory) {
            c.log.firstOrNull()?.let { l -> f.addView(text(l, 12f, quiet).apply { setPadding(0, dp(4), 0, 0) }) }
            val read = readOf(c.story)
            for (e in c.entries.sortedByDescending { e -> e.date }.take(3)) f.addView(entryLine(e, e.found > read, true))
        } else if (c.summary.isNotBlank()) f.addView(text(c.summary, 14f, bright).apply {
            setPadding(0, dp(6), 0, 0)
            if (!big) { maxLines = 4; ellipsize = TextUtils.TruncateAt.END }
        })
        if (c.why.isNotBlank() && !c.isStory) f.addView(text("✦ ${c.why}", 13f, lavender).apply { setPadding(0, dp(6), 0, 0) })
        if (c.undated && !c.isStory) f.addView(text("no date found · mark as outdated", 12f, quiet).apply {
            setPadding(0, dp(6), 0, dp(2))
            setOnClickListener { _ -> react(it, CopperCards.OUTDATED); text = "marked as outdated" }
        })
        val bar = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; setPadding(0, dp(8), 0, 0) }
        fun act(s: String, click: () -> Unit) = bar.addView(text(s, 13f, quiet).apply { setPadding(0, dp(4), dp(20), dp(4)); setOnClickListener { click() } })
        val n = ids(it).sumOf { id -> comments[id]?.size ?: 0 }
        act("▷ dive in" + if (n > 0) " · $n" else "") { dive(it) }
        act("✕ not for me") { notForMe(it) }
        if (c.url.startsWith("http")) act("↗ open") { CopperCards.open(this, c.url) }
        f.addView(bar)
        f.setOnClickListener { _ -> dive(it) }
        return f
    }

    /** A link as a row big enough to tap: ↗, its title, where and when. */
    private fun linkRow(l: CopperCards.Link): View = LinearLayout(this).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        minimumHeight = dp(44)
        setPadding(dp(16), dp(4), 0, dp(4))
        isClickable = true
        background = TypedValue().let { v -> theme.resolveAttribute(android.R.attr.selectableItemBackground, v, true); androidx.core.content.ContextCompat.getDrawable(context, v.resourceId) }
        addView(text("↗", 15f, 0xFF5FC4C0.toInt()).apply { setPadding(0, 0, dp(10), 0) })
        val host = try { android.net.Uri.parse(l.url).host?.removePrefix("www.") } catch (_: Exception) { null }
        addView(LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            addView(text(l.title.ifBlank { l.url }, 14f, bright).apply { maxLines = 2; ellipsize = TextUtils.TruncateAt.END })
            val sub = listOfNotNull(host, l.date.takeIf { d -> d > 0 }?.let { d -> CopperCards.day(d) }).joinToString(" · ")
            if (sub.isNotEmpty()) addView(text(sub, 12f, quiet))
        }, LinearLayout.LayoutParams(0, -2, 1f))
        setOnClickListener { CopperCards.open(context, l.url) }
    }

    private fun entryLine(e: CopperCards.Entry, fresh: Boolean, small: Boolean): View {
        val m = CopperCards.shownMark(e.mark, fresh)
        val color = CopperCards.markColor(m, quiet)
        return LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setPadding(0, dp(if (small) 3 else 5), 0, 0)
            addView(text(CopperCards.markGlyph(m), if (small) 12f else 13f, color), LinearLayout.LayoutParams(dp(16), -2))
            addView(text(CopperCards.day(e.date), if (small) 12f else 13f, if (m.isEmpty()) quiet else color).apply { setPadding(0, 0, dp(8), 0) })
            addView(text(e.title, if (small) 13f else 14f, if (m == "late") color else bright).apply {
                if (small) { maxLines = 1; ellipsize = TextUtils.TruncateAt.END }
            }, LinearLayout.LayoutParams(0, -2, 1f))
        }
    }

    /** Swipe left: not for me; right: dive in. */
    @SuppressLint("ClickableViewAccessibility")
    private fun swipeable(it: Item, v: View): View {
        var x0 = 0f
        var y0 = 0f
        var sliding = false
        v.setOnTouchListener { _, e ->
            when (e.actionMasked) {
                MotionEvent.ACTION_DOWN -> { x0 = e.rawX; y0 = e.rawY; sliding = false; false }
                MotionEvent.ACTION_MOVE -> {
                    val dx = e.rawX - x0
                    if (!sliding && abs(dx) > dp(16) && abs(dx) > 2 * abs(e.rawY - y0)) {
                        sliding = true
                        v.parent.requestDisallowInterceptTouchEvent(true)
                    }
                    if (sliding) { v.translationX = dx; v.alpha = 1f - minOf(0.6f, abs(dx) / v.width) }
                    sliding
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    if (!sliding) return@setOnTouchListener false
                    val dx = e.rawX - x0
                    v.animate().translationX(0f).alpha(1f).setDuration(150).start()
                    if (dx < -v.width * 0.35f) notForMe(it) else if (dx > v.width * 0.35f) dive(it)
                    sliding = false
                    true
                }
                else -> false
            }
        }
        return v
    }

    // ---- Actions --------------------------------------------------------------------

    private fun react(it: Item, emoji: String) {
        val id = it.msg.messageId ?: return
        try { accountService.sendConversationReaction(it.conv.accountId, it.conv.uri, emoji, id) } catch (_: Exception) {}
    }

    /** Hidden here at once; 👎 goes to @copper unless undone. */
    private fun notForMe(it: Item) {
        val id = it.msg.messageId ?: return
        put("hidden", set("hidden") + id)
        draw()
        Snackbar.make(list, "not for me: ${it.card.title}", 5000)
            .setAction("undo") { put("hidden", set("hidden") - id); draw() }
            .addCallback(object : Snackbar.Callback() {
                override fun onDismissed(s: Snackbar?, event: Int) {
                    if (event != DISMISS_EVENT_ACTION && id in set("hidden")) react(it, CopperCards.NOT_FOR_ME)
                }
            })
            .show()
    }

    private fun dive(it: Item) {
        put("seen", set("seen") + (it.msg.messageId ?: ""))
        if (it.card.isStory) {
            story = it.card.story
            storySince = readOf(it.card.story)
            view = View_.STORY
            draw()
            scroll.scrollTo(0, 0)
        } else {
            // News: its conversation, where its comments are.
            startActivity(Intent(Intent.ACTION_VIEW, ConversationPath.toUri(it.conv), this, HomeActivity::class.java))
        }
    }

    private fun readOf(story: String) = prefs.getLong("read_$story", 0)
    private fun fresh(it: Item) = it.card.updated > readOf(it.card.story) || it.card.entries.any { e -> e.found > readOf(it.card.story) }
    private fun markRead() = story?.let { prefs.edit().putLong("read_$it", System.currentTimeMillis() / 1000).apply() }

    // ---- Catch up ---------------------------------------------------------------------

    private fun deck(): List<Item> {
        val seen = set("seen")
        val off = set("off")
        return items().filter { !hidden(it) && !it.card.archived && channelOf(it) !in off && ids(it).none { id -> id in seen } && it.msg.reactions.none { r -> r.body == CopperCards.LATER && !r.isIncoming } }
    }

    private fun catchUp() {
        val left = deck()
        val it = left.firstOrNull() ?: return note("all caught up")
        list.addView(text("${left.size} to catch up · ← not for me · → dive in", 12f, quiet).apply { gravity = Gravity.CENTER; setPadding(dp(14), dp(10), dp(14), dp(4)) }, LinearLayout.LayoutParams(-1, -2))
        list.addView(swipeable(it, card(it, true)))
        list.addView(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
            addView(button("✕ not for me") { notForMe(it) })
            addView(button("later") { react(it, CopperCards.LATER); put("seen", set("seen") + (it.msg.messageId ?: "")); draw() })
            addView(button("▷ dive in", true) { dive(it) })
        }, LinearLayout.LayoutParams(-1, -2))
    }

    // ---- A story ----------------------------------------------------------------------

    private fun current(): Item? = items().firstOrNull { it.card.story == story }

    private fun storyView() {
        val it = current() ?: return note(if (loading) "loading the story…" else "this story is gone")
        val c = it.card
        title.text = c.title
        val pad = dp(14)
        fun add(v: View, top: Int = 6) = list.addView(v.apply { setPadding(pad, dp(top), pad, 0) })
        add(text("◇ " + CopperCards.originName(c.origin) + (names[channelOf(it)]?.let { n -> " · $n" } ?: "") + if (c.archived) " · archived" else "", 12f, green), 10)
        add(text(c.title, 19f, bright, true))
        add(text(CopperCards.whenLine(c) + " · updated " + CopperCards.stamp(it.msg.timestamp), 12f, quiet), 4)
        // What changed: since you read it, or this update.
        val since = storySince
        val newer = c.entries.filter { e -> since > 0 && e.found > since }.sortedByDescending { e -> e.date }
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(10), dp(8), dp(10), dp(8))
            background = GradientDrawable().apply { setColor(raised); cornerRadius = CopperPalette.radius(context) }
            layoutParams = LinearLayout.LayoutParams(-1, -2).apply { setMargins(pad, dp(10), pad, 0) }
        }
        if (since > 0) {
            box.addView(text(if (newer.isEmpty()) "Nothing new since you read it" else "Since you read it · ${newer.size} new", 12f, bright, true))
            for (e in newer) box.addView(entryLine(e, true, true))
        } else {
            box.addView(text("This update", 12f, bright, true))
            for (l in c.log) box.addView(text(l, 12f, quiet).apply { setPadding(0, dp(3), 0, 0) })
        }
        list.addView(box)
        if (c.summary.isNotBlank()) add(text(c.summary, 15f, bright).apply { setLineSpacing(0f, 1.15f) }, 12)
        if (c.why.isNotBlank()) add(text("✦ ${c.why}", 13f, lavender))
        group("timeline")
        // The latest first (user, 2026-12-13).
        for (e in c.entries.sortedByDescending { e -> e.date }) {
            val fresh = if (since == 0L) e.found >= c.updated else e.found > since
            list.addView(LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(pad, 0, pad, dp(4))
                addView(entryLine(e, fresh, false))
                if (e.text.isNotBlank()) addView(text(e.text, 13f, quiet).apply { setPadding(dp(16), dp(2), 0, 0) })
                for (l in e.links) addView(linkRow(l))
            })
        }
        // The story's sources, each a row to tap.
        if (c.links.isNotEmpty()) {
            group("sources")
            list.addView(LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(pad, 0, pad, dp(4))
                for (l in c.links) addView(linkRow(l))
            })
        }
        if (c.wiki.isNotEmpty()) {
            group("look up")
            list.addView(LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(pad, 0, pad, dp(4))
                for (l in c.wiki) addView(linkRow(l))
            })
        }
        // Ask @copper: the answer comes as a comment, what it adds goes into the timeline.
        group("dive in")
        val asks = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(pad, 0, pad, 0) }
        for (row in listOf(listOf("expand", "what came before?"), listOf("other side", "correct this"))) {
            asks.addView(LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                for (a in row) addView(button(a) {
                    if (a == "correct this") { input.setText("@copper correct this: "); input.setSelection(input.text.length); input.requestFocus() }
                    else send(it, "@copper $a")
                })
            })
        }
        list.addView(asks)
        val all = ids(it).flatMap { id -> comments[id].orEmpty() }.sortedBy { m -> m.timestamp }
        if (all.isEmpty()) note("no comments yet")
        for (m in all) {
            val sub = CopperCards.parse((m as TextMessage).body)
            val body = sub?.let { s -> "${s.title}\n${s.summary}".trim() } ?: m.body.orEmpty()
            list.addView(LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(pad, dp(8), pad, 0)
                addView(text((if (m.isIncoming) "@copper" else "you") + "  " + SimpleDateFormat("d MMM HH:mm", Locale.ENGLISH).format(Date(m.timestamp)), 12f, quiet))
                addView(text(body, 14f, bright).apply { android.text.util.Linkify.addLinks(this, android.text.util.Linkify.WEB_URLS) })
            })
        }
        // What can be done with it (archive, merge… are on the computer and in @copper's chat).
        list.addView(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setPadding(pad, dp(12), pad, 0)
            addView(button("✕ not for me") { notForMe(it); back() })
            live?.let { chat -> addView(button(if (c.archived) "unarchive" else "archive") {
                accountService.sendConversationMessage(chat.accountId, chat.uri, (if (c.archived) "unarchive " else "archive ") + c.story, null)
                Snackbar.make(list, "asked @copper to ${if (c.archived) "unarchive" else "archive"} it", Snackbar.LENGTH_SHORT).show()
            }) }
        })
    }

    private fun send(it: Item, text: String) {
        val id = it.msg.messageId ?: return
        accountService.sendConversationMessage(it.conv.accountId, it.conv.uri, text, id)
        comments.getOrPut(id) { mutableListOf() }
        Snackbar.make(list, "sent: $text · @copper answers here in a minute", Snackbar.LENGTH_SHORT).show()
        list.postDelayed({ reloadComments(it) }, 4000)
    }

    private fun sendComment() {
        val it = current() ?: return
        val t = input.text.toString().trim()
        if (t.isEmpty()) return
        input.setText("")
        send(it, t)
    }

    /** Comments again (after asking @copper), for the story shown. */
    private fun reloadComments(it: Item) {
        val account = accountService.currentAccount ?: return
        disposables.add(accountService.searchConversation(account.accountId, it.conv.uri)
            .timeout(10, TimeUnit.SECONDS, Observable.empty())
            .observeOn(DeviceUtils.uiScheduler)
            .subscribe({ r ->
                for (m in r.results) {
                    if (m !is TextMessage) continue
                    val to = m.replyToId
                    if (to.isNullOrEmpty()) {
                        // A new version of a story (what @copper added).
                        if (m.body?.contains(CopperCards.MARK) == true && found.none { f -> f.second.messageId == m.messageId }) found += it.conv to m
                        continue
                    }
                    val l = comments.getOrPut(to) { mutableListOf() }
                    if (l.none { x -> x.messageId == m.messageId }) l += m
                }
            }, {}, { if (view == View_.STORY) draw() }))
    }

    private fun dayOf(ts: Long): String {
        val d = SimpleDateFormat("yyyyMMdd", Locale.ENGLISH)
        val now = Date()
        return when (d.format(Date(ts))) {
            d.format(now) -> "today"
            d.format(Date(now.time - 86_400_000)) -> "yesterday"
            else -> SimpleDateFormat("EEE d MMM", Locale.ENGLISH).format(Date(ts))
        }
    }
}
