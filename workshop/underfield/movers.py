"""What moves in Underfield: its models, each drawn about its own middle (x east, y up, z south; it looks north), and from where the game shows what happens to them."""
import numpy as np
from shape import *
from land import noise
from rays import Rays
import gear, props
from gear import boards, closed, post, rope, rock, vec, unit, UP_
from buildings.parts import *
from buildings.form import Build
from props import spots_, hangs, basis, deck_solid
from terrain import height, ground, mid, stand
def compass(v): return float(np.degrees(np.arctan2(v[0], -v[2])) % 360)
RAISED, ROLL = 74., 56.
RED = ('cloth', dict(cols=('#b02a20', '#8c1c18'), wide=9., dirt=.25))
# ---------------------------------------------------------------- the long bridge: its far end is fast, its near end hangs down the cliff until a great stone falls and hauls it up
FALL, OUT_, SAG, BITS = 342., 50., 74., 16      # how far the stone falls and the end comes up; how far out it hangs before; how much the bridge hangs through at last; in how many pieces it moves
SHEAVE, BEAM = 118., 146.                       # where the stone's rope runs over the beam, that far aside; how high the beam is
def span_():
    """the bridge's own directions and measures: near end, far end, on, aside, length across, how much higher the far end is, and how long the deck is"""
    a, b = spots_()['span']; e, t = basis(b - a); l = float(np.hypot(*(b - a)[[0, 2]])); u = np.linspace(0, 1, 801); y = (b[1] - a[1]) * u - 4 * SAG * u * (1 - u); return dict(a=a, b=b, e=e, t=t, l=l, up=float(b[1] - a[1]), long=float(np.hypot(np.diff(u * l), np.diff(y)).sum()))
def stone_at(): q = span_(); return q['a'] - q['t'] * SHEAVE + q['e'] * 10 + [0, 34, 0]
def spot_():
    """where each stands: (point, the way it looks)"""
    w, h = spots_(), hangs(); c, d, l, up_ = w['draw']; a, b = w['span']; e, _ = basis(b - a); inn = w['boulder'] - w['wedge']; r = w['rubble_way']; k = h['ladder']; j = h['homeward']; ry = np.radians(RAISED); t = np.array([-d[2], 0, d[0]]); tip = c + d * (l - 10) * np.cos(ry) + [0, (l - 10) * np.sin(ry), 0] + t * 40
    from built import layout
    m = next(q for q in layout() if q[4] == 'mill')[2]
    return dict(draw=(c, compass(d)), draw_rope=(w['draw_post'], 0.), wedge=(w['wedge'], compass(-inn)), boulder=(w['boulder'], 0.), rubble=(w['rubble'], compass(r)), span=(a, compass(e)), stone=(stone_at(), compass(e)), tie_low=(a - e_t(e) * (SHEAVE - 12) + e * 6 + [0, BEAM + 8, 0], 0.), stone_rope=(a - e_t(e) * SHEAVE + e * 10 + [0, BEAM - 2, 0], 0.), haul0=(a - e_t(e) * 36 + e * 8 + [0, BEAM - 2, 0], 0.), haul1=(a + e_t(e) * 36 + e * 8 + [0, BEAM - 2, 0], 0.), knot_low=(w['span_post'], 0.), knot_high=(w['mast'] + [-50, 176, 0], 0.), ladder=(k['at'], compass(k['out'])), ladder_roll=(k['at'] - [0, ROLL, 0], compass(k['out'])), homeward=(j['at'], compass(j['out'])), home_roll=(j['at'] - j['out'] * 34 + [0, 3, 0], compass(j['out'])), basket=(DOCK, 180.), wheel=(vec(*m) + [124, 40, -14], 90.), tip=tip, **(lambda f: dict(flap=(f['p'], compass(f['d'])), flap_rope=(f['over'] - [0, 9, 0], 0.), fall_wheel=(props.WHEEL, 90.), fall_drum=(props.DRUM, 90.)))(props.lift_()))
