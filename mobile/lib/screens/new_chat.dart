// Starting a conversation: find someone by username, Jami id or GitHub name (gh:alice)
// and ask them to talk, or make a group from your contacts.
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:share_plus/share_plus.dart';

import '../find.dart';
import '../model.dart';
import 'chats.dart' show Initial;
import 'conversation.dart';

class NewChatScreen extends StatefulWidget {
  const NewChatScreen({super.key, required this.model});
  final CopperModel model;

  @override
  State<NewChatScreen> createState() => _NewChatScreenState();
}

class _NewChatScreenState extends State<NewChatScreen> {
  final _query = TextEditingController();
  List<Found> _found = [];
  String? _error;
  bool _busy = false;
  String? _adding;

  CopperModel get model => widget.model;

  @override
  void dispose() {
    _query.dispose();
    super.dispose();
  }

  Future<void> _search() async {
    final q = _query.text;
    if (q.trim().isEmpty) return;
    setState(() {
      _busy = true;
      _error = null;
      _found = [];
    });
    try {
      final f = await find(q);
      if (!mounted) return;
      setState(() => _found = f);
    } on FindFailure catch (e) {
      if (mounted) setState(() => _error = e.message);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  void _open(Chat c) {
    Navigator.of(context)
        .pushReplacement(MaterialPageRoute<void>(builder: (_) => ConversationScreen(model: model, chat: c)));
  }

  Future<void> _add(Found f) async {
    setState(() => _adding = f.uri);
    final error = await model.addContact(f.uri);
    if (!mounted) return;
    setState(() => _adding = null);
    if (error != null) {
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(error)));
      return;
    }
    ScaffoldMessenger.of(context)
        .showSnackBar(const SnackBar(content: Text('Request sent: they see your messages once they accept')));
    final c = model.chatWith(f.uri);
    if (c != null) {
      _open(c);
    } else {
      Navigator.of(context).pop();
    }
  }

  Future<void> _shareMine() async {
    final a = model.account;
    if (a == null) return;
    final name = model.username;
    await SharePlus.instance.share(ShareParams(
        text: name.isNotEmpty ? 'Talk to me on Copper or Jami: $name (Jami ID ${a.uri})' : 'My Jami ID: ${a.uri}'));
  }

  @override
  Widget build(BuildContext context) {
    final l = model.look;
    final me = model.account;
    return Scaffold(
      backgroundColor: l.panel,
      appBar: AppBar(title: const Text('New chat')),
      body: ListView(children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 12, 16, 4),
          child: TextField(
            controller: _query,
            autofocus: true,
            autocorrect: false,
            enableSuggestions: false,
            textInputAction: TextInputAction.search,
            onSubmitted: (_) => _search(),
            decoration: InputDecoration(
              hintText: 'Username, Jami ID or gh:name',
              suffixIcon: _busy
                  ? const Padding(
                      padding: EdgeInsets.all(14),
                      child: SizedBox(width: 18, height: 18, child: CircularProgressIndicator(strokeWidth: 2)))
                  : IconButton(icon: const Icon(Icons.search), tooltip: 'Find', onPressed: _search),
            ),
          ),
        ),
        if (_error != null)
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 8, 16, 0),
            child: Text(_error!, style: TextStyle(color: l.quiet)),
          ),
        for (final f in _found) _result(f),
        const SizedBox(height: 8),
        const Divider(),
        ListTile(
          leading: const Icon(Icons.group_add_outlined),
          title: const Text('New group'),
          subtitle: const Text('A title and some of your contacts'),
          onTap: () => Navigator.of(context)
              .pushReplacement(MaterialPageRoute<void>(builder: (_) => NewGroupScreen(model: model))),
        ),
        if (me != null) ...[
          const Divider(),
          ListTile(
            leading: const Icon(Icons.badge_outlined),
            title: Text(model.username.isNotEmpty ? 'You are ${model.username}' : 'Your Jami ID'),
            subtitle: Text(me.uri, maxLines: 1, overflow: TextOverflow.ellipsis),
            onLongPress: () {
              Clipboard.setData(ClipboardData(text: me.uri));
              ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Jami ID copied')));
            },
            trailing: IconButton(icon: const Icon(Icons.ios_share), tooltip: 'Share', onPressed: _shareMine),
          ),
        ],
      ]),
    );
  }

  Widget _result(Found f) {
    final l = model.look;
    final known = model.names[f.uri];
    final name = f.username.isNotEmpty ? f.username : known ?? (f.label.isNotEmpty ? f.label : model.name(f.uri));
    final sub = [
      if (f.github.isNotEmpty) '✓ github.com/${f.github}${f.label.isNotEmpty ? ' · ${f.label}' : ''}',
      '${f.uri.substring(0, 8)}…',
    ].join('   ');
    final chat = model.chatWith(f.uri);
    final mine = f.uri == model.account?.uri;
    return ListTile(
      leading: Initial(name, model: model, seedKey: f.uri),
      title: Text(name, maxLines: 1, overflow: TextOverflow.ellipsis),
      subtitle: Text(sub, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: l.quiet)),
      trailing: mine
          ? Text('you', style: TextStyle(color: l.quiet))
          : chat != null
              ? OutlinedButton(onPressed: () => _open(chat), child: const Text('Open'))
              : _adding == f.uri
                  ? const SizedBox(width: 20, height: 20, child: CircularProgressIndicator(strokeWidth: 2))
                  : FilledButton(onPressed: _adding == null ? () => _add(f) : null, child: const Text('Add')),
    );
  }
}

