// One Omarchy theme's colours by role (palettes.g.dart, from android/themes) and the
// roles the screens use, as on iOS (ios/app/Sources/Copper/Theme.swift) and Android
// (android/tools/brand.py): flat fills, hairlines, the accent for state and the main
// action, your bubbles a little accent, theirs the panel's fill.
import 'dart:ui';

import 'palettes.g.dart';

class Palette {
  const Palette({
    required this.name,
    required this.dark,
    required this.background,
    required this.darkBackground,
    required this.darkerBackground,
    required this.lighterBackground,
    required this.foreground,
    required this.brightForeground,
    required this.darkForeground,
    required this.accent,
    required this.red,
    this.green,
    this.blue,
    this.roles = const {},
  });

  final String name;
  final bool dark;
  final int background, darkBackground, darkerBackground, lighterBackground;
  final int foreground, brightForeground, darkForeground, accent, red;
  final int? green, blue;

  /// Roles a theme sets itself (copper.toml's `role_` lines, brand.py's names).
  final Map<String, int> roles;

  /// Copper's own theme, the phone's default (discussion 2026-12-12-phone-shapes, Q1).
  static const copper = 'copper';

  /// When the desktop's theme is not known yet (crates/copper-theme: Palette::default).
  static const fallback = 'tokyo-night';

  static Palette? named(String name) {
    for (final p in palettes) {
      if (p.name == name) return p;
    }
    return null;
  }

  static Palette get standard => named(fallback)!;

  Color? role(String name) => roles[name] == null ? null : Color(roles[name]!);

  /// "tokyo-night" → "Tokyo Night".
  String get title => name.split('-').map((w) => w.isEmpty ? w : w[0].toUpperCase() + w.substring(1)).join(' ');
}

/// The colours in use, and the shapes: slanted and torn (the Copper look's default) or
/// round (discussion 2026-12-12-phone-shapes, Q1 and Q3).
class Look {
  const Look(this.p, {this.rounded = false, this.slanted = true});
  final Palette p;

  /// The desktop's "rounded corners" option; square otherwise (Omarchy's look).
  final bool rounded;

  /// Slanted (parallelograms, torn) or round (circles, soft corners).
  final bool slanted;

  Color get background => Color(p.background);

  /// Lists and their rows (the desktop's dark_background).
  Color get panel => p.role('copper_panel') ?? Color(p.darkBackground);

  /// Bars (darker_background).
  Color get bar => p.role('copper_bar') ?? Color(p.darkerBackground);
  Color get raised => Color(p.lighterBackground);
  Color get foreground => Color(p.foreground);
  Color get bright => Color(p.brightForeground);
  Color get quiet => Color(p.darkForeground);
  Color get accent => Color(p.accent);
  Color get red => p.role('copper_red') ?? Color(p.red);

  /// Where two areas of one fill meet.
  Color get hair => p.role('copper_hair') ?? Color(_mix(p.background, p.foreground, 0.07));

  /// Your messages: the desktop's `sent`.
  Color get mine => p.role('conversation_primary_background') ?? Color(_mix(p.darkBackground, p.accent, 0.10));

  /// Their messages.
  Color get theirs => p.role('conversation_secondary_background') ?? raised;

  /// Buttons, the new chat button, the selected chip: flat, with [onFill] on them.
  Color get fill => p.role('copper_fill') ?? accent;
  Color get onFill => p.role('fab_text_color') ?? background;

  /// The avatar rim at rest and the edge wire at rest.
  Color get rim => p.role('copper_rim') ?? accent;
  Color get wire => p.role('copper_wire') ?? accent;

  /// The hard shadow under slanted buttons, avatars and your bubbles.
  Color get ink => p.role('copper_ink') ?? const Color(0xff000000);

  /// The edge's feedback: a message arrived, a call, recording.
  Color get verdigris => p.role('copper_verdigris') ?? (p.green == null ? accent : Color(p.green!));
  Color get cupric => p.role('copper_cupric') ?? (p.blue == null ? accent : Color(p.blue!));

  double get radius => rounded ? 8 : 0;

  static int _mix(int a, int b, double t) {
    int ch(int s) {
      final x = (a >> s) & 0xff, y = (b >> s) & 0xff;
      return ((x + (y - x) * t).round() & 0xff) << s;
    }

    return 0xff000000 | ch(16) | ch(8) | ch(0);
  }
}
