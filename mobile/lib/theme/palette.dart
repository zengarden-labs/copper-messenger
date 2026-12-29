// The colours. A theme is a palette with Omarchy's keys (palettes.g.dart, from
// android/themes, or the desktop's own, sent by it); the screens draw with roles worked out
// from it. [Roles.of] is copper_theme's `Roles::of` in Dart, tested against the same file
// (crates/copper-theme/roles.txt), so the phone and the desktop show the same colours.
import 'dart:math' as math;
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
    required this.green,
    required this.blue,
    required this.yellow,
    required this.orange,
    required this.magenta,
  });

  final String name;
  final bool dark;
  final int background, darkBackground, darkerBackground, lighterBackground;
  final int foreground, brightForeground, darkForeground, accent, red;
  final int green, blue, yellow, orange, magenta;

  /// Copper's own theme, where the phone starts.
  static const copper = 'copper';

  static Palette? named(String name) {
    for (final p in palettes) {
      if (p.name == name) return p;
    }
    return null;
  }

  static Palette get standard => named(copper)!;

  /// The palette your desktop sends (its theme's keys as "#rrggbb"); null when one is
  /// missing.
  static Palette? sent(String name, bool dark, Map<String, dynamic> colors) {
    var whole = true;
    int c(String key) {
      final v = colors[key];
      final n = v is String && v.length == 7 && v.startsWith('#') ? int.tryParse(v.substring(1), radix: 16) : null;
      if (n == null) whole = false;
      return 0xff000000 | (n ?? 0);
    }

    final p = Palette(
      name: name,
      dark: dark,
      background: c('background'),
      darkBackground: c('dark_background'),
      darkerBackground: c('darker_background'),
      lighterBackground: c('lighter_background'),
      foreground: c('foreground'),
      brightForeground: c('bright_foreground'),
      darkForeground: c('dark_foreground'),
      accent: c('accent'),
      red: c('red'),
      green: c('green'),
      blue: c('blue'),
      yellow: c('yellow'),
      orange: c('orange'),
      magenta: c('magenta'),
    );
    return whole ? p : null;
  }

  /// "tokyo-night" → "Tokyo Night".
  String get title =>
      name.split(RegExp('[-_ ]')).where((w) => w.isNotEmpty).map((w) => w[0].toUpperCase() + w.substring(1)).join(' ');
}

int _ch(int c, int s) => (c >> s) & 0xff;

/// From [a] to [b]: 0 gives a, 1 gives b.
int mix(int a, int b, double t) {
  int one(int s) => (_ch(a, s) + (_ch(b, s) - _ch(a, s)) * t).round() << s;
  return 0xff000000 | one(16) | one(8) | one(0);
}

double _lum(int c) {
  double f(int s) {
    final v = _ch(c, s) / 255;
    return v <= 0.03928 ? v / 12.92 : math.pow((v + 0.055) / 1.055, 2.4).toDouble();
  }

  return 0.2126 * f(16) + 0.7152 * f(8) + 0.0722 * f(0);
}

/// The contrast between two colours (WCAG), 1 (none) to 21.
double contrast(int a, int b) {
  final x = _lum(a), y = _lum(b);
  return (math.max(x, y) + 0.05) / (math.min(x, y) + 0.05);
}

/// [c], moved toward white (dark themes) or black until it reads on [ground].
int readable(int c, int ground, bool dark, double least) {
  final to = dark ? 0xffffffff : 0xff000000;
  for (var i = 0; i <= 40; i++) {
    final x = mix(c, to, i / 40);
    if (contrast(x, ground) >= least) return x;
  }
  return to;
}

double _hue(int c) {
  final r = _ch(c, 16) / 255, g = _ch(c, 8) / 255, b = _ch(c, 0) / 255;
  final hi = math.max(r, math.max(g, b)), d = hi - math.min(r, math.min(g, b));
  if (d <= 1e-7) return 0;
  final h = hi == r
      ? ((g - b) / d) % 6
      : hi == g
          ? (b - r) / d + 2
          : (r - g) / d + 4;
  return h / 6;
}

