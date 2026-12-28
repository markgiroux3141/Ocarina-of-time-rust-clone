"""Which faces are seen, and from which room."""
import core
from core import *
def inside(k):
    ax, (a, c) = k[2], AX[k[2]]; o = []
    for x in cells(k):
        p = np.zeros(3); p[a] = (x[0] + x[1]) / 2; p[c] = (x[2] + x[3]) / 2; p[ax] = k[4] + k[3] * .5
        own = {r for b, r in zip(AIR, AIR_OF) if (p > np.array(b[:3]) - .01).all() and (p < np.array(b[3:]) + .01).all()}
        if not own: continue
        if k[0] not in own:      # a wall two rooms share: the one who looks at it paints it
            i = ax + 3 if k[3] > 0 else ax
            if any(b['room'] in own and abs(b['b'][i] - k[4]) < .1 and b['b'][a] < p[a] < b['b'][a + 3] and b['b'][c] < p[c] < b['b'][c + 3] for b in BOX): continue
        o.append(x)
    return o
def keys(pre=''): return [k for k in sorted(core.members(), key=repr) if k[0].startswith(pre) and (lambda p: p[1] > p[0] + .5 and p[3] > p[2] + .5)(plane(k)) and inside(k)]
