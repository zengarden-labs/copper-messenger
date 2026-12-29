// Settings: one list, each line opens its own screen (account, devices, agents,
// appearance, notifications, about).
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:image_picker/image_picker.dart';
import 'package:url_launcher/url_launcher.dart';

import '../model.dart';
import '../src/rust/api/copper.dart' as copper;
import '../theme/look.dart' show titleFont;
import '../theme/palette.dart';
import '../theme/palettes.g.dart';
import '../theme/title.dart';
import 'chats.dart' show Initial;
import 'backup.dart';
import 'crop.dart';
import 'scan.dart';
import 'welcome.dart';

String _short(String id) => id.length > 8 ? id.substring(0, 8) : id;

class SettingsScreen extends StatelessWidget {
  const SettingsScreen({super.key, required this.model});
  final CopperModel model;

  @override
  Widget build(BuildContext context) {
    final l = model.look, a = model.account;
    void open(Widget page) => Navigator.of(context).push(MaterialPageRoute<void>(builder: (_) => page));
    Widget line(IconData icon, String title, String about, Widget page) => ListTile(
          leading: Icon(icon, color: l.quiet),
          title: Text(title),
          subtitle: about.isEmpty ? null : Text(about, maxLines: 1, overflow: TextOverflow.ellipsis),
          trailing: Icon(Icons.chevron_right, color: l.quiet),
          onTap: () => open(page),
        );
    final devices = [for (final d in a?.devices ?? const <copper.Device>[]) d.name.isEmpty ? _short(d.id) : d.name];
    final muted = model.chats.keys.where(model.isMuted).length;
    return SafeArea(
      bottom: false,
      child: ListView(children: [
        CopperTitle('Settings', look: l),
        if (a != null)
          ListTile(
            minTileHeight: 80,
            leading: Initial(a.displayName.isEmpty ? model.name(a.uri) : a.displayName, model: model, size: 52, seedKey: a.uri),
            title: Text(a.displayName.isEmpty ? 'No name yet' : a.displayName, style: TextStyle(color: l.bright, fontSize: 18, fontWeight: FontWeight.w600)),
            subtitle: Text('${model.username.isEmpty ? _short(a.uri) : '@${model.username}'} · ${stateWord(a.state)}'),
            trailing: Icon(Icons.chevron_right, color: l.quiet),
            onTap: () => open(AccountScreen(model: model)),
          ),
        Divider(color: l.hair),
        line(Icons.devices, 'Devices', '${devices.length} · ${devices.join(', ')}', DevicesScreen(model: model)),
        line(Icons.smart_toy_outlined, 'Agents', model.agentLine, AgentsScreen(model: model)),
        line(Icons.palette_outlined, 'Appearance',
            model.themeChoice == 'desktop' ? 'Same as my desktop' : Palette.named(model.themeChoice)?.title ?? '', AppearanceScreen(model: model)),
        line(Icons.notifications_none, 'Notifications', muted == 0 ? 'Messages and calls' : '$muted muted', NotificationsScreen(model: model)),
        line(Icons.info_outline, 'About', '', AboutCopperScreen(model: model)),
      ]),
    );
  }
}

String stateWord(String s) => switch (s) {
      'REGISTERED' => 'online',
      'TRYING' || 'INITIALIZING' => 'connecting',
      _ => 'not connected',
    };

/// A screen of settings: an app bar and a list, drawn again when the model changes.
class _Page extends StatelessWidget {
  const _Page({required this.model, required this.title, required this.children});
  final CopperModel model;
  final String title;
  final List<Widget> Function(BuildContext context, Look l) children;

  @override
  Widget build(BuildContext context) => ListenableBuilder(
        listenable: model,
        builder: (context, _) => Scaffold(
          appBar: AppBar(title: Text(title)),
          body: SafeArea(top: false, child: ListView(padding: const EdgeInsets.only(bottom: 24), children: children(context, model.look))),
        ),
      );
}

