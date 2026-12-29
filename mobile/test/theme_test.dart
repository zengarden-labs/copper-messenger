import 'dart:io';

import 'package:copper/theme/palette.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('the roles are the desktop\'s, for every theme', () {
    final file = File('../crates/copper-theme/roles.txt');
    final lines = file.readAsLinesSync().where((l) => l.isNotEmpty);
    for (final line in lines) {
      final [name, ...want] = line.split(' ');
      final got = Roles.of(Palette.named(name)!).all.map((c) => (c & 0xffffff).toRadixString(16).padLeft(6, '0')).toList();
      expect(got, want, reason: name);
    }
    expect(lines.length, 25);
  });

  test('a palette the desktop sends is taken whole or not at all', () {
    final keys = [
      'background', 'dark_background', 'darker_background', 'lighter_background', 'foreground', 'bright_foreground', //
      'dark_foreground', 'accent', 'red', 'green', 'blue', 'yellow', 'orange', 'magenta',
    ];
    final whole = {for (final k in keys) k: '#102030'};
    expect(Palette.sent('mine', true, whole)!.accent, 0xff102030);
    expect(Palette.sent('mine', true, {...whole}..remove('red')), isNull);
    expect(Palette.sent('mine', true, {...whole, 'red': 'red'}), isNull);
  });
}
