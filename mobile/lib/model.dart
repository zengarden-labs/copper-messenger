// The app's state, fed by libjami's signals (the desktop's model.rs rules, the few the
// first screens need): accounts, conversations with their last message, peers' names.
import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:http/http.dart' as http;
import 'package:record/record.dart';
import 'package:path_provider/path_provider.dart';

import 'calls.dart';
import 'card.dart';
import 'notify.dart';
import 'src/rust/api/copper.dart' as copper;
import 'theme/edge.dart';
import 'theme/palette.dart';
import 'voice.dart';

class Chat {
  Chat(this.id, this.title, this.peers, this.account);
  final String id;

  /// The account it belongs to (every account's chats are kept; the screens show the
  /// one in use).
  final String account;
  String title;
  List<String> peers;
  final List<copper.Message> messages = [];
  bool loaded = false;
  /// Messages from the others not read yet (libjami's count at refresh, then ours).
  int unread = 0;
  /// Someone else is writing in it.
  bool composing = false;
  String description = '';
  /// Older messages asked for and not here yet; [complete] once none came back;
  /// [wantAll]: keep asking until then (its info screen lists all its files).
  bool loadingOlder = false, complete = false, wantAll = false;

  /// A channel of @copper (the desktop's `is_channel`): in Feed, not in Chats.
  bool get channel => description.startsWith('copper channel');

  /// @copper's live chat (the desktop's `is_live`): pinned on top of Chats.
  bool get live => description.startsWith('copper live');

  copper.Message? get last {
    for (final m in messages.reversed) {
      if (shown(m) && !isTranscript(m)) return m;
    }
    return null;
  }

  /// What the conversation shows: texts and files, without the transcripts (shown under
  /// their voice message) and a card's comments (shown with the card).
  List<copper.Message> get visible => messages.where((m) => shown(m) && !isTranscript(m) && !isComment(m)).toList();

  /// A reply to a card: one of its comments (the desktop's threads).
  bool isComment(copper.Message m) {
    if (m.replyTo.isEmpty) return false;
    final to = messages.where((x) => x.id == m.replyTo).firstOrNull;
    return to != null && cardOf(to.text) != null;
  }

  /// The comments on card [m], oldest first.
  List<copper.Message> commentsOn(copper.Message m) =>
      messages.where((x) => x.replyTo == m.id && shown(x) && !isTranscript(x)).toList();

  /// The desktop's transcript of a voice or video message: a reply starting with "📝 "
  /// (crates/copper: media::MARK) to a message with a file.
  bool isTranscript(copper.Message m) {
    if (m.kind != 'text/plain' || !m.text.startsWith(transcriptMark) || m.replyTo.isEmpty) return false;
    return messages.any((x) => x.id == m.replyTo && x.file != null);
  }

  String? transcriptOf(copper.Message m) {
    for (final x in messages.reversed) {
      if (x.replyTo == m.id && x.kind == 'text/plain' && x.text.startsWith(transcriptMark)) {
        return x.text.substring(transcriptMark.length);
      }
    }
    return null;
  }
}

/// One of your agents, as the desktop it runs on describes it.
class AgentCard {
  AgentCard(this.uri, this.name, this.description, this.state, this.device, this.where);
  factory AgentCard.of(Map<String, dynamic> v, String device, String where) => AgentCard(
      v['uri'] as String? ?? '', v['name'] as String? ?? '', v['description'] as String? ?? '', v['state'] as String? ?? '', device, where);

  /// [where]: that device's name.
  final String uri, name, description, state, device, where;
  Map<String, dynamic> get json =>
      {'uri': uri, 'name': name, 'description': description, 'state': state, 'device': device, 'where': where};
}

const transcriptMark = '📝 ';

/// The ticks under a message of ours, as WhatsApp shows them (the desktop's model.rs): one
/// once it left, two once on the others' devices, two in the accent once they read it; in
/// a group the member who got least far decides.
enum Ticks { sent, delivered, read, failed }

/// The ticks under [m]; null when it is someone else's (or nobody else is in the chat).
Ticks? ticksOf(copper.Message m, String? me) {
  if (me == null || (m.author != me && m.author.isNotEmpty)) return null;
  final others = [for (final e in m.status.entries) if (e.key != me) e.value];
  if (others.isEmpty) return null;
  if (others.contains(4)) return Ticks.failed;
  final least = others.reduce((a, b) => a < b ? a : b);
  return least >= 3 ? Ticks.read : least == 2 ? Ticks.delivered : Ticks.sent;
}

/// The messages the screens show: texts and files (a reaction shows on its message).
bool shown(copper.Message m) =>
    m.reactTo.isEmpty && m.editOf.isEmpty && (m.kind == 'text/plain' || m.file != null);

/// A text its author deleted: the place stays, the text is gone (as on the desktop).
bool deleted(copper.Message m) => m.kind == 'text/plain' && m.text.isEmpty;

/// A forwarded text's first line (readable as it is in any Jami app): `↪ Forwarded from
/// <name>`, then the text.
const forwardMark = '↪ Forwarded';

/// A forwarded text: who it came from (empty if not said) and the text itself.
({String from, String body})? forwardOf(String text) {
  if (!text.startsWith(forwardMark)) return null;
  final nl = text.indexOf('\n');
  if (nl < 0) return null;
  final head = text.substring(forwardMark.length, nl).trim();
  return (from: head.startsWith('from ') ? head.substring(5).trim() : '', body: text.substring(nl + 1));
}

/// A message in one line (the chat list).
String preview(copper.Message m) {
  if (deleted(m)) return 'message deleted';
  if (cardOf(m.text) != null) return cardLine(m.text);
  final f = m.file;
  if (f == null) return forwardOf(m.text)?.body ?? m.text;
  if (isVoice(f.name)) return 'voice message';
  if (isImage(f.name)) return 'photo';
  return 'file · ${f.name}';
}

const _images = {'jpg', 'jpeg', 'png', 'gif', 'webp', 'heic', 'heif', 'bmp'};

bool isImage(String name) => _images.contains(name.split('.').last.toLowerCase());

/// Pictures up to this size are fetched when they come into view, as on the desktop and
/// the SwiftUI app.
const autoDownload = 50 * 1024 * 1024;

/// A file's state on this phone.
enum FileState { remote, going, done, failed }

