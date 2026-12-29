// The chat list: people, groups and agents with their last text, newest first.
import 'dart:io';

import 'package:flutter/material.dart';

import '../model.dart';
import '../src/rust/api/copper.dart' as copper;
import '../theme/palette.dart' show Look;
import '../theme/shape.dart';
import '../theme/title.dart';
import 'conversation.dart';
import 'new_chat.dart';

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
      backgroundColor: l.background,
      floatingActionButton: FloatingActionButton(
        tooltip: 'New chat',
        onPressed: () => open(NewChatScreen(model: model)),
        child: const Icon(Icons.add, size: 28),
      ),
      body: SafeArea(
        bottom: false,
        child: Column(children: [
          Row(children: [
            Expanded(child: CopperTitle('Chats', look: l)),
            IconButton(
              tooltip: query == null ? 'Search' : 'Close search',
              icon: Icon(query == null ? Icons.search : Icons.close),
              onPressed: () => setState(() => query = query == null ? '' : null),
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
                ? Center(child: Text(q.isEmpty ? 'No chats yet. + starts one' : 'No chat matches', style: TextStyle(color: l.quiet)))
                : ListView(padding: const EdgeInsets.only(bottom: 88), children: [
                    if (model.requests.isNotEmpty) ...[
                      groupLabel('Requests', l),
                      for (final r in model.requests) RequestRow(model: model, request: r),
                      if (chats.isNotEmpty) groupLabel('Recent', l),
                    ],
                    for (final c in chats)
                      Builder(builder: (context) {
                        final title = model.title(c);
                        final last = c.last;
                        return ListTile(
                          contentPadding: const EdgeInsets.fromLTRB(16, 4, 16, 4),
                          minTileHeight: 68,
                          leading: Initial(title, model: model, size: 44, seedKey: c.peers.length == 1 ? c.peers.first : c.id),
                          title: Row(children: [
                            Flexible(
                              child: Text(title,
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  style: TextStyle(fontSize: 16, fontWeight: FontWeight.w600, color: l.bright)),
                            ),
                            if (model.agentChat(c)) ...[const SizedBox(width: 8), smallChip('agent', l)],
                          ]),
                          subtitle: c.composing
                              ? Text('typing…', style: TextStyle(fontSize: 14, color: l.accent))
                              : last == null
                                  ? null
                                  : Text(preview(last), maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(fontSize: 14)),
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
}

/// Someone asking to talk: their name (or the group's title), Accept and Decline.
class RequestRow extends StatelessWidget {
  const RequestRow({super.key, required this.model, required this.request});
  final CopperModel model;
  final copper.Request request;

  @override
  Widget build(BuildContext context) {
    final l = model.look;
    final who = model.name(request.from);
    final group = request.group;
    return Container(
      color: l.card,
      margin: const EdgeInsets.only(bottom: 1),
      padding: const EdgeInsets.fromLTRB(16, 12, 16, 12),
      child: Row(children: [
        Initial(group && request.title.isNotEmpty ? request.title : who, model: model, seedKey: group ? request.conversation : request.from),
        const SizedBox(width: 16),
        Expanded(
          child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
            Text(group && request.title.isNotEmpty ? request.title : who,
                style: TextStyle(color: l.bright, fontSize: 16, fontWeight: FontWeight.w600), maxLines: 1, overflow: TextOverflow.ellipsis),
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

/// An avatar: their picture, or a name's first letter on a colour of the theme, slanted.
class Initial extends StatelessWidget {
  const Initial(this.name, {super.key, required this.model, this.size = 40, this.seedKey});
  final String name;
  final CopperModel model;
  final double size;

  /// What the colour is drawn from (a contact's Jami id, a conversation's id); the name else.
  final String? seedKey;

  @override
  Widget build(BuildContext context) {
    final r = model.look.r;
    final grounds = [r.information, r.accent, r.good, r.attention, r.newGround];
    final ground = Color(grounds[seedOf(seedKey ?? name) % grounds.length]);
    final photo = seedKey == null ? null : model.photos[seedKey];
    final letter = Text(name.isEmpty ? '?' : name.characters.first.toUpperCase(),
        style: TextStyle(
            color: ground.computeLuminance() > 0.25 ? const Color(0xff0c0d0e) : Colors.white, fontWeight: FontWeight.w600, fontSize: size * 0.42));
    return ShapedAvatar(
      size: size,
      fill: ground,
      child: photo != null
          ? SizedBox.expand(
              child: Image.file(File(photo), fit: BoxFit.cover, gaplessPlayback: true, errorBuilder: (_, _, _) => Center(child: letter)))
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
      decoration: BoxDecoration(color: l.fill),
      child: Text(n > 99 ? '99+' : '$n',
          textAlign: TextAlign.center,
          style: TextStyle(color: l.onFill, fontSize: 12, fontWeight: FontWeight.w600)),
    );
  }
}
