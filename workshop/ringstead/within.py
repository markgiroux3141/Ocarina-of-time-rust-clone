"""What's behind the doors of Ringstead. As in the original, an inside is a place of its own, and somewhat larger than its house."""
from things import *
import buildings.rooms as rooms
from buildings.rooms import candle, table, stool, bed, cupboard, hearth, lamp_
from buildings.parts import window, pot, barrel, crate, woodpile, lantern
from buildings.site import Site
rooms.DAY = DAY = '#aeb6ba'
@skin
def overcast(q, **_): n = q.n(90, 3, 1201); c = ramp(.55 + .12 * n, '#6f767a', '#8b9296', '#a8aeb0', '#bfc3c2', '#d2d4d0'); return c * .02, 0 * q.U, dict(glow=c * .95)
from objects.roster import make as O
day = lambda b, at, turn, w=34, h=44, k=1., wood='tar': rooms.daylight(b, at, turn, w, h, 0, wood, k)
def nave(b, W, D, h, G, wall, floor, roof, door=0., n=3, wood='tar', gap=None, frame=True, wk={}, fk={}, rk={}, stone=False, west=()):
    """walls and an open roof. gap: (from z, to z), where the right slope has come in and the sky shows"""
    q = dict(solid='wall_nograb', **wk); b.wall((-W, -D), (W, -D), 0, h, wall, gable=G, **q); b.wall((W, -D), (W, D), 0, h, wall, **q); b.wall((-W, D), (-W, -D), 0, h, wall, west, **q); b.wall((W, D), (-W, D), 0, h, wall, ((W - door - 30, 0, 60, 100),), gable=G, **q)
    b.flat((-W, 0, -D), (2 * W, 0, 0), (0, 0, 2 * D), floor, solid='wood' if floor == 'planks' else 'ground' if floor == 'earth' else 'stone', **fk); T = h + G; R = dict(solid='wall_nograb', **rk)
    b.four((0, T, D), (0, T, -D), (-W, h, -D), (-W, h, D), roof, **R); S = lambda z0, z1: b.four((0, T, z0), (0, T, z1), (W, h, z1), (W, h, z0), roof, **R)
    if gap: S(-D, gap[0]); S(gap[1], D); x1, y0, y1, za, zb = W + 260, h - 60, T + 130, gap[0] - 260, gap[1] + 260; K = dict(wear=0, dens=.3); b.flat((-160, y1, zb), (x1 + 160, 0, 0), (0, 0, za - zb), 'overcast', **K); b.flat((x1, y1, za), (0, 0, zb - za), (0, y0 - y1, 0), 'overcast', **K); b.flat((-160, y1, za), (x1 + 160, 0, 0), (0, y0 - y1, 0), 'overcast', **K); b.flat((x1, y1, zb), (-160 - x1, 0, 0), (0, y0 - y1, 0), 'overcast', **K); z = (gap[0] + gap[1]) / 2; b.lamp((W * .3, h * .75, z), (.60, .66, .70), 190, 1.5, False); b.lamp((W * .2, h * .3, z), (.60, .66, .70), 120, .8, False)
    else: S(-D, D)
    for z in np.linspace(-D, D, n + 2)[1:-1]:
        b.beam((-W, h - 4, z), (W, h - 4, z), 12, 13, (0, 1, 0), pal=wood, ends=(0, 0)); b.beam((0, T - 6, z), (0, h, z), 9, 9, (0, 0, 1), pal=wood, ends=(0, 0)); [b.beam((0, T - 7, z), (s * W, h - 5, z), 10, 10, (0, 0, 1), pal=wood, ends=(0, 0)) for s in (-1, 1)]
        if frame: [b.beam((s * (W - 2), h - 6, z), (s * (W - 2), 0, z), 13, 13, (0, 0, 1), pal=wood) for s in (-1, 1)]; [b.beam((s * (W - 4), h - 50, z), (s * (W - 48), h - 8, z), 8, 8, (0, 0, 1), pal=wood) for s in (-1, 1)]
    [b.beam((s * W * .5, h + G * .5 - 6, -D), (s * W * .5, h + G * .5 - 6, D), 8, 8, (0, 1, 0), pal=wood, ends=(0, 0)) for s in ((-1, 1) if not gap else (-1,))]; b.beam((0, T - 6, -D), (0, T - 6, D), 10, 11, (0, 1, 0), pal=wood, ends=(0, 0))
    b.frame((door, 0, D), 180); framed(b, 60, 100, thick=11, out=8, skin=('slabs', {}) if stone else 'timber', **({} if stone else dict(pal=wood))); b.frame(); return b.doorway((door, 0, D), 180)
