// Restore an account from the GitHub backup (D-24): sign in with GitHub (device flow),
// pick the account in index.json, type the backup's password. Android's and iOS's
// restore, on the shared crates (copper-backup decrypts, libjami imports).
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:url_launcher/url_launcher.dart';

import '../github.dart' as gh;
import '../model.dart';
import '../src/rust/api/copper.dart' as copper;

class RestoreScreen extends StatefulWidget {
  const RestoreScreen({super.key, required this.model, this.adding = false});
  final CopperModel model;

  /// Opened from Settings to add one more account: it becomes the one in use, then back.
  final bool adding;

  @override
  State<RestoreScreen> createState() => _RestoreScreenState();
}

class _RestoreScreenState extends State<RestoreScreen> {
  gh.DeviceCode? code;
  String? token, login, error;
  List<gh.BackupEntry>? entries;
  gh.BackupEntry? picked;
  bool busy = false;
  final password = TextEditingController();

  Future<void> _run(Future<void> Function() f) async {
    setState(() {
      busy = true;
      error = null;
    });
    try {
      await f();
    } on gh.NoRepo catch (e) {
      error = 'Copper cannot see github.com/${e.login}/${gh.backupRepo}: '
          'give Copper\'s GitHub App access to it.';
    } catch (e) {
      error = '$e';
    }
    if (mounted) setState(() => busy = false);
  }

  Future<void> _signIn() => _run(() async {
        final c = await gh.deviceCode();
        // The code shows first; GitHub opens from its button, once the code is copied.
        setState(() => code = c);
        final t = await gh.token(c);
        final (l, list) = await gh.backups(t);
        setState(() {
          token = t;
          login = l;
          entries = list;
          code = null;
          final fresh = list.where((e) => !widget.model.accounts.any((a) => a.uri == e.jami)).toList();
          if (fresh.length == 1) picked = fresh.first;
        });
      });

  Future<void> _copyAndOpen() async {
    final c = code!;
    await Clipboard.setData(ClipboardData(text: c.user));
    await launchUrl(c.uri, mode: LaunchMode.externalApplication);
  }

  Future<void> _restore() => _run(() async {
        final e = picked!;
        final data = await gh.backupFile(login!, e.file, token!);
        final id = await copper.restore(data: data, password: password.text, scratch: await widget.model.scratch());
        password.clear();
        await widget.model.refresh();
        if (widget.adding) {
          await widget.model.useAccount(id);
          if (mounted) Navigator.of(context).pop();
        }
      });

  @override
  Widget build(BuildContext context) {
    final t = Theme.of(context).textTheme;
    return Scaffold(
      appBar: AppBar(title: Text('Continue with GitHub')),
      body: ListView(
        padding: const EdgeInsets.all(24),
        children: [
          if (entries == null && code == null) ...[
            Text('Copper keeps your accounts in a private GitHub repository. '
                'Sign in with GitHub to bring one to this phone.', style: t.bodyLarge),
            const SizedBox(height: 24),
            FilledButton(onPressed: busy ? null : _signIn, child: const Text('Sign in with GitHub')),
          ],
          if (code != null) ...[
            Text('Type this code on GitHub:', style: t.bodyLarge),
            const SizedBox(height: 12),
            SelectableText(code!.user, style: t.displaySmall, key: const Key('user-code')),
            const SizedBox(height: 12),
            FilledButton(onPressed: _copyAndOpen, child: const Text('Copy code and open GitHub')),
            const SizedBox(height: 12),
            const LinearProgressIndicator(),
          ],
          if (entries != null) ...[
            Text('Backed up in $login/${gh.backupRepo}', style: t.titleMedium),
            if (entries!.isEmpty) const Text('Nothing backed up yet.'),
            RadioGroup<gh.BackupEntry>(
              groupValue: picked,
              onChanged: (v) => busy ? null : setState(() => picked = v),
              child: Column(children: [
                for (final e in entries!)
                  Builder(builder: (context) {
                    // Already on this phone: not twice.
                    final here = widget.model.accounts.any((a) => a.uri == e.jami);
                    return RadioListTile<gh.BackupEntry>(
                      value: e,
                      enabled: !busy && !here,
                      title: Text(e.label.isEmpty ? e.jami.substring(0, 8) : e.label),
                      subtitle: Text(here ? 'on this phone' : e.jami, maxLines: 1, overflow: TextOverflow.ellipsis),
                    );
                  }),
              ]),
            ),
            const SizedBox(height: 12),
            if (picked?.open ?? false) const Text('This backup has no password.') else TextField(
              controller: password,
              obscureText: true,
              enabled: !busy,
              decoration: const InputDecoration(labelText: 'Encryption password'),
              onSubmitted: (_) => picked == null || busy ? null : _restore(),
            ),
            const SizedBox(height: 16),
            FilledButton(
                onPressed: picked == null || busy ? null : _restore, child: const Text('Open my account')),
            if (busy) const Padding(padding: EdgeInsets.only(top: 12), child: LinearProgressIndicator()),
          ],
          if (error != null)
            Padding(
              padding: const EdgeInsets.only(top: 16),
              child: Text(error!, style: TextStyle(color: Theme.of(context).colorScheme.error)),
            ),
        ],
      ),
    );
  }
}
