// The profile picture's square: drag to move the picture, pinch to zoom; Use gives back
// `[x, y, side]` in the picture's pixels. The circle shows what contacts will see.
import 'dart:io';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';

import '../theme/palette.dart';

class CropScreen extends StatefulWidget {
  const CropScreen({super.key, required this.path, required this.look});

  /// An upright picture (no EXIF turn left).
  final String path;
  final Look look;

  @override
  State<CropScreen> createState() => _CropScreenState();
}

class _CropScreenState extends State<CropScreen> {
  final transform = TransformationController();
  ui.Size? picture;
  double? side;

  @override
  void initState() {
    super.initState();
    () async {
      final codec = await ui.instantiateImageCodec(await File(widget.path).readAsBytes());
      final img = (await codec.getNextFrame()).image;
      if (mounted) setState(() => picture = ui.Size(img.width.toDouble(), img.height.toDouble()));
      img.dispose();
      codec.dispose();
    }();
  }

  @override
  void dispose() {
    transform.dispose();
    super.dispose();
  }

  /// The picture's scale when it just covers the square.
  double get _cover => side! / (picture!.width < picture!.height ? picture!.width : picture!.height);

  void _use() {
    final p = picture, s = side;
    if (p == null || s == null) return;
    final m = transform.value;
    final k = m.getMaxScaleOnAxis(), t = m.getTranslation();
    final cover = _cover;
    // The square's corner and side in the shown picture, then in its pixels.
    final x = (-t.x / k) / cover, y = (-t.y / k) / cover, n = (s / k) / cover;
    int clamp(double v, double max) => v.round().clamp(0, max.floor());
    final sidePx = clamp(n, p.shortestSide);
    Navigator.pop(context, [clamp(x, p.width - sidePx), clamp(y, p.height - sidePx), sidePx]);
  }

  @override
  Widget build(BuildContext context) {
    final l = widget.look;
    return Scaffold(
      backgroundColor: Colors.black,
      appBar: AppBar(
        backgroundColor: Colors.black,
        foregroundColor: Colors.white,
        title: const Text('Move and zoom'),
        actions: [TextButton(onPressed: picture == null ? null : _use, child: Text('Use', style: TextStyle(color: l.accent)))],
      ),
      body: picture == null
          ? Center(child: CircularProgressIndicator(color: l.accent))
          : LayoutBuilder(builder: (context, box) {
              final s = (box.maxWidth < box.maxHeight ? box.maxWidth : box.maxHeight) - 32;
              if (side != s) {
                side = s;
                final cover = _cover, w = picture!.width * cover, h = picture!.height * cover;
                // Start on the centre square.
                transform.value = Matrix4.translationValues(-(w - s) / 2, -(h - s) / 2, 0);
              }
              final cover = _cover;
              return Center(
                child: SizedBox.square(
                  dimension: s,
                  child: Stack(children: [
                    ClipRect(
                      child: InteractiveViewer(
                        transformationController: transform,
                        constrained: false,
                        boundaryMargin: EdgeInsets.zero,
                        minScale: 1,
                        maxScale: 6,
                        child: Image.file(File(widget.path),
                            width: picture!.width * cover, height: picture!.height * cover, fit: BoxFit.fill),
                      ),
                    ),
                    IgnorePointer(child: CustomPaint(size: Size.square(s), painter: _Ring())),
                  ]),
                ),
              );
            }),
    );
  }
}

/// Darkens the corners outside the circle contacts will see.
class _Ring extends CustomPainter {
  @override
  void paint(Canvas canvas, Size size) {
    final r = Offset.zero & size;
    final shade = Path()
      ..addRect(r)
      ..addOval(r)
      ..fillType = PathFillType.evenOdd;
    canvas.drawPath(shade, Paint()..color = Colors.black54);
    canvas.drawOval(r.deflate(0.5), Paint()
      ..style = PaintingStyle.stroke
      ..color = Colors.white70);
  }

  @override
  bool shouldRepaint(_Ring old) => false;
}
