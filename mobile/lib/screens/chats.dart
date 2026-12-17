// The chat list: conversations with their last text, newest first, rows on the panel's
// fill with hairlines between them (the desktop's list).
import 'dart:io';

import 'package:flutter/material.dart';

import '../model.dart';
import '../src/rust/api/copper.dart' as copper;
import '../theme/palette.dart';
import '../theme/shape.dart';
import '../theme/title.dart';
import 'conversation.dart';
import 'feed.dart';
import 'new_chat.dart';
import 'settings.dart';

class ChatsScreen extends StatefulWidget {
  const ChatsScreen({super.key, required this.model});
  final CopperModel model;

  @override
  State<ChatsScreen> createState() => _ChatsScreenState();
}

class _ChatsScreenState extends State<ChatsScreen> {
  /// The search box's words (null: no box).
  String? query;

  CopperModel get model => widget.model;

  @override
  Widget build(BuildContext context) {
    final q = query?.trim().toLowerCase() ?? '';
    final chats = q.isEmpty
        ? model.sorted
        : model.sorted.where((c) {
            if (model.title(c).toLowerCase().contains(q)) return true;
            return c.peers.any((p) => model.name(p).toLowerCase().contains(q) || p.startsWith(q));
          }).toList();
    final l = model.look;
    void open(Widget page) => Navigator.of(context).push(MaterialPageRoute<void>(builder: (_) => page));
    return Scaffold(
      backgroundColor: l.panel,
      // The new chat button: flat in the buttons' fill, torn (the mock-up's).
      floatingActionButton: FloatingActionButton(
        tooltip: 'New chat',
        onPressed: () => open(NewChatScreen(model: model)),
        child: const Icon(Icons.add, size: 28),
      ),
      body: SafeArea(
        bottom: false,
        child: Column(children: [
          // The screen's title, torn white capitals; the settings beside it.
          Row(children: [
            Expanded(child: CopperTitle('Chats', look: l)),
            IconButton(
              tooltip: query == null ? 'Search' : 'Close search',
              icon: Icon(query == null ? Icons.search : Icons.close),
              onPressed: () => setState(() => query = query == null ? '' : null),
            ),
            if (model.chats.values.any((c) => c.channel))
              IconButton(
                tooltip: 'Feed',
                icon: const Icon(Icons.dynamic_feed_outlined),
                onPressed: () => open(FeedScreen(model: model)),
              ),
            IconButton(
              tooltip: 'Settings',
              icon: const Icon(Icons.tune),
              onPressed: () => open(SettingsScreen(model: model)),
            ),
            const SizedBox(width: 6),
          ]),
          if (query != null)
            Padding(
              padding: const EdgeInsets.fromLTRB(14, 0, 14, 8),
              child: TextField(
                autofocus: true,
                decoration: const InputDecoration(hintText: 'Search chats', prefixIcon: Icon(Icons.search)),
                onChanged: (v) => setState(() => query = v),
              ),
            ),
          Expanded(
            child: chats.isEmpty && model.requests.isEmpty
                ? Center(child: Text(q.isEmpty ? 'No conversations yet: + starts one' : 'No chat matches', style: TextStyle(color: l.quiet)))
                : ListView(padding: const EdgeInsets.only(bottom: 88), children: [
                    if (model.requests.isNotEmpty) ...[
                      _head('Requests', l),
                      for (final r in model.requests) _RequestRow(model: model, request: r),
                      if (chats.isNotEmpty) _head('Chats', l),
                    ],
                    for (final c in chats)
                      Builder(builder: (context) {
                        final title = model.title(c);
                        final last = c.last;
                        // The mock-up's rows: two lines beside a 56 px avatar, its copper rim; rows
                        // of 72 px, 16 between avatars (half the 32 they had, Diego 2026-12-17). The
                        // tile does not grow for its leading: the minimum height sets the row.
                        return ListTile(
                          contentPadding: const EdgeInsets.fromLTRB(14, 3, 16, 3),
                          minVerticalPadding: 4,
                          minTileHeight: 66,
                          leading: Initial(title, model: model, size: 56, seedKey: c.peers.length == 1 ? c.peers.first : c.id,
                              // Verdigris while it has unread messages (the mock-up's).
                              rim: c.unread > 0 ? l.verdigris : l.rim),
                          title: Text(title,
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: TextStyle(fontSize: 17, fontWeight: FontWeight.w700, color: l.bright)),
                          subtitle: c.composing
                              ? Text('typing…', style: TextStyle(fontSize: 15, color: l.accent))
                              : last == null
                                  ? null
                                  : Text(preview(last), maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(fontSize: 15)),
                          trailing: last == null
                              ? null
                              : Column(
                                  mainAxisAlignment: MainAxisAlignment.center,
                                  crossAxisAlignment: CrossAxisAlignment.end,
                                  children: [
                                    Text(when(last.timestamp),
                                        style: TextStyle(color: c.unread > 0 ? l.accent : null)),
                                    if (c.unread > 0 || model.isMuted(c.id)) ...[
                                      const SizedBox(height: 4),
                                      Row(mainAxisSize: MainAxisSize.min, children: [
                                        if (model.isMuted(c.id))
                                          Icon(Icons.notifications_off_outlined, size: 16, color: l.quiet),
                                        if (c.unread > 0) ...[const SizedBox(width: 4), _Count(c.unread, l)],
                                      ]),
                                    ],
                                  ],
                                ),
                          onTap: () => open(ConversationScreen(model: model, chat: c)),
                        );
                      }),
                  ]),
          ),
        ]),
      ),
    );
  }

