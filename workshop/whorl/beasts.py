"""Who lives in the Whorl, with bones: python workshop/whorl/beasts.py WORLD puts them there; `look OUT.png [NAME...]` draws them.
They look towards +z here, y up; an adult Link is 60 tall. The bodies' tools are the creatures' (workshop/creatures/craft)."""
import glob, hashlib, os, pickle, sys
HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.dirname(os.path.dirname(HERE)); KEEP = os.path.join(ROOT, 'out', 'workshop', 'whorl')
sys.path[:0] = [os.path.join(ROOT, 'workshop', 'creatures', 'craft'), HERE]; sys.path.append(os.path.join(ROOT, 'workshop', 'craft'))
from clay import *
import glb, pictures
TAU = 2 * np.pi; F = {}
def named(n):
    def d(f): F[n] = f; return f
    return d
def start(name, *pics): b = clay(name); [b.pic(p, pictures.make(p)[..., :3] / 255.) for p in ('slug', 'belly', 'shellskin', 'eye', *pics)]; return b
def whelk(b, bone, c, axis, R, H, turns=3.4, n=44, sides=9, tight=.15, mat='shellskin', twist=0., tint=1.):
    """a shell wound round `axis`, its wide end at c"""
    a = nrm(axis); u = nrm(np.cross(a, (1, 0, 0) if abs(a[0]) < .8 else (0, 1, 0))); v = np.cross(a, u); q = np.linspace(0, turns * TAU, n); k = np.exp(-tight * q); P = V(*c) + np.outer(H * (1 - k), a) + (np.outer(np.cos(q + twist), u) + np.outer(np.sin(q + twist), v)) * (R * .52 * k)[:, None]
    b.tube(P, list(R * .52 * k * sm(-.9, .4, q)), bone, mat, sides, up=tuple(a), uv=(1, turns * 3), caps=(None, mat), tint=tint)
def look_at(b, at, r, bone, look=(0, 0, 1)):
    """an eye of ours"""
    f = nrm(look); u = nrm(np.cross((0, 1, 0), f)); v = np.cross(f, u); at = V(*at); n = 10; R = [at + f * r * np.cos(t * DEG) + r * np.sin(t * DEG) * (np.outer(np.cos(TAU * np.arange(n) / n), u) + np.outer(np.sin(TAU * np.arange(n) / n), v)) for t in np.linspace(0, 150, 7)]
    b.loft(R, bone, 'eye', uv=lambda p, i, k, a_, b_: (.5 + (p - at) @ u / r / 2.6, .5 - (p - at) @ v / r / 2.6))
def eyes(b, bone, foot, top, r, w=2.2, name='st'):
    for q, e in (('L', 1), ('R', -1)): p, t = V(foot[0] * e, *foot[1:]), V(top[0] * e, *top[1:]); b.bone(name + q, bone, p); b.tube([p - (t - p) * .2, (p + t) / 2 + V(e * .8, 0, 0), t], [w * 1.3, w, w * .9], name + q, 'slug', 6, up=(0, 0, 1), uv=(1, 1)); look_at(b, t + V(0, r * .5, 0), r, name + q, (e * .25, 0, 1))
