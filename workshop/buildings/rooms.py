"""Insides. A house's inside is a place of its own, as in the original: rooms with what stands in them, and the door back out."""
from buildings.parts import *
DAY = '#cfe2ee'
def square(b, W, D, H, wall='plaster', floor='planks', ceil='planks', door=0., w=60, h=100, joists=5, posts=True, wood='dark', fk={}, ck={}, open_=False, **k):
    """W, D half its size; its door in the wall to +z, door: how far from the middle"""
    hole = ((W - door - w / 2, 0, w, h),); q = dict(solid='wall_nograb', **k); b.wall((-W, -D), (W, -D), 0, H, wall, **q); b.wall((W, -D), (W, D), 0, H, wall, **q); b.wall((W, D), (-W, D), 0, H, wall, hole, **q); b.wall((-W, D), (-W, -D), 0, H, wall, **q)
    b.flat((-W, 0, -D), (2 * W, 0, 0), (0, 0, 2 * D), floor, solid='wood', **{**dict(along='u', wide=17.), **fk})
    if ceil: b.flat((-W, H, D), (2 * W, 0, 0), (0, 0, -2 * D), ceil, solid='wall_nograb', **{**dict(along='v', wide=17., pal=wood), **ck})
    for x in np.linspace(-W, W, joists + 2)[1:-1]: b.beam((x, H - 6, -D), (x, H - 6, D), 11, 13, ends=(0, 0), pal=wood)
    if posts:
        for x in (-W, W):
            for z in (-D, D): b.beam((x, H, z), (x, 0, z), 15, 15, (0, 0, 1), pal=wood)
        for p, r in (((-W, -D), (W, -D)), ((W, -D), (W, D)), ((-W, D), (-W, -D))): b.beam((p[0], 5, p[1]), (r[0], 5, r[1]), 5, 10, (0, 1, 0), pal=wood, ends=(0, 0)); b.beam((p[0], H - 5, p[1]), (r[0], H - 5, r[1]), 9, 11, (0, 1, 0), pal=wood, ends=(0, 0))
    b.frame((door, 0, D), 180); framed(b, w, h, thick=9, pal=wood); b.frame(); return b.doorway((door, 0, D), 180, open_=open_, w=w, h=h)
def round_(b, R, H, wall, floor='planks', dome=None, wood='dark', rough=None, fk={}, open_=True, top=None, **k):
    """round, its way out at +z. dome: [(radius, height)] of its ceiling from the wall inwards, and its skin"""
    g = np.arctan2(31, R) / (2 * np.pi); us = np.unique(np.concatenate([np.linspace(0, 1, 25), [.5 - g, .5 + g]])); t = 1 - 100 / H; b.tube([(0, H, 0), (0, 0, 0)], top or R, wall, us=us, vs=np.unique([0, t / 2, t, (1 + t) / 2, 1]), skip=((.5 - g * .99, .5 + g * .99, t, 1),), inward=True, solid='wall_nograb', rough=(lambda P: -rough(P)) if rough else None, **k)
    b.disc((0, 0, 0), (0, 1, 0), R + 12, floor, solid='wood', sides=24, **{**dict(along='u', wide=17.), **fk})
    if dome: prof, sk = dome; prof = sorted(prof, key=lambda p: -p[0]); b.turned(prof, sk, 24, solid='wall_nograb')
    z = np.sqrt(R * R - 31 ** 2) - 7; b.frame((0, 0, z), 180); [b.beam((s * 36, 104, -4), (s * 36, 0, -4), 14, 26, (0, 0, 1), pal=wood) for s in (-1, 1)]; b.beam((-48, 107, -4), (48, 107, -4), 15, 28, (0, 1, 0), pal=wood, bend=-5, n=4); b.frame(); return b.doorway((0, 0, z), 180, open_=open_)