  Widget _head(String t, Look l) => Padding(
        padding: const EdgeInsets.fromLTRB(18, 14, 16, 6),
        child: Text(t.toUpperCase(), style: TextStyle(color: l.quiet, fontSize: 12, fontWeight: FontWeight.w700, letterSpacing: 1.2)),
      );
}

/// Someone asking to talk: their name (or the group's title), Accept and Decline.
class _RequestRow extends StatelessWidget {
  const _RequestRow({required this.model, required this.request});
  final CopperModel model;
  final copper.Request request;

  @override
  Widget build(BuildContext context) {
    final l = model.look;
    final who = model.name(request.from);
    final group = request.group;
    return Container(
      color: l.panel,
      padding: const EdgeInsets.fromLTRB(16, 12, 16, 12),
      child: Row(children: [
        Initial(group && request.title.isNotEmpty ? request.title : who, model: model, seedKey: group ? request.conversation : request.from),
        const SizedBox(width: 16),
        Expanded(
          child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
            Text(group && request.title.isNotEmpty ? request.title : who,
                style: TextStyle(color: l.bright, fontSize: 15), maxLines: 1, overflow: TextOverflow.ellipsis),
            Text(group ? 'invited by $who' : 'wants to talk', style: TextStyle(color: l.quiet, fontSize: 13)),
          ]),
        ),
        TextButton(
          onPressed: () => model.answer(request, false),
          child: Text('Decline', style: TextStyle(color: l.quiet)),
        ),
        const SizedBox(width: 4),
        FilledButton(onPressed: () => model.answer(request, true), child: const Text('Accept')),
      ]),
    );
  }
}

/// An avatar: their picture (or a name's first letter) in the app's shape (slanted and torn by [seedKey],
/// or round), on a colour of the palette; [rim] a 1 px line round it (the chat list's).
class Initial extends StatelessWidget {
  const Initial(this.name, {super.key, required this.model, this.size = 40, this.seedKey, this.rim});
  final String name;
  final CopperModel model;
  final double size;

  /// What the tear is drawn from (a contact's Jami id, a conversation's id); the name else.
  final String? seedKey;
  final Color? rim;

  /// Copper's palette in its vivid grade (the mock-up's): an initial's ground by its seed.
  static const _grounds = [0xffd8743a, 0xff2fa68c, 0xff4b84e8, 0xff7b5cc4, 0xffc99a2e, 0xffb5532a];

  @override
  Widget build(BuildContext context) {
    final l = model.look;
    final seed = seedOf(seedKey ?? name);
    final copper = l.p.name == Palette.copper;
    final ground = copper ? Color(_grounds[seed % _grounds.length]) : l.raised;
    final photo = seedKey == null ? null : model.photos[seedKey];
    final letter = Text(name.isEmpty ? '?' : name.characters.first.toUpperCase(),
        style: TextStyle(color: copper ? Colors.white : l.accent, fontWeight: FontWeight.w700, fontSize: size * 0.42));
    return ShapedAvatar(
      seed: seed,
      slanted: l.slanted,
      size: size,
      fill: ground,
      ink: l.ink,
      rim: rim,
      // Their own picture when their profile has one, filling the shape; else the initial.
      child: photo != null
          ? SizedBox.expand(
              child: Image.file(File(photo), fit: BoxFit.cover, gaplessPlayback: true, errorBuilder: (_, _, _) => letter))
          : letter,
    );
  }
}

/// The desktop's times: 24-hour today, the date before.
String when(int seconds) {
  final t = DateTime.fromMillisecondsSinceEpoch(seconds * 1000);
  final now = DateTime.now();
  String two(int n) => n.toString().padLeft(2, '0');
  if (t.year == now.year && t.month == now.month && t.day == now.day) return '${two(t.hour)}:${two(t.minute)}';
  const months = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
  return '${t.day} ${months[t.month - 1]}';
}

/// A chat's unread messages: the count on the accent.
class _Count extends StatelessWidget {
  const _Count(this.n, this.l);
  final int n;
  final Look l;

  @override
  Widget build(BuildContext context) {
    return Container(
      constraints: const BoxConstraints(minWidth: 22),
      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
      decoration: BoxDecoration(color: l.accent, borderRadius: BorderRadius.circular(11)),
      child: Text(n > 99 ? '99+' : '$n',
          textAlign: TextAlign.center,
          style: TextStyle(color: l.background, fontSize: 12, fontWeight: FontWeight.w700)),
    );
  }
}