void _tell(BuildContext context, String s) => ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(s)));

class AccountScreen extends StatefulWidget {
  const AccountScreen({super.key, required this.model});
  final CopperModel model;

  @override
  State<AccountScreen> createState() => _AccountScreenState();
}

class _AccountScreenState extends State<AccountScreen> {
  CopperModel get model => widget.model;

  /// The name and picture contacts see.
  Future<void> _profile(String name, bool hasPhoto) async {
    final l = model.look;
    final text = TextEditingController(text: name);
    var photo = '';
    List<int> crop = const [];
    final ok = await showDialog<bool>(
      context: context,
      builder: (context) => StatefulBuilder(
        builder: (context, set) => AlertDialog(
          backgroundColor: l.bar,
          title: const Text('Your profile'),
          content: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.start, children: [
            TextField(controller: text, autofocus: true, decoration: const InputDecoration(labelText: 'Name')),
            const SizedBox(height: 12),
            Text(
                photo == '-'
                    ? 'The picture goes.'
                    : photo.isNotEmpty
                        ? 'New picture chosen.'
                        : hasPhoto
                            ? 'Your picture stays.'
                            : 'No picture.',
                style: TextStyle(color: l.quiet)),
            Wrap(spacing: 8, children: [
              TextButton.icon(
                icon: const Icon(Icons.photo_outlined),
                label: const Text('Choose picture'),
                onPressed: () async {
                  final x = await ImagePicker().pickImage(source: ImageSource.gallery, maxWidth: 2048, maxHeight: 2048);
                  if (x == null || !context.mounted) return;
                  final up = await model.upright(x.path);
                  if (!context.mounted) return;
                  final square = await Navigator.of(context).push<List<int>>(
                      MaterialPageRoute(builder: (_) => CropScreen(path: up, look: model.look)));
                  if (square != null) {
                    set(() {
                      photo = up;
                      crop = square;
                    });
                  }
                },
              ),
              if (hasPhoto || photo.isNotEmpty)
                TextButton.icon(
                  icon: Icon(Icons.delete_outline, color: l.red),
                  label: Text('Remove', style: TextStyle(color: l.red)),
                  onPressed: () => set(() => photo = '-'),
                ),
            ]),
          ]),
          actions: [
            TextButton(onPressed: () => Navigator.pop(context, false), child: const Text('Cancel')),
            TextButton(onPressed: () => Navigator.pop(context, true), child: const Text('Save')),
          ],
        ),
      ),
    );
    final newName = text.text.trim();
    text.dispose();
    if (ok != true) return;
    try {
      await model.setProfile(newName, photo, crop: crop);
    } catch (e) {
      if (mounted) ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('Not saved: $e')));
    }
  }

  @override
  Widget build(BuildContext context) => _Page(
        model: model,
        title: 'Account',
        children: (context, l) {
          final a = model.account;
          if (a == null) return const [];
          Widget pair(String key, String value, {bool copy = false}) => ListTile(
                title: Text(key, style: TextStyle(color: l.quiet, fontSize: 14)),
                subtitle: Text(value, style: TextStyle(color: l.bright, fontSize: 16)),
                trailing: copy ? Icon(Icons.copy, color: l.quiet, size: 20) : null,
                onTap: copy
                    ? () {
                        Clipboard.setData(ClipboardData(text: value));
                        _tell(context, '$key copied');
                      }
                    : null,
              );
          return [
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 20, 16, 12),
              child: Row(children: [
                Initial(a.displayName.isEmpty ? model.name(a.uri) : a.displayName, model: model, size: 72, seedKey: a.uri),
                const SizedBox(width: 16),
                Expanded(
                  child: Text(a.displayName.isEmpty ? 'No name yet' : a.displayName,
                      style: TextStyle(fontFamily: titleFont, color: l.bright, fontSize: 20, fontWeight: FontWeight.w700)),
                ),
                OutlinedButton(onPressed: () => _profile(a.displayName, a.photo.isNotEmpty), child: const Text('Edit')),
              ]),
            ),
            pair('Username', model.username.isEmpty ? 'none' : '@${model.username}', copy: model.username.isNotEmpty),
            pair('Jami ID', a.uri, copy: true),
            pair('State', stateWord(a.state)),
            ListTile(
              leading: Icon(Icons.cloud_upload_outlined, color: l.quiet),
              title: const Text('Back up to GitHub'),
              trailing: Icon(Icons.chevron_right, color: l.quiet),
              onTap: () => Navigator.of(context).push(MaterialPageRoute<void>(builder: (_) => BackupScreen(model: model))),
            ),
            groupLabel('Accounts on this phone', l),
            for (final x in model.accounts)
              ListTile(
                leading: Initial(x.displayName.isEmpty ? x.uri : x.displayName, model: model, seedKey: x.uri),
                title: Text(x.displayName.isNotEmpty
                    ? x.displayName
                    : x.registeredName.isNotEmpty
                        ? x.registeredName
                        : _short(x.uri)),
                subtitle: Text(x.registeredName.isNotEmpty ? '@${x.registeredName}' : _short(x.uri)),
                trailing: x.id == a.id ? Icon(Icons.check, color: l.accent) : null,
                onTap: x.id == a.id
                    ? null
                    : () async {
                        await model.useAccount(x.id);
                        if (context.mounted) Navigator.of(context).popUntil((r) => r.isFirst);
                      },
              ),
            ListTile(
              leading: Icon(Icons.add, color: l.accent),
              title: Text('Add an account', style: TextStyle(color: l.accent, fontWeight: FontWeight.w600)),
              onTap: () => Navigator.of(context).push(MaterialPageRoute<void>(builder: (_) => WelcomeScreen(model: model))),
            ),
          ];
        },
      );
}

