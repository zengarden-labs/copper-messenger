// Calls (audio for now): libjami plays and records the call; the phone's side (Android's
// Calls.kt, iOS's AppDelegate.swift, channel `copper/call`) rings, shows the call (over the
// lock screen on Android) and routes the sound. One call at a time; a second caller hears busy.
import 'dart:async';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'model.dart';
import 'screens/chats.dart' show Initial;

class Call {
  Call(this.id, this.peer, {required this.incoming, required this.state});
  final String id;

  /// The other side's Jami id.
  final String peer;
  final bool incoming;

  /// libjami's state (INCOMING, CONNECTING, RINGING, CURRENT, …); `ended` once over.
  String state;
  bool muted = false;
  bool speaker = false;

  /// When talking started.
  DateTime? since;

  bool get ringing => incoming && state == 'INCOMING';
  bool get over => state == 'ended';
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

/// The call: who, its state or time, and the buttons (Answer and Decline while it rings;
/// microphone, loudspeaker and hang up while it goes on). Closes itself when it ends.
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
        return PopScope(
          // Back leaves the call going (its notification brings it back).
          child: Scaffold(
            backgroundColor: l.bar,
            body: SafeArea(
              // The whole width, and the buttons' room kept once the call is over, so
              // "call ended" shows where the call was (no jump to the left or down).
              child: SizedBox(
                width: double.infinity,
                child: Column(
                  children: [
                    const Spacer(flex: 2),
                    Initial(name, model: m, size: 112, seedKey: c?.peer),
                    const SizedBox(height: 24),
                    Text(
                      name,
                      style: TextStyle(color: l.bright, fontSize: 24),
                      textAlign: TextAlign.center,
                    ),
                    const SizedBox(height: 8),
                    Text(c == null ? '' : _status(c), style: TextStyle(color: l.quiet, fontSize: 15)),
                    const Spacer(flex: 3),
                    if (c != null)
                      Visibility(
                        visible: !c.over,
                        maintainSize: true,
                        maintainAnimation: true,
                        maintainState: true,
                        child: Padding(
                          padding: const EdgeInsets.only(bottom: 48),
                          child: c.ringing
                              ? Row(
                                  mainAxisAlignment: MainAxisAlignment.spaceEvenly,
                                  children: [
                                    _Round(icon: Icons.call_end, label: 'Decline', color: l.red, onTap: m.declineCall),
                                    _Round(icon: Icons.call, label: 'Answer', color: l.accent, onTap: m.answerCall),
                                  ],
                                )
                              : Row(
                                  mainAxisAlignment: MainAxisAlignment.spaceEvenly,
                                  children: [
                                    _Round(
                                      icon: c.muted ? Icons.mic_off : Icons.mic,
                                      label: c.muted ? 'Unmute' : 'Mute',
                                      color: c.muted ? l.foreground : l.raised,
                                      iconColor: c.muted ? l.bar : l.foreground,
                                      onTap: m.toggleMute,
                                    ),
                                    _Round(icon: Icons.call_end, label: 'Hang up', color: l.red, onTap: m.hangUp),
                                    _Round(
                                      icon: Icons.volume_up,
                                      label: 'Speaker',
                                      color: c.speaker ? l.foreground : l.raised,
                                      iconColor: c.speaker ? l.bar : l.foreground,
                                      onTap: m.toggleSpeaker,
                                    ),
                                  ],
                                ),
                        ),
                      ),
                  ],
                ),
              ),
            ),
          ),
        );
      },
    );
  }
}

class _Round extends StatelessWidget {
  const _Round({required this.icon, required this.label, required this.color, required this.onTap, this.iconColor});
  final IconData icon;
  final String label;
  final Color color;
  final Color? iconColor;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        Material(
          color: color,
          shape: const CircleBorder(),
          child: InkWell(
            customBorder: const CircleBorder(),
            onTap: onTap,
            child: SizedBox(width: 68, height: 68, child: Icon(icon, size: 30, color: iconColor ?? Colors.white)),
          ),
        ),
        const SizedBox(height: 8),
        Text(label, style: const TextStyle(fontSize: 12)),
      ],
    );
  }
}
