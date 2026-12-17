// One conversation: its texts, photos and files, and a box to write or attach.
import 'dart:io';

import 'package:file_picker/file_picker.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:image_picker/image_picker.dart';
import 'package:share_plus/share_plus.dart';

import '../calls.dart' show CallBridge, VideoBridge;
import '../card.dart';
import '../model.dart';
import '../src/rust/api/copper.dart' as copper;
import '../theme/palette.dart';
import '../theme/shape.dart';
import '../voice.dart';
import 'chats.dart' show Initial, when;
import 'info.dart';

class ConversationScreen extends StatefulWidget {
  const ConversationScreen({super.key, required this.model, required this.chat});
  final CopperModel model;
  final Chat chat;

  @override
  State<ConversationScreen> createState() => _ConversationScreenState();
}

class _ConversationScreenState extends State<ConversationScreen> {
  final text = TextEditingController();
  final focus = FocusNode();
  /// The message the next one answers (Reply in a message's menu).
  copper.Message? replying;
  /// Our message whose text the box changes (Edit in its menu).
  copper.Message? editing;

  /// The emojis a long press offers, as WhatsApp's row.
  static const quick = ['👍', '❤️', '😂', '😮', '😢', '🙏'];

  /// A long press on a message: an emoji on it, Reply, Copy; on yours also Edit and Delete.
  Future<void> _menu(copper.Message m) async {
    final model = widget.model, l = model.look;
    if (deleted(m)) return;
    final mine = m.author == model.account?.uri;
    final what = await showModalBottomSheet<String>(
      context: context,
      backgroundColor: l.bar,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.vertical(top: Radius.circular(l.radius))),
      builder: (context) => SafeArea(
        child: Column(mainAxisSize: MainAxisSize.min, children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(12, 14, 12, 6),
            child: Row(mainAxisAlignment: MainAxisAlignment.spaceEvenly, children: [
              for (final e in quick)
                InkResponse(
                  onTap: () => Navigator.pop(context, 'emoji:$e'),
                  radius: 26,
                  child: Padding(padding: const EdgeInsets.all(6), child: Text(e, style: const TextStyle(fontSize: 28))),
                ),
            ]),
          ),
          ListTile(
            tileColor: l.bar,
            leading: Icon(Icons.reply, color: l.accent),
            title: const Text('Reply'),
            onTap: () => Navigator.pop(context, 'reply'),
          ),
          if (m.file == null)
            ListTile(
              tileColor: l.bar,
              leading: Icon(Icons.copy, color: l.accent),
              title: const Text('Copy'),
              onTap: () => Navigator.pop(context, 'copy'),
            ),
          if (!deleted(m) && (m.file == null || widget.model.pathOf(m.file!) != null))
            ListTile(
              tileColor: l.bar,
              leading: Icon(Icons.forward_outlined, color: l.accent),
              title: const Text('Forward'),
              onTap: () => Navigator.pop(context, 'forward'),
            ),
          if (mine && m.file == null)
            ListTile(
              tileColor: l.bar,
              leading: Icon(Icons.edit_outlined, color: l.accent),
              title: const Text('Edit'),
              onTap: () => Navigator.pop(context, 'edit'),
            ),
          if (mine)
            ListTile(
              tileColor: l.bar,
              leading: Icon(Icons.delete_outline, color: l.red),
              title: Text('Delete', style: TextStyle(color: l.red)),
              onTap: () => Navigator.pop(context, 'delete'),
            ),
        ]),
      ),
    );
    if (what == null || !mounted) return;
    if (what.startsWith('emoji:')) {
      _react(m, what.substring(6));
    } else if (what == 'reply') {
      setState(() => replying = m);
      focus.requestFocus();
    } else if (what == 'copy') {
      await Clipboard.setData(ClipboardData(text: m.text));
    } else if (what == 'edit') {
      setState(() {
        replying = null;
        editing = m;
      });
      text.text = m.text;
      text.selection = TextSelection.collapsed(offset: m.text.length);
      focus.requestFocus();
    } else if (what == 'delete') {
      _delete(m);
    } else if (what == 'forward') {
      _forward(m);
    }
  }

  /// Send [m] (its text, or its file once here) to the chats picked.
  Future<void> _forward(copper.Message m) async {
    final model = widget.model, l = model.look;
    final chats = model.sorted.where((c) => c.id != widget.chat.id).toList();
    final picked = <Chat>{};
    final ok = await showDialog<bool>(
      context: context,
      builder: (context) => StatefulBuilder(
        builder: (context, set) => AlertDialog(
          backgroundColor: l.bar,
          title: const Text('Forward to'),
          content: SizedBox(
            width: double.maxFinite,
            child: ListView(shrinkWrap: true, children: [
              for (final c in chats)
                CheckboxListTile(
                  value: picked.contains(c),
                  onChanged: (v) => set(() => v == true ? picked.add(c) : picked.remove(c)),
                  title: Text(model.title(c), maxLines: 1, overflow: TextOverflow.ellipsis),
                ),
            ]),
          ),
          actions: [
            TextButton(onPressed: () => Navigator.pop(context, false), child: const Text('Cancel')),
            TextButton(onPressed: () => Navigator.pop(context, true), child: const Text('Send')),
          ],
        ),
      ),
    );
    if (ok != true || picked.isEmpty) return;
    final path = m.file == null ? null : model.pathOf(m.file!);
    try {
      // A text says where it came from in its first line (a forwarded one keeps the first
      // sender); a file goes as it is, with that line as a text before it.
      final from = model.name(m.author);
      final mark = '$forwardMark from $from';
      for (final c in picked) {
        if (path != null) {
          await model.send(c, '$mark\n${m.file!.name}');
          await model.sendFile(c, path, m.file!.name);
        } else {
          await model.send(c, forwardOf(m.text) != null ? m.text : '$mark\n${m.text}');
        }
      }
      if (mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text(picked.length == 1 ? 'Forwarded' : 'Forwarded to ${picked.length} chats')));
      }
    } catch (e) {
      if (mounted) ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('Not forwarded: $e')));
    }
  }

  /// Delete our message for everyone, once confirmed.
  Future<void> _delete(copper.Message m) async {
    final l = widget.model.look;
    final sure = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        backgroundColor: l.bar,
        title: const Text('Delete for everyone?'),
        content: Text(m.file == null
            ? 'The message goes from this chat on every device; "message deleted" stays in its place.'
            : 'The file is withdrawn from this chat on every device.'),
        actions: [
          TextButton(onPressed: () => Navigator.pop(context, false), child: const Text('Cancel')),
          TextButton(
            onPressed: () => Navigator.pop(context, true),
            child: Text('Delete', style: TextStyle(color: l.red)),
          ),
        ],
      ),
    );
    if (sure != true) return;
    try {
      await widget.model.edit(widget.chat, m, '');
    } catch (e) {
      _say('Not deleted: $e');
    }
  }

  /// A card's comments (its replies), with a box to add one.
  Future<void> _comments(copper.Message card) async {
    final model = widget.model, l = model.look;
    await showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      backgroundColor: l.bar,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.vertical(top: Radius.circular(l.radius))),
      builder: (context) => CommentsSheet(model: model, chat: widget.chat, card: card),
    );
  }

  Future<void> _react(copper.Message m, String emoji) async {
    try {
      await widget.model.react(widget.chat, m, emoji);
    } catch (e) {
      _say('Not sent: $e');
    }
  }

  @override
  void initState() {
    super.initState();
    widget.model.viewing(widget.chat);
    // The microphone shows while the box is empty; the others see "typing…".
    var last = '';
    text.addListener(() {
      setState(() {});
      if (text.text == last) return;
      last = text.text;
      if (editing == null) widget.model.typing(widget.chat, text.text.isEmpty);
    });
  }

  @override
  void dispose() {
    final m = widget.model;
    if (m.notifier.open == widget.chat.id) m.viewing(null);
    if (m.recording.on) m.recording.cancel();
    m.typing(widget.chat, true);
    text.dispose();
    focus.dispose();
    super.dispose();
  }

  Future<void> _record() async {
    if (!await widget.model.recording.start()) {
      _say('Copper may not use the microphone: allow it in Settings › Copper');
    }
  }

  Future<void> _sendRecording() async {
    final path = await widget.model.recording.finish();
    if (path == null) return;
    try {
      await widget.model.sendFile(widget.chat, path, path.split('/').last);
    } catch (e) {
      _say('Not sent: $e');
    }
  }

  void _say(String s) {
    if (mounted) ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(s)));
  }

  Future<void> _send() async {
    final t = text.text;
    if (t.trim().isEmpty) return;
    text.clear();
    final changing = editing;
    if (changing != null) {
      setState(() => editing = null);
      if (t == changing.text) return;
      try {
        await widget.model.edit(widget.chat, changing, t);
      } catch (e) {
        _say('Not changed: $e');
      }
      return;
    }
    final to = replying?.id ?? '';
    setState(() => replying = null);
    try {
      await widget.model.send(widget.chat, t, replyTo: to);
    } catch (e) {
      _say('Not sent: $e');
    }
  }

  /// Photo library, camera or any file, then sent as it is.
  Future<void> _attach() async {
    final l = widget.model.look;
    final how = await showModalBottomSheet<String>(
      context: context,
      backgroundColor: l.bar,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.vertical(top: Radius.circular(l.radius))),
      builder: (context) => SafeArea(
        child: Column(mainAxisSize: MainAxisSize.min, children: [
          for (final (key, icon, label) in [
            ('photo', Icons.photo_outlined, 'Photo'),
            ('camera', Icons.photo_camera_outlined, 'Camera'),
            ('file', Icons.insert_drive_file_outlined, 'File'),
          ])
            ListTile(
              tileColor: l.bar,
              leading: Icon(icon, color: l.accent),
              title: Text(label),
              onTap: () => Navigator.pop(context, key),
            ),
        ]),
      ),
    );
    if (how == null) return;
    try {
      final picked = <(String, String)>[];
      if (how == 'file') {
        for (final f in await FilePicker.pickFiles()) {
          if (f.path != null) picked.add((f.path!, f.name));
        }
      } else {
        // A size set makes iOS's picker write a JPEG (else HEIC, which the desktop cannot
        // show); turned upright and compressed once, in Rust.
        final x = await ImagePicker().pickImage(
          source: how == 'camera' ? ImageSource.camera : ImageSource.gallery,
          maxWidth: 4096,
          maxHeight: 4096,
        );
        if (x != null) picked.add((x.path, _photoName('photo.jpg')));
      }
      for (final (path, name) in picked) {
        await widget.model.sendFile(widget.chat, path, name, photo: how != 'file');
      }
    } catch (e) {
      _say('Not sent: $e');
    }
  }

  /// "IMG_20261210_101500.jpg" for a photo, as cameras name them.
  static String _photoName(String picked) {
    final t = DateTime.now();
    String two(int n) => n.toString().padLeft(2, '0');
    final ext = picked.contains('.') ? picked.split('.').last.toLowerCase() : 'jpg';
    return 'IMG_${t.year}${two(t.month)}${two(t.day)}_${two(t.hour)}${two(t.minute)}${two(t.second)}.$ext';
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: widget.model,
      builder: (context, _) {
        final model = widget.model;
        final me = model.account?.uri;
        final l = model.look;
        final msgs = widget.chat.visible.reversed.toList();
        return Scaffold(
          appBar: AppBar(
              titleSpacing: 0,
              // The header's avatar, larger and in the app's shape (the mock-up's).
              title: GestureDetector(
                onTap: () => Navigator.of(context)
                    .push(MaterialPageRoute<void>(builder: (_) => InfoScreen(model: model, chat: widget.chat))),
                child: Row(children: [
                Initial(model.title(widget.chat),
                    model: model,
                    size: 40,
                    seedKey: widget.chat.peers.length == 1 ? widget.chat.peers.first : widget.chat.id),
                const SizedBox(width: 10),
                Expanded(
                  child: Column(crossAxisAlignment: CrossAxisAlignment.start, mainAxisSize: MainAxisSize.min, children: [
                    Text(model.title(widget.chat), maxLines: 1, overflow: TextOverflow.ellipsis),
                    if (widget.chat.composing)
                      Text('typing…', style: TextStyle(color: l.accent, fontSize: 13, fontWeight: FontWeight.w400)),
                  ]),
                ),
              ]),
              ),
              actions: [
            if (CallBridge.supported && widget.chat.peers.isNotEmpty)
              IconButton(
                tooltip: 'Call',
                icon: const Icon(Icons.call),
                onPressed: model.call != null
                    ? null
                    : () async {
                        final e = await model.placeCall(widget.chat);
                        if (e != null) _say(e);
                      },
              ),
            if (VideoBridge.supported && widget.chat.peers.isNotEmpty)
              IconButton(
                tooltip: 'Video call',
                icon: const Icon(Icons.videocam),
                onPressed: model.call != null
                    ? null
                    : () async {
                        final e = await model.placeCall(widget.chat, video: true);
                        if (e != null) _say(e);
                      },
              ),
          ]),
          body: Column(children: [
            Expanded(
              child: ListView.builder(
                reverse: true,
                padding: const EdgeInsets.all(12),
                itemCount: msgs.length,
                itemBuilder: (context, i) {
                  // Near the oldest one here: the ones before it.
                  if (i >= msgs.length - 5) model.older(widget.chat);
                  final m = msgs[i];
                  final mine = m.author == me || m.author.isEmpty;
                  final f = m.file;
                  final photo = f != null && isImage(f.name);
                  final sound = f != null && isVoice(f.name);
                  final card = f == null ? cardOf(m.text) : null;
                  if (f != null) model.showing(widget.chat, m);
                  final quoted = m.replyTo.isEmpty ? null : widget.chat.messages.where((x) => x.id == m.replyTo).firstOrNull;
                  return Align(
                    alignment: mine ? Alignment.centerRight : Alignment.centerLeft,
                    child: GestureDetector(
                    onLongPress: () => _menu(m),
                    child: Container(
                      margin: const EdgeInsets.symmetric(vertical: 3),
                      // Slanted: room for the lean and the ink shadow.
                      padding: photo
                          ? EdgeInsets.fromLTRB(l.slanted ? 10 : 3, 3, l.slanted ? 10 : 3, l.slanted ? 6 : 3)
                          : l.slanted
                              ? const EdgeInsets.fromLTRB(18, 9, 18, 9)
                              : const EdgeInsets.fromLTRB(12, 8, 12, 6),
                      constraints: BoxConstraints(maxWidth: MediaQuery.sizeOf(context).width * 0.8),
                      // The app's shape: slanted and torn by the message's id (a photo's
                      // edge is not torn), yours with the ink shadow; or round.
                      decoration: ShapeDecoration(
                        color: mine ? l.mine : l.theirs,
                        shape: CopperBorder(
                          kind: Kind.bubble,
                          slanted: l.slanted,
                          seed: seedOf(m.id),
                          torn: photo ? false : null,
                          ink: mine ? l.ink : null,
                        ),
                      ),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.end,
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          if (m.replyTo.isNotEmpty) _Quote(model: model, message: quoted),
                          Align(
                            alignment: Alignment.centerLeft,
                            widthFactor: 1,
                            child: f == null
                                ? deleted(m)
                                    ? Text('message deleted',
                                        style: TextStyle(color: l.quiet, fontSize: 15, fontStyle: FontStyle.italic))
                                    : card != null
                                        ? Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                                            CardView(card: card, look: l),
                                            const SizedBox(height: 4),
                                            InkWell(
                                              onTap: () => _comments(m),
                                              child: Padding(
                                                padding: const EdgeInsets.symmetric(vertical: 4),
                                                child: Row(mainAxisSize: MainAxisSize.min, children: [
                                                  Icon(Icons.mode_comment_outlined, size: 16, color: l.accent),
                                                  const SizedBox(width: 6),
                                                  Text(switch (widget.chat.commentsOn(m).length) {
                                                    0 => 'Comment',
                                                    1 => '1 comment',
                                                    final n => '$n comments',
                                                  }, style: TextStyle(color: l.accent, fontSize: 13)),
                                                ]),
                                              ),
                                            ),
                                          ])
                                        : _Text(model: model, text: m.text)
                                : photo
                                    ? _Photo(model: model, chat: widget.chat, message: m)
                                    : sound
                                        ? VoiceBubble(model: model, chat: widget.chat, message: m)
                                        : _File(model: model, chat: widget.chat, message: m),
                          ),
                          if (m.reactions.isNotEmpty) _Reactions(model: model, message: m, onTap: (e) => _react(m, e)),
                          const SizedBox(height: 2),
                          Padding(
                            padding: photo ? const EdgeInsets.fromLTRB(0, 0, 6, 2) : EdgeInsets.zero,
                            child: Row(mainAxisSize: MainAxisSize.min, children: [
                              if (m.edited && !deleted(m))
                                Text('edited · ', style: TextStyle(color: l.quiet, fontSize: 11)),
                              Text(when(m.timestamp), style: TextStyle(color: l.quiet, fontSize: 11)),
                              if (ticksOf(m, me) case final t?) ...[
                                const SizedBox(width: 4),
                                _Ticks(t, l),
                              ],
                            ]),
                          ),
                        ],
                      ),
                    ),
                    ),
                  );
                },
              ),
            ),
            if (editing != null)
              Container(
                color: l.bar,
                padding: const EdgeInsets.fromLTRB(12, 8, 4, 0),
                child: Row(children: [
                  Icon(Icons.edit_outlined, color: l.accent, size: 20),
                  const SizedBox(width: 8),
                  Expanded(child: Text('Editing your message', style: TextStyle(color: l.accent, fontWeight: FontWeight.w700))),
                  IconButton(
                    onPressed: () {
                      setState(() => editing = null);
                      text.clear();
                    },
                    icon: Icon(Icons.close, color: l.quiet),
                    tooltip: 'Keep it as it was',
                  ),
                ]),
              ),
            if (replying case final r?)
              Container(
                color: l.bar,
                padding: const EdgeInsets.fromLTRB(12, 8, 4, 0),
                child: Row(children: [
                  Icon(Icons.reply, color: l.accent, size: 20),
                  const SizedBox(width: 8),
                  Expanded(child: _Quote(model: model, message: r)),
                  IconButton(
                    onPressed: () => setState(() => replying = null),
                    icon: Icon(Icons.close, color: l.quiet),
                    tooltip: 'Not a reply',
                  ),
                ]),
              ),
            Container(
              decoration: BoxDecoration(color: l.bar, border: Border(top: BorderSide(color: l.hair))),
              child: SafeArea(
                child: Padding(
                  padding: const EdgeInsets.fromLTRB(4, 8, 4, 8),
                  child: ListenableBuilder(
                    listenable: model.recording,
                    builder: (context, _) => model.recording.on
                        ? _RecordingBar(model: model, onSend: _sendRecording)
                        : Row(children: [
                            IconButton(onPressed: _attach, icon: Icon(Icons.add, color: l.bright), tooltip: 'Attach'),
                            Expanded(
                              child: TextField(
                                controller: text,
                                focusNode: focus,
                                key: const Key('composer'),
                                decoration: const InputDecoration(hintText: 'Message'),
                                onSubmitted: (_) => _send(),
                              ),
                            ),
                            text.text.isEmpty
                                ? IconButton(
                                    onPressed: _record,
                                    icon: Icon(Icons.mic_none, color: l.accent),
                                    tooltip: 'Record a voice message')
                                : IconButton(onPressed: _send, icon: Icon(Icons.send, color: l.accent), tooltip: 'Send'),
                          ]),
                  ),
                ),
              ),
            ),
          ]),
        );
      },
    );
  }
}

