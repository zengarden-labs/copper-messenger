// The first start: a new account (a username, required), or one you already have (GitHub,
// or another device's code). One question on each screen.
import 'dart:async';

import 'package:flutter/material.dart';
import 'package:http/http.dart' as http;

import '../model.dart';
import '../src/rust/api/copper.dart' as copper;
import '../theme/look.dart' show titleFont;
import '../theme/shape.dart';
import 'backup.dart';
import 'restore.dart';
import 'scan.dart';

class WelcomeScreen extends StatelessWidget {
  const WelcomeScreen({super.key, required this.model});
  final CopperModel model;

  @override
  Widget build(BuildContext context) {
    void open(Widget page) => Navigator.of(context).push(MaterialPageRoute<void>(builder: (_) => page));
    final l = model.look;
    return Scaffold(
      body: SafeArea(
        child: Center(
          child: ConstrainedBox(
            constraints: const BoxConstraints(maxWidth: 480),
            child: ListView(shrinkWrap: true, padding: const EdgeInsets.all(20), children: [
              Text('Welcome to Copper', style: TextStyle(fontFamily: titleFont, fontSize: 24, fontWeight: FontWeight.w700, color: l.bright)),
              const SizedBox(height: 20),
              Way(
                  look: l,
                  main: true,
                  icon: Icons.person_add_alt,
                  title: 'Create an account',
                  about: 'Pick a username. Ready in a minute.',
                  onTap: () => open(CreateScreen(model: model))),
              const SizedBox(height: 12),
              Way(
                  look: l,
                  icon: Icons.login,
                  title: 'I already have an account',
                  about: 'With GitHub, or from another device',
                  onTap: () => open(ExistingScreen(model: model))),
              const SizedBox(height: 20),
              Text('Your messages and keys stay on your devices.', style: TextStyle(color: l.quiet, fontSize: 14)),
            ]),
          ),
        ),
      ),
    );
  }
}

/// A large choice: what it is, and a quiet line; the [main] one slanted on the accent.
class Way extends StatelessWidget {
  const Way({super.key, required this.look, required this.icon, required this.title, required this.about, required this.onTap, this.main = false});
  final dynamic look;
  final IconData icon;
  final String title, about;
  final VoidCallback onTap;
  final bool main;

  @override
  Widget build(BuildContext context) {
    final l = look;
    final Color ink = main ? l.onFill : l.bright;
    return Material(
      color: main ? l.fill : l.raised,
      shape: main ? const SlantBorder() : const RoundedRectangleBorder(),
      clipBehavior: Clip.antiAlias,
      child: InkWell(
        onTap: onTap,
        child: Padding(
          padding: EdgeInsets.symmetric(horizontal: main ? 26 : 18, vertical: 16),
          child: Row(children: [
            Icon(icon, color: ink),
            const SizedBox(width: 16),
            Expanded(
              child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                Text(title, style: TextStyle(color: ink, fontSize: 17, fontWeight: FontWeight.w600)),
                const SizedBox(height: 2),
                Text(about, style: TextStyle(color: main ? ink : l.quiet, fontSize: 14)),
              ]),
            ),
          ]),
        ),
      ),
    );
  }
}

/// How a username may look (the name server's rule).
final usernameRule = RegExp(r'^[a-z0-9_-]{3,32}$');

enum NameState { empty, bad, checking, free, taken, unknown }

/// Is [name] free on the name server?
Future<NameState> askName(String name) async {
  if (name.isEmpty) return NameState.empty;
  if (!usernameRule.hasMatch(name)) return NameState.bad;
  try {
    final r = await http.get(Uri.https(CopperModel.nameServer, '/name/$name')).timeout(const Duration(seconds: 12));
    return r.statusCode == 404 ? NameState.free : r.statusCode == 200 ? NameState.taken : NameState.unknown;
  } catch (_) {
    return NameState.unknown;
  }
}

class CreateScreen extends StatefulWidget {
  const CreateScreen({super.key, required this.model});
  final CopperModel model;

  @override
  State<CreateScreen> createState() => _CreateScreenState();
}

class _CreateScreenState extends State<CreateScreen> {
  final user = TextEditingController(), shown = TextEditingController();
  NameState state = NameState.empty;
  List<String> near = [];
  bool named = false, busy = false;
  String? error;
  Timer? wait;
  int asked = 0;

  @override
  void dispose() {
    wait?.cancel();
    user.dispose();
    shown.dispose();
    super.dispose();
  }

  void _typed(String v) {
    // The display name starts as the username, until you change it.
    if (!named) shown.text = v;
    wait?.cancel();
    final n = ++asked;
    setState(() {
      near = [];
      state = v.isEmpty ? NameState.empty : usernameRule.hasMatch(v) ? NameState.checking : NameState.bad;
    });
    if (state != NameState.checking) return;
    wait = Timer(const Duration(milliseconds: 450), () async {
      final s = await askName(v);
      if (!mounted || n != asked) return;
      setState(() => state = s);
      if (s != NameState.taken) return;
      // Two free ones near it.
      final free = <String>[];
      for (final x in ['${v}_1', '$v-${DateTime.now().year % 100}', 'the-$v', '${v}_chat']) {
        if (free.length < 2 && await askName(x) == NameState.free) free.add(x);
        if (!mounted || n != asked) return;
      }
      setState(() => near = free);
    });
  }