def openfire(b, x, z, k=1., pot_=True, y=0.):
    """on the floor, in a ring of stones, as nobody has built a chimney"""
    b.disc((x, y + 1.2, z), (0, 1, 0), 30 * k, 'coal', sides=12); r = np.random.default_rng(int(x * 7 + z) % 999)
    for t in np.linspace(0, 6.283, 11)[:-1]: b.turned([(.1, 11 * k), (6 * k, 9 * k), (8 * k, 4 * k), (7.5 * k, -2)], 'boulders', 7, (x + np.cos(t) * 31 * k, z + np.sin(t) * 31 * k), rough=lambda P: 1.3 * noise(P, 9, 2, 5))
    for t in (.3, 1.5, 2.6): d = vec(np.cos(t), 0, np.sin(t)) * 19 * k; b.tube([vec(x, y + 6 * k, z) - d, vec(x, y + 9 * k, z) + d], 4 * k, 'bark', 7, up=(0, 1, 0), caps=(1, 1), pal='grey')
    b.disc((x, y + 3.5, z), (0, 1, 0), 17 * k, 'ember', sides=10, wear=0); [b.card((x + a, y + 5 + hh * k, z + c), 24 * k, hh * k + 6, t, 'flame', wear=0, dens=1.6) for a, c, hh, t in ((-4, 2, 22, 10), (5, -3, 17, 70), (0, 0, 14, 130))]; b.lamp((x, y + 30 * k, z), (1., .56, .26), 175 * k, 1.7 * k); b.box(x - 26 * k, 0, z - 26 * k, x + 26 * k, 16 * k, z + 26 * k)
    if pot_: [b.beam((x, y + 92 * k, z), (x + a * k, y, z + c * k), 3.4, pal='tar') for a, c in ((38, 14), (-34, 20), (0, -40))]; b.beam((x, y + 90 * k, z), (x, y + 52 * k, z), 1.8, skin='iron'); b.turned([(11 * k, y + 50 * k), (12.4 * k, y + 52 * k), (11 * k, y + 47 * k), (15 * k, y + 40 * k), (13 * k, y + 31 * k), (4 * k, y + 28 * k)], 'iron', 11, (x, z))
    return b
def rushes(b, x, z, w, d, seed=1):
    """old straw on the floor"""
    return b.patch(lambda u, v: np.stack([x + (u - .5) * w * (1 + .10 * np.sin(v * 9 + seed)), 1.2 + 2.4 * np.clip(np.minimum(np.minimum(u, 1 - u), np.minimum(v, 1 - v)) * 6, 0, 1) - 1.4 * (np.minimum(np.minimum(u, 1 - u), np.minimum(v, 1 - v)) < .01), z + (v - .5) * d * (1 + .12 * np.sin(u * 7 + seed))], -1), (w, d), 'dung', 6, 6, wear=.2)
def pallet(b, x, z, turn=0., col='#57503f', L=96, w=44, used=True):
    b.frame((x, 0, z), turn); b.patch(lambda u, v: np.stack([(u - .5) * w, 13 * (1 - np.abs(2 * u - 1) ** 5) * (1 - np.abs(2 * v - 1) ** 9) + 1.2 * np.sin(v * 13), (v - .5) * L], -1), (w, L), 'dung', 8, 8, wear=.2)
    if used: b.patch(lambda u, v: np.stack([(u - .5) * (w + 5), 15.5 - 14 * np.abs(2 * u - 1) ** 6 + 1.5 * np.sin(v * 9 + u * 5), -L * .16 + v * L * .60], -1), (w + 6, L * .6), ('drabcloth', dict(col=col)), 8, 7)
    b.box(-w / 2, 0, -L / 2, w / 2, 12, L / 2, 'wood'); return b.frame()
def shelf(b, x, y, z, turn, w=80, what='pots'):
    b.frame((x, 0, z), turn); b.beam((-w / 2, y, 9), (w / 2, y, 9), 17, 3.4, (0, 1, 0), pal='tar'); [b.beam((s * w * .38, y - 2, 2), (s * w * .38, y - 14, 2), 4, 4, (0, 0, 1), pal='tar') for s in (-1, 1)]; [pot(b, a * w, 9, y + 1.8, k) for a, k in ((-.36, .5), (-.12, .38), (.30, .46))]; return b.frame()