class CopperModel extends ChangeNotifier {
  CopperModel() {
    recording.stopPlayback = voice.stop;
    notifier = Notifier(onOpen: _openChat, onReply: _reply, onWake: () {
      if (started) copper.wake().catchError((_) {});
    }, onSeen: (id) {
      final c = chats[id];
      if (c != null) _read(c);
    });
    calls = CallBridge(_callAction);
    videos = VideoBridge((p) {
      cameraPreview = p;
      notifyListeners();
    });
  }

  // ---- Calls ----------------------------------------------------------------

  late final CallBridge calls;
  late final VideoBridge videos;

  /// Our camera's picture while it runs (Android).
  Preview? cameraPreview;

  /// The call going on or ringing (one at a time), and the last one (its screen says
  /// "call ended" for a moment).
  Call? call;
  Call? lastCall;

  /// The call screen is open; [showCallScreen] opens it (main.dart's navigator).
  bool callScreen = false;
  void Function()? showCallScreen;

  void _openCall() {
    if (!callScreen) showCallScreen?.call();
  }

  /// A notification's button: answer, decline, hang up, or just show the call.
  void _callAction(String action, String id) {
    if (call?.id != id) return;
    switch (action) {
      case 'answer':
        answerCall(system: true);
        _openCall();
      case 'decline':
        declineCall();
      case 'hangup':
        hangUp();
      case 'mute':
        setMute(true);
      case 'unmute':
        setMute(false);
      default:
        _openCall();
    }
  }

  Future<bool> _microphone() async {
    final r = AudioRecorder();
    try {
      return await r.hasPermission();
    } finally {
      r.dispose();
    }
  }

  /// Call a conversation: its one peer, or the group through its swarm; with the camera
  /// when [video].
  Future<String?> placeCall(Chat c, {bool video = false}) async {
    final a = account;
    if (a == null || call != null || c.peers.isEmpty) return null;
    if (!await _microphone()) return 'Copper may not use the microphone: allow it in the phone\'s settings';
    if (video && !await videos.ask()) return 'Copper may not use the camera: allow it in the phone\'s settings';
    voice.stop();
    final to = c.peers.length == 1 ? c.peers.first : 'swarm:${c.id}';
    try {
      final id = await copper.placeCall(account: a.id, to: to, video: video);
      call = Call(id, c.peers.first, incoming: false, state: 'CONNECTING', video: video);
      calls.outgoing(id, title(c));
      Edge.call(true);
      // States that came before placeCall returned.
      final early = _early.remove(id);
      if (early != null) _callState(id, early);
      if (call == null) return null;
      lastCall = call;
      notifyListeners();
      _openCall();
      return null;
    } catch (e) {
      return 'The call did not start: $e';
    }
  }

  /// Answer the ringing call, with the camera when [video]. On iOS the app's button asks
  /// CallKit, which answers through the phone ([system], once the audio session is active).
  Future<void> answerCall({bool system = false, bool video = false}) async {
    final a = account, c = call;
    if (a == null || c == null || !c.ringing) return;
    if (Platform.isIOS && !system) {
      // CallKit answers; the camera as asked here.
      _answerVideo = video;
      await calls.answer();
      return;
    }
    if (system) {
      video = video || _answerVideo;
      _answerVideo = false;
    }
    if (!await _microphone()) {
      await declineCall();
      return;
    }
    if (video && !await videos.ask()) video = false;
    voice.stop();
    c.state = 'CONNECTING';
    c.camera = video;
    notifyListeners();
    await copper.acceptCall(account: a.id, call: c.id, offered: c.video, video: video).catchError((_) {});
  }

  /// The Video button on iOS, until CallKit answers.
  bool _answerVideo = false;

  /// Our camera on or off; an audio call gains video.
  Future<void> toggleCamera() async {
    final a = account, c = call;
    if (a == null || c == null || c.ringing) return;
    final on = !c.camera;
    if (on && !await videos.ask()) return;
    c.camera = on;
    if (on && !c.video) {
      c.video = true;
      if (!c.speaker) toggleSpeaker();
    }
    notifyListeners();
    await copper.camera(account: a.id, call: c.id, on_: on).catchError((_) {});
  }

  /// The other camera (front or back).
  Future<void> switchCamera() async {
    final a = account, c = call, p = cameraPreview;
    if (a == null || c == null || p == null) return;
    if (await videos.flip()) return;
    final other = (await videos.cameras()).where((x) => x.front != p.front).firstOrNull;
    if (other == null) return;
    await copper.switchCamera(account: a.id, call: c.id, device: other.id).catchError((_) {});
  }

  /// libjami decodes video `id`: the peer's, into a texture.
  Future<void> _video(String id, int width, int height) async {
    final c = call;
    if (c == null || id.startsWith('camera://')) return;
    final texture = await videos.sink(id, width, height);
    if (texture == null || call != c) return;
    c.remote = Remote(id, texture, width, height);
    c.video = true;
    notifyListeners();
  }

  void _videoStopped(String id) {
    final c = call;
    if (c?.remote?.id != id) return;
    c!.remote = null;
    videos.unsink(id);
    notifyListeners();
  }

  Future<void> declineCall() async {
    final a = account, c = call;
    if (a == null || c == null) return;
    await copper.refuseCall(account: a.id, call: c.id).catchError((_) {});
    _callOver();
  }

  Future<void> hangUp() async {
    final a = account, c = call;
    if (a == null || c == null) return;
    await copper.hangUp(account: a.id, call: c.id).catchError((_) {});
    _callOver();
  }

  Future<void> toggleMute() async {
    final c = call;
    if (c == null) return;
    await setMute(!c.muted);
    calls.mute(c.muted);
  }

  Future<void> setMute(bool on) async {
    final a = account, c = call;
    if (a == null || c == null || c.muted == on) return;
    c.muted = on;
    notifyListeners();
    await copper.mute(account: a.id, call: c.id, mute: on).catchError((_) {});
  }

  void toggleSpeaker() {
    final c = call;
    if (c == null) return;
    c.speaker = !c.speaker;
    calls.speaker(c.speaker);
    notifyListeners();
  }

  void _callOver() {
    final c = call;
    if (c == null) return;
    c.state = 'ended';
    c.remote = null;
    _answerVideo = false;
    call = null;
    calls.ended();
    videos.reset();
    Edge.call(false);
    notifyListeners();
  }