/// "1.2 MB".
String size(int bytes) {
  if (bytes < 1024) return '$bytes B';
  const units = ['KB', 'MB', 'GB'];
  var v = bytes / 1024;
  var u = 0;
  while (v >= 1024 && u < units.length - 1) {
    v /= 1024;
    u++;
  }
  return '${v.toStringAsFixed(v < 10 ? 1 : 0)} ${units[u]}';
}

/// Open a file in another app, or save it to Files (the system's share sheet).
Future<void> share(BuildContext context, String path) async {
  final box = context.findRenderObject() as RenderBox?;
  await SharePlus.instance.share(ShareParams(
    files: [XFile(path)],
    sharePositionOrigin: box == null ? null : box.localToGlobal(Offset.zero) & box.size,
  ));
}

/// A photo in the conversation: shown once here, tap for the whole of it.
class _Photo extends StatelessWidget {
  const _Photo({required this.model, required this.chat, required this.message});
  final CopperModel model;
  final Chat chat;
  final copper.Message message;

  @override
  Widget build(BuildContext context) {
    final l = model.look;
    final f = message.file!;
    final path = model.pathOf(f);
    final radius = BorderRadius.circular(l.rounded ? l.radius - 2 : 0);
    if (path == null) {
      final state = model.stateOf(f);
      return InkWell(
        onTap: () => model.download(chat, message),
        child: Container(
          width: 220,
          height: 160,
          decoration: BoxDecoration(color: l.raised, borderRadius: radius),
          alignment: Alignment.center,
          child: switch (state) {
            FileState.going => SizedBox.square(dimension: 24, child: CircularProgressIndicator(strokeWidth: 2, color: l.accent)),
            FileState.failed => Text('did not arrive · tap to retry', style: TextStyle(color: l.red, fontSize: 12)),
            _ => Column(mainAxisSize: MainAxisSize.min, children: [
                Icon(Icons.download, color: l.accent),
                Text('${f.name} · ${size(f.size.toInt())}', style: TextStyle(color: l.quiet, fontSize: 12)),
              ]),
          },
        ),
      );
    }
    return GestureDetector(
      onTap: () => Navigator.of(context).push(MaterialPageRoute<void>(
          builder: (_) => PhotoScreen(look: l, path: path, name: f.name))),
      child: ClipRRect(
        borderRadius: radius,
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxHeight: 320, minWidth: 120),
          child: Image.file(File(path),
              cacheWidth: 900,
              fit: BoxFit.cover,
              errorBuilder: (_, _, _) => Padding(
                    padding: const EdgeInsets.all(8),
                    child: Text('file · ${f.name}', style: TextStyle(color: l.bright)),
                  )),
        ),
      ),
    );
  }
}