/// This account's devices; a new computer gets the account by showing its code here.
class DevicesScreen extends StatelessWidget {
  const DevicesScreen({super.key, required this.model});
  final CopperModel model;

  Future<void> _add(BuildContext context) async {
    final code = await scanCode(context, model,
        kinds: {copper.CodeKind.newDevice},
        hint: 'On the new computer open Copper, choose I already have an account › Use another device, and point the camera at the code. It gets your account and your chats.');
    if (code == null || !context.mounted) return;
    final e = await model.addDevice(code);
    if (e != null && context.mounted) _tell(context, 'Not added: $e');
  }

  Future<void> _remove(BuildContext context, copper.Device d, String name) async {
    final l = model.look;
    final sure = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text('Remove $name?'),
        content: const Text('It loses your account. What it already received stays on it.'),
        actions: [
          TextButton(onPressed: () => Navigator.pop(context, false), child: const Text('Cancel')),
          TextButton(onPressed: () => Navigator.pop(context, true), child: Text('Remove', style: TextStyle(color: l.red))),
        ],
      ),
    );
    if (sure != true) return;
    try {
      await copper.revokeDevice(account: model.account!.id, device: d.id);
    } catch (e) {
      if (context.mounted) _tell(context, 'Not removed: $e');
    }
  }

  @override
  Widget build(BuildContext context) => _Page(
        model: model,
        title: 'Devices',
        children: (context, l) {
          final a = model.account;
          if (a == null) return const [];
          final devices = [...a.devices]..sort((x, y) => x.id == a.deviceId
              ? -1
              : y.id == a.deviceId
                  ? 1
                  : x.name.compareTo(y.name));
          return [
            for (final d in devices)
              ListTile(
                leading: Icon(d.id == a.deviceId ? Icons.smartphone : Icons.devices, color: l.quiet),
                title: Text(d.name.isEmpty ? _short(d.id) : d.name),
                subtitle: Text(d.id == a.deviceId ? 'this phone' : _short(d.id)),
                trailing: d.id == a.deviceId
                    ? null
                    : TextButton(
                        onPressed: () => _remove(context, d, d.name.isEmpty ? _short(d.id) : d.name),
                        child: Text('Remove', style: TextStyle(color: l.red))),
              ),
            Padding(
              padding: const EdgeInsets.all(16),
              child: model.deviceAdded == null
                  ? Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                      Text('Sending your account to the new device', style: TextStyle(color: l.bright, fontSize: 16)),
                      const SizedBox(height: 12),
                      const LinearProgressIndicator(),
                    ])
                  : Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                      if (model.deviceAdded!.isNotEmpty)
                        Padding(
                          padding: const EdgeInsets.only(bottom: 12),
                          child: Text('The new device did not get the account (${model.deviceAdded}). Show a new code there and scan again.',
                              style: TextStyle(color: l.red, fontSize: 16)),
                        ),
                      FilledButton.icon(
                          onPressed: () => _add(context), icon: const Icon(Icons.qr_code_scanner), label: const Text('Add a computer')),
                      const SizedBox(height: 10),
                      Text('Scan the code it shows. For another phone, use the code on a computer: Copper › Settings › Devices › Add a device.',
                          style: TextStyle(color: l.quiet, fontSize: 14, height: 1.45)),
                    ]),
            ),
          ];
        },
      );
}

