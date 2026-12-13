// The Copper look's shapes (discussion 2026-12-12-phone-shapes), as the Kotlin app draws
// them (android/overlay/.../copper/CopperShape.kt, the same numbers and seeds, so a contact's
// avatar tears the same way in both apps):
//
// - slanted (the default): parallelograms leaning forward, 12° for buttons, avatars and
//   chips, 6° for bubbles and cards; text stays upright. Torn, medium strength, each its
//   own way from a seed (a message's or a contact's id). A hard ink shadow under buttons,
//   avatars and your bubbles;
// - round: circles and soft corners, no tear, no shadow.
import 'dart:math' as math;

import 'package:flutter/material.dart';

enum Kind {
  button(12, true),
  avatar(12, true),
  chip(12, true),
  bubble(6, true),
  card(6, false);

  const Kind(this.slant, this.torn);
  final double slant;
  final bool torn;
}

/// The tear's strength: the mock-up's "medium" (no option to change it).
const tear = 0.6;

/// Java's String.hashCode, the Kotlin app's seed.
int seedOf(String key) {
  var h = 0;
  for (final c in key.codeUnits) {
    h = (31 * h + c) & 0xffffffff;
  }
  return h;
}

/// mulberry32, the mock-up's random numbers.
class _Rnd {
  _Rnd(int seed) : s = seed & 0xffffffff;
  int s;

  double next() {
    s = (s + 0x6D2B79F5) & 0xffffffff;
    var t = ((s ^ (s >> 15)) * (1 | s)) & 0xffffffff;
    t = ((t + (((t ^ (t >> 7)) * (61 | t)) & 0xffffffff)) & 0xffffffff) ^ t;
    return ((t ^ (t >> 14)) & 0xffffffff) / 4294967296.0;
  }
}

/// The outline of a w×h box torn with strength q: points along the edges, some pulled in
/// (bites), clockwise from the top left.
List<Offset> _rectTear(double w, double h, double q, _Rnd r) {
  final len = [w, h, w, h];
  final starts = [0.0, w, w + h, 2 * w + h];
  final perimeter = 2 * (w + h);
  final ev = <(double, double)>[for (final s in starts) (s, 0)];
  final k = math.max(1, ((1 + (r.next() * 3).floorToDouble() + (w * h > 2500 ? 1 : 0)) * (q < 1 ? 0.6 : 1)).round());
  final m = math.min(w, h);
  for (var i = 0; i < k; i++) {
    final e = (r.next() * 4).floor().clamp(0, 3);
    final l = len[e];
    final bw = math.min(l * 0.5, (5 + r.next() * math.max(6.0, l * 0.22)) * (0.5 + q * 0.5));
    final st = bw * 0.3 + r.next() * (l - bw * 1.6);
    final s0 = starts[e] + math.max(0.5, st);
    final d = math.min(m * 0.3, (2 + r.next() * m * 0.22) * q);
    ev.add((s0, 0));
    ev.add((s0 + bw * 0.3, d * (0.5 + r.next() * 0.4)));
    ev.add((s0 + bw * 0.55, d));
    ev.add((s0 + bw * 0.8, d * (0.3 + r.next() * 0.5)));
    ev.add((s0 + bw, 0));
  }
  for (var i = 0; i < 10; i++) {
    ev.add((r.next() * perimeter, r.next() * 1.4 * q));
  }
  ev.sort((a, b) => a.$1.compareTo(b.$1));
  return [
    for (final (s0, d) in ev)
      () {
        var s = math.min(s0, perimeter - 0.01);
        var e = 0;
        while (e < 3 && s > len[e]) {
          s -= len[e];
          e++;
        }
        return switch (e) {
          0 => Offset(s, d),
          1 => Offset(w - d, s),
          2 => Offset(w - s, h - d),
          _ => Offset(d, h - s),
        };
      }(),
  ];
}

/// The shape of [kind] in [r]. Slanted: a parallelogram leaning forward, torn by [seed];
/// round: a circle for an avatar (and square buttons), else a rounded rectangle.
Path shapePath(Kind kind, Rect r, int seed, {required bool slanted, bool? torn, double? radius}) {
  var left = r.left, top = r.top, w = r.width, h = r.height;
  final p = Path();
  if (w <= 0 || h <= 0) return p;
  if (!slanted) {
    if (kind == Kind.avatar || ((w - h).abs() < 2 && kind == Kind.button)) {
      final s = math.min(w, h);
      return p..addOval(Rect.fromCenter(center: r.center, width: s, height: s));
    }
    final rr = radius ?? (kind == Kind.bubble || kind == Kind.card ? 16 : h / 2);
    return p..addRRect(RRect.fromRectAndRadius(r, Radius.circular(rr)));
  }
  final lean = math.tan(kind.slant * math.pi / 180);
  if (kind == Kind.avatar) {
    // As high as it is wide: a square side s leaning by s·tan(12°), centred in the box.
    final s = math.min(h, w / (1 + lean));
    left += (w - s * (1 + lean)) / 2;
    top += (h - s) / 2;
    w = s * (1 + lean);
    h = s;
  }
  // Tall bubbles and cards lean no more than 10, so their text stays inside.
  final dx = kind == Kind.avatar ? h * lean : math.min(math.min(w * 0.3, 10.0), h * lean);
  final pts = (torn ?? kind.torn)
      ? _rectTear(w, h, tear, _Rnd(seed))
      : [Offset.zero, Offset(w, 0), Offset(w, h), Offset(0, h)];
  for (final (i, o) in pts.indexed) {
    final px = left + o.dx * (w - dx) / w + (h - o.dy) / h * dx;
    final py = top + o.dy;
    i == 0 ? p.moveTo(px, py) : p.lineTo(px, py);
  }
  return p..close();
}