/// Any other file: its name and size; tap to fetch it, then to open or save it.
class _File extends StatelessWidget {
  const _File({required this.model, required this.chat, required this.message});
  final CopperModel model;
  final Chat chat;
  final copper.Message message;

  @override
  Widget build(BuildContext context) {
    final l = model.look;
    final f = message.file!;
    final path = model.pathOf(f);
    final state = model.stateOf(f);
    final Widget icon = switch (state) {
      FileState.going => SizedBox.square(dimension: 20, child: CircularProgressIndicator(strokeWidth: 2, color: l.accent)),
      FileState.done => Icon(Icons.insert_drive_file_outlined, color: l.accent),
      FileState.failed => Icon(Icons.error_outline, color: l.red),
      FileState.remote => Icon(Icons.download, color: l.accent),
    };
    final note = switch (state) {
      FileState.going => 'downloading…',
      FileState.failed => 'did not arrive · tap to retry',
      FileState.remote => '${size(f.size.toInt())} · tap to download',
      FileState.done => size(f.size.toInt()),
    };
    return InkWell(
      onTap: () => path != null ? share(context, path) : model.download(chat, message),
      child: Row(mainAxisSize: MainAxisSize.min, children: [
        icon,
        const SizedBox(width: 10),
        Flexible(
          child: Column(crossAxisAlignment: CrossAxisAlignment.start, mainAxisSize: MainAxisSize.min, children: [
            Text(f.name, style: TextStyle(color: l.bright, fontSize: 14), maxLines: 2, overflow: TextOverflow.ellipsis),
            Text(note, style: TextStyle(color: state == FileState.failed ? l.red : l.quiet, fontSize: 12)),
          ]),
        ),
      ]),
    );
  }
}