class AgentsScreen extends StatelessWidget {
  const AgentsScreen({super.key, required this.model});
  final CopperModel model;

  @override
  Widget build(BuildContext context) => _Page(
        model: model,
        title: 'Agents',
        children: (context, l) => [
          for (final a in model.agentCards)
            ListTile(
              minTileHeight: 68,
              leading: Initial(a.name, model: model, size: 44, seedKey: a.uri),
              title: Text(a.name),
              subtitle: Text([a.description, if (a.where.isNotEmpty) a.where].where((x) => x.isNotEmpty).join(' · '), maxLines: 2),
              trailing: Text(a.state, style: TextStyle(color: a.state == 'paused' ? l.quiet : l.good, fontSize: 14)),
            ),
          Padding(
            padding: const EdgeInsets.all(16),
            child: Text(
                model.agentCards.isEmpty
                    ? 'No agents yet. Agents run on your computers: make one in Copper there, in Settings › Agents. You can write to it from here.'
                    : 'Agents run on your computers, where you can change them. Write to them in Chats.',
                style: TextStyle(color: l.quiet, fontSize: 16, height: 1.45)),
          ),
        ],
      );
}

/// The theme: your desktop's, or one chosen here; each tile in its own colours.
class AppearanceScreen extends StatelessWidget {
  const AppearanceScreen({super.key, required this.model});
  final CopperModel model;

  @override
  Widget build(BuildContext context) => _Page(
        model: model,
        title: 'Appearance',
        children: (context, l) {
          final desktop = model.desktopPalette, same = model.themeChoice == 'desktop';
          return [
            groupLabel('Theme', l),
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 16),
              child: Wrap(spacing: 8, runSpacing: 8, children: [
                Choice('Same as my desktop', look: l, on: same, onTap: () => model.setTheme('desktop')),
                Choice('Choose here', look: l, on: !same, onTap: () => same ? model.setTheme(Palette.copper) : null),
              ]),
            ),
            if (same)
              Padding(
                padding: const EdgeInsets.fromLTRB(16, 10, 16, 0),
                child: Text(desktop == null ? 'Your desktop has not said its theme yet: open Copper there.' : 'Now: ${desktop.title}',
                    style: TextStyle(color: l.quiet, fontSize: 14)),
              ),
            Padding(
              padding: const EdgeInsets.all(16),
              child: GridView.extent(
                maxCrossAxisExtent: 200,
                childAspectRatio: 1.3,
                mainAxisSpacing: 12,
                crossAxisSpacing: 12,
                shrinkWrap: true,
                physics: const NeverScrollableScrollPhysics(),
                children: [
                  for (final p in palettes)
                    ThemeTile(p, look: l, on: !same && model.themeChoice == p.name, onTap: () => model.setTheme(p.name)),
                ],
              ),
            ),
          ];
        },
      );
}

