// Copper on the phones (D-29): Flutter screens on Copper's Rust crates.
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart';

import 'calls.dart';
import 'model.dart';
import 'screens/chats.dart';
import 'screens/conversation.dart';
import 'screens/restore.dart';
import 'src/rust/frb_generated.dart';
import 'theme/edge.dart';
import 'theme/look.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  // iOS: the Rust library is linked into the app (plugins/copper_native); Android: a .so.
  await RustLib.init(
      externalLibrary: Platform.isIOS ? ExternalLibrary.process(iKnowHowToUseIt: true) : null);
  final model = CopperModel();
  // A tapped notification: its conversation over the chat list.
  model.showChat = (chat) {
    final nav = navigator.currentState;
    if (nav == null) return;
    nav.popUntil((r) => r.isFirst);
    nav.push(MaterialPageRoute<void>(builder: (_) => ConversationScreen(model: model, chat: chat)));
  };
  model.showCallScreen = () =>
      navigator.currentState?.push(MaterialPageRoute<void>(builder: (_) => CallScreen(model: model)));
  runApp(CopperApp(model: model));
  await model.start();
}

final navigator = GlobalKey<NavigatorState>();

class CopperApp extends StatelessWidget {
  const CopperApp({super.key, required this.model});
  final CopperModel model;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: model,
      builder: (context, _) => MaterialApp(
        title: 'Copper',
        navigatorKey: navigator,
        debugShowCheckedModeBanner: false,
        theme: themeOf(model.look),
        // The copper wire round every screen (it takes no touches).
        builder: (context, child) => Stack(children: [
          if (child != null) child,
          Positioned.fill(child: EdgeWire(look: model.look)),
        ]),
        // Its own listener: the Navigator keeps the first page it built, so the app's
        // rebuild alone does not reach it (names that arrive later, requests).
        home: ListenableBuilder(listenable: model, builder: (context, _) => _home()),
      ),
    );
  }

  Widget _home() {
    if (model.error != null) {
      return Scaffold(body: Center(child: Text('Copper could not start: ${model.error}')));
    }
    if (!model.started) return const Scaffold(body: Center(child: CircularProgressIndicator()));
    if (model.account == null) return RestoreScreen(model: model);
    return ChatsScreen(model: model);
  }
}