def e_t(e): return np.array([-e[2], 0, e[0]])
def rag(b, p, d, w=17., h=30.): d = unit(d); s = gear.side(d); p = vec(*p); return b.patch(lambda u, v: p + s * ((u - .5) * w * (1 - .3 * v))[..., None] + d * (3 + 5 * v + 2.2 * np.sin(4 * v + 5 * u))[..., None] - UP_ * (h * v)[..., None], (w, h), RED, 3, 4, two=True, wear=.2, dens=1.6)
def knot(b, y, r=10., n=5, way=(1, 0, 0)):
    """turns of rope round a post, a red rag in them"""
    d = unit(way); s = gear.side(d)
    for i in range(n): b.tube([(np.sin(a) * (r + 1.8), y + i * 4.6 + .7 * a, np.cos(a) * (r + 1.8)) for a in np.linspace(0, 6.283, 13)], 2.7, 'rope', 7, up=(0, 1, 0))
    b.turned([(1, y + 18), (6, y + 15), (7, y + 10), (5, y + 5), (1, y + 3)], 'rope', 8, tuple((d * (r + 5))[[0, 2]])); rag(b, d * (r + 7) + [0, y + 11, 0], d); rag(b, d * (r + 6) + s * 5 + [0, y + 10, 0], d + s * .5, 12, 22); return b
def frayed(b, P, r=2.3): P = np.array(P, float); b.tube(P, r, 'rope', 6, up=(0, 1, 0)); d = unit(P[-1] - P[-2]); [b.tube([P[-1], P[-1] + d * 9 + b.r.normal(0, 3., 3)], .8, 'rope', 4) for _ in range(4)]; return b
def drawbridge(l):
    b = Build(801); boards(b, [(-46, 0, 0), (-46, 0, -l)], [(46, 0, 0), (46, 0, -l)], 17., 6.5, 'old', solid=None, loose=0.); [b.beam((x, -12, 4), (x, -12, -l + 1), 10, 11, pal='dark') for x in (-34, 34)]; [b.beam((-47, 1.4, z), (47, 1.4, z), 5, 2, skin='iron') for z in (-14, -l + 16)]; b.beam((-44, -12, -l + 6), (44, -12, -l + 6), 9, 9, pal='dark')
    b.tube([(40 + np.cos(a) * 6, 8 + np.sin(a) * 6, -l + 10) for a in np.linspace(0, 6.283, 11)], 1.6, 'iron', 6, up=(0, 0, 1)); return b
def roll_(b, r=25., half=34., n=15, wood='old'):
    """slats rolled up with their ropes, lying along x"""
    for i in range(n * 2 - 3): a = i * 2 * np.pi / n + .1; R = r * (1 - .33 * i / (n * 2 - 3)); d = vec(0, np.cos(a), np.sin(a)); b.beam(d * R - vec(half - b.r.uniform(0, 2), 0, 0), d * R + vec(half - b.r.uniform(0, 2), 0, 0), r * .40, 4.5, d, pal=wood)
    for x in (-half * .62, half * .62): b.tube([(x, np.cos(a) * (r + 4), np.sin(a) * (r + 4)) for a in np.linspace(0, 6.283, 15)], 2.6, 'rope', 6, up=(1, 0, 0))
    return b
def ladder(H):
    b = Build(803); Y = np.linspace(4, -H + 2, max(5, int(H / 26)))
    for x in (-20, 20): b.tube([(x + .8 * np.sin(y * .05 + x), y, 0) for y in Y], 2.3, 'rope', 6, up=(0, 0, 1), dens=.8)
    for i, y in enumerate(np.arange(-14, -H + 8, -17.)): t = b.r.normal(0, .8); b.tube([(-26, y - t, 0), (26, y + t, 0)], 2.9, 'timber', 7, up=(0, 1, 0), caps=(1, 1), pal='pale', dens=.8); [b.tube([(x + 2.6, y, 0), (x - 2.6, y, 0)], 4., 'rope', 7, up=(0, 1, 0)) for x in (-20, 20)]
    k = 25; V = np.array([(-k, 0, 0), (k, 0, 0), (k, -H, 0), (-k, -H, 0)], float); return b, [(V, np.array([(0, 1, 2), (0, 2, 3)]), 'ladder')]
