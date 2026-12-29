"""python workshop/objects/studio.py OUT.png NAME...: these objects next to each other in a room, or out of doors with YARD=1, and a picture of each from the game; no window"""
import json, os, sys
from concurrent.futures import ThreadPoolExecutor
sys.path[:0] = [os.path.dirname(os.path.dirname(os.path.abspath(__file__)))]
from buildings.site import *
from buildings.photo import shot
from PIL import Image
from objects.kit import Thing
from objects.roster import make
KEEP_ = os.path.join(ROOT, 'out', 'workshop', 'objects'); GAP = 300
def bounds(b):
    L = b.charts + [c.moved(np.eye(3), m['at']) for m in b.movers for c in m['build'].charts]; P = np.concatenate([c.mesh()[0] for c in L if c.draw]); lo = P.min(0)
    for m in b.movers:      # a lid that's open reaches further back: leave it room
        if m['script'] == 'open': f = np.radians(m['values'].get('opens') or 105); Q = np.concatenate([c.mesh()[0] for c in m['build'].charts if c.draw]); lo[2] = min(lo[2], (Q[:, 2] * np.cos(f) - Q[:, 1] * np.sin(f)).min() + m['at'][2])
    return lo, P.max(0)
def where(b):
    """floor, wall, table or ceiling"""
    return getattr(b, 'on', None) or 'floor'
def studio(names, tag, yard=False):
    W = os.path.join(KEEP_, 'studio', tag); s = Site(tag, inside=not yard, sun=(.38, .80, .62) if yard else (.30, .74, .60), amb=(.25, .215, .185), weather=dict(moss=.3) if yard else dict(green=0, damp=.2)); s.shine = .42; g = Thing(5, .8, .25); n = len(names); X = GAP * n; cam = []; B = [make(m) for m in names]; back = min(bounds(b)[0][2] for b in B if where(b) != 'wall') - 14 if any(where(b) != 'wall' for b in B) else 0; yard or g.wall((-X / 2 - 200, back - 1), (X / 2 + 200, back - 1), 0, 200, 'plaster', bare=.02)
    if yard: g.add(Chart(lambda u, v: np.stack([(u - .5) * (X + 900), 0 * u, (v - .5) * 1100], -1), (X + 900, 1100), 'grass_', np.linspace(0, 1, 12), np.linspace(0, 1, 8), solid='ground', wear=0))
    else:
        g.flat((-X / 2, 0, -300), (X, 0, 0), (0, 0, 700), 'planks', along='u', wide=15., pal='oak', solid='wood')
    for i, m in enumerate(names):
        b = B[i]; lo, hi = bounds(b); x = (i + .5) * GAP - X / 2; on = where(b); y = dict(floor=0, table=29, wall=-lo[1] + 20, ceiling=0)[on]; y = -lo[1] + 16 if on == 'ceiling' else y; z = back if on == 'wall' else 0
        if not yard: g.frame((x, 0, 0)); g.bx(0, 0, back + 1, GAP, 9, 4, pal='dark'); 0
        if on == 'table': g.frame((x, 0, 0)); w = max(hi[0] - lo[0], 24) + 14; d = max(hi[2] - lo[2], 16) + 12; g.bx(0, 25.5, 0, w, 3.5, d, ('planks', dict(pal='dark', wide=8., along='v'))); [g.leg(e * (w / 2 - 4), f * (d / 2 - 4), 25.5, 2.2, pal='dark') for e in (-1, 1) for f in (-1, 1)]
        g.frame(); s.put(b, (x, y, z), 0, m); m_ = (lo + hi) / 2 + [x, y, z]; r = np.linalg.norm(hi - lo) / 2; f = m_ + unit_(np.array([-.52, .36, .80])) * max(r * 2.02, (hi - lo)[1] * 1.36 + r * .5, 30); cam.append(','.join(f'{q:.1f}' for q in f) + ':' + ','.join(f'{q:.1f}' for q in m_))
    s.add(g, np.eye(3), vec(0, 0, 0), vec(0, 0, 0), None, 'ground'); s.write(W, 'kakariko_village' if yard else 'links_house', spawn=dict(at=[0, 0, 330], facing=0), lights=False, **({} if yard else dict(music='none'))); json.dump(dict(format=1, name='try', start=dict(place=tag, link='child')), open(os.path.join(W, 'project.json'), 'w')); return W, cam
unit_ = lambda a: a / np.linalg.norm(a)
def pictures(names, tag, yard=False):
    W, cam = studio(names, tag, yard)
    with ThreadPoolExecutor(5) as ex: return list(ex.map(lambda q: shot(W, f'{tag}:{q[1]}', q[0], 'o_' + tag), enumerate(cam)))
def montage(P, names, out, n=4):
    from PIL import ImageDraw
    s = Image.new('RGB', (480 * n, 270 * -(-len(P) // n))); D = ImageDraw.Draw(s)
    for i, p in enumerate(P): p and s.paste(Image.open(p).convert('RGB').resize((480, 360), Image.LANCZOS).crop((0, 45, 480, 315)), (i % n * 480, i // n * 270)); D.text((i % n * 480 + 200, i // n * 270 + 4), names[i], fill='yellow')
    s.save(out)
if __name__ == '__main__': a = sys.argv[2:]; montage(pictures(a, os.path.basename(sys.argv[1])[:-4], bool(os.environ.get('YARD'))), a, sys.argv[1])
