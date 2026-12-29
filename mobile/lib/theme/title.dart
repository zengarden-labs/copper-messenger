// Titles and the small parts several screens share.
import 'package:flutter/material.dart';

import 'look.dart';
import 'palette.dart';

/// A screen's title, for the places at the bottom (the others have an app bar).
class CopperTitle extends StatelessWidget {
  const CopperTitle(this.text, {super.key, required this.look});
  final String text;
  final Look look;

  @override
  Widget build(BuildContext context) => Padding(
        padding: const EdgeInsets.fromLTRB(16, 14, 8, 14),
        child: Text(text, style: TextStyle(fontFamily: titleFont, fontSize: 24, fontWeight: FontWeight.w700, color: look.bright, height: 1.2)),
      );
}

/// A quiet label over a group.
Widget groupLabel(String text, Look l) => Padding(
      padding: const EdgeInsets.fromLTRB(16, 18, 16, 6),
      child: Text(text, style: TextStyle(color: l.quiet, fontSize: 13)),
    );

/// A small outlined word after a name: "agent".
Widget smallChip(String text, Look l) => Container(
      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 1),
      decoration: BoxDecoration(border: Border.all(color: l.edge)),
      child: Text(text, style: TextStyle(color: l.quiet, fontSize: 12)),
    );

/// One of a row of choices: outlined, the chosen one on the accent.
class Choice extends StatelessWidget {
  const Choice(this.label, {super.key, required this.look, required this.on, required this.onTap});
  final String label;
  final Look look;
  final bool on;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) => InkWell(
        onTap: onTap,
        child: Container(
          constraints: const BoxConstraints(minHeight: 44),
          padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
          decoration: BoxDecoration(color: on ? look.fill : null, border: Border.all(color: on ? look.fill : look.edge)),
          child: Text(label,
              style: TextStyle(color: on ? look.onFill : look.bright, fontSize: 15, fontWeight: on ? FontWeight.w600 : FontWeight.w400)),
        ),
      );
}