def bundle(s=1.):
    """a rope ladder rolled up, tied with red rags"""
    b = Build(805); roll_(b, 17 * s, 27, 11, 'pale')
    for x in (-9, 9): b.tube([(x, np.cos(a) * 24 * s, np.sin(a) * 24 * s) for a in np.linspace(0, 6.283, 15)], 3.2, RED, 6, up=(1, 0, 0), dens=1.4); [rag(b, (x, -6 * s, z * 23 * s), (0, 0, z), 11, 26) for z in (-1, 1)]
    return b
def basket():
    b = Build(807); k = 41; boards(b, [(-k, 5, -k), (-k, 5, k)], [(k, 5, -k), (k, 5, k)], 14., 5., 'old', ragged=0, loose=.2); S = []; box = lambda *a: [S.append((V, F, a[-1])) for V, F in props.flat_(props.box_(*a[:6], 'old'))]; box(-k, 0, -k, k, 6, k, 'planks')
    [b.beam((x, -1, -k), (x, -1, k), 7, 7, pal='dark') for x in (-28, 28)]
    for s in (-1, 1):
        [b.beam((s * (k - 1), y, -k), (s * (k - 1), y, k), 3.4, 9, (0, 1, 0), pal='old') for y in (13, 24, 35)]; box(min(s * k, s * (k - 4)), 3, -k, max(s * k, s * (k - 4)), 56, k, 'wood'); b.beam((s * (k + 1.4), 30, -k * .5), (s * (k + 1.4), 30, k * .5), 1.4, 5, (0, 1, 0), skin='iron')
        for z in (-1, 1): b.beam((s * (k - 2), 54, z * (k - 2)), (s * (k - 2), -2, z * (k - 2)), 7, 7, (0, 0, 1), pal='oak'); b.tube([(s * 40, 184, 0), (s * (k - 2), 50, z * (k - 2))], 2.1, 'rope', 6, dens=.8)
        b.tube([(s * 40 + 3.4, 196, 0), (s * 40 - 3.4, 196, 0)], 9.5, 'timber', 12, up=(0, 1, 0), caps=(1, 1), pal='dark', along='u'); b.beam((s * 40 + 6, 198, 0), (s * 40 + 6, 184, 0), 2, 6, (0, 0, 1), skin='iron'); b.beam((s * 40 - 6, 198, 0), (s * 40 - 6, 184, 0), 2, 6, (0, 0, 1), skin='iron')
    b.beam((-54, 184, 0), (54, 184, 0), 10, 10, pal='oak'); return b, S
def wheel(R=70.):
    """a water wheel, turning about its own north"""
    b = Build(809); n = 12
    for z in (-15, 15): b.tube([(R * .88 * np.cos(a), R * .88 * np.sin(a), z) for a in np.linspace(0, 6.2832, 25)], 5, 'timber', 7, up=(0, 0, 1), pal='bog'); [b.beam((7 * np.cos(a), 7 * np.sin(a), z), (R * .88 * np.cos(a), R * .88 * np.sin(a), z), 6, 6, (0, 0, 1), pal='bog') for a in np.arange(6) * np.pi / 3]
    for i in range(n): a = i * 2 * np.pi / n; d = vec(np.cos(a), np.sin(a), 0); b.beam(d * R * .87 - [0, 0, 21], d * R * .87 + vec(0, 0, 21), 24, 3.4, vec(-d[1], d[0], 0), 'planks', pal='bog', wide=12.)
    b.tube([(0, 0, 30), (0, 0, -34)], 9, 'timber', 10, up=(0, 1, 0), caps=(1, 1), pal='dark'); [b.tube([(0, 0, z + 2), (0, 0, z - 2)], 10.4, 'iron', 10, up=(0, 1, 0), caps=(1, 1), cap='iron') for z in (-22, 22)]; return b