/// A theme as a small window in its own colours, and its name.
class ThemeTile extends StatelessWidget {
  const ThemeTile(this.p, {super.key, required this.look, required this.on, required this.onTap});
  final Palette p;
  final Look look;
  final bool on;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final r = Roles.of(p), l = look;
    Widget bar(int c, double w, Alignment at) => Align(alignment: at, child: Container(width: w, height: 11, color: Color(c)));
    return InkWell(
      onTap: onTap,
      child: Container(
        decoration: BoxDecoration(color: l.card, border: Border.all(color: on ? l.fill : l.hair, width: 2)),
        child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
          Expanded(
            child: Row(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
              Container(width: 12, color: Color(r.rail)),
              Container(width: 28, color: Color(r.list)),
              Expanded(
                child: Container(
                  color: Color(r.ground),
                  padding: const EdgeInsets.all(8),
                  child: Column(mainAxisAlignment: MainAxisAlignment.spaceEvenly, crossAxisAlignment: CrossAxisAlignment.stretch, children: [
                    bar(r.card, 54, Alignment.centerLeft),
                    bar(r.mine, 48, Alignment.centerRight),
                    bar(r.agent, 62, Alignment.centerLeft),
                    Row(children: [
                      for (final c in [r.accent, r.good, r.attention, r.information])
                        Container(width: 8, height: 8, margin: const EdgeInsets.only(right: 5), color: Color(c)),
                    ]),
                  ]),
                ),
              ),
            ]),
          ),
          Padding(
            padding: const EdgeInsets.fromLTRB(10, 7, 10, 8),
            child: Text(p.title,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(color: on ? l.accent : l.bright, fontSize: 15, fontWeight: FontWeight.w600)),
          ),
        ]),
      ),
    );
  }
}

class NotificationsScreen extends StatelessWidget {
  const NotificationsScreen({super.key, required this.model});
  final CopperModel model;

  @override
  Widget build(BuildContext context) => _Page(
        model: model,
        title: 'Notifications',
        children: (context, l) {
          final muted = model.chats.values.where((c) => model.isMuted(c.id)).toList();
          return [
            Padding(
              padding: const EdgeInsets.all(16),
              child: Text('Messages, requests and calls notify you, as the phone\'s own settings for Copper allow. Mute a chat from its info screen.',
                  style: TextStyle(color: l.quiet, fontSize: 16, height: 1.45)),
            ),
            if (muted.isNotEmpty) groupLabel('Muted', l),
            for (final c in muted)
              ListTile(
                leading: Initial(model.title(c), model: model, seedKey: c.peers.length == 1 ? c.peers.first : c.id),
                title: Text(model.title(c)),
                trailing: TextButton(onPressed: () => model.setMuted(c, false), child: const Text('Unmute')),
              ),
          ];
        },
      );
}

class AboutCopperScreen extends StatelessWidget {
  const AboutCopperScreen({super.key, required this.model});
  final CopperModel model;

  @override
  Widget build(BuildContext context) => _Page(
        model: model,
        title: 'About',
        children: (context, l) => [
          ListTile(title: const Text('Version'), trailing: FutureBuilder(future: copper.version(), builder: (_, v) => Text(v.data ?? ''))),
          ListTile(
            title: const Text('Source code'),
            subtitle: const Text('github.com/zengarden-labs/copper-messenger'),
            trailing: Icon(Icons.open_in_new, color: l.quiet, size: 20),
            onTap: () => launchUrl(Uri.parse('https://github.com/zengarden-labs/copper-messenger'), mode: LaunchMode.externalApplication),
          ),
          ListTile(
            title: const Text('Licences'),
            subtitle: const Text('Copper is free software (GPL 3)'),
            trailing: Icon(Icons.chevron_right, color: l.quiet),
            onTap: () => showLicensePage(context: context, applicationName: 'Copper'),
          ),
        ],
      );
}