def longtable(b, x, z, turn=0., w=150, seats=True, laid=True):
    b.frame((x, 0, z), turn); b.beam((-w / 2, 29, 0), (w / 2, 29, 0), 42, 5, (0, 1, 0), ('planks', dict(pal='tar', wide=13.)), solid='wood'); [b.beam((s * w * .36, 27, t * 14), (s * w * .36, 0, t * 17), 6, pal='tar') for s in (-1, 1) for t in (-1, 1)]; [b.beam((s * w * .36, 9, -16), (s * w * .36, 9, 16), 4, pal='tar') for s in (-1, 1)]; b.box(-w / 2 + 3, 0, -19, w / 2 - 3, 28, 19)
    if seats: [(b.beam((-w * .46, 17, s * 38), (w * .46, 17, s * 38), 14, 4.5, (0, 1, 0), pal='tar', solid='wood'), [b.beam((e * w * .38, 15, s * 38), (e * w * .38, 0, s * 38), 5, 11, (0, 0, 1), pal='tar') for e in (-1, 1)]) for s in (-1, 1)]
    if laid: candle(b, w * .08, 31.5, -4, .8); pot(b, -w * .22, 5, 31.5, .42); [b.turned([(6.6, 35), (3.6, 32)], 'timber', 9, (a * w, c), pal='grey') for a, c in ((-.38, -10), (.30, 11), (.40, -9))]
    return b.frame()
def drip(b, x, z): bucket(b, x, z, 0, .8); return b
def banner(b, x, y, z, turn, w=44, h=120): return torn(b, (x, y, z), w, h, turn)
# ---------------------------------------------------------------- the hall in the keep
def keep():
    """as long as a barn and about as warm"""
    b = Build(4001); W, D, H = 230, 330, 214; P = 'coursed'; q = dict(solid='wall_nograb', pal='keep'); b.wall((-W, -D), (W, -D), 0, H, P, **q); b.wall((W, -D), (W, D), 0, H, P, **q); b.wall((W, D), (-W, D), 0, H, P, ((W - 30, 0, 60, 100),), **q); b.wall((-W, D), (-W, -D), 0, H, P, **q); b.flat((-W, 0, -D), (2 * W, 0, 0), (0, 0, 2 * D), 'slabfloor', pal='keep', solid='stone'); b.flat((-W, H, D), (2 * W, 0, 0), (0, 0, -2 * D), 'planks', pal='tar', wide=22., solid='wall_nograb', along='v')
    [b.beam((-W, H - 9, z), (W, H - 9, z), 18, 19, (0, 1, 0), pal='tar', ends=(0, 0)) for z in (-250, -125, 0, 125, 250)]; [b.beam((x, H - 24, -D), (x, H - 24, D), 15, 15, (0, 1, 0), pal='tar', ends=(0, 0)) for x in (-122, 122)]
    for x in (-122, 122):
        for z in (-190, -20, 150): b.turned([(15, H - 30), (26, H - 32), (26, H - 40), (17, H - 54), (17, 34), (25, 22), (25, 0)], ('coursed', dict(pal='keep', row=20., wide=34.)), 10, (x, z), solid='wall_nograb')
    for x, z in ((-122, -190), (122, -190), (-122, 150)): t = 90 * np.sign(x); banner(b, x - np.sign(x) * 19, H - 40, z, -t, 40, 104)
    b.frame((0, 0, D), 180); framed(b, 60, 100, thick=13, out=9, skin=('slabs', {})); b.frame(); b.doorway((0, 0, D), 180)
    # the long hearth, and as much fire as they allow themselves: at one end of it
    b.beam((0, 5, 0), (0, 5, 170), 70, 12, (0, 1, 0), SL, end=SL, solid='stone'); b.flat((-27, 11.4, 8), (54, 0, 0), (0, 0, 154), 'coal', wear=0); openfire(b, 0, 64, .8, True, 11)
    longtable(b, -174, 40, 90, 190); longtable(b, 174, 70, 90, 150, laid=False)
    # the end where they sit
    for y1, x, z in ((9, 158, -D + 122), (18, 140, -D + 96)): b.flat((-x, y1, -D), (2 * x, 0, 0), (0, 0, z + D), 'slabfloor', pal='keep', solid='stone'); b.wall((-x, z), (x, z), y1 - 9, y1, 'slabs', solid='stone'); b.wall((x, z), (x, -D), y1 - 9, y1, 'slabs', solid='stone'); b.wall((-x, -D), (-x, z), y1 - 9, y1, 'slabs', solid='stone')
    b.flat((-66, H - 34, -D + 2.5), (132, 0, 0), (0, -150, 0), 'rags', col='#4c201a', two=True, wear=.3); b.beam((-74, H - 32, -D + 4), (74, H - 32, -D + 4), 6, pal='tar')
    for x, cover in ((-38, False), (38, True)): chair_(b, x, -D + 40, 18, cover)
    # windows high up, one boarded; what the roof lets in
    [day(b, (s * (W - 1), 128, z), -90 * s, 30, 56, .9) for s in (-1, 1) for z in (-105, 65)]; day(b, (W - 1, 128, 235), -90, 30, 56, .7); [b.beam((-W + 3, 124 + 14 * i, 210), (-W + 3, 128 + 14 * i, 262), 11, 4, (0, 1, 0), pal='grey') for i in range(5)]
    [drip(b, x, z) for x, z in ((92, 208), (-84, 262))]; [rushes(b, x, z, w, d, i) for i, (x, z, w, d) in enumerate(((-60, 170, 150, 120), (80, 100, 90, 130), (-176, 40, 90, 200), (170, -110, 100, 110)))]
    # the stair to the tower where the King is. A bar on it, and a chain round the bar; on this side
    b.frame((-W, 0, -224), 90); framed(b, 56, 96, thick=13, out=9, skin=('slabs', {})); b.beam((0, 96, 2), (0, 0, 2), 56, 5, (0, 0, 1), ('studded', dict(bands=3)), end='timber', solid='wall_nograb'); b.beam((-42, 54, 9), (42, 54, 9), 9, 8, (0, 1, 0), pal='tar'); [b.beam((s * 38, 62, 7), (s * 38, 46, 7), 5, 15, (0, 0, 1), skin='iron', end='iron') for s in (-1, 1)]; [b.tube([(np.sin(t) * 5 + x, 54 + np.cos(t) * 8, 14) for t in np.linspace(0, 6.283, 9)], 1.6, 'iron', 5, up=(0, 0, 1)) for x in (-12, -4, 4, 12)]; b.frame()
    [b.lamp(p, (1., .60, .30), 130, 1.) for p in ((-90, 70, -250), (90, 70, -250))]; [stand(b, s * 98, -D + 74, 9) for s in (-1, 1)]; return b