  Future<void> _create() async {
    setState(() {
      busy = true;
      error = null;
    });
    final e = await widget.model.createAccount(user.text, shown.text.trim().isEmpty ? user.text : shown.text.trim());
    if (!mounted) return;
    if (e == null) {
      final nav = Navigator.of(context);
      nav.popUntil((r) => r.isFirst);
      nav.push(MaterialPageRoute<void>(builder: (_) => BackupScreen(model: widget.model, fresh: user.text)));
    } else {
      setState(() {
        busy = false;
        error = e;
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = widget.model.look;
    final (word, color) = switch (state) {
      NameState.empty => ('', l.quiet),
      NameState.bad => ('3 to 32 letters, digits, - or _', l.attention),
      NameState.checking => ('checking…', l.quiet),
      NameState.free => ('✓ free', l.good),
      NameState.taken => ('taken', l.red),
      NameState.unknown => ('the name server does not answer: check the network', l.attention),
    };
    return Scaffold(
      appBar: AppBar(title: const Text('Create your account')),
      body: ListView(padding: const EdgeInsets.all(20), children: [
        TextField(
          controller: user,
          autofocus: true,
          autocorrect: false,
          enableSuggestions: false,
          enabled: !busy,
          decoration: const InputDecoration(labelText: 'Username', prefixText: '@'),
          onChanged: (v) {
            final low = v.toLowerCase();
            if (low != v) user.value = user.value.copyWith(text: low);
            _typed(low);
          },
        ),
        const SizedBox(height: 6),
        Text(word, style: TextStyle(color: color, fontSize: 14)),
        if (near.isNotEmpty)
          Wrap(spacing: 8, children: [
            for (final n in near)
              TextButton(
                  onPressed: () {
                    user.text = n;
                    _typed(n);
                  },
                  child: Text('@$n')),
          ]),
        const SizedBox(height: 6),
        Text('Your handle: people add you with it. It is yours for good and cannot be changed later.',
            style: TextStyle(color: l.quiet, fontSize: 14, height: 1.4)),
        const SizedBox(height: 20),
        TextField(
            controller: shown,
            enabled: !busy,
            onChanged: (v) => named = v.isNotEmpty,
            decoration: const InputDecoration(labelText: 'Display name')),
        const SizedBox(height: 6),
        Text('What people see in chats. Change it whenever you like.', style: TextStyle(color: l.quiet, fontSize: 14, height: 1.4)),
        const SizedBox(height: 24),
        if (error != null) Padding(padding: const EdgeInsets.only(bottom: 12), child: Text(error!, style: TextStyle(color: l.red, fontSize: 16))),
        Align(
          alignment: Alignment.centerLeft,
          child: FilledButton(onPressed: state == NameState.free && !busy ? _create : null, child: Text(busy ? 'Creating…' : 'Create')),
        ),
      ]),
    );
  }
}

/// Bring an account here: from its backup on GitHub, or from a device that has it.
class ExistingScreen extends StatelessWidget {
  const ExistingScreen({super.key, required this.model});
  final CopperModel model;

  @override
  Widget build(BuildContext context) {
    final l = model.look;
    return Scaffold(
      appBar: AppBar(title: const Text('Bring your account here')),
      body: ListView(padding: const EdgeInsets.all(20), children: [
        Way(
            look: l,
            main: true,
            icon: Icons.cloud_download_outlined,
            title: 'Continue with GitHub',
            about: 'Opens your backup',
            onTap: () => Navigator.of(context)
                .push(MaterialPageRoute<void>(builder: (_) => RestoreScreen(model: model, adding: model.account != null)))),
        const SizedBox(height: 12),
        Way(
            look: l,
            icon: Icons.qr_code_scanner,
            title: 'Use another device',
            about: 'Scan the QR on your computer',
            onTap: () async {
              final code = await scanCode(context, model,
                  kinds: {copper.CodeKind.join}, hint: 'On your computer open Copper › Settings › Devices › Add a device, and point the camera at the code.');
              if (code == null || !context.mounted) return;
              await Navigator.of(context).push(MaterialPageRoute<void>(builder: (_) => JoinScreen(model: model, code: code)));
            }),
      ]),
    );
  }
}

/// The account on its way from the device whose code was scanned.
class JoinScreen extends StatefulWidget {
  const JoinScreen({super.key, required this.model, required this.code});
  final CopperModel model;
  final String code;

  @override
  State<JoinScreen> createState() => _JoinScreenState();
}

class _JoinScreenState extends State<JoinScreen> {
  @override
  void initState() {
    super.initState();
    widget.model.addListener(_moved);
    widget.model.join(widget.code);
  }

  void _moved() {
    if (widget.model.joinStep == copper.JoinStep.done && mounted) Navigator.of(context).popUntil((r) => r.isFirst);
  }

  @override
  void dispose() {
    widget.model.removeListener(_moved);
    if (widget.model.joinStep != copper.JoinStep.done) copper.cancelJoin();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
        listenable: widget.model,
        builder: (context, _) {
          final m = widget.model, l = m.look;
          final failed = m.joinStep == copper.JoinStep.failed;
          return Scaffold(
            appBar: AppBar(title: Text(failed ? 'It did not work' : 'Opening your account')),
            body: Padding(
              padding: const EdgeInsets.all(20),
              child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                Text(
                    failed
                        ? m.joinError
                        : m.joinStep == copper.JoinStep.receiving
                            ? 'Receiving your account'
                            : 'Looking for your computer. Keep Copper open there.',
                    style: TextStyle(color: l.foreground, fontSize: 16, height: 1.45)),
                const SizedBox(height: 20),
                if (failed)
                  FilledButton(onPressed: () => Navigator.of(context).pop(), child: const Text('Scan a new code'))
                else
                  const LinearProgressIndicator(),
              ]),
            ),
          );
        },
      );
}