def drum(half=26):
    """what the rope is wound on, on its own length of axle"""
    b = Build(812); b.tube([(0, 0, half + 14), (0, 0, -half - 22)], 8, 'timber', 10, up=(0, 1, 0), caps=(1, 1), pal='dark'); [b.tube([(np.cos(a) * (12 + .5 * (i % 2)), np.sin(a) * (12 + .5 * (i % 2)), -half + 3 + i * 4.4 + a * .7) for a in np.linspace(0, 6.2832, 13)], 2.3, 'rope', 6, up=(0, 0, 1)) for i in range(int(half * 2 / 4.4))]
    for s in (-1, 1): b.tube([(0, 0, s * half + 3), (0, 0, s * half - 3)], 25, 'timber', 14, up=(0, 1, 0), caps=(1, 1), pal='bog', along='u'); [b.beam((22 * np.cos(a), 22 * np.sin(a), s * half), (30 * np.cos(a), 30 * np.sin(a), s * half), 5, 5, (0, 0, 1), pal='oak') for a in np.arange(8) * np.pi / 4]
    return b
def rubble():
    b = Build(811); g = np.random.default_rng(4); heap = [(x, 0, z, 44) for x in (-88, -44, 0, 44, 88) for z in (-34, 26)] + [(x, 54, z, 42) for x in (-68, -22, 24, 70) for z in (-18, 28)] + [(x, 106, z, 38) for x, z in ((-46, 6), (0, -8), (44, 10), (2, 34))] + [(-14, 150, 4, 33), (26, 146, 0, 29)]
    heap += [(x, 0, z, 46) for x in (-80, -28, 26, 80) for z in (72, 112)] + [(x, 56, z, 44) for x in (-72, -20, 32, 78) for z in (76, 110)] + [(x, 112, 88, 40) for x in (-58, -6, 46)] + [(-34, 154, 84, 34), (22, 152, 88, 34), (132, 0, -6, 46), (138, 0, 48, 46), (178, 0, 24, 38), (120, 52, 12, 42), (142, 50, 50, 38), (108, 102, 30, 38), (92, 140, 44, 30), (-122, 0, 20, 40), (-112, 50, 40, 36)]          # deep into the cave, and round the corner on the right: nobody squeezes by
    for x, y, z, r in heap: rock(b, (x + g.uniform(-9, 9), y - 4 + g.uniform(-6, 6), z + g.uniform(-9, 9)), r * g.uniform(.9, 1.12), .95)
    return b
def great_stone(R=48.):
    """the stone in its net. Its rope is made fast 66 over its middle"""
    b = Build(829); f = lambda P: 9 * noise(P, 52, 2, 18) + 3 * np.abs(noise(P, 20, 2, 19)); b.turned([(np.sin(a) * R, np.cos(a) * R * .98) for a in np.linspace(0, np.pi, 12)], ('rock', dict(pal='grey', layers=.4)), 18, rough=closed(f, R)); q = lambda a, h, r=R + 5: vec(np.sin(h) * np.cos(a) * r, np.cos(h) * r, np.sin(h) * np.sin(a) * r)
    for i in range(8): a = i * np.pi / 4; b.tube([(0, 66, 0), q(a, .32, R + 7), *[q(a + .10 * np.sin(h * 5), h) for h in np.linspace(.6, 2.7, 8)], (0, -R - 6, 0)], 2.3, 'rope', 6, up=(np.cos(a), .2, np.sin(a)), dens=.8)
    for h in (.72, 1.25, 1.8, 2.3): b.tube([q(a, h + .06 * np.sin(4 * a), R + 7) for a in np.linspace(0, 6.2832, 21)], 2.3, 'rope', 6, up=(0, 1, 0), dens=.8)
    b.turned([(2, 78), (8, 74), (9, 66), (6, 58), (2, 54)], 'rope', 9); return b
