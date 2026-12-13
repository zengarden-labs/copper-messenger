// Voice messages: playing (one at a time, also with the phone on silent) and recording
// (AAC in .m4a, mono, named as Jami for Android names them: the desktop plays and
// transcribes those), as the SwiftUI app does (ios/app/Sources/Copper/Voice.swift).
import 'dart:async';
import 'dart:io';

import 'package:audioplayers/audioplayers.dart';
import 'package:flutter/foundation.dart';
import 'package:path_provider/path_provider.dart';
import 'package:record/record.dart';

import 'src/rust/api/copper.dart' as copper;
import 'theme/edge.dart';

const _voiceTypes = {'ogg', 'opus', 'oga', 'm4a', 'mp3', 'wav', 'flac', 'aac'};

/// A file the chat plays as a voice message.
bool isVoice(String name) => _voiceTypes.contains(name.split('.').last.toLowerCase());

class Voice extends ChangeNotifier {
  final _player = AudioPlayer();

  /// Decoded voice messages (file id → sound), and the ones being decoded or broken.
  final Map<String, copper.Sound> _sounds = {};
  final Set<String> _loading = {};
  final Set<String> _broken = {};

  /// The file id playing (or paused), and where it is.
  String? current;
  bool playing = false;
  Duration position = Duration.zero;

  Voice() {
    _player.onPositionChanged.listen((p) {
      position = p;
      notifyListeners();
    });
    _player.onPlayerComplete.listen((_) {
      playing = false;
      position = Duration.zero;
      current = null;
      notifyListeners();
    });
  }

  copper.Sound? sound(String fileId) => _sounds[fileId];
  bool broken(String fileId) => _broken.contains(fileId);

  /// Decode a voice message that is on the phone (once; Rust keeps the .wav).
  void prepare(String fileId, String path) {
    if (_sounds.containsKey(fileId) || _broken.contains(fileId) || !_loading.add(fileId)) return;
    copper.voice(path: path, fileId: fileId).then((s) {
      _sounds[fileId] = s;
    }, onError: (_) {
      _broken.add(fileId);
    }).whenComplete(() {
      _loading.remove(fileId);
      notifyListeners();
    });
  }

  /// The loudspeaker, and sound with the ringer switch on silent (a message you chose to
  /// hear); set at every start, since recording changes the session.
  static final _context = AudioContext(
    iOS: AudioContextIOS(category: AVAudioSessionCategory.playback, options: const {}),
    android: const AudioContextAndroid(
      contentType: AndroidContentType.speech,
      usageType: AndroidUsageType.media,
      audioFocus: AndroidAudioFocus.gainTransient,
    ),
  );

  Future<void> toggle(String fileId) async {
    final s = _sounds[fileId];
    if (s == null) return;
    if (current == fileId && playing) {
      await _player.pause();
      playing = false;
    } else if (current == fileId) {
      await _player.setAudioContext(_context);
      await _player.resume();
      playing = true;
    } else {
      await _player.stop();
      current = fileId;
      position = Duration.zero;
      await _player.setAudioContext(_context);
      await _player.play(DeviceFileSource(s.wav));
      playing = true;
    }
    notifyListeners();
  }

  /// Move to `at` (0 to 1) of a voice message, starting it when another one plays.
  Future<void> seek(String fileId, double at) async {
    final s = _sounds[fileId];
    if (s == null) return;
    final to = Duration(milliseconds: (s.millis.toInt() * at.clamp(0, 1)).round());
    if (current != fileId) {
      await toggle(fileId);
    }
    await _player.seek(to);
    position = to;
    notifyListeners();
  }

  Future<void> stop() async {
    await _player.stop();
    playing = false;
    current = null;
    position = Duration.zero;
    notifyListeners();
  }

  @override
  void dispose() {
    _player.dispose();
    super.dispose();
  }
}

/// Recording one voice message.
class Recording extends ChangeNotifier {
  final _recorder = AudioRecorder();
  StreamSubscription<Amplitude>? _levels;
  Timer? _clock;
  String? _path;
  DateTime? _started;

  bool get on => _started != null;
  Duration get elapsed => _started == null ? Duration.zero : DateTime.now().difference(_started!);

  /// The input's level now, 0 to 1.
  double level = 0;

  /// Start; false when the microphone was refused.
  Future<bool> start() async {
    if (on) return true;
    if (!await _recorder.hasPermission()) return false;
    await stopPlayback?.call();
    final dir = Directory('${(await getTemporaryDirectory()).path}/voice-out');
    await dir.create(recursive: true);
    final path = '${dir.path}/${name(DateTime.now())}';
    await _recorder.start(
      const RecordConfig(encoder: AudioEncoder.aacLc, bitRate: 64000, sampleRate: 44100, numChannels: 1),
      path: path,
    );
    _path = path;
    _started = DateTime.now();
    _levels = _recorder.onAmplitudeChanged(const Duration(milliseconds: 100)).listen((a) {
      // dBFS: -50 is quiet, 0 the loudest.
      level = ((a.current + 50) / 50).clamp(0, 1).toDouble();
      notifyListeners();
    });
    _clock = Timer.periodic(const Duration(milliseconds: 500), (_) => notifyListeners());
    Edge.record(true);
    notifyListeners();
    return true;
  }

  /// Stop; the file's path, or null when there was nothing (under half a second).
  Future<String?> finish() async {
    final long = elapsed >= const Duration(milliseconds: 500);
    final path = await _recorder.stop() ?? _path;
    _reset();
    return long ? path : null;
  }

  Future<void> cancel() async {
    await _recorder.cancel();
    _reset();
  }

  void _reset() {
    _levels?.cancel();
    _clock?.cancel();
    _started = null;
    _path = null;
    level = 0;
    Edge.record(false);
    notifyListeners();
  }

  /// Set by the app: what plays stops while you record.
  Future<void> Function()? stopPlayback;

  /// `audio_YYYYMMDD_HHMMSS.m4a`, as Jami for Android and the SwiftUI app name them.
  static String name(DateTime t) {
    String two(int n) => n.toString().padLeft(2, '0');
    return 'audio_${t.year}${two(t.month)}${two(t.day)}_${two(t.hour)}${two(t.minute)}${two(t.second)}.m4a';
  }

  @override
  void dispose() {
    _reset();
    _recorder.dispose();
    super.dispose();
  }
}

/// "1:05".
String clock(Duration d) => '${d.inMinutes}:${(d.inSeconds % 60).toString().padLeft(2, '0')}';
