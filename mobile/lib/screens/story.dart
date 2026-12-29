// The shelf of stories and books, a story on the whole screen (what is new first, then its
// past), and a book: one page at a time, a swipe for the next, the contents from the top.
import 'package:flutter/material.dart';

import '../card.dart';
import '../model.dart';
import '../src/rust/api/copper.dart' as copper;
import '../theme/look.dart' show titleFont;
import '../theme/palette.dart';
import '../theme/title.dart';
import 'conversation.dart' show CommentsSheet;

TextStyle _title(Look l, double size) => TextStyle(fontFamily: titleFont, color: l.bright, fontSize: size, fontWeight: FontWeight.w700, height: 1.25);

/// The newest version of a story, wherever it is.
(Chat, copper.Message, CardData)? _find(CopperModel m, String story) {
  for (final (c, x) in m.shelf) {
    final d = cardOf(x.text)!;
    if (d.story == story) return (c, x, d);
  }
  return null;
}

class ShelfScreen extends StatelessWidget {
  const ShelfScreen({super.key, required this.model});
  final CopperModel model;

  @override
  Widget build(BuildContext context) => ListenableBuilder(
        listenable: model,
        builder: (context, _) {
          final l = model.look;
          final all = [for (final (_, m) in model.shelf) cardOf(m.text)!];
          Widget row(CardData c) => ListTile(
                minTileHeight: 72,
                leading: Text(c.book ? '▤' : '◇', style: TextStyle(color: l.good, fontSize: 22)),
                title: Text(c.title, style: _title(l, 17)),
                subtitle: Text(c.book ? '${c.chapters.length} chapters · ${c.entries.length} pieces' : '${c.entries.length} events'),
                onTap: () => Navigator.of(context).push(MaterialPageRoute<void>(builder: (_) => StoryScreen(model: model, story: c.story))),
              );
          final books = all.where((c) => c.book), stories = all.where((c) => !c.book);
          return Scaffold(
            appBar: AppBar(title: const Text('Stories and books')),
            body: all.isEmpty
                ? Center(
                    child: Padding(
                    padding: const EdgeInsets.all(32),
                    child: Text('No stories yet. One starts when news develops.', textAlign: TextAlign.center, style: TextStyle(color: l.quiet, fontSize: 16)),
                  ))
                : ListView(children: [
                    if (books.isNotEmpty) groupLabel('Books', l),
                    for (final c in books) row(c),
                    if (stories.isNotEmpty) groupLabel('Stories', l),
                    for (final c in stories) row(c),
                  ]),
          );
        },
      );
}

class StoryScreen extends StatelessWidget {
  const StoryScreen({super.key, required this.model, required this.story});
  final CopperModel model;
  final String story;

  @override
  Widget build(BuildContext context) => ListenableBuilder(
        listenable: model,
        builder: (context, _) {
          final l = model.look, found = _find(model, story);
          if (found == null) {
            return Scaffold(appBar: AppBar(), body: Center(child: Text('This story is gone.', style: TextStyle(color: l.quiet, fontSize: 16))));
          }
          final (chat, message, c) = found;
          if (c.book) return BookScreen(model: model, chat: chat, message: message, card: c);
          final fresh = c.entries.reversed.where((e) => e.mark == 'new').take(1).toList();
          final past = c.entries.reversed.where((e) => !fresh.contains(e)).toList();
          return Scaffold(
            appBar: AppBar(title: const Text('Story')),
            body: ListView(padding: const EdgeInsets.fromLTRB(16, 8, 16, 32), children: [
              Text(c.title, style: _title(l, 24)),
              const SizedBox(height: 12),
              for (final e in fresh)
                Container(
                  padding: const EdgeInsets.all(12),
                  margin: const EdgeInsets.only(bottom: 12),
                  color: l.raised,
                  child: _Event(e, look: l, first: true),
                ),
              if (c.summary.isNotEmpty) Text(c.summary, style: TextStyle(color: l.foreground, fontSize: 16, height: 1.5)),
              if (past.isNotEmpty) ...[
                const SizedBox(height: 18),
                Text('Before this', style: _title(l, 18)),
                for (final e in past) Padding(padding: const EdgeInsets.only(top: 14), child: _Event(e, look: l)),
              ],
            ]),
            bottomNavigationBar: _Ask(model: model, chat: chat, message: message),
          );
        },
      );
}

/// One event of a story: a tap opens its first source.
class _Event extends StatelessWidget {
  const _Event(this.e, {required this.look, this.first = false});
  final CardEntry e;
  final Look look;
  final bool first;

