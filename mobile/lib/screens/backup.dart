// GitHub, offered once after a new account (discussion 2026-12-29, 11.3 and 11.4): sign in,
// then a first backup, its password optional. Also from Settings › Account.
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:url_launcher/url_launcher.dart';

import '../github.dart' as gh;
import '../model.dart';
import '../src/rust/api/copper.dart' as copper;
import '../theme/look.dart' show titleFont;
import 'welcome.dart' show Way;

class BackupScreen extends StatefulWidget {
  const BackupScreen({super.key, required this.model, this.fresh});
  final CopperModel model;

  /// The username just taken: this is the first start.
  final String? fresh;

  @override
  State<BackupScreen> createState() => _BackupScreenState();
}

class _BackupScreenState extends State<BackupScreen> {
  gh.DeviceCode? code;
  String? token, login, error;
  bool busy = false, about = false, noRepo = false;
  final password = TextEditingController();

  @override
  void dispose() {
    password.dispose();
    super.dispose();
  }

  Future<void> _run(Future<void> Function() f) async {
    setState(() {
      busy = true;
      error = null;
      noRepo = false;
    });
    try {
      await f();
    } on gh.NoRepo catch (e) {
      noRepo = true;
      error = 'Copper cannot see github.com/${e.login}/${gh.backupRepo}. Create it (private), then let Copper\'s GitHub App use it.';
    } catch (e) {
      error = '$e';
    }
    if (mounted) setState(() => busy = false);
  }

  Future<void> _link() => _run(() async {
        if (token == null) {
          final c = await gh.deviceCode();
          setState(() => code = c);
          token = await gh.token(c);
          if (!mounted) return;
          setState(() => code = null);
        }
        final l = await gh.backupLogin(token!);
        if (mounted) setState(() => login = l);
      });

  Future<void> _backup() => _run(() async {
        final m = widget.model, a = m.account!;
        final label = widget.fresh ?? (m.username.isNotEmpty ? m.username : a.displayName);
        final data = await copper.seal(account: a.id, label: label, password: password.text, scratch: await m.scratch());
        await gh.saveBackup(login!, token!, jami: a.uri, label: label, sealed: data, open: password.text.isEmpty);
        password.clear();
        if (!mounted) return;
        ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Backed up to GitHub')));
        Navigator.of(context).pop();
      });

  @override
  Widget build(BuildContext context) {
    final l = widget.model.look;
    final head = TextStyle(fontFamily: titleFont, fontSize: 24, fontWeight: FontWeight.w700, color: l.bright);
    final plain = TextStyle(color: l.foreground, fontSize: 16, height: 1.45);
    final quiet = TextStyle(color: l.quiet, fontSize: 14, height: 1.45);
    return Scaffold(
      appBar: AppBar(),
      body: ListView(padding: const EdgeInsets.fromLTRB(20, 0, 20, 24), children: [
        if (login != null) ...[
          Text('Back up to GitHub', style: head),
          const SizedBox(height: 16),
          TextField(
            controller: password,
            obscureText: true,
            enabled: !busy,
            decoration: InputDecoration(
              labelText: 'Encryption password (optional)',
              helperText: 'Leave empty for no password',
              suffixIcon: IconButton(icon: const Icon(Icons.info_outline), tooltip: 'What it does', onPressed: () => setState(() => about = !about)),
            ),
          ),
          if (about)
            Container(
              margin: const EdgeInsets.only(top: 12),
              padding: const EdgeInsets.all(12),
              color: l.card,
              child: Text(
                  'The backup holds the keys of your account. With a password, only you can open it. Without one, anyone who gets into your GitHub can. If you forget it, set a new one from a device where you are signed in; with no such device, the backup cannot be opened.',
                  style: quiet),
            ),
          const SizedBox(height: 20),
          Align(
              alignment: Alignment.centerLeft,
              child: FilledButton(onPressed: busy ? null : _backup, child: Text(busy ? 'Backing up…' : 'Back up'))),
        ] else if (code != null) ...[
          Text('Type this code on GitHub', style: head),
          const SizedBox(height: 16),
          SelectableText(code!.user, style: head.copyWith(fontSize: 32, color: l.accent)),
          const SizedBox(height: 16),
          Align(
            alignment: Alignment.centerLeft,
            child: FilledButton(
                onPressed: () async {
                  await Clipboard.setData(ClipboardData(text: code!.user));
                  await launchUrl(code!.uri, mode: LaunchMode.externalApplication);
                },
                child: const Text('Copy it and open GitHub')),
          ),
          const SizedBox(height: 16),
          const LinearProgressIndicator(),
        ] else ...[
          Text(widget.fresh == null ? 'Back up to GitHub' : '@${widget.fresh} is ready', style: head),
          const SizedBox(height: 16),
          Text('Link GitHub to get:', style: plain),
          for (final s in const ['encrypted backups in your own private repo', 'sign-in on new devices'])
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: Row(children: [Icon(Icons.check, size: 20, color: l.good), const SizedBox(width: 10), Expanded(child: Text(s, style: plain))]),
            ),
          const SizedBox(height: 20),
          Way(look: l, main: true, icon: Icons.link, title: 'Link GitHub', about: 'And back up your account', onTap: () => busy ? null : _link()),
          const SizedBox(height: 12),
          Way(look: l, icon: Icons.close, title: 'Not now', about: 'It stays in Settings › Account', onTap: () => Navigator.of(context).pop()),
        ],
        if (error != null)
          Padding(padding: const EdgeInsets.only(top: 16), child: Text(error!, style: TextStyle(color: l.red, fontSize: 16, height: 1.45))),
        if (noRepo)
          Wrap(spacing: 8, children: [
            TextButton(
                onPressed: () => launchUrl(Uri.parse('https://github.com/new?name=${gh.backupRepo}&visibility=private'), mode: LaunchMode.externalApplication),
                child: const Text('Create it')),
            TextButton(
                onPressed: () => launchUrl(Uri.parse(gh.installUrl), mode: LaunchMode.externalApplication), child: const Text('Let Copper use it')),
          ]),
      ]),
    );
  }
}