def bit(L):
    """a length of the bridge, looking along it, that fits on to the next"""
    b = Build(826); z = np.linspace(L / 2, -L / 2, 3); P = lambda x, y=0.: np.stack([0 * z + x, 0 * z + y, z], 1); boards(b, P(-32), P(32), 17., 5., 'old', gap=4., ragged=4., loose=0.)
    for x in (-33, 33): b.tube(P(x, 34), 2.6, 'rope', 6, up=(0, 1, 0), dens=.7); b.tube(P(x, -4), 2.6, 'rope', 6, up=(0, 1, 0), dens=.7); [b.tube([(x, 34, k), (x, -4, k)], 1.5, 'rope', 5) for k in (L / 4, -L / 4)]
    return b
def models():
    """{name: (build, where it stands, how far it's turned, what of it is bumped into)}"""
    if 'm' in _M: return _M['m']
    s = spot_(); w = spots_(); o = {}; put = lambda n, b, p, solid=(): o.__setitem__(n, (b, vec(*p[0]), -p[1], list(solid))); hard = lambda ms, k: [(V, F, k) for V, F in props.flat_(ms)]; c, d, l, up_ = w['draw']
    put('drawbridge', drawbridge(l), s['draw'], hard(props.box_(-46, -9, -l, 46, 0, 0, 'old'), 'planks')); p = w['draw_post']; e = s['tip'] - p; b = Build(821); knot(b, 40, way=-d); rope(b, (0, 62, 0) + unit(e * [1, 0, 1]) * 11, e, 5., 2.6, 9); put('draw_rope', b, s['draw_rope'])
    b = Build(822); knot(b, 40, way=-d); frayed(b, [(0, 58, 0) + unit(e * [1, 0, 1]) * 11, unit(e * [1, 0, 1]) * 22 + [0, 50, 0], unit(e * [1, 0, 1]) * 27 + [0, 26, 0]]); put('draw_knot', b, s['draw_rope']); b = Build(823); frayed(b, [(40 - 13 * np.sin(k * 7) * k, 4., -l + 14 + k * l * .62) for k in np.linspace(0, 1, 15)], 2.6); put('draw_loose', b, s['draw'])
    b = Build(824); [b.beam((x * 28, -2, 26), (x * 3, 54, -6), 10, 10, (1, 0, 0), pal='pale', n=2) for x in (-1, 1)]; b.beam((-22, 16, 17), (22, 16, 17), 7, 8, pal='old'); b.beam((-16, 56, -8), (16, 56, -8), 9, 12, pal='old'); [b.tube([(np.sin(a) * 10, 44 + i * 4 + a * .5, -1 + np.cos(a) * 9) for a in np.linspace(0, 6.283, 11)], 2.4, 'rope', 6, up=(0, 1, 0)) for i in range(3)]; rag(b, (0, 46, 9), (0, 0, 1), 19, 30); rag(b, (-6, 46, -10), (0, 0, -1), 16, 26); put('wedge', b, s['wedge'])
    r = w['r']; f = lambda P: 11 * noise(P, 60, 2, 8) + 4 * np.abs(noise(P, 22, 2, 9)); b = Build(825); b.turned([(np.sin(a) * r, np.cos(a) * r) for a in np.linspace(0, np.pi, 12)], ('rock', dict(pal='grey', layers=.4)), 18, rough=closed(f, r)); put('boulder', b, s['boulder']); put('rubble', rubble(), s['rubble'], hard(props.box_(-112, -10, -58, 118, 220, 58, 'stone') + props.box_(60, -10, -44, 200, 220, 90, 'stone') + props.box_(-130, -10, 40, 130, 220, 140, 'stone'), 'wall_nograb'))
    for i, (r_, x, y, z) in enumerate(CHUNKS): b = Build(840 + i); f = lambda P, r_=r_, i=i: r_ * .30 * noise(P + 9. * i, r_ * 1.2, 2, 7) + r_ * .1 * np.abs(noise(P + 9. * i, r_ * .4, 2, 8)); b.turned([(np.sin(a) * r_, np.cos(a) * r_ * .85) for a in np.linspace(0, np.pi, 9)], ('rock', dict(pal='grey', layers=.3)), 11, rough=closed(f, r_)); put(f'chunk{i}', b, (s['rubble'][0] + vec(x, y, z), 0.))
    a, c = w['span']; D = float(np.hypot(*(c - a)[[0, 2]])); k = 23; u = np.linspace(0, 1, k); y = (c[1] - a[1]) * u - 4 * 74 * u * (1 - u); P = lambda x, dy=0.: np.stack([0 * u + x, y + dy, -D * u], 1); b = Build(826); boards(b, P(-32), P(32), 17., 5., 'old', gap=4., ragged=4., loose=0.)
    for x in (-33, 33): b.tube(P(x, 34), 2.6, 'rope', 6, up=(0, 1, 0), dens=.7); b.tube(P(x, -4), 2.6, 'rope', 6, up=(0, 1, 0), dens=.7); [b.tube([P(x, 34)[i], P(x, -4)[i]], 1.5, 'rope', 5) for i in range(k)]
    A, B = deck_solid(P(-32), P(32)); put('long_bridge', b, s['span'], [(A, B, 'planks')]); q_ = span_(); e, t = q_['e'], q_['t']; put('bridge_bit', bit(q_['long'] / BITS), (a, 0.))
    put('great_stone', great_stone(), s['stone']); b = Build(832); b.tube([(0, 0, 0), (0, -50, 0), (0, -100, 0)], 3., 'rope', 7, up=(0, 0, 1), dens=.5); put('taut', b, s['haul0'])
    p = w['span_post']; q = s['tie_low'][0] - p; o_ = unit(q * [1, 0, 1]) * 11; b = Build(828); knot(b, 36, way=-e); rope(b, o_ + [0, 52, 0], q, 1.5, 2.6); put('knot_low', b, s['knot_low']); b = Build(829); knot(b, 36, way=-e); frayed(b, [o_ + [0, 56, 0], o_ * 2 + [0, 48, 0], o_ * 2.4 + [0, 24, 0]]); put('knot_low_end', b, s['knot_low'])
    def sack(b): b.turned([(1, 14), (6, 13), (4, 9), (13, 2), (15, -8), (9, -18), (1, -20)], RED, 10, dens=1.5); b.tube([(np.sin(a) * 5, 9, np.cos(a) * 5) for a in np.linspace(0, 6.283, 9)], 1.8, 'rope', 6, up=(0, 1, 0)); return b
    b = sack(Build(830)); b.tube([(0, 34, 0), (0, 10, 0)], 2.4, 'rope', 6); put('knot_high', b, s['knot_high']); b = sack(Build(831)); frayed(b, [(0, 10, 0), (4, 22, 3), (9, 30, 2), (17, 28, 0)]); put('knot_high_end', b, s['knot_high'])
    for n_ in ('ladder', 'homeward'): h = hangs()[n_]; b, S = ladder(h['long']); put('ladder_' + n_, b, s[n_], S)
    put('ladder_roll', bundle(), (hangs()['ladder']['at'] - [0, 28, 0], s['ladder_roll'][1])); put('home_roll', bundle(), (s['home_roll'][0] + [0, 24, 0], s['home_roll'][1])); shell_parts(put, hard); b, S = basket(); put('basket', b, s['basket'], S); put('mill_wheel', wheel(), s['wheel']); l = props.lift_()['long']; put('flap', drawbridge(l), s['flap'], hard(props.box_(-46, -9, -l, 46, 0, 0, 'old'), 'planks')); b = Build(833); b.tube([(0, -k, 0) for k in np.linspace(0, FLAP_LINE, 8)], 2.3, 'rope', 6, up=(0, 0, 1)); put('flap_line', b, s['flap_rope']); put('fall_wheel', wheel(80.), s['fall_wheel']); put('fall_drum', drum(), s['fall_drum']); _M['m'] = o; return o
