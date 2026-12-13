/*
 * copper: cards on the phone, as the desktop shows them (discussion 2026-12-03-feed; user,
 * 2026-12-03: "like X posts, with expandable comments").
 *
 * A card is a text message whose last line starts with "⟦copper⟧" and then the card as
 * JSON (crates/copper/src/feed/mod.rs): @copper's posts and stories in a channel, its drafts
 * and recipe changes, the cards people post in any chat. Here a card takes the whole
 * width of the conversation (Jami's event row, its own views inside): its author, the
 * source, the title, a picture, the text, why it is there, a story's links, then 💬 👍 👎
 * and open. Replies to a card are its comments: their own rows are hidden, and a tap on
 * 💬 opens them under the card, with "Write a comment" (Jami's reply bar).
 *
 * android/tools/cards.py calls these from Jami's ConversationAdapter, the chat list and
 * the notifications.
 */
package cx.ring.copper

import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.text.TextUtils
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import com.bumptech.glide.Glide
import cx.ring.R
import cx.ring.utils.DeviceUtils
import cx.ring.views.AvatarDrawable
import io.reactivex.rxjava3.disposables.CompositeDisposable
import net.jami.conversation.ConversationPresenter
import net.jami.model.interaction.Interaction
import net.jami.model.interaction.TextMessage
import org.json.JSONObject
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

object CopperCards {
    const val MARK = "⟦copper⟧"
    /** Cards posted before the rename to Copper (0.6): still read. */
    const val LEGACY_MARK = "⟦joma⟧"

    private fun hasMark(body: String?) = body != null && (body.contains(MARK) || body.contains(LEGACY_MARK))
    /** Reactions @copper reads: not for me, outdated (no date found), later (in Catch up). */
    const val NOT_FOR_ME = "👎"
    const val OUTDATED = "🕰"
    const val LATER = "👀"

    class Link(val title: String, val url: String, val kind: String, val date: Long = 0)

    /** A story's timeline entry: [mark] is "new" (★), "late" (◷, found after later
     *  events), "fix" (✎ a correction) or "". Times in seconds. */
    class Entry(val date: Long, val title: String, val text: String, val links: List<Link>, val found: Long, val mark: String)

    class Card(
        val kind: String,
        val title: String,
        val url: String,
        val sourceKind: String,
        val sourceName: String,
        val image: String,
        val summary: String,
        val why: String,
        val meta: String,
        val links: List<Link>,
        val wiki: List<Link>,
        val plus: List<String>,
        val minus: List<String>,
        val channel: String,
        val asked: Boolean,
        val recipe: JSONObject?,
        /** When it happened (seconds), 0 when no source had a date. */
        val date: Long = 0,
        val undated: Boolean = false,
        /** A story's id (all its versions share it), its origin and timeline. */
        val story: String = "",
        val origin: String = "",
        val entries: List<Entry> = emptyList(),
        val log: List<String> = emptyList(),
        val updated: Long = 0,
        val archived: Boolean = false,
    ) {
        val isStory get() = kind == "story" && story.isNotEmpty()
    }

    private val parsed = HashMap<String, Card?>()
    private val openComments = mutableSetOf<String>()
    private val openText = mutableSetOf<String>()

    private fun links(a: org.json.JSONArray?): List<Link> =
        (0 until (a?.length() ?: 0)).mapNotNull { a?.optJSONObject(it) }.map { Link(it.optString("title"), it.optString("url"), it.optString("kind"), it.optLong("date")) }

    private fun entries(a: org.json.JSONArray?): List<Entry> =
        (0 until (a?.length() ?: 0)).mapNotNull { a?.optJSONObject(it) }.map {
            Entry(it.optLong("date"), it.optString("title"), it.optString("text"), links(it.optJSONArray("links")), it.optLong("found"), it.optString("mark"))
        }

    /** A day and a time, always with the day: "Dec 8 13:08" (milliseconds). */
    @JvmStatic
    fun stamp(ms: Long): String = day(ms / 1000) + " " + SimpleDateFormat("HH:mm", Locale.ENGLISH).format(Date(ms))

