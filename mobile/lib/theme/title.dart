// A screen's title in the Copper look (discussion 2026-12-12-phone-shapes, Q4), as the
// Kotlin app's CopperTitle: bold white capitals; slanted, in the slanted bold, torn across
// with an ink shadow and speed lines behind on the right; round, plain bold capitals.
import 'package:flutter/material.dart';

import 'palette.dart';

class CopperTitle extends StatelessWidget {
  const CopperTitle(this.text, {super.key, required this.look});
  final String text;
  final Look look;

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      height: 26 * 1.25 + 14,
      width: double.infinity,
      child: CustomPaint(painter: _TitlePainter(text.toUpperCase(), look)),
    );
  }
}

class _TitlePainter extends CustomPainter {
  _TitlePainter(this.text, this.l);
  final String text;
  final Look l;

  TextPainter _text(Color c) => TextPainter(
        text: TextSpan(
          text: text,
          style: TextStyle(
            fontFamily: 'Google Sans',
            fontSize: 26,
            fontWeight: FontWeight.w700,
            fontStyle: l.slanted ? FontStyle.italic : FontStyle.normal,
            letterSpacing: 26 * 0.03,
            color: c,
            height: 1,
          ),
        ),
        textDirection: TextDirection.ltr,
      )..layout();

  @override
  void paint(Canvas canvas, Size size) {
    const x = 18.0;
    const top = 8.0;
    final slant = l.slanted;
    if (slant) {
      // Speed lines behind, on the right: thin strokes in the wire's glow.
      final lines = Paint()..color = l.wire.withAlpha(0x2e);
      const t = 4.0;
      final b = size.height - 4;
      var lx = size.width * 0.62;
      var i = 0;
      while (lx < size.width) {
        lines.strokeWidth = i.isEven ? 2 : 1;
        canvas.drawLine(Offset(lx + (b - t) * 0.18, t), Offset(lx, b), lines);
        lx += i.isEven ? 12 : 10;
        i++;
      }
    }
    canvas.saveLayer(Offset.zero & size, Paint());
    final fg = _text(l.bright);
    if (slant) _text(l.ink).paint(canvas, const Offset(x + 2, top + 2));
    fg.paint(canvas, const Offset(x, top));
    if (slant) {
      // Torn across: a jagged gap a little above the middle of the letters.
      final tw = fg.width + 4;
      final mid = top + fg.height * 0.5;
      var seed = 0;
      for (final c in text.codeUnits) {
        seed = (31 * seed + c) & 0xffffffff;
      }
      double rnd() {
        seed = (seed * 1103515245 + 12345) & 0xffffffff;
        return ((seed >> 16) & 0x7fff) / 32767;
      }

      final p = Path();
      var px = x - 2;
      p.moveTo(px, mid);
      var up = true;
      while (px < x + tw) {
        px += 4 + rnd() * 7;
        p.lineTo(px, mid + (up ? -1 : 1) * (0.6 + rnd() * 1.6));
        up = !up;
      }
      px = x + tw;
      while (px > x - 2) {
        px -= 4 + rnd() * 7;
        p.lineTo(px, mid + 1.3 + rnd() * 1.4);
      }
      p.close();
      canvas.drawPath(p, Paint()..blendMode = BlendMode.clear);
    }
    canvas.restore();
  }

  @override
  bool shouldRepaint(_TitlePainter o) => o.text != text || o.l.slanted != l.slanted || o.l.p != l.p;
}
