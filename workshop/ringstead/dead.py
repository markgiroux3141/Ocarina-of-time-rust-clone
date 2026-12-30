"""Who lies under Ringstead, and doesn't always: python workshop/ringstead/dead.py WORLD puts them there; `look OUT.png [NAME...]` draws them.
They look towards +z here, y up; an adult Link is 60 tall. The bodies' tools are the creatures' (workshop/creatures/craft).
The ones of bone hang on a tune, as a puppet does on its strings: it takes them by the wrists, so those come up first and the head comes last."""
import glob, hashlib, os, sys
HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.dirname(os.path.dirname(HERE)); KEEP = os.path.join(ROOT, 'out', 'workshop', 'ringstead')
sys.path[:0] = [os.path.join(ROOT, 'workshop', 'creatures', 'craft'), HERE]
from clay import *
import glb
F = {}; SPLIT = dict(raise_=0)
SPLIT = {'raise': ('strike', 0., .42), 'blow': ('strike', .42, 1.)}
def named(n):
    def d(f): F[n] = f; return f
    return d
OLD, STAINED, CLOTH = (.86, .76, .56), (.62, .47, .30), (.50, .46, .40)
def start(name):
    b = clay(name); rn = lambda s, a, k, w=64, h=64: (lambda g: (g - g.mean()) / g.std())(gaussian_filter(np.random.default_rng(s).normal(0, 1, (h, w)), (a, k), mode='wrap')); crack = lambda s, a, k, w: np.clip(1 - np.abs(rn(s, a, k)) / w, 0, 1)
    L = .86 + .05 * rn(81, 6, 6) + .035 * rn(82, 5, .7); T = L[..., None] * np.array([1, .97, .90]); T *= (1 - .34 * crack(83, 7, 1.3, .08))[..., None] ** np.array([.8, 1.1, 1.5]); q = sm(.3, 1.7, rn(84, 5, 4))[..., None]; T = T * (1 - q * [.26, .42, .60]); T *= (1 - .5 * sm(1.7, 2.4, rn(85, .9, .9)))[..., None]; b.pic('bone', np.clip(T, 0, 1)); T = (.82 + .06 * rn(86, .7, 5) + .06 * rn(87, 4, 4))[..., None] * np.array([1, .96, .86]); T *= (1 - .3 * crack(88, 5, 2, .09))[..., None]; b.pic('linen', np.clip(T, 0, 1)); return b
def long_(b, p, q, r, bone, k=1.7, tint=OLD, sides=6):
    """one bone, with its knuckles"""
    p, q = V(*p), V(*q); d = q - p; L = np.linalg.norm(d); d = d / L; e = min(.16, 2.6 * r / L); P = [p - d * r * .7, p + d * r * .4, p + d * L * e, p + d * L * .5, q - d * L * e, q - d * r * .4, q + d * r * .7]; R = np.array([.55, k, 1.05, .82, 1.0, k * .92, .5]) * r
    b.tube(P, list(R), bone, 'bone', sides, up=(1, 0, 0) if abs(d[0]) < .8 else (0, 0, 1), uv=(1, L / 12), caps=('bone', 'bone'), tint=[tuple(np.array(tint) * z) for z in (.62, .86, .92, 1., .92, .82, .58)])
def bonehand(b, w, bone, s, L=1., curl=.5, fwd=(0, -1, 0), palm=(0, 0, -1)):
    f, n = nrm(fwd), nrm(palm); x = np.cross(f, n); w = V(*w); b.tube([w, w + f * 1.6, w + f * 3.4], [(1.2, .8), (1.9, .8), (2.0, .6)], bone, 'bone', 6, up=tuple(n), tint=STAINED, caps=(None, 'bone'))
    for i in range(5):
        th = i == 4; a = (i - 1.5) * .95 if not th else s * 1.7; g = V(*w) + x * a + f * (3.0 if not th else 1.4); l = (3.6 - .5 * abs(i - 1.4) if not th else 2.6) * L; d = nrm(f + x * a * .10 * (1 if not th else 4) + n * .1); m = g + d * l * .55; e = m + nrm(d + n * curl * 1.4) * l * .75; b.tube([g, m, e], [.52, .50, .16], bone, 'bone', 4, up=tuple(n), tint=[OLD, OLD, STAINED])
def skull(b, at, k, bone='head', seed=1, turn=(0, 0, 0), col=OLD, jaw_=True, teeth=11, more=None):
    f = Flesh(b, .82 * k / .5 * .62, seed, bone); f.frame(at, turn, k); f.ell((0, 3.6, -2.0), (7.9, 8.6, 9.4), 3); f.ell((0, 7.6, -2.6), (6.8, 5.6, 7.4), 3); f.ell((0, -3.6, 4.0), (5.0, 5.4, 5.2), 3); f.ell((0, -6.2, 6.2), (3.9, 3.0, 3.6), 2)
    for s in (-1, 1): f.ell((s * 5.9, -1.9, 4.6), (2.0, 1.5, 3.0), 1.4); f.cone((s * 6.4, -1.8, 3), (s * 7.2, -1.0, -2.), .9, .8, 1); f.cone((s * 1.6, 3.9, 7.0), (s * 6.4, 3.3, 4.8), 1.3, 1.4, 1.6); f.ell((s * 8.4, 2.6, 2.2), (1.9, 3.4, 3.4), 2, cut=True)
    for s in (-1, 1): f.ell((s * 3.3, .7, 8.2), (2.55, 2.45, 4.2), .8, cut=True); f.tint((s * 3.3, .7, 6.4), (2.75, 2.7, 5.6), BLK, 1, .10); f.tint((s * 3.3, .7, 8), (3.4, 3.4, 4), (.40, .28, .17), .55, .5)
    f.ell((0, -3.0, 9.4), (1.05, 1.5, 3), .5, cut=True); f.tint((0, -3.0, 8.6), (1.2, 1.6, 3), BLK, 1, .2); f.tint((0, 11, -5), (6, 3, 6), STAINED, .5, .8); f.tint((-5, 5, -7), (5, 5, 5), STAINED, .55, .8)
    q = np.linspace(-1.15, 1.15, teeth); P = [(3.9 * np.sin(a), -8.6, 5.4 + 4.0 * np.cos(a)) for a in q]; row(f, P, np.array([(0, -1, .05)] * teeth), 1.9, .62, gum=False, miss=.12, rot_=.25); more and more(f)
    f.rough(.18 * k, 4 * k).done('bone', col, per=14)
    if jaw_:
        J = bone + '_jaw'; b.bone(J, bone, f.w((0, -3.4, .6))); g = Flesh(b, .82 * k / .5 * .62, seed + 1, J); g.frame(at, turn, k); y = -1.4
        for s in (-1, 1): g.path([(s * 5.7, -3.2, .2), (s * 5.3, -9.6 + y, .8), (s * 4.0, -11.6 + y, 5.4), (0, -12.0 + y, 8.6)], (1.0, 1.35, 1.25, 1.6), 1.2)
        P = [(3.6 * np.sin(a), -9.9 + y, 5.0 + 3.8 * np.cos(a)) for a in q[1:]]; row(g, P, np.array([(0, 1, .05)] * (teeth - 1)), 1.7, .58, gum=False, miss=.2, rot_=.25); g.tint((0, -13 + y, 6), (6, 1.8, 5), STAINED, .6, .6).done('bone', col, per=14); ball(b, f.w((0, -8.2, 3.6)), k, bone, 'dark', 7, 4, (3.0, 2.6, 2.6))
    return f
def frame_(b, tall=1., wide=1.):
    """the bones of one, bare. Its joints: b.J"""
    J = joints(b, hips=(0, 31 * tall, 0), chest=(0, 38 * tall, -1), neck=(0, 52.4 * tall, -.4), shL=(8.2 * wide, 51 * tall, -.6), elL=(10.2 * wide, 39.6 * tall, -1.8), wrL=(10.8 * wide, 28.6 * tall, .4), hipL=(4.2 * wide, 30 * tall, 0), knL=(4.6 * wide, 16.6 * tall, 1.2), anL=(4.6 * wide, 2.6, -.8)); T = tall
    # the spine, bead by bead; the basin; what's left of the chest
    for i in range(8): y = (33.5 + 2.55 * i) * T; z = -1.7 - .5 * np.sin(i / 7 * 3.14); b.tube([(0, y - 1.0, z), (0, y, z), (0, y + 1.0, z)], [1.05, 1.5, 1.05], 'hips' if i < 2 else 'chest', 'bone', 6, up=(0, 0, 1), caps=('bone', 'bone'), tint=STAINED); b.tube([(0, y, z - 1), (0, y - .8, z - 2.8)], [(.5, .8), (.2, .3)], 'hips' if i < 2 else 'chest', 'bone', 4, up=(1, 0, 0), tint=STAINED)
    g = Flesh(b, 1.0, 4, 'hips')
    for s in (-1, 1): g.path([(s * .8, 31.0 * T, -2.6), (s * 4.0, 34.6 * T, -1.8), (s * 6.0, 34.2 * T, .8), (s * 4.8, 30.6 * T, 1.2), (s * 1.0, 28.4 * T, 2.2)], (1.5, 1.3, 1.05, 1.5, .95), 1.4)
    g.ell((0, 30.6 * T, -2.4), (1.9, 2.8, 1.2), 1.4); g.tint((0, 30 * T, 0), (4, 3, 3), STAINED, .7, .6).done('bone', OLD, per=14)
    for i in range(6):
        y = (50.6 - 2.45 * i) * T; w = (5.4, 6.7, 7.2, 7.2, 6.6, 5.6)[i] * wide; d = (3.6, 4.6, 5.0, 5.0, 4.4, 3.4)[i]
        for s in (-1, 1):
            if (i, s) == (4, -1): b.tube([(s * .9, y + .8, -2), (s * w * .72, y + .6, -2.6), (s * w, y - .8, -.4)], [.62, .60, .3], 'chest', 'bone', 4, up=(0, 1, 0), tint=OLD); continue
            P = bend([(s * .9, y + .8, -2), (s * w * .72, y + .8, -2.9), (s * w, y - .6, .2), (s * w * .74, y - 2.0, d * .8), (s * (1.0 if i < 5 else w * .5), y - 2.2, d)], 8); b.tube(P, [.6, .66, .68, .68, .66, .62, .56, .46], 'chest', 'bone', 4, up=(0, 1, 0), uv=(1, 2), tint=[tuple(np.array(OLD) * z) for z in (.55, .62, .8, .95, 1, 1, .95, .85)])
    b.tube([(0, 49.2 * T, 3.9), (0, 44 * T, 5.2), (0, 38.6 * T, 4.4)], [(1.3, .5), (1.0, .5), (.4, .3)], 'chest', 'bone', 5, up=(1, 0, 0), caps=('bone', None), tint=OLD)
    for s, q in ((1, 'L'), (-1, 'R')):
        long_(b, (s * 1.0, 50.0 * T, 3.4), (s * 7.6 * wide, 51.8 * T, .2), .62, 'chest', 1.3); b.tube([(s * 7.4 * wide, 51.2 * T, -2), (s * 5 * wide, 49 * T, -3.6), (s * 4 * wide, 43.6 * T, -3.6)], [(1.0, .5), (2.6, .5), (.4, .3)], 'chest', 'bone', 5, up=(1, 0, 0), tint=OLD)
        long_(b, J['sh' + q], J['el' + q], .98, 'arm' + q); e, w = J['el' + q], J['wr' + q]; long_(b, e, w, .72, 'fore' + q, 1.5); long_(b, e + V(s * 1.1, 0, -.6), w + V(s * .2, .4, -1.1), .5, 'fore' + q, 1.5); bonehand(b, w, 'hand' + q, s)
        long_(b, J['hip' + q], J['kn' + q], 1.22, 'leg' + q, 1.75); k, a = J['kn' + q], J['an' + q]; long_(b, k, a, 1.0, 'shin' + q, 1.7); long_(b, k + V(s * 1.5, -1, -.6), a + V(s * 1.0, .4, -.4), .48, 'shin' + q, 1.4); b.bone('foot' + q, 'shin' + q, a); ball(b, a + V(0, -.9, -1.6), 1.45, 'foot' + q, 'bone', 6, 4, (.9, .9, 1.2), tint=STAINED); b.tube([a + V(0, -.3, -.4), a + V(0, -1.0, 2.6), a + V(0, -1.7, 5.2)], [(1.4, 1.1), (1.8, .8), (1.9, .5)], 'foot' + q, 'bone', 6, up=(0, 1, 0), tint=OLD, caps=(None, 'bone')); [b.tube([a + V((i - 2) * .85, -1.8, 4.8), a + V((i - 2) * 1.0, -2.0, 7.4 - .35 * abs(i - 2 + s * .6))], [.46, .26], 'foot' + q, 'bone', 4, up=(0, 1, 0), tint=STAINED) for i in range(5)]
    b.tube([(0, 52 * T, -1.6), (0, 54.6 * T, -.6), (0, 57.4 * T, .4)], [1.2, 1.35, 1.1], 'neck', 'bone', 6, up=(0, 0, 1), tint=STAINED, uv=(1, 2)); b.J = J; b.high = 31 * T; return J