/// A photo on its own: pinch to zoom, share to save or send it elsewhere.
class PhotoScreen extends StatelessWidget {
  const PhotoScreen({super.key, required this.look, required this.path, required this.name});
  final Look look;
  final String path;
  final String name;

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: Colors.black,
      appBar: AppBar(
        backgroundColor: Colors.black,
        foregroundColor: Colors.white,
        shape: const Border(),
        title: Text(name, style: const TextStyle(color: Colors.white, fontSize: 14)),
        actions: [
          Builder(
            builder: (context) => IconButton(
              tooltip: 'Share or save',
              icon: const Icon(Icons.ios_share),
              onPressed: () => share(context, path),
            ),
          ),
        ],
      ),
      body: InteractiveViewer(
        maxScale: 6,
        child: Center(child: Image.file(File(path))),
      ),
    );
  }
}

/// While recording: a red dot, the time, the level; the bin drops it, the arrow sends it.
class _RecordingBar extends StatelessWidget {
  const _RecordingBar({required this.model, required this.onSend});
  final CopperModel model;
  final Future<void> Function() onSend;

  @override
  Widget build(BuildContext context) {
    final l = model.look;
    final r = model.recording;
    return Row(children: [
      IconButton(
        onPressed: r.cancel,
        icon: Icon(Icons.delete_outline, color: l.quiet),
        tooltip: 'Drop it',
      ),
      Container(width: 10, height: 10, decoration: BoxDecoration(color: l.red, shape: BoxShape.circle)),
      const SizedBox(width: 10),
      Text(clock(r.elapsed), style: TextStyle(color: l.bright, fontSize: 15)),
      const SizedBox(width: 14),
      Expanded(
        child: ClipRRect(
          borderRadius: BorderRadius.circular(l.radius),
          child: LinearProgressIndicator(value: r.level, minHeight: 6, color: l.accent, backgroundColor: l.hair),
        ),
      ),
      IconButton(onPressed: onSend, icon: Icon(Icons.arrow_upward, color: l.accent), tooltip: 'Send it'),
    ]);
  }
}