  void _incomingCall(String id, String from, bool video) {
    final a = account;
    if (a == null) return;
    final now = call;
    if (now != null && jamiId(now.peer) == jamiId(from)) {
      // The person we are in a call with calls again: the call is over on their side (it
      // went to another of their devices, or dropped). Ours ends and theirs rings; before,
      // they heard busy until we hung up (2026-12-17).
      copper.hangUp(account: a.id, call: now.id).catchError((_) {});
      _callOver();
    } else if (now != null) {
      // Busy: one call at a time.
      copper.refuseCall(account: a.id, call: id).catchError((_) {});
      return;
    }
    call = Call(id, from, incoming: true, state: 'INCOMING', video: video);
    lastCall = call;
    calls.incoming(id, name(from));
    Edge.call(true);
    // On screen: the call screen at once (the notification rings).
    if (notifier.foreground) _openCall();
  }

  /// The last state of calls not known yet (ours, before placeCall returns).
  final Map<String, String> _early = {};

  void _callState(String id, String state) {
    final c = call;
    if (c == null || c.id != id) {
      _early[id] = state;
      if (_early.length > 8) _early.remove(_early.keys.first);
      return;
    }
    if (callEnds.contains(state)) {
      _callOver();
      return;
    }
    if (state == 'CURRENT' && c.since == null) {
      c.since = DateTime.now();
      calls.active(c.id, name(c.peer));
      // A video call on the loudspeaker (active() starts on the earpiece).
      if (c.video) {
        c.speaker = true;
        calls.speaker(true);
      }
    }
    // Answered here: INCOMING no longer.
    if (!(c.state == 'CONNECTING' && state == 'INCOMING')) c.state = state;
  }

  late final Notifier notifier;
  bool _notifying = false;

  /// Shows a conversation (main.dart's navigator); a tapped notification calls it.
  void Function(Chat chat)? showChat;

  void _openChat(String id) {
    final c = chats[id];
    if (c != null) showChat?.call(c);
  }

  /// Text typed under a notification.
  Future<void> _reply(String id, String text) async {
    final c = chats[id], a = account;
    if (c == null || a == null) return;
    await copper.send(account: a.id, conversation: c.id, text: text, replyTo: '');
    _read(c, force: true);
    await notifier.add(c.id, title(c), c.peers.length > 1, name(a.uri),
        Line(name(a.uri), text, DateTime.now().millisecondsSinceEpoch, mine: true));
  }

  /// The conversation on screen (none: null); its notification goes.
  void viewing(Chat? c) {
    notifier.open = c?.id;
    if (c != null) {
      notifier.clear(c.id);
      _read(c);
    }
  }

  /// [c] read up to its newest message: its count goes, and libjami tells the others
  /// (their ✓✓ in colour) and this account's other devices.
  void _read(Chat c, {bool force = false}) {
    final a = account;
    if (a == null || c.messages.isEmpty || (c.unread == 0 && !force)) return;
    c.unread = 0;
    copper.markRead(account: a.id, conversation: c.id, message: c.messages.last.id).catchError((_) {});
    notifyListeners();
  }

  /// A message from someone else, not on screen and not older than three days (a long
  /// sync's history): a notification.
  void _notify(Chat c, copper.Message m) {
    final a = account;
    if (a == null || m.author == a.uri || !shown(m) || c.isTranscript(m) || notifier.seen(c.id) || isMuted(c.id)) {
      return;
    }
    final at = m.timestamp * 1000;
    if (DateTime.now().millisecondsSinceEpoch - at > const Duration(days: 3).inMilliseconds) return;
    notifier.add(c.id, title(c), c.peers.length > 1, name(a.uri), Line(name(m.author), preview(m), at));
    Edge.messageArrived();
  }

  List<copper.Account> accounts = [];
  /// Every account's chats, by `<account>/<conversation>`: two accounts on the phone
  /// that talk to each other share a conversation id.
  final Map<String, Chat> all = {};

  /// A chat's key in [all].
  static String key(String account, String conversation) => '$account/$conversation';

  /// The chats of the account in use, by conversation id.
  Map<String, Chat> get chats {
    final a = account?.id;
    return {for (final c in all.values) if (c.account == a) c.id: c};
  }

  /// The chat an event is about, in its own account.
  Chat? _at(String? account, String conversation) => account == null ? null : all[key(account, conversation)];
  final Map<String, String> names = {};

  /// Peers' pictures from their vCards, as files (Jami id → path).
  final Map<String, String> photos = {};

  /// People waiting for an answer, newest first.
  List<copper.Request> requests = [];
  String? error;
  bool started = false;
  StreamSubscription<copper.CopperEvent>? _events;
  final _asked = <String>{};

  /// Files fetched or sent during this run (file id → path) and the ones moving.
  final Map<String, String> _paths = {};
  final Map<String, FileState> _transfers = {};
  Directory? _support;

  /// The account in use (Settings → Accounts picks it; kept with the settings): its
  /// chats, calls and notifications. The others wait, as on the desktop.
  copper.Account? get account =>
      accounts.where((a) => a.id == chosen).firstOrNull ?? (accounts.isEmpty ? null : accounts.first);
  String chosen = '';

  /// Use account [id] from now on: the screens show its chats. Every account's chats stay
  /// loaded and up to date: libjami gives each message once, so a chat asked again for
  /// its "latest" messages would get older ones (each switch went further back).
  Future<void> useAccount(String id) async {
    if (id == account?.id && chosen == id) return;
    for (final c in chats.values) {
      notifier.clear(c.id);
    }
    requests = [];
    chosen = id;
    _ownName = '';
    final a = accounts.where((a) => a.id == id).firstOrNull;
    if (a != null) _asked.remove(a.uri);
    _saveSettings();
    notifyListeners();
    await refresh();
  }

  /// The account an event is about (null: not one account's, such as video frames).
  static String? _accountOf(copper.CopperEvent e) => switch (e) {
        copper.CopperEvent_Registration(:final account) ||
        copper.CopperEvent_ConversationReady(:final account) ||
        copper.CopperEvent_ConversationRequest(:final account) ||
        copper.CopperEvent_ConversationRemoved(:final account) ||
        copper.CopperEvent_Loaded(:final account) ||
        copper.CopperEvent_Message(:final account) ||
        copper.CopperEvent_Updated(:final account) ||
        copper.CopperEvent_Composing(:final account) ||
        copper.CopperEvent_Reacted(:final account) ||
        copper.CopperEvent_Unreacted(:final account) ||
        copper.CopperEvent_Status(:final account) ||
        copper.CopperEvent_Transfer(:final account) ||
        copper.CopperEvent_NameFound(:final account) ||
        copper.CopperEvent_Profile(:final account) ||
        copper.CopperEvent_AccountMessage(:final account) ||
        copper.CopperEvent_IncomingCall(:final account) ||
        copper.CopperEvent_CallState(:final account) =>
          account,
        _ => null,
      };