    /** "Dec 7", with the year when it is not this one (seconds). */
    @JvmStatic
    fun day(t: Long): String {
        if (t <= 0) return ""
        val d = Date(t * 1000)
        val same = SimpleDateFormat("yyyy", Locale.ENGLISH).let { it.format(d) == it.format(Date()) }
        return SimpleDateFormat(if (same) "MMM d" else "MMM d yyyy", Locale.ENGLISH).format(d)
    }

    /** When it happened: "Dec 8 · 3 entries, May 22–Dec 8", "Dec 7", or "no date found". */
    @JvmStatic
    fun whenLine(c: Card): String {
        if (c.isStory && c.entries.isNotEmpty()) {
            val first = c.entries.minOf { it.date }
            val last = c.entries.maxOf { it.date }
            return "${day(last)} · ${c.entries.size} ${if (c.entries.size == 1) "entry" else "entries"}" + if (first != last) ", ${day(first)}–${day(last)}" else ""
        }
        if (c.date > 0) return day(c.date)
        return if (c.undated) "no date found" else ""
    }

    /** What a story is: story, followed topic, research, week. */
    @JvmStatic
    fun originName(o: String): String = when (o) {
        "topic" -> "followed topic"
        "question" -> "research"
        "digest" -> "week"
        else -> "story"
    }

    /** The mark shown: late and fix for good, new while unread ([fresh]). */
    @JvmStatic
    fun shownMark(mark: String, fresh: Boolean): String = when {
        mark == "late" || mark == "fix" -> mark
        mark == "new" && fresh -> "new"
        else -> ""
    }

    @JvmStatic
    fun markGlyph(m: String): String = when (m) { "new" -> "★"; "late" -> "◷"; "fix" -> "✎"; else -> "·" }

    @JvmStatic
    fun markColor(m: String, quiet: Int): Int = when (m) { "new" -> 0xFFE8C26A.toInt(); "late" -> 0xFF5FC4C0.toInt(); "fix" -> 0xFFD08AC8.toInt(); else -> quiet }

    private fun strings(a: org.json.JSONArray?): List<String> = (0 until (a?.length() ?: 0)).map { a!!.optString(it) }

    /** The card a message body carries. */
    @JvmStatic
    fun parse(body: String?): Card? {
        val line = body?.lineSequence()?.lastOrNull { it.startsWith(MARK) || it.startsWith(LEGACY_MARK) } ?: return null
        return try {
            val o = JSONObject(line.removePrefix(MARK).removePrefix(LEGACY_MARK))
            val src = o.optJSONObject("source")
            Card(
                o.optString("t", "post"), o.optString("title"), o.optString("url"),
                src?.optString("kind") ?: "", src?.optString("name") ?: "",
                o.optString("image"), o.optString("summary"), o.optString("why"), o.optString("meta"),
                links(o.optJSONArray("links")), links(o.optJSONArray("wiki")),
                strings(o.optJSONArray("plus")), strings(o.optJSONArray("minus")),
                o.optString("channel"), o.optBoolean("asked"), o.optJSONObject("recipe"),
                o.optLong("date"), o.optBoolean("undated"), o.optString("story"), o.optString("origin"),
                entries(o.optJSONArray("entries")), strings(o.optJSONArray("log")), o.optLong("updated"), o.optBoolean("archived"),
            )
        } catch (e: Exception) {
            null
        }
    }

    private fun cardOf(i: Interaction): Card? {
        if (i !is TextMessage) return null
        val key = i.messageId ?: return parse(i.body)
        return parsed.getOrPut(key) { parse(i.body) }
    }

    @JvmStatic
    fun isCard(i: Interaction): Boolean = i is TextMessage && hasMark(i.body) && cardOf(i) != null

    /** A card in a few words: the chat list and the notifications. */
    @JvmStatic
    fun summary(i: Interaction): String? = text(i.body)

