#!/usr/bin/env python3
"""Find out-and-back spurs that the letter cut left in the paths of a letters archive: the outline
returns within 0.02 page unit of itself after more than 0.05 unit out, enclosing next to no area,
away from every uncut word outline. It lists them; a person judges each one against the known ones.

usage: find-spurs.py <words pages dir> <letters pages dir>   (needs numpy and scipy)
"""
import glob, os, re, sys
import xml.etree.ElementTree as ET
from concurrent.futures import ProcessPoolExecutor

import numpy as np
from scipy.spatial import cKDTree

def parse(d, tf=(1,0,0)):
    t=re.findall(r'[A-Za-z]|[-+]?(?:\d*\.\d+|\d+)(?:e[-+]?\d+)?', d)
    i=0; cur=0j; start=0j; subs=[]; pts=None; cmd=None; last=None
    s,ex,ey=tf
    def num():
        nonlocal i; v=float(t[i]); i+=1; return v
    while i<len(t):
        if t[i].isalpha(): cmd=t[i]; i+=1
        rel=cmd.islower(); C=cmd.upper(); base=cur if rel else 0j
        def pt(): x=num(); y=num(); return base+complex(x,y)
        if C=='Z':
            cur=start; 
            if pts: subs.append(pts+[start]); pts=None
            last=None; continue
        if C=='M':
            if pts: subs.append(pts+[start])
            cur=start=pt(); pts=[cur]; cmd='l' if rel else 'L'; last=None; continue
        if pts is None: pts=[cur]; start=cur
        n=np.linspace(0,1,65)[1:]
        if C in 'LHV':
            if C=='L': p=pt()
            elif C=='H': p=complex((cur.real if rel else 0)+num(),cur.imag)
            else: p=complex(cur.real,(cur.imag if rel else 0)+num())
            pts.append(p); last=None
        else:
            if C=='C': a=pt(); b=pt(); p=pt()
            elif C=='S': a=2*cur-last if last is not None else cur; b=pt(); p=pt()
            elif C=='Q': q=pt(); p=pt(); a=cur+2/3*(q-cur); b=p+2/3*(q-p)
            else: raise ValueError(C)
            m=1-n
            pts.extend(m**3*cur+3*m*m*n*a+3*m*n*n*b+n**3*p); last=b
        cur=p
    if pts: subs.append(pts+[start])
    return [np.array(x)*s+complex(ex,ey) for x in subs]
NEAR, OUT, STEP = 0.02, 0.05, 0.008
CUT_MADE = 0.03

def affine(t):
    M = np.eye(3)
    for name, args in re.findall(r'(\w+)\(([^)]*)\)', t or ''):
        v = [float(x) for x in re.split(r'[ ,]+', args.strip())]
        if name == 'matrix': m = [[v[0], v[2], v[4]], [v[1], v[3], v[5]], [0, 0, 1]]
        elif name == 'translate': m = [[1, 0, v[0]], [0, 1, v[1] if len(v) > 1 else 0], [0, 0, 1]]
        elif name == 'scale': m = [[v[0], 0, 0], [0, v[-1], 0], [0, 0, 1]]
        else: raise ValueError(name)
        M = M @ np.array(m)
    return M

def paths(root):
    def walk(e, M, word, letter):
        M = M @ affine(e.get('transform'))
        c = e.get('class')
        if c == 'word': word = e.get('data-word-key')
        if c == 'letter': letter = (e.get('data-text'), e.get('data-index'), e.get('data-at'))
        if e.tag.endswith('}path') and word:
            yield word, letter, e, M
        for i, ch in enumerate(e):
            yield from walk(ch, M, word, letter)
    yield from walk(root, np.eye(3), None, None)