def wave(ns, t, a, k=1, lag=.13, j=0, p=0.): return {n: tuple(a * W(t, k, p - lag * i) if j == m else 0 for m in range(3)) for i, n in enumerate(ns)}
SKIN, PALE_, ROSY = (1., .92, .92), (1.0, .96, .86), (1., .74, .72)
# ---------------------------------------------------------------- sits, and spits
@named('spitter')
def _():
    b = start('Spitter'); b.bone('body', 'root', (0, 5, 0)); b.bone('shell', 'body', (0, 14, -8)); b.bone('neck', 'body', (0, 14, 8)); b.bone('t0', 'neck', (0, 30, 15)); b.bone('t1', 't0', (0, 38, 23))
    f = Flesh(b, 1.5, 3, 'body'); f.ell((0, 3, 0), (18, 5, 24), 4); f.path([(0, 9, -10), (0, 13, 6), (0, 24, 14), (0, 31, 16)], (12, 11, 8.4, 7), 5, bone=['body', 'neck', 'neck']); f.path([(0, 31, 16), (0, 38, 23), (0, 40, 33)], (6.4, 5.2, 5.6), 2.5, bone=['t0', 't1']); f.ell((0, 40, 36), (7.6, 7.2, 3.6), 2, bone='t1'); f.ell((0, 40.4, 38), (4.4, 4.2, 6), 1.2, cut=True); f.tint((0, 40, 37), (5, 5, 4), (.42, .16, .18), .95, .3)
    for i in range(12): a = i / 12 * TAU; f.ell((np.sin(a) * 17, 2, np.cos(a) * 23), (4, 2.4, 4), 2)
    f.rough(.35, 5).tint((0, 12, 18), (9, 16, 9), (1., .78, .70), .6, .6).done('slug', SKIN, per=34); eyes(b, 'neck', (5, 31, 13), (11, 45, 12), 4.2)
    whelk(b, 'shell', (0, 17, -8), (0, .86, -.42), 23, 40, 3.2, 46, 10, .14, twist=1.2)
    b.anims['idle'] = (60, lambda t: ({'neck': (3 * W(t), 0, 2 * W(t, 1, .2)), 't0': (6 * W(t, 1, .2), 5 * W(t), 0), 't1': (7 * W(t, 1, .05), 6 * W(t, 1, .8), 0), 'shell': (1.5 * W(t, 1, .4), 0, 0), 'stL': (4 * W(t, 2), 0, 6 * W(t, 1)), 'stR': (4 * W(t, 2, .3), 0, -6 * W(t, 1, .2))}, (0, 0, 0)))
    def st(t): w = hold(t, .02, .36, .42, .50); k = sm(.42, .50, t) * (1 - sm(.62, 1., t)); return {'neck': (-20 * w + 16 * k, 0, 0), 't0': (-34 * w + 22 * k, 0, 0), 't1': (-26 * w + 10 * k, 0, 2 * W(t, 9) * w), 'shell': (9 * w - 7 * k, 0, 0), 'body': (-4 * w + 5 * k, 0, 0), 'stL': (-14 * w + 20 * k, 0, 0), 'stR': (-14 * w + 20 * k, 0, 0)}, (0, 0, -3 * w + 4 * k)
    b.anims['strike'] = (36, st)
    b.anims['hide'] = (50, lambda t: ({'shell': (44 + 1.5 * W(t), 0, 1.5 * W(t, 2)), 'neck': (112, 0, 0), 't0': (30, 0, 0), 't1': (20, 0, 0), 'stL': (70, 0, 0), 'stR': (70, 0, 0)}, (0, -5 + .6 * W(t), 0)))
    b.anims['flop'] = (30, lambda t: ({'body': (0, 0, 8 * W(t)), 'shell': (-16, 0, 14 + 5 * W(t, 1, .2)), 'neck': (38 + 3 * W(t, 2), 14 * W(t), 0), 't0': (30, 16 * W(t, 1, .1), 0), 't1': (24, 18 * W(t, 1, .2), 0), 'stL': (20 * W(t, 2), 0, 26), 'stR': (20 * W(t, 2, .4), 0, -26)}, (0, -1, 0))); return b.finish()