/// What the interface draws with; the screens know these, never a theme's colour.
class Roles {
  const Roles._({
    required this.rail,
    required this.list,
    required this.ground,
    required this.card,
    required this.raised,
    required this.well,
    required this.hair,
    required this.edge,
    required this.text,
    required this.quiet,
    required this.accent,
    required this.accentText,
    required this.onAccent,
    required this.mine,
    required this.agent,
    required this.good,
    required this.attention,
    required this.information,
    required this.newGround,
    required this.danger,
  });

  final int rail, list, ground, card, raised, well, hair, edge, text, quiet, accent, accentText, onAccent;
  final int mine, agent, good, attention, information, newGround, danger;

  factory Roles.of(Palette p) {
    final d = p.dark, bg = p.background, fg = p.foreground, raised = p.lighterBackground;
    double pick(double dark, double light) => d ? dark : light;
    // Every text must read on every fill it sits on.
    int read(int c, [List<int> more = const []]) {
      for (final g in [p.darkerBackground, p.darkBackground, bg, raised, ...more]) {
        c = readable(c, g, d, 4.5);
      }
      return c;
    }

    final turn = (_hue(p.accent) - _hue(p.blue)).abs();
    // A blue accent would make an agent's box look like yours: orange there.
    final warm = math.min(turn, 1 - turn) < 0.1 ? p.orange : p.accent;
    final mine = mix(bg, p.blue, pick(0.22, 0.20)), agent = mix(bg, warm, pick(0.17, 0.20));
    final ink = d ? p.darkerBackground : 0xff1a1a1a;
    return Roles._(
      rail: p.darkerBackground,
      list: p.darkBackground,
      ground: bg,
      card: mix(bg, raised, 0.45),
      raised: raised,
      well: d ? p.darkerBackground : 0xffffffff,
      hair: mix(bg, fg, 0.13),
      edge: mix(bg, fg, 0.30),
      text: readable(readable(read(fg), raised, d, pick(7, 5.5)), mine, d, 4.5),
      quiet: read(p.darkForeground, [mine, agent]),
      accent: p.accent,
      accentText: read(mix(p.accent, fg, 0.12), [agent, mine]),
      onAccent: contrast(ink, p.accent) >= contrast(0xffffffff, p.accent) ? ink : 0xffffffff,
      mine: mine,
      agent: agent,
      good: read(p.green),
      attention: read(p.yellow),
      information: read(p.blue),
      newGround: read(p.magenta),
      danger: read(p.red),
    );
  }

  /// In roles.txt's order.
  List<int> get all => [
        rail, list, ground, card, raised, well, hair, edge, text, quiet, accent, accentText, onAccent, //
        mine, agent, good, attention, information, newGround, danger,
      ];
}

/// The colours in use, as the screens ask for them.
class Look {
  Look(this.p) : r = Roles.of(p);
  final Palette p;
  final Roles r;

  Color get background => Color(r.ground);

  /// Lists and their rows.
  Color get panel => Color(r.list);

  /// Bars, sheets, the places at the bottom.
  Color get bar => Color(r.rail);
  Color get card => Color(r.card);
  Color get raised => Color(r.raised);
  Color get well => Color(r.well);
  Color get hair => Color(r.hair);
  Color get edge => Color(r.edge);
  Color get foreground => Color(r.text);
  Color get bright => Color(r.text);
  Color get quiet => Color(r.quiet);

  /// The accent as a fill (what is on it: [onFill]), and as text or an icon.
  Color get fill => Color(r.accent);
  Color get onFill => Color(r.onAccent);
  Color get accent => Color(r.accentText);
  Color get red => Color(r.danger);

  /// Message boxes: yours, an agent's, theirs.
  Color get mine => Color(r.mine);
  Color get agent => Color(r.agent);
  Color get theirs => card;

  Color get good => Color(r.good);
  Color get attention => Color(r.attention);
  Color get information => Color(r.information);
  Color get newGround => Color(r.newGround);
}