  /// Our username from the name server, when libjami's registeredName stays empty (it does
  /// for an account restored on the phone, as it did on the desktop before 0.4.3).
  String _ownName = '';

  /// The account's username, or '' when it has none.
  String get username {
    final a = account;
    if (a == null) return '';
    return a.registeredName.isNotEmpty ? a.registeredName : _ownName;
  }

  /// The theme: Copper's own (the default), "desktop" (the one your desktop Copper sends)
  /// or one of the built-in ones by name.
  String themeChoice = Palette.copper;
  String desktopTheme = '';

  /// Your desktop's palette as it last sent it (its theme may be one of its own).
  bool _desktopDark = true;
  Map<String, dynamic> _desktopColors = {};
  File? _settings;

  /// The desktop's theme: its colours, else the built-in one of that name.
  Palette? _desktop;
  Palette? get desktopPalette => desktopTheme.isEmpty
      ? null
      : _desktop ??= Palette.sent(desktopTheme, _desktopDark, _desktopColors) ?? Palette.named(desktopTheme);

  Look? _look;
  Look get look {
    final p = (themeChoice == 'desktop' ? desktopPalette : Palette.named(themeChoice)) ?? Palette.standard;
    final l = _look;
    // The roles are worked out once for a palette.
    return l != null && identical(l.p, p) ? l : _look = Look(p);
  }

  /// @copper and the other agents of yours: their messages have their own tint.
  bool isAgent(String uri) => _agents.contains(uri);
  bool agentChat(Chat c) => c.live || (c.peers.length == 1 && isAgent(c.peers.first));
  final Set<String> _agents = {};

  /// The agents your desktops told this phone about ([agentsMime]), by Jami id.
  final Map<String, AgentCard> _cards = {};
  List<AgentCard> get agentCards => _cards.values.toList()..sort((a, b) => a.name.toLowerCase().compareTo(b.name.toLowerCase()));
  String get agentLine => _cards.isEmpty ? 'None yet' : agentCards.map((a) => a.name).join(', ');

  /// Cards that came since the Feed was last looked at.
  int newCards = 0;

  /// The account message your desktop Copper sends its devices (crates/copper: THEME_MIME).
  static const themeMime = 'application/x-copper-theme+json';

  /// The agents a desktop of yours runs (crates/copper: agents.rs): all of that device's.
  static const agentsMime = 'application/x-copper-agents+json';

  /// The newsroom of the computer your editor is on, and what this phone asks of it
  /// (crates/copper: feed/newsroom.rs).
  static const newsroomMime = 'application/x-copper-newsroom+json';
  static const newsroomDoMime = 'application/x-copper-newsroom-do+json';
  Map<String, dynamic>? newsroom;

  /// Ask the editor for something, in the words of `copper feed`.
  Future<void> newsroomDo(String what, [String arg = '', String text = '']) async {
    final a = account;
    if (a == null) return;
    await copper.tellDevices(account: a.id, uri: a.uri, mime: newsroomDoMime, json: jsonEncode({'do': what, 'arg': arg, 'text': text}));
  }

  /// Topics left out of the feed on this phone (their conversations).
  final Set<String> feedOff = {};
  void feedFilter(String id) {
    if (!feedOff.remove(id)) feedOff.add(id);
    _saveSettings();
    notifyListeners();
  }

  void _heardAgents(String json) {
    try {
      final v = jsonDecode(json) as Map<String, dynamic>;
      final device = v['device'] as String? ?? '';
      _cards.removeWhere((_, a) => a.device == device);
      for (final x in (v['agents'] as List).cast<Map<String, dynamic>>()) {
        final a = AgentCard.of(x, device, v['name'] as String? ?? '');
        if (a.uri.isEmpty) continue;
        _cards[a.uri] = a;
        _agents.add(a.uri);
        names[a.uri] = a.name;
      }
      _saveSettings();
    } catch (_) {}
  }

  Future<void> _loadSettings(Directory support) async {
    _settings = File('${support.path}/copper-settings.json');
    try {
      final v = jsonDecode(await _settings!.readAsString()) as Map<String, dynamic>;
      themeChoice = v['theme'] as String? ?? themeChoice;
      feedOff.addAll([for (final x in (v['feedOff'] as List?) ?? const []) '$x']);
      newsroom = v['newsroom'] as Map<String, dynamic>?;
      desktopTheme = v['desktopTheme'] as String? ?? desktopTheme;
      _desktopDark = v['desktopDark'] as bool? ?? true;
      _desktopColors = v['desktopColors'] as Map<String, dynamic>? ?? {};
      _desktop = null;
      for (final x in (v['agents'] as List? ?? const []).cast<Map<String, dynamic>>()) {
        final a = AgentCard.of(x, x['device'] as String? ?? '', x['where'] as String? ?? '');
        _cards[a.uri] = a;
        _agents.add(a.uri);
      }
      // Chat id → muted until (ms since the epoch; 0: until switched off). A list: the
      // first version's, muted until switched off.
      final mu = v['muted'];
      if (mu is List) muted = {for (final id in mu.cast<String>()) id: 0};
      if (mu is Map) muted = mu.map((k, x) => MapEntry(k, (x as num).toInt()));
      chosen = v['account'] as String? ?? '';
    } catch (_) {}
  }

  void _saveSettings() {
    _settings?.writeAsString(
        jsonEncode({'theme': themeChoice, 'desktopTheme': desktopTheme, 'desktopDark': _desktopDark, 'desktopColors': _desktopColors, 'muted': muted, 'feedOff': [...feedOff], 'newsroom': newsroom, 'agents': [for (final a in _cards.values) a.json], 'account': chosen}));
  }

  /// Chats whose messages make no notification (still counted as unread): until when
  /// (ms since the epoch; 0 until switched off).
  Map<String, int> muted = {};

  /// [c] is muted now (a mute that ran out is dropped).
  bool isMuted(String chat) {
    final until = muted[chat];
    if (until == null) return false;
    if (until != 0 && until <= DateTime.now().millisecondsSinceEpoch) {
      muted.remove(chat);
      _saveSettings();
      return false;
    }
    return true;
  }

