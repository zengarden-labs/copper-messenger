// The newsroom of the computer your editor is on: today's plan, topics, what the editor
// knows of you, your wishes. What you change here is asked of that computer, and comes back.
import 'package:flutter/material.dart';

import '../model.dart';
import '../theme/look.dart' show titleFont;

class NewsroomScreen extends StatelessWidget {
  const NewsroomScreen({super.key, required this.model});
  final CopperModel model;

  Future<void> _do(BuildContext context, String what, [String arg = '']) async {
    try {
      await model.newsroomDo(what, arg);
    } catch (e) {
      if (context.mounted) ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('Not sent: $e')));
    }
  }

  Future<void> _write(BuildContext context, String title, String hint, String what, [String now = '']) async {
    final text = TextEditingController(text: now);
    final t = await showDialog<String>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(title),
        content: TextField(controller: text, autofocus: true, minLines: 1, maxLines: 5, decoration: InputDecoration(hintText: hint)),
        actions: [
          TextButton(onPressed: () => Navigator.of(context).pop(), child: const Text('Cancel')),
          FilledButton(onPressed: () => Navigator.of(context).pop(text.text.trim()), child: const Text('Send')),
        ],
      ),
    );
    if (t != null && context.mounted && (t.isNotEmpty || what == 'wishes')) await _do(context, what, t);
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
        listenable: model,
        builder: (context, _) {
          final l = model.look, n = model.newsroom;
          if (n == null) {
            return Scaffold(
              appBar: AppBar(title: const Text('Newsroom')),
              body: Center(
                child: Padding(
                  padding: const EdgeInsets.all(32),
                  child: Text('Your editor works on your computer. The newsroom appears here once Copper is open there and your feed is started.',
                      textAlign: TextAlign.center, style: TextStyle(color: l.quiet, fontSize: 16, height: 1.45)),
                ),
              ),
            );
          }
          List<Map<String, dynamic>> list(Object? v) => ((v as List?) ?? const []).whereType<Map<String, dynamic>>().toList();
          final plan = (n['plan'] as Map<String, dynamic>?) ?? const {};
          final wishes = n['wishes'] as String? ?? '';
          final note = plan['note'] as String? ?? '';
          final items = list(plan['items']).where((a) => a['state'] != 'cancelled');
          Widget part(String s) => Padding(
              padding: const EdgeInsets.fromLTRB(16, 22, 16, 6),
              child: Text(s, style: TextStyle(fontFamily: titleFont, color: l.bright, fontSize: 19, fontWeight: FontWeight.w700)));
          Widget action(String s, VoidCallback f) => Align(
              alignment: Alignment.centerLeft,
              child: Padding(padding: const EdgeInsets.fromLTRB(16, 6, 16, 0), child: OutlinedButton(onPressed: f, child: Text(s))));
          return Scaffold(
            appBar: AppBar(title: const Text('Newsroom')),
            body: ListView(padding: const EdgeInsets.only(bottom: 32), children: [
              part("Today's plan"),
              if (note.isNotEmpty) Padding(padding: const EdgeInsets.symmetric(horizontal: 16), child: Text(note, style: TextStyle(color: l.foreground, fontSize: 16, height: 1.45))),
              for (final a in items)
                ListTile(
                  title: Text('${a['what']}'),
                  subtitle: Text([
                    if ('${a['why'] ?? ''}'.isNotEmpty) '${a['why']}',
                    switch ('${a['state']}') { 'done' => '✓ ${a['result']}', 'one source' => 'only one source: ${a['result']}', 'planned' || 'searching' => '${a['state']}', final s => '$s: ${a['result'] ?? ''}' },
                  ].join('\n')),
                  trailing: switch ('${a['state']}') {
                    'planned' => IconButton(tooltip: 'Do not', icon: const Icon(Icons.close), onPressed: () => _do(context, 'cancel', '${a['id']}')),
                    'one source' => TextButton(onPressed: () => _do(context, 'show', '${a['id']}'), child: const Text('Show it')),
                    _ => null,
                  },
                ),
              action('Send a reporter after something', () => _write(context, 'After what?', 'How cathedrals stay up', 'send')),
              part('Your topics'),
              for (final t in list(n['topics']))
                SwitchListTile(
                  value: t['on'] == true,
                  title: Text('${t['name']}'),
                  subtitle: Text(t['on'] == true ? 'Runs at ${((t['times'] as List?) ?? const []).join(' and ')}' : 'Paused'),
                  onChanged: (on) => _do(context, on ? 'on' : 'off', '${t['id']}'),
                ),
              action('Follow a topic', () => _write(context, 'What do you want to follow?', 'Strange materials, and the stories behind them', 'topic')),
              part('What your editor knows of you'),
              if (list(n['interests']).isEmpty)
                Padding(padding: const EdgeInsets.symmetric(horizontal: 16), child: Text('Nothing yet beyond your topics.', style: TextStyle(color: l.quiet, fontSize: 16))),
              for (final i in list(n['interests']))
                ListTile(
                  title: Text('${i['text']}'),
                  subtitle: Text('${switch (i['kind']) { 'told' => 'You keep it', 'noticed' => 'Noticed', _ => 'Trying it' }}${'${i['why'] ?? ''}'.isEmpty ? '' : ': ${i['why']}'}'),
                  trailing: Row(mainAxisSize: MainAxisSize.min, children: [
                    if (i['kind'] != 'told') IconButton(tooltip: 'Keep', icon: const Icon(Icons.check), onPressed: () => _do(context, 'keep', '${i['text']}')),
                    IconButton(tooltip: 'Not me', icon: const Icon(Icons.close), onPressed: () => _do(context, 'forget', '${i['text']}')),
                  ]),
                ),
              part('Your wishes'),
              Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 16),
                  child: Text(wishes.isEmpty ? 'None yet. For example: facts first, no celebrity news.' : wishes, style: TextStyle(color: wishes.isEmpty ? l.quiet : l.foreground, fontSize: 16, height: 1.45))),
              action('Change', () => _write(context, 'Your wishes', 'Facts first. No celebrity news.', 'wishes', wishes)),
            ]),
          );
        },
      );
}