def cape(b, rings, bones, mat='rag', gap=None, tint=CLOTH, seed=1, rep=3, fray=.10):
    """cloth round something. rings: (y, half the width, half the depth, how far forward), from the top; gap: (from, to) degrees left open, 0 in front"""
    r = np.random.default_rng(seed); a0, a1 = (gap[1], gap[0] + 360) if gap else (0, 360); n = 14; A = np.radians(np.linspace(a0, a1, n + 1 if gap else n, endpoint=bool(gap))); R = []
    for i, (y, w, d, z) in enumerate(rings): t = i / (len(rings) - 1); k = 1 + fray * t * np.sin(A * 5 + seed) + r.normal(0, fray * .25 * t, len(A)); R.append(np.stack([np.sin(A) * w * k, np.full(len(A), y) + r.normal(0, .5 * t, len(A)), z + np.cos(A) * d * k], -1))
    b.loft(R, bones, mat, uv=(rep, 1), closed=not gap, tint=[tuple(np.array(tint) * (1.08 - .36 * i / (len(rings) - 1))) for i in range(len(rings))])
# ---------------------------------------------------------------- how they move
def standing(b, q, hips=None):
    """turns, and where that leaves the hips -> turns and the shift that puts them at `hips` (up, forward)"""
    h = rot(*q.get('root', (0, 0, 0))) @ V(0, b.high, 0); u, f = hips if hips else (b.high, 0.); return q, (-h[0], u - h[1], f - h[2])
def mix(p, q, k):
    """from one pose to another; k: how far, one number, or by bone"""
    g = lambda n: k(n) if callable(k) else k; o = {n: tuple(np.array(p[0].get(n, (0, 0, 0)), float) * (1 - g(n)) + np.array(q[0].get(n, (0, 0, 0)), float) * g(n)) for n in {*p[0], *q[0]}}; z = g('hips'); return o, tuple(np.array(p[1]) * (1 - z) + np.array(q[1]) * z)
def aimed(b, q, *way):
    """limbs by where they point: (bone, the one after it, direction), from the body outwards; the rest as in q"""
    from mugs import about as round_, between, euler
    q = dict(q)
    for n, to, d in way: R = b.matrices(q)[b.up[n]][0]; ax, deg = between(b.at[to] - b.at[n] if isinstance(to, str) else V(*to), R.T @ nrm(d)); q[n] = euler(round_(ax, deg))
    return q
HUNG = {'chest': (9, 0, 3), 'head': (16, 0, -7), 'armL': (-20, 0, 9), 'armR': (-12, 0, -7), 'foreL': (-46, 0, 0), 'foreR': (-38, 0, 0), 'handL': (50, 0, 0), 'handR': (42, 0, 0), 'legL': (-9, 6, 0), 'shinL': (15, 0, 0), 'legR': (-5, -6, 0), 'shinR': (11, 0, 0), 'footL': (-6, 0, 0), 'footR': (-6, 0, 0)}
HEAP = lambda b: aimed(b, {'hips': (64, 14, 6), 'footL': (24, 0, 0), 'footR': (24, 0, 0), 'handL': (6, 0, 0), 'handR': (6, 0, 0), 'head': (-30, 40, 34), 'head_jaw': (10, 0, 0)}, ('chest', 'neck', (.12, .0, 1)), ('neck', 'head', (.25, -.10, 1)), ('legL', 'shinL', (.86, -.16, .42)), ('shinL', 'footL', (-.42, -.02, .9)), ('legR', 'shinR', (-.70, -.16, .62)), ('shinR', 'footR', (-.30, -.02, -.95)), ('armL', 'foreL', (.82, -.30, .42)), ('foreL', 'handL', (-.1, -.03, 1)), ('armR', 'foreR', (-.86, -.30, .1)), ('foreR', 'handR', (-.75, -.03, .7)))
LAID = lambda b: aimed(b, {'root': (-90, 0, 0), 'head': (4, 0, 9), 'handL': (-8, 0, 0), 'handR': (-8, 0, 0), 'legL': (0, 0, 1), 'legR': (0, 0, -1)}, ('armL', 'foreL', (.30, .04, 1)), ('foreL', 'handL', (-.80, .46, -.30)), ('armR', 'foreR', (-.30, .04, 1)), ('foreR', 'handR', (.80, .40, -.05)))
SAT = {'root': (-8, 0, 0), 'chest': (20, 0, 0), 'head': (20, 0, 10), 'armL': (-60, 0, 10), 'armR': (-52, 0, -10), 'foreL': (-60, 0, 0), 'foreR': (-54, 0, 0), 'handL': (54, 0, 0), 'handR': (50, 0, 0), 'legL': (-84, 0, 6), 'legR': (-84, 0, -6), 'shinL': (30, 0, 0), 'shinR': (36, 0, 0)}
CRAWL = {'hips': (24, 0, 0), 'chest': (20, 0, 0), 'head': (30, 0, -10), 'armL': (-128, 0, 16), 'armR': (-118, 0, -16), 'foreL': (-34, 0, 0), 'foreR': (-40, 0, 0), 'handL': (62, 0, 0), 'handR': (58, 0, 0), 'legL': (-112, 24, 0), 'legR': (-104, -24, 0), 'shinL': (112, 0, 0), 'shinR': (108, 0, 0), 'footL': (-14, 0, 0), 'footR': (-14, 0, 0)}
HOLD = lambda b: aimed(b, {'hips': (-14, 0, 0), 'head': (20, 0, 8), 'handL': (-20, 0, 0), 'handR': (-20, 0, 0), 'legL': (-34, 6, 0), 'legR': (-28, -6, 0), 'shinL': (30, 0, 0), 'shinR': (24, 0, 0), 'footL': (14, 0, 0), 'footR': (14, 0, 0)}, ('chest', 'neck', (0, 1, -.42)), ('armL', 'foreL', (-.05, .10, 1)), ('foreL', 'handL', (-.12, .28, 1)), ('armR', 'foreR', (.05, .0, 1)), ('foreR', 'handR', (.12, .20, 1)))
HAUL = lambda b: aimed(b, {'head': (-24, 0, 6), 'handL': (-10, 0, 0), 'handR': (-10, 0, 0), 'legL': (-8, 3, 0), 'legR': (6, -3, 0), 'shinL': (10, 0, 0), 'footL': (12, 0, 0), 'footR': (16, 0, 0)}, ('chest', 'neck', (0, 1, .10)), ('armL', 'foreL', (.10, 1, .50)), ('foreL', 'handL', (-.10, 1, .45)), ('armR', 'foreR', (-.10, 1, .42)), ('foreR', 'handR', (.10, 1, .52)))
ORDER = lambda n: 0. if n[:4] in ('hand', 'fore') else .10 if n[:3] == 'arm' else .24 if n == 'chest' else .30 if n in ('hips', 'legL', 'legR', 'shinL', 'shinR', 'footL', 'footR') else .52 if n == 'neck' else .60
def grounded(b, f, level=False):
    """nothing through the floor. level: and nothing over it"""
    def g(t):
        q, m = f(t); low = min(p['P'][:, 1].min() for p in b.parts(q, m)); return q, (m[0], m[1] - (low + .3 if level or low < -.3 else 0), m[2])
    return g