def lamp_(b, p, k=1., col=(1., .64, .32), reach=110.): return b.lamp(p, col, reach, 1.15 * k)
def daylight(b, at, turn, w=40, h=46, r=0, wood='dark', k=1.): (round_window(b, at, turn, r, wood, DAY, 1.15) if r else window(b, at, turn, w, h, wood, col=DAY, bright=1.1)); b.lamp(yaw(turn) @ vec(0, h * .4, 34) + vec(*at), (.62, .70, .78), 80, .75 * k, False); return b
def candle(b, x, y, z, s=1.): b.tube([(x, y + 8 * s, z), (x, y, z)], 1.8 * s, 'bone', 6, caps=(1, 0), cap='bone', wear=0); [b.card((x, y + 16 * s, z), 5 * s, 8.5 * s, t, 'flame', wear=0, dens=2.4) for t in (20, 110)]; return lamp_(b, (x, y + 18 * s, z), .55, reach=80)
def hearth(b, x, z, turn=0., w=88, H=150, skin='rubble', pal='grey', mantel='dark', pot_=True, fire=True, **k):
    """a fireplace, its back against the wall at z; it looks to +z before it's turned"""
    b.frame((x, 0, z), turn); d = 34; q = dict(solid='wall_nograb', pal=pal, **k); i = w / 2 - 17
    for s in (-1, 1): X0, X1 = (-w / 2, -i) if s < 0 else (i, w / 2); b.wall((X0, d), (X1, d), 0, 62, skin, **q); b.wall((s * w / 2, d if s > 0 else 0), (s * w / 2, 0 if s > 0 else d), 0, 62, skin, **q); b.wall((s * i, 0 if s > 0 else d) if s < 0 else (s * i, 0), (s * i, 0) if s < 0 else (s * i, d), 0, 62, 'soot', **q)
    b.wall((-i, 2), (i, 2), 0, 62, 'soot', **q); b.wall((-w / 2, d), (w / 2, d), 52, 72, skin, solid=None, pal=pal, **k); b.four((-w * .30, H, 20), (w * .30, H, 20), (w / 2, 72, d), (-w / 2, 72, d), skin, **q); [b.four((s * w * .30, H, 20 if s > 0 else 0), (s * w * .30, H, 0 if s > 0 else 20), (s * w / 2, 72, 0 if s > 0 else d), (s * w / 2, 72, d if s > 0 else 0), skin, **q) for s in (-1, 1)]
    b.beam((-w / 2 - 8, 71, d - 1), (w / 2 + 8, 71, d - 1), 13, 10, (0, 1, 0), pal=mantel); b.flat((-w / 2 - 6, 3, 0), (w + 12, 0, 0), (0, 0, d + 26), 'slabstone', pal=pal, solid='stone'); b.flat((-w / 2 - 6, 3, d + 26), (w + 12, 0, 0), (0, -3, 0), 'slabstone', pal=pal)
    if fire:
        for x0, y0, x1, y1, zz in ((-17, 7, 14, 9, 14), (-13, 9, 18, 7, 23), (-10, 14, 12, 16, 18)): b.tube([(x0, y0, zz), (x1, y1, zz + 3)], 4.4, 'bark', 7, up=(0, 1, 0), caps=(1, 1), size=5., pal='grey')
        b.flat((-20, 4.5, 6), (40, 0, 0), (0, 0, 26), 'ember', wear=0); [b.card((xx, 14 + hh, zz), 26, hh + 8, t, 'flame', wear=0, dens=1.6) for xx, zz, hh, t in ((-4, 16, 26, 8), (6, 20, 20, -20), (0, 24, 15, 30))]; lamp_(b, (0, 26, 40), 1.7, (1., .52, .20), 135)
    if pot_: b.beam((0, 62, 18), (0, 44, 18), 1.6, skin='iron'); b.turned([(8, 45), (9, 46), (8, 43), (11, 38), (9, 32), (3, 30)], 'iron', 10, (0, 18))
    candle(b, -w * .36, 76, d + 1, .8); pot(b, w * .34, d, 76, .32); return b.frame()
def table(b, x, z, turn=0., w=74, d=42, h=29, pal='oak', set_=True):
    b.frame((x, 0, z), turn); b.beam((-w / 2, h - 2, 0), (w / 2, h - 2, 0), d, 4.5, (0, 1, 0), ('planks', dict(pal=pal, wide=11.)), solid='wood'); [b.beam((s * (w / 2 - 6), h - 4, t * (d / 2 - 6)), (s * (w / 2 - 5), 0, t * (d / 2 - 5)), 5.5, pal=pal) for s in (-1, 1) for t in (-1, 1)]; b.box(-w / 2 + 3, 0, -d / 2 + 3, w / 2 - 3, h - 1, d / 2 - 3)
    if set_: candle(b, w * .05, h, -3, .8); pot(b, -w * .30, -6, h, .42); b.turned([(6, h + 3), (3.4, h + .6)], 'clay', 9, (w * .28, 6)); b.disc((w * .28, h + 2, 6), (0, 1, 0), 5.6, 'clay', sides=9)
    return b.frame()