/// A voice message: a round play button, the level bars (tap or drag along them to move),
/// the time, and the desktop's transcript under it.
class VoiceBubble extends StatefulWidget {
  const VoiceBubble({super.key, required this.model, required this.chat, required this.message});
  final CopperModel model;
  final Chat chat;
  final copper.Message message;

  @override
  State<VoiceBubble> createState() => _VoiceBubbleState();
}

class _VoiceBubbleState extends State<VoiceBubble> {
  bool more = false;

  @override
  Widget build(BuildContext context) {
    final model = widget.model;
    final l = model.look;
    final f = widget.message.file!;
    final path = model.pathOf(f);
    final v = model.voice;
    if (path != null) v.prepare(f.id, path);
    final transcript = widget.chat.transcriptOf(widget.message);
    return ListenableBuilder(
      listenable: v,
      builder: (context, _) {
        final s = v.sound(f.id);
        final mine = v.current == f.id;
        final at = s == null || !mine || s.millis == 0 ? 0.0 : v.position.inMilliseconds / s.millis.toInt();
        final state = model.stateOf(f);
        final Widget button = switch ((path, s)) {
          (null, _) when state == FileState.going =>
            SizedBox.square(dimension: 20, child: CircularProgressIndicator(strokeWidth: 2, color: l.background)),
          (null, _) => Icon(state == FileState.failed ? Icons.refresh : Icons.download, color: l.background),
          (_, null) when v.broken(f.id) => Icon(Icons.error_outline, color: l.background),
          (_, null) => SizedBox.square(dimension: 20, child: CircularProgressIndicator(strokeWidth: 2, color: l.background)),
          _ => Icon(mine && v.playing ? Icons.pause : Icons.play_arrow, color: l.background),
        };
        final time = s == null
            ? (path == null ? size(f.size.toInt()) : '')
            : mine
                ? '${clock(v.position)} / ${clock(Duration(milliseconds: s.millis.toInt()))}'
                : clock(Duration(milliseconds: s.millis.toInt()));
        return SizedBox(
          width: 250,
          child: Column(crossAxisAlignment: CrossAxisAlignment.start, mainAxisSize: MainAxisSize.min, children: [
            Row(children: [
              GestureDetector(
                onTap: () {
                  if (path == null) {
                    model.download(widget.chat, widget.message);
                  } else {
                    v.toggle(f.id);
                  }
                },
                child: Container(
                  width: 38,
                  height: 38,
                  alignment: Alignment.center,
                  decoration: BoxDecoration(color: l.accent, shape: BoxShape.circle),
                  child: button,
                ),
              ),
              const SizedBox(width: 10),
              Expanded(
                child: LayoutBuilder(builder: (context, box) {
                  void go(double x) {
                    if (s != null) v.seek(f.id, x / box.maxWidth);
                  }
                  return GestureDetector(
                    onTapDown: (d) => go(d.localPosition.dx),
                    onHorizontalDragUpdate: (d) => go(d.localPosition.dx),
                    child: SizedBox(
                      height: 30,
                      child: CustomPaint(painter: _Bars(s?.bars ?? const [], at, l.accent, l.quiet)),
                    ),
                  );
                }),
              ),
            ]),
            Padding(
              padding: const EdgeInsets.only(left: 48, top: 2),
              child: Text(v.broken(f.id) ? 'cannot play this one' : time,
                  style: TextStyle(color: v.broken(f.id) ? l.red : l.quiet, fontSize: 11)),
            ),
            if (transcript != null && transcript.isNotEmpty) ...[
              const SizedBox(height: 6),
              Text(transcript,
                  style: TextStyle(color: l.bright, fontSize: 13),
                  maxLines: more ? null : 6,
                  overflow: more ? null : TextOverflow.ellipsis),
              if (transcript.length > 200)
                GestureDetector(
                  onTap: () => setState(() => more = !more),
                  child: Padding(
                    padding: const EdgeInsets.only(top: 2),
                    child: Text(more ? 'less' : 'more', style: TextStyle(color: l.accent, fontSize: 12)),
                  ),
                ),
            ],
          ]),
        );
      },
    );
  }
}

