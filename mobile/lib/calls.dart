// Calls: libjami plays and records the call; the phone's side (Android's Calls.kt, iOS's
// AppDelegate.swift, channel `copper/call`) rings, shows the call (over the lock screen on
// Android) and routes the sound. Video: Android's Video.kt and iOS's AppDelegate.swift
// (channel `copper/video`) run the camera for libjami and show the peer's video in a texture. One call at a time; a
// second caller hears busy.
import 'dart:async';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'model.dart';
import 'screens/chats.dart' show Initial;

/// The bare Jami id of a URI (`ring:<id>`, `jami:<id>`, `<id>@<device>`).
String jamiId(String uri) {
  var s = uri;
  final colon = s.indexOf(':');
  if (colon >= 0) s = s.substring(colon + 1);
  final at = s.indexOf('@');
  if (at >= 0) s = s.substring(0, at);
  return s.toLowerCase();
}

class Call {
  Call(this.id, this.peer, {required this.incoming, required this.state, this.video = false})
      : camera = !incoming && video;
  final String id;

  /// The other side's Jami id.
  final String peer;
  final bool incoming;

  /// libjami's state (INCOMING, CONNECTING, RINGING, CURRENT, …); `ended` once over.
  String state;
  bool muted = false;
  bool speaker = false;

  /// Video: offered by the caller, or ours placed with the camera.
  bool video;

  /// Our camera is on.
  bool camera;

  /// The peer's video, while it comes.
  Remote? remote;

  /// When talking started.
  DateTime? since;

  bool get ringing => incoming && state == 'INCOMING';
  bool get over => state == 'ended';
}

/// The peer's video: libjami's sink `id`, drawn into Flutter texture `texture`.
class Remote {
  Remote(this.id, this.texture, this.width, this.height);
  final String id;
  final int texture;
  final int width, height;
}

/// Our own picture straight from the camera, while it runs. Its buffers are turned
/// `turns` quarter turns from upright (and mirrored, the front camera) unless the texture
/// does that itself (Video.kt says which).
class Preview {
  Preview(Map<Object?, Object?> m)
      : texture = m['texture'] as int,
        width = m['width'] as int,
        height = m['height'] as int,
        turns = m['turns'] as int,
        mirror = m['mirror'] as bool,
        front = m['front'] as bool,
        switching = m['switching'] as bool? ?? false;
  final int texture, width, height, turns;
  /// [switching]: Flip is changing the camera (Android); the picture is hidden meanwhile.
  final bool mirror, front, switching;
}

/// The camera and video textures: Android's Video.kt, iOS's `Video` in AppDelegate.swift.
class VideoBridge {
  VideoBridge(void Function(Preview?) onPreview) {
    if (!supported) return;
    _ch.setMethodCallHandler((c) async {
      if (c.method == 'preview') onPreview(c.arguments == null ? null : Preview(c.arguments as Map<Object?, Object?>));
    });
  }

  static const _ch = MethodChannel('copper/video');

  static bool get supported => Platform.isAndroid || Platform.isIOS;

  Future<T?> _ask<T>(String method, [Map<String, Object>? args]) async {
    if (!supported) return null;
    try {
      return await _ch.invokeMethod<T>(method, args);
    } on PlatformException catch (_) {
      return null;
    } on MissingPluginException catch (_) {
      return null;
    }
  }

  /// The other camera (iOS: libjami knows one camera, the app picks front or back).
  /// The other camera, switched by the app under libjami's one input (the peer's picture
  /// does not stop); false when it cannot (Android: the other camera lacks the size).
  Future<bool> flip() async => await _ask<bool>('flip') ?? Platform.isIOS;

  /// The cameras to libjami (once libjami runs).
  Future<void> init() => _ask<void>('init');

  /// May Copper use the camera (asks the first time)?
  Future<bool> ask() async => await _ask<bool>('ask') ?? false;

  /// The cameras, front first: `{id, front}`.
  Future<List<({String id, bool front})>> cameras() async {
    final l = await _ask<List<Object?>>('cameras') ?? const [];
    return [
      for (final c in l.cast<Map<Object?, Object?>>()) (id: c['id'] as String, front: c['front'] as bool),
    ];
  }

  /// Draw sink `id` into a texture; its id, or null.
  Future<int?> sink(String id, int width, int height) =>
      _ask<int>('sink', {'id': id, 'width': width, 'height': height});
  Future<void> unsink(String id) => _ask<void>('unsink', {'id': id});
  Future<void> reset() => _ask<void>('reset');
}

/// libjami's states after which a call is gone.
const callEnds = {'HUNGUP', 'OVER', 'FAILURE', 'BUSY'};

/// The phone's side: Android and iOS.
class CallBridge {
  CallBridge(void Function(String action, String call) onAction) {
    if (!supported) return;
    _ch.setMethodCallHandler((c) async => onAction(c.method, c.arguments as String));
  }

  static const _ch = MethodChannel('copper/call');
  static bool get supported => Platform.isAndroid || Platform.isIOS;