def strung(b, sway=1., strike=None, stride=24, sprawl=(), lies=()):
    """whoever the tune holds up"""
    hung = standing(b, HUNG, (b.high - 1.2, 0)); heap = standing(b, aimed(b, HEAP(b), *sprawl), (6.4, -14)); laid = standing(b, aimed(b, LAID(b), *lies), (4.2, 0)); sat = standing(b, SAT, (6, 0)); crawl = standing(b, CRAWL, (15, -2)); plus = lambda p, q, s=(0, 0, 0): (add(p[0], q), tuple(np.array(p[1]) + np.array(s)))
    def idle(t): w = W(t) * sway; v = W(t, 2, .1) * sway; return plus(hung, {'chest': (2 * v, 6 * w, 3 * w), 'head': (4 * W(t, 2, .3), 9 * W(t, 1, .85), 7 * W(t, 1, .9)), 'armL': (-9 * v, 0, 5 * w), 'armR': (9 * v, 0, 5 * w), 'foreL': (-10 * W(t, 2, .25), 0, 0), 'foreR': (10 * W(t, 2, .25), 0, 0), 'handL': (16 * W(t, 2, .35), 0, 0), 'handR': (-16 * W(t, 2, .35), 0, 0), 'hips': (0, 4 * w, 2 * w), 'legL': (-3 * v, 0, -2 * w), 'legR': (3 * v, 0, -2 * w), 'shinL': (4 * v, 0, 0), 'shinR': (-4 * v, 0, 0), 'head_jaw': (5 + 5 * max(0, W(t, 2, .4)), 0, 0)}, (1.2 * w, .5 * abs(W(t)), 0))
    def walk(t): s = step(t, stride, knee=1.35); return plus(hung, {**s, 'chest': (3 + 2 * W(t, 2), 7 * W(t), 3 * W(t, 1, .1)), 'head': (3 * W(t, 2, .2), -5 * W(t), 8 * W(t, 1, .8)), 'armL': (-10 + 8 * W(t, 1, .5), 0, 0), 'armR': (-10 + 8 * W(t), 0, 0), 'foreL': (-12 * W(t, 2, .2), 0, 0), 'foreR': (12 * W(t, 2, .2), 0, 0), 'handL': (18 * W(t, 2, .3), 0, 0), 'handR': (-18 * W(t, 2, .3), 0, 0), 'hips': (0, 6 * W(t, 1, .5), 3 * W(t)), 'head_jaw': (6 + 5 * W(t, 2), 0, 0)}, (0, 1.3 * abs(W(t, 1, .25)) - .6, 0))
    def strike_(t):
        w = hold(t, .02, .36, .42, .52); k = sm(.42, .52, t) * (1 - sm(.66, 1., t)); return plus(hung, strike(w, k) if strike else {'armR': (-128 * w - 52 * k, 0, -18 * w + 22 * k), 'foreR': (-20 * w + 26 * k, 0, 0), 'handR': (-30 * w - 20 * k, 0, 0), 'armL': (-24 * w - 24 * k, 0, 10 * w), 'chest': (-14 * w + 22 * k, -22 * w + 26 * k, 0), 'hips': (-5 * w + 8 * k, 0, 0), 'head': (-14 * w + 6 * k, 14 * w - 14 * k, 0), 'head_jaw': (26 * w + 6 * k, 0, 0), 'legL': (-16 * w - 18 * k, 0, 0), 'shinL': (18 * w + 10 * k, 0, 0), 'legR': (10 * k, 0, 0)}, (0, 1.6 * w - 1.6 * k, -3 * w + 8 * k))
    held = standing(b, HOLD(b), (b.high - 5, -7)); hauls = standing(b, HAUL(b), (b.high + 1.2, 0)); shiver = lambda p, k: lambda t: plus(p, {'chest': (k * W(t, 4), 0, k * .7 * W(t, 3)), 'head': (k * 2 * W(t, 3, .2), 0, k * 2 * W(t, 2)), 'hips': (k * .6 * W(t, 3, .3), 0, 0)})
    quake = lambda t, a, z: W(t, 7) * sm(a, a + .05, t) * (1 - sm(a, z, t))
    def fall(t):      # what held them up lets go: knees, spine, and the head last of all
        late = lambda n: {'legL': 0., 'legR': .03, 'shinL': 0., 'shinR': .03, 'hips': .02, 'chest': .10, 'neck': .20, 'head': .24}.get(n, .06); p = mix(hung, heap, lambda n: float(np.clip((t - late(n)) / .46, 0, 1) ** 2)); u = float(np.exp(-((t - .56) / .05) ** 2)); return plus(p, {'head': (-9 * u, 0, 6 * u), 'armL': (0, 0, -8 * u), 'armR': (0, 0, 8 * u), 'chest': (-5 * u, 0, 0)}, (0, 1.5 * u, 0))
    def rise(t):      # by the wrists
        a = mix(heap, crawl, lambda n: float(sm(ORDER(n) * .45, ORDER(n) * .45 + .30, t))); return plus(mix(a, hung, lambda n: float(sm(.34 + ORDER(n) * .40, .66 + ORDER(n) * .55, t))), {'handL': (14 * quake(t, .02, .5), 0, 0), 'handR': (-14 * quake(t, .02, .5), 0, 0), 'head': (0, 0, 9 * quake(t, .55, 1.))})
    def getup(t): a = mix(laid, sat, lambda n: float(sm(ORDER(n) * .35, .24 + ORDER(n) * .35, t))); a = mix(a, crawl, lambda n: float(sm(.42, .62, t))); return mix(a, hung, lambda n: float(sm(.56 + ORDER(n) * .16, .84 + ORDER(n) * .25, t)))
    b.anims.update(idle=(44, idle), walk=(26, walk), strike=(34, strike_), fall=(17, fall), heap=(20, lambda t: plus(heap, {'handL': (.6 * W(t), 0, 0)})), rise=(30, rise), laid=(20, lambda t: plus(laid, {'handL': (.6 * W(t), 0, 0)})), getup=(36, getup), hold=(30, shiver(held, 1.)), haul=(30, shiver(hauls, 1.4))); b.finish(); b.anims.update({n: (b.anims[n][0], grounded(b, b.anims[n][1], n in ('heap', 'laid'))) for n in ('fall', 'heap', 'rise', 'laid', 'getup', 'walk', 'hold', 'haul')}); return b
# ---------------------------------------------------------------- the ones of bone
@named('bones')
def _():
    b = start('One of the dead'); frame_(b); b.bone('head', 'neck', (0, 56.6, .2)); skull(b, (0, 62.4, 1.6), .56, seed=3); cape(b, [(35.6, 6.6, 3.6, -.4), (31, 7.4, 4.6, 0), (24, 7.8, 5.2, .4), (17, 8.6, 5.8, .4)], ['hips'] * 4, seed=3, tint=(.52, .47, .40), rep=2); cape(b, [(53.4, 4.6, 3.8, -.6), (51.6, 9.4, 4.6, -.6), (46.5, 10.2, 6.0, -.4), (40, 9.6, 6.6, -.2), (34, 9.4, 6.4, -.6)], 'chest', gap=(-62, 40), seed=5, tint=(.50, .46, .40), rep=2.5); return strung(b)
@named('watchman')
def _():
    b = start('One of the old watch'); frame_(b, 1.03, 1.06); b.bone('head', 'neck', (0, 58.2, .2)); skull(b, (0, 64, 1.6), .56, seed=7); C = V(0, 66.2, .4); ring = lambda y, r, d=1.12: np.array([C + V(r * np.sin(a), y, r * d * np.cos(a)) for a in np.linspace(0, 2 * np.pi, 16, endpoint=False)]); b.pics['iron']['two'] = True
    b.loft([ring(-.6, 5.0), ring(.2, 8.6), ring(1.3, 8.2), ring(1.7, 5.4), ring(4.2, 4.9), ring(6.0, 3.2), ring(6.7, .4)], 'head', 'iron', (1.6, .8), tint=[tuple(np.array((.66, .60, .55)) * z) for z in (.35, .9, .8, .6, .95, 1, .9)])
    cape(b, [(53.4, 5.4, 4.4, -.6), (51.8, 9.8, 5.0, -.6), (47, 9.8, 6.6, 0), (40, 8.8, 6.4, 0), (35, 8.4, 5.8, 0), (27, 9.0, 6.2, .2), (19, 9.8, 6.8, .2)], ['chest'] * 4 + ['hips'] * 3, seed=9, tint=(.42, .24, .19), rep=3); hoop(b, (0, 35.6, 0), 8.0, .95, 'hips', 'iron', (0, 1, 0), 12, (1.08, .82), 4)
    w = b.J['wrR'] + V(0, -3.6, 1.0); d = nrm((0, .16, 1.)); side = V(1, 0, 0); b.tube([w - d * 4, w + d * 3], .8, 'handR', 'sack', 6, up=(1, 0, 0), tint=(.34, .24, .16), caps=('iron', None)); b.tube([w + d * 2.6 - side * 4.6, w + d * 3.0, w + d * 2.6 + side * 4.6], [.6, .95, .6], 'handR', 'iron', 5, up=tuple(d), caps=('iron', 'iron')); L = [3, 12, 20, 25, 30]; b.tube([w + d * l for l in L], [(1.7, .42), (1.7, .40), (1.45, .36), (1.2, .3), (.1, .1)], 'handR', 'blade', 4, up=(0, 1, 0), uv=(1, 1), tint=(.86, .74, .64))
    cut = lambda w, k: {'armR': (-150 * w - 44 * k, 0, -10 * w + 18 * k), 'foreR': (-28 * w + 30 * k, 0, 0), 'handR': (-34 * w - 24 * k, 0, 0), 'armL': (-16 * w + 10 * k, 0, 12 * w), 'chest': (-16 * w + 24 * k, -26 * w + 30 * k, 0), 'hips': (-6 * w + 9 * k, 0, 0), 'head': (-12 * w + 4 * k, 16 * w - 16 * k, 0), 'head_jaw': (28 * w, 0, 0), 'legL': (-20 * w - 20 * k, 0, 0), 'shinL': (22 * w + 10 * k, 0, 0), 'legR': (12 * k, 0, 0)}
    return strung(b, .7, cut, 27, [('handR', (0, .16, 1), (.5, -.02, 1))], [('handR', (0, .16, 1), (-.22, .02, 1))])
# ---------------------------------------------------------------- he doesn't hear it. He was up already
def keyed(b, keys, loop=False, over=None):
    """a movement by its poses: [(when, {what changes there})]. In a pose hip is where the hips are, L and R where the ankles are (so a foot
    stays where it was put), aL, eL, aR, eR where upper arms and forearms point, tL, tR where the toes point, kL, kR where the knees do;
    the rest are turns of bones. over: f(t) -> what's added to that"""
    from scipy.interpolate import PchipInterpolator as Curve
    from mugs import about as round_, between, euler
    now, full = {}, []
    for t, p in keys: now = {**now, **p}; full.append((t, now))
    T = [t for t, _ in full]; C = {n: Curve(T, np.array([p[n] for _, p in full], float)) for n in full[0][1]}
    def f(t):
        t = float(np.clip(t, T[0], T[-1])); p = {n: c(t) for n, c in C.items()}
        for n, d in (over(t) if over else {}).items(): p[n] = p[n] + np.array(d, float)
        q = {n: tuple(p[n]) for n in p if n in b.up}; m = p['hip'] - b.at['hips']
        def aim(bone, rest, way): R = b.matrices(q)[b.up[bone]][0]; ax, deg = between(rest, R.T @ nrm(way)); q[bone] = euler(round_(ax, deg))
        for s in 'LR':
            H = b.matrices(q, m)['leg' + s][1]; A = p[s]; l, k = np.linalg.norm(b.at['shin' + s] - b.at['leg' + s]), np.linalg.norm(b.at['foot' + s] - b.at['shin' + s]); d = A - H; n = np.linalg.norm(d); u = d / n; n = float(np.clip(n, abs(l - k) + .5, l + k - .05))
            c = (l * l + n * n - k * k) / (2 * n); w = p['k' + s] - u * (p['k' + s] @ u); K = H + u * c + nrm(w) * np.sqrt(max(l * l - c * c, 0)); aim('leg' + s, b.at['shin' + s] - b.at['leg' + s], K - H); aim('shin' + s, b.at['foot' + s] - b.at['shin' + s], H + u * n - K); aim('foot' + s, V(0, 0, 1), p['t' + s])
            aim('arm' + s, b.at['fore' + s] - b.at['arm' + s], p['a' + s]); aim('fore' + s, b.at['hand' + s] - b.at['fore' + s], p['e' + s])
        return q, tuple(m)
    return f
