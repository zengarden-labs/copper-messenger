// The copper wire round the screen (discussion 2026-12-12-phone-shapes, Q2), as the Kotlin
// app's CopperEdge: a 2 px wire along the display's rounded edge, in the wire's colour with
// bright reflections at rest. It is the feedback for what you cannot see:
//
// - a message arrives (its notification shows): verdigris sweeps round twice;
// - you send a message: copper runs round once, fast;
// - a call runs: blue circles while it lasts;
// - you record a voice message: it pulses red, slowly.
//
// main.dart lays it over every screen; it takes no touches.
import 'dart:io';
import 'dart:math' as math;

import 'package:flutter/material.dart';

import 'palette.dart';

enum EdgeMode { rest, message, sent, call, recording }

/// What the edge shows; anything may call it.
class Edge {
  static final _flash = ValueNotifier<(EdgeMode, int)>((EdgeMode.rest, 0));
  static final calling = ValueNotifier(false);
  static final recording = ValueNotifier(false);
  static int _n = 0;

  /// A message arrived somewhere you are not looking.
  static void messageArrived() => _flash.value = (EdgeMode.message, ++_n);

  /// You sent a message.
  static void sent() => _flash.value = (EdgeMode.sent, ++_n);

  static void call(bool on) => calling.value = on;
  static void record(bool on) => recording.value = on;
}

class EdgeWire extends StatefulWidget {
  const EdgeWire({super.key, required this.look});
  final Look look;

  @override
  State<EdgeWire> createState() => _EdgeWireState();
}

class _EdgeWireState extends State<EdgeWire> with SingleTickerProviderStateMixin {
  late final AnimationController _a = AnimationController(vsync: this);
  EdgeMode _mode = EdgeMode.rest;

  @override
  void initState() {
    super.initState();
    Edge._flash.addListener(_flashed);
    Edge.calling.addListener(_settle);
    Edge.recording.addListener(_settle);
    _a.addStatusListener((s) {
      if (s == AnimationStatus.completed && (_mode == EdgeMode.message || _mode == EdgeMode.sent)) {
        _mode = EdgeMode.rest;
        _settle();
      }
    });
    _settle();
  }

  @override
  void dispose() {
    Edge._flash.removeListener(_flashed);
    Edge.calling.removeListener(_settle);
    Edge.recording.removeListener(_settle);
    _a.dispose();
    super.dispose();
  }

  void _flashed() {
    if (Edge.recording.value) return;
    _start(Edge._flash.value.$1);
  }

  /// Back to what lasts: recording, a call, or rest (a flash ends first).
  void _settle() {
    final m = Edge.recording.value ? EdgeMode.recording : Edge.calling.value ? EdgeMode.call : EdgeMode.rest;
    if ((_mode == EdgeMode.message || _mode == EdgeMode.sent) && _a.isAnimating) return;
    if (m == _mode && (m == EdgeMode.rest || _a.isAnimating)) return;
    _start(m);
  }

  void _start(EdgeMode m) {
    setState(() => _mode = m);
    _a.stop();
    _a.value = 0;
    switch (m) {
      case EdgeMode.rest:
        break;
      case EdgeMode.message:
        _a.duration = const Duration(milliseconds: 2600);
        _a.forward();
      case EdgeMode.sent:
        _a.duration = const Duration(milliseconds: 700);
        _a.forward();
      case EdgeMode.call:
        _a.duration = const Duration(milliseconds: 3200);
        _a.repeat();
      case EdgeMode.recording:
        _a.duration = const Duration(milliseconds: 1600);
        _a.repeat(reverse: true);
    }
  }

  @override
  Widget build(BuildContext context) {
    return IgnorePointer(
      child: AnimatedBuilder(
        animation: _a,
        builder: (context, _) => CustomPaint(
          size: Size.infinite,
          painter: _WirePainter(look: widget.look, mode: _mode, t: _a.value),
        ),
      ),
    );
  }
}

class _WirePainter extends CustomPainter {
  _WirePainter({required this.look, required this.mode, required this.t});
  final Look look;
  final EdgeMode mode;
  final double t;

  /// The screen's corner: Flutter cannot ask it, so a usual one per platform.
  static double get _corner => Platform.isIOS ? 44 : 28;

  Color get _base => switch (mode) {
        EdgeMode.message => look.verdigris,
        EdgeMode.call => look.cupric,
        EdgeMode.recording => look.red,
        _ => look.wire,
      };

  @override
  void paint(Canvas canvas, Size size) {
    if (size.isEmpty) return;
    var width = 2.0;
    var alpha = 1.0;
    var turns = 0.0;
    switch (mode) {
      case EdgeMode.recording:
        alpha = 0.35 + 0.65 * t;
        width = 2 + t;
      case EdgeMode.message:
        turns = 2 * t;
      case EdgeMode.sent || EdgeMode.call:
        turns = t;
      case EdgeMode.rest:
        break;
    }
    final base = _base;
    final dark = Color.lerp(base, Colors.black, 0.5)!;
    final light = Color.lerp(base, Colors.white, 0.8)!;
    final colors = [dark, base, light, base, dark, base, light, base, dark, base, light, base, dark];
    const stops = [0.0, .08, .10, .13, .30, .46, .49, .53, .70, .86, .88, .91, 1.0];
    final rect = (Offset.zero & size).deflate(width / 2);
    final paint = Paint()
      ..style = PaintingStyle.stroke
      ..strokeWidth = width
      ..shader = SweepGradient(
        colors: [for (final c in colors) c.withValues(alpha: alpha)],
        stops: stops,
        transform: GradientRotation(turns * 2 * math.pi),
      ).createShader(Offset.zero & size);
    final r = math.max(0.0, _corner - width / 2);
    canvas.drawRRect(RRect.fromRectAndRadius(rect, Radius.circular(r)), paint);
  }

  @override
  bool shouldRepaint(_WirePainter o) => o.t != t || o.mode != mode || o.look.p != look.p;
}