# ---------------------------------------------------------------- a shell that somebody has moved into
@named('lodger')
def _():
    b = start('Lodger'); b.has('limb', '#b0584a', 'warts', 32, 32); b.has('dk', '#4c2024', 'warts', 32, 32); b.bone('body', 'root', (0, 11, 0)); b.bone('shell', 'body', (0, 15, -5)); G = {}
    f = Flesh(b, 1.2, 4, 'body'); f.ell((0, 11, 5), (12, 6.5, 11), 3); f.ell((0, 13, 13), (7.5, 5.5, 6), 3); f.path([(0, 10, -2), (0, 12, -12)], (9, 6), 3); [f.path([(e * 2.2, 10.4, 17), (e * 2.6, 6.4, 20)], (1.6, .8), 1) for e in (-1, 1)]; f.rough(.3, 4).done('slug', (1., .62, .54), per=26); eyes(b, 'body', (3.6, 17, 14), (5.6, 26, 18), 3.0, 1.4)
    whelk(b, 'shell', (0, 21, -6), (0, .72, -.70), 27, 38, 3.0, 46, 10, .135, twist=1.9)
    for q, e, z, y, ph in (('a', 1, 9, 26, 0), ('b', -1, 9, -26, .5), ('c', 1, 0, 0, .5), ('d', -1, 0, 0, 0), ('e', 1, -8, -24, 0), ('f', -1, -8, 24, .5)): d = V(e * np.cos(y * DEG), 0, abs(np.sin(y * DEG)) * (1 if z > 0 else -1)); h = V(e * 8, 10, z); k = h + d * 15 + V(0, 9, 0); g = h + d * 24 - V(0, 10, 0); b.bone('L' + q, 'body', h); b.bone('S' + q, 'L' + q, k); b.tube([h, h * .4 + k * .6 + V(0, 1.4, 0), k], [2.8, 2.7, 2.2], 'L' + q, 'limb', 6, up=tuple(np.cross(d, (0, 1, 0))), uv=(1, 1), caps=(None, 'limb')); b.tube([k, k * .5 + g * .5 + d * 1.4, g], [2.2, 1.7, .3], 'S' + q, 'dk', 6, up=tuple(np.cross(d, (0, 1, 0))), uv=(1, 1)); G[q] = (e, ph)
    for q, e, s in (('L', 1, 1.55), ('R', -1, .95)):
        a, c, w = V(e * 8, 12, 12), V(e * 17, 13, 19), V(e * 12, 13, 28); b.bone('arm' + q, 'body', a); b.bone('palm' + q, 'arm' + q, c); b.bone('fin' + q, 'palm' + q, w + V(-e * 1.5 * s, 2.5 * s, 4 * s)); b.tube([a, (a + c) / 2 + V(e * 1, 1.5, -.5), c], [2.8, 3.2, 2.8], 'arm' + q, 'limb', 7, up=(0, 1, 0)); g = Flesh(b, 1.1, 6, 'palm' + q); g.path([c, w], (3.2 * s, 4.2 * s), 2); g.ell(w + V(0, 0, 2.5 * s), (4.6 * s, 3.9 * s, 5.4 * s), 2); g.path([w + V(e * .6 * s, -1.8 * s, 5 * s), w + V(e * .4 * s, -2.2 * s, 12 * s), w + V(-e * 1 * s, -.4 * s, 17 * s)], (2.6 * s, 2.0 * s, .7 * s), 1); g.path([w + V(-e * .4 * s, 2.4 * s, 4 * s), w + V(-e * .2 * s, 4.4 * s, 11 * s), w + V(-e * 1 * s, 1. * s, 17 * s)], (2.2 * s, 1.8 * s, .6 * s), .6, bone='fin' + q); g.rough(.3, 3).done('limb', (1., .92, .86), per=16)
    leg_ = lambda t, a=22, up=16: {n: v for q, (e, ph) in G.items() for n, v in (('L' + q, (0, -a * W(t, 1, ph) * e, up * e * max(0, W(t, 1, ph + .25)))), ('S' + q, (0, 0, -up * .6 * e * max(0, W(t, 1, ph + .25)))))}
    arms = lambda l, r, o=0: {'armL': (-l, 0, 0), 'armR': (-r, 0, 0), 'finL': (-o, 0, 0), 'finR': (-o, 0, 0)}
    b.anims['idle'] = (60, lambda t: ({**arms(4 * W(t), 4 * W(t, 1, .3), 8 + 8 * W(t, 2)), 'shell': (1.6 * W(t), 0, 1.6 * W(t, 1, .2)), 'stL': (5 * W(t, 2), 0, 5 * W(t)), 'stR': (5 * W(t, 2, .4), 0, 5 * W(t, 1, .4))}, (0, .7 * W(t), 0)))
    b.anims['walk'] = (16, lambda t: ({**leg_(t), **arms(12 + 5 * W(t), 12 + 5 * W(t, 1, .5), 14 + 10 * W(t, 2)), 'body': (0, 0, 2.5 * W(t)), 'shell': (2 * W(t, 2), 0, 4 * W(t, 1, .15))}, (0, 1.2 * abs(W(t)), 0)))
    def st(t): w = hold(t, .02, .36, .42, .50); k = sm(.42, .50, t) * (1 - sm(.66, 1., t)); return {'armL': (-52 * w + 8 * k, -26 * w + 30 * k, 0), 'palmL': (-20 * w, 24 * w - 26 * k, 0), 'finL': (-44 * w, 0, 0), 'armR': (-20 * w, 0, 0), 'body': (-12 * w + 9 * k, 0, 0), 'shell': (5 * w - 6 * k, 0, 0), 'stL': (-10 * w, 0, 0), 'stR': (-10 * w, 0, 0)}, (0, 2 * w, -6 * w + 12 * k)
    b.anims['strike'] = (34, st)
    b.anims['tuck'] = (60, lambda t: ({**{'L' + q: (0, 0, -96 * e) for q, (e, _) in G.items()}, 'armL': (100, 0, 0), 'armR': (100, 0, 0), 'stL': (-120, 0, 0), 'stR': (-120, 0, 0), 'shell': (34 + .8 * W(t), 0, 0)}, (0, -15 + .3 * W(t), 0)))      # all of it in the ground but the shell
    b.anims['flip'] = (22, lambda t: ({**{'L' + q: (0, 16 * W(t, 1, ph) * e, (8 + 16 * W(t, 2, ph)) * e) for q, (e, ph) in G.items()}, **{'S' + q: (0, 0, (-10 + 26 * W(t, 2, ph + .2)) * e) for q, (e, ph) in G.items()}, 'root': (0, 0, 180 + 9 * W(t)), 'armL': (-20 + 22 * W(t), 0, 0), 'armR': (-20 + 22 * W(t, 1, .4), 0, 0), 'finL': (-24 + 20 * W(t, 2), 0, 0), 'finR': (-24 + 20 * W(t, 2, .3), 0, 0)}, (0, 39, 0))); return b.finish()