@named('stopped')
def _():
    b = start('The deaf one'); SK, MUD, SORE = (.60, .60, .47), (.25, .20, .14), (.36, .20, .17); BRA = (.33, .30, .25)
    J = joints(b, hips=(0, 31, -1), chest=(0, 39, -2.4), neck=(0, 54, 2.2), shL=(12.2, 53.4, -.6), elL=(16.4, 39.6, .4), wrL=(16.8, 24.6, 3.6), hipL=(4.9, 30, -.6), knL=(5.7, 16.8, 1.2), anL=(5.9, 3.4, -.8)); [b.bone('foot' + q, 'shin' + q, J['an' + q]) for q in 'LR' if 'foot' + q not in b.up]
    # a big man, gone in under the ribs. One side of them is open
    f = Flesh(b, 1.25, 6, 'chest'); f.ell((0, 47.4, -1.8), (10.6, 8.6, 7.0), 4); f.ell((0, 53.4, -4.2), (12.4, 4.8, 6.0), 4); f.ell((0, 40.6, -1.6), (7.0, 6.0, 5.0), 4, bone='hips'); f.ell((0, 35.6, 1.0), (7.6, 4.6, 6.0), 3.4, bone='hips'); f.ell((0, 31.4, -.8), (8.2, 4.6, 6.0), 4, bone='hips'); f.path([(0, 52.6, -2), (0, 57.4, 2.2), (0, 61, 4.6)], (4.8, 3.9, 3.4), 3, bone=['chest', 'neck'])
    for s in (-1, 1):
        f.ell((s * 5.0, 50.4, 3.2), (5.2, 3.4, 2.8), 2.4); f.ell((s * 12.2, 53.2, -.6), (3.9, 4.0, 4.0), 2.4)
        for i in range(4): y = 47.0 - 2.7 * i; f.path([(s * 9.9, y + 1.6, -1.6), (s * 7.6, y, 3.6), (s * 2.4, y - .9, 5.6 - .5 * i)], .62, .9, cut=True)
    [f.ell((0, 56 - 3.3 * i, -8.6 + .25 * i * i * .4), (1.25, 1.3, 1.4), 1.3, bone='chest' if i < 5 else 'hips') for i in range(7)]
    f.ell((6.8, 43.6, 3.8), (3.6, 4.4, 3.6), 1., cut=True); f.tint((6.6, 43.6, 3.6), (4.6, 5.4, 4.6), SORE, .9, .4); f.tint((6.4, 43.6, 2.6), (3.0, 3.8, 4.4), (.10, .06, .05), .95, .4)
    for q in 'LR': arm(f, J['sh' + q], J['el' + q], J['wr' + q], 1.32, ('arm' + q, 'fore' + q, None)); leg_(f, J['hip' + q], J['kn' + q], J['an' + q], 1.22, ('leg' + q, 'shin' + q), .5, 0)
    f.tint((0, 36, 6), (7, 6, 5), (.44, .46, .36), .6, .7); f.tint((0, 58, -9), (10, 8, 6), MUD, .5, .7); f.tint((-7, 50, 6), (4, 3, 4), SORE, .45, .8); [f.tint((s * 16.6, 27, 3), (4, 5, 5), MUD, .5, .8) for s in (-1, 1)]; f.rough(.42, 5).done('clay', SK, per=20)
    # ribs, flat ones, each its own way; the third is broken off
    for i, (y, o, e) in enumerate(((47.4, 0, 7), (44.6, .3, 7), (42.0, -.3, 4), (39.4, .1, 7))): P = bend([(10.2 - .3 * i, y + 1.6, -1.4), (9.7 - .35 * i, y + .2, 2.8), (7.0 - .2 * i, y - 1.2 + o, 5.0 - .2 * i), (3.4, y - 1.4 + o, 5.0 - .3 * i)], 7)[:e]; b.tube(P, [(.95, .5), (.9, .5), (.85, .45), (.8, .45), (.75, .42), (.65, .4), (.4, .3)][:e], 'chest', 'bone', 5, up=(.5, 0, .8), caps=(None, 'bone'), tint=[tuple(V(.60, .57, .52) * k) for k in (.5, .7, .95, 1, .95, .8, .6)[:e]])
    # hands and feet by themselves, finer, so that every finger's one
    for s, q in ((1, 'L'), (-1, 'R')):
        g = Flesh(b, .62, 31 + s, 'hand' + q); w = J['wr' + q]; g.cone(w + V(0, 3.4, -.7), w, 1.75, 1.55, 1.); hand(g, w, w - J['el' + q], V(-s * .55, 0, -1), s, .92, curl=.42, long=1.34, spread=1.25, bone='hand' + q); g.tint(w - V(0, 8, 0), (5, 5, 5), MUD, .72, .8).rough(.16, 3).done('clay', SK, per=14)
        a = J['an' + q]; g = Flesh(b, .72, 41 + s, 'foot' + q); g.path([a + V(0, 1.4, -.2), a + V(0, -1.0, 0), a + V(s * .5, -1.8, 3.6)], (2.2, 2.3, 1.9), 1.4); g.ell(a + V(0, -1.6, -1.8), (1.9, 1.7, 2.2), 1.2); g.ell(a + V(s * .6, -2.1, 5.0), (3.0, 1.3, 2.2), 1.2); [g.cone(a + V(s * (.6 + (i - 2) * 1.2), -2.3, 6.0), a + V(s * (.7 + (i - 2) * 1.45), -2.6, 8.9 - .5 * abs(i - 1)), (.95 if i else 1.15), (.62 if i else .8), .4) for i in range(5)]; g.tint(a + V(0, -3, 4), (5, 3.4, 8), MUD, .8, .7).rough(.14, 3).done('clay', SK, per=14)
    # the head: long, the brow heavy, the nose fallen in, and a jaw that the band no longer holds
    k = .73; h = Flesh(b, .72, 8, 'head'); h.frame((0, 67.4, 7.2), (12, 0, 4), k); b.bone('head', 'neck', h.w((0, -7, -3.4))); b.bone('jaw', 'head', h.w((0, -3.6, .4))); skull_(h, wide=.98, lump=0, brow=1.35)
    [h.path([(s * 6.4, -2.6, 1.4), (s * 6.0, -9.4, 2.4), (s * 3.2, -12.6, 6.0), (0, -13.0, 7.4)], (1.8, 1.9, 1.9, 2.1), 1.6, bone='jaw') for s in (-1, 1)]; h.ell((0, -8.9, 7.8), (3.9, 2.3, 4.2), .9, cut=True); h.tint((0, -8.9, 7.4), (4.5, 2.7, 4.4), (.07, .04, .04), 1., .25)
    h.path([(0, 2.4, 8.4), (0, -1.4, 10.2)], (1.1, 1.35), 1.4); h.ell((.5, -2.7, 10.4), (1.0, .8, 1.4), .5, cut=True); h.tint((.3, -2.6, 10), (1.5, 1.1, 2), (.12, .07, .06), .9, .4)
    for s in (-1, 1): h.ell((s * 3.5, 1.2, 8.8), (2.5, 1.9, 2.6), 1.2, cut=True); h.tint((s * 3.5, .9, 7.6), (3.4, 3.0, 4.4), (.12, .08, .08), .95, .45); h.ell((s * 6.4, -5.2, 5.4), (1.9, 2.6, 2.8), 1.6, cut=True); h.tint((s * 6.2, -5.2, 5), (3, 3.4, 3.4), (.36, .33, .26), .6, .7)
    n = 7; q = np.linspace(-.8, .8, n); row(h, [(3.5 * np.sin(a), -6.9, 5.6 + 3.6 * np.cos(a)) for a in q], np.array([(0, -1, .05)] * n), 1.5, .62, gum=False, miss=.25, rot_=.3); row(h, [(3.3 * np.sin(a), -11.0, 5.0 + 3.6 * np.cos(a)) for a in q], np.array([(0, 1, .05)] * n), 1.5, .60, bone='jaw', gum=False, miss=.3, rot_=.3)
    h.tint((0, 10, -4), (8, 4, 9), MUD, .5, .7); h.rough(.2, 4).done('clay', SK, per=14); [ball(b, h.w((s * 3.45, .8, 5.6)), 1.25 * k, 'head', 'clay', 9, 6, (1.1, .85, .8), tint=(.70, .70, .56) if s > 0 else (.36, .34, .28)) for s in (-1, 1)]
    # what's left of his hair, and the band the dead are given so that the mouth stays shut, slipped. Wax in the ears, under it
    g = np.random.default_rng(5)
    for a in np.radians([-150, -124, -98, -74, -52, 58, 80, 104, 130, 156, 180]): t = np.array([(0, 11.6, -2.0), (6.6 * np.sin(a), 9.4, -2.0 + 7.2 * np.cos(a)), (9.4 * np.sin(a), 2.0, -1.6 + 10.0 * np.cos(a)), (9.8 * np.sin(a) + g.normal(0, .8), -6 - g.uniform(0, 5), -1.6 + 10.2 * np.cos(a))]); b.tube([h.w(p) for p in bend(t, 7)], [(.5, .3), (1.5, .4), (1.9, .4), (1.8, .4), (1.5, .35), (1.0, .3), (.2, .15)], 'head', 'linen', 5, up=tuple(h.d((np.sin(a), .2, np.cos(a)))), uv=(1, 2), tint=(.17, .14, .11))
    P = [h.w((9.5 * np.sin(a), 1.4 + 12.4 * np.cos(a) - 3.4 * (np.cos(a) < -.2), -.4 + 4.4 * (np.cos(a) < 0) * -np.cos(a))) for a in np.linspace(0, 2 * np.pi, 21)]; b.tube(P, [(.45, 2.0)] * 21, ['head' if 6 > i or i > 14 else 'jaw' for i in range(21)], 'linen', 6, up=tuple(h.d((0, 0, 1))), uv=(1, 5), tint=(.66, .61, .50)); t = h.w((0, 13.8, 0)); [b.tube([t, t + V(s * 2.4, 1.0, .3), t + V(s * 4.2, -1.6, .8)], [(1.0, .7), (1.1, .4), (.5, .2)], 'head', 'linen', 5, up=(0, 0, 1), tint=(.6, .55, .45)) for s in (-1, 1)]
    # breeches gone at the knee, the winding sheet round the middle and over a shoulder, and what still holds on one arm
    for s, q in ((1, 'L'), (-1, 'R')):
        H, K, A = J['hip' + q], J['kn' + q], J['an' + q]; L = .62 if s > 0 else .30; b.tube([H + V(0, 2.4, 0), H + (K - H) * .3, H + (K - H) * .7, K, K + (A - K) * L * .5, K + (A - K) * L], [(4.6, 5.6), (4.7, 5.2), (4.1, 4.4), (3.7, 3.9), (3.8, 3.9), (4.3, 4.3)], ['hips', 'leg' + q, 'leg' + q, 'shin' + q, 'shin' + q, 'shin' + q], 'linen', 11, up=(0, 0, 1), uv=(3, 2), tint=[tuple(np.array(BRA) * z) for z in (.9, 1, 1, .9, .85, .7)])
    cape(b, [(38.4, 7.9, 6.9, -.2), (35.0, 9.2, 7.6, .2), (30.4, 10.6, 8.4, 0), (24.4, 11.4, 9.0, 0), (19.6, 11.8, 9.4, 0)], ['hips'] * 5, seed=12, tint=(.47, .43, .35), rep=4, fray=.09)
    b.loft([np.stack([np.sin(A) * w, 37.6 + dy + .8 * np.sin(A * 2 + 1), .1 + np.cos(A) * d], -1) for A in [np.radians(np.arange(16) * 22.5)] for dy, w, d in ((1.3, 7.8, 6.8), (1.0, 8.9, 7.9), (-1.0, 9.4, 8.2), (-1.4, 8.4, 7.2))], ['hips'] * 4, 'linen', uv=(5, 1), tint=(.50, .45, .36)); [b.tube([(-3.4, 37.2, 8.0), (-3.4 + d, 33.4, 9.2), (-3.4 + 1.6 * d, 27.6 + abs(d), 9.8)], [(1.2, .5), (1.3, .4), (1.0, .2)], 'hips', 'linen', 5, up=(0, 0, 1), tint=(.48, .43, .34)) for d in (-1.2, .9)]
    b.tube(bend([(-11.6, 56.4, -5.0), (-9.4, 57.0, 1.4), (-6.0, 51.2, 6.8), (0, 45.4, 7.6), (5.6, 39.8, 7.0), (8.8, 36.8, .8)], 12), [(3.4, .6)] * 12, ['chest'] * 9 + ['hips'] * 3, 'linen', 6, up=(.35, .3, .9), uv=(1, 5), tint=(.50, .45, .36)); b.tube(bend([(-11.6, 56.4, -5.0), (-6, 51.4, -10.6), (2, 43.4, -9.4), (7.6, 37.4, -5.0), (8.8, 36.8, .8)], 10), [(3.4, .6)] * 10, ['chest'] * 7 + ['hips'] * 3, 'linen', 6, up=(-.2, .3, -.9), uv=(1, 4), tint=(.45, .41, .33))
    e, w = J['elL'], J['wrL']; [b.tube([e + (w - e) * u - V(0, 1.5, 0), e + (w - e) * u, e + (w - e) * (u + .16)], [(2.7, 2.7), (3.0, 3.0), (2.5, 2.5)], 'foreL', 'linen', 8, up=(.2, 0, 1), uv=(2, 1), tint=(.56, .51, .41)) for u in (.24, .42, .60)]
    b.high = 31
    # ---- how he goes. The left leg's his good one; the right comes after
    FL, FR = (6.4, 3.4, 3.), (-7.4, 3.4, -5.); S = dict(hip=(0, 29.6, -1.4), hips=(6, 0, 0), chest=(20, 0, 3), neck=(12, 0, 0), head=(2, 0, 9), jaw=(4, 0, 0), L=FL, R=FR, tL=(.12, -.02, 1), tR=(-.62, -.02, .8), kL=(.1, 0, 1), kR=(-.4, 0, 1), aL=(.22, -1, .12), eL=(.05, -1, .30), aR=(-.20, -1, .02), eR=(-.02, -1, .18), handL=(-8, 0, 0), handR=(-14, 0, 0))
    HUNT = {**S, 'chest': (24, 0, 2), 'neck': (0, 0, 0), 'head': (-14, 0, 7), 'jaw': (12, 0, 0), 'aL': (.24, -.42, 1), 'eL': (-.10, .16, 1), 'aR': (-.34, -.92, .55), 'eR': (.12, -.50, 1), 'handL': (26, 0, 0), 'handR': (30, 0, 0)}
    LIE = {**S, 'hip': (0, 6.4, -14), 'hips': (84, 0, 4), 'chest': (4, 0, 0), 'neck': (-4, 0, 0), 'head': (-26, 28, 6), 'jaw': (8, 0, 0), 'L': (8.6, 3.0, -40), 'R': (-9.6, 3.0, -38), 'tL': (.35, -.55, -.8), 'tR': (-.6, -.5, -.7), 'kL': (.5, -1, .1), 'kR': (-.6, -1, .1), 'aL': (.62, -.24, 1), 'eL': (-.10, -.03, 1), 'aR': (-.8, -.22, .8), 'eR': (.18, -.03, 1), 'handL': (-4, 0, 0), 'handR': (-4, 0, 0)}
    KNEEL = {**S, 'hip': (0, 17.6, -5), 'hips': (6, 0, -3), 'chest': (24, 0, -4), 'neck': (16, 0, 0), 'head': (12, 0, -10), 'L': (6.4, 3.0, -16.5), 'R': (-7.0, 3.0, -17.5), 'tL': (.1, -.7, -.7), 'tR': (-.3, -.7, -.7), 'kL': (.15, -1, .8), 'kR': (-.25, -1, .8), 'aL': (.24, -1, .22), 'eL': (.0, -1, .12), 'aR': (-.24, -1, .20), 'eR': (.0, -1, .16)}
    ALLS = {**KNEEL, 'hip': (0, 18.4, -12), 'hips': (52, 0, 0), 'chest': (20, 0, 0), 'neck': (0, 0, 0), 'head': (4, 0, -12), 'L': (6.6, 3.0, -24), 'R': (-7.2, 3.0, -25), 'aL': (.32, -1, .46), 'eL': (-.06, -1, .16), 'aR': (-.34, -1, .34), 'eR': (.06, -1, .12), 'handL': (-60, 0, 0), 'handR': (-60, 0, 0)}
    def gait(P, D, sway, reach_=1.):
        """D: how far a round of it takes him. The good leg steps; the bad one's hauled after it, sole along the floor"""
        def foot(u, front, stay, lift): u %= 1; k = (u - stay) / (1 - stay); c = k * k * (3 - 2 * k) if k > 0 else 0; return (front - D * u, 0) if k <= 0 else (front - D * stay + D * stay * c, lift * np.sin(np.pi * k) ** 1.2)
        def f(t):
            zL, yL = foot(t, 10.5, .60, 4.6); zR, yR = foot(t + .46, -1., .44, .5); on = W(t, 1, .02); late = W(t, 1, -.08); pull = W(t, 1, -.22); q = {n: np.array(v, float) for n, v in P.items()}
            q['L'] = V(6.0, 3.4 + yL + 1.8 * sm(.44, .62, t % 1) * (1 - sm(.62, .84, t % 1)), zL); q['R'] = V(-7.6, 3.4 + yR, zR); q['tL'] = V(.12, .5 * np.sin(np.pi * np.clip((t % 1 - .62) / .38, 0, 1)) - .8 * sm(.46, .64, t % 1) * (1 - sm(.66, .82, t % 1)), 1)
            q['hip'] = q['hip'] + V(2.6 * on * sway, -1.5 + 1.2 * W(t, 2, -.10), 1.6 * W(t, 2, .1)); q['hips'] = q['hips'] + V(0, 7 * late, -4.5 * on) * sway; q['chest'] = q['chest'] + V(3.5 * W(t, 2, -.05), -9 * late, 8.5 * late) * sway; q['neck'] = q['neck'] + V(2 * W(t, 2, -.15), 0, 0); q['head'] = q['head'] + V(4 * W(t, 2, -.22), 0, -10 * pull) * sway
            q['aL'] = q['aL'] + V(.05 * late, .10 * W(t, 2, -.2), .20 * W(t, 1, .42)); q['eL'] = q['eL'] + V(.10 * pull, .14 * W(t, 2, -.28), 0); q['aR'] = q['aR'] + V(.05 * late, 0, .24 * W(t, 1, -.06)); q['eR'] = q['eR'] + V(.05 * pull, 0, .26 * W(t, 1, -.16)); q['handL'] = q['handL'] + V(9 * W(t, 2, -.36), 0, 0); q['handR'] = q['handR'] + V(9 * W(t, 1, -.3), 0, 0); q['jaw'] = q['jaw'] + V(3 + 3 * W(t, 2, -.2), 0, 0)
            return K1({n: v for n, v in q.items()})
        return f
    K1 = lambda q: keyed(b, [(0, q), (1, q)])(0)
    breath = lambda P: (lambda t: K1({**P, 'hip': V(*P['hip']) + V(1.7 * W(t), .35 * W(t, 2), .8 * W(t, 1, .2)), 'hips': V(*P['hips']) + V(0, 0, -2.4 * W(t)), 'chest': V(*P['chest']) + V(2.2 * W(t, 2), 3 * W(t, 1, .1), 4.4 * W(t, 1, -.06)), 'head': V(*P['head']) + V(3 * W(t, 2, -.14), 5 * W(t, 1, .3), 9 * W(t, 1, -.16)), 'aL': V(*P['aL']) + V(.06 * W(t, 1, -.1), 0, .10 * W(t, 1, -.2)), 'aR': V(*P['aR']) + V(.06 * W(t, 1, -.1), 0, -.10 * W(t, 1, -.24)), 'handL': V(*P['handL']) + V(6 * W(t, 2, -.3), 0, 0), 'handR': V(*P['handR']) + V(-6 * W(t, 2, -.3), 0, 0), 'jaw': V(*P['jaw']) + V(3 * W(t, 2), 0, 0)}))
    shudder = lambda a, z, k: (lambda t: (lambda e: {'head': (0, 0, 7 * k * e * W(t, 9)), 'chest': (0, 3 * k * e * W(t, 7, .2), 0)})(float(sm(a, a + .08, t) * (1 - sm(z - .1, z, t)))))
    # he sees. First the head, then what hangs from it
    notice = keyed(b, [(0, S), (.22, dict(head=(16, 0, 16), chest=(27, 0, 5), hip=(0, 28.6, -1.8))), (.46, dict(neck=(-6, 0, 0), head=(-26, 0, -5), jaw=(30, 0, 0), chest=(10, 0, -2), hip=(0, 30.2, -2.6), aL=(.5, -1, -.1), aR=(-.5, -1, -.1), eL=(.2, -1, .4), eR=(-.2, -1, .4))), (.72, dict(head=(-22, 0, 4), jaw=(26, 0, 0), aL=(.36, -.7, .7))), (1, HUNT)], over=shudder(.42, .86, .8))
    # with his whole weight: he sinks back over the good leg, and lets himself go. Where he lands he lies
    WOUND = dict(hip=(1.2, 23.4, -8.4), hips=(-2, 0, 4), chest=(6, -10, -4), neck=(-8, 0, 0), head=(-20, 8, 8), jaw=(30, 0, 0), aL=(.56, .10, -.5), eL=(.10, 1, .30), aR=(-.72, -.30, -.7), eR=(-.10, .72, .5), handL=(-24, 0, 0), handR=(-20, 0, 0)); wind = keyed(b, [(0, HUNT), (.55, {**WOUND, 'hip': (1.0, 24.6, -7.4)}), (.82, WOUND), (1, {**WOUND, 'hip': (1.0, 23.8, -6.6), 'chest': (10, -8, -3)})], over=shudder(.35, 1.05, .5))
    lunge = keyed(b, [(0, {**HUNT, **WOUND, 'hip': (1.0, 23.8, -6.6), 'chest': (10, -8, -3)}), (.16, dict(hip=(0, 28.5, 3), hips=(34, 0, 0), chest=(16, 0, 0), neck=(-12, 0, 0), head=(-28, 0, 0), jaw=(36, 0, 0), L=(6.4, 6.0, -12), R=(-7.4, 4.0, -18), tL=(.1, -.8, .5), tR=(-.4, -.8, .4), aL=(.34, .30, 1), eL=(-.05, .20, 1), aR=(-.34, .16, 1), eR=(.05, .10, 1), handL=(-22, 0, 0), handR=(-22, 0, 0))), (.32, dict(hip=(0, 20.4, -5), hips=(66, 0, 0), chest=(8, 0, 0), L=(7.4, 9.0, -30), R=(-8.4, 7.0, -30), tL=(.2, -.9, -.4), tR=(-.4, -.9, -.4), kL=(.4, -1, .3), kR=(-.5, -1, .3), aL=(.36, .05, 1), aR=(-.40, .0, 1), eL=(-.05, -.1, 1), eR=(.05, -.12, 1))), (.44, {**LIE, 'hip': (0, 6.2, -14), 'hips': (87, 0, 0), 'head': (-20, 4, 0), 'L': (8.4, 7.5, -40), 'R': (-9.4, 6.0, -39)}), (.54, dict(hip=(0, 8.2, -14), hips=(82, 0, 2), chest=(8, 0, 0), head=(-30, 10, 3))), (.66, dict(hip=(0, 6.4, -14), hips=(85, 0, 4), L=(8.6, 3.0, -40), R=(-9.6, 3.0, -38), head=(-20, 24, 5))), (1, LIE)])
    down = lambda t: K1({**LIE, 'head': V(*LIE['head']) + V(5 * W(t, 1), 4 * W(t, 2, .1), 0), 'chest': V(*LIE['chest']) + V(1.4 * W(t, 2), 0, 2.4 * W(t)), 'handL': V(-6 + 12 * W(t, 2), 0, 0), 'handR': V(-6 + 12 * W(t, 2, .4), 0, 0), 'eL': V(*LIE['eL']) + V(.10 * W(t, 1, .2), 0, 0), 'eR': V(*LIE['eR']) + V(.10 * W(t, 1, .6), 0, 0), 'jaw': V(12 + 8 * W(t, 2), 0, 0)})
    getup = keyed(b, [(0, LIE), (.14, dict(hips=(80, 0, -2), chest=(-8, 0, 3), head=(-10, 6, -8), aL=(.75, -.75, .35), eL=(-.1, -.9, .5), aR=(-.75, -.7, .30), eR=(.1, -.9, .5), handL=(-50, 0, 0), handR=(-50, 0, 0), hip=(0, 7.6, -15))), (.38, ALLS), (.50, dict(chest=(24, 0, 5), head=(12, 0, -16))), (.68, dict(hip=(1, 19.5, -8), hips=(34, 0, -5), chest=(26, 0, 4), L=(7.4, 3.4, 4.5), tL=(.15, -.02, 1), kL=(.25, 0, 1), aL=(.16, -.8, .7), eL=(-.2, -1, .1), aR=(-.4, -1, .1), handR=(-20, 0, 0), handL=(0, 0, 0))), (.86, {**S, 'hip': (1.6, 27.4, -1.5), 'hips': (14, 0, -4), 'chest': (30, 0, 7), 'head': (12, 0, 14), 'R': (-7.4, 3.4, -9)}), (1, HUNT)])
    # near by: the long arm comes round from behind him, and takes him with it
    DRAWN = dict(hip=(-2.0, 27.4, -3.4), hips=(4, -18, 3), chest=(16, -34, 8), neck=(0, 14, 0), head=(-12, 24, 4), jaw=(24, 0, 0), aR=(-.90, -.16, -.72), eR=(-.55, .10, -.85), handR=(-26, 0, 0), aL=(.95, -.42, .42), eL=(.25, .30, 1)); draw = keyed(b, [(0, HUNT), (.62, DRAWN), (1, {**DRAWN, 'chest': (15, -39, 9), 'aR': (-.80, -.06, -.90), 'eR': (-.40, .16, -.95)})])
    swipe = keyed(b, [(0, {**HUNT, **DRAWN, 'chest': (15, -39, 9), 'aR': (-.80, -.06, -.90), 'eR': (-.40, .16, -.95)}), (.10, dict(hips=(8, 4, 0), chest=(22, -14, 2), aR=(-1, -.12, .10), eR=(-.96, -.06, -.40), hip=(0, 27, 0))), (.20, dict(hips=(12, 16, -2), chest=(26, 20, -4), neck=(0, 0, 0), head=(-10, -8, 0), aR=(-.42, -.30, 1), eR=(-.12, -.22, 1), hip=(2.4, 26, 3.4), R=(-7.0, 4.4, 1), handR=(-10, 0, 0))), (.32, dict(hips=(14, 28, -4), chest=(30, 38, -8), head=(-4, -30, 6), jaw=(16, 0, 0), aR=(.50, -.52, .80), eR=(.90, -.40, .40), aL=(.80, -.7, -.5), eL=(.5, -1, -.1), hip=(4.4, 25.2, 5.0), R=(-5.4, 3.4, 8), tR=(-.3, -.02, 1), handR=(16, 0, 0))), (.52, dict(chest=(36, 40, -12), head=(8, -22, 12), aR=(.42, -.9, .45), eR=(.55, -.85, .30), hip=(4.6, 24.2, 4.6))), (.78, dict(hips=(10, 10, -2), chest=(30, 10, 4), head=(6, 0, 10), aR=(-.12, -1, .28), eR=(-.02, -1, .3), aL=(.26, -.9, .5), eL=(0, -.6, .9), hip=(1.4, 27.4, .6), R=(-6.6, 4.2, 1.4))), (1, HUNT)])
    # thrown out of it: by a shield, or a stone in the face
    reel = keyed(b, [(0, HUNT), (.14, dict(hip=(0, 28.4, -8), hips=(-12, 8, 3), chest=(-10, 12, 6), neck=(-14, 0, 0), head=(-26, 14, 12), jaw=(30, 0, 0), aL=(.9, .05, .5), eL=(.6, .7, .3), aR=(-.95, -.10, .25), eR=(-.7, .5, .3), handL=(-20, 0, 0), handR=(-20, 0, 0), L=(6.4, 4.6, 5))), (.34, dict(hip=(-1.6, 25.6, -12), hips=(-6, 4, -4), chest=(4, 4, -9), head=(-4, 4, -16), R=(-9.0, 3.4, -21), aL=(.95, -.3, .3), aR=(-.95, -.45, -.1), eL=(.5, .1, .6), eR=(-.5, .0, .6))), (.60, dict(hip=(0, 25.8, -9), hips=(8, 0, 2), chest=(32, -4, 7), neck=(12, 0, 0), head=(14, 0, 14), jaw=(10, 0, 0), aL=(.4, -1, .35), aR=(-.4, -1, .25), eL=(0, -1, .4), eR=(0, -1, .4), L=(6.4, 3.4, -4))), (.82, dict(hip=(0, 28, -5), chest=(26, 0, -3), head=(2, 0, -6), R=(-7.6, 4.2, -9))), (1, HUNT)])
    # the knees first. He stays up on those for a moment; then all of him, on his face
    die = keyed(b, [(0, HUNT), (.10, dict(hip=(0, 28.6, -6), hips=(-10, 0, -4), chest=(-8, 6, -6), neck=(-10, 0, 0), head=(-24, 0, -10), jaw=(32, 0, 0), aL=(.7, -.6, .5), aR=(-.7, -.6, .3))), (.24, dict(hip=(0, 24, -5), hips=(4, 0, 0), chest=(18, 0, 3), head=(4, 0, 8), L=(6.4, 3.4, -6), R=(-7.2, 3.4, -10))), (.36, {**KNEEL, 'hip': (0, 16.8, -5), 'chest': (32, 0, 4), 'head': (22, 0, 10), 'jaw': (14, 0, 0)}), (.46, {**KNEEL, 'hip': (0, 17.8, -5.4), 'chest': (16, 0, -3), 'head': (-4, 0, -8)}), (.60, {**KNEEL, 'chest': (20, 0, 5), 'hips': (10, 0, 4)}), (.74, {**LIE, 'hip': (0, 14.5, -6), 'hips': (48, 0, 5), 'chest': (10, 0, 0), 'head': (-4, 0, 6), 'L': (7.2, 3.0, -24), 'R': (-8.0, 3.0, -24), 'aL': (.35, -1, .1), 'eL': (.1, -1, .2), 'aR': (-.4, -1, 0), 'eR': (-.1, -1, .2), 'handL': (0, 0, 0)}), (.83, {**LIE, 'hip': (0, 6.4, -12), 'hips': (87, 0, 2), 'head': (-12, 30, 0), 'aL': (.8, -.2, .3), 'eL': (.3, -.06, 1), 'aR': (-.95, -.2, -.3), 'eR': (-.4, -.05, -.9)}), (.89, dict(hip=(0, 7.8, -12), hips=(83, 0, 3), head=(-18, 40, 0))), (1, dict(hip=(0, 6.2, -12), hips=(86, 0, 3), chest=(3, 0, 0), head=(-10, 48, 4), jaw=(14, 0, 0)))])
    ends = keyed(b, [(0, LIE), (.22, dict(chest=(-14, 0, 5), head=(-34, 10, -8), jaw=(30, 0, 0), aL=(.5, .10, 1), eL=(-.1, .30, 1))), (.52, dict(chest=(4, 0, 0), head=(-10, 44, 4), aL=(.7, -.24, .9), eL=(.05, -.03, 1))), (.62, dict(chest=(0, 0, 0), head=(-14, 46, 4))), (1, dict(chest=(4, 0, 0), head=(-9, 48, 4), jaw=(14, 0, 0)))])
    b.anims.update(idle=(72, breath(S)), pace=(32, gait(S, 32., .8)), notice=(26, notice), walk=(24, gait(HUNT, 40., 1.)), wind=(17, wind), lunge=(24, lunge), down=(30, down), getup=(34, getup), draw=(15, draw), swipe=(26, swipe), reel=(24, reel), die=(46, die), ends=(24, ends)); b.finish(); b.anims.update({n: (k, grounded(b, f)) for n, (k, f) in b.anims.items()}); return b