  /// Mute [c] for [d] (null: until switched off), or unmute it ([on] false).
  void setMuted(Chat c, bool on, {Duration? d}) {
    if (on) {
      muted[c.id] = d == null ? 0 : DateTime.now().add(d).millisecondsSinceEpoch;
      notifier.clear(c.id);
    } else {
      muted.remove(c.id);
    }
    _saveSettings();
    notifyListeners();
  }

  void setTheme(String choice) {
    themeChoice = choice;
    _saveSettings();
    notifyListeners();
  }

  /// Start libjami in the app's folders: Application Support/jami (config in it) and
  /// the cache's jami, as on iOS.
  Future<void> start() async {
    final support = await getApplicationSupportDirectory();
    final cache = await getApplicationCacheDirectory();
    _support = support;
    await _loadSettings(support);
    notifyListeners();
    final paths = copper.AppPaths(
      files: '${support.path}/jami',
      config: '${support.path}/jami/config',
      cache: '${cache.path}/jami',
      device: Platform.localHostname == 'localhost' ? 'Copper phone' : Platform.localHostname,
    );
    _events = copper.events().listen(_on);
    try {
      await copper.start(paths: paths);
    } catch (e) {
      error = '$e';
      notifyListeners();
      return;
    }
    started = true;
    // The cameras to libjami (Android; once per process, libjami outlives the screens).
    videos.init();
    await refresh();
  }

  Future<String> scratch() async => '${(await getApplicationCacheDirectory()).path}/restore';

  Future<void> refresh() async {
    accounts = await copper.accounts();
    final a = account;
    if (a != null) {
      if (a.photo.isNotEmpty) {
        photos[a.uri] = a.photo;
      } else {
        photos.remove(a.uri);
      }
    }
    if (a != null && a.registeredName.isEmpty) _askName(a.id, a.uri);
    if (a != null && !_notifying) {
      _notifying = true;
      notifier.begin();
      // A call's notification tapped before Dart listened.
      calls.ready().then((p) {
        if (p != null) _callAction(p['action'] ?? 'open', p['call'] ?? '');
      }).catchError((_) {});
    }
    if (a != null) {
      for (final n in await copper.names(account: a.id)) {
        if (n.name.isNotEmpty) names[n.uri] = n.name;
        if (n.photo.isNotEmpty) photos[n.uri] = n.photo;
      }
      requests = (await copper.requests(account: a.id))..sort((x, y) => y.received.compareTo(x.received));
      for (final r in requests) {
        // A contact request's title is the name in the sender's profile.
        if (!r.group && r.title.isNotEmpty) names.putIfAbsent(r.from, () => r.title);
        _askName(a.id, r.from);
      }
    }
    // Every account's chats (loaded once; the others' are kept up to date too).
    for (final x in accounts) {
      final List<copper.Conversation> list;
      try {
        list = await copper.conversations(account: x.id);
      } catch (_) {
        continue;
      }
      for (final c in list) {
        final chat = all[key(x.id, c.id)] ??= Chat(c.id, c.title, c.peers, x.id);
        chat
          ..title = c.title
          ..peers = c.peers
          ..description = c.description
          ..unread = notifier.seen(c.id) ? 0 : c.unread;
        // @copper is the other member of its live chat.
        if (chat.live && c.peers.length == 1) _agents.add(c.peers.first);
        if (!chat.loaded) {
          chat.loaded = true;
          await copper.load(account: x.id, conversation: c.id, from: '', n: 30);
        }
        for (final p in c.peers) {
          _askName(x.id, p);
        }
      }
    }
    notifyListeners();
  }

  /// A new account: made here, then its username asked for once it is online. Returns an
  /// error to show, or null.
  Future<String?> createAccount(String username, String display) async {
    final String id;
    try {
      id = await copper.createAccount(name: display);
    } catch (e) {
      return 'The account was not made: $e';
    }
    _wantedName[id] = username;
    await useAccount(id);
    await refresh();
    _askUsernames();
    return null;
  }

  /// Accounts whose username is not asked for yet: libjami takes it once they are online.
  final Map<String, String> _wantedName = {};

  void _askUsernames() {
    for (final a in accounts) {
      final want = _wantedName[a.id];
      if (want == null || a.state != 'REGISTERED') continue;
      _wantedName.remove(a.id);
      copper.registerName(account: a.id, name: want).then((_) {
        if (a.id == account?.id) _ownName = want;
        notifyListeners();
      }).catchError((_) {
        _wantedName[a.id] = want;
      });
    }
  }

  /// Joining with a scanned code: where it is, and why it failed.
  copper.JoinStep joinStep = copper.JoinStep.finding;
  String joinError = '';

  Future<void> join(String code) async {
    joinStep = copper.JoinStep.finding;
    joinError = '';
    try {
      await copper.join(code: code);
    } catch (e) {
      joinStep = copper.JoinStep.failed;
      joinError = '$e';
      notifyListeners();
    }
  }

  /// Sending the account to a new device: null while it goes on, '' done, else the error.
  String? deviceAdded = '';

  Future<String?> addDevice(String code) async {
    final a = account;
    if (a == null) return 'No account';
    deviceAdded = null;
    notifyListeners();
    try {
      await copper.addDevice(account: a.id, code: code);
      return null;
    } catch (e) {
      deviceAdded = '$e';
      notifyListeners();
      return '$e';
    }
  }

  /// The Feed was looked at.
  void feedSeen() {
    if (newCards == 0) return;
    newCards = 0;
    notifyListeners();
  }

  final Map<String, int> _tries = {};

  /// Jami's name server, the one libjami asks by default.
  static const nameServer = 'ns.jami.net';

  /// A Jami id's username, asked once (again after a failure: 10 s, 30 s, then every 2
  /// minutes). Asked here and not through libjami: there every lookup failed on the
  /// phones (state 3, no answer; likely its HTTPS client's CA certificates).
  void _askName(String account, String uri) {
    if (uri.isEmpty || !_asked.add(uri)) return;
    _lookup(uri);
  }

