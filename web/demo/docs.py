#!/usr/bin/env python3
"""Write the showcase's documentation pages and its files for search engines and AI agents.

Input: the Markdown files in PAGES, web/demo/llms.txt (a template) and the version in Cargo.toml.
Output, in the directory that build.py passes to write():
  docs/<name>.md     each document, with its repository links made absolute
  docs/<name>/       the same document as HTML, and docs/ as their list
  llms.txt           what the engine is, the installs and the list of documents
  llms-full.txt      every document in one file
  robots.txt, sitemap.xml
The HTML needs markdown-it-py (pip install markdown-it-py==3.0.0).
"""
import html, os, posixpath, re

from markdown_it import MarkdownIt

SITE = 'https://engine.quran.ws'
REPO = 'https://github.com/quran-ws/quran-engine'
RAW = 'https://raw.githubusercontent.com/quran-ws/quran-engine/main'

# name on the site, file in the repository, title, what the page answers
PAGES = (
    ('start', 'README.md', 'Start here', 'What the engine does, and a first page on each platform'),
    ('quickstart', 'docs/guides/quickstart.md', 'Quick start', 'Show a page and touch a word, with a complete sample for each platform'),
    ('lite-passages', 'docs/guides/web.md', 'Web', 'Show mushaf pages in a web app, also without WebAssembly'),
    ('flutter', 'docs/guides/flutter.md', 'Flutter', 'Show mushaf pages in a Flutter app with qvp_flutter'),
    ('react-native', 'docs/guides/react-native.md', 'React Native', 'Show mushaf pages in a React Native app'),
    ('android', 'docs/guides/android.md', 'Android', 'Show mushaf pages in a Kotlin app'),
    ('ios', 'docs/guides/ios.md', 'iOS and macOS', 'Show mushaf pages in a Swift app with QvpKit'),
    ('api', 'docs/reference/README.md', 'API reference', 'Every call: layout, hit testing, highlights, recitation, memorisation, tajweed, search'),
    ('data', 'docs/guides/data.md', 'Page data', 'What the page files hold, their source and their licence'),
    ('cdn', 'docs/guides/cdn.md', 'CDN', 'The URLs of the page data and how to cache it for offline use'),
    ('tajweed', 'docs/guides/tajweed.md', 'Tajweed', 'Colour a page as a printed tajweed mushaf does'),
    ('ornaments', 'docs/guides/ornaments.md', 'Ornaments', 'Page borders and the opening pages'),
    ('moving-to-1.0', 'docs/guides/moving-to-1.0.md', 'Moving to 1.0', 'What changes when an app moves from 0.15'),
    ('how-it-works', 'docs/internals/how-it-works.md', 'How it works', 'The parts of the engine, and a glossary'),
)
# The pages of the API reference, under /docs/api/. The menu does not list them.
REFERENCE = ('conventions', 'pages', 'search', 'hit-testing', 'layout', 'reflow', 'zoom', 'styles', 'memorisation',
             'letters', 'ornaments', 'passages', 'atlas-export', 'c-abi', 'symbols')
SUBPAGES = tuple((f'api/{n}', f'docs/reference/{n}.md', f'API: {n.replace("-", " ")}', f'API reference: {n.replace("-", " ")}')
                 for n in REFERENCE)
BY_FILE = {file: name for name, file, _, _ in PAGES + SUBPAGES}

STYLE = '''
:root { color-scheme:light dark; --bg:#fffdf7; --ink:#231f20; --muted:#5d6b67; --line:#d9ddd6; --link:#17605a; --code:#f1efe6 }
@media (prefers-color-scheme:dark) { :root { --bg:#0b2022; --ink:#e3ece8; --muted:#8eaaa3; --line:#24504d; --link:#d9b65f; --code:#102b2c } }
* { box-sizing:border-box }
body { margin:0; background:var(--bg); color:var(--ink); font:16px/1.65 system-ui,sans-serif }
.wrap { max-width:1120px; margin:0 auto; padding:24px 20px 64px; display:grid; grid-template-columns:200px minmax(0,1fr); gap:40px }
nav a { display:block; padding:4px 0; color:var(--muted); text-decoration:none }
nav a[aria-current] { color:var(--ink); font-weight:600 }
a { color:var(--link) }
h1,h2,h3 { line-height:1.25; margin:1.8em 0 .6em } main > :first-child { margin-top:0 }
pre,code { font-family:ui-monospace,monospace; font-size:14px; background:var(--code); border-radius:4px }
code { padding:1px 4px; overflow-wrap:anywhere } pre { padding:14px; overflow-x:auto } pre code { padding:0; overflow-wrap:normal }
table { display:block; overflow-x:auto; border-collapse:collapse } th,td { border:1px solid var(--line); padding:6px 10px; text-align:start; vertical-align:top }
img { max-width:100%; height:auto }
@media (max-width:760px) { .wrap { grid-template-columns:minmax(0,1fr); gap:16px } nav { display:flex; flex-wrap:wrap; gap:0 16px } }
'''


