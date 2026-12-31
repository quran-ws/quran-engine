#!/usr/bin/env python3
"""Build the site of engine.quran.ws.

  python3 web/demo/build.py
      dist/demo/: the page, its scripts, the engine, the code samples and the data of both
      mushafs, laid out as on the CDN: qvp/<version>/<mushaf>/ and tajweed/<version>/<mushaf>/.
      Serve it: (cd dist/demo && python3 -m http.server 8771)

Inputs: web/qvp.js, web/qvp_ffi.wasm (cargo build for wasm32, then copy), and for each mushaf:

                 1441                                   1405
  page files     QVP_PAGES_DIR      (dist/pages)        QVP_PAGES_DIR_1405   (dist/hafs-kfgqpc-1405/pages)
  letter layers  QVP_LETTERS_DIR    (dist/letters)      QVP_LETTERS_DIR_1405 (dist/hafs-kfgqpc-1405/letters)

A pages directory holds NNN.qvp and atlas.qva. The ornaments are a release of their own
(QVP_ORNAMENTS_SPLIT_DIR, below). The tajweed schemes come from
dist/tajweed/ (scripts/sync-tajweed.sh; a folder for each mushaf from release 0.6.0), or from
QVP_TAJWEED_DIR. A mushaf with no pages is left out, and the page says so.

The files are links to the built ones; QVP_DEMO_COPY=1 copies them, for an image or a folder that
is served on its own. QVP_DEMO_OUT names another output directory.
"""
import hashlib, json, os, re, shutil, subprocess, sys

root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
web = os.path.join(root, 'web'); demo = os.path.join(web, 'demo'); dist = os.path.join(root, 'dist')
sys.path[:0] = [os.path.join(root, 'scripts'), demo]
from snippets import snippet

env = lambda name, default: os.path.abspath(os.environ.get(name) or default)
out = env('QVP_DEMO_OUT', os.path.join(dist, 'demo'))
tajweed_dir = env('QVP_TAJWEED_DIR', os.path.join(dist, 'tajweed'))
copy = bool(os.environ.get('QVP_DEMO_COPY'))
# the published site reads the page data and the tajweed schemes from here, and holds no copy
CDN = os.environ.get('QVP_DATA_ROOT', '')
DATA_VERSION, TAJWEED_VERSION = 'v1.1.0', 'v0.6.0'
SOURCES = {
    'hafs-kfgqpc-1441': (env('QVP_PAGES_DIR', os.path.join(dist, 'pages')), env('QVP_LETTERS_DIR', os.path.join(dist, 'letters'))),
    'hafs-kfgqpc-1405': (env('QVP_PAGES_DIR_1405', os.path.join(dist, 'hafs-kfgqpc-1405', 'pages')),
                         env('QVP_LETTERS_DIR_1405', os.path.join(dist, 'hafs-kfgqpc-1405', 'letters'))),
}
# the code beside the scenes: the regions of the tested files, by platform
SNIPPETS = {'web': ('page.mjs#readme', 'page.mjs#page', 'snippets.mjs#load', 'snippets.mjs#draw', 'snippets.mjs#dress', 'snippets.mjs#style',
                    'snippets.mjs#hit', 'snippets.mjs#hide', 'snippets.mjs#alone', 'snippets.mjs#letters', 'snippets.mjs#tajweed', 'snippets.mjs#reflow', 'snippets.mjs#search', 'snippets.mjs#copy', 'snippets.mjs#undress', 'snippets.mjs#hide-selector', 'snippets.mjs#colours', 'snippets.mjs#highlight', 'snippets.mjs#search-mushaf'),
            'react-native': ('Page.tsx#readme', 'Page.tsx#page', 'Page.tsx#tajweed', 'Page.tsx#alone', 'Page.tsx#search', 'Page.tsx#copy', 'Page.tsx#undress', 'Page.tsx#hide-selector', 'Page.tsx#colours', 'Page.tsx#highlight'), 'flutter': ('page.dart#readme', 'page.dart#page', 'page.dart#tajweed', 'page.dart#alone', 'page.dart#search', 'page.dart#copy', 'page.dart#undress', 'page.dart#hide-selector', 'page.dart#colours', 'page.dart#highlight'),
            'android': ('PageActivity.kt#readme', 'PageActivity.kt#page', 'PageActivity.kt#tajweed', 'PageActivity.kt#alone', 'PageActivity.kt#search', 'PageActivity.kt#copy', 'PageActivity.kt#undress', 'PageActivity.kt#hide-selector', 'PageActivity.kt#colours', 'PageActivity.kt#highlight'), 'ios': ('PageViewController.swift#readme', 'PageViewController.swift#page', 'PageViewController.swift#tajweed', 'PageViewController.swift#alone', 'PageViewController.swift#search', 'PageViewController.swift#copy', 'PageViewController.swift#undress', 'PageViewController.swift#hide-selector', 'PageViewController.swift#colours', 'PageViewController.swift#highlight')}