# ---------------------------------------------------------------- out of an egg
@named('hatchling')
def _():
    b = start('Hatchling'); b.bone('a', 'root', (0, 4, -2)); b.bone('head', 'a', (0, 5, 5)); b.bone('jaw', 'head', (0, 5, 9)); b.bone('t0', 'a', (0, 4, -7)); b.bone('t1', 't0', (0, 3, -13)); b.bone('t2', 't1', (0, 2, -18)); f = Flesh(b, .8, 5, 'a')
    f.path([(0, 5, 8), (0, 5, 1), (0, 4.6, -6)], (5, 5.4, 5), 2, bone=['head', 'a']); f.path([(0, 4.4, -6), (0, 3.4, -13), (0, 2.2, -19), (0, 1.4, -25)], (4.8, 3.6, 2.3, .8), 1.6, bone=['t0', 't1', 't2']); f.ell((0, 7, 10), (5.6, 4.8, 5.2), 2, bone='head'); f.ell((0, 3.4, 11), (4.6, 2, 4.4), 1.2, bone='jaw'); f.ell((0, 4.8, 14), (4, 1.2, 3.6), .6, cut=True); f.tint((0, 4.8, 13), (4.4, 1.6, 4), (.4, .1, .14), 1, .3); f.rough(.2, 3).done('slug', (1., .84, .80), per=16); eyes(b, 'head', (2.8, 10, 10), (4.4, 16, 11), 2.1, .9)
    [cone(b, (x, 6.0 if u else 3.9, 14.4 - abs(x) * .4), (x, 4.4 if u else 5.6, 14.8 - abs(x) * .4), .6, 'head' if u else 'jaw', 'fang', 4) for u, X in ((1, (-2.4, -.8, .8, 2.4)), (0, (-1.6, 0, 1.6))) for x in X]; whelk(b, 'a', (0, 8, -4), (0, .84, -.5), 6.4, 8, 2.4, 26, 7, .16, twist=1.)
    T_ = ('t0', 't1', 't2'); b.anims['idle'] = (40, lambda t: ({'head': (4 * W(t), 6 * W(t, 1, .2), 0), 'jaw': (6 + 6 * W(t, 2), 0, 0), 'stL': (8 * W(t, 2), 0, 0), 'stR': (8 * W(t, 2, .3), 0, 0), **wave(T_, t, 6, j=1)}, (0, 0, 0)))
    b.anims['walk'] = (14, lambda t: ({'a': (-14 * max(0, W(t)), 0, 0), 'head': (16 * max(0, W(t)), 5 * W(t, 1, .1), 0), 't0': (20 * max(0, W(t)), 0, 0), 't1': (-8 * max(0, W(t)), 9 * W(t), 0), 't2': (0, 12 * W(t, 1, -.1), 0), 'jaw': (8, 0, 0), 'stL': (-10 * W(t), 0, 0), 'stR': (-10 * W(t), 0, 0)}, (0, 2.0 * max(0, W(t)), 0)))
    def st(t): w = hold(t, .02, .36, .42, .5); k = sm(.42, .5, t) * (1 - sm(.62, 1., t)); return {'a': (-30 * w + 6 * k, 0, 0), 'head': (-16 * w + 14 * k, 0, 0), 'jaw': (40 * w + 6 * k, 0, 0), 't0': (26 * w, 0, 0)}, (0, 1.5 * w, -3 * w + 9 * k)
    b.anims['strike'] = (22, st); return b.finish()
