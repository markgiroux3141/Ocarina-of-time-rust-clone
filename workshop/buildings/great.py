"""What large buildings are put together from: blocks and towers of stone, battlements, arches, tall windows, buttresses."""
from buildings.parts import *
CAST = ('ashlar', dict(pal='cream', row=22., wide=44.))
def block(b, x0, x1, z0, z1, y0, y1, skin=CAST, holes={}, top=None, solid='wall_nograb', sides='fblr', **k):
    """four walls. holes: {'f': [...]} for its front, back, left or right; top: the skin of its flat roof"""
    for s, p, q in (('f', (x0, z1), (x1, z1)), ('r', (x1, z1), (x1, z0)), ('b', (x1, z0), (x0, z0)), ('l', (x0, z0), (x0, z1))): s in sides and b.wall(p, q, y0, y1, skin, holes.get(s, ()), solid=solid, dens=.85, **k)
    if top: b.flat((x0, y1, z0), (x1 - x0, 0, 0), (0, 0, z1 - z0), top, solid='stone' if solid else None, dens=.8)
    return b
def band(b, x0, x1, z0, z1, y, out=5., h=9., skin=('ashlar', dict(pal='cream', row=9., wide=60.))):
    """a moulding all round a block"""
    o = out / 2; [b.beam(p, q, d, h, (0, 1, 0), skin, end=skin, dens=.8) for p, q, d in (((x0 - out, y, z1 + o), (x1 + out, y, z1 + o), out), ((x0 - out, y, z0 - o), (x1 + out, y, z0 - o), out), ((x1 + o, y, z0), (x1 + o, y, z1), out), ((x0 - o, y, z0), (x0 - o, y, z1), out))]; return b
def merlons(b, P, y, h=24., w=22., gap=17., d=11., skin=CAST, closed=True):
    """battlements along these points (x, z)"""
    for (x0, z0), (x1, z1) in zip(P, P[1:] + (P[:1] if closed else [])):
        L = np.hypot(x1 - x0, z1 - z0)
        if L < 8: continue
        n = max(1, round((L + gap) / (w + gap))); t = vec(x1 - x0, 0, z1 - z0) / L; a = vec(x0, 0, z0); g = (L - n * w) / max(n - 1, 1) if n > 1 else 0; b.beam(tuple(a + [0, y + 4, 0]), tuple(a + t * L + [0, y + 4, 0]), d, 8, (0, 1, 0), skin, ends=(0, 0), dens=.8)
        for i in range(n): c = a + t * (i * (w + g)); b.beam(tuple(c + [0, y + 8 + h / 2, 0]), tuple(c + t * w + [0, y + 8 + h / 2, 0]), d, h, (0, 1, 0), skin, end=skin, dens=.8)
    return b
def cone(b, x, z, r, y, h, skin=('shingles', dict(pal='blue', row=15., wide=11., round_=.7)), sides=14, flare=.10, ball='#d8b050', lean=(0, 0), under=True, dens=.8):
    """a pointed roof, a little hollow, with a ball on its tip"""
    P = [(x + lean[0], y + h, z + lean[1]), (x + lean[0] * .5, y + h * .62, z + lean[1] * .5), (x + lean[0] * .15, y + h * .28, z + lean[1] * .15), (x, y + h * .06, z), (x, y, z)]; b.tube(P, [1.2, r * .33, r * .70, r * (1 - flare * .2), r * (1 + flare)], skin, sides, solid='wall_nograb', dens=dens)
    if under: b.turned([(r * (1 + flare), y), (r * .8, y + 2)], ('planks', dict(pal='dark', along='u')), sides, (x, z), dens=.6)
    if ball: c = P[0]; b.beam((c[0], c[1] + 26, c[2]), (c[0], c[1] - 4, c[2]), 2.4, skin='iron', ends=(0, 0)); b.turned([(.5, c[1] + 14), (4.6, c[1] + 9), (.5, c[1] + 4)], 'clay', 7, (c[0], c[2]), pal=('#4a3410', '#8a6420', '#c49a3c', '#e8c868', '#fff0b0'), wear=0)
    return b
