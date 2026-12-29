// Feed: one timeline, newest first (news, pills, new ground, and stories when they move),
// as the desktop shows it. Swipe a card left for "not for me", right to dive in. The shelf
// of stories and books, and the newsroom, open from the top.
import 'package:flutter/material.dart';

import '../card.dart';
import '../model.dart';
import '../src/rust/api/copper.dart' as copper;
import '../theme/title.dart';
import 'chats.dart' show when;
import 'conversation.dart' show CommentsSheet;
import 'newsroom.dart';
import 'story.dart';

/// A card's comments, or the story's own screen.
void diveIn(BuildContext context, CopperModel model, Chat chat, copper.Message message) {
  final c = cardOf(message.text);
  if (c != null && c.story.isNotEmpty) {
    Navigator.of(context).push(MaterialPageRoute<void>(builder: (_) => StoryScreen(model: model, story: c.story)));
    return;
  }
  showModalBottomSheet<void>(context: context, isScrollControlled: true, builder: (_) => CommentsSheet(model: model, chat: chat, card: message));
}

class FeedScreen extends StatelessWidget {
  const FeedScreen({super.key, required this.model});
  final CopperModel model;

  @override
  Widget build(BuildContext context) {
    final l = model.look, cards = model.feed;
    final topics = model.chats.values.where((c) => c.channel).toList();
    void open(Widget screen) => Navigator.of(context).push(MaterialPageRoute<void>(builder: (_) => screen));
    return SafeArea(
      bottom: false,
      child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        Row(children: [
          Expanded(child: CopperTitle('Feed', look: l)),
          IconButton(tooltip: 'Stories and books', icon: const Icon(Icons.auto_stories_outlined), onPressed: () => open(ShelfScreen(model: model))),
          IconButton(tooltip: 'Newsroom', icon: const Icon(Icons.edit_note), onPressed: () => open(NewsroomScreen(model: model))),
          const SizedBox(width: 6),
        ]),
        if (topics.length > 1)
          SizedBox(
            height: 48,
            child: ListView(scrollDirection: Axis.horizontal, padding: const EdgeInsets.fromLTRB(12, 0, 12, 8), children: [
              for (final c in topics)
                Padding(
                  padding: const EdgeInsets.only(right: 8),
                  child: Choice(model.title(c), look: l, on: !model.feedOff.contains(c.id), onTap: () => model.feedFilter(c.id)),
                ),
            ]),
          ),
        Expanded(
          child: cards.isEmpty
              ? Center(
                  child: Padding(
                    padding: const EdgeInsets.all(32),
                    child: Text(
                        topics.isNotEmpty && topics.every((c) => model.feedOff.contains(c.id))
                            ? 'All topics are off.'
                            : topics.isNotEmpty
                                ? 'Nothing here yet. The first cards arrive when your editor has read something worth your time.'
                                : 'Nothing here yet. Your feed is made by an editor on your computer: start it in Copper there, in Feed.',
                        textAlign: TextAlign.center,
                        style: TextStyle(color: l.quiet, fontSize: 16, height: 1.45)),
                  ),
                )
              : ListView.separated(
                  padding: const EdgeInsets.fromLTRB(12, 0, 12, 24),
                  itemCount: cards.length,
                  separatorBuilder: (_, _) => const SizedBox(height: 12),
                  itemBuilder: (context, i) => _Item(key: ValueKey(cards[i].$2.id), model: model, chat: cards[i].$1, message: cards[i].$2),
                ),
        ),
      ]),
    );
  }
}

class _Item extends StatelessWidget {
  const _Item({super.key, required this.model, required this.chat, required this.message});
  final CopperModel model;
  final Chat chat;
  final copper.Message message;

  @override
  Widget build(BuildContext context) {
    final l = model.look, me = model.account?.uri;
    final card = cardOf(message.text)!;
    final comments = chat.commentsOn(message).length;
    final liked = message.reactions.any((r) => r.author == me && r.emoji == '👍');
    void away() {
      model.react(chat, message, '👎').catchError((_) {});
      ScaffoldMessenger.of(context)
        ..clearSnackBars()
        ..showSnackBar(SnackBar(
          content: const Text('Put away: less like this'),
          persist: false,
          duration: const Duration(seconds: 4),
          action: SnackBarAction(label: 'Undo', textColor: l.accent, onPressed: () => model.react(chat, _now() ?? message, '👎').catchError((_) {})),
        ));
    }

    return Dismissible(
      key: ValueKey('swipe-${message.id}'),
      background: _behind(l.accent, l.background, Alignment.centerLeft, Icons.arrow_forward, 'Dive in'),
      secondaryBackground: _behind(l.raised, l.foreground, Alignment.centerRight, Icons.close, 'Not for me'),
      confirmDismiss: (d) async {
        d == DismissDirection.startToEnd ? diveIn(context, model, chat, message) : away();
        // The list takes it out itself once the reaction is there.
        return false;
      },
      child: Container(
        padding: const EdgeInsets.all(12),
        color: l.card,
        child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
          Text('${chat.channel ? '${model.title(chat)} · ' : ''}${when(message.timestamp)}', style: TextStyle(color: l.quiet, fontSize: 13)),
          const SizedBox(height: 6),
          card.story.isEmpty
              ? CardView(card: card, look: l)
              : InkWell(onTap: () => diveIn(context, model, chat, message), child: IgnorePointer(child: CardView(card: card, look: l))),
          const SizedBox(height: 4),
          Row(children: [
            IconButton(
              tooltip: 'More like this',
              icon: Icon(liked ? Icons.thumb_up : Icons.thumb_up_outlined, size: 20, color: liked ? l.accent : l.quiet),
              onPressed: () => model.react(chat, message, '👍').catchError((_) {}),
            ),
            TextButton(onPressed: away, child: Text('Not for me', style: TextStyle(color: l.quiet))),
            const Spacer(),
            TextButton(
              onPressed: () => diveIn(context, model, chat, message),
              child: Text(comments == 0 ? 'Dive in' : 'Dive in · $comments', style: TextStyle(color: l.accent)),
            ),
          ]),
        ]),
      ),
    );
  }

  /// The message as it is now, with the reactions it got.
  copper.Message? _now() => chat.messages.where((m) => m.id == message.id).firstOrNull;

  Widget _behind(Color color, Color ink, Alignment at, IconData icon, String label) => Container(
        color: color,
        alignment: at,
        padding: const EdgeInsets.symmetric(horizontal: 20),
        child: Row(mainAxisSize: MainAxisSize.min, children: [Icon(icon, color: ink), const SizedBox(width: 8), Text(label, style: TextStyle(color: ink, fontSize: 16))]),
      );
}
