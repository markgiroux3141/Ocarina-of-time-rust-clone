"""The ground and the rock as they came out: where the floor is, where a wall stands."""
import hashlib, os
from where import KEEP, src
from shape import *
from rays import Rays
SMALL = 13000                    # triangles for the hollows
_G = {}
def ground():
    """the hollows and the plain round them, worked out once: ((points, corners), (points, corners))"""
    if not _G:
        f = os.path.join(KEEP, 'rock_' + hashlib.sha1(src('shape.py', 'carve.py') + repr(SMALL).encode()).hexdigest()[:14] + '.npz')
        if not os.path.exists(f):
            [os.remove(os.path.join(KEEP, o)) for o in os.listdir(KEEP) if o.startswith('rock_')]; V, F = make(SMALL); V2, F2 = plain([V[l] for l in rims(V, F)]); np.savez(f, V=V, F=F, V2=V2, F2=F2)
        d = np.load(f); _G.update(pit=(d['V'], d['F']), plain=(d['V2'], d['F2'])); _G['rays'] = Rays(np.concatenate([d['V'][d['F']], d['V2'][d['F2']]]))
    return _G['pit'], _G['plain']
def sky_(x, z):
    """from how high one looks down for the ground at the bottom: under the arches' roofs, but over the howe's hill"""
    return np.where(lobe_d('howe', np.asarray(x, float), np.asarray(z, float)) > 60, 1300., 150.)
def height(x, z, y=None):
    """the floor under that height; left out: the ground at the bottom"""
    ground(); y = sky_(x, z) if y is None else y; x, z = np.broadcast_arrays(np.asarray(x, float), np.asarray(z, float)); h = np.broadcast_to(np.asarray(y, float), x.shape); return (h.ravel() - _G['rays'].far(np.stack([x.ravel(), h.ravel(), z.ravel()], 1), [0, -1., 0], 9000.)).reshape(x.shape)
def top(x, z): return height(x, z, 3600.)
def face(n, p, y):
    """how far from the middle of a hollow its wall is there"""
    ground(); c = LOBES[n]; p, y = np.broadcast_arrays(np.atleast_1d(np.asarray(p, float)), np.atleast_1d(np.asarray(y, float))); d = at(p, 1.); return _G['rays'].far(np.stack([0 * y + c[0], y, 0 * y + c[1]], 1), d, 3000.)
def front(n, p, lo, hi): return float(face(n, p, np.linspace(lo + 4, hi - 4, 12)).min())
def mid(n): return np.array([LOBES[n][0], 0., LOBES[n][1]])
def stand(n, k, off=0., up=0.):
    """on a ledge, on what's really there"""
    q = on(n, k, off); q[1] = float(height(q[0], q[2], q[1] + 60)) + up; return q