def absolute(link, file, local):
    """The address of `link`, found in `file`. A document of PAGES gives its page on the site
    (`local` for its HTML, else its Markdown), and another file of the repository its GitHub page."""
    # the README links with full addresses, for npm; on the site they lead to the site
    if link.startswith(f'{REPO}/blob/main/'):
        link, file = link[len(f'{REPO}/blob/main/'):], ''
    if re.match(r'[a-z][a-z0-9+.-]*:|//|#', link, re.I):
        return link
    path, _, anchor = link.partition('#')
    path = posixpath.normpath(posixpath.join(posixpath.dirname(file), path))
    anchor = f'#{anchor}' if anchor else ''
    if path in BY_FILE:
        return f'/docs/{BY_FILE[path]}/{anchor}' if local else f'{SITE}/docs/{BY_FILE[path]}.md{anchor}'
    if re.search(r'\.(png|svg|jpe?g|gif|webp)$', path):
        return f'{RAW}/{path}'
    return f'{REPO}/blob/main/{path}{anchor}'


def with_links(text, file):
    """`text` with each Markdown and HTML link made absolute. Fenced code stays as it is."""
    parts = re.split(r'(^```.*?^```[^\n]*$)', text, flags=re.M | re.S)
    for i in range(0, len(parts), 2):
        parts[i] = re.sub(r'(\]\()([^)\s]+)(\))', lambda m: m[1] + absolute(m[2], file, False) + m[3], parts[i])
        parts[i] = re.sub(r'((?:src|href)=")([^"]+)(")', lambda m: m[1] + absolute(m[2], file, False) + m[3], parts[i])
    return ''.join(parts)


def slug(text, seen):
    """The anchor GitHub gives a heading, so a link to a section works in both places."""
    s = re.sub(r'[^\w\- ]', '', text.lower()).replace(' ', '-')
    n = seen.get(s, 0)
    seen[s] = n + 1
    return f'{s}-{n}' if n else s


def to_html(text, file):
    """`text` as HTML, with an anchor on each heading."""
    md = MarkdownIt('commonmark', {'html': True}).enable('table')
    tokens = md.parse(text)
    seen = {}
    for i, t in enumerate(tokens):
        if t.type == 'heading_open':
            t.attrSet('id', slug(''.join(c.content for c in tokens[i + 1].children), seen))
        for c in [t, *(t.children or [])]:
            for a in ('href', 'src'):
                if c.attrGet(a):
                    c.attrSet(a, absolute(c.attrGet(a), file, True))
            if c.type in ('html_block', 'html_inline'):
                c.content = re.sub(r'((?:src|href)=")([^"]+)(")', lambda m: m[1] + absolute(m[2], file, True) + m[3], c.content)
    return md.renderer.render(tokens, md.options, {})


def page(name, title, about, body):
    """One HTML page of the documentation."""
    path = f'/docs/{name}/' if name else '/docs/'
    nav = ''.join(f'<a href="/docs/{n}/"{" aria-current=page" if n == name else ""}>{html.escape(t)}</a>' for n, _, t, _ in PAGES)
    twin = f'<link rel="alternate" type="text/markdown" href="/docs/{name}.md">\n' if name else ''
    return f'''<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{html.escape(title)} · Quran Engine</title>
<meta name="description" content="{html.escape(about)}.">
<link rel="canonical" href="{SITE}{path}">
{twin}<style>{STYLE}</style>
</head>
<body>
<div class="wrap">
<nav aria-label="Documentation"><a href="/?lang=en">Live demo</a>{nav}<a href="{REPO}">GitHub</a></nav>
<main>
{body}
</main>
</div>
</body>
</html>
'''


def write(root, out):
    """Write every file into `out`, from the repository at `root`."""
    def put(path, text):
        path = os.path.join(out, path)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, 'w', encoding='utf-8') as f:
            f.write(text)

    def read(path):
        with open(os.path.join(root, path), encoding='utf-8') as f:
            return f.read()

    version = re.search(r'^version = "(.+)"$', read('Cargo.toml'), re.M)[1]
    full = []
    for name, file, title, about in PAGES + SUBPAGES:
        text = read(file)
        md = with_links(text, file)
        put(f'docs/{name}.md', md)
        put(f'docs/{name}/index.html', page(name, title, about, to_html(text, file)))
        full.append(f'<!-- {SITE}/docs/{name}/ -->\n\n{md.strip()}\n')
    items = ''.join(f'<li><a href="/docs/{n}/">{html.escape(t)}</a>: {html.escape(a)}.</li>\n' for n, _, t, a in PAGES)
    put('docs/index.html', page('', 'Documentation', 'Guides and API reference of Quran Engine, for the web, Flutter, React Native, Android and iOS',
                                f'<h1>Quran Engine documentation</h1>\n<ul>\n{items}</ul>'))

    llms = read('web/demo/llms.txt')
    listed = '\n'.join(f'- [{t}]({SITE}/docs/{n}.md): {a}' for n, _, t, a in PAGES)
    for key, value in (('VERSION', version), ('SITE', SITE), ('REPO', REPO), ('PAGES', listed)):
        llms = llms.replace('{{' + key + '}}', value)
    if '{{' in llms:
        raise SystemExit('error: web/demo/llms.txt has a placeholder that docs.py does not fill')
    put('llms.txt', llms)
    put('llms-full.txt', llms + '\n' + '\n---\n\n'.join(full))

    put('robots.txt', f'User-agent: *\nAllow: /\n\nSitemap: {SITE}/sitemap.xml\n')
    urls = ['/', '/docs/', *(f'/docs/{n}/' for n, _, _, _ in PAGES + SUBPAGES)]
    put('sitemap.xml', '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n'
        + ''.join(f'  <url><loc>{SITE}{u}</loc></url>\n' for u in urls) + '</urlset>\n')
