import 'package:copper/model.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('a forwarded text says who it came from in its first line', () {
    final f = forwardOf('↪ Forwarded from carol\nsee you at 8\nbring bread')!;
    expect(f.from, 'carol');
    expect(f.body, 'see you at 8\nbring bread');
    expect(forwardOf('↪ Forwarded\nhello')!.from, '');
  });

  test('other texts are not forwarded', () {
    expect(forwardOf('hello'), isNull);
    expect(forwardOf('↪ Forwarded from carol'), isNull);
  });
}