def put(source, directory, name=None):
    os.makedirs(directory, exist_ok=True)
    at = os.path.join(directory, name or os.path.basename(source))
    if os.path.lexists(at):
        os.remove(at)
    (shutil.copy if copy else os.symlink)(source, at)


def files(directory, *suffixes):
    if not os.path.isdir(directory):
        return []
    return [os.path.join(directory, n) for n in sorted(os.listdir(directory)) if n.endswith(suffixes)]


shutil.rmtree(out, ignore_errors=True)
os.makedirs(out)
manifest = {'mushafs': {}}
for mushaf, (pages, letters) in SOURCES.items():
    data = os.path.join(out, 'qvp', DATA_VERSION, mushaf)
    held = [int(os.path.basename(f)[:3]) for f in files(pages, '.qvp')]
    if not held:
        print(f'skipped  {mushaf}: no page files in {pages}')
        continue
    for f in files(pages, '.qvp', '.qva') + files(letters, '.qvl'):
        put(f, data)
    # before release 0.6.0 the schemes of 1441 are at the top of the folder
    schemes = os.path.join(tajweed_dir, mushaf)
    if not os.path.isdir(schemes) and mushaf.endswith('1441'):
        schemes = tajweed_dir
    for f in files(schemes, '.qtd'):
        put(f, os.path.join(out, 'tajweed', TAJWEED_VERSION, mushaf))
    # what a search of the whole mushaf reads
    size = sum(os.path.getsize(f) for f in files(pages, '.qvp'))
    manifest['mushafs'][mushaf] = {'pages': 604 if len(held) == 604 else held, 'bytes': size}

# The ornament release, a file a kind for each mushaf: the folder dist/ornaments that
# scripts/build-release.sh writes. The published site reads it from the CDN.
split = os.environ.get('QVP_ORNAMENTS_SPLIT_DIR')
if split:
    for folder, _, names in os.walk(split):
        for name in names:
            put(os.path.abspath(os.path.join(folder, name)), os.path.join(out, 'qvp', 'v1.1.0', 'ornaments', os.path.relpath(folder, split)))
else:
    print('skipped  the ornament files (QVP_ORNAMENTS_SPLIT_DIR)')

# the pages whose lines hold the same words in both prints (twin.mjs reads the page files)
if len(manifest['mushafs']) == 2:
    try:
        found = subprocess.run(['node', os.path.join(demo, 'twin.mjs'), *(SOURCES[m][0] for m in SOURCES)], check=True, capture_output=True, text=True)
        manifest['twin'] = json.loads(found.stdout)
    except (OSError, subprocess.CalledProcessError) as error:
        print(f'skipped  the two prints: {error}')

# the walkthrough's still pictures, for a reader with no scripts
shown = next((m for m in SOURCES if m in manifest['mushafs']), None)
if shown:
    pages, letters = SOURCES[shown]
    schemes = os.path.join(out, 'tajweed', TAJWEED_VERSION, shown, 'dar-al-maarifa.qtd')
    try:
        subprocess.run(['node', os.path.join(demo, 'stills.cjs'), os.path.join(pages, '041.qvp'), os.path.join(letters, '041.qvl'),
                        os.path.join(out, 'stills'), *([schemes] if os.path.exists(schemes) else [])], check=True, capture_output=True, text=True)
    except (OSError, subprocess.CalledProcessError) as error:
        print(f'skipped  the still pictures: {getattr(error, "stderr", None) or error}')

# the text of pages 1 and 2 where their decorated frame will put it (openings.cjs): the first
# view shows it while the frame's file is still coming
if split:
    for m in SOURCES:
        if m in manifest['mushafs']:
            try:
                subprocess.run(['node', os.path.join(demo, 'openings.cjs'), SOURCES[m][0], split, m, os.path.join(out, 'openings')], check=True, capture_output=True, text=True)
            except (OSError, subprocess.CalledProcessError) as error:
                print(f'skipped  the text of the first pages: {getattr(error, "stderr", None) or error}')

code = {}
for platform, refs in SNIPPETS.items():
    for ref in refs:
        fenced = snippet(f'{platform}/{ref}')
        code.setdefault({'react-native': 'rn'}.get(platform, platform), {})[ref.split('#')[1]] = fenced.split('\n', 1)[1].rsplit('\n```', 1)[0]

