"""Clean cuts in the letters pages (without seam strips, unseal_cuts.py): crumbs and spurs that cutting left behind.
A crumb is a contour thinner than about a pixel that hangs on a cut: it goes to the piece it shares its longest edge with. A spur is an edge drawn out and back: it goes. A letter may be made of two pieces on purpose (body and joining stroke); that cut stays.
Works on the edges: ends closer than NEAR are one point; an edge and the same edge the other way cancel, and the rings are joined there. No curve is changed.
Usage: cut_crumbs.py IN_PAGES OUT_PAGES REPORT.json FAULTS.json   (the faults the engine's checks list; only those words and words with crumbs are touched)
No word is left out in silence: a path command that is not M, C, c, Z or z, or any other error in a word, fails the run and names the word.
Test: python3 scripts/test_cut_crumbs.py (needs numpy)"""
import collections, json, os, re, sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import numpy as np
NEAR, THIN = .12, .9                                                        # px at 600 dpi: one point; mean width of a crumb
WORD = re.compile(r'<g class="word" [^>]*?data-word-key="([^"]+)"(?:(?!<g class="word").)*', re.S); LETTER = re.compile(r'<g class="letter".*?</g>', re.S); PATH = re.compile(r'<path[^>]*? d="([^"]+)"[^>]*?/>')
NUM = re.compile(r'[MmCcLlZz]|-?(?:\d+\.?\d*|\.\d+)')


def contours(d):
    """Closed rings of cubic segments (n,4,2); path data of these pages is M, c, C, z only."""
    bad = re.search(r'[^MCcZz0-9.,\s-]', d)                                  # NUM would drop it and read the numbers after it as the wrong command
    if bad: raise ValueError(f'path command {bad[0]!r} is not read')
    T = NUM.findall(d); i = 0; R = []; cur = None; p = s = None; cmd = None
    while i < len(T):
        if T[i].isalpha(): cmd = T[i]; i += 1
        if cmd in 'zZ':
            if np.hypot(*(p - s)) > 1e-6: cur.append(np.array([p, p + (s - p) / 3, s - (s - p) / 3, s]))
            R.append(cur); cur = None; p = s; continue
        if cmd == 'M': p = s = np.array([float(T[i]), float(T[i + 1])]); i += 2; cur = []; continue
        assert cmd in 'cC', cmd
        v = np.array([float(x) for x in T[i:i + 6]]).reshape(3, 2) + (p if cmd == 'c' else 0); i += 6; cur.append(np.array([p, *v])); p = v[2]
    return [r for r in R if r]


def out(R):
    n = lambda v: (lambda s: '0' if s in ('', '-0', '-') else s)(f'{v:.2f}'.rstrip('0').rstrip('.')).replace('-0.', '-.', 1) if abs(v) < 1 else f'{v:.2f}'.rstrip('0').rstrip('.')
    def m(v): s = f'{v:.2f}'.rstrip('0').rstrip('.'); s = re.sub(r'^(-?)0\.', r'\1.', s); return '0' if s in ('', '-', '-0') else s
    t = []
    for r in R:
        p = np.round(r[0][0], 2); s = f'M{p[0]:.2f} {p[1]:.2f}c'
        for g in r:
            q = np.round(g[1:], 2); s += ' '.join(m(x) for x in (q - p).ravel()) + ' '; p = q[2]
        t.append(s.strip() + 'z')
    return ''.join(t).replace(' -', '-')


def flat(r): t = np.linspace(0, 1, 9)[:-1, None]; u = 1 - t; return np.concatenate([u ** 3 * s[0] + 3 * u * u * t * s[1] + 3 * u * t * t * s[2] + t ** 3 * s[3] for s in r])


def area(r): x, y = flat(r).T; return (x * np.roll(y, -1) - np.roll(x, -1) * y).sum() / 2


def length(s): return np.hypot(*np.diff(flat([s, s])[:9], axis=0).T).sum()


def straight(s): v = s[3] - s[0]; w = np.hypot(*v); return w > 1e-9 and max(abs(v[0] * (p[1] - s[0][1]) - v[1] * (p[0] - s[0][0])) / w for p in s[1:3]) < .06