    /** A message body without the card's JSON (null when it is no card). */
    @JvmStatic
    fun text(body: String?): String? {
        if (!hasMark(body)) return null
        val c = parse(body) ?: return body!!.substringBefore(MARK).substringBefore(LEGACY_MARK).trim()
        return when (c.kind) {
            "draft" -> "📝 draft: ${c.title}"
            "recipe" -> "📜 recipe of ${c.channel}"
            "change" -> "♻ ${c.channel}: recipe changed"
            else -> if (c.isStory) "📚 ${c.title}" else "🗞 ${c.title}"
        }
    }

    /** A body for notifications: the card in words, or the body. */
    @JvmStatic
    fun notification(body: String?): String? = text(body) ?: body

    private fun cardIds(items: List<Interaction>): Set<String> =
        items.filter { it is TextMessage && it.body?.contains(MARK) == true && cardOf(it) != null }.mapNotNull { it.messageId }.toSet()

    /** A reply to a card: one of its comments. */
    @JvmStatic
    fun isComment(i: Interaction, items: List<Interaction>): Boolean {
        val to = i.replyToId ?: return false
        return i is TextMessage && items.any { it.messageId == to && isCard(it) }
    }

    /** Hides a comment's own row (true); shows again a row hidden before (false). */
    @JvmStatic
    fun hideRow(row: View, i: Interaction, items: List<Interaction>): Boolean {
        if (isComment(i, items)) {
            row.setTag(R.id.copper_card_hidden, true)
            row.visibility = View.GONE
            row.layoutParams = row.layoutParams?.apply { height = 0 }
            return true
        }
        if (row.getTag(R.id.copper_card_hidden) == true) {
            row.setTag(R.id.copper_card_hidden, false)
            row.visibility = View.VISIBLE
            row.layoutParams = row.layoutParams?.apply { height = ViewGroup.LayoutParams.WRAP_CONTENT }
        }
        return false
    }

    /** The card a new comment belongs to (its row redraws). */
    @JvmStatic
    fun parentOf(e: Interaction): String? = e.replyToId?.takeIf { e is TextMessage }

    // ---- Drawing ------------------------------------------------------------------

    private fun attr(ctx: Context, id: Int): Int = TypedValue().also { ctx.theme.resolveAttribute(id, it, true) }.data
    private fun dp(ctx: Context, v: Int): Int = (v * ctx.resources.displayMetrics.density).toInt()

    private fun sourceTag(kind: String): Pair<String, Int> = when (kind) {
        "youtube" -> "▶ YouTube" to 0xFFE0675A.toInt()
        "reddit" -> "● Reddit" to 0xFFF08A4B.toInt()
        "hn" -> "Y Hacker News" to 0xFFF0A030.toInt()
        "github" -> "◆ GitHub" to 0xFFB8B2A6.toInt()
        "rss", "blog" -> "✎ Blog" to 0xFF5FC4C0.toInt()
        "wikipedia" -> "W Wikipedia" to 0xFFD8D4CC.toInt()
        "story" -> "◇ Story" to 0xFF8FBF6A.toInt()
        "note" -> "¶ Note" to 0xFF5FC4C0.toInt()
        else -> "◎ Web" to 0xFFB193F7.toInt()
    }

