"""Corridors and yards drawn at 320 x 240 as the console would: three-point filter, a few lights, fog."""
from make import *
def three(im, u, v):
    a = np.asarray(im).astype(float) / 255; h, w = a.shape[:2]; u = u - .5; v = v - .5; i, j = np.floor(u).astype(int), np.floor(v).astype(int); f, g = (u - i)[..., None], (v - j)[..., None]
    g0 = lambda x, y: a[y % h, x % w]; A, B, C, D = g0(i, j), g0(i + 1, j), g0(i, j + 1), g0(i + 1, j + 1)
    return np.where(f + g < 1, A + f * (B - A) + g * (C - A), D + (1 - f) * (C - D) + (1 - g) * (B - D))
def view(floor, wall, ceil=None, end=None, foot=None, edge=None, prop=None, sky=((120, 160, 210), (200, 215, 225)), W=170., H=190., scale=(100, 100, 100), light=1.0, fog=(.1, .1, .1), far=1500.):
    """scale: units one 32-texel repeat takes, on the floor, walls, ceiling. Link is 44 units (child) to 68 (adult) high"""
    ww, hh = 320, 240; y, x = np.mgrid[0:hh, 0:ww]; dx, dy, dz = (x + .5 - ww / 2) / 208, (y + .5 - hh * .46) / 208, np.ones((hh, ww)); ya = np.radians(16); dx, dz = dx * np.cos(ya) + dz * np.sin(ya), -dx * np.sin(ya) + dz * np.cos(ya)
    ex, ey = -45., 85.; col = np.zeros((hh, ww, 3)); best = np.full((hh, ww), 1e9); L = 700.
    t = (y / hh)[..., None]; col[:] = np.array(sky[0]) / 255 * (1 - t) + np.array(sky[1]) / 255 * t
    def surf(T, u, v, im, sc, m, sh):
        nonlocal col, best
        k = im.width / 32 * sc, im.height / 32 * sc; c = three(im, u / k[0] * im.width, v / k[1] * im.height); ok = m & (T > 1) & (T < best) & (c[..., 3] > .5)
        f = np.clip(T / far, 0, 1)[..., None]; q = c[..., :3] * np.broadcast_to(sh, T.shape)[..., None] * light; q = q * (1 - f) + np.array(fog) * f; col = np.where(ok[..., None], q, col); best = np.where(ok, T, best)
    with np.errstate(all='ignore'):
        T = ey / dy; X, Z = ex + T * dx, T * dz; surf(T, X, Z, floor, scale[0], (np.abs(X) < W) & (Z < L), .72 + .28 * np.clip(1 - np.abs(X) / W, 0, 1) ** .6)
        if ceil is not None: T = (ey - H) / dy; X, Z = ex + T * dx, T * dz; surf(T, X, Z, ceil, scale[2], (np.abs(X) < W) & (Z < L), .5)
        for s, q in ((-1, .85), (1, 1.)):
            T = (s * W - ex) / dx; Y, Z = ey - T * dy, T * dz; m = (Y > 0) & (Y < H) & (Z < L) & (Z > 0); surf(T, Z * s, -Y, wall, scale[1], m, q * (.55 + .45 * np.clip(Y / H * 1.6, 0, 1)))
            if edge is not None: e = 100 * edge.height / 64; surf(T - .5, Z, H + 4 - Y, edge, 50 if edge.width == 64 else 50, m & (Y > H - e + 6) & (Y < H + 3), q)
        T = L / dz; X, Y = ex + T * dx, ey - T * dy; surf(T, X + W, H - Y, end or wall, scale[1], (np.abs(X) < W) & (Y > 0) & (Y < H), .8)
        if prop is not None:
            for bx, bz, s, im in prop:   # a cube of side s
                for ax in (0, 1, 2):
                    if ax == 0: T = (bz - s / 2) / dz; X, Y = ex + T * dx, ey - T * dy; surf(T, (X - bx + s / 2), (s - Y), im, s * 32 / im.width, (np.abs(X - bx) < s / 2) & (Y > 0) & (Y < s), .95)
                    if ax == 1: q = bx - s / 2 if ex < bx - s / 2 else bx + s / 2; T = (q - ex) / dx; Y, Z = ey - T * dy, T * dz; surf(T, (Z - bz + s / 2), (s - Y), im, s * 32 / im.width, (np.abs(Z - bz) < s / 2) & (Y > 0) & (Y < s), .7)
                    if ax == 2: T = (ey - s) / dy; X, Z = ex + T * dx, T * dz; surf(T, X - bx + s / 2, Z - bz + s / 2, im, s * 32 / im.width, (np.abs(X - bx) < s / 2) & (np.abs(Z - bz) < s / 2), 1.1)
    return Image.fromarray((np.clip(np.floor(col * 31 + .5) / 31, 0, 1) * 255).astype(np.uint8))
