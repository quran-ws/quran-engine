import 'dart:ui';

import 'package:flutter_test/flutter_test.dart';
import 'package:qvp_flutter/src/surround_fade.dart';
import 'package:qvp_flutter/src/types.dart';

void main() {
  const page = 'p42';
  SurroundFrame? step(
    SurroundFade fade,
    double ms,
    bool shown,
    bool reflowed,
    double unit, {
    bool still = false,
    String of = page,
  }) => fade.frame(
    page: of,
    size: const Size(100, 200),
    shown: shown,
    reflowed: reflowed,
    unit: unit,
    nowMs: ms,
    still: still,
  );

  test('the surround fades out as the text grows', () {
    final fade = SurroundFade();
    expect(step(fade, 0, true, false, 1), isNull, reason: 'a first frame');
    final start = step(fade, 10, false, true, 2)!;
    expect(start.began, isTrue);
    expect(start.comes, isFalse);
    expect(start.alpha, closeTo(1, 1e-6));
    expect(start.grown, closeTo(0.5, 1e-6), reason: 'the old size');
    expect(start.ink, closeTo(QvpDefaults.surroundFadeInk, 1e-6));
    expect(start.surroundScale, closeTo(1, 1e-6));
    final half = step(fade, 120, false, true, 2)!;
    expect(half.alpha, inExclusiveRange(0, 1));
    expect(half.grown, inExclusiveRange(0.5, 1));
    expect(
      step(fade, 10.0 + QvpDefaults.surroundFadeMs, false, true, 2),
      isNull,
      reason: 'it ends',
    );
  });

  test('a turn back starts from where the fade is', () {
    final fade = SurroundFade();
    step(fade, 0, true, false, 1);
    step(fade, 10, false, true, 2);
    final before = step(fade, 60, false, true, 2)!;
    final turned = step(fade, 60, true, false, 1)!;
    expect(turned.began && turned.comes, isTrue);
    expect(turned.alpha, closeTo(before.alpha, 1e-6));
    expect(turned.grown, closeTo(before.grown * 2, 1e-5));
  });

  test('nothing fades for reduced motion, a new page or a kept surround', () {
    final fade = SurroundFade();
    step(fade, 0, true, false, 1);
    expect(step(fade, 1, false, true, 2, still: true), isNull);
    step(fade, 2, true, false, 1);
    expect(step(fade, 3, false, true, 2, of: 'p43'), isNull);
    step(fade, 4, true, false, 1);
    expect(step(fade, 5, true, true, 2), isNull, reason: 'kept');
  });
}