  Future<void> _say(String method, [Map<String, Object>? args]) async {
    if (!supported) return;
    try {
      await _ch.invokeMethod<void>(method, args);
    } on PlatformException catch (_) {
    } on MissingPluginException catch (_) {
      // A method only one side has (iOS's outgoing, answer and mute go to CallKit).
    }
  }

  Future<void> incoming(String call, String name) => _say('incoming', {'call': call, 'name': name});
  Future<void> outgoing(String call, String name) => _say('outgoing', {'call': call, 'name': name});

  /// The app's Answer button on iOS: CallKit answers, then says `answer` back.
  Future<void> answer() => _say('answer');
  Future<void> mute(bool on) => _say('mute', {'on': on});
  Future<void> active(String call, String name) => _say('active', {'call': call, 'name': name});
  Future<void> speaker(bool on) => _say('speaker', {'on': on});
  Future<void> ended() => _say('ended');

  /// What a notification asked before Dart listened: `{call, action}`.
  Future<Map<String, String>?> ready() async {
    if (!supported) return null;
    final m = await _ch.invokeMethod<Map<Object?, Object?>>('ready');
    return m?.cast<String, String>();
  }
}

/// The call: who, its state or time, and the buttons (Answer and Decline while it rings,
/// and Video when it offers video; microphone, camera, loudspeaker, hang up and the other
/// camera while it goes on). The peer's video fills the screen and ours sits in the
/// corner (a tap turns to the other camera). Closes itself when it ends.
class CallScreen extends StatefulWidget {
  const CallScreen({super.key, required this.model});
  final CopperModel model;

  @override
  State<CallScreen> createState() => _CallScreenState();
}

class _CallScreenState extends State<CallScreen> {
  Timer? _tick;
  bool _closing = false;

  @override
  void initState() {
    super.initState();
    widget.model.callScreen = true;
    _tick = Timer.periodic(const Duration(seconds: 1), (_) => setState(() {}));
    widget.model.addListener(_changed);
  }

  void _changed() {
    final c = widget.model.call;
    if ((c == null || c.over) && !_closing) {
      _closing = true;
      // "Call ended" for a moment.
      Future<void>.delayed(const Duration(milliseconds: 1200), () {
        if (mounted) Navigator.of(context).maybePop();
      });
    }
  }

  @override
  void dispose() {
    widget.model.removeListener(_changed);
    widget.model.callScreen = false;
    _tick?.cancel();
    super.dispose();
  }

  String _status(Call c) {
    switch (c.state) {
      case 'INCOMING':
        return 'calling you';
      case 'RINGING':
        return 'ringing…';
      case 'CURRENT':
        final s = DateTime.now().difference(c.since ?? DateTime.now()).inSeconds;
        String two(int n) => n.toString().padLeft(2, '0');
        return s >= 3600 ? '${s ~/ 3600}:${two(s ~/ 60 % 60)}:${two(s % 60)}' : '${two(s ~/ 60)}:${two(s % 60)}';
      case 'HOLD':
        return 'on hold';
      case 'ended':
        return 'call ended';
      default:
        return 'connecting…';
    }
  }

  @override
  Widget build(BuildContext context) {
    final m = widget.model, l = m.look;
    return ListenableBuilder(
      listenable: m,
      builder: (context, _) {
        final c = m.call ?? m.lastCall;
        final name = c == null ? '' : m.name(c.peer);
        final remote = c == null || c.over ? null : c.remote;
        final preview = c == null || c.over || !c.camera ? null : m.cameraPreview;
        final status = Text(c == null ? '' : _status(c),
            style: TextStyle(color: remote != null ? Colors.white70 : l.quiet, fontSize: 15));
        return PopScope(
          // Back leaves the call going (its notification brings it back).
          child: Scaffold(
            backgroundColor: remote != null ? Colors.black : l.bar,
            body: Stack(children: [
              if (remote != null) Positioned.fill(child: _RemoteView(remote)),
              SafeArea(
                // The whole width, and the buttons' room kept once the call is over, so
                // "call ended" shows where the call was (no jump to the left or down).
                child: SizedBox(
                  width: double.infinity,
                  child: Column(
                    children: [
                      if (remote != null)
                        // The peer's video fills the screen: their name at the top.
                        Padding(
                          padding: const EdgeInsets.fromLTRB(20, 16, 140, 0),
                          child: Row(children: [
                            Flexible(
                              child: Text(name,
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  style: const TextStyle(color: Colors.white, fontSize: 20, shadows: [
                                    Shadow(blurRadius: 6, color: Colors.black54),
                                  ])),
                            ),
                            const SizedBox(width: 10),
                            status,
                          ]),
                        )
                      else ...[
                        const Spacer(flex: 2),
                        Initial(name, model: m, size: 112, seedKey: c?.peer),
                        const SizedBox(height: 24),
                        Text(
                          name,
                          style: TextStyle(color: l.bright, fontSize: 24),
                          textAlign: TextAlign.center,
                        ),
                        const SizedBox(height: 8),
                        status,
                      ],
                      const Spacer(flex: 3),
                      if (c != null)
                        Visibility(
                          visible: !c.over,
                          maintainSize: true,
                          maintainAnimation: true,
                          maintainState: true,
                          child: Padding(
                            padding: const EdgeInsets.only(bottom: 48),
                            child: c.ringing ? _ringing(c) : _talking(c),
                          ),
                        ),
                    ],
                  ),
                ),
              ),
              if (preview != null)
                Positioned(
                  top: MediaQuery.paddingOf(context).top + 12,
                  right: 12,
                  child: GestureDetector(onTap: m.switchCamera, child: _PreviewView(preview)),
                ),
            ]),
          ),
        );
      },
    );
  }