def scenes(g):
    d = dict(fog=(.05, .05, .04)); o = dict(fog=(.62, .70, .74), far=2600.)
    return [('temple', view(g['flagstones'], g['brick_olive'], g['planks_brown'], end=g['panel_spiral'], edge=g['ivy_drape'], prop=[(75, 330, 60, g['crate'])], scale=(110, 85, 100), **d)),
     ('fire', view(g['lava_crust'], g['fire_brick'], g['crag_grey'], end=g['iron_plate'], prop=[(60, 330, 70, g['iron_plate'])], scale=(120, 85, 130), light=1.05, fog=(.35, .08, .02))),
     ('house', view(g['floorboards_honey'], g['plaster_timber'], g['log_wall'], prop=[(-70, 420, 60, g['chest_side']), (90, 300, 55, g['hay'])], scale=(70, 95, 90), H=185, **d)),
     ('gorge', view(g['grass_soft'], g['cliff_grass_top'], None, H=200, scale=(130, 100, 100), W=230, prop=[(100, 380, 62, g['crate'])], **o)),
     ('ruin', view(g['path_pebbles'], g['fieldstone'], None, edge=g['grass_fringe'], H=150, W=210, scale=(100, 90, 100), prop=[(110, 340, 70, g['panel_sun'])], **o)),
     ('water', view(g['water_clear'], g['brick_blue'], g['tile_knot'], end=g['tile_knot'], edge=g['vine_hanging'], scale=(110, 85, 85), fog=(.04, .10, .14))),
     ('desert', view(g['sand_ripples'], g['strata'], None, H=210, W=240, scale=(130, 105, 100), fog=(.85, .75, .55), far=2600.)),
     ('hall', view(g['checker_floor'], g['temple_marble'], g['panel_sun'], prop=[(-80, 360, 45, g['pillar_flutes']), (80, 360, 45, g['pillar_flutes'])], scale=(110, 110, 110), **d)),
     ('temple, softer', view(g['dirt_b'], g['brick_olive_b'], g['planks_b'], end=g['brick_mossy_grey_b'], edge=g['ivy_drape'], prop=[(75, 330, 60, g['crate'])], scale=(110, 85, 100), **d)),
     ('gorge, softer', view(g['grass_fine_b'], g['cliff_streaked_b'], None, H=200, scale=(110, 100, 100), W=230, prop=[(100, 380, 62, g['crate'])], **o)),
     ('fire, softer', view(g['lava_dark_b'], g['fire_brick_b'], g['rock_smooth_b'], scale=(120, 85, 130), light=1.05, fog=(.35, .08, .02))),
     ('barn', view(g['dirt'], g['planks_old_grey'], g['thatch'], prop=[(80, 320, 60, g['hay']), (-90, 430, 64, g['barrel_side'])], scale=(110, 80, 70), light=1.05, **d))]
if __name__ == '__main__':
    r = build(['first', 'second', 'third']); g = {n: im for _, n, im, *_ in r}; q = scenes(g)
    sh = Image.new('RGB', (3 * 488, 3 * 368), (40, 40, 60))
    for i, (n, im) in enumerate(q): sh.paste(im.resize((480, 360), Image.BICUBIC), (i % 3 * 488, i // 3 * 368))
    sh.save(sys.argv[1]); show([(n, im, e) for _, n, im, e, *_ in r if n in {x[1] for x in importlib.import_module('third').REG} | {'brick_olive', 'big_blocks_ochre', 'fieldstone', 'fieldstone_warm', 'strata', 'vine_hanging', 'flagstones'}], sys.argv[2])