  Future<void> _lookup(String uri) async {
    try {
      final r = await http.get(Uri.https(nameServer, '/addr/$uri')).timeout(const Duration(seconds: 15));
      if (r.statusCode == 200) {
        final name = (jsonDecode(r.body) as Map<String, dynamic>)['name'];
        if (name is String && name.isNotEmpty) {
          if (uri == account?.uri) _ownName = name;
          // A vCard's name wins over a username.
          names.putIfAbsent(uri, () => name);
          notifyListeners();
        }
        return;
      }
      // 404: no username.
      if (r.statusCode >= 400 && r.statusCode < 500) return;
    } catch (_) {}
    final n = _tries[uri] = (_tries[uri] ?? 0) + 1;
    Timer(Duration(seconds: n == 1 ? 10 : n == 2 ? 30 : 120), () {
      if (!names.containsKey(uri)) _lookup(uri);
    });
  }

  /// People this account talks to one to one, by name.
  List<String> get contacts {
    final out = {for (final c in chats.values) if (c.peers.length == 1 && c.title.isEmpty) c.peers.first}.toList();
    out.sort((a, b) => name(a).toLowerCase().compareTo(name(b).toLowerCase()));
    return out;
  }

  /// The one-to-one chat with [uri], if there is one.
  Chat? chatWith(String uri) {
    for (final c in chats.values) {
      if (c.peers.length == 1 && c.peers.first == uri && c.title.isEmpty) return c;
    }
    return null;
  }

  /// Ask [uri] to talk; the chat is there at once (it waits for them to accept).
  /// Returns an error to show, or null.
  Future<String?> addContact(String uri) async {
    final a = account;
    if (a == null) return 'No account';
    if (uri == a.uri) return 'That is you';
    try {
      await copper.addContact(account: a.id, uri: uri);
    } catch (e) {
      return 'Could not add: $e';
    }
    _askName(a.id, uri);
    await refresh();
    return null;
  }

  /// A group with [members], invited at once; returns its chat, or throws.
  Future<Chat?> newGroup(String title, List<String> members) async {
    final a = account;
    if (a == null) return null;
    final id = await copper.newGroup(account: a.id, title: title, members: members);
    await refresh();
    return chats[id];
  }

  /// A conversation's name: its title, else its peers' usernames (or short ids).
  String title(Chat c) {
    if (c.title.isNotEmpty) return c.title;
    if (c.peers.isEmpty) return 'Just you';
    return c.peers.map(name).join(', ');
  }

  String name(String uri) {
    if (uri == account?.uri) return username.isNotEmpty ? username : 'You';
    return names[uri] ?? (uri.length > 8 ? '${uri.substring(0, 8)}…' : uri);
  }

  /// Chats with the newest message first, @copper's live chat on top (channels go to Feed).
  List<Chat> get sorted {
    final l = chats.values.where((c) => !c.channel).toList();
    int t(Chat c) => c.last?.timestamp ?? 0;
    l.sort((a, b) => a.live != b.live ? (a.live ? -1 : 1) : t(b).compareTo(t(a)));
    return l;
  }

