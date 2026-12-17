// A chat's info (a tap on its header): who is in it with their Jami IDs, its photos and
// files, a group's title; remove or block a contact, leave a group (each asked first).
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../model.dart';
import '../src/rust/api/copper.dart' as copper;
import '../voice.dart' show isVoice;
import 'chats.dart' show Initial, when;
import 'conversation.dart' show share, size;

class InfoScreen extends StatefulWidget {
  const InfoScreen({super.key, required this.model, required this.chat});
  final CopperModel model;
  final Chat chat;

  @override
  State<InfoScreen> createState() => _InfoScreenState();
}

class _InfoScreenState extends State<InfoScreen> {
  CopperModel get model => widget.model;
  Chat get chat => widget.chat;

  @override
  void initState() {
    super.initState();
    // Every file of the chat, not only the latest messages'.
    model.loadAll(chat);
  }

  void _say(String s) {
    if (mounted) ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(s)));
  }

  Future<bool> _sure(String title, String text, String action) async {
    final l = model.look;
    return await showDialog<bool>(
          context: context,
          builder: (context) => AlertDialog(
            backgroundColor: l.bar,
            title: Text(title),
            content: Text(text),
            actions: [
              TextButton(onPressed: () => Navigator.pop(context, false), child: const Text('Cancel')),
              TextButton(
                  onPressed: () => Navigator.pop(context, true), child: Text(action, style: TextStyle(color: l.red))),
            ],
          ),
        ) ==
        true;
  }

  Future<void> _rename() async {
    final l = model.look;
    final text = TextEditingController(text: chat.title);
    final ok = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        backgroundColor: l.bar,
        title: const Text('Group title'),
        content: TextField(controller: text, autofocus: true),
        actions: [
          TextButton(onPressed: () => Navigator.pop(context, false), child: const Text('Cancel')),
          TextButton(onPressed: () => Navigator.pop(context, true), child: const Text('Save')),
        ],
      ),
    );
    final t = text.text.trim();
    text.dispose();
    if (ok != true || t.isEmpty || t == chat.title) return;
    try {
      await model.rename(chat, t);
    } catch (e) {
      _say('Not renamed: $e');
    }
  }

  /// Contacts (the people of one-to-one chats) to invite into the group.
  Future<void> _invite() async {
    final l = model.look;
    final candidates = {
      for (final c in model.chats.values)
        if (c.peers.length == 1 && c.title.isEmpty && !chat.peers.contains(c.peers.first)) c.peers.first,
    }.toList()
      ..sort((a, b) => model.name(a).compareTo(model.name(b)));
    if (candidates.isEmpty) {
      _say('Everyone you talk to is in it already');
      return;
    }
    final picked = <String>{};
    final ok = await showDialog<bool>(
      context: context,
      builder: (context) => StatefulBuilder(
        builder: (context, set) => AlertDialog(
          backgroundColor: l.bar,
          title: const Text('Add people'),
          content: SizedBox(
            width: double.maxFinite,
            child: ListView(shrinkWrap: true, children: [
              for (final u in candidates)
                CheckboxListTile(
                  value: picked.contains(u),
                  onChanged: (v) => set(() => v == true ? picked.add(u) : picked.remove(u)),
                  title: Text(model.name(u)),
                  secondary: Initial(model.name(u), model: model, size: 36, seedKey: u),
                ),
            ]),
          ),
          actions: [
            TextButton(onPressed: () => Navigator.pop(context, false), child: const Text('Cancel')),
            TextButton(onPressed: () => Navigator.pop(context, true), child: const Text('Invite')),
          ],
        ),
      ),
    );
    if (ok != true || picked.isEmpty) return;
    try {
      await model.invite(chat, picked.toList());
      _say(picked.length == 1 ? 'Invited' : '${picked.length} invited');
    } catch (e) {
      _say('Not invited: $e');
    }
  }

  /// How long the chat stays muted, or what muting does.
  String _muteLine() {
    if (!model.isMuted(chat.id)) return 'Messages still count as unread';
    final until = model.muted[chat.id] ?? 0;
    if (until == 0) return 'Until you switch it off';
    final t = DateTime.fromMillisecondsSinceEpoch(until), now = DateTime.now();
    String two(int n) => n.toString().padLeft(2, '0');
    final hm = '${two(t.hour)}:${two(t.minute)}';
    final today = DateTime(now.year, now.month, now.day);
    final day = DateTime(t.year, t.month, t.day).difference(today).inDays;
    const days = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
    return switch (day) {
      0 => 'Until $hm',
      1 => 'Until tomorrow $hm',
      < 7 => 'Until ${days[t.weekday - 1]} $hm',
      _ => 'Until ${t.day}/${t.month} $hm',
    };
  }

  /// Mute for how long: a few choices.
  Future<void> _mute() async {
    final l = model.look;
    const choices = [
      ('1 hour', Duration(hours: 1)),
      ('8 hours', Duration(hours: 8)),
      ('1 day', Duration(days: 1)),
      ('1 week', Duration(days: 7)),
      ('Until I switch it off', null),
    ];
    final pick = await showModalBottomSheet<int>(
      context: context,
      backgroundColor: l.bar,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.vertical(top: Radius.circular(l.radius))),
      builder: (context) => SafeArea(
        child: Column(mainAxisSize: MainAxisSize.min, children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 14, 16, 6),
            child: Text('Mute for', style: TextStyle(color: l.bright, fontSize: 16, fontWeight: FontWeight.w700)),
          ),
          for (final (i, (label, _)) in choices.indexed)
            ListTile(title: Text(label), onTap: () => Navigator.pop(context, i)),
        ]),
      ),
    );
    if (pick == null) return;
    model.setMuted(chat, true, d: choices[pick].$2);
  }

  /// Back to Chats once the chat is gone.
  void _gone() {
    if (mounted) Navigator.of(context).popUntil((r) => r.isFirst);
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: model,
      builder: (context, _) {
        final l = model.look, me = model.account?.uri;
        final group = chat.peers.length > 1 || chat.title.isNotEmpty;
        final files = [
          for (final m in chat.messages.reversed)
            if (m.file != null && shown(m)) m,
        ];
        final photos = files.where((m) => isImage(m.file!.name)).toList();
        final others = files.where((m) => !isImage(m.file!.name)).toList();
        Widget head(String t) => Padding(
              padding: const EdgeInsets.fromLTRB(16, 20, 16, 8),
              child: Text(t.toUpperCase(), style: TextStyle(color: l.quiet, fontSize: 12, letterSpacing: 1)),
            );
        return Scaffold(
          appBar: AppBar(title: const Text('Info')),
          body: ListView(padding: const EdgeInsets.only(bottom: 32), children: [
            const SizedBox(height: 20),
            Center(
              child: Initial(model.title(chat),
                  model: model, size: 96, seedKey: chat.peers.length == 1 ? chat.peers.first : chat.id, rim: l.rim),
            ),
            const SizedBox(height: 12),
            Center(
              child: Row(mainAxisSize: MainAxisSize.min, children: [
                Flexible(
                  child: Text(model.title(chat),
                      textAlign: TextAlign.center,
                      style: TextStyle(color: l.bright, fontSize: 20, fontWeight: FontWeight.w700)),
                ),
                if (group)
                  IconButton(onPressed: _rename, icon: Icon(Icons.edit_outlined, color: l.accent), tooltip: 'Rename'),
              ]),
            ),
            head(group ? 'Members' : 'Contact'),
            for (final p in [...chat.peers, if (group && me != null) me])
              ListTile(
                leading: Initial(model.name(p), model: model, size: 40, seedKey: p),
                title: Text(p == me ? 'You' : model.name(p)),
                subtitle: Text(p, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: l.quiet, fontSize: 12)),
                onLongPress: () {
                  Clipboard.setData(ClipboardData(text: p));
                  _say('Jami ID copied');
                },
              ),
            if (group)
              ListTile(
                leading: Icon(Icons.person_add_alt, color: l.accent),
                title: const Text('Add people'),
                onTap: _invite,
              ),
            SwitchListTile(
              secondary: Icon(Icons.notifications_off_outlined, color: l.accent),
              title: const Text('Mute notifications'),
              subtitle: Text(_muteLine(), style: TextStyle(color: l.quiet, fontSize: 12)),
              value: model.isMuted(chat.id),
              onChanged: (v) => v ? _mute() : model.setMuted(chat, false),
            ),
            head('Photos (${photos.length})${chat.complete ? '' : ' …'}'),
            if (photos.isEmpty)
              Padding(padding: const EdgeInsets.symmetric(horizontal: 16), child: Text('None', style: TextStyle(color: l.quiet)))
            else
              Padding(
                padding: const EdgeInsets.symmetric(horizontal: 12),
                child: GridView.count(
                  crossAxisCount: 4,
                  shrinkWrap: true,
                  physics: const NeverScrollableScrollPhysics(),
                  mainAxisSpacing: 4,
                  crossAxisSpacing: 4,
                  children: [for (final m in photos) _Thumb(model: model, chat: chat, message: m)],
                ),
              ),
            head('Files (${others.length})${chat.complete ? '' : ' …'}'),
            if (others.isEmpty)
              Padding(padding: const EdgeInsets.symmetric(horizontal: 16), child: Text('None', style: TextStyle(color: l.quiet)))
            else
              for (final m in others)
                Builder(builder: (context) {
                  final f = m.file!;
                  final path = model.pathOf(f);
                  return ListTile(
                    leading: Icon(isVoice(f.name) ? Icons.mic_none : Icons.insert_drive_file_outlined, color: l.accent),
                    title: Text(f.name, maxLines: 1, overflow: TextOverflow.ellipsis),
                    subtitle: Text('${size(f.size.toInt())} · ${model.name(m.author)} · ${when(m.timestamp)}',
                        style: TextStyle(color: l.quiet, fontSize: 12)),
                    trailing: path != null
                        ? null
                        : model.stateOf(f) == FileState.going
                            ? SizedBox.square(dimension: 20, child: CircularProgressIndicator(strokeWidth: 2, color: l.accent))
                            : Icon(Icons.download, color: l.quiet),
                    onTap: () => path != null ? share(context, path) : model.download(chat, m),
                  );
                }),
            const SizedBox(height: 24),
            if (!group && chat.peers.length == 1) ...[
              ListTile(
                leading: Icon(Icons.person_remove_outlined, color: l.red),
                title: Text('Remove contact', style: TextStyle(color: l.red)),
                onTap: () async {
                  if (!await _sure('Remove ${model.name(chat.peers.first)}?',
                      'They leave your contacts and this chat goes from this phone.', 'Remove')) {
                    return;
                  }
                  try {
                    await model.removeContact(chat, block: false);
                    _gone();
                  } catch (e) {
                    _say('Not removed: $e');
                  }
                },
              ),
              ListTile(
                leading: Icon(Icons.block, color: l.red),
                title: Text('Block', style: TextStyle(color: l.red)),
                onTap: () async {
                  if (!await _sure('Block ${model.name(chat.peers.first)}?',
                      'No more messages, calls or requests from them; this chat goes from this phone.', 'Block')) {
                    return;
                  }
                  try {
                    await model.removeContact(chat, block: true);
                    _gone();
                  } catch (e) {
                    _say('Not blocked: $e');
                  }
                },
              ),
            ] else
              ListTile(
                leading: Icon(Icons.logout, color: l.red),
                title: Text('Leave group', style: TextStyle(color: l.red)),
                onTap: () async {
                  if (!await _sure('Leave ${model.title(chat)}?',
                      'You leave the group and its chat goes from this phone.', 'Leave')) {
                    return;
                  }
                  try {
                    await model.leave(chat);
                    _gone();
                  } catch (e) {
                    _say('Not left: $e');
                  }
                },
              ),
          ]),
        );
      },
    );
  }
}

/// A photo of the chat, small; a tap shows it whole (or fetches it first).
class _Thumb extends StatelessWidget {
  const _Thumb({required this.model, required this.chat, required this.message});
  final CopperModel model;
  final Chat chat;
  final copper.Message message;

  @override
  Widget build(BuildContext context) {
    final l = model.look;
    final path = model.pathOf(message.file!);
    return InkWell(
      onTap: path == null
          ? () => model.download(chat, message)
          : () => Navigator.of(context).push(MaterialPageRoute<void>(
                builder: (_) => Scaffold(
                  backgroundColor: Colors.black,
                  appBar: AppBar(
                    backgroundColor: Colors.black,
                    actions: [
                      Builder(
                        builder: (context) => IconButton(
                          icon: const Icon(Icons.ios_share),
                          onPressed: () => share(context, path),
                        ),
                      ),
                    ],
                  ),
                  body: Center(child: InteractiveViewer(child: Image.file(File(path)))),
                ),
              )),
      child: path == null
          ? ColoredBox(color: l.raised, child: Icon(Icons.download, color: l.quiet))
          : Image.file(File(path), fit: BoxFit.cover, cacheWidth: 256),
    );
  }
}
