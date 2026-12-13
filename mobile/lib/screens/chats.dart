// The chat list: conversations with their last text, newest first, rows on the panel's
// fill with hairlines between them (the desktop's list).
import 'package:flutter/material.dart';

import '../model.dart';
import '../src/rust/api/copper.dart' as copper;
import 'conversation.dart';
import 'new_chat.dart';
import 'settings.dart';

class ChatsScreen extends StatelessWidget {
  const ChatsScreen({super.key, required this.model});
  final CopperModel model;

  @override
  Widget build(BuildContext context) {
    final chats = model.sorted;
    final l = model.look;
    return Scaffold(
      backgroundColor: l.panel,
      appBar: AppBar(
        title: Text(model.username.isNotEmpty ? model.username : 'Chats'),
        actions: [
          IconButton(
            tooltip: 'New chat',
            icon: const Icon(Icons.add),
            onPressed: () => Navigator.of(context)
                .push(MaterialPageRoute<void>(builder: (_) => NewChatScreen(model: model))),
          ),
          IconButton(
            tooltip: 'Settings',
            icon: const Icon(Icons.tune),
            onPressed: () => Navigator.of(context)
                .push(MaterialPageRoute<void>(builder: (_) => SettingsScreen(model: model))),
          ),
        ],
      ),
      body: chats.isEmpty && model.requests.isEmpty
          ? Center(child: Text('No conversations yet: + starts one', style: TextStyle(color: l.quiet)))
          : ListView(children: [
              if (model.requests.isNotEmpty) ...[
                Padding(
                  padding: const EdgeInsets.fromLTRB(16, 14, 16, 6),
                  child: Text('REQUESTS', style: TextStyle(color: l.quiet, fontSize: 12, letterSpacing: 1)),
                ),
                for (final r in model.requests) ...[_RequestRow(model: model, request: r), const Divider()],
                if (chats.isNotEmpty)
                  Padding(
                    padding: const EdgeInsets.fromLTRB(16, 14, 16, 6),
                    child: Text('CHATS', style: TextStyle(color: l.quiet, fontSize: 12, letterSpacing: 1)),
                  ),
              ],
              for (final (i, c) in chats.indexed) ...[
                if (i > 0) const Divider(),
                Builder(builder: (context) {
                  final title = model.title(c);
                  final last = c.last;
                  return ListTile(
                    leading: Initial(title, model: model),
                    title: Text(title, maxLines: 1, overflow: TextOverflow.ellipsis),
                    subtitle: last == null ? null : Text(preview(last), maxLines: 1, overflow: TextOverflow.ellipsis),
                    trailing: last == null ? null : Text(when(last.timestamp)),
                    onTap: () => Navigator.of(context).push(MaterialPageRoute<void>(
                        builder: (_) => ConversationScreen(model: model, chat: c))),
                  );
                }),
              ],
            ]),
    );
  }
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
        Initial(group && request.title.isNotEmpty ? request.title : who, model: model),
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

/// A name's first letter in a square (round with rounded corners), the accent on raised.
class Initial extends StatelessWidget {
  const Initial(this.name, {super.key, required this.model, this.size = 40});
  final String name;
  final CopperModel model;
  final double size;

  @override
  Widget build(BuildContext context) {
    final l = model.look;
    return Container(
      width: size,
      height: size,
      alignment: Alignment.center,
      decoration: BoxDecoration(
        color: l.raised,
        borderRadius: BorderRadius.circular(l.rounded ? size / 2 : 0),
      ),
      child: Text(name.isEmpty ? '?' : name.characters.first.toUpperCase(),
          style: TextStyle(color: l.accent, fontWeight: FontWeight.w500, fontSize: size * 0.45)),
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