/// The level bars, played ones in the accent.
class _Bars extends CustomPainter {
  _Bars(this.bars, this.at, this.played, this.rest);
  final List<double> bars;
  final double at;
  final Color played, rest;

  @override
  void paint(Canvas canvas, Size size) {
    final n = bars.isEmpty ? 36 : bars.length;
    final step = size.width / n;
    final w = (step * 0.55).clamp(1.5, 4.0);
    for (var i = 0; i < n; i++) {
      final b = bars.isEmpty ? 0.15 : bars[i];
      final h = (size.height * b).clamp(2.0, size.height);
      final x = i * step + (step - w) / 2;
      final paint = Paint()..color = (i + 0.5) / n <= at ? played : rest;
      canvas.drawRRect(
        RRect.fromRectAndRadius(Rect.fromLTWH(x, (size.height - h) / 2, w, h), Radius.circular(w / 2)),
        paint,
      );
    }
  }

  @override
  bool shouldRepaint(_Bars old) => old.at != at || old.bars != bars || old.played != played;
}

/// ✓ sent, ✓✓ on their devices, ✓✓ in the accent once read, ! in red when it failed.
class _Ticks extends StatelessWidget {
  const _Ticks(this.ticks, this.l);
  final Ticks ticks;
  final Look l;

  @override
  Widget build(BuildContext context) {
    return switch (ticks) {
      Ticks.failed => Icon(Icons.error_outline, size: 14, color: l.red),
      Ticks.sent => Icon(Icons.done, size: 14, color: l.quiet),
      Ticks.delivered => Icon(Icons.done_all, size: 14, color: l.quiet),
      Ticks.read => Icon(Icons.done_all, size: 14, color: l.accent),
    };
  }
}

