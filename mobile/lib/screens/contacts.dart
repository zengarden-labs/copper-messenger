// Contacts: who asks to talk, then everyone, by name. A line opens the person.
import 'package:flutter/material.dart';

import '../model.dart';
import '../theme/title.dart';
import 'chats.dart' show Initial, RequestRow;
import 'info.dart';
import 'new_chat.dart';

class ContactsScreen extends StatelessWidget {
  const ContactsScreen({super.key, required this.model});
  final CopperModel model;

  @override
  Widget build(BuildContext context) {
    final l = model.look;
    void open(Widget page) => Navigator.of(context).push(MaterialPageRoute<void>(builder: (_) => page));
    final people = model.contacts.where((p) => !model.isAgent(p)).toList();
    return SafeArea(
      bottom: false,
      child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        Row(children: [
          Expanded(child: CopperTitle('Contacts', look: l)),
          IconButton(
              tooltip: 'Add a contact', icon: const Icon(Icons.person_add_alt), onPressed: () => open(NewChatScreen(model: model))),
          const SizedBox(width: 6),
        ]),
        Expanded(
          child: people.isEmpty && model.requests.isEmpty
              ? Center(
                  child: Column(mainAxisSize: MainAxisSize.min, children: [
                    Text('No contacts yet', style: TextStyle(color: l.quiet, fontSize: 16)),
                    const SizedBox(height: 16),
                    FilledButton(onPressed: () => open(NewChatScreen(model: model)), child: const Text('Add a contact')),
                  ]),
                )
              : ListView(children: [
                  if (model.requests.isNotEmpty) ...[
                    groupLabel('Requests', l),
                    for (final r in model.requests) RequestRow(model: model, request: r),
                    groupLabel('Everyone', l),
                  ],
                  for (final p in people)
                    ListTile(
                      leading: Initial(model.name(p), model: model, seedKey: p),
                      title: Text(model.name(p), maxLines: 1, overflow: TextOverflow.ellipsis),
                      trailing: Icon(Icons.chevron_right, color: l.quiet),
                      onTap: () {
                        final c = model.chatWith(p);
                        if (c != null) open(InfoScreen(model: model, chat: c));
                      },
                    ),
                ]),
        ),
      ]),
    );
  }
}
