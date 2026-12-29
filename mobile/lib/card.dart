// @copper's cards in a chat (the desktop's crates/copper/src/feed): a message whose last
// line is `⟦copper⟧{json}` after the words other apps show. Here they show as cards: the
// source, the picture, the title (a tap opens it), the summary, why @copper picked it, a
// story's latest steps and its links.
import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:url_launcher/url_launcher.dart';

import 'theme/look.dart' show titleFont;
import 'theme/palette.dart';

const _mark = '⟦copper⟧';
const _legacyMark = '⟦joma⟧';

class CardLink {
  CardLink(this.title, this.url);
  final String title, url;
}

class CardEntry {
  CardEntry(this.date, this.title, this.mark, {this.text = '', this.links = const [], this.chapter = 0, this.found = 0});
  final int date, found;
  final String title, mark, text;
  final List<CardLink> links;

  /// Its chapter in a book, from 1.
  final int chapter;
}

List<CardLink> _links(Object? v) => [
      for (final l in (v as List?) ?? const [])
        if (l is Map) CardLink(l['title'] as String? ?? '', l['url'] as String? ?? ''),
    ];

class CardData {
  CardData(Map<String, dynamic> j)
      : kind = j['t'] as String? ?? 'post',
        title = j['title'] as String? ?? '',
        url = j['url'] as String? ?? '',
        source = (j['source'] as Map?)?['name'] as String? ?? '',
        sourceKind = (j['source'] as Map?)?['kind'] as String? ?? '',
        image = j['image'] as String? ?? '',
        summary = j['summary'] as String? ?? '',
        why = j['why'] as String? ?? '',
        meta = j['meta'] as String? ?? '',
        channel = j['channel'] as String? ?? '',
        story = j['story'] as String? ?? '',
        date = (j['date'] as num?)?.toInt() ?? 0,
        form = j['form'] as String? ?? '',
        partOf = j['part_of'] as String? ?? '',
        partName = j['part_name'] as String? ?? '',
        book = j['book'] == true,
        archived = j['archived'] == true,
        origin = j['origin'] as String? ?? '',
        chapters = [for (final c in (j['chapters'] as List?) ?? const []) '$c'],
        links = _links(j['links']),
        entries = [
          for (final e in (j['entries'] as List?) ?? const [])
            if (e is Map)
              CardEntry((e['date'] as num?)?.toInt() ?? 0, e['title'] as String? ?? '', e['mark'] as String? ?? '',
                  text: e['text'] as String? ?? '',
                  links: _links(e['links']),
                  chapter: (e['ch'] as num?)?.toInt() ?? 0,
                  found: (e['found'] as num?)?.toInt() ?? 0),
        ],
        plus = [for (final p in (j['plus'] as List?) ?? const []) '$p'],
        minus = [for (final p in (j['minus'] as List?) ?? const []) '$p'];

  final String kind, title, url, source, sourceKind, image, summary, why, meta, channel, story;

  /// `pill` or `ground` besides news; the story or book it also went into.
  final String form, partOf, partName, origin;
  final bool book, archived;
  final List<String> chapters;
  final int date;
  final List<CardLink> links;
  final List<CardEntry> entries;
  final List<String> plus, minus;

  /// A book's pages in reading order: by chapter, then as they happened.
  List<CardEntry> get pages => [
        for (var c = 0; c <= chapters.length; c++)
          for (final e in entries)
            if (e.chapter == c) e,
      ];

  /// What the card is, in a word for its tag.
  String get label => switch (kind) {
        'story' when book => 'book',
        'story' => story.isNotEmpty ? 'story' : 'news',
        'post' when form == 'pill' => 'pill',
        'post' when form == 'ground' => 'new ground',
        'draft' => 'draft',
        'recipe' => 'recipe',
        'change' => 'recipe changed',
        _ => 'news',
      };
}

final _cache = <String, CardData?>{};

/// The card in a message's text, if it carries one.
CardData? cardOf(String text) {
  if (!text.contains(_mark) && !text.contains(_legacyMark)) return null;
  return _cache.putIfAbsent(text, () {
    for (final line in text.split('\n').reversed) {
      final json = line.startsWith(_mark)
          ? line.substring(_mark.length)
          : line.startsWith(_legacyMark)
              ? line.substring(_legacyMark.length)
              : null;
      if (json == null) continue;
      try {
        return CardData(jsonDecode(json) as Map<String, dynamic>);
      } catch (_) {
        return null;
      }
    }
    return null;
  });
}

/// A card in one line (the chat list, notifications): its words' first line, "🗞 title".
String cardLine(String text) => text.split('\n').first;

