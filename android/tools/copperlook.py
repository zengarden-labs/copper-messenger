#!/usr/bin/env python3
"""The phone's Copper look and its quieter notifications (discussion
2026-12-12-phone-shapes, the user's answers of 2026-12-12; notifications: user, 2026-12-13).

Hooks the overlay's classes into Jami Android:

- CopperShape: every avatar slanted and torn (or round), with a rim in the edge's colours
  in the chat list; message bubbles torn, yours with the ink shadow; a "shape" row in
  Settings (slanted or round);
- CopperTitle: the home screen's torn title above the search bar;
- CopperBar: the new chat button over the list (the search bar's + goes);
- CopperEdge: the copper wire around the screen flashes for a message notified, a message
  sent, a call, a voice message being recorded;
- CopperQuiet: @copper's cards notify only for a followed story's new article (at most
  every three days); the conversation's menu mutes or unmutes a chat.

Run after look.py and cards.py. Usage: copperlook.py <jami-android work dir>
"""
import sys
from pathlib import Path


def edit(path: Path, old: str, new: str, count: int = 1):
    s = path.read_text()
    if new in s and old not in s:
        return
    assert s.count(old) == count, (str(path), s.count(old), old[:80])
    path.write_text(s.replace(old, new))


def main():
    work = Path(sys.argv[1])
    java = work / "app/src/main/java/cx/ring"
    res = work / "app/src/main/res"

    # Avatars in the app's shape, everywhere an AvatarView draws one.
    edit(java / "views/AvatarView.kt",
         "    override fun onDraw(canvas: Canvas) {\n        avatarDrawable?.draw(canvas)\n    }\n",
         "    override fun onDraw(canvas: Canvas) {\n"
         "        // copper: slanted and torn (or round), with the list's rim.\n"
         "        if (!cx.ring.copper.CopperShape.drawAvatar(this, canvas, avatarDrawable)) avatarDrawable?.draw(canvas)\n"
         "    }\n")

    # Bubbles: after Jami chose a bubble's background, the Copper shape replaces it.
    adapter = java / "adapters/ConversationAdapter.kt"
    edit(adapter,
         "            isDeleted = isDeleted,\n            isIncoming = interaction.isIncoming\n        )\n\n        // Manage long press.\n",
         "            isDeleted = isDeleted,\n            isIncoming = interaction.isIncoming\n        )\n"
         "        cx.ring.copper.CopperShape.bubble(messageBubble, interaction, isReplying, isDeleted)\n\n"
         "        // Manage long press.\n")

    # Notifications: @copper's cards only when worth it; the edge shows a message notified.
    notif = java / "services/NotificationServiceImpl.kt"
    edit(notif,
         '        Log.w(TAG, "showTextNotification " + conversation.accountId + " " + conversation.uri)\n',
         "        // copper: news and stories wait in the Feed; only a followed story's new article\n"
         "        // notifies, now and then (CopperQuiet).\n"
         "        if (!cx.ring.copper.CopperQuiet.allow(mContext, conversation, texts)) {\n"
         "            texts.values.forEach { it.isNotified = true }\n"
         "            return\n"
         "        }\n"
         "        cx.ring.copper.CopperEdge.messageArrived()\n"
         '        Log.w(TAG, "showTextNotification " + conversation.accountId + " " + conversation.uri)\n')
    edit(notif,
         "    override fun handleCallNotification(conference: Conference, remove: Boolean, startScreenshare: Boolean): Completable {\n",
         "    override fun handleCallNotification(conference: Conference, remove: Boolean, startScreenshare: Boolean): Completable {\n"
         "        cx.ring.copper.CopperEdge.call(!remove) // copper: blue round the screen during a call\n")

    # Sent and recording.
    conv = java / "fragments/ConversationFragment.kt"
    edit(conv,
         "        presenter.sendTextMessage(message, replyingTo ?: currentThreadRoot())\n        clearMsgEdit()\n",
         "        presenter.sendTextMessage(message, replyingTo ?: currentThreadRoot())\n"
         "        if (message.isNotBlank()) cx.ring.copper.CopperEdge.sent()\n"
         "        clearMsgEdit()\n")
    rec = java / "fragments/InlineAudioRecorder.kt"
    edit(rec,
         "    private fun showOverlay() {\n",
         "    private fun showOverlay() {\n        cx.ring.copper.CopperEdge.recording(true) // copper: the edge pulses red\n")
    edit(rec,
         "    private fun hideOverlay() {\n",
         "    private fun hideOverlay() {\n        cx.ring.copper.CopperEdge.recording(false)\n")

    # Mute or unmute a chat from its menu.
    edit(res / "menu/conversation_actions.xml",
         '    <item\n        android:id="@+id/conv_search"',
         '    <item\n        android:id="@+id/conv_action_copper_mute"\n        android:icon="@drawable/copper_ic_bell_off"\n'
         '        android:title="@string/copper_mute"\n        app:showAsAction="never" />\n\n'
         '    <item\n        android:id="@+id/conv_search"')
    edit(work / "libjamiclient/src/main/kotlin/net/jami/conversation/ConversationPresenter.kt",
         "    private var mConversation: Conversation? = null\n",
         "    private var mConversation: Conversation? = null\n"
         "    /** copper: the conversation shown (its menu mutes it). */\n"
         "    val copperConversation: Conversation? get() = mConversation\n")
    edit(conv,
         "            val canCall = currentBottomView == binding?.cvMessageInput && presenter.canCall()\n",
         "            cx.ring.copper.CopperQuiet.prepareMenu(menu, presenter.copperConversation)\n"
         "            val canCall = currentBottomView == binding?.cvMessageInput && presenter.canCall()\n")
    edit(conv,
         "                R.id.conv_action_peer_services -> showPeerServicesBottomSheet()\n",
         "                R.id.conv_action_peer_services -> showPeerServicesBottomSheet()\n"
         "                R.id.conv_action_copper_mute -> {\n"
         "                    cx.ring.copper.CopperQuiet.toggle(requireView(), presenter.copperConversation, item)\n"
         "                }\n")

    # The conversation's header: a larger avatar (46dp high, the mock-up's 38px; 56dp wide for the slant), in the app's shape.
    edit(res / "layout/frag_conversation.xml",
         '                android:id="@+id/conversation_avatar"\n'
         '                android:layout_width="36dp"\n'
         '                android:layout_height="36dp"\n',
         '                android:id="@+id/conversation_avatar"\n'
         '                android:layout_width="56dp"\n'
         '                android:layout_height="46dp"\n')
    edit(conv,
         "            conversationAvatar.setImageDrawable(img)\n",
         "            cx.ring.copper.CopperShape.header(conversationAvatar, img, conversation.uri.uri)\n")

    # Home: the torn title above the search bar, the new chat button over the list.
    home = res / "layout/frag_home.xml"
    edit(home,
         "            <!-- Search bar to search for a swarm or for new contacts -->\n",
         "            <!-- copper: the screen's title, torn white capitals (CopperTitle). -->\n"
         "            <cx.ring.copper.CopperTitle\n"
         '                android:id="@+id/copper_title"\n'
         '                android:layout_width="match_parent"\n'
         '                android:layout_height="wrap_content"\n'
         '                android:text="Chats" />\n\n'
         "            <!-- Search bar to search for a swarm or for new contacts -->\n")
    edit(work / "app/src/main/java/cx/ring/fragments/HomeFragment.kt",
         "        ), if (conversationFilter.value == ConversationFilter.Contacts) 2 else 0) { cx.ring.copper.CopperBar.clickNavigation(searchBar) }\n",
         "        ), if (conversationFilter.value == ConversationFilter.Contacts) 2 else 0, onNew = { expandSearchActionView() }) { cx.ring.copper.CopperBar.clickNavigation(searchBar) }\n")
    menu = res / "menu/smartlist_menu.xml"
    edit(menu,
         '<item\n        android:id="@+id/copper_new"\n',
         '<item\n        android:id="@+id/copper_new"\n        android:visible="false"\n')

    # Settings: the shape, under the theme.
    settings = res / "layout/frag_settings.xml"
    s = settings.read_text()
    if "copper_shape_row" not in s:
        i = s.index('android:id="@+id/copper_palette_row"')
        j = s.index("</RelativeLayout>", i) + len("</RelativeLayout>\n")
        row = ('\n            <RelativeLayout\n'
               '                android:id="@+id/copper_shape_row"\n'
               '                android:layout_width="match_parent"\n'
               '                android:layout_height="wrap_content"\n'
               '                android:padding="@dimen/padding_large"\n'
               '                android:background="?attr/selectableItemBackground"\n'
               '                style="@style/CustomRelativeLayout">\n\n'
               '                <ImageView\n'
               '                    android:id="@+id/copper_shape_image"\n'
               '                    android:layout_width="wrap_content"\n'
               '                    android:layout_height="wrap_content"\n'
               '                    android:layout_alignParentStart="true"\n'
               '                    android:layout_centerVertical="true"\n'
               '                    android:contentDescription="@string/copper_shape"\n'
               '                    android:src="@drawable/copper_ic_crop"\n'
               '                    app:tint="?attr/jc_copper_bright"\n'
               '                    android:layout_marginEnd="16dp"/>\n\n'
               '                <TextView\n'
               '                    android:id="@+id/copper_shape_title"\n'
               '                    style="@style/ListPrimary"\n'
               '                    android:layout_width="match_parent"\n'
               '                    android:layout_height="wrap_content"\n'
               '                    android:text="@string/copper_shape"\n'
               '                    android:layout_toEndOf="@id/copper_shape_image" />\n\n'
               '                <TextView\n'
               '                    android:id="@+id/copper_shape_value"\n'
               '                    style="@style/ListSecondary"\n'
               '                    android:layout_width="match_parent"\n'
               '                    android:layout_height="wrap_content"\n'
               '                    android:layout_toEndOf="@id/copper_shape_image"\n'
               '                    android:layout_below="@id/copper_shape_title" />\n'
               '            </RelativeLayout>\n')
        settings.write_text(s[:j] + row + s[j:])
    edit(java / "settings/SettingsFragment.kt",
         "            cx.ring.copper.CopperPalette.bindRow(requireActivity(), copperPaletteRow, copperPaletteValue)\n",
         "            cx.ring.copper.CopperPalette.bindRow(requireActivity(), copperPaletteRow, copperPaletteValue)\n"
         "            cx.ring.copper.CopperPalette.bindShapeRow(requireActivity(), copperShapeRow, copperShapeValue)\n")
    print("copper look: shapes, edge, title, quiet notifications")


if __name__ == "__main__":
    main()
