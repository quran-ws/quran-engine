#!/usr/bin/env python3
"""Write conformance/abilities.json: what a reader can do, on which platform, and which test does it.

Inputs: the wrappers' sources, their tests and their samples. Nothing is written by hand: an
ability is a list of the calls that do it, and each platform's value is read off the files.

  ran       a test that runs the engine calls it; `test` names it
  compiled  the wrapper has it and no such test calls it. `pendingTest` names a test that would,
            once something runs it (an Android device, an iOS UI test); `jsTest` names a test
            that runs the wrapper against a stand-in for the native module
  absent    the wrapper has no such call

Usage: abilities.py [--check]. --check writes nothing and exits 1 when the file is out of date.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / 'conformance' / 'abilities.json'

# The calls that do each ability: one pattern for every platform, and the platform's own.
ABILITIES = {
    'draw page': (r'', {
        'web': r'new CanvasRenderer\(', 'react-native': r'<QvpPageView\b', 'flutter': r'\bQvpPageView\(|\bpaintPage\(',
        'android': r'\bQvpPageView\(|\blayoutDrawList\(', 'ios': r'\bQvpPageView\('}),
    'tap a word': (r'\bhitTest\w*\(', {
        'web': r'\.hit\(', 'react-native': r'\bonWordTap\b', 'flutter': r'\btapAt\(|\bonWordTap\b',
        'android': r'\bonWordTap\b', 'ios': r'\bonWordTap\b'}),
    'search': (r'\bsearch(Mushaf)?\(', {}),
    'copy': (r'\b(selectionText|text)\(', {'web': r'\.copy\('}),
    'colour a letter': (r'\b(styleLetters|styleAddLetters)\(', {'react-native': r'\bletters: \{'}),
    'hide': (r'\b(hide|hideSelector|mask|maskWord|maskWords|maskAll)\(', {'react-native': r'\bhide: true|\bmask=\{'}),
    'highlight': (r'\bhighlight(Words)?\(', {'react-native': r'\bhighlights=\{'}),
    'undress and dress': (r'\b(dress|undress)\(', {'react-native': r'\bdress=\{'}),
    'tajweed': (r'\b(loadTajweed|styleTajweed|tajweedClassAt)\(', {'react-native': r'\btajweed: '}),
    'reflow': (r'\b(Qvp)?ReflowSpec\b|\breflow(MaxZoom)?\(|\breflow: ', {'react-native': r'\breflow(Breaks|Zoom)?=\{'}),
    'crop and export': (r'\bcropSvg\(', {}),
    'passage': (r'\bloadPassage\(|\bQvpPassage(\.load)?\(', {'react-native': r'<QvpPassageView\b'}),
    'recite follow': (r'\b(reciteMap|revealStart)\(', {'react-native': r'\breveal=\{|\.reciteMap\('}),
    'ornaments': (r'\b(loadOrnaments|ornamentsLoad|QvpOrnaments(\.load)?)\(', {}),
}

# For each platform: the wrapper, the tests that run it, the tests that nothing runs yet or that
# run it against a stand-in, and the samples a test reaches by calling them.
PLATFORMS = {
    'web': {
        'wrapper': ['web/qvp.js', 'web/lite*.mjs'],
        'ran': ['web/*.test.mjs', 'web/smoke.mjs'],
        'samples': ['snippets/web/*.mjs'],
    },
    'react-native': {
        'wrapper': ['packages/react-native/qvp-react-native/src/*.ts*'],
        'jsTest': ['packages/react-native/example/__tests__/*.tsx'],
        'samples': ['snippets/react-native/*.tsx'],
    },
    'flutter': {
        'wrapper': ['packages/flutter/qvp_flutter/lib/**/*.dart'],
        'ran': ['packages/flutter/qvp_flutter/test/**/*_test.dart'],
        'samples': ['snippets/flutter/*.dart'],
    },
    'android': {
        'wrapper': ['packages/android/qvp/src/main/kotlin/**/*.kt'],
        'ran': ['packages/android/qvp/src/test/**/*.kt'],
        'pendingTest': ['packages/android/qvp/src/androidTest/**/*Test.kt'],
        'samples': ['snippets/android/*.kt'],
    },
    'ios': {
        'wrapper': ['packages/ios/QvpKit/Sources/QvpKit/*.swift'],
        'ran': ['packages/ios/QvpKit/Tests/**/*.swift', 'packages/ios/example/Tests/*.swift'],
        'pendingTest': ['packages/ios/example/UITests/*.swift'],
        'samples': ['snippets/ios/*.swift'],
    },
}

# A test's first line, its name in the group.
TEST = re.compile(r'''^\s*(?:(?:test|it|testWidgets)\(\s*(['"`])(?P<js>(?:\\.|(?!\1).)*)\1'''
                  r'''|(?:@\w+(?:\([^)]*\))?\s+)*func (?P<swift>test\w+)'''
                  r'''|(?:@Test\s+)?fun (?P<kotlin>`[^`]+`|\w+)\s*\()''', re.M)
FUNCTION = re.compile(r'^(?:export )?(?:async )?(?:function |fun |func |const |Future<[^\n]*?> |void )(\w+)', re.M)


def files(globs):
    return sorted({p for g in globs for p in ROOT.glob(g) if p.is_file() and p.name != 'bindings.dart'})


def code(path):
    """A file without its comment lines: a call named in a comment is no call."""
    return '\n'.join(l for l in path.read_text().split('\n') if not l.lstrip().startswith(('//', '*', '/*')))


def samples(globs):
    """Every top-level sample function by name, with its body."""
    out = {}
    for path in files(globs):
        text = code(path)
        found = list(FUNCTION.finditer(text))
        for i, m in enumerate(found):
            out[m[1]] = text[m.end():found[i + 1].start() if i + 1 < len(found) else len(text)]
    return out


def tests(globs, known):
    """(name, code) of every test, with the code of the samples it calls."""
    out = []
    for path in files(globs):
        text = code(path)
        where = path.relative_to(ROOT).as_posix()
        found = list(TEST.finditer(text))
        # a script with no test calls of its own is one test, named by its file
        blocks = [(f"{where}: {m['js'] or m['swift'] or m['kotlin'].strip('`')}",
                   text[m.start():found[i + 1].start() if i + 1 < len(found) else len(text)])
                  for i, m in enumerate(found)] or [(where, text)]
        for name, body in blocks:
            body += ''.join(b for n, b in known.items() if re.search(rf'\b{n}\b', body))
            out.append((name, body))
    return out


def build():
    platforms = {}
    for platform, spec in PLATFORMS.items():
        known = samples(spec['samples'])
        platforms[platform] = {
            'wrapper': '\n'.join(code(p) for p in files(spec['wrapper'])),
            **{kind: tests(spec.get(kind, []), known) for kind in ('ran', 'jsTest', 'pendingTest')},
        }
    abilities = {}
    for ability, (common, own) in ABILITIES.items():
        row = abilities[ability] = {}
        for platform, found in platforms.items():
            call = re.compile('|'.join(p for p in (common, own.get(platform)) if p))
            first = {kind: next((n for n, body in found[kind] if call.search(body)), None)
                     for kind in ('ran', 'jsTest', 'pendingTest')}
            # a component is declared, not written as a tag, in its own package
            declared = re.compile(call.pattern.replace('<', r'function ').replace(r'=\{', r'\?: ').replace(r'\(', r'\b'))
            if first['ran']:
                row[platform] = {'status': 'ran', 'test': first['ran']}
            elif any(first.values()) or call.search(found['wrapper']) or declared.search(found['wrapper']):
                row[platform] = {'status': 'compiled', **{k: v for k, v in first.items() if v}}
            else:
                row[platform] = {'status': 'absent'}
    return {'generatedBy': 'scripts/abilities.py', 'platforms': list(PLATFORMS), 'abilities': abilities}


def main():
    text = json.dumps(build(), indent=2, ensure_ascii=False) + '\n'
    if '--check' in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text() != text:
            sys.exit('conformance/abilities.json is out of date: run scripts/abilities.py')
        print('ok   abilities')
    else:
        OUT.write_text(text)
        print(f'wrote {OUT.relative_to(ROOT)}')


if __name__ == '__main__':
    main()
