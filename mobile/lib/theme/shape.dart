// The one shape that is not a rectangle: main buttons and avatars lean forward, as on the
// desktop (crates/copper/src/ui.rs: `slant`). Everything else is square.
import 'package:flutter/material.dart';

/// How far the top leans to the right, for its height.
const lean = 0.14;

/// Java's String.hashCode: a colour or an order from an id, the same in every app.
int seedOf(String key) {
  var h = 0;
  for (final c in key.codeUnits) {
    h = (31 * h + c) & 0xffffffff;
  }
  return h;
}

Path slantPath(Rect r) {
  final dx = r.height * lean;
  return Path()
    ..moveTo(r.left + dx, r.top)
    ..lineTo(r.right, r.top)
    ..lineTo(r.right - dx, r.bottom)
    ..lineTo(r.left, r.bottom)
    ..close();
}

/// A slanted border: main buttons, the new chat button.
class SlantBorder extends OutlinedBorder {
  const SlantBorder({super.side});

  @override
  EdgeInsetsGeometry get dimensions => EdgeInsets.zero;

  @override
  Path getOuterPath(Rect rect, {TextDirection? textDirection}) => slantPath(rect);

  @override
  Path getInnerPath(Rect rect, {TextDirection? textDirection}) => slantPath(rect);

  @override
  void paint(Canvas canvas, Rect rect, {TextDirection? textDirection}) {}

  @override
  ShapeBorder scale(double t) => this;

  @override
  SlantBorder copyWith({BorderSide? side}) => SlantBorder(side: side ?? this.side);
}

/// An avatar: [child] (an initial or a picture) on [fill], slanted.
class ShapedAvatar extends StatelessWidget {
  const ShapedAvatar({super.key, required this.size, required this.fill, required this.child});
  final double size;
  final Color fill;
  final Widget child;

  @override
  Widget build(BuildContext context) => SizedBox.square(
        dimension: size,
        child: ClipPath(
          clipper: const ShapeBorderClipper(shape: SlantBorder()),
          child: ColoredBox(color: fill, child: Center(child: child)),
        ),
      );
}