def stool(b, x, z, h=17, r=10, pal='oak'): b.lathe([(r, h), (r, h - 3.5)], 'timber', 9, (x, z), pal=pal, along='u'); b.disc((x, h, z), (0, 1, 0), r, 'sawn', sides=9); [b.beam((x + np.sin(a) * r * .6, h - 3, z + np.cos(a) * r * .6), (x + np.sin(a) * r * .95, 0, z + np.cos(a) * r * .95), 3.4, pal=pal) for a in (0, 2.1, 4.2)]; b.box(x - r * .7, 0, z - r * .7, x + r * .7, h, z + r * .7, 'wood'); return b
def bed(b, x, z, turn=0., cols=('#6e2a24', '#b39a68'), pal='oak', L=108, w=52):
    """its head at -z before it's turned"""
    b.frame((x, 0, z), turn); [b.beam((s * (w / 2), hh, t * L / 2), (s * (w / 2), 0, t * L / 2), 6, pal=pal) for s in (-1, 1) for t, hh in ((-1, 46), (1, 30))]; b.beam((-w / 2, 32, -L / 2), (w / 2, 32, -L / 2), 4, 22, (0, 1, 0), 'planks', pal=pal, along='v'); b.beam((-w / 2, 19, L / 2), (w / 2, 19, L / 2), 4, 14, (0, 1, 0), 'planks', pal=pal, along='v'); [b.beam((s * w / 2, 14, -L / 2), (s * w / 2, 14, L / 2), 4, 11, (0, 1, 0), pal=pal) for s in (-1, 1)]
    b.patch(lambda u, v: np.stack([(u - .5) * (w + 3), 24 - 9 * np.abs(2 * u - 1) ** 5 + 1.5 * np.sin(v * 9 + u * 4), -L * .22 + v * L * .70], -1), (w + 10, L * .7), ('cloth', dict(cols=cols, wide=13., along='v')), 9, 6); b.flat((-w / 2 + 2, 20, -L / 2 + 2), (w - 4, 0, 0), (0, 0, L * .4), ('cloth', dict(cols=('#c8bc9c',)))); b.tube([(-w * .36, 26, -L * .37), (0, 27, -L * .37), (w * .36, 26, -L * .37)], [5, 8, 5], ('cloth', dict(cols=('#cfc3a4',), fold=.5)), 8, up=(0, 1, 0), caps=(1, 1), cap=('cloth', dict(cols=('#cfc3a4',)))); b.box(-w / 2, 0, -L / 2, w / 2, 23, L / 2, 'wood'); return b.frame()
def cupboard(b, x, z, turn=0., w=62, h=96, d=22, what='jars', pal='dark'):
    b.frame((x, 0, z), turn); b.flat((-w / 2 + 3, h - 3, d - 5), (w - 6, 0, 0), (0, 6 - h, 0), ('shelf', dict(what=what)), dens=1.5); [b.beam((s * (w / 2 - 2), h, d / 2), (s * (w / 2 - 2), 0, d / 2), 5, d, (0, 0, 1), pal=pal) for s in (-1, 1)]; b.beam((-w / 2 - 3, h, d / 2 + 1), (w / 2 + 3, h, d / 2 + 1), d + 4, 6, (0, 1, 0), pal=pal); b.beam((-w / 2, 3, d / 2), (w / 2, 3, d / 2), d, 6, (0, 1, 0), pal=pal); b.box(-w / 2, 0, 0, w / 2, h, d); [pot(b, xx, d / 2, h + 3, s) for xx, s in ((-w * .28, .62), (w * .2, .48))]; return b.frame()
def carpet(b, x, z, w, d, turn=0., cols=None): b.frame((x, 0, z), turn); b.flat((-w / 2, 1., -d / 2), (w, 0, 0), (0, 0, d), 'rug', dens=1.5, wear=.3, **(dict(cols=cols) if cols else {})); return b.frame()
def herbs(b, P): 
    for x, y, z in P: L = b.r.uniform(9, 17); b.beam((x, y, z), (x, y - 6, z), .9, skin='rope', ends=(0, 0)); [b.card((x, y - 4, z), 15, L + 6, t, 'sprig', wear=0) for t in (0, 70)]
    return b
def cushion(b, x, z, c, r=17, y=0.): b.turned([(1, y + 10), (r * .7, y + 9), (r, y + 5), (r * .8, y)], ('cloth', dict(cols=(c, '#c0a468'), wide=9.)), 12, (x, z)); return b
