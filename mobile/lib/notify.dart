// Notifications: Android's Notify.kt and iOS's AppDelegate.swift (no push there: while the
// app runs, and when iOS wakes it for a background refresh, which calls [onWake]).
// One per conversation with its unread messages, in Android's messaging style, with
// Reply; none for the conversation on screen; cleared when it opens.
import 'dart:io';

import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

class Line {
  Line(this.who, this.text, this.time, {this.mine = false});
  final String who, text;
  final int time;
  final bool mine;

  Map<String, Object> get map => {'who': who, 'text': text, 'time': time, 'mine': mine};
}

class Notifier {
  Notifier({required this.onOpen, required this.onReply, required this.onWake, required this.onSeen}) {
    if (!supported) return;
    _ch.setMethodCallHandler((call) async {
      switch (call.method) {
        case 'open':
          final chat = call.arguments as String;
          if (chat.isNotEmpty) onOpen(chat);
        case 'reply':
          final a = (call.arguments as Map).cast<String, Object?>();
          await onReply(a['chat']! as String, a['text']! as String);
        case 'wake':
          onWake();
      }
    });
    _lifecycle = AppLifecycleListener(onStateChange: (s) {
      foreground = s == AppLifecycleState.resumed;
      if (foreground && open != null) {
        clear(open!);
        onSeen(open!);
      }
    });
  }

  static const _ch = MethodChannel('copper/notify');
  static bool get supported => Platform.isAndroid || Platform.isIOS;

  final void Function(String chat) onOpen;
  final Future<void> Function(String chat, String text) onReply;
  final void Function() onWake;
  /// The app came back with [chat] on screen.
  final void Function(String chat) onSeen;
  // ignore: unused_field
  AppLifecycleListener? _lifecycle;

  /// The app is on screen, and the conversation it shows.
  bool foreground = true;
  String? open;

  final Map<String, List<Line>> _unread = {};

  /// Once an account is here: start the service, ask for the permission, and take the
  /// conversation a notification opened before this listened.
  Future<void> begin() async {
    if (!supported) return;
    await _ch.invokeMethod<void>('start');
    await _ch.invokeMethod<void>('ask');
    final chat = await _ch.invokeMethod<String>('ready');
    if (chat != null && chat.isNotEmpty) onOpen(chat);
  }

  /// Whether a message for [chat] would be seen without a notification.
  bool seen(String chat) => foreground && open == chat;

  /// Add a line to [chat]'s notification and post it again ([mine]: your reply, posted
  /// quietly so the notification shows it).
  Future<void> add(String chat, String title, bool group, String me, Line line) async {
    if (!supported) return;
    final l = _unread.putIfAbsent(chat, () => []);
    l.add(line);
    // Android shows the last few anyway.
    if (l.length > 20) l.removeRange(0, l.length - 20);
    try {
      await _ch.invokeMethod<void>('show', {
        'chat': chat,
        'title': title,
        'group': group,
        'me': me,
        'lines': [for (final x in l) x.map],
      });
    } on PlatformException catch (_) {}
  }

  Future<void> request(String id, String title, String text) async {
    if (!supported) return;
    try {
      await _ch.invokeMethod<void>('request', {'id': 'request:$id', 'title': title, 'text': text});
    } on PlatformException catch (_) {}
  }

  void clear(String chat) {
    if (!supported) return;
    // Also one posted before the app restarted.
    _unread.remove(chat);
    _ch.invokeMethod<void>('cancel', {'tag': chat});
  }

  void clearRequest(String id) {
    if (supported) _ch.invokeMethod<void>('cancel', {'tag': 'request:$id'});
  }
}
