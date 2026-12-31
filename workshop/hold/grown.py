"""The trees along the road up: grown by workshop/trees, drawn as `copies` (crates/kit/kit_world/src/copies.rs), so each is lighter the further off it is. The paint knows them by
shapes nobody sees, which let half the light through."""
import os, sys
import numpy as np
SHOP = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); sys.path.append(os.path.join(SHOP, 'trees'))
import stock, grow
from buildings.form import Build, yaw
def az(d): return float(np.degrees(np.arctan2(d[0], d[2])))
_S = {}
def shape(kind, i):
    if (kind, i) not in _S: _S[kind, i] = np.concatenate([(lambda V, F, _u: V[F])(*c.mesh()) for c in stock.cast(Build(1), kind, i).charts])
    return _S[kind, i]
class Grown:
    """goes before Front among a place's classes"""
    trees = None
    def grow_(s, kind, i, x, y, z, turn=0., size=1., tint=(1, 1, 1)):
        """turn: from where its painted light is the sun's here, no more than some 40 either way"""
        s.trees = s.trees or []; s.trees.append([kind, i, x, y, z, az(s.sun) - az(grow.SUN) + turn, size, tint]); return s
    def shades(s): return [shape(k, i) @ (yaw(t) * q).T + [x, y, z] for k, i, x, y, z, t, q, _c in s.trees or []]
    def light_(s):
        L = super().light_(); from rays import Rays; T = s.shades(); L.leaves = Rays(np.concatenate(T)) if T else L.leaves; return L
    def flows(s, o):
        super().flows(o); save = o.save; world = os.path.dirname(os.path.dirname(os.path.dirname(o.path))); n = {}
        for k, i, *_ in s.trees or []: n[k] = max(n.get(k, 0), i)
        def with_trees(*a, **k):
            w = stock.Wood(world, n) if n else None; [w.plant(*t) for t in s.trees or []]; w and w.settle(o); return save(*a, **k, **(w.k if n else {}))
        o.save = with_trees