# ---------------------------------------------------------------- the one who plays
MOTLEY, OTHER = (.50, .20, .15), (.50, .42, .20)
@named('piper')
def _():
    b = start('The Piper'); T = 1.; J = joints(b, hips=(0, 45, -1), chest=(0, 53, -2.4), neck=(0, 75, 3.4), shL=(8.8, 73.4, .2), elL=(15.6, 61.4, 6.4), wrL=(7.4, 74.2, 17.4), hipL=(3.8, 44, -.6), knL=(5.4, 24.4, 3.0), anL=(4.6, 4.2, -.4)); SK = (.66, .56, .40); DRY = (.38, .28, .19); b.high = 45
    f = Flesh(b, 1.3, 5, 'chest'); ribs(f, (0, 63.4, -1.4), 6.6, 10.4, 4.6, 6, r=.6); f.ell((0, 72.6, -1.6), (8.8, 3.6, 4.4), 3); f.cone((0, 56, -2.2), (0, 45, -1), 3.2, 4.8, 3, bone='hips'); [f.cone(J['sh' + q], J['el' + q], 1.9, 1.35, 1.4, bone='arm' + q) for q in 'LR']; [f.path([J['el' + q], J['wr' + q]], (1.55, 1.05), 1.2, bone='fore' + q) for q in 'LR']; [f.ell(J['el' + q], 1.9, .8, bone='fore' + q) for q in 'LR']; [leg_(f, J['hip' + q], J['kn' + q], J['an' + q], .92, ('leg' + q, 'shin' + q), 0) for q in 'LR']; f.path([(0, 73, -.4), (0, 79, 5.4)], (2.3, 1.9), 2, bone='neck'); f.rough(.25, 5).done('clay', SK, per=16)
    # shoes with long points, one of them broken off
    for q, s in (('L', 1), ('R', -1)): a = J['an' + q]; b.bone('foot' + q, 'shin' + q, a); P = [a + V(0, 1.6, -2.2), a + V(0, -1.2, 1), a + V(0, -2.4, 6), a + V(0, -2.6, 11), a + V(0, 1.0, 15.5 if s > 0 else 12.6), *([a + V(0, 4.6, 15)] if s > 0 else [])]; b.tube(P, [(2.6, 2.7), (2.7, 2.6), (2.4, 1.6), (1.5, 1.0), (.8, .6) if s > 0 else (.9, .3), *([(.2, .2)] if s > 0 else [])], 'foot' + q, 'sack', 8, up=(1, 0, 0), tint=(.30, .22, .15), caps=('sack', 'sack'))
    # a head that has dried. Coins on the eyes, as was done for those one was fond of
    k = .60; h = Flesh(b, .66, 9, 'head'); h.frame((0, 86.4, 10.2), (4, 0, 0), k); b.bone('head', 'neck', h.w((0, -9, -4))); skull_(h, long=1.14, wide=.86, lump=0, brow=.8); h.path([(0, -8, 4), (0, -13.4, 6.4)], (3.4, 2.0), 2.4); [h.path([(s * 5.4, -3, 3), (s * 3.6, -10, 4.6), (0, -13.2, 6.4)], (1.4, 1.2, 1.4), 1.6) for s in (-1, 1)]; h.path([(0, 2.8, 8.0), (0, -1.4, 11.2), (0, -4.4, 12.2)], (1.0, 1.2, 1.25), 1.2); [h.ell((s * 4.3, -7.0, 6.2), (1.5, 2.6, 2.4), 1.4, cut=True) for s in (-1, 1)]
    h.path([(-.9, -9.0, 9.3), (.9, -9.0, 9.3)], 1.5, 1); h.ell((0, -9.0, 11.0), (1.0, .8, 1.2), .4, cut=True); h.tint((0, -9, 10), (1.9, 1.4, 2), (.22, .13, .11), .9, .4)
    for s in (-1, 1): h.ell((s * 3.3, .9, 8.4), (2.5, 2.4, 2.2), 1, cut=True); h.tint((s * 3.3, .9, 7.5), (3.4, 3.4, 4), (.17, .11, .09), .9, .4); h.path([(s * 5.6, -4.4, 5), (s * 3.4, -9.4, 7.6)], .3, .5, cut=True)
    folds(h, 6.6, 3, 5, 7.2, .45); h.tint((0, -11, 5), (5, 5, 5), DRY, .6, .7); h.rough(.2, 4).done('clay', SK, per=13)
    [lathe(b, h.w((s * 3.2, .8, 7.1)), [(.05, .30), (1.15, .30), (1.45, .22), (1.5, 0), (1.35, -.2)], 'head', 'brass', 12, axis=h.d((s * .16, .02, 1)), tint=(.78, .72, .56)) for s in (-1, 1)]; [orb(b, h.w((s * 3.2, .8, 7.45)), .42, 'head', 'black', h.d((s * .16, .02, 1)), 7, .3) for s in ()]
    mane(b, h.w((0, 4, -2)), (4.7, 5.6, 5.6), 13, 'head', 15, 78, 282, 2.6, seed=6, top=.5, tint=(1.9, 1.7, 1.4))
    # the cap: a tall one, gone soft, a feather in the band that broke long ago
    C = lambda q, y, r, z, x=0: np.array([h.w((x + r * np.sin(a) * .93, y, z + r * np.cos(a) * 1.06)) for a in np.linspace(0, 2 * np.pi, 12, endpoint=False)]); b.loft([C(0, 6.2, 9.6, -2), C(0, 8.2, 9.9, -2), C(0, 13, 8.6, -3), C(0, 19, 6.6, -5, .8), C(0, 25, 4.6, -9.5, 1.8), C(0, 28, 2.6, -15, 2.8), C(0, 26.4, .4, -20, 3.2)], 'head', 'sack', (3, 3), tint=[(.30, .13, .10), MOTLEY, MOTLEY, tuple(np.array(MOTLEY) * .9), tuple(np.array(MOTLEY) * .8), tuple(np.array(MOTLEY) * .7), (.3, .12, .1)], caps=('dark', None)); b.loft([C(0, 6.0, 9.9, -2), C(0, 6.2, 10.6, -2), C(0, 8.8, 10.7, -2), C(0, 9.2, 9.6, -2)], 'head', 'sack', (4, .5), tint=tuple(np.array(OTHER) * .75))
    a = h.w((-9.4, 8, 1)); q = [a, a + V(-2.0, 6, -1.5), a + V(-2.8, 11.6, -4.0)]; b.tube(q, [.34, .28, .24], 'head', 'fang', 4, up=(1, 0, 0), tint=(.8, .74, .6)); b.card((a + V(-1.4, 3.2, -1.2)), (.6, 0, 5.4), (-1.4, 7.4, -2.4), 'head', 'rag', tint=(.62, .58, .50)); e = q[-1]; b.tube([e, e + V(-3.0, -1.6, -2.4), e + V(-5.2, -5.6, -4.0)], [.26, .2, .1], 'head', 'fang', 4, up=(1, 0, 0), tint=(.8, .74, .6)); b.card(e + V(-4.6, -5.2, -3.6), (0, 0, 4.6), (4.2, 4.8, 3.0), 'head', 'rag', ((0, 0), (1, 0), (1, 1), (0, 1)), tint=(.62, .58, .50))
    # the livery: quartered once, red and yellow; points along its edge, and what bells are left
    n = 16; A = 2 * np.pi * np.arange(n) / n; R = []; rg = [(76, 4.6, 4.0, 1.6), (74.4, 9.6, 5.0, .2), (69, 9.2, 6.4, -.6), (61, 7.6, 6.2, -1), (53, 6.2, 5.2, -1.4), (50, 6.4, 5.4, -1.2), (43, 7.6, 6.6, -.8), (35, 9.2, 7.6, -.4)]
    for i, (y, w, d, z) in enumerate(rg): last = i == len(rg) - 1; yy = np.full(n, float(y)) - (np.arange(n) % 2 * 6.5 if last else 0); g = 1 + (.05 * np.sin(A * 4) if i > 4 else 0); R.append(np.stack([np.sin(A) * w * g, yy, z + np.cos(A) * d * g], -1))
    b.pic('motley_a', b.pics['sack']['a'] * np.array(MOTLEY + (1,))[:b.pics['sack']['a'].shape[2]], two=True); b.pic('motley_b', b.pics['sack']['a'] * np.array(OTHER + (1,))[:b.pics['sack']['a'].shape[2]], two=True); b.loft(R, ['chest'] * 5 + ['hips'] * 3, lambda i, k: 'motley_a' if ((k % n) < n // 2) != (i >= 4) else 'motley_b', uv=(4, 3), tint=[.7, 1.1, 1.05, .95, .8, .9, .9, .7]); hoop(b, (0, 51.4, -1.3), 6.2, .8, 'hips', 'sack', (0, 1, 0), 12, (1.06, .88), 4, (.22, .16, .11))
    for i in range(1, n, 2):
        if i in (5, 11): continue
        ball(b, R[-1][i] + V(0, -1.2, 0), 1.0, 'hips', 'brass', 6, 4, tint=(.72, .62, .46))
    for q, s in (('L', 1), ('R', -1)): sh, el, wr = J['sh' + q], J['el' + q], J['wr' + q]; m = 'motley_b' if s > 0 else 'motley_a'; b.tube([sh + V(-s * .5, .8, 0), (sh * .6 + el * .4), el], [2.9, 3.0, 2.5], 'arm' + q, m, 8, up=(0, 0, 1), uv=(2, 1)); d = wr - el; b.tube([el, el + d * .35, el + d * .72], [2.4, 2.9, 4.2], 'fore' + q, m, 8, up=(0, 1, 0), uv=(2, 1), tint=[1, .95, .7]); kn, hp, an = J['kn' + q], J['hip' + q], J['an' + q]; b.tube([hp, hp * .5 + kn * .5, kn], [3.4, 2.8, 2.2], 'leg' + q, 'motley_a' if s > 0 else 'motley_b', 8, up=(0, 0, 1), uv=(2, 2), tint=.8); b.tube([kn, kn * .6 + an * .4 - V(0, 0, .8), an], [2.25, 2.3, 1.7], 'shin' + q, 'motley_a' if s > 0 else 'motley_b', 8, up=(0, 0, 1), uv=(2, 2), tint=[.8, .75, .6])
    # and what he plays on. It isn't his
    b.bone('pipe', 'handR', J['wrR'] + V(1.5, 1, 1)); O = h.w((0, -9.2, 11.4)); M = O + V(0, -2.2, 2.6); g = Flesh(b, .62, 3, 'pipe'); g.ell(M, (4.4, 2.5, 2.3), 1.4); g.path([M + V(0, .6, -.8), O + V(0, 0, 0)], (1.1, .7), .8); g.done('clay', (.30, .42, .74), per=12); [ball(b, M + V(x, 2.25 - .06 * x * x, .5), .36, 'pipe', 'dark', 5, 3) for x in (-2.6, -1.1, 1.1, 2.6)]
    for q, s in (('L', 1), ('R', -1)):
        w = J['wr' + q]; d = nrm(M + V(s * 3.0, -.6, .4) - w); g = Flesh(b, .72, 7, 'hand' + q); hand(g, w, d, nrm(V(-s * .2, .75, -.5) - d * (V(-s * .2, .75, -.5) @ d)), s, .74, curl=.62, long=1.45, bone='hand' + q, thumb=True); g.done('clay', SK, per=14)
    low = {'armL': (34, 0, 16), 'armR': (34, 0, -16), 'foreL': (62, 0, 0), 'foreR': (62, 0, 0)}; beat = lambda t, k=2: np.sin(2 * np.pi * k * t) ** 2
    def play_(t): return {'root': (0, 5 * W(t), 0), 'hips': (0, 7 * W(t), 4 * W(t)), 'chest': (4 + 4 * W(t, 2), 5 * W(t, 1, .1), -5 * W(t, 1, .05)), 'neck': (3 * W(t, 2, .1), 0, 0), 'head': (3 * W(t, 2, .15), 6 * W(t, 1, .2), 5 * W(t, 1, .3)), 'handL': (4 * W(t, 6), 3 * W(t, 4), 0), 'handR': (4 * W(t, 6, .3), 3 * W(t, 4, .5), 0), 'legL': (-7 - 6 * W(t), 0, -4 * W(t)), 'shinL': (14 + 10 * W(t), 0, 0), 'legR': (-5 + 6 * W(t), 0, -4 * W(t)), 'shinR': (12 - 10 * W(t), 0, 0), 'footL': (-7 - 16 * beat(t, 2) * (W(t) > 0), 0, 0), 'footR': (-7 - 16 * beat(t, 2) * (W(t) < 0), 0, 0)}, (2.4 * W(t), -1.2 + 1.0 * beat(t, 1), 0)
    def prance(t): s = step(t, 38, knee=1.7); return add(s, {'hips': (0, 8 * W(t), 3 * W(t)), 'chest': (10 + 4 * W(t, 2), -7 * W(t), -4 * W(t)), 'head': (-6 + 4 * W(t, 2, .2), 0, 6 * W(t, 1, .2)), 'handL': (4 * W(t, 4), 0, 0), 'handR': (4 * W(t, 4, .3), 0, 0), 'footL': (16 * max(0, W(t, 1, .3)), 0, 0), 'footR': (16 * max(0, W(t, 1, .8)), 0, 0)}), (0, 5.5 * abs(W(t, 1, .25)) - 2, 0)
    def gasp(t): u = W(t, 2); return {'hips': (26, 0, 0), 'chest': (24 + 9 * u, 0, 1.5 * W(t)), 'neck': (-10, 0, 0), 'head': (-16 - 6 * u, 7 * W(t), 0), 'armL': (12 - 5 * u, 0, 16), 'armR': (36 - 5 * u, 0, -20), 'foreL': (78, -8, 0), 'foreR': (62, 0, 0), 'handR': (24, 0, 0), 'handL': (20, 0, 0), 'legL': (-44, 14, 0), 'legR': (-40, -14, 0), 'shinL': (50, 0, 0), 'shinR': (46, 0, 0), 'footL': (-6, 0, 0), 'footR': (-6, 0, 0)}, (0, -5.2 + .7 * u, -5)
    def st(t): w = hold(t, .02, .36, .42, .50); k = sm(.42, .50, t) * (1 - sm(.64, 1., t)); m = max(w, k); return {'hips': (-6 * w + 4 * k, 0, 0), 'chest': (8 * w - 18 * k, 0, 0), 'head': (10 * w + 8 * k, 0, 0), 'legR': (-62 * w - 86 * k, 0, 0), 'shinR': (104 * w + 6 * k, 0, 0), 'footR': (14 * w - 24 * k, 0, 0), 'legL': (4 * m, 0, 0), 'shinL': (8 * w, 0, 0)}, (0, -1.5 * w, -2 * w + 9 * k)
    def die(t): p = gasp(0.); d = ({'hips': (8, 0, 0), 'chest': (60, 0, 8), 'neck': (22, 0, 0), 'head': (30, 0, 16), 'armL': (40, 0, 26), 'armR': (30, 0, -30), 'foreL': (70, 0, 0), 'foreR': (66, 0, 0), 'handR': (30, 0, 0), 'legL': (-118, 20, 0), 'legR': (-112, -20, 0), 'shinL': (134, 0, 0), 'shinR': (130, 0, 0), 'footL': (40, 0, 0), 'footR': (40, 0, 0)}, (0, -34, -6)); return mix(p, d, lambda n: float(sm(.05 + (.25 if n in ('chest', 'neck', 'head') else 0), .55 + (.35 if n in ('chest', 'neck', 'head') else 0), t)))
    def hit(t): p = play_(0.); a = ({**gasp(0.)[0], 'chest': (-22, 12, 0), 'hips': (-8, 0, 0), 'head': (-24, 10, 0), 'armL': (-10, 0, 40), 'armR': (16, 0, -46)}, (0, -2, -6)); return mix(mix(p, a, float(sm(0, .25, t))), gasp(0.), float(sm(.5, 1., t)))
    b.anims.update(idle=(48, play_), walk=(18, prance), gasp=(30, gasp), strike=(30, st), struck=(18, hit), die=(44, die)); return b.finish()
# ---------------------------------------------------------------- into files
def made(n):
    """its file, made anew only if what it's made of changed"""
    h = hashlib.sha1(open(__file__, 'rb').read()).hexdigest()[:12]; p = os.path.join(KEEP, f'dead_{n}_{h}.glb')
    if not os.path.exists(p): os.makedirs(KEEP, exist_ok=True); [os.remove(o) for o in glob.glob(os.path.join(KEEP, f'dead_{n}_*.glb'))]; b = F[n](); glb.write(b, p, SPLIT if 'strike' in b.anims else None, n); print(b.about(), flush=True)
    return p
def into(world):
    for n in F: d = open(made(n), 'rb').read(); q = os.path.join(world, 'models', n + '.glb'); os.makedirs(os.path.dirname(q), exist_ok=True); (not os.path.exists(q) or open(q, 'rb').read() != d) and open(q, 'wb').write(d)
def shot(a_):
    n, only = a_; b = F[n](); W_, H_ = 300, 280; s = []; M = [(a, t) for a in b.anims for t in {'idle': (0., .3), 'strike': (.36, .52), 'fall': (.25, .5), 'rise': (.2, .4, .6), 'getup': (.2, .5, .7), 'walk': (.1, .35, .6, .85), 'pace': (.1, .6), 'notice': (.22, .5, .8), 'wind': (.5, 1.), 'lunge': (.16, .32, .44, .6), 'down': (0.,), 'getup': (.14, .4, .68, .86), 'draw': (1.,), 'swipe': (.1, .2, .32, .55, .8), 'reel': (.14, .34, .6), 'die': (.1, .25, .4, .74, 1.), 'ends': (.22, 1.)}.get(a, (.25,)) if not only or a in only]
    for a, t in M:
        q = b.move(a, t); low = min(x['P'][:, 1].min() for x in q); (low < -1.5 or low > 1.2) and print(n, a, t, 'lowest', round(float(low), 1), flush=True); s += [framed(q, turn, W_, H_, 1, high=.20) for turn in ((25, 200) if (a, t) == ('idle', 0.) else (40,))]
    return n, [np.asarray(x.convert('RGB').resize((W_, H_))) for x in s]
if __name__ == '__main__':
    from concurrent.futures import ProcessPoolExecutor
    a = sys.argv[1:]
    if a[0] == 'look':
        names = [x for x in a[2:] if x in F] or list(F); only = [x for x in a[2:] if x not in F]
        with ProcessPoolExecutor(4) as ex: R = list(ex.map(shot, [(n, only) for n in names]))
        rows = [r[i:i + 6] for _, r in R for i in range(0, len(r), 6)]; im = Image.new('RGB', (300 * max(map(len, rows)), 280 * len(rows))); [im.paste(Image.fromarray(x), (300 * j, 280 * i)) for i, r in enumerate(rows) for j, x in enumerate(r)]; im.save(a[1])
    elif a[0] == 'faces':
        out = []
        for n in a[2:] or F:
            b = F[n](); q = b.move('idle', 0.); h = b.matrices(*b.anims['idle'][1](0.))['head'][1]; import view; Q = place(q, (-h[0], 0, -h[2]), 0); out += [np.asarray(image(view.draw(place(Q, turn=t), (0, h[1] + 4, 46), (0, h[1] + 3, 0), 360, 320, 30))) for t in (20, 75)]
        sheet([Image.fromarray(np.asarray(x)[..., :3]) for x in out], 4).save(a[1])
    else: into(a[0])