  Widget _ringing(Call c) {
    final m = widget.model, l = m.look;
    return Row(
      mainAxisAlignment: MainAxisAlignment.spaceEvenly,
      children: [
        _Round(icon: Icons.call_end, label: 'Decline', color: l.red, onTap: m.declineCall),
        _Round(icon: Icons.call, label: c.video ? 'Voice' : 'Answer', color: l.good, iconColor: l.background, onTap: m.answerCall),
        if (c.video && VideoBridge.supported)
          _Round(icon: Icons.videocam, label: 'Video', color: l.good, iconColor: l.background, onTap: () => m.answerCall(video: true)),
      ],
    );
  }

  Widget _talking(Call c) {
    final m = widget.model, l = m.look;
    final video = VideoBridge.supported;
    final size = video ? 58.0 : 68.0;
    Widget toggle(IconData icon, String label, bool on, VoidCallback onTap) => _Round(
          icon: icon,
          label: label,
          size: size,
          color: on ? l.foreground : l.raised,
          iconColor: on ? l.bar : l.foreground,
          onTap: onTap,
        );
    return Row(
      mainAxisAlignment: MainAxisAlignment.spaceEvenly,
      children: [
        toggle(c.muted ? Icons.mic_off : Icons.mic, c.muted ? 'Unmute' : 'Mute', c.muted, m.toggleMute),
        if (video)
          toggle(c.camera ? Icons.videocam : Icons.videocam_off, 'Camera', c.camera, m.toggleCamera),
        _Round(icon: Icons.call_end, label: 'Hang up', size: size, color: l.red, onTap: m.hangUp),
        toggle(Icons.volume_up, 'Speaker', c.speaker, m.toggleSpeaker),
        if (video && c.camera) toggle(Icons.cameraswitch, 'Flip', false, m.switchCamera),
      ],
    );
  }
}

/// The peer's video: filling the screen when it is upright like the screen, whole
/// otherwise (a laptop's landscape picture on a phone held upright was cut to its middle
/// third and looked zoomed in, 2026-12-14).
class _RemoteView extends StatelessWidget {
  const _RemoteView(this.r);
  final Remote r;

  @override
  Widget build(BuildContext context) {
    final screen = MediaQuery.sizeOf(context);
    final same = (r.width >= r.height) == (screen.width >= screen.height);
    return FittedBox(
      fit: same ? BoxFit.cover : BoxFit.contain,
      clipBehavior: Clip.hardEdge,
      child: SizedBox(width: r.width.toDouble(), height: r.height.toDouble(), child: Texture(textureId: r.texture)),
    );
  }
}

/// Our own picture, small, upright and mirrored like a mirror (the front camera).
class _PreviewView extends StatelessWidget {
  const _PreviewView(this.p);
  final Preview p;

  @override
  Widget build(BuildContext context) {
    final sideways = p.turns.isOdd;
    final w = (sideways ? p.height : p.width).toDouble(), h = (sideways ? p.width : p.height).toDouble();
    const width = 110.0;
    return ClipRect(
      child: SizedBox(
        width: width,
        height: width * h / w,
        child: FittedBox(
          fit: BoxFit.cover,
          child: ColoredBox(
            color: Colors.black,
            child: AnimatedOpacity(
              opacity: p.switching ? 0 : 1,
              duration: const Duration(milliseconds: 150),
              child: Transform.flip(
                flipX: p.mirror,
                child: RotatedBox(
                  quarterTurns: p.turns,
                  child: SizedBox(width: p.width.toDouble(), height: p.height.toDouble(), child: Texture(textureId: p.texture)),
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

class _Round extends StatelessWidget {
  const _Round(
      {required this.icon, required this.label, required this.color, required this.onTap, this.iconColor, this.size = 68});
  final IconData icon;
  final String label;
  final Color color;
  final Color? iconColor;
  final VoidCallback onTap;
  final double size;

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        Material(
          color: color,
          shape: const RoundedRectangleBorder(),
          child: InkWell(
            customBorder: const RoundedRectangleBorder(),
            onTap: onTap,
            child: SizedBox(width: size, height: size, child: Icon(icon, size: size * 0.44, color: iconColor ?? Colors.white)),
          ),
        ),
        const SizedBox(height: 8),
        Text(label, style: const TextStyle(fontSize: 12)),
      ],
    );
  }
}