def stand(b, x, z, y=0.):
    b.turned([(2, y + 58), (2, y + 8), (9, y + 3), (10, y)], 'iron', 8, (x, z)); b.disc((x, y + 58, z), (0, 1, 0), 8, 'iron', sides=8); candle(b, x, y + 58, z, 1.); return b
def chair_(b, x, z, y, covered):
    """two of them. Over one there's a sheet"""
    b.frame((x, y, z)); S = dict(pal='tar'); b.beam((0, 26, -2), (0, 0, -2), 46, 38, (0, 0, 1), 'planks', end='planks', solid='wood', **S); b.beam((0, 104, -20), (0, 0, -20), 46, 7, (0, 0, 1), 'planks', end='timber', solid='wall_nograb', **S); [b.beam((s * 23, 116, -20), (s * 23, 0, -20), 8, 9, (0, 0, 1), **S) for s in (-1, 1)]; [b.beam((s * 23, 46, -18), (s * 23, 46, 19), 7, 5, (0, 1, 0), **S) for s in (-1, 1)]; [b.beam((s * 23, 46, 16), (s * 23, 0, 16), 6, 6, (0, 0, 1), **S) for s in (-1, 1)]
    if not covered: b.patch(lambda u, v: np.stack([(u - .5) * 38, 26 + 6 * (1 - np.abs(2 * u - 1) ** 4) * (1 - np.abs(2 * v - 1) ** 4), -16 + 33 * v], -1), (38, 34), ('drabcloth', dict(col='#5a302a')), 6, 6)
    else: f = lambda u, v: np.stack([(u - .5) * (54 + 10 * np.clip(v - .4, 0, 1) + 2.4 * np.sin(v * 9)), np.interp(v, [0, .0625, .125, .4375, .625, 1], [118, 120, 114, 54, 49, 1]) - 6 * (np.abs(2 * u - 1) ** 3) * (v < .5), np.interp(v, [0, .0625, .125, .4375, .625, 1], [-28, -21, -12, -11, 24, 28]) + 2.2 * np.sin(u * 21 + v * 3)], -1); b.patch(f, (58, 150), ('drabcloth', dict(col='#8d8778')), 12, 16, two=True); [b.patch(lambda u, v, s=s: np.stack([s * (28 + 2 * np.sin(u * 14)), np.interp(u, [0, .55, 1], [118, 50, 47]) * (1 - v) + 1.5 * v, np.interp(u, [0, .55, 1], [-26, -10, 23]) * (1 - v) + (-26 + 52 * u) * v], -1), (52, 90), ('drabcloth', dict(col='#827c6e')), 8, 6, two=True) for s in (-1, 1)]
    return b.frame()