  @override
  Widget build(BuildContext context) {
    final l = look;
    return InkWell(
      onTap: e.links.isEmpty ? null : () => openLink(e.links.first.url),
      child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
        Text('${first ? '★ New · ' : switch (e.mark) { 'late' => '◷ ', 'fix' => '✎ ', _ => '' }}${cardDay(e.date)}', style: TextStyle(color: first ? l.good : l.quiet, fontSize: 14)),
        const SizedBox(height: 2),
        Text(e.title, style: TextStyle(color: l.bright, fontSize: 16, fontWeight: FontWeight.w600, height: 1.35)),
        if (e.text.isNotEmpty) Text(e.text, style: TextStyle(color: l.foreground, fontSize: 16, height: 1.45)),
      ]),
    );
  }
}

/// Ask the editor about it: its comments.
class _Ask extends StatelessWidget {
  const _Ask({required this.model, required this.chat, required this.message});
  final CopperModel model;
  final Chat chat;
  final copper.Message message;

  @override
  Widget build(BuildContext context) {
    final n = chat.commentsOn(message).length;
    return SafeArea(
      child: Padding(
        padding: const EdgeInsets.fromLTRB(16, 8, 16, 8),
        child: FilledButton(
          onPressed: () => showModalBottomSheet<void>(context: context, isScrollControlled: true, builder: (_) => CommentsSheet(model: model, chat: chat, card: message)),
          child: Text(n == 0 ? 'Ask the editor about it' : 'Comments · $n'),
        ),
      ),
    );
  }
}

class BookScreen extends StatefulWidget {
  const BookScreen({super.key, required this.model, required this.chat, required this.message, required this.card});
  final CopperModel model;
  final Chat chat;
  final copper.Message message;
  final CardData card;

  @override
  State<BookScreen> createState() => _BookScreenState();
}

class _BookScreenState extends State<BookScreen> {
  final pager = PageController();

  @override
  void dispose() {
    pager.dispose();
    super.dispose();
  }

  void _contents(Look l) {
    final c = widget.card, pages = c.pages;
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      builder: (context) => SizedBox(
        height: MediaQuery.sizeOf(context).height * 0.8,
        child: ListView(padding: const EdgeInsets.symmetric(vertical: 12), children: [
          for (var i = 0; i < c.chapters.length; i++) ...[
            Padding(padding: const EdgeInsets.fromLTRB(16, 14, 16, 4), child: Text('${i + 1}. ${c.chapters[i]}', style: _title(l, 17))),
            if (!pages.any((e) => e.chapter == i + 1)) Padding(padding: const EdgeInsets.symmetric(horizontal: 16), child: Text('planned', style: TextStyle(color: l.quiet, fontSize: 15))),
            for (var n = 0; n < pages.length; n++)
              if (pages[n].chapter == i + 1)
                ListTile(
                  title: Text('${pages[n].mark == 'new' ? '★ ' : ''}${pages[n].title}'),
                  onTap: () {
                    Navigator.of(context).pop();
                    pager.jumpToPage(n);
                  },
                ),
          ],
        ]),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = widget.model.look, c = widget.card, pages = c.pages;
    return Scaffold(
      appBar: AppBar(
        title: Text(c.title),
        actions: [IconButton(tooltip: 'Contents', icon: const Icon(Icons.toc), onPressed: () => _contents(l))],
      ),
      body: PageView.builder(
        controller: pager,
        itemCount: pages.length,
        itemBuilder: (context, i) {
          final e = pages[i];
          final chapter = e.chapter > 0 && e.chapter <= c.chapters.length ? '${e.chapter}. ${c.chapters[e.chapter - 1]}' : '';
          return ListView(padding: const EdgeInsets.fromLTRB(20, 12, 20, 32), children: [
            Text(chapter, style: TextStyle(color: l.quiet, fontSize: 15)),
            const SizedBox(height: 6),
            Text(e.title, style: _title(l, 26)),
            const SizedBox(height: 14),
            Text(e.text, style: TextStyle(color: l.foreground, fontSize: 18, height: 1.6)),
            const SizedBox(height: 18),
            Text(cardDay(e.date), style: TextStyle(color: l.quiet, fontSize: 14)),
            for (final k in e.links)
              InkWell(
                onTap: () => openLink(k.url),
                child: Padding(padding: const EdgeInsets.symmetric(vertical: 8), child: Text('↗ ${k.title}', style: TextStyle(color: l.accent, fontSize: 15))),
              ),
            const SizedBox(height: 18),
            Text('${i + 1} of ${pages.length}${i + 1 < pages.length ? ' · next: ${pages[i + 1].title}' : ''}', style: TextStyle(color: l.quiet, fontSize: 14)),
          ]);
        },
      ),
      bottomNavigationBar: _Ask(model: widget.model, chat: widget.chat, message: widget.message),
    );
  }
}