def shell_parts(put, hard):
    """the Whorl's lid and the two ropes across it: whole, with a knot to cut, and what hangs from each iron ring afterwards"""
    M = yaw(np.degrees(np.arctan2(WHORL_OUT[0], WHORL_OUT[2]))); at_ = lambda p: vec(*WHORL) + M @ vec(*p); f = compass(WHORL_OUT); flip = np.array([-1., 1, -1])          # a model looks north, the ring's own measures look along +z
    b = Build(861); b.frame((0, 0, 0), 180); gear.round_stone(b); b.frame(); put('round_stone', b, (at_((0, gear.ROUND_UP, 0)), f), hard(props.box_(-84, -92, -22, 84, 90, 14, 'stone'), 'wall_nograb'))
    for i, (p, q) in enumerate(gear.TIES):
        k = p + (q - p) * gear.TIE_AT; foot = k * [1, 0, 1]; L = lambda v: (np.asarray(v, float) - foot) * flip; b = Build(862 + i); u = unit(q - p); b.tube([L(p - [0, 12, 0]), L(p + (k - p) * .5 + [0, 0, 1.5]), L(k), L(q - [0, 2, 0])], 3.2, 'rope', 7, up=(0, 0, 1), dens=1.1)
        for s, e in ((1, p - [0, 12, 0]), (-1, q - [0, 2, 0])): b.tube([L(e + u * s * j) for j in (0, 5, 11)], [4.6, 6, 4.2], 'rope', 8, up=(0, 0, 1))
        b.turned([(1, 9), (7, 7), (8.5, 0), (7, -7), (1, -9)], 'rope', 9, tuple(L(k)[[0, 2]]), wob=None) if 0 else b.tube([L(k - u * 9), L(k - u * 5), L(k), L(k + u * 5), L(k + u * 9)], [4, 7.5, 8.5, 7.5, 4], 'rope', 9, up=(0, 0, 1)); rag(b, L(k + [0, 2, 5]), (0, 0, -1), 17, 30); rag(b, L(k + [5 * (-1) ** i, 2, 4]), (.5 * (-1) ** i, 0, -1), 12, 23); put(f'tie{i}', b, (at_(foot), f))
        for n, e, l in (('high', p - [0, 12, 0], np.hypot(*(k - p + [0, 12, 0])[:2]) - 4), ('low', q - [0, 2, 0], 27.)): b = Build(870 + i); b.tube([(0, -j, 0) for j in (0, 5, 11)], [4.6, 6, 4.2], 'rope', 8, up=(0, 0, 1)); frayed(b, [(np.sin(j * .05) * .8, -j, 0) for j in np.linspace(0, l, 7)], 3.2); put(f'tie{i}_{n}', b, (at_(e), f))