def width(r): L = sum(np.hypot(*(np.roll(flat(r), -1, 0) - flat(r)).T)); return 2 * abs(area(r)) / L if L else 0


def nodes(E):
    """Ends closer than NEAR become one point, and a straight edge is parted where another edge ends on it."""
    P = np.array([q for s in E for q in (s[0], s[3])]); at = np.arange(len(P))
    for i in range(len(P)):
        j = np.flatnonzero(np.hypot(*(P[:i] - P[i]).T) < NEAR) if i else []
        if len(j): at[i] = at[j[0]]
    return P, at


def join(rings):
    """Rings of one piece: opposite edges cancel, rings are spliced there."""
    S = [s for r in rings for s in r]; own = np.concatenate([[k] * len(r) for k, r in enumerate(rings)]).astype(int); nxt = {}; prv = {}; b = 0
    for r in rings:
        for k in range(len(r)): nxt[b + k] = b + (k + 1) % len(r); prv[b + (k + 1) % len(r)] = b + k
        b += len(r)
    P, at = nodes(S); st = at[::2].copy(); en = at[1::2].copy(); live = set(range(len(S))); mid = lambda s: (s[0] + 3 * s[1] + 3 * s[2] + s[3]) / 8
    def drop(e):
        a, c = prv[e], nxt[e]
        if a != e: nxt[a] = c; prv[c] = a
        live.discard(e)
    n = 0
    for e in list(live):
        if st[e] == en[e] and length(S[e]) < 4 * NEAR: drop(e); n += 1
    by = collections.defaultdict(list)
    for e in live: by[st[e], en[e]].append(e)
    for e in sorted(live):
        if e not in live: continue
        for f in by[en[e], st[e]]:
            if f in live and f != e and np.hypot(*(mid(S[e]) - mid(S[f]))) < 2 * NEAR:
                a, c, x, y = prv[e], nxt[e], prv[f], nxt[f]; live -= {e, f}; n += 1
                if c == f and a == f: pass
                elif c == f: nxt[a] = y; prv[y] = a
                elif a == f: nxt[x] = c; prv[c] = x
                else: nxt[a] = y; prv[y] = a; nxt[x] = c; prv[c] = x
                break
    R = []; seen = set()
    for e in sorted(live):
        if e in seen: continue
        r = []; k = e
        while k not in seen: seen.add(k); r.append(k); k = nxt[k]
        q = [S[k].copy() for k in r]
        for i in range(len(q)):                                             # the ends meet again exactly
            j = (i + 1) % len(q); d = q[i][3] - q[j][0]
            if np.hypot(*d) > .5: raise ValueError(f'open ring {np.hypot(*d):.2f}')
            q[j][1] += d if len(q) > 1 else 0; q[j][0] = q[i][3]
        R.append(q)
    return R, n


def part(E, pts):
    """Straight edges parted at the points that lie on them."""
    o = []
    for s in E:
        if straight(s):
            v = s[3] - s[0]; w = np.hypot(*v); u = v / w; t = (pts - s[0]) @ u; h = abs((pts - s[0]) @ np.array([-u[1], u[0]])); k = np.unique(np.round(t[(h < NEAR) & (t > NEAR) & (t < w - NEAR)], 2)); c = [0]
            for x in k:
                if x - c[-1] > NEAR: c.append(x)
            c = [s[0] + x * u for x in c] + [s[3]]
            o += [np.array([a, a + (b - a) / 3, b - (b - a) / 3, b]) for a, b in zip(c, c[1:])]
        else: o.append(s)
    return o