/// The message a reply answers, in one line above it: who and what (an older one not
/// loaded here: "an earlier message").
class _Quote extends StatelessWidget {
  const _Quote({required this.model, required this.message});
  final CopperModel model;
  final copper.Message? message;

  @override
  Widget build(BuildContext context) {
    final l = model.look, m = message;
    final who = m == null ? '' : (m.author == model.account?.uri ? 'You' : model.name(m.author));
    return Container(
      margin: const EdgeInsets.only(bottom: 4),
      padding: const EdgeInsets.fromLTRB(8, 3, 8, 3),
      decoration: BoxDecoration(
        color: l.background.withValues(alpha: 0.35),
        border: Border(left: BorderSide(color: l.accent, width: 3)),
      ),
      child: Column(crossAxisAlignment: CrossAxisAlignment.start, mainAxisSize: MainAxisSize.min, children: [
        if (who.isNotEmpty) Text(who, style: TextStyle(color: l.accent, fontSize: 12, fontWeight: FontWeight.w700)),
        Text(m == null ? 'an earlier message' : preview(m),
            maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: l.foreground, fontSize: 13)),
      ]),
    );
  }
}

/// The emojis on a message, one chip each with its count; yours in the accent. A tap
/// adds the same emoji, or takes yours back.
class _Reactions extends StatelessWidget {
  const _Reactions({required this.model, required this.message, required this.onTap});
  final CopperModel model;
  final copper.Message message;
  final void Function(String emoji) onTap;

