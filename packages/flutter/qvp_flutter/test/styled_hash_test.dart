// The keys the page view records its base ink under, on the VM and on the web:
//
// flutter test test/styled_hash_test.dart
// flutter test --platform chrome test/styled_hash_test.dart
import 'package:flutter_test/flutter_test.dart';
import 'package:qvp_flutter/qvp_flutter.dart';
import 'package:qvp_flutter/src/styled_draws.dart';

List<QvpStyledPath> paths(Iterable<int> ids) => [
  for (final i in ids) (path: i, color: 0xc62828ff),
];

void main() {
  test('the key of the styled paths is exact and the same everywhere', () {
    final many = [for (var i = 0; i < 600; i++) 3 * i + 7];
    // the same value in arithmetic that cannot lose a digit
    var exact = BigInt.one;
    for (final p in many) {
      exact = (exact * BigInt.from(31) + BigInt.from(p)) % BigInt.from(1 << 30);
    }
    expect(styledPathsHash(paths(many)), exact.toInt());
    expect(styledPathsHash(const []), 1);
  });

  test('one more styled path, or another one, gives another key', () {
    for (final n in [1, 11, 206, 207, 600]) {
      final ids = [for (var i = 0; i < n; i++) i];
      final key = styledPathsHash(paths(ids));
      expect(styledPathsHash(paths([...ids, 9000])), isNot(key), reason: '$n');
      expect(
        styledPathsHash(paths([...ids.take(n - 1), 9000])),
        isNot(key),
        reason: '$n',
      );
    }
  });
}
