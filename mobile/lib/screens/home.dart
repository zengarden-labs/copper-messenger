// The four places: Chats, Feed, Contacts, Settings, at the bottom of the screen. What
// opens from them covers them.
import 'package:flutter/material.dart';

import '../model.dart';
import 'chats.dart';
import 'contacts.dart';
import 'feed.dart';
import 'settings.dart';

class HomeScreen extends StatefulWidget {
  const HomeScreen({super.key, required this.model});
  final CopperModel model;

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  int place = 0;

  @override
  Widget build(BuildContext context) {
    final m = widget.model, l = m.look;
    final unread = m.sorted.fold(0, (n, c) => n + (m.isMuted(c.id) ? 0 : c.unread)) + m.requests.length;
    Widget count(IconData i, int n) => Badge(
          isLabelVisible: n > 0,
          backgroundColor: l.fill,
          textColor: l.onFill,
          label: Text(n > 99 ? '99+' : '$n'),
          child: Icon(i),
        );
    // Back goes to Chats before it leaves the app.
    return PopScope(
      canPop: place == 0,
      onPopInvokedWithResult: (did, _) {
        if (!did) setState(() => place = 0);
      },
      child: Scaffold(
        backgroundColor: l.background,
        body: IndexedStack(index: place, children: [
          ChatsScreen(model: m),
          FeedScreen(model: m),
          ContactsScreen(model: m),
          SettingsScreen(model: m),
        ]),
        bottomNavigationBar: DecoratedBox(
          decoration: BoxDecoration(border: Border(top: BorderSide(color: l.hair))),
          child: NavigationBar(
            selectedIndex: place,
            onDestinationSelected: (i) {
              if (i == 1 || place == 1) m.feedSeen();
              setState(() => place = i);
            },
            destinations: [
              NavigationDestination(icon: count(Icons.chat_bubble_outline, unread), label: 'Chats'),
              NavigationDestination(icon: count(Icons.article_outlined, m.newCards), label: 'Feed'),
              const NavigationDestination(icon: Icon(Icons.people_outline), label: 'Contacts'),
              const NavigationDestination(icon: Icon(Icons.tune), label: 'Settings'),
            ],
          ),
        ),
      ),
    );
  }
}