def tie_lean(i, n):
    """how far aside what hangs from that ring was pulled while the rope was whole, in degrees, to the right of the stone's own look"""
    p, q = gear.TIES[i]; k = p + (q - p) * gear.TIE_AT; e, o = (p - [0, 12, 0], k) if n == 'high' else (q - [0, 2, 0], k); d = (o - e); return float(np.degrees(np.arctan2(d[0], -d[1])))
CHUNKS = [(40, -70, 40, 0), (36, -20, 60, 10), (44, 30, 36, -6), (34, 74, 50, 4), (30, -40, 110, 0), (34, 20, 120, 6), (26, 54, 130, 0), (24, 0, 80, 20)]
FLAP_LINE = 260.          # how long the rope to that walkway is drawn: about as long as it is, or its turns would be pulled out of shape
_M = {}
# ---------------------------------------------------------------- where the game looks from
def _air():
    if 'a' not in _M:
        import built; (V, F), (V2, F2) = ground(); w, _, _ = props.old_tree(); _M['a'] = Rays(np.concatenate([V[F], V2[F2], props.corners(w), *[a for a, _ in built.solids().values()]]))
    return _M['a']
def eye(P, want, dist=(300, 620), lift=(-60, 260), clear=46.):
    """a place in the open from which all of the points P can be seen, that way from their middle if it can be"""
    R = _air(); P = np.atleast_2d(np.array(P, float)); m = P.mean(0); want = unit(want); q = np.array([(a, r, h) for a in np.arange(-100, 101, 10) for r in np.linspace(*dist, 6) for h in np.linspace(*lift, 7)]); a0 = np.arctan2(want[0], want[2]); a = a0 + np.radians(q[:, 0]); E = m + np.stack([np.sin(a) * q[:, 1], q[:, 2], np.cos(a) * q[:, 1]], 1); ok = np.ones(len(E), bool)
    for d in ((1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1), (0, 1, 0), (0, -1, 0)): ok &= R.far(E, vec(*d), clear) >= clear - .1
    for p in P: d = p - E; l = np.linalg.norm(d, axis=1); ok &= np.asarray(R.far(E, d / l[:, None], 3000.)) >= l - 26
    if not ok.any(): raise SystemExit(f'nowhere to see {P.round()} from')
    cost = np.abs(q[:, 0]) / 60 + np.abs(q[:, 1] - np.mean(dist)) / (dist[1] - dist[0]) + np.abs(q[:, 2] - lift[0] - .45 * (lift[1] - lift[0])) / 300; i = np.where(ok, cost, 9e9).argmin(); return E[i]
