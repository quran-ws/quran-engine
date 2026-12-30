#!/usr/bin/env python3
"""Put the code samples of snippets/ into the documents, so that every published sample is a
file that CI compiles or runs.

A snippet is the lines of a file under snippets/ between `// snippet:<name>` and `// end`. A
document shows it with these three lines, and the script writes the fenced block between them:

    <!-- snippet: web/snippets.mjs#draw -->
    <!-- /snippet -->

    scripts/snippets.py            rewrite every document
    scripts/snippets.py --check    exit 1 if a document differs, or names a snippet that is not there
"""
import re
import subprocess
import sys
import textwrap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LANG = {'.mjs': 'js', '.js': 'js', '.ts': 'ts', '.tsx': 'tsx', '.c': 'c', '.dart': 'dart', '.kt': 'kotlin', '.swift': 'swift'}
MARK = re.compile(r'^(?P<open><!-- snippet: (?P<ref>[^ ]+) -->\n)(?P<body>.*?)^(?P<close><!-- /snippet -->)', re.M | re.S)


def snippet(ref):
    name, _, part = ref.partition('#')
    path = ROOT / 'snippets' / name
    if not path.is_file():
        raise SystemExit(f'error: snippets/{name} is missing')
    found = re.findall(rf'^[ \t]*// snippet:{re.escape(part)}\n(.*?)^[ \t]*// end$', path.read_text(), re.M | re.S)
    if len(found) != 1:
        raise SystemExit(f'error: snippets/{name} has {len(found)} regions named {part!r}')
    return f'```{LANG[path.suffix]}\n{textwrap.dedent(found[0]).rstrip()}\n```\n'


def main():
    check = '--check' in sys.argv[1:]
    files = subprocess.run(['git', 'ls-files', '-co', '--exclude-standard', '*.md', '*.txt'], cwd=ROOT,
                           check=True, capture_output=True, text=True).stdout.split('\n')
    stale, used = [], 0
    for name in filter(None, files):
        path = ROOT / name
        text = path.read_text()

        def fill(m):
            nonlocal used
            used += 1
            return m['open'] + snippet(m['ref']) + m['close']

        new = MARK.sub(fill, text)
        if new != text:
            stale.append(name)
            if not check:
                path.write_text(new)
    if check and stale:
        raise SystemExit(f'error: samples differ from snippets/, run scripts/snippets.py: {", ".join(stale)}')
    print(f'ok   snippets: {used} samples in the documents' + ('' if check else f', {len(stale)} rewritten'))


if __name__ == '__main__':
    main()