def spurs(sub):
    """Spurs of one closed subpath (complex points): [(length out, area, tip, root)]."""
    d = np.abs(np.diff(sub)); keep = np.r_[True, d > 0]; sub = sub[keep]
    if len(sub) < 3: return []
    s = np.r_[0, np.cumsum(np.abs(np.diff(sub)))]; L = s[-1]
    if L < 2 * OUT: return []
    at = np.arange(0, L, STEP); p = np.interp(at, s, sub.real) + 1j * np.interp(at, s, sub.imag); n = len(p)
    pr = cKDTree(np.c_[p.real, p.imag]).query_pairs(NEAR, output_type='ndarray')
    if not len(pr): return []
    i, j = pr.min(1), pr.max(1)
    cross = np.r_[0, np.cumsum((np.conj(p) * np.roll(p, -1)).imag)]
    area = 0.5 * np.abs(cross[j] - cross[i] + (np.conj(p[j]) * p[i]).imag)
    fwd = (j - i) * STEP
    outside = fwd > L / 2                       # the thin loop is the other way round
    total = 0.5 * np.abs(cross[n])
    area = np.where(outside, np.abs(total - area), area); arc = np.where(outside, L - fwd, fwd)
    ok = (arc > 2 * OUT) & (area <= NEAR * arc / 4)
    found, used = [], np.zeros(n, bool)
    for k in np.argsort(-arc):
        if not ok[k]: continue
        a, b = (j[k], i[k] + n) if outside[k] else (i[k], j[k])
        idx = np.arange(a, b + 1) % n
        if used[idx].any(): continue
        far = np.abs(p[idx] - p[idx[0]]); t = int(np.argmax(far))
        if far[t] <= OUT: continue
        used[idx] = True
        # a wedge-shaped tip goes on as two nearly parallel sides; a spur's outline turns away at its root
        u, v = p[(a - 6) % n] - p[a % n], p[(b + 6) % n] - p[b % n]
        turn = abs(np.degrees(np.angle(v / u))) if abs(u) and abs(v) else 180.0
        if turn <= 45: continue
        found.append((float(far[t]), float(area[k]), p[idx[t]], p[idx[0]]))
    return found

def source_tree(f):
    """Outline points of the uncut word paths of one words page."""
    root = ET.parse(f).getroot(); pts = []
    for word, letter, e, M in paths(root):
        for q in parse(e.get('d', '')):
            z = M[0, 0] * q.real + M[0, 1] * q.imag + M[0, 2] + 1j * (M[1, 0] * q.real + M[1, 1] * q.imag + M[1, 2])
            d = np.abs(np.diff(z)); s = np.r_[0, np.cumsum(d)]
            at = np.arange(0, s[-1] + STEP, STEP / 2)
            pts.append(np.c_[np.interp(at, s, z.real), np.interp(at, s, z.imag)])
    return cKDTree(np.concatenate(pts))

def page(job):
    """The spurs of a letters page that the cut made: farther than CUT_MADE from the uncut outline."""
    f, words = job
    source = source_tree(words)
    out = []
    for word, letter, e, M in paths(ET.parse(f).getroot()):
        for q in parse(e.get('d', '')):
            z = M[0, 0] * q.real + M[0, 1] * q.imag + M[0, 2] + 1j * (M[1, 0] * q.real + M[1, 1] * q.imag + M[1, 2])
            for length, area, tip, root in spurs(z):
                off = source.query([[tip.real, tip.imag], [(tip.real + root.real) / 2, (tip.imag + root.imag) / 2]])[0].max()
                if off > CUT_MADE:
                    out.append(f'{os.path.basename(f)[:-4]}\t{word}\t{letter[1] if letter else ""}\t{length:.3f}\t{root.real:.2f},{root.imag:.2f}\t{tip.real:.2f},{tip.imag:.2f}')
    return out

if __name__ == '__main__':
    words, letters = sys.argv[1:3]
    jobs = [(f, os.path.join(words, os.path.basename(f))) for f in sorted(glob.glob(os.path.join(letters, '*.svg')))]
    if not jobs:
        sys.exit(f'no page in {letters}')
    with ProcessPoolExecutor(4) as ex:
        found = [line for lines in ex.map(page, jobs, chunksize=2) for line in lines]
    print('page\tword\tletter\tlength\troot\ttip')
    print(*found, sep='\n')
    print(f'{len(found)} spurs that the cut made, on {len(jobs)} pages', file=sys.stderr)