def shots():
    """{event: [(from, towards)]}"""
    if 's' in _M: return _M['s']
    s = spot_(); w = spots_(); o = {}; c, d, l, up_ = w['draw']; t = np.array([-d[2], 0, d[0]]); quarry = basis(mid('quarry') - c)[0]; T = c + d * l * .5; o['draw'] = [(eye([s['tip'], *[c + d * l * k + t * f + [0, 8, 0] for k in (.3, .65, 1.) for f in (-55, 0)], *[c + d * l * k * .7 + t * f + [0, l * k * .7, 0] for k in (.35, .7, 1.) for f in (-55, 0, 40)]], quarry + d * .7), T + [0, 50, 0])]
    b = w['boulder']; k = basis(w['wedge'] - b)[0]; a, e, low = w['roll']; o['boulder'] = [(eye([b + [0, 40, 0], w['wedge'] + [0, 30, 0]], k, (210, 420), (-40, 160)), (b + w['wedge']) / 2 + [0, 20, 0]), (eye([a + [0, 60, 0], e + [0, 40, 0]], basis(mid('quarry') - a)[0], (320, 800), (0, 300)), a + [0, 90, 0])]
    a, c = w['span']; e, t = basis(c - a); m = (a + c) / 2; z = s['stone'][0]; hi = s['knot_high'][0]; lo = s['knot_low'][0]; low = a + e * OUT_ - [0, FALL, 0]          # all of it; what still holds the stone if the low knot goes first; the same for the high one
    o['span'] = [(eye([a + [0, 90, 0], low, z - [0, FALL * .8, 0], z, m - [0, 90, 0]], -t * .8 + e * .5, (480, 1150), (-120, 420)), (a + low) / 2 + e * 130), (eye([z, z + [0, 80, 0], hi], -t + e, (200, 480), (-60, 200)), (z + hi) / 2), (eye([z, z + [0, 80, 0], lo + [0, 50, 0]], -t - e * .4, (200, 460), (-40, 180)), (z + lo) / 2 + [0, 40, 0])]
    for n in ('ladder', 'homeward'): h = hangs()[n]; p = h['at']; L = h['long']; out = h['out'] if n == 'homeward' else -h['out']; out = h['out']; o[n] = [(eye([p + out * 24 - [0, 10, 0], p + out * 24 - [0, L * .5, 0], p + out * 24 - [0, L - 30, 0]], out, (max(300, L * .7), max(560, L * 1.5)), (-L * .3, L * .5)), p - [0, L * .48, 0])]
    o['water'] = [(vec(225, 135, -2370), vec(45, 200, -2700)), (vec(180, 700, -2380), vec(500, 740, -2760)), (vec(120, 110, -560), vec(0, 20, -830))]          # the falls and their wheel; the walkway; the brook by the mill
    _M['s'] = o; return o
