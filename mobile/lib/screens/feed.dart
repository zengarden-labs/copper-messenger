// Feed: the cards of @copper's channels, newest first (a story once, its newest version),
// as the desktop's Feed tab lists them. 👍 and 👎 teach the channel what to bring
// (reactions, as on the desktop); a card's comments open below it.
import 'package:flutter/material.dart';

import '../card.dart';
import '../model.dart';
import '../src/rust/api/copper.dart' as copper;
import '../theme/title.dart';
import 'chats.dart' show when;
import 'conversation.dart' show CommentsSheet, ConversationScreen;

class FeedScreen extends StatelessWidget {
  const FeedScreen({super.key, required this.model});
  final CopperModel model;

  @override
  Widget build(BuildContext context) {
    final l = model.look;
    final cards = model.feed;
    return SafeArea(
      bottom: false,
      child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        Row(children: [
          Expanded(child: CopperTitle('Feed', look: l)),
          if (model.chats.values.any((c) => c.channel))
            PopupMenuButton<Chat>(
              tooltip: 'Topics',
              icon: const Icon(Icons.list),
              itemBuilder: (context) => [
                for (final c in model.chats.values.where((c) => c.channel)) PopupMenuItem(value: c, child: Text(model.title(c))),
              ],
              onSelected: (c) => Navigator.of(context)
                  .push(MaterialPageRoute<void>(builder: (_) => ConversationScreen(model: model, chat: c))),
            ),
          const SizedBox(width: 6),
        ]),
        Expanded(
          child: cards.isEmpty
              ? Center(
                  child: Padding(
                    padding: const EdgeInsets.all(32),
                    child: Text('Nothing here yet. Your feed is made by an agent on your computer: start it in Copper there, in Feed.',
                        textAlign: TextAlign.center, style: TextStyle(color: l.quiet, fontSize: 16, height: 1.45)),
                  ),
                )
              : ListView.separated(
                  padding: const EdgeInsets.fromLTRB(12, 0, 12, 24),
                  itemCount: cards.length,
                  separatorBuilder: (_, _) => const SizedBox(height: 12),
                  itemBuilder: (context, i) => _Item(model: model, chat: cards[i].$1, message: cards[i].$2),
                ),
        ),
      ]),
    );
  }
}

class _Item extends StatelessWidget {
  const _Item({required this.model, required this.chat, required this.message});
  final CopperModel model;
  final Chat chat;
  final copper.Message message;

  @override
  Widget build(BuildContext context) {
    final l = model.look, me = model.account?.uri;
    final card = cardOf(message.text)!;
    final comments = chat.commentsOn(message).length;
    bool mine(String e) => message.reactions.any((r) => r.author == me && r.emoji == e);
    int count(String e) => message.reactions.where((r) => r.emoji == e).length;
    Widget vote(String e) => InkWell(
          onTap: () => model.react(chat, message, e).catchError((_) {}),
          child: Container(
            padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
            decoration: BoxDecoration(
              border: Border.all(color: mine(e) ? l.accent : l.hair),
            ),
            child: Text(count(e) > 0 ? '$e ${count(e)}' : e, style: TextStyle(color: l.bright, fontSize: 14)),
          ),
        );
    return Container(
      padding: const EdgeInsets.all(12),
      decoration: BoxDecoration(
        color: l.card,
      ),
      child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
        Text('${model.title(chat)} · ${when(message.timestamp)}', style: TextStyle(color: l.quiet, fontSize: 12)),
        const SizedBox(height: 6),
        CardView(card: card, look: l),
        const SizedBox(height: 8),
        Row(children: [
          vote('👍'),
          const SizedBox(width: 6),
          vote('👎'),
          const Spacer(),
          TextButton.icon(
            onPressed: () => showModalBottomSheet<void>(
              context: context,
              isScrollControlled: true,
              builder: (context) => CommentsSheet(model: model, chat: chat, card: message),
            ),
            icon: Icon(Icons.mode_comment_outlined, size: 18, color: l.accent),
            label: Text(comments == 0 ? 'Comment' : '$comments', style: TextStyle(color: l.accent)),
          ),
        ]),
      ]),
    );
  }
}