# ---------------------------------------------------------------- the one that drills
@named('borer')
def _():
    b = start('Borer', 'pearl'); b.has('groove', '#5a2a1c', 'warts', 32, 32); b.bone('body', 'root', (0, 14, -14)); b.bone('drill', 'body', (0, 21, -4)); b.bone('r0', 'body', (0, 14, -30)); b.bone('r1', 'r0', (0, 11, -44)); b.bone('r2', 'r1', (0, 7, -56)); f = Flesh(b, 1.7, 7, 'body')
    f.path([(0, 15, 4), (0, 15, -12), (0, 14, -28)], (14, 17, 15.5), 5); f.path([(0, 14, -28), (0, 11, -44), (0, 7, -57), (0, 4, -68)], (15.5, 11.5, 7, 2.4), 5, bone=['r0', 'r1', 'r2']); f.ell((0, 4, -20), (18, 5, 34), 4); f.ell((0, 21, 2), (18, 17, 8), 4)
    for i in range(14): a = i / 14 * TAU; f.ell((np.sin(a) * 18, 21 + np.cos(a) * 15, 6), (4.4, 4.4, 4), 2)
    f.tint((0, 14, -46), (16, 14, 26), (1.0, .58, .54), .85, .6); [f.ell((0, 19 - i * 2.4, -34 - i * 9), (9 - i * 1.4, 4, 3), 2, bone=q) for i, q in enumerate(('r0', 'r1', 'r2'))]; f.rough(.5, 6).done('slug', (.94, .84, .82), per=40); eyes(b, 'body', (9, 30, -8), (16, 46, -4), 4.6, 2.4)
    # the shell: a long cone with a ridge wound round it
    q = np.linspace(0, 1, 16); b.tube([(0, 21, 2 + 74 * x) for x in q], [15.5 * (1 - x) ** .92 + .5 for x in q], 'drill', 'shellskin', 12, up=(0, 1, 0), uv=(3, 4), caps=(None, 'shellskin')); n = 74; T = np.linspace(0, 1, n); a = T ** .9 * 6.2 * TAU; r = 16.4 * (1 - T) ** .92 + .8; b.tube(np.stack([np.cos(a) * r, 21 + np.sin(a) * r, 1 + 74 * T], 1), [3.6 * (1 - x) ** .8 + .5 for x in T], 'drill', 'pearl', 6, up=(0, 0, 1), uv=(1, 18), caps=('pearl', 'pearl'))
    R_ = ('r0', 'r1', 'r2'); spin = lambda t, k: {'drill': (0, 0, 360 * k * t)}
    b.anims['idle'] = (48, lambda t: ({**spin(t, 1), **wave(R_, t, 5, j=1), 'stL': (5 * W(t, 2), 0, 4 * W(t)), 'stR': (5 * W(t, 2, .3), 0, 4 * W(t, 1, .4)), 'body': (1.5 * W(t), 0, 0)}, (0, .8 * W(t), 0)))
    b.anims['walk'] = (22, lambda t: ({**spin(t, 1), 'r0': (7 * W(t), 0, 0), 'r1': (9 * W(t, 1, -.2), 0, 0), 'r2': (11 * W(t, 1, -.4), 0, 0), 'body': (3 * W(t, 1, .2), 0, 0), 'stL': (-7 * W(t), 0, 0), 'stR': (-7 * W(t, 1, .1), 0, 0)}, (0, 1.6 * max(0, W(t)), 0)))
    b.anims['strike'] = (36, lambda t: ({**spin(sm(0, 1, t) * t, 3), 'body': (-24 * hold(t, .02, .36, .44, .6), 0, 0), 'r0': (20 * hold(t, .02, .36, .44, .6), 0, 0), 'stL': (-16 * hold(t), 0, 0), 'stR': (-16 * hold(t), 0, 0)}, (0, 2 * hold(t), -8 * hold(t))))
    b.anims['charge'] = (16, lambda t: ({**spin(t, 2), 'body': (3, 0, 2 * W(t, 2)), 'r0': (-3, 0, 0), 'r1': (-3, 6 * W(t), 0), 'r2': (0, 10 * W(t, 1, -.15), 0), 'stL': (-34, 0, 0), 'stR': (-34, 0, 0)}, (0, .8 * W(t, 2), 0)))
    b.anims['dazed'] = (40, lambda t: ({'drill': (9 + 3 * W(t), 7 * W(t, 1, .25), 5 * W(t)), 'body': (3 * W(t, 1, .1), 6 * W(t), 7 * W(t, 1, .25)), 'r0': (8 + 3 * W(t, 1, .2), 8 * W(t, 1, -.1), 0), 'r1': (8, 9 * W(t, 1, -.2), 0), 'r2': (6, 11 * W(t, 1, -.3), 0), 'stL': (20 * W(t), 0, 14 + 22 * W(t, 1, .25)), 'stR': (20 * W(t, 1, .5), 0, -14 + 22 * W(t, 1, .75))}, (0, -1.5 + .8 * W(t, 2), 0)))      # the drill stands still
    b.anims['stuck'] = (20, lambda t: ({'drill': (0, 0, 12 * W(t, 2)), 'body': (2 * W(t, 2), 5 * W(t), 4 * W(t, 1, .2)), 'r0': (-14 + 4 * W(t), 14 * W(t, 1, .1), 0), 'r1': (-14, 18 * W(t, 1, -.05), 0), 'r2': (-10, 22 * W(t, 1, -.2), 0), 'stL': (24 * W(t, 2), 0, 12), 'stR': (24 * W(t, 2, .4), 0, -12)}, (0, .6 * W(t, 2), 0))); return b.finish()