  void _on(copper.CopperEvent e) {
    // Another account's calls and requests wait until it is the one in use; its messages
    // are kept (shown when it is).
    final of = _accountOf(e), a = account;
    if (of != null &&
        a != null &&
        of != a.id &&
        (e is copper.CopperEvent_IncomingCall ||
            e is copper.CopperEvent_CallState ||
            e is copper.CopperEvent_ConversationRequest ||
            e is copper.CopperEvent_AccountMessage ||
            e is copper.CopperEvent_NameFound)) {
      return;
    }
    switch (e) {
      case copper.CopperEvent_AccountsChanged():
        refresh();
        return;
      case copper.CopperEvent_ConversationReady(:final conversation):
        // Its history arrived (a restored account clones it from the other devices).
        _at(of, conversation)?.loaded = false;
        refresh();
        return;
      case copper.CopperEvent_ConversationRemoved(:final conversation):
        if (of != null) all.remove(key(of, conversation));
        refresh();
        return;
      case copper.CopperEvent_Registration():
        refresh().then((_) => _askUsernames());
        return;
      case copper.CopperEvent_Joining(:final step, :final detail):
        joinStep = step;
        joinError = step == copper.JoinStep.failed ? detail : '';
        if (step == copper.JoinStep.done) {
          useAccount(detail).then((_) => refresh());
          return;
        }
      case copper.CopperEvent_DeviceAdded(:final done, :final error):
        if (done) deviceAdded = error;
      case copper.CopperEvent_ConversationRequest(:final conversation):
        refresh().then((_) {
          for (final r in requests.where((r) => r.conversation == conversation)) {
            final who = name(r.from);
            notifier.request(r.conversation, r.group ? (r.title.isNotEmpty ? r.title : 'A group') : who,
                r.group ? 'invited by $who' : 'wants to talk');
          }
        });
        return;
      case copper.CopperEvent_Loaded(:final conversation, :final messages):
        final c = _at(of, conversation);
        if (c == null) return;
        final known = c.messages.map((m) => m.id).toSet();
        // libjami gives the newest first.
        final fresh = messages.reversed.where((m) => !known.contains(m.id)).toList();
        if (fresh.isNotEmpty && c.messages.isNotEmpty && fresh.last.timestamp > c.messages.first.timestamp) {
          // Not all older than what is here: put everything in time order (ties keep
          // their order).
          final merged = [...fresh, ...c.messages];
          final at = {for (final (i, m) in merged.indexed) m.id: i};
          merged.sort((x, y) {
            final t = x.timestamp.compareTo(y.timestamp);
            return t != 0 ? t : at[x.id]!.compareTo(at[y.id]!);
          });
          c.messages
            ..clear()
            ..addAll(merged);
        } else {
          c.messages.insertAll(0, fresh);
        }
        if (c.loadingOlder) {
          c.loadingOlder = false;
          if (fresh.isEmpty) c.complete = true;
          if (c.wantAll && !c.complete) older(c);
        }
      case copper.CopperEvent_Message(:final conversation, :final message):
        final c = _at(of, conversation);
        if (c == null) {
          refresh();
          return;
        }
        if (!c.messages.any((m) => m.id == message.id)) {
          c.messages.add(message);
          // Its own account (another one's chats are kept up to date too).
          final me = accounts.where((x) => x.id == c.account).firstOrNull?.uri;
          if (me != null && message.author != me) c.composing = false;
          if (me != null && message.author != me && shown(message) && !c.isTranscript(message)) {
            c.unread++;
            if (c.account == account?.id && notifier.seen(c.id)) _read(c);
          }
          if (c.channel && me != null && message.author != me && cardOf(message.text) != null) newCards++;
          if (c.account == account?.id) _notify(c, message);
        }
      case copper.CopperEvent_Updated(:final conversation, :final message):
        final c = _at(of, conversation);
        final i = c?.messages.indexWhere((m) => m.id == message.id) ?? -1;
        if (i < 0) return;
        c!.messages[i] = message;
      case copper.CopperEvent_Composing(:final conversation, :final from, :final composing):
        final c = _at(of, conversation);
        if (c == null || from == account?.uri) return;
        c.composing = composing;
      case copper.CopperEvent_Reacted(:final conversation, :final message, :final reaction):
        final c = _at(of, conversation);
        final i = c?.messages.lastIndexWhere((m) => m.id == message) ?? -1;
        if (i < 0) return;
        final rs = c!.messages[i].reactions;
        if (rs.any((r) => r.id == reaction.id)) return;
        rs.add(reaction);
      case copper.CopperEvent_Unreacted(:final conversation, :final message, :final reaction):
        final c = _at(of, conversation);
        final i = c?.messages.lastIndexWhere((m) => m.id == message) ?? -1;
        if (i < 0) return;
        c!.messages[i].reactions.removeWhere((r) => r.id == reaction);
      case copper.CopperEvent_Status(:final conversation, :final peer, :final message, :final state):
        final c = _at(of, conversation);
        final i = c?.messages.lastIndexWhere((m) => m.id == message) ?? -1;
        if (i < 0) return;
        final status = c!.messages[i].status;
        final old = status[peer] ?? 0;
        // It only goes forward; a failure does not undo a delivery.
        final now = state == 4 && old >= 2 ? old : (state > old ? state : old);
        if (now == old) return;
        status[peer] = now;
      case copper.CopperEvent_Transfer(:final file, :final state, :final path):
        switch (state) {
          case copper.TransferState.done:
            _transfers[file] = FileState.done;
            if (path.isNotEmpty) _paths[file] = path;
          case copper.TransferState.failed:
            _transfers[file] = FileState.failed;
          case copper.TransferState.going:
            if (_transfers[file] != FileState.done) _transfers[file] = FileState.going;
        }
      case copper.CopperEvent_NameFound(:final query, :final state, :final address, :final name):
        if (state != 0) return;
        names.putIfAbsent(address.isNotEmpty ? address : query, () => name);
      case copper.CopperEvent_Profile(:final uri, :final name, :final photo):
        if (name.isNotEmpty) names[uri] = name;
        if (photo.isNotEmpty) photos[uri] = photo;
      case copper.CopperEvent_IncomingCall(:final call, :final from, :final video):
        _incomingCall(call, from, video);
      case copper.CopperEvent_Video(:final id, :final width, :final height):
        _video(id, width, height);
      case copper.CopperEvent_VideoStopped(:final id):
        _videoStopped(id);
      case copper.CopperEvent_CallState(:final call, :final state):
        _callState(call, state);
      case copper.CopperEvent_AccountMessage(:final from, :final payloads):
        if (from != account?.uri) return;
        final agents = payloads[agentsMime];
        if (agents != null) {
          _heardAgents(agents);
          notifyListeners();
          return;
        }
        final news = payloads[newsroomMime];
        if (news != null) {
          try {
            newsroom = jsonDecode(news) as Map<String, dynamic>;
            _saveSettings();
            notifyListeners();
          } catch (_) {}
          return;
        }
        final json = payloads[themeMime];
        if (json == null) return;
        try {
          final v = jsonDecode(json) as Map<String, dynamic>;
          final name = v['name'];
          final colors = v['colors'];
          if (name is String && (colors is Map || Palette.named(name) != null)) {
            desktopTheme = name;
            _desktopDark = v['mode'] != 'light';
            _desktopColors = colors is Map<String, dynamic> ? colors : {};
            _desktop = null;
          }
          _saveSettings();
        } catch (_) {
          return;
        }
    }
    notifyListeners();
  }

  /// Send [text] to [c], in answer to [replyTo] (a message's id) when given.
  Future<void> send(Chat c, String text, {String replyTo = ''}) async {
    final a = account;
    if (a == null) return;
    await copper.send(account: a.id, conversation: c.id, text: text, replyTo: replyTo);
    if (text.trim().isNotEmpty) Edge.sent();
  }

  DateTime? _composingSent;

  /// The box in [c] changed: the others see "typing…" (said again every 5 s at most;
  /// libjami lets it go after a while without), or no longer when it is empty.
  void typing(Chat c, bool empty) {
    final a = account;
    if (a == null) return;
    final now = DateTime.now(), sent = _composingSent;
    if (empty) {
      if (sent == null) return;
      _composingSent = null;
      copper.composing(account: a.id, conversation: c.id, on_: false).catchError((_) {});
    } else if (sent == null || now.difference(sent) > const Duration(seconds: 5)) {
      _composingSent = now;
      copper.composing(account: a.id, conversation: c.id, on_: true).catchError((_) {});
    }
  }

  /// Scrolled up to the oldest message here: 50 more from libjami.
  void older(Chat c) {
    if (c.loadingOlder || c.complete || c.messages.isEmpty) return;
    c.loadingOlder = true;
    copper.load(account: c.account, conversation: c.id, from: c.messages.first.id, n: 50).catchError((_) {
      c.loadingOlder = false;
      return 0;
    });
  }

  /// All of [c]'s history, 50 messages at a time.
  void loadAll(Chat c) {
    c.wantAll = true;
    older(c);
  }

  /// Remove the one other member of [c] as a contact ([block]: and refuse them).
  Future<void> removeContact(Chat c, {required bool block}) async {
    final a = account;
    if (a == null || c.peers.length != 1) return;
    await copper.removeContact(account: a.id, uri: c.peers.first, block: block);
    all.remove(key(c.account, c.id));
    await refresh();
  }

  /// Leave group [c].
  Future<void> leave(Chat c) async {
    final a = account;
    if (a == null) return;
    await copper.leave(account: a.id, conversation: c.id);
    all.remove(key(c.account, c.id));
    await refresh();
  }

  /// Invite [uris] into group [c].
  Future<void> invite(Chat c, List<String> uris) async {
    final a = account;
    if (a == null) return;
    for (final u in uris) {
      await copper.invite(account: a.id, conversation: c.id, uri: u);
    }
    await refresh();
  }

  Future<void> rename(Chat c, String title) async {
    final a = account;
    if (a == null) return;
    await copper.rename(account: a.id, conversation: c.id, title: title);
    c.title = title;
    notifyListeners();
  }