    @JvmStatic
    fun tag(ctx: Context, kind: String): TextView {
        val (label, color) = sourceTag(kind)
        return TextView(ctx).apply {
            text = label
            setTextColor(0xFF151413.toInt())
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 11f)
            typeface = Typeface.DEFAULT_BOLD
            setPadding(dp(ctx, 6), dp(ctx, 1), dp(ctx, 6), dp(ctx, 1))
            background = GradientDrawable().apply { setColor(color); cornerRadius = CopperPalette.radius(ctx) }
        }
    }

    @JvmStatic
    fun label(ctx: Context, s: String, sizeSp: Float, color: Int, bold: Boolean = false): TextView = TextView(ctx).apply {
        text = s
        setTextColor(color)
        setTextSize(TypedValue.COMPLEX_UNIT_SP, sizeSp)
        if (bold) typeface = Typeface.DEFAULT_BOLD
    }

    /** A story's page in the Feed. */
    @JvmStatic
    fun story(ctx: Context, story: String, conversation: String? = null) {
        if (story.isEmpty()) return
        ctx.startActivity(Intent(ctx, CopperFeedActivity::class.java)
            .putExtra(CopperFeedActivity.EXTRA_STORY, story)
            .putExtra(CopperFeedActivity.EXTRA_CONVERSATION, conversation))
    }

    @JvmStatic
    fun open(ctx: Context, url: String) {
        if (!url.startsWith("http")) return
        try {
            ctx.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        } catch (_: Exception) {
        }
    }

    private fun time(ts: Long): String {
        val now = System.currentTimeMillis()
        val f = if (now - ts < 20 * 3600 * 1000L) "HH:mm" else "d MMM"
        return SimpleDateFormat(f, Locale.ENGLISH).format(Date(ts))
    }

    /** A picture in the shape of the app (slanted and torn, or round). */
    private fun shaped(ctx: Context, d: android.graphics.drawable.Drawable, key: String): android.graphics.drawable.Drawable =
        CopperShapeDrawable(ctx, CopperShape.Kind.AVATAR, 0, CopperShape.seedOf(key), inner = d)

    /** Someone's name and picture (or "you"), filled when their profile arrives. */
    private fun author(ctx: Context, i: Interaction, name: TextView, avatar: ImageView?, disposables: CompositeDisposable) {
        val contact = i.contact
        if (!i.isIncoming || contact == null) {
            name.text = "you"
            avatar?.setImageDrawable(shaped(ctx, AvatarDrawable.Builder().withName("you").withId("me").withCircleCrop(true).build(ctx), "me"))
            // Our own picture, as the account has it.
            val account = i.account?.let { cx.ring.application.JamiApplication.instance?.mAccountService?.getAccount(it) }
            if (avatar != null && account != null) disposables.add(
                AvatarDrawable.load(ctx, account).firstElement().observeOn(DeviceUtils.uiScheduler).subscribe({ avatar.setImageDrawable(shaped(ctx, it, "me")) }, {})
            )
            return
        }
        name.text = contact.uri.rawRingId.take(8)
        disposables.add(contact.profile.firstElement().observeOn(DeviceUtils.uiScheduler).subscribe({ p ->
            val n = p.displayName?.takeIf { it.isNotBlank() } ?: contact.uri.rawRingId.take(8)
            name.text = n
            avatar?.setImageDrawable(shaped(ctx,
                AvatarDrawable.Builder().withPhoto(p.avatar as? Bitmap).withName(n).withId(contact.uri.rawRingId).withCircleCrop(true).build(ctx),
                contact.uri.rawRingId))
        }, {}))
    }

    /** Fills a card's row (Jami's event row): true when [i] is a card. */
    @JvmStatic
    fun bind(
        row: View,
        i: Interaction,
        items: List<Interaction>,
        presenter: ConversationPresenter,
        disposables: CompositeDisposable,
        refresh: () -> Unit,
    ): Boolean {
        val group = row as? ViewGroup ?: return false
        val old = group.findViewWithTag<View>("copper-card")
        val card = cardOf(i)
        if (card == null) {
            if (old != null) {
                group.removeView(old)
                for (k in 0 until group.childCount) group.getChildAt(k).visibility = View.VISIBLE
            }
            return false
        }
        old?.let { group.removeView(it) }
        for (k in 0 until group.childCount) group.getChildAt(k).visibility = View.GONE
        val view = when (card.kind) {
            "draft" -> draft(row.context, i, card, presenter, disposables)
            "recipe", "change" -> change(row.context, i, card, disposables)
            else -> post(row.context, i, card, items, presenter, disposables, refresh)
        }
        view.tag = "copper-card"
        group.addView(view)
        return true
    }

    private fun frame(ctx: Context, border: Int, seed: Int = 0): LinearLayout = LinearLayout(ctx).apply {
        orientation = LinearLayout.VERTICAL
        setPadding(dp(ctx, 20), dp(ctx, 12), dp(ctx, 20), dp(ctx, 10))
        // The Copper look: a card leans 6° (slanted) or has soft corners (round).
        background = CopperShapeDrawable(ctx, CopperShape.Kind.CARD, attr(ctx, R.attr.jc_copper_raised), seed, rim = border)
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
            setMargins(dp(ctx, 10), dp(ctx, 6), dp(ctx, 10), dp(ctx, 6))
        }
    }

    private fun space(ctx: Context, h: Int) = View(ctx).apply { layoutParams = LinearLayout.LayoutParams(1, dp(ctx, h)) }

    /** The X-like post: header, title, picture, text, why, links, actions, comments. */
    private fun post(
        ctx: Context,
        i: Interaction,
        c: Card,
        items: List<Interaction>,
        presenter: ConversationPresenter,
        disposables: CompositeDisposable,
        refresh: () -> Unit,
    ): View {
        val bright = attr(ctx, R.attr.jc_copper_bright)
        val quiet = attr(ctx, R.attr.jc_copper_quiet)
        val accent = attr(ctx, R.attr.jc_copper_accent)
        val lavender = 0xFFB193F7.toInt()
        val id = i.messageId ?: ""
        val f = frame(ctx, attr(ctx, R.attr.jc_copper_hair), CopperShape.seedOf(id))
        // A story opens its page (the Feed's): every entry, its links and its sources.
        val openStory = { story(ctx, c.story, i.conversationId) }
        if (c.isStory) f.setOnClickListener { openStory() }

        // Header: who, when, where from.
        val head = LinearLayout(ctx).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        val avatar = ImageView(ctx).apply { layoutParams = LinearLayout.LayoutParams(dp(ctx, 36), dp(ctx, 36)) }
        val who = label(ctx, "", 14f, bright, true).apply { maxLines = 1; ellipsize = TextUtils.TruncateAt.END }
        author(ctx, i, who, avatar, disposables)
        val sub = listOfNotNull(
            c.sourceName.takeIf { it.isNotBlank() && !c.isStory },
            c.channel.takeIf { it.isNotBlank() },
            whenLine(c).takeIf { it.isNotBlank() }?.let { if (c.isStory || c.undated) it else "published $it" },
            (if (c.isStory) "updated " else "found ") + stamp(i.timestamp),
        ).joinToString(" · ")
        val names = LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginStart = dp(ctx, 10) }
            addView(who)
            addView(label(ctx, sub, 12f, quiet).apply { maxLines = 1; ellipsize = TextUtils.TruncateAt.END })
        }
        head.addView(avatar)
        head.addView(names)
        head.addView(tag(ctx, if (c.kind == "story") "story" else c.sourceKind))
        f.addView(head)
        if (c.isStory) f.addView(label(ctx, "◇ " + originName(c.origin) + if (c.archived) " · archived" else "", 12f, 0xFF8FBF6A.toInt()).apply { setPadding(0, dp(ctx, 8), 0, 0) })
        f.addView(space(ctx, 10))

        // Title (opens the link, or a story's page).
        f.addView(label(ctx, c.title, 17f, bright, true).apply {
            setOnClickListener { if (c.isStory) openStory() else open(ctx, c.url) }
        })

        // The picture, 16:9; a play mark on videos.
        if (c.image.startsWith("http")) {
            val box = FrameLayout(ctx).apply {
                layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(ctx, 10) }
                background = GradientDrawable().apply { cornerRadius = CopperPalette.radius(ctx); setColor(attr(ctx, R.attr.jc_copper_raised)) }
                clipToOutline = true
                setOnClickListener { open(ctx, c.url) }
            }
            val img = object : ImageView(ctx) {
                override fun onMeasure(w: Int, h: Int) {
                    val width = View.MeasureSpec.getSize(w)
                    super.onMeasure(w, View.MeasureSpec.makeMeasureSpec(width * 9 / 16, View.MeasureSpec.EXACTLY))
                }
            }.apply { scaleType = ImageView.ScaleType.CENTER_CROP }
            box.addView(img, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            if (c.sourceKind == "youtube") {
                box.addView(label(ctx, "▶", 22f, 0xFFFFFFFF.toInt()).apply {
                    gravity = Gravity.CENTER
                    background = GradientDrawable().apply { shape = GradientDrawable.OVAL; setColor(0x99000000.toInt()) }
                }, FrameLayout.LayoutParams(dp(ctx, 52), dp(ctx, 52), Gravity.CENTER))
            }
            Glide.with(ctx).load(c.image).into(img)
            f.addView(box)
        }

        // The text, a few lines until "more".
        if (c.summary.isNotBlank()) {
            val long = c.summary.length > 280
            val shown = !long || id in openText
            f.addView(label(ctx, c.summary, 15f, bright).apply {
                setPadding(0, dp(ctx, 10), 0, 0)
                setLineSpacing(0f, 1.15f)
                if (!shown) {
                    maxLines = 5
                    ellipsize = TextUtils.TruncateAt.END
                }
            })
            if (long) f.addView(label(ctx, if (shown) "less" else "more", 13f, accent).apply {
                setPadding(0, dp(ctx, 2), 0, 0)
                setOnClickListener {
                    if (!openText.remove(id)) openText.add(id)
                    refresh()
                }
            })
        }
        if (c.why.isNotBlank()) f.addView(label(ctx, "✦ ${c.why}", 13f, lavender).apply { setPadding(0, dp(ctx, 8), 0, 0) })

        // A story: what this update changed, then its last entries (the Feed shows all).
        if (c.isStory) {
            for (l in c.log.take(3)) f.addView(label(ctx, l, 12f, quiet).apply { setPadding(0, dp(ctx, 6), 0, 0) })
            for (e in c.entries.sortedByDescending { e -> e.date }.take(3)) {
                val m = shownMark(e.mark, false)
                f.addView(label(ctx, "${markGlyph(m)} ${day(e.date)}  ${e.title}", 13f, if (m.isEmpty()) bright else markColor(m, quiet)).apply {
                    setPadding(0, dp(ctx, 4), 0, 0); maxLines = 1; ellipsize = TextUtils.TruncateAt.END
                })
            }
        }
        // No source had a date: say so, and let the reader mark it as old.
        if (c.undated && c.kind == "post") f.addView(label(ctx, "no date found · mark as outdated", 12f, quiet).apply {
            setPadding(0, dp(ctx, 8), 0, 0)
            setOnClickListener { presenter.sendReaction(i, OUTDATED); text = "marked as outdated" }
        })

        // A story's sources, then the terms to look up.
        if (c.links.isNotEmpty()) {
            val list = LinearLayout(ctx).apply { orientation = LinearLayout.VERTICAL; setPadding(0, dp(ctx, 8), 0, 0) }
            for (l in c.links.take(8)) {
                list.addView(LinearLayout(ctx).apply {
                    orientation = LinearLayout.HORIZONTAL
                    gravity = Gravity.CENTER_VERTICAL
                    setPadding(0, dp(ctx, 3), 0, dp(ctx, 3))
                    addView(tag(ctx, l.kind.ifBlank { "web" }))
                    addView(label(ctx, l.title, 14f, bright).apply {
                        maxLines = 1
                        ellipsize = TextUtils.TruncateAt.END
                        setPadding(dp(ctx, 8), 0, 0, 0)
                    })
                    setOnClickListener { open(ctx, l.url) }
                })
            }
            f.addView(list)
        }
        if (c.wiki.isNotEmpty()) {
            val w = LinearLayout(ctx).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL; setPadding(0, dp(ctx, 6), 0, 0) }
            w.addView(tag(ctx, "wikipedia"))
            for (l in c.wiki.take(4)) w.addView(label(ctx, l.title, 13f, 0xFF5FC4C0.toInt()).apply {
                setPadding(dp(ctx, 8), 0, 0, 0)
                setOnClickListener { open(ctx, l.url) }
            })
            f.addView(w)
        }
        if (c.meta.isNotBlank()) f.addView(label(ctx, c.meta, 12f, quiet).apply { setPadding(0, dp(ctx, 6), 0, 0) })

        // 💬 👍 👎 ↗
        val comments = items.filter { it is TextMessage && it.replyToId == id && id.isNotEmpty() }.sortedBy { it.timestamp }
        val bar = LinearLayout(ctx).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(0, dp(ctx, 10), 0, 0)
        }
        val opened = id in openComments
        fun action(text: String, on: Boolean, click: () -> Unit) = label(ctx, text, 14f, if (on) accent else quiet).apply {
            setPadding(0, dp(ctx, 4), dp(ctx, 22), dp(ctx, 4))
            setOnClickListener { click() }
        }
        bar.addView(action("💬 ${if (comments.isEmpty()) "comment" else comments.size.toString()}", opened) {
            if (comments.isEmpty()) {
                openComments.add(id)
                presenter.startReplyTo(i)
            } else if (!openComments.remove(id)) openComments.add(id)
            refresh()
        })
        val up = action("", false) {}
        val down = action("", false) {}
        fun counts(list: List<Interaction>) {
            for ((v, e) in listOf(up to "👍", down to "👎")) {
                val n = list.count { it.body == e }
                val mine = list.any { it.body == e && !it.isIncoming }
                v.text = if (n > 0) "$e $n" else e
                v.setTextColor(if (mine) accent else quiet)
                v.setOnClickListener {
                    val r = list.firstOrNull { it.body == e && !it.isIncoming }
                    if (r != null) presenter.removeReaction(r) else presenter.sendReaction(i, e)
                }
            }
        }
        counts(i.reactions)
        disposables.add(i.reactionObservable.observeOn(DeviceUtils.uiScheduler).subscribe({ counts(it) }, {}))
        bar.addView(up)
        bar.addView(down)
        if (c.isStory) bar.addView(action("▷ open story", false) { openStory() })
        else if (c.url.startsWith("http")) bar.addView(action(if (c.sourceKind == "youtube") "↗ watch" else "↗ open", false) { open(ctx, c.url) })
        f.addView(bar)

        // The comments, under the card.
        if (opened) {
            f.addView(View(ctx).apply {
                layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(ctx, 1)).apply { topMargin = dp(ctx, 8); bottomMargin = dp(ctx, 6) }
                setBackgroundColor(attr(ctx, R.attr.jc_copper_hair))
            })
            for (cm in comments) {
                val line = LinearLayout(ctx).apply { orientation = LinearLayout.HORIZONTAL; setPadding(0, dp(ctx, 5), 0, dp(ctx, 5)) }
                val av = ImageView(ctx).apply { layoutParams = LinearLayout.LayoutParams(dp(ctx, 26), dp(ctx, 26)) }
                val name = label(ctx, "", 13f, bright, true)
                author(ctx, cm, name, av, disposables)
                val sub = parse(cm.body)
                val body = sub?.let { s -> "${s.title}\n${s.summary}".trim() } ?: cm.body.orEmpty()
                line.addView(av)
                line.addView(LinearLayout(ctx).apply {
                    orientation = LinearLayout.VERTICAL
                    layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginStart = dp(ctx, 8) }
                    addView(LinearLayout(ctx).apply {
                        orientation = LinearLayout.HORIZONTAL
                        addView(name)
                        addView(label(ctx, "  ${time(cm.timestamp)}", 12f, quiet))
                    })
                    addView(label(ctx, body, 14f, bright).apply {
                        setLineSpacing(0f, 1.1f)
                        // Links in an answer open in the browser.
                        android.text.util.Linkify.addLinks(this, android.text.util.Linkify.WEB_URLS)
                    })
                })
                f.addView(line)
            }
            f.addView(label(ctx, "Write a comment…", 14f, quiet).apply {
                setPadding(dp(ctx, 12), dp(ctx, 8), dp(ctx, 12), dp(ctx, 8))
                layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(ctx, 6) }
                background = GradientDrawable().apply { cornerRadius = CopperPalette.radius(ctx); setColor(attr(ctx, R.attr.jc_copper_raised)) }
                setOnClickListener { presenter.startReplyTo(i) }
            })
        }
        return f
    }

    /** A channel @copper proposes, with its buttons (they answer the draft). */
    private fun draft(ctx: Context, i: Interaction, c: Card, presenter: ConversationPresenter, disposables: CompositeDisposable): View {
        val bright = attr(ctx, R.attr.jc_copper_bright)
        val quiet = attr(ctx, R.attr.jc_copper_quiet)
        val lavender = 0xFFB193F7.toInt()
        val f = frame(ctx, lavender)
        val who = label(ctx, "", 13f, quiet)
        author(ctx, i, who, null, disposables)
        f.addView(who)
        if (c.summary.isNotBlank()) f.addView(label(ctx, c.summary, 15f, bright).apply { setPadding(0, dp(ctx, 6), 0, dp(ctx, 8)) })
        f.addView(label(ctx, "DRAFT CHANNEL", 11f, lavender, true))
        val r = c.recipe
        fun row(k: String, v: String) {
            if (v.isBlank()) return
            f.addView(LinearLayout(ctx).apply {
                orientation = LinearLayout.HORIZONTAL
                setPadding(0, dp(ctx, 4), 0, 0)
                addView(label(ctx, k, 13f, quiet).apply { layoutParams = LinearLayout.LayoutParams(dp(ctx, 84), ViewGroup.LayoutParams.WRAP_CONTENT) })
                addView(label(ctx, v, 14f, bright).apply { layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f) })
            })
        }
        row("name", r?.optString("name") ?: c.title)
        row("looks for", strings(r?.optJSONArray("looks_for")).joinToString("; "))
        row("skips", strings(r?.optJSONArray("skips")).joinToString("; "))
        val sources = (0 until (r?.optJSONArray("sources")?.length() ?: 0)).mapNotNull { r?.optJSONArray("sources")?.optJSONObject(it) }
            .joinToString(" · ") { "${it.optString("kind")} ${it.optString("label").ifBlank { it.optString("target") }}" }
        row("sources", sources)
        row("when", strings(r?.optJSONArray("times")).joinToString(", "))
        val buttons = LinearLayout(ctx).apply { orientation = LinearLayout.HORIZONTAL; setPadding(0, dp(ctx, 10), 0, 0) }
        fun btn(text: String, main: Boolean, click: () -> Unit) = label(ctx, text, 14f, if (main) 0xFF151413.toInt() else bright, main).apply {
            setPadding(dp(ctx, 14), dp(ctx, 7), dp(ctx, 14), dp(ctx, 7))
            layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = dp(ctx, 8) }
            background = GradientDrawable().apply { cornerRadius = CopperPalette.radius(ctx); setColor(if (main) attr(ctx, R.attr.jc_copper_accent) else attr(ctx, R.attr.jc_copper_raised)) }
            setOnClickListener { click() }
        }
        buttons.addView(btn("create", true) { presenter.sendTextMessage("create", i) })
        buttons.addView(btn("try once", false) { presenter.sendTextMessage("try", i) })
        buttons.addView(btn("change it", false) { presenter.startReplyTo(i) })
        f.addView(buttons)
        return f
    }

    /** A recipe, or what changed in it: a quiet box. */
    private fun change(ctx: Context, i: Interaction, c: Card, disposables: CompositeDisposable): View {
        val lavender = 0xFFB193F7.toInt()
        val f = frame(ctx, lavender)
        f.addView(label(ctx, if (c.kind == "recipe") "📜 recipe of ${c.channel}" else "♻ ${c.channel}: recipe changed", 13f, lavender))
        for (p in c.plus) f.addView(label(ctx, "+ $p", 13f, 0xFF8FBF6A.toInt()))
        for (m in c.minus) f.addView(label(ctx, "− $m", 13f, 0xFFE0675A.toInt()))
        return f
    }
}