# ---------------------------------------------------------------- the village
def alehouse():
    b = Build(4011); W, D = 170, 150; nave(b, W, D, 112, 74, 'limed', 'planks', 'planks', 40, 3, wk=dict(tone=.58, bare=.42), fk=dict(pal='tar', wide=17., along='u'), rk=dict(pal='tar', wide=16., along='u'))
    hearth(b, -W + 1, -30, 90, 96, 150, 'boulders', 'field', 'tar'); b.beam((60, 40, -84), (166, 40, -84), 30, 6, (0, 1, 0), ('planks', dict(pal='tar', wide=15.)), solid='wood'); b.wall((60, -72), (166, -72), 0, 38, 'planks', pal='tar', wide=13., solid='wall_nograb'); b.wall((60, -98), (60, -72), 0, 38, 'planks', pal='tar', wide=13., solid='wall_nograb'); candle(b, 82, 43, -86, .9); [b.turned([(5, 53), (5.4, 52), (5, 43)], 'timber', 9, (x, z), pal='grey') for x, z in ((104, -80), (118, -90), (150, -82))]
    for x, z, y in ((82, -128, 16), (124, -128, 16), (152, 20, 0)): barrel(b, x, z, y, .95)
    b.beam((64, 12, -128), (142, 12, -128), 34, 8, (0, 1, 0), pal='tar'); [b.beam((x, 9, -128), (x, 0, -128), 8, 26, (0, 0, 1), pal='tar') for x in (72, 134)]; shelf(b, 112, 82, -D + 1, 0, 96)
    longtable(b, -52, 60, 12, 120); table(b, 84, 36, -20, 62, 44, pal='grey'); stool(b, 52, 62, pal='grey'); stool(b, 118, 66, pal='grey'); stool(b, -108, 10, pal='grey')
    day(b, (W - 1, 44, -20), -90, 34, 34, .9); day(b, (-W + 1, 44, 96), 90, 34, 34, .9); day(b, (-40, 44, -D + 1), 0, 38, 34, .8); [rushes(b, *p, i) for i, p in enumerate(((-60, -70, 130, 100), (60, 110, 120, 60)))]; bucket(b, -26, -116); woodpile(b, -160, -120, -128, 2); lantern(b, (0, 104, 50), 16, 1., '#e09840', 170, 1.1); return b
def longhouse():
    """the people at one end, the cow at the other, for the warmth of her"""
    b = Build(4021); W, D = 118, 220; nave(b, W, D, 114, 84, 'limed', 'earth', 'oldthatch', 0, 4, wk=dict(tone=.52, bare=.5, pal=('#2e281f', '#5c5240', '#857861', '#a59880', '#bfb49c')), rk=dict(mossy=0., row=70.)); openfire(b, -4, 24, .95)
    # hers
    hurdle(b, (-W, -78), (-26, -78), 44, 2); hurdle(b, (34, -78), (W, -78), 44, -2); rushes(b, 0, -150, 210, 130, 3); b.beam((-84, 20, -D + 26), (84, 20, -D + 26), 30, 5, (0, 1, 0), pal='tar'); [b.beam((-84, 30, -D + z), (84, 30, -D + z), 5, 18, (0, 1, 0), 'planks', pal='tar') for z in (12, 40)]; [b.beam((x, 26, -D + 26), (x, 0, -D + 26), 7, 26, (0, 0, 1), pal='tar') for x in (-74, 74)]; b.turned([(.1, 40), (30, 34), (46, 24)], 'dung', 10, (0, -D + 26)); cow(b, 30, -142, 200)
    pallet(b, -86, 150, 0, '#5a4c40'); pallet(b, 84, 158, 0, '#4c4e48'); pallet(b, 84, 40, 0, '#4e4438', 80, 38, False); table(b, -80, 36, 90, 66, 38, pal='grey', set_=False); stool(b, -52, 66, pal='grey'); stool(b, 40, 70, pal='grey'); shelf(b, -W + 1, 66, 84, 90, 70); bucket(b, 100, 104); sack3(b, 92, -44); day(b, (W - 1, 40, 90), -90, 26, 26, .8); day(b, (-W + 1, 40, -20), 90, 26, 26, .7); day(b, (0, 74, -D + 1), 0, 30, 30, .7)
    b.lamp((0, 60, -140), (.6, .6, .56), 120, .6, False); [b.beam((x, 110, 12), (x, 70, 12), 1.2, skin='rope') for x in (30, 44, 58)]; [b.card((x, 72, 12), 13, 22, t, 'sprig', wear=0) for x in (30, 44, 58) for t in (10, 80)]; return b