class NewGroupScreen extends StatefulWidget {
  const NewGroupScreen({super.key, required this.model});
  final CopperModel model;

  @override
  State<NewGroupScreen> createState() => _NewGroupScreenState();
}

class _NewGroupScreenState extends State<NewGroupScreen> {
  final _title = TextEditingController();
  final Set<String> _picked = {};
  bool _busy = false;

  CopperModel get model => widget.model;

  @override
  void dispose() {
    _title.dispose();
    super.dispose();
  }

  Future<void> _create() async {
    final members = _picked.toList();
    // Without a title the chat list would show it as a one-to-one chat: name it after
    // its members.
    final title = _title.text.trim().isNotEmpty ? _title.text.trim() : members.map(model.name).join(', ');
    setState(() => _busy = true);
    try {
      final c = await model.newGroup(title, members);
      if (!mounted) return;
      if (c != null) {
        Navigator.of(context)
            .pushReplacement(MaterialPageRoute<void>(builder: (_) => ConversationScreen(model: model, chat: c)));
      } else {
        Navigator.of(context).pop();
      }
    } catch (e) {
      if (!mounted) return;
      setState(() => _busy = false);
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('The group was not made: $e')));
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = model.look;
    final contacts = model.contacts;
    return Scaffold(
      backgroundColor: l.panel,
      appBar: AppBar(
        title: const Text('New group'),
        actions: [
          TextButton(
            onPressed: _picked.isEmpty || _busy ? null : _create,
            child: _busy
                ? const SizedBox(width: 18, height: 18, child: CircularProgressIndicator(strokeWidth: 2))
                : const Text('Create'),
          ),
        ],
      ),
      body: ListView(children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 12, 16, 8),
          child: TextField(
            controller: _title,
            textCapitalization: TextCapitalization.sentences,
            decoration: const InputDecoration(hintText: 'Title'),
          ),
        ),
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 14, 16, 6),
          child: Text('MEMBERS', style: TextStyle(color: l.quiet, fontSize: 12, letterSpacing: 1)),
        ),
        if (contacts.isEmpty)
          Padding(
            padding: const EdgeInsets.all(16),
            child: Text('No contacts yet: add someone with New chat first', style: TextStyle(color: l.quiet)),
          ),
        for (final c in contacts)
          CheckboxListTile(
            value: _picked.contains(c),
            onChanged: (on) => setState(() => on == true ? _picked.add(c) : _picked.remove(c)),
            secondary: Initial(model.name(c), model: model, seedKey: c),
            title: Text(model.name(c), maxLines: 1, overflow: TextOverflow.ellipsis),
            controlAffinity: ListTileControlAffinity.trailing,
          ),
      ]),
    );
  }
}
