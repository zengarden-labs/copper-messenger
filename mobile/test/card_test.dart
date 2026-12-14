import 'package:copper/card.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('a card is read from its last line, after the words other apps show', () {
    const text = '🗞 Rust 2.0 is out\nThe summary.\nhttps://example.org/post\n'
        '⟦copper⟧{"t":"post","title":"Rust 2.0 is out","url":"https://example.org/post",'
        '"source":{"kind":"hn","name":"Hacker News"},"summary":"The summary.",'
        '"links":[{"title":"Discussion","url":"https://news.ycombinator.com/item?id=1"}],"date":1765000000}';
    final c = cardOf(text)!;
    expect(c.title, 'Rust 2.0 is out');
    expect(c.source, 'Hacker News');
    expect(c.label, 'news');
    expect(c.links.single.title, 'Discussion');
    expect(cardLine(text), '🗞 Rust 2.0 is out');
  });

  test('cards from before the rename are read too; other texts are not cards', () {
    expect(cardOf('📚 A story\n⟦joma⟧{"t":"story","title":"A story","story":"s1"}')!.label, 'story');
    expect(cardOf('just a message'), isNull);
    expect(cardOf('⟦copper⟧ not json'), isNull);
  });
}