def sack3(b, x, z): return [(b.tube([(x + a, 34 * k, z + c), (x + a, 26 * k, z + c), (x + a, 0, z + c)], [4, 13 * k, 15 * k], ('drabcloth', dict(col='#6a5f4c')), 9, up=(0, 0, 1), caps=(1, 0), cap='rope'), b.box(x + a - 11, 0, z + c - 11, x + a + 11, 28, z + c + 11)) for a, c, k in ((0, 0, 1.), (-26, 8, .85))] and b
def oval(b, path, R, skin, sides=10, **k):
    """a tube that's wider than it's high, or the other way. R: (half its width, half its height), or one number, at each point"""
    w, h = np.array([np.broadcast_to(r, 2) for r in R], float).T if np.ndim(R) or isinstance(R, list) else (np.full(len(path), float(R)),) * 2; P = np.array(path, float); a_ = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]); a_ /= a_[-1]
    return b.tube(path, lambda a, v: 1 / np.sqrt((np.cos(a) / np.interp(v, a_, h)) ** 2 + (np.sin(a) / np.interp(v, a_, w)) ** 2), skin, sides, **k)
def cow(b, x, z, turn):
    """lying down. She's thin"""
    b.frame((x, 0, z), turn); C = ('drabcloth', dict(col='#5e4a3a')); oval(b, [(0, 26, -52), (0, 27, -44), (0, 28, -20), (0, 29, 6), (0, 31, 26), (0, 33, 36)], [(3, 4), (17, 17), (24, 23), (22, 21), (17, 17), (9, 11)], C, 11, up=(0, 1, 0), caps=(1, 1), cap=C, rough=lambda P: .8 * np.sin(P[..., 2] * .7) * (np.abs(P[..., 2]) < 26)); oval(b, [(0, 34, 26), (0, 44, 42), (0, 48, 50)], [(10, 12), (8, 10), (7, 8)], C, 9, up=(0, 1, 0)); oval(b, [(0, 50, 44), (0, 49, 54), (0, 42, 66), (0, 38, 72)], [(6, 7), (8, 8.5), (5.4, 5.8), (4.8, 4.4)], C, 9, up=(0, 1, 0), caps=(1, 1), cap=C)
    for s in (-1, 1): oval(b, [(s * 6, 54, 48), (s * 12, 57, 49), (s * 15, 63, 51)], [2.2, 1.9, .4], 'bone', 6, up=(0, 0, 1)); oval(b, [(s * 6, 51, 47), (s * 13, 50, 45), (s * 18, 46, 45)], [(2, 2), (4, 1.6), (.8, .5)], C, 6, up=(0, 0, 1)); oval(b, [(s * 17, 12, 24), (s * 20, 6, 38), (s * 15, 4, 48), (s * 12, 4, 38)], [6, 4.6, 3.6, 3.], C, 7, up=(0, 1, 0), caps=(1, 1), cap=C); oval(b, [(s * 22, 14, -26), (s * 27, 8, -8), (s * 24, 4, 4)], [9, 6, 3.4], C, 7, up=(0, 1, 0), caps=(1, 1), cap=C); b.disc((s * 7.2, 47.5, 56), (s, .2, .5), 1.5, 'black', sides=7, wear=0)
    b.box(-24, 0, -50, 24, 48, 60); return b.frame()
def cot():
    """one room. There were seven of them in it"""
    b = Build(4031); W, D = 96, 100; nave(b, W, D, 106, 66, 'limed', 'earth', 'oldthatch', -10, 2, wk=dict(tone=.50, bare=.6, pal=('#2e281f', '#574d3b', '#7d705a', '#9d9078', '#b8ac94')), rk=dict(mossy=0., row=60.)); openfire(b, 6, -14, .72); pallet(b, -70, -46, 0, '#54493c', 92, 42); pallet(b, 66, 42, 0, '#4a4a44', 84, 40); pallet(b, 68, -60, 0, '#4a4038', 60, 34, False); cradle(b, -22, -78)
    b.beam((-W + 14, 26, 44), (-W + 14, 26, 88), 24, 4, (0, 1, 0), pal='grey'); [b.beam((-W + 14, 24, z), (-W + 14, 0, z), 18, 5, (0, 0, 1), pal='grey') for z in (50, 82)]; pot(b, -W + 14, 58, 28, .5); b.box(-W, 0, 42, -W + 27, 27, 90); stool(b, -32, 22, pal='grey'); bucket(b, 22, 76); day(b, (W - 1, 38, -8), -90, 24, 24, .8); day(b, (30, 40, -D + 1), 0, 24, 24, .8); return b