def word(text, listed):
    L = []                                                                 # pieces: [letter, path span, rings]
    for m in LETTER.finditer(text):
        for p in PATH.finditer(m[0]):
            if 'data-kind="body"' in p[0]: L.append([m.start(), m.start() + p.start(), m.start() + p.end(), p[1], contours(p[1])])
    G = [x[4] for x in L]; log = []
    if not any('data-cut' in text[x[1]:x[2]] for x in L): return text, log
    a0 = [sum(area(r) for r in g) for g in G]; crumbs = [(i, k) for i, g in enumerate(G) for k, r in enumerate(g) if 'data-cut' in text[L[i][1]:L[i][2]] and width(r) < THIN and np.ptp(flat(r), 0).max() < 60]
    pts = np.array([s[0] for g in G for r in g for s in r])
    def shared(ra, rb):
        A = [s for s in part(ra, pts) if straight(s)]; B = [s for s in part(rb, pts) if straight(s)]
        return sum(np.hypot(*(s[3] - s[0])) for s in A for t in B if np.hypot(*(s[0] - t[3])) < NEAR and np.hypot(*(s[3] - t[0])) < NEAR)
    spur = [i for i in range(len(G)) if listed and 'data-cut' in text[L[i][1]:L[i][2]]]          # listed words: every cut piece, so that both sides of a cut are parted at the same points
    if not (crumbs or spur): return text, log
    pool = [list(g) for g in G]; touch = set(spur); gone = {}
    for i, k in crumbs:
        r = G[i][k]; w = [(sum(shared(r, q) for h, q in enumerate(G[j]) if (j, h) not in crumbs), j) for j in range(len(G))]; b, j = max(w)
        log.append(['crumb', round(width(r), 2), round(abs(area(r)), 2), i, j if b > NEAR else -1])
        if b <= NEAR and abs(area(r)) > .3: continue
        pool[i] = [q for q in pool[i] if q is not r]; touch.add(i)
        if b > NEAR: pool[j].append(r); touch.add(j)
    if spur: log += [['spur', 0, 0, i, i] for i in spur]
    new = {}
    for i in touch:
        q = [r for r in (part(r, pts) for r in pool[i]) if r]; R, n = join(q) if q else ([], 0); new[i] = [r for r in R if abs(area(r)) > .02]
    for i in touch:                                                         # what is still a crumb after joining is left for the eye
        for r in new[i]:
            if width(r) < THIN and np.ptp(flat(r), 0).max() < 60: log.append(['left', round(width(r), 2), round(abs(area(r)), 2), i, i])
    d = sum(sum(area(r) for r in new.get(i, G[i])) for i in range(len(G))) - sum(a0); log.append(['area', round(d, 3), 0, 0, 0])
    for i in sorted(touch, key=lambda i: -L[i][1]):
        _, s, e, old, _ = L[i]; text = text[:s] + (text[s:e].replace(old, out(new[i])) if new[i] else '') + text[e:]
    return text, log


LIST = {(f'{f["page"]:03d}', f['word_key']) for f in (lambda x: x if isinstance(x, list) else x['faults'])(json.load(open(sys.argv[4])))} if len(sys.argv) > 4 else set()


def page(a):
    src, dst = a; t = src.read_text(); R = []
    def f(m):
        k = (src.stem, m[1]) in LIST
        try:
            s, l = word(m[0], k)
            if k: s, x = word(s, k); l += x                                 # once more: points that came up in the first pass
        except Exception as x: R.append([src.stem, m[1], [['ERROR', repr(x)]]]); return m[0]
        if l: R.append([src.stem, m[1], l])
        return s
    dst.write_text(WORD.sub(f, t)); return R


def check(R):
    """Stops the build when page() had to leave a word as it was; names every such word."""
    bad = [f'  page {p} word {w}: {l[1]}' for p, w, L in R for l in L if l[0] == 'ERROR']
    if bad: sys.exit('\n'.join([f'cut_crumbs: {len(bad)} word(s) not cleaned:'] + bad))


if __name__ == "__main__":
    A, B = map(Path, sys.argv[1:3]); B.mkdir(parents=True, exist_ok=True); N = [f'{n:03d}' for n in range(1, 605)]
    with ProcessPoolExecutor(int(os.environ.get("J", 6))) as ex: R = [x for r in ex.map(page, [(A / f'{n}.svg', B / f'{n}.svg') for n in N], chunksize=4) for x in r]
    json.dump(R, open(sys.argv[3], 'w'), ensure_ascii=False, indent=0); C = collections.Counter(l[0] for x in R for l in x[2]); print(len(R), 'words', dict(C)); D = [abs(l[1]) for x in R for l in x[2] if l[0] == 'area']; print('area change max', max(D, default=0))
    check(R)