def tower(b, x, z, r, y0, y1, skin=CAST, head=1.16, roof=None, high=150., sides=14, wins=(), win='#ffb050', battle=True, dens=.8, **k):
    """round, its head a little wider. wins: [(angle, how high)]"""
    b.lathe([(r, y1), (r * 1.02, (y0 + y1) / 2), (r * 1.07, y0)], skin, sides, (x, z), solid='wall_nograb', dens=dens, **k); R = r * head; H = 46
    b.turned([(R, y1 + H), (R, y1 + 8), (r, y1 - 10)], skin, sides, (x, z), solid=None, dens=dens, **k); a = np.arange(sides) * 2 * np.pi / sides; [b.beam((x + np.sin(t) * R, y1 + 5, z + np.cos(t) * R), (x + np.sin(t) * r * .98, y1 - 14, z + np.cos(t) * r * .98), 6, 9, skin=skin, ends=(0, 0), dens=.7) for t in a]
    if roof: cone(b, x, z, R * 1.07, y1 + H, high, roof, sides)
    else: b.disc((x, y1 + H - 12, z), (0, 1, 0), R, 'slabstone', sides=sides, solid='stone', pal='grey'); battle and merlons(b, [(x + np.sin(t) * R * .95, z + np.cos(t) * R * .95) for t in a[::2]], y1 + H - 6, 20, 15, 12, 9, skin)
    for t, y in wins: q = np.radians(t); d = r * (1.0 if y > (y0 + y1) / 2 else 1.03) * np.cos(np.pi / sides) + .6; lancet(b, (x + np.sin(q) * d, y, z + np.cos(q) * d), t, 13, 40, win, tube=2.4)
    return b
def outline(w, h, n=5, point=1.):
    """a window's edge, round (0) or pointed (1) at the top, as (x, up)"""
    t = np.linspace(0, np.pi / 2, n + 1); r = w / 2 * (1 + point); L = [(-r * np.cos(a) + r - w / 2, r * np.sin(a)) for a in t if r - w / 2 - r * np.cos(a) <= 1e-6]; e = np.sqrt(max(r * r - (r - w / 2) ** 2, 0)); L = [p for p in L if p[0] < -1e-3] + [(0, e)]; b0 = h - e; L = [(-w / 2, 0)] + [(x, y + b0) for x, y in L]; return L + [(-x, y) for x, y in L[-2::-1]]
def lancet(b, at, turn=0., w=26, h=90, col='#ffb050', glass=None, point=1., tube=3.6, skin=('ashlar', dict(pal='cream', row=30.)), sill=True, lit=True, bright=1.):
    """a tall window with a point. glass: a skin of its own"""
    M, o = b.M, b.at; b.frame(b.w(at), 0, M @ yaw(turn)); L = outline(w, h, 4, point); b.flat((-w / 2, h, .9), (w, 0, 0), (0, -h, 0), glass or ('pane', dict(col=col, bright=bright, lead=9.)), [[(x + w / 2, h - y) for x, y in L]], wear=0, dens=1.4); b.tube([(x, y, 1.6) for x, y in L], tube, skin, 5, up=(0, 0, 1), dens=.8); w > 22 and b.beam((0, h - 4, 1.6), (0, 0, 1.6), 2.6, 2.6, (0, 0, 1), skin, ends=(0, 0)); sill and b.beam((-w / 2 - 5, -2, 3), (w / 2 + 5, -2, 3), 8, 6, (0, 1, 0), skin); lit and b.lamp((0, h * .5, 20), hexs(col) * .5, 40, 1., False); return b.frame(o, 0, M)
def hexs(c): return np.array([int(c[i:i + 2], 16) for i in (1, 3, 5)]) / 255 * [1., .75, .6]
def arch(b, w, h, skin=CAST, stones=('ashlar', dict(pal='warm', row=16., wide=22.)), out=9., thick=15., point=.35, fill=True):
    """a doorway's round top and the stones round it, w wide and h high, the frame's middle on its sill: it fills the corners of the square hole behind it"""
    L = [p for p in outline(w, h, 5, point)][1:-1]; g = [(x, y) for x, y in L]
    if fill:
        for (x0, y0), (x1, y1) in zip(g, g[1:]):
            if abs(x1 - x0) > .1: b.flat((-w / 2, h, -1), (w, 0, 0), (0, -h, 0), stones, [[(x0 + w / 2, 0), (x1 + w / 2, 0), (x1 + w / 2, h - y1), (x0 + w / 2, h - y0)]], dens=.8)
    f = lambda k: [(x * (1 + 2 * k / w), y * (1 + k / h) if y > 0 else 0, 0) for x, y in outline(w, h, 5, point)]; b.tube([(x, y, 1) for x, y, _ in f(thick * .5)], thick * .55, stones, 6, up=(0, 0, 1), dens=.9); b.tube([(x, y, 0) for x, y, _ in f(thick * 1.3)], thick * .34, skin, 6, up=(0, 0, 1), dens=.9); return b