/// A border in the Copper shape, for buttons, bubbles and chips: [ink] draws the hard
/// shadow under it (slanted only), [rim] a thin line round it.
class CopperBorder extends OutlinedBorder {
  const CopperBorder({
    required this.kind,
    required this.slanted,
    this.seed = 0,
    this.ink,
    this.rim,
    this.torn,
    this.radius,
    super.side,
  });

  final Kind kind;
  final bool slanted;
  final int seed;
  final Color? ink;
  final Color? rim;
  final bool? torn;
  final double? radius;

  /// The ink shadow's offset (the shape leaves that much room for it).
  double get _off => slanted && ink != null ? (kind == Kind.avatar ? 2 : 3) : 0;

  Rect _shape(Rect r) => Rect.fromLTWH(r.left, r.top, r.width - _off, r.height - _off);

  @override
  EdgeInsetsGeometry get dimensions => EdgeInsets.zero;

  @override
  Path getOuterPath(Rect rect, {TextDirection? textDirection}) =>
      shapePath(kind, _shape(rect), seed, slanted: slanted, torn: torn, radius: radius);

  @override
  Path getInnerPath(Rect rect, {TextDirection? textDirection}) => getOuterPath(rect);

  @override
  void paint(Canvas canvas, Rect rect, {TextDirection? textDirection}) {
    final shape = getOuterPath(rect);
    if (_off > 0) {
      // Under the fill: what the offset copy shows outside the shape.
      final shadow = Path.combine(PathOperation.difference, shape.shift(Offset(_off, _off)), shape);
      canvas.drawPath(shadow, Paint()..color = ink!);
    }
    if (rim != null) {
      canvas.drawPath(shape, Paint()
        ..color = rim!
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.5);
    }
  }

  @override
  ShapeBorder scale(double t) => this;

  @override
  CopperBorder copyWith({BorderSide? side}) => CopperBorder(
      kind: kind, slanted: slanted, seed: seed, ink: ink, rim: rim, torn: torn, radius: radius, side: side ?? this.side);

  @override
  bool operator ==(Object other) =>
      other is CopperBorder &&
      other.kind == kind &&
      other.slanted == slanted &&
      other.seed == seed &&
      other.ink == ink &&
      other.rim == rim &&
      other.torn == torn &&
      other.radius == radius;

  @override
  int get hashCode => Object.hash(kind, slanted, seed, ink, rim, torn, radius);
}

/// An avatar in the app's shape: [child] (an initial or a picture) clipped to it, a 1 px
/// rim in [rim] (none when null), the ink shadow when slanted. As wide as [size] × 1.2
/// when slanted, so the lean fits; [size] high.
class ShapedAvatar extends StatelessWidget {
  const ShapedAvatar({
    super.key,
    required this.seed,
    required this.slanted,
    required this.size,
    required this.fill,
    required this.ink,
    required this.child,
    this.rim,
  });

  final int seed;
  final bool slanted;
  final double size;
  final Color fill, ink;
  final Color? rim;
  final Widget child;

  static double widthFor(double size, bool slanted) => slanted ? size * 1.2 + 2 : size;

  @override
  Widget build(BuildContext context) {
    final w = widthFor(size, slanted);
    return SizedBox(
      width: w,
      height: size,
      child: CustomPaint(
        painter: _AvatarPainter(seed: seed, slanted: slanted, fill: fill, ink: ink, rim: rim),
        child: ClipPath(
          clipper: _AvatarClip(seed: seed, slanted: slanted, rim: rim != null),
          child: Center(child: child),
        ),
      ),
    );
  }
}

Rect _avatarBox(Size s, bool slanted) => Rect.fromLTWH(0, 0, s.width - (slanted ? 2 : 0), s.height - (slanted ? 2 : 0));

Path _innerOf(Path outer, Rect box) {
  // The rim's 1 px: the shape scaled in round its middle.
  final sx = (box.width - 2) / box.width, sy = (box.height - 2) / box.height;
  final c = box.center;
  final m = Matrix4.identity()
    ..translate(c.dx, c.dy)
    ..scale(sx, sy)
    ..translate(-c.dx, -c.dy);
  return outer.transform(m.storage);
}

class _AvatarPainter extends CustomPainter {
  _AvatarPainter({required this.seed, required this.slanted, required this.fill, required this.ink, this.rim});
  final int seed;
  final bool slanted;
  final Color fill, ink;
  final Color? rim;

  @override
  void paint(Canvas canvas, Size size) {
    final box = _avatarBox(size, slanted);
    final outer = shapePath(Kind.avatar, box, seed, slanted: slanted);
    if (slanted) canvas.drawPath(outer.shift(const Offset(2, 2)), Paint()..color = ink);
    if (rim != null) {
      canvas.drawPath(outer, Paint()..color = rim!);
      canvas.drawPath(_innerOf(outer, box), Paint()..color = fill);
    } else {
      canvas.drawPath(outer, Paint()..color = fill);
    }
  }

  @override
  bool shouldRepaint(_AvatarPainter o) =>
      o.seed != seed || o.slanted != slanted || o.fill != fill || o.ink != ink || o.rim != rim;
}

class _AvatarClip extends CustomClipper<Path> {
  _AvatarClip({required this.seed, required this.slanted, required this.rim});
  final int seed;
  final bool slanted, rim;

  @override
  Path getClip(Size size) {
    final box = _avatarBox(size, slanted);
    final outer = shapePath(Kind.avatar, box, seed, slanted: slanted);
    return rim ? _innerOf(outer, box) : outer;
  }

  @override
  bool shouldReclip(_AvatarClip o) => o.seed != seed || o.slanted != slanted || o.rim != rim;
}