  /// Our name and picture as contacts see them ([photo]: a picture file, '-' to take it
  /// away, '' to keep it).
  Future<void> setProfile(String name, String photo, {List<int> crop = const []}) async {
    final a = account;
    if (a == null) return;
    await copper.setProfile(account: a.id, name: name, photo: photo, crop: crop);
    await refresh();
  }

  /// A picture turned upright and at most 2048 px, in the app's folder, for the crop screen.
  Future<String> upright(String src) async {
    final dir = Directory('${(_support ?? Directory.systemTemp).path}/crop');
    await dir.create(recursive: true);
    final dst = '${dir.path}/${DateTime.now().microsecondsSinceEpoch}.jpg';
    await copper.uprightPhoto(src: src, dst: dst, maxSide: 2048);
    return dst;
  }

  /// The cards of all channels, newest first; a story once, its newest version.
  /// Books are on the shelf; what you put away (👎) is gone from here.
  List<(Chat, copper.Message)> get feed {
    final me = account?.uri;
    return [
      for (final x in _cardsOf(chats.values.where((c) => (c.channel && !feedOff.contains(c.id)) || c.live)))
        if (cardOf(x.$2.text)! case final c
            when (c.kind == 'post' || c.kind == 'story') &&
                (x.$1.channel || c.story.isNotEmpty) &&
                !c.book &&
                !c.archived &&
                c.origin != 'digest' &&
                !x.$2.reactions.any((r) => r.author == me && r.emoji == '👎'))
          x,
    ];
  }

  /// Every story and book, the newest change first.
  List<(Chat, copper.Message)> get shelf => [
        for (final x in _cardsOf(chats.values.where((c) => c.channel || c.live)))
          if (cardOf(x.$2.text)! case final c when c.story.isNotEmpty && !c.archived) x,
      ];

  List<(Chat, copper.Message)> _cardsOf(Iterable<Chat> from) {
    final out = <(Chat, copper.Message)>[];
    final stories = <String>{};
    final all = [
      for (final c in from)
        for (final m in c.messages)
          if (shown(m) && !deleted(m) && cardOf(m.text) != null) (c, m),
    ]..sort((a, b) => b.$2.timestamp.compareTo(a.$2.timestamp));
    for (final (c, m) in all) {
      final story = cardOf(m.text)!.story;
      if (story.isNotEmpty && !stories.add(story)) continue;
      out.add((c, m));
    }
    return out;
  }

  /// Change the text of our message [m]; an empty [text] deletes it.
  Future<void> edit(Chat c, copper.Message m, String text) async {
    final a = account;
    if (a == null) return;
    await copper.edit(account: a.id, conversation: c.id, message: m.id, text: text);
  }

  /// Put [emoji] on [m], or take it back when it is already ours.
  Future<void> react(Chat c, copper.Message m, String emoji) async {
    final a = account;
    if (a == null) return;
    final mine = m.reactions.where((r) => r.author == a.uri && r.emoji == emoji).firstOrNull;
    if (mine != null) {
      await copper.unreact(account: a.id, conversation: c.id, reaction: mine.id);
    } else {
      await copper.react(account: a.id, conversation: c.id, message: m.id, emoji: emoji);
    }
  }

  /// Accept or decline a request; an accepted one becomes a chat once libjami has it.
  Future<void> answer(copper.Request r, bool accept) async {
    final a = account;
    if (a == null) return;
    requests.removeWhere((x) => x.conversation == r.conversation);
    notifier.clearRequest(r.conversation);
    notifyListeners();
    try {
      if (accept) {
        await copper.accept(account: a.id, conversation: r.conversation);
      } else {
        await copper.decline(account: a.id, conversation: r.conversation);
      }
    } finally {
      await refresh();
    }
  }

  /// Where a message's file is on this phone, null when not (yet).
  String? pathOf(copper.FileRef f) {
    final p = _paths[f.id] ?? (f.path.isNotEmpty ? f.path : null);
    return p != null && File(p).existsSync() ? p : null;
  }

  FileState stateOf(copper.FileRef f) {
    if (pathOf(f) != null) return FileState.done;
    final s = _transfers[f.id];
    return s == null || s == FileState.done ? FileState.remote : s;
  }

  /// Fetch a received file; [Chat] screens follow its state.
  Future<void> download(Chat c, copper.Message m) async {
    final a = account, f = m.file;
    if (a == null || f == null || stateOf(f) == FileState.going || stateOf(f) == FileState.done) return;
    _transfers[f.id] = FileState.going;
    notifyListeners();
    try {
      final path = await copper.download(account: a.id, conversation: c.id, interaction: m.id, fileId: f.id);
      if (File(path).existsSync()) {
        _paths[f.id] = path;
        _transfers[f.id] = FileState.done;
      }
    } catch (_) {
      _transfers[f.id] = FileState.failed;
    }
    notifyListeners();
  }

  /// Playing and recording voice messages.
  final voice = Voice();
  final recording = Recording();

  /// A picture or a voice message small enough is fetched as soon as it is shown.
  void showing(Chat c, copper.Message m) {
    final f = m.file;
    if (f == null || !(isImage(f.name) || isVoice(f.name)) || f.size.toInt() > autoDownload) return;
    if (stateOf(f) != FileState.remote) return;
    // Not during a build.
    scheduleMicrotask(() => download(c, m));
  }

  /// Send a file under the name the other side sees. libjami links the file it sends, so
  /// the copy stays in the app's `outgoing` folder.
  /// A photo (`photo`) goes upright, as a JPEG at most 2560 px: the desktop does not read
  /// the EXIF orientation iOS's picker leaves on it.
  Future<void> sendFile(Chat c, String source, String name, {bool photo = false}) async {
    final a = account, support = _support;
    if (a == null || support == null) return;
    final dir = Directory('${support.path}/outgoing/${DateTime.now().microsecondsSinceEpoch}');
    await dir.create(recursive: true);
    final safe = name.replaceAll(RegExp(r'[/\\:]'), '_');
    final path = '${dir.path}/${safe.isEmpty ? 'file' : safe}';
    if (photo) {
      await copper.uprightPhoto(src: source, dst: path, maxSide: 2560);
    } else {
      await File(source).copy(path);
    }
    await copper.sendFile(account: a.id, conversation: c.id, path: path);
  }

  @override
  void dispose() {
    voice.dispose();
    recording.dispose();
    _events?.cancel();
    super.dispose();
  }
}