def portal_(b, at, w=100, h=150, name='door', wood=True, turn=0., step=20., **k):
    """an open doorway large enough for a crowd, with a rounded head; its doors stand open inside"""
    M, o = b.M, b.at; b.frame(b.w(at), 0, M @ yaw(turn)); arch(b, w, h, **k)
    if wood: [b.beam((s * (w / 2 - 4), h * .74, -8), (s * (w / 2 - 4), 0, -8), 5, 40, (0, 0, 1), ('planks', dict(pal='dark', nails=24.)), dens=1.) if 0 else b.flat((s * (w / 2 - 2), h * .80, -4 if s < 0 else -46), (0, 0, -42 * (1 if s < 0 else -1)), (0, -h * .80, 0), ('planks', dict(pal='oak', nails=26., wide=11.))) for s in (-1, 1)]
    b.doorway((0, 0, 0), open_=True, w=w, h=h, step=step); return b.frame(o, 0, M)
def flag(b, at, w=34, h=100, turn=0., col='#8c2222', mark='sun', off=7.): b.frame(b.w(at) if 0 else at, turn); b.beam((-w / 2 - 6, 0, off), (w / 2 + 6, 0, off), 3, pal='dark'); b.flat((-w / 2, -1, off + .4), (w, 0, 0), (0, -h, 0), ('banner', dict(col=col, mark=mark)), wear=.3, dens=1.2, two=True); return b.frame()
def hip(b, W, D, y, rise, skin, over=12., ridge=None, thick=7., sag=3., kick=6., at=(0, 0), **k):
    """a roof that slopes on all four sides. ridge: half its length"""
    X, Z = W + over, D + over; r = max(W - D, 0) if ridge is None else ridge; e = y - rise * over / max(D, 1) * .4; T = y + rise; cx, cz = at; p = lambda x, h, z: (x + cx, h, z + cz)
    for s in (1, -1): b.roof(p(-r * s, T, 0), p(r * s, T, 0), p(-X * s, e, Z * s), p(X * s, e, Z * s), skin, thick, sag, kick, dens=.8, **k); b.roof(p(s * r, T, .6 * s), p(s * r, T, -.6 * s), p(s * X, e, Z * s), p(s * X, e, -Z * s), skin, thick, 0, kick, dens=.8, **k)
    r > 4 and b.beam(p(-r - 3, T + 2, 0), p(r + 3, T + 2, 0), 8, 7, (0, 1, 0), 'iron', rust=.2, bend=sag); return b
def mouth(b, R, cy, w=60, h=100, skin='planks', z=0., squash=1., n=12, **k):
    """a round wall with a doorway in it, down to the ground: for the end of a shell, a jaw, a hollow trunk. Its middle cy high"""
    X = np.unique(np.concatenate([np.linspace(-R, R, n + 1), [-w / 2, w / 2]])); T = lambda x: cy + squash * np.sqrt(max(R * R - x * x, 0)); B = lambda x: max(cy - squash * np.sqrt(max(R * R - x * x, 0)), 0); top = cy + squash * R; Q = []
    for x0, x1 in zip(X, X[1:]):
        inn = abs((x0 + x1) / 2) < w / 2; f = lambda x: h if inn else B(x); Q.append([(x0 + R, top - T(x0)), (x1 + R, top - T(x1)), (x1 + R, top - f(x1)), (x0 + R, top - f(x0))])
    Q = [[p for i, p in enumerate(q) if i == 0 or np.hypot(p[0] - q[i - 1][0], p[1] - q[i - 1][1]) > .05] for q in Q]; return b.flat((-R, top, z), (2 * R, 0, 0), (0, -top, 0), skin, [q for q in Q if len(q) > 2], solid='wall_nograb', **k)
def falls(b, a, c, y0, y1, out=(0, 0, 14), speed=-9, skin='fall', bulge=10., **k):
    """a curtain of water from the edge between a and c (x, z) at y0 down to y1"""
    a, c, o = vec(a[0], y0, a[1]), vec(c[0], y0, c[1]), vec(*out); L = np.linalg.norm(c - a); f = lambda u, v: a * (1 - u[..., None]) + c * u[..., None] + vec(0, 1, 0) * ((y1 - y0) * v ** 1.35)[..., None] + o * (np.minimum(v * 2.2, 1) ** .6)[..., None]; return b.patch(f, (L, y0 - y1), skin, 3, 7, flow=(0, speed), wear=0, two=True, **k)
def blob(b, c, r, skin, squash=1., sides=12, n=7, lo=2.9, rough=None, **k):
    """a ball, or less of one"""
    return b.turned([(np.sin(t) * r + .01, c[1] + np.cos(t) * r * squash) for t in np.linspace(.03, lo, n)], skin, sides, (c[0], c[2]), rough=rough, **k)