def cradle(b, x, z):
    """nothing in it"""
    b.frame((x, 0, z), 20); [b.beam((s * 13, 14, -20), (s * 13, 14, 20), 3, 15, (0, 1, 0), 'planks', pal='grey') for s in (-1, 1)]; [b.beam((0, h, s * 20), (0, 5, s * 20), 26, 3, (0, 0, 1), 'planks', pal='grey') for s, h in ((-1, 30), (1, 22))]; b.flat((-12, 7, -19), (24, 0, 0), (0, 0, 38), 'dung'); [b.tube([(np.sin(t) * 22, 23 - 22 * np.cos(t), s * 17) for t in np.linspace(-.8, .8, 6)], 1.9, 'timber', 6, up=(0, 0, 1), caps=(1, 1), pal='grey') for s in (-1, 1)]; b.box(-14, 0, -21, 14, 24, 21); return b.frame()
def blackhouse():
    """stone below, turf above, and smoke all through"""
    b = Build(4041); W, D = 104, 150; nave(b, W, D, 104, 64, 'boulders', 'earth', 'oldthatch', 0, 3, frame=False, wk=dict(pal='cot'), rk=dict(mossy=0., row=64., pal=('#0e0b08', '#231c14', '#3d3224', '#574935', '#705f48'))); openfire(b, 0, 8, .85); pallet(b, -72, -98, 0, '#4c463c'); pallet(b, 72, -98, 0, '#4a3c34'); loom(b, 72, 20); stool(b, 34, 28, pal='grey'); stool(b, -40, 34, pal='grey'); peat(b, -78, 100); shelf(b, -W + 1, 50, 20, 90, 66); bucket(b, 78, 112); sack3(b, 8, -128); day(b, (0, 86, -D + 1), 0, 24, 24, .9); day(b, (-W + 1, 40, -34), 90, 20, 22, .8); return b
def loom(b, x, z):
    """leaning on the wall, with something grey on it that's been the same length since autumn"""
    b.frame((x + 18, 0, z), -90); [b.beam((s * 30, 74, -4), (s * 34, 0, 12), 5, pal='tar') for s in (-1, 1)]; b.beam((-36, 72, -3), (36, 72, -3), 5, pal='tar'); b.beam((-33, 24, 7), (33, 24, 7), 3.4, pal='tar'); b.flat((-26, 70, -1), (52, 0, 0), (0, -24, 5), ('drabcloth', dict(col='#6c675c')), two=True); [(b.beam((x_, 47, 4), (x_, 11, 10), .8, skin='rope', ends=(0, 0)), b.turned([(.1, 12), (2.8, 9), (.1, 5)], 'clay', 6, (x_, 10))) for x_ in np.linspace(-24, 24, 9)]; b.box(-34, 0, -4, 34, 70, 13); return b.frame()