  @override
  Widget build(BuildContext context) {
    final l = model.look, me = model.account?.uri;
    final counts = <String, int>{}, mine = <String>{};
    for (final r in message.reactions) {
      counts[r.emoji] = (counts[r.emoji] ?? 0) + 1;
      if (r.author == me) mine.add(r.emoji);
    }
    return Padding(
      padding: const EdgeInsets.only(top: 4),
      child: Wrap(spacing: 4, runSpacing: 4, children: [
        for (final e in counts.entries)
          InkWell(
            onTap: () => onTap(e.key),
            borderRadius: BorderRadius.circular(12),
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
              decoration: BoxDecoration(
                color: l.background.withValues(alpha: 0.35),
                borderRadius: BorderRadius.circular(12),
                border: Border.all(color: mine.contains(e.key) ? l.accent : l.hair),
              ),
              child: Text(e.value > 1 ? '${e.key} ${e.value}' : e.key, style: TextStyle(fontSize: 13, color: l.bright)),
            ),
          ),
      ]),
    );
  }
}

/// A card's comments, newest at the bottom, and a box to write one (a reply to the card,
/// as on the desktop; "@copper" in it asks the card's @copper).
class CommentsSheet extends StatefulWidget {
  const CommentsSheet({super.key, required this.model, required this.chat, required this.card});
  final CopperModel model;
  final Chat chat;
  final copper.Message card;

  @override
  State<CommentsSheet> createState() => _CommentsState();
}

class _CommentsState extends State<CommentsSheet> {
  final text = TextEditingController();

  @override
  void dispose() {
    text.dispose();
    super.dispose();
  }

  Future<void> _send() async {
    final t = text.text;
    if (t.trim().isEmpty) return;
    text.clear();
    try {
      await widget.model.send(widget.chat, t, replyTo: widget.card.id);
    } catch (e) {
      if (mounted) ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('Not sent: $e')));
    }
  }

  @override
  Widget build(BuildContext context) {
    final model = widget.model, l = model.look;
    final title = cardOf(widget.card.text)?.title ?? '';
    return Padding(
      padding: EdgeInsets.only(bottom: MediaQuery.viewInsetsOf(context).bottom),
      child: SizedBox(
        height: MediaQuery.sizeOf(context).height * 0.7,
        child: ListenableBuilder(
          listenable: model,
          builder: (context, _) {
            final comments = widget.chat.commentsOn(widget.card);
            return Column(children: [
              Padding(
                padding: const EdgeInsets.fromLTRB(16, 14, 16, 8),
                child: Text(title.isEmpty ? 'Comments' : title,
                    maxLines: 2, overflow: TextOverflow.ellipsis,
                    style: TextStyle(color: l.bright, fontSize: 16, fontWeight: FontWeight.w700)),
              ),
              Divider(height: 1, color: l.hair),
              Expanded(
                child: comments.isEmpty
                    ? Center(child: Text('No comments yet', style: TextStyle(color: l.quiet)))
                    : ListView(padding: const EdgeInsets.all(12), children: [
                        for (final m in comments)
                          Padding(
                            padding: const EdgeInsets.only(bottom: 10),
                            child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                              Text(
                                  '${m.author == model.account?.uri ? 'You' : model.name(m.author)} · ${when(m.timestamp)}',
                                  style: TextStyle(color: l.accent, fontSize: 12, fontWeight: FontWeight.w700)),
                              const SizedBox(height: 2),
                              Text(deleted(m) ? 'message deleted' : m.text,
                                  style: TextStyle(color: deleted(m) ? l.quiet : l.bright, fontSize: 15)),
                            ]),
                          ),
                      ]),
              ),
              SafeArea(
                top: false,
                child: Padding(
                  padding: const EdgeInsets.fromLTRB(12, 4, 4, 8),
                  child: Row(children: [
                    Expanded(
                      child: TextField(
                        controller: text,
                        autofocus: comments.isEmpty,
                        decoration: const InputDecoration(hintText: 'Write a comment'),
                        onSubmitted: (_) => _send(),
                      ),
                    ),
                    IconButton(onPressed: _send, icon: Icon(Icons.send, color: l.accent), tooltip: 'Send'),
                  ]),
                ),
              ),
            ]);
          },
        ),
      ),
    );
  }
}

/// A text, with "Forwarded from …" above it when it was forwarded (its first line).
class _Text extends StatelessWidget {
  const _Text({required this.model, required this.text});
  final CopperModel model;
  final String text;

  @override
  Widget build(BuildContext context) {
    final l = model.look, fwd = forwardOf(text);
    final body = Text(fwd?.body ?? text, style: TextStyle(color: l.bright, fontSize: 16));
    if (fwd == null) return body;
    return Column(crossAxisAlignment: CrossAxisAlignment.start, mainAxisSize: MainAxisSize.min, children: [
      Row(mainAxisSize: MainAxisSize.min, children: [
        Icon(Icons.forward, size: 14, color: l.quiet),
        const SizedBox(width: 4),
        Flexible(
          child: Text(fwd.from.isEmpty ? 'Forwarded' : 'Forwarded from ${fwd.from}',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(color: l.quiet, fontSize: 12, fontStyle: FontStyle.italic)),
        ),
      ]),
      const SizedBox(height: 2),
      body,
    ]);
  }
}
