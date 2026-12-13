// Settings: the account (name, username, Jami ID, state), its devices, then the look: the
// theme (Copper's, your desktop's, or one of Omarchy's) and the shape (slanted or round).
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../model.dart';
import '../theme/palette.dart';
import '../theme/palettes.g.dart';

class SettingsScreen extends StatefulWidget {
  const SettingsScreen({super.key, required this.model});
  final CopperModel model;

  @override
  State<SettingsScreen> createState() => _SettingsScreenState();
}

class _SettingsScreenState extends State<SettingsScreen> {
  /// The theme list is open (closed, only the active theme shows).
  bool _themes = false;

  CopperModel get model => widget.model;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: model,
      builder: (context, _) {
        final l = model.look;
        final desktop = Palette.named(model.desktopTheme);
        Widget head(String t) => Padding(
              padding: const EdgeInsets.fromLTRB(16, 20, 16, 8),
              child: Text(t.toUpperCase(), style: TextStyle(color: l.quiet, fontSize: 12, letterSpacing: 1)),
            );
        Widget row(String choice, String title, Palette p, {String? subtitle}) => ListTile(
              leading: Swatch(p, rounded: l.rounded),
              title: Text(title),
              subtitle: subtitle == null ? null : Text(subtitle),
              trailing: model.themeChoice == choice ? Icon(Icons.check, color: l.accent) : null,
              onTap: () {
                model.setTheme(choice);
                setState(() => _themes = false);
              },
            );
        final chosen = model.themeChoice == 'desktop' ? null : Palette.named(model.themeChoice);
        final a = model.account;
        String short(String id) => id.length > 8 ? id.substring(0, 8) : id;
        Widget pair(String key, String value, {bool copy = false}) => ListTile(
              dense: true,
              title: Text(key, style: TextStyle(color: l.quiet)),
              trailing: ConstrainedBox(
                constraints: BoxConstraints(maxWidth: MediaQuery.sizeOf(context).width * 0.6),
                child: Text(value, overflow: TextOverflow.ellipsis, textAlign: TextAlign.end),
              ),
              onLongPress: copy
                  ? () {
                      Clipboard.setData(ClipboardData(text: value));
                      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('$key copied')));
                    }
                  : null,
            );
        final devices = [...?a?.devices]..sort((x, y) => x.id == a!.deviceId
            ? -1
            : y.id == a.deviceId
                ? 1
                : x.name.compareTo(y.name));
        return Scaffold(
          appBar: AppBar(title: const Text('Settings')),
          body: ListView(children: [
            if (a != null) ...[
              head('Account'),
              pair('name', a.displayName.isEmpty ? 'none' : a.displayName),
              pair('username', model.username.isEmpty ? 'none' : model.username),
              pair('Jami ID', a.uri, copy: true),
              pair('state', a.state.toLowerCase()),
              head('Devices'),
              for (final d in devices)
                ListTile(
                  dense: true,
                  title: Text(d.name.isEmpty ? short(d.id) : d.name),
                  trailing: Text(d.id == a.deviceId ? 'this device' : short(d.id),
                      style: TextStyle(color: l.quiet, fontSize: 12)),
                ),
            ],
            head('Theme'),
            if (!_themes)
              // Only the active theme; a tap opens the list.
              ListTile(
                leading: Swatch(chosen ?? desktop ?? Palette.standard, rounded: l.rounded),
                title: Text(chosen?.title ?? 'Same as my desktop'),
                subtitle: chosen != null
                    ? null
                    : Text(desktop == null ? 'not heard from your desktop yet' : desktop.title),
                trailing: Icon(Icons.expand_more, color: l.quiet),
                onTap: () => setState(() => _themes = true),
              )
            else ...[
              // Copper's own first, then your desktop's, then Omarchy's.
              row(Palette.copper, 'Copper', Palette.named(Palette.copper)!),
              const Divider(),
              row('desktop', 'Same as my desktop', desktop ?? Palette.standard,
                  subtitle: desktop == null ? 'not heard from your desktop yet' : desktop.title),
              const Divider(),
              for (final p in palettes)
                if (p.name != Palette.copper) ...[row(p.name, p.title, p), const Divider()],
            ],
            head('Shape'),
            for (final (value, title, about) in [
              ('slant', 'Slanted', 'Leaning, torn, with a hard shadow'),
              ('round', 'Round', 'Circles and soft corners'),
            ])
              ListTile(
                title: Text(title),
                subtitle: Text(about),
                trailing: model.shape == value ? Icon(Icons.check, color: l.accent) : null,
                onTap: () => model.setShape(value),
              ),
          ]),
        );
      },
    );
  }
}

/// A theme in four squares: background, panel, text, accent.
class Swatch extends StatelessWidget {
  const Swatch(this.p, {super.key, this.rounded = false});
  final Palette p;
  final bool rounded;

  @override
  Widget build(BuildContext context) {
    Widget cell(int c) => Container(width: 14, height: 28, color: Color(c));
    return ClipRRect(
      borderRadius: BorderRadius.circular(rounded ? 6 : 0),
      child: Row(mainAxisSize: MainAxisSize.min, children: [
        cell(p.background),
        cell(p.darkBackground),
        cell(p.foreground),
        cell(p.accent),
      ]),
    );
  }
}