# ---------------------------------------------------------------- the tenant, awake: the same clay as asleep (props.py), on a spine; its eyes are things of their own
BIG, NECK = .30, -330.          # how much smaller than it was made (the game draws it twice this large: no bone may lie too far out); what lies over its middle here
@named('tenant_awake')
def _():
    b = start('The tenant', 'shut'); p = max(glob.glob(os.path.join(KEEP, 'tenant_*.pkl')), key=os.path.getmtime); ms = pickle.load(open(p, 'rb')); Z = [-190, -80, 30, 140, 250, 360, 460]; nm = [f's{i}' for i in range(len(Z))]; g = lambda V_: (np.asarray(V_, float) - [0, 0, NECK]) * [-BIG, BIG, -BIG]
    [b.bone(n, nm[i - 1] if i else 'root', g([0, 60, z])) for i, (n, z) in enumerate(zip(nm, Z))]; k = 0
    for P, N, T, U, m, t in ms:
        if m == 'shut': continue
        k += 1; i = b.corners(g(P), ['root'] * len(P), np.clip(np.broadcast_to(np.asarray(t, float), (len(P), 3)), 0, 1)); zz = np.asarray(P)[:, 2] if m == 'slug' else np.full(len(P), np.asarray(P)[:, 2].mean())      # a shell it carries goes as one piece
        for j, z in zip(i, zz): b.B[j] = 'root' if z < Z[0] else nm[int(np.searchsorted(Z, z, 'right')) - 1]
        for f, u in zip(np.asarray(T), np.asarray(U)): b.tri(tuple(i[list(f)]), u, m, k)
    b.anims['idle'] = (80, lambda t: ({**wave(nm, t, 1.0, 1, .12, 0)}, (0, .8 * W(t), 0)))
    b.anims['walk'] = (40, lambda t: ({n: (3.2 * W(t, 1, -.17 * i), 1.8 * W(t, 1, .2 - .1 * i), 0) for i, n in enumerate(nm)}, (0, 0, 0)))
    b.anims['slump'] = (60, lambda t: ({n: (1.6 * W(t, 1, -.12 * i), 4.5 + 1.2 * W(t, 1, -.1 * i), 0) for i, n in enumerate(nm)}, (0, -3 + .8 * W(t), 0))); return b.finish()