Future<void> openLink(String url) async {
  final u = Uri.tryParse(url);
  if (u == null || !u.hasScheme) return;
  await launchUrl(u, mode: LaunchMode.externalApplication);
}

/// A day in words, with the year when it is not this one (before 1970 is negative).
String cardDay(int secs) {
  if (secs == 0) return '';
  final d = DateTime.fromMillisecondsSinceEpoch(secs * 1000);
  const months = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
  return '${d.day} ${months[d.month - 1]}${d.year == DateTime.now().year ? '' : ' ${d.year}'}';
}

class CardView extends StatefulWidget {
  const CardView({super.key, required this.card, required this.look});
  final CardData card;
  final Look look;

  @override
  State<CardView> createState() => _CardViewState();
}

class _CardViewState extends State<CardView> {
  bool more = false;

  @override
  Widget build(BuildContext context) {
    final c = widget.card, l = widget.look;
    final tag = [c.label, if (c.source.isNotEmpty) c.source else if (c.sourceKind.isNotEmpty) c.sourceKind, if (c.form.isEmpty) cardDay(c.date)]
        .where((s) => s.isNotEmpty)
        .join(' · ');
    final title = c.title.isNotEmpty ? c.title : c.channel;
    return Column(crossAxisAlignment: CrossAxisAlignment.start, mainAxisSize: MainAxisSize.min, children: [
      Text('${c.book ? '▤ ' : c.story.isNotEmpty ? '◇ ' : c.form == 'pill' ? '◆ ' : ''}${tag[0].toUpperCase()}${tag.substring(1)}', style: TextStyle(color: c.story.isNotEmpty || c.form == 'pill' ? l.good : l.information, fontSize: 13)),
      if (c.image.isNotEmpty) ...[
        const SizedBox(height: 6),
        ClipRect(
          child: AspectRatio(
            aspectRatio: 16 / 9,
            child: Image.network(c.image,
                fit: BoxFit.cover, errorBuilder: (_, _, _) => ColoredBox(color: l.raised)),
          ),
        ),
      ],
      const SizedBox(height: 6),
      GestureDetector(
        onTap: c.url.isEmpty ? null : () => openLink(c.url),
        child: Text(title,
            style: TextStyle(fontFamily: titleFont, color: l.bright, fontSize: 18, fontWeight: FontWeight.w700, height: 1.25)),
      ),
      if (c.summary.isNotEmpty) ...[
        const SizedBox(height: 4),
        GestureDetector(
          onTap: () => setState(() => more = !more),
          child: Text(c.summary,
              maxLines: more ? null : 4,
              overflow: more ? null : TextOverflow.ellipsis,
              style: TextStyle(color: l.foreground, fontSize: 16, height: 1.45)),
        ),
      ],
      for (final p in c.plus) Text('+ $p', style: TextStyle(color: l.foreground, fontSize: 14)),
      for (final p in c.minus) Text('− $p', style: TextStyle(color: l.quiet, fontSize: 14)),
      if (c.entries.isNotEmpty) ...[
        const SizedBox(height: 6),
        for (final e in c.entries.reversed.take(more ? c.entries.length : 3))
          Padding(
            padding: const EdgeInsets.only(bottom: 2),
            child: Text(
                '${switch (e.mark) { 'new' => '★', 'late' => '◷', 'fix' => '✎', _ => '·' }} ${cardDay(e.date)}  ${e.title}',
                style: TextStyle(color: e.mark == 'new' ? l.accent : l.foreground, fontSize: 13)),
          ),
      ],
      if (c.partName.isNotEmpty) ...[
        const SizedBox(height: 4),
        Text('★ New in ${c.partName}', style: TextStyle(color: l.good, fontSize: 14)),
      ],
      if (c.why.isNotEmpty) ...[
        const SizedBox(height: 4),
        Text(c.why, style: TextStyle(color: l.quiet, fontSize: 13, fontStyle: FontStyle.italic)),
      ],
      if (c.meta.isNotEmpty) ...[
        const SizedBox(height: 2),
        Text(c.meta, style: TextStyle(color: l.quiet, fontSize: 12)),
      ],
      if (c.links.isNotEmpty) ...[
        const SizedBox(height: 4),
        for (final k in c.links.take(more ? c.links.length : 3))
          InkWell(
            onTap: () => openLink(k.url),
            child: Padding(
              padding: const EdgeInsets.symmetric(vertical: 2),
              child: Text('↗ ${k.title.isNotEmpty ? k.title : k.url}',
                  maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: l.accent, fontSize: 13)),
            ),
          ),
      ],
    ]);
  }
}
