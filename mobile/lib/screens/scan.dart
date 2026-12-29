// The camera, looking for a device's QR code. The picture's brightness goes to Rust
// (`readCode`), a few times a second; nothing is kept.
import 'dart:async';

import 'package:camera/camera.dart';
import 'package:flutter/material.dart';

import '../model.dart';
import '../src/rust/api/copper.dart' as copper;

/// Opens the camera and gives the first code of one of [kinds]; null when closed.
Future<String?> scanCode(BuildContext context, CopperModel model, {required Set<copper.CodeKind> kinds, required String hint}) =>
    Navigator.of(context).push<String>(MaterialPageRoute(builder: (_) => ScanScreen(model: model, kinds: kinds, hint: hint)));

class ScanScreen extends StatefulWidget {
  const ScanScreen({super.key, required this.model, required this.kinds, required this.hint});
  final CopperModel model;
  final Set<copper.CodeKind> kinds;
  final String hint;

  @override
  State<ScanScreen> createState() => _ScanScreenState();
}

class _ScanScreenState extends State<ScanScreen> {
  CameraController? camera;
  String? problem, note;
  bool busy = false, done = false;
  DateTime last = DateTime(0);
  final typed = TextEditingController();

  @override
  void initState() {
    super.initState();
    _open();
  }

  Future<void> _open() async {
    try {
      final all = await availableCameras();
      final back = all.where((c) => c.lensDirection == CameraLensDirection.back).firstOrNull ?? all.firstOrNull;
      if (back == null) {
        setState(() => problem = 'No camera here. Type the code instead.');
        return;
      }
      final c = CameraController(back, ResolutionPreset.high, enableAudio: false, imageFormatGroup: ImageFormatGroup.yuv420);
      await c.initialize();
      if (!mounted) {
        await c.dispose();
        return;
      }
      setState(() => camera = c);
      await c.startImageStream(_look);
    } catch (_) {
      if (mounted) setState(() => problem = 'Copper may not use the camera: allow it in the phone\'s settings, or type the code.');
    }
  }

  Future<void> _look(CameraImage i) async {
    if (busy || done || DateTime.now().difference(last) < const Duration(milliseconds: 180)) return;
    busy = true;
    try {
      final y = i.planes.first;
      final code = await copper.readCode(luma: y.bytes, width: i.width, height: i.height, stride: y.bytesPerRow);
      if (code != null) await _take(code);
    } finally {
      last = DateTime.now();
      busy = false;
    }
  }

  Future<void> _take(String code) async {
    final kind = await copper.codeKind(code: code);
    if (!mounted || done) return;
    if (widget.kinds.contains(kind)) {
      done = true;
      Navigator.of(context).pop(code.trim());
    } else {
      setState(() => note = kind == copper.CodeKind.other
          ? 'This is not a Copper code.'
          : kind == copper.CodeKind.join
              ? 'That device already has the account. Open the code on the new one.'
              : 'That is a new device too. Scan the one that has your account.');
    }
  }

  @override
  void dispose() {
    camera?.dispose();
    typed.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = widget.model.look, c = camera;
    return Scaffold(
      appBar: AppBar(title: const Text('Scan the code')),
      body: SafeArea(
        child: ListView(padding: const EdgeInsets.all(16), children: [
          Text(widget.hint, style: TextStyle(color: l.foreground, fontSize: 16, height: 1.45)),
          const SizedBox(height: 16),
          AspectRatio(
            aspectRatio: 1,
            child: ClipRect(
              child: ColoredBox(
                color: l.card,
                child: c != null
                    ? FittedBox(
                        fit: BoxFit.cover,
                        child: SizedBox(width: c.value.previewSize!.height, height: c.value.previewSize!.width, child: CameraPreview(c)))
                    : Center(
                        child: problem == null
                            ? const CircularProgressIndicator()
                            : Padding(padding: const EdgeInsets.all(24), child: Text(problem!, textAlign: TextAlign.center))),
              ),
            ),
          ),
          const SizedBox(height: 12),
          if (note != null) Text(note!, style: TextStyle(color: l.attention, fontSize: 16)),
          const SizedBox(height: 12),
          TextField(
            controller: typed,
            autocorrect: false,
            decoration: InputDecoration(
              labelText: 'Or paste the code',
              suffixIcon: IconButton(icon: const Icon(Icons.arrow_forward), tooltip: 'Use it', onPressed: () => _take(typed.text)),
            ),
            onSubmitted: _take,
          ),
        ]),
      ),
    );
  }
}
