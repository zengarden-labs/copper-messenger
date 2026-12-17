import 'package:copper/calls.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('a caller is the same person however libjami writes the id', () {
    const id = '460339646241750ee9c388f7b8747f6043d9d243';
    expect(jamiId(id), id);
    expect(jamiId('ring:$id'), id);
    expect(jamiId('jami:$id@5a9bcb3e732d1e3b'), id);
    expect(jamiId('ring:${id.toUpperCase()}'), id);
    expect(jamiId('ring:a33c75e0fe6152ceaa6bfbfbad3cafb39748b5f2') == id, isFalse);
  });
}