# The comparison's other ways, when the build has them: page SVGs (QVP_SVG_DIR), QPC page fonts
# (QVP_FONT_QPC, p3.woff2 onwards) and the Hafs font (QVP_FONT_QURAN). Pages 3 to 52 are measured.
measure = os.path.join(out, 'measure')
MEASURED_PAGES = range(3, 53)
have = {'svg': 0, 'qpc': 0, 'hafs': False}
if os.environ.get('QVP_SVG_DIR'):
    for n in MEASURED_PAGES:
        source = os.path.join(os.environ['QVP_SVG_DIR'], f'{n:03d}.svg')
        if not os.path.exists(source):
            break
        put(os.path.abspath(source), measure, f'{n:03d}.svg')
        have['svg'] += 1
if os.environ.get('QVP_FONT_QPC'):
    try:
        from fontTools.ttLib import TTFont
        for n in MEASURED_PAGES:
            source = os.path.join(os.environ['QVP_FONT_QPC'], f'p{n}.woff2')
            if not os.path.exists(source):
                break
            # a page font holds one glyph for each word of its page, in these code points
            codes = sorted(c for c in TTFont(source).getBestCmap() if 0xE000 <= c <= 0xF8FF or c >= 0xFB50)
            put(os.path.abspath(source), measure, f'qpc-{n:03d}.woff2')
            with open(os.path.join(measure, f'qpc-{n:03d}.json'), 'w') as f:
                json.dump(codes, f)
            have['qpc'] += 1
    except ImportError:
        print('skipped  QVP_FONT_QPC: fontTools is not installed (pip install fonttools brotli)')
if os.environ.get('QVP_FONT_QURAN'):
    put(os.path.abspath(os.environ['QVP_FONT_QURAN']), measure, 'hafs.woff2')
    have['hafs'] = True
manifest['measure'] = have

# The abilities of each platform, as the tests found them (conformance/abilities.json). The table
# is shown only when every pair of ability and platform is there and each one either ran or is
# absent: a pair that was only compiled is not proved, so the whole table waits.
PLATFORM_IDS = {'web': 'web', 'react-native': 'rn', 'rn': 'rn', 'flutter': 'flutter', 'android': 'android', 'ios': 'ios'}
abilities = []
results = os.environ.get('QVP_ABILITIES') or os.path.join(root, 'conformance', 'abilities.json')
if os.path.exists(results):
    with open(results, encoding='utf-8') as f:
        rows = json.load(f)['abilities']
    table = {a: {PLATFORM_IDS[p]: [v['status'], v.get('test') or ''] for p, v in by.items()} for a, by in rows.items()}
    waiting = [f'{a}/{p}' for a, row in table.items() for p in set(PLATFORM_IDS.values()) if row.get(p, [None])[0] not in ('ran', 'absent')]
    if waiting:
        print(f'skipped  the ability table: {len(waiting)} pairs have no result that ran, {sorted(waiting)[0]} first')
    else:
        abilities = list(table.items())
with open(os.path.join(out, 'abilities.js'), 'w', encoding='utf-8') as f:
    f.write('window.ABILITIES = ' + json.dumps(abilities, ensure_ascii=False) + ';\n')

# The key of Quran Lab that turns on reciting by voice: a web key, public by design and bound to
# the origins listed for it. It comes from a file outside the repository (config.example.js) and
# goes into the build only; without one the site says that the voice is off.
# The one switch of reciting by voice. Without QVP_VOICE=approved the page holds no part of it:
# js/voice.js and the key stay out, whatever key files or variables are there.
VOICE = os.environ.get('QVP_VOICE') == 'approved'
local = os.path.abspath(os.environ.get('QVP_DEMO_CONFIG') or os.path.join(demo, 'config.local.js'))
if VOICE and os.path.exists(local):
    shutil.copy(local, os.path.join(out, 'config.js'))
else:
    open(os.path.join(out, 'config.js'), 'w').close()

own = [os.path.join(demo, 'index.html')] + files(os.path.join(demo, 'css'), '.css') + files(os.path.join(demo, 'js'), '.js') + [os.path.join(web, 'qvp.js')]
# The scripts carry a digest of this build in their address, so a browser that kept an older
# script asks for the new one.
build = hashlib.sha256((''.join(open(f, encoding='utf-8').read() for f in own) + json.dumps(code)).encode()).hexdigest()[:10]
shutil.copytree(os.path.join(demo, 'css'), os.path.join(out, 'css'))
# the first page of a phone as a picture, shown until the engine draws it (index.html)
shutil.copytree(os.path.join(demo, 'first'), os.path.join(out, 'first'))
# The one ornament file the release does not hold yet (OWN_LABELS in js/mushaf.js). The published
# site reads it from the CDN; a local build takes a copy from outside the repository.
own_labels = env('QVP_LABELS_1405', os.path.join(dist, 'labels-hafs-kfgqpc-1405.qvo'))
if not CDN and os.path.exists(own_labels):
    put(own_labels, os.path.join(out, 'engine', 'site', 'v1'), 'labels-hafs-kfgqpc-1405.qvo')