SPLIT = {'raise': ('strike', 0, .42), 'blow': ('strike', .42, 1)}
def made(n):
    """its file, made anew only if what it's made of changed"""
    h = hashlib.sha1(b''.join(open(x, 'rb').read() for x in [__file__, os.path.join(HERE, 'pictures.py'), *(sorted(glob.glob(os.path.join(KEEP, 'tenant_*.pkl')), key=os.path.getmtime)[-1:] if n.startswith('tenant') else [])])).hexdigest()[:12]; p = os.path.join(KEEP, f'beast_{n}_{h}.glb')
    if not os.path.exists(p): [os.remove(o) for o in glob.glob(os.path.join(KEEP, f'beast_{n}_*.glb')) if len(os.path.basename(o)) == len(os.path.basename(p))]; b = F[n](); glb.write(b, p, SPLIT if 'strike' in b.anims else None, n); print(b.about(), flush=True)
    return p
def shot(n):
    b = F[n](); W_, H_ = 300, 260; s = []
    for a, t in [('idle', 0.)] + [(a, t) for a in b.anims if a != 'idle' for t in ((.36, .52) if a == 'strike' else (.25,))]:
        q = b.move(a, t); s += [framed(q, turn, W_, H_, 1, high=.32) for turn in ((25, 200) if a == 'idle' else (40,))]
    return n, [np.asarray(x) if not isinstance(x, Image.Image) else np.asarray(x) for x in s]
if __name__ == '__main__':
    from concurrent.futures import ProcessPoolExecutor
    a = sys.argv[1:]
    with ProcessPoolExecutor(4) as ex:
        if a[0] == 'look':
            R = list(ex.map(shot, a[2:] or list(F))); c = max(len(r) for _, r in R); im = Image.new('RGB', (300 * c, 260 * len(R)))
            [im.paste(Image.fromarray(x).convert('RGB').resize((300, 260)), (300 * j, 260 * i)) for i, (_, r) in enumerate(R) for j, x in enumerate(r)]; im.save(a[1])
        else:
            for n, p in zip(F, ex.map(made, F)): d = open(p, 'rb').read(); q = os.path.join(a[0], 'models', n + '.glb'); os.makedirs(os.path.dirname(q), exist_ok=True); (not os.path.exists(q) or open(q, 'rb').read() != d) and open(q, 'wb').write(d)