def church():
    b = Build(4051); W, D = 120, 260; nave(b, W, D, 130, 96, 'coursed', 'slabfloor', 'planks', 0, 5, frame=False, gap=(-60, 70), stone=True, wk=dict(pal='field'), fk=dict(pal='field'), rk=dict(pal='tar', wide=18., along='u'), west=((D + 126 - 30, 0, 60, 100),))
    b.frame((-W, 0, -126), 90); framed(b, 60, 100, thick=11, out=8, skin=('slabs', {})); b.frame(); b.doorway((-W, 0, -126), 90, 'stair')          # down to the dead
    # benches: fewer than there were, some of them having been cold nights
    for z in (-120, -72, -24, 24, 72, 120):
        for s in (-1, 1):
            if (z, s) in ((-24, 1), (24, 1), (120, -1), (-120, -1)): continue
            t = 14 if (z, s) == (72, 1) else 0; b.frame((s * 66, 0, z), t); b.beam((-42, 18, 0), (42, 18, 0), 16, 4.5, (0, 1, 0), pal='grey', solid='wood'); b.beam((-42, 38, 10), (42, 38, 10), 4, 14, (0, 1, 0), 'planks', pal='grey'); [b.beam((e * 38, 44, 10), (e * 38, 0, 10), 6, 5, (0, 0, 1), pal='grey') for e in (-1, 1)]; [b.beam((e * 38, 17, 0), (e * 38, 0, 0), 6, 15, (0, 0, 1), pal='grey') for e in (-1, 1)]; b.box(-42, 0, -8, 42, 20, 13); b.frame()
    for y1, z in ((8, -D + 100), (16, -D + 78)): b.flat((-W, y1, -D), (2 * W, 0, 0), (0, 0, z + D), 'slabfloor', pal='field', solid='stone'); b.wall((-W, z), (W, z), y1 - 8, y1, 'slabs', solid='stone')
    b.beam((-44, 50, -D + 34), (44, 50, -D + 34), 34, 7, (0, 1, 0), 'slabs', end='slabs'); [b.beam((s * 30, 48, -D + 34), (s * 30, 16, -D + 34), 16, 26, (0, 0, 1), 'slabs', end='slabs') for s in (-1, 1)]; b.box(-44, 16, -D + 16, 44, 54, -D + 52); b.flat((-26, 54.2, -D + 16), (52, 0, 0), (0, 0, 36.5), ('drabcloth', dict(col='#7e786a'))); b.flat((-26, 54.2, -D + 52.4), (52, 0, 0), (0, -26, 0), 'rags', col='#5a5448', two=True); [candle(b, x, 54, -D + 32, k) for x, k in ((-34, 1.1), (-22, .7), (34, .9))]
    b.wall((-24, -D + 1.5), (24, -D + 1.5), 74, 170, 'overcast', wear=0, solid=None); [b.beam((x, 172, -D + 3), (x, 72, -D + 3), 4, 4, (0, 0, 1), skin='iron') for x in (-8, 8)]; [b.beam((-25, y, -D + 3), (25, y, -D + 3), 3, 4, (0, 1, 0), skin='iron') for y in (98, 124, 150)]; b.frame((0, 0, -D)); [b.beam((s * 28, 178, 2), (s * 28, 68, 2), 9, 9, (0, 0, 1), 'slabs', end='slabs') for s in (-1, 1)]; b.beam((-34, 178, 2), (34, 178, 2), 11, 10, (0, 1, 0), 'slabs', end='slabs'); b.beam((-34, 68, 3), (34, 68, 3), 12, 8, (0, 1, 0), 'slabs', end='slabs'); b.frame(); b.lamp((0, 120, -D + 60), (.62, .68, .72), 130, 1.1, False)
    [day(b, (s * (W - 1), 46, z), -90 * s, 26, 66, .7) for s, z in ((-1, -30), (-1, 110), (1, -150), (1, 150))]
    # what came down, and the water that has come in after it
    heap(b, 74, 4, .55, 4053, 0); [b.beam(p, q, 9, pal='tar') for p, q in (((30, 4, -34), (104, 40, 26)), ((52, 5, 48), (90, 9, -30)))]; b.disc((22, .8, 8), (0, 1, 0), 26, 'murkwater', sides=14); b.box(48, 0, -30, 118, 30, 40); weeds(b, [(100, 0, -20), (60, 0, 42), (112, 0, 48)], 8, .8)
    # three of them, under sheets, along the wall
    [shroud(b, -90, z, 0, k) for z, k in ((172, 1.), (210, .7))]; stand(b, 60, -D + 62, 16); stand(b, -66, -D + 62, 16); return b
def shroud(b, x, z, turn, k=1.):
    b.frame((x, 0, z), turn); b.patch(lambda u, v: np.stack([(u - .5) * 86 * k, np.clip((13 + 3 * np.sin(u * 5 + .6) + 4 * np.exp(-((u - .1) / .06) ** 2) + 3 * np.exp(-((u - .95) / .04) ** 2)) * k * (1 - np.abs(2 * v - 1) ** 4) * (1 - np.abs(2 * u - 1) ** 14), .6, 99), (v - .5) * 27 * k], -1), (86 * k, 34 * k), ('drabcloth', dict(col='#8a8474')), 16, 8); [b.tube([(e * 24 * k, .5, -12.5 * k), (e * 24 * k, 15 * k, -4 * k), (e * 24 * k, 15 * k, 4 * k), (e * 24 * k, .5, 12.5 * k)], .9, 'rope', 5, up=(1, 0, 0)) for e in (-1, 1)]; b.box(-42 * k, 0, -13 * k, 42 * k, 15 * k, 13 * k); return b.frame()
ALL = dict(keep=keep, alehouse=alehouse, longhouse=longhouse, cot=cot, blackhouse=blackhouse, church=church)
AMB = dict(keep=(.30, .30, .31), church=(.23, .24, .25), alehouse=(.23, .225, .22), longhouse=(.235, .23, .225), cot=(.25, .245, .24), blackhouse=(.22, .215, .21))
def make(name):
    s = Site(name, inside=True, sun=None, amb=AMB[name], weather=dict(green=0, damp=.3, grime=.45)); b = both(ALL[name]())
    b.lamps = [(p, (c * .62 + c.mean() * .38) * (.72 if name == 'church' else .84), R, t) for p, c, R, t in b.lamps]; s.put(b, name='door', to='ringstead.' + name)
    for t in s.things:
        if t['id'] == 'door_stair_door': t['settings'].update(leads_to='catacombs.church_stair', opens_when='catacombs.bar.on', says="It won't move. It's barred,\nand not on this side.")
    return s