elif not CDN:
    print(f'skipped  the head names and page numbers of 1405: no {own_labels}')
# The page's own scripts go out as one file: thirty requests in a row cost a slow line seconds.
# A phone's first ornament file (scripts/first-ornaments.py writes it from quran-assets). It
# goes out with the page, from the page's own server.
first_file = env('QVP_FIRST_ORNAMENTS', os.path.join(dist, 'first-1441.qvo'))
has_first = os.path.exists(first_file)
if has_first:
    put(first_file, os.path.join(out, 'engine', 'site', 'v1'), 'first-1441.qvo')
else:
    print(f'skipped  the first ornament file of a phone: no {first_file}')
page = open(os.path.join(demo, 'index.html'), encoding='utf-8').read()
if has_first:
    assert "window.QVP_FIRST='';" in page
    page = page.replace("window.QVP_FIRST='';", "window.QVP_FIRST='engine/site/v1/first-1441.qvo';")
if CDN:
    page = page.replace("window.QVP_CDN='';", f"window.QVP_CDN='{CDN}';")
    page = page.replace('<link rel="preconnect" href="https://fonts.googleapis.com">', f'<link rel="preconnect" href="{CDN.rstrip("/")}" crossorigin>\n<link rel="preconnect" href="https://fonts.googleapis.com">')
tags = re.findall(r'<script defer fetchpriority="low" src="(js/[\w.-]+\.js)\?v=BUILD"></script>\n', page)
with open(os.path.join(out, 'app.js'), 'w', encoding='utf-8') as f:
    parts = [open(os.path.join(demo, t), encoding='utf-8').read() if VOICE or t != 'js/voice.js' else 'window.VOICE={panel(){},stop(){}};' for t in tags]
    f.write(';\n'.join(parts))
for t in tags[1:]:
    page = page.replace(f'<script defer fetchpriority="low" src="{t}?v=BUILD"></script>\n', '')
page = page.replace(f'{tags[0]}?v=BUILD', 'app.js?v=BUILD')
# Where a phone shows its first page as a picture, the scripts are asked for once it is in: on a
# slow line they would share the line with it.
late = re.findall(r'<script defer fetchpriority="low" src="([^"]+)"></script>\n', page)
page = re.sub(r'<script defer fetchpriority="low" src="[^"]+"></script>\n', '', page)
page = page.replace('</body>', '<script>(function(){var list=' + json.dumps(late, separators=(',', ':')) + ",go=function(){go=function(){};list.forEach(function(u){var s=document.createElement('script');s.src=u;s.async=false;document.body.appendChild(s)})};var i=document.querySelector('.leaf>img.first');if(i&&!i.complete){i.addEventListener('load',function(){go()});i.addEventListener('error',function(){go()});setTimeout(function(){go()},4000)}else go()})();</script>\n</body>")
with open(os.path.join(out, 'index.html'), 'w', encoding='utf-8') as f:
    f.write(page.replace('?v=BUILD', f'?v={build}'))
with open(os.path.join(out, 'snippets.js'), 'w', encoding='utf-8') as f:
    f.write('window.SNIPPETS = ' + json.dumps(code, ensure_ascii=False) + ';\n')
with open(os.path.join(out, 'site.json'), 'w') as f:
    json.dump(manifest, f)
shutil.copy(os.path.join(web, 'qvp.js'), out)
shutil.copy(os.path.join(web, 'qvp_ffi.wasm'), out)
shutil.copy(os.path.join(root, '.github', 'share-1.png'), out)
try:
    import docs
    docs.write(root, out)
except ImportError:
    print('skipped  the documentation pages: markdown-it-py is not installed (pip install markdown-it-py==3.0.0)')
if CDN:
    for folder in ('qvp', 'tajweed'):
        shutil.rmtree(os.path.join(out, folder), ignore_errors=True)
# brotli copies of what the first screen reads, for a server that hands them out as they are
try:
    import brotli
    drawings = os.path.join(out, 'openings')
    drawings = ['openings/' + n for n in sorted(os.listdir(drawings))] if os.path.isdir(drawings) else []
    for name in ['app.js', 'qvp.js', 'qvp_ffi.wasm', 'engine/site/v1/first-1441.qvo', *drawings]:
        at = os.path.join(out, name)
        if os.path.exists(at):
            with open(at, 'rb') as f, open(at + '.br', 'wb') as g:
                g.write(brotli.compress(f.read(), quality=11))
except ImportError:
    print('skipped  the brotli copies (pip install brotli)')
shutil.copy(os.path.join(demo, 'favicon.svg'), out)
shutil.copy(os.path.join(demo, '404.html'), out)
print(f'{out} written: ' + ', '.join(f'{m} {v["pages"] if v["pages"] == 604 else len(v["pages"])} pages' for m, v in manifest['mushafs'].items()))
