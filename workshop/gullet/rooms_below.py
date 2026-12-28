# What was behind the door that was boarded up. Read by level.py.
WL = 1396; SH = 640; DEEP = -1000      # the shaft: where it starts, how wide, where its floor is
# ------------------------------------------------ 1. the nursery
room('nurs', amb=(.135, .115, .10), damp=.25, grime=.65, mold=.30, crack=.4, walk=[(0, 0), (0, 440)], gain=1.1, seed=41)
hall('nurs', -200, 200, 0, 146, 0, 420, 'plaster', 'boards', 'boards', holes=[('z', -42, 42, 0, 112)])
box('nurs', 'wasdoor', 'boards', -44, 0, 0, 44, 122, 3)
for i, (a, b, c, d) in enumerate(((-200, 0, -197, 420), (197, 0, 200, 420))): box('nurs', f'skirt{i}', 'boards', a, 0, b, c, 14, d)
for i, x in enumerate((-120, 0, 120)): box('nurs', f'joist{i}', 'boards', x - 7, 134, 0, x + 7, 146, 420)
SHELF = [(-200, -182, 40, 250), (182, 200, 170, 390)]
for i, (a, b, c, d) in enumerate(SHELF): box('nurs', f'shelf{i}', 'boards', a, 62, c, b, 66, d)
box('nurs', 'dresser', 'boards', 120, 0, 0, 190, 44, 30); candle(150, 44, 14, 1.1, True, .9, 80); candle(168, 44, 20, .7); candle(-186, 0, 330, 1., True, .8, 74); candle(178, 0, 404, .9, True, .7, 70); candle(-60, 0, 404, .8, False)
for side, at, l in (('-x', -200, ((300, 74, 46), (120, 104, 30))), ('x', 200, ((80, 78, 50), (330, 104, 26))), ('z', 420, ((-130, 70, 52), (120, 82, 40)))): wmark('nurs', side, at, *[('stick', a, b, s) for a, b, s in l])
wmark('nurs', 'x', 200, ('text', 160, 108, "MOTHER IS TALL", 11., 'black')); wmark('nurs', '-x', -200, ('claw', 380, 60, 60, -1.3, 4)); fmark('nurs', 0, ('drag', 0, 0, [(0, 0), (-20, 120), (10, 260), (0, 440)], 18), ('pool', -60, 210, 14, .8))
# ------------------------------------------------ 2. the hall that gets smaller
SEG = [(468 + 113 * i, 581 + 113 * i, 78 - 6.1 * i, 142 - 8.6 * i) for i in range(8)]      # z0, z1, half as wide, how high
room('hall', amb=(.115, .10, .088), damp=.35, grime=.7, mold=.25, crack=.4, walk=[(0, 440), (0, 1400)], gain=1.4, seed=42, dens=1.0)
for i, (z0, z1, hw, hh) in enumerate(SEG):
    box('hall', f'l{i}', 'plaster', -110, 0, z0 - (24 if i == 0 else 0), -hw, 180, z1, part=f'sl{i}'); box('hall', f'r{i}', 'plaster', hw, 0, z0 - (24 if i == 0 else 0), 110, 180, z1, part=f'sr{i}'); box('hall', f't{i}', 'boards', -hw, hh, z0 - (24 if i == 0 else 0), hw, 180, z1); air(-hw, 0, z0 - 24, hw, hh, z1)
    for s in (-1, 1):
        if (i + (s > 0)) % 2 == 0: m = (z0 + z1) / 2; h = hh * .78; q = hw - 2.2; box('hall', f'door{i}{s}', 'boards', *sorted((s * hw, s * q))[:1], 0, m - hw * .36, sorted((s * hw, s * q))[1], h, m + hw * .36)
box('hall', 'floor', 'boards', -110, -90, 444, 110, 0, 1372, part='floor')
for i in (0, 2, 4, 6): z0, z1, hw, hh = SEG[i]; s = 1 if i % 4 else -1; k = 1 - i * .07; candle(s * (hw - 9), 0, z0 + 14, k, True, .72 - .05 * i, 70)
# ------------------------------------------------ 3. the shaft
room('well', amb=(.070, .074, .092), damp=.8, grime=.3, mold=.45, crack=1., flesh=.5, flesh_=(.72, -.25), span=(DEEP, -250), span_y=True, gain=1.25, seed=43)
x0, x1, z0, z1 = -SH / 2, SH / 2, WL, WL + SH
hall('well', x0, x1, DEEP, 190, z0, z1, 'blackstone', 'flesh', 'blackstone', holes=[('-z', -34, 34, 0, 80)])
STEP = []
def spiral():
    w, l, d = 92, 60, 17.; y = 0.; put_ = lambda a, b, c, e: STEP.append((a, y, b, c, e))
    box('well', 'landing', 'flags', -62, -16, z0, 62, 0, z0 + w); at = 62; y -= d; n = 0
    legs = [('x', 1, z0), ('z', 1, x1 - w), ('x', -1, z1 - w), ('z', -1, x0), ('x', 1, z0)]
    for j, (ax, sg, o) in enumerate(legs):
        lo, hi = (x0, x1) if ax == 'x' else (z0, z1); p = (62 if j == 0 else (lo + w if sg > 0 else hi - w)); end = (hi - w if sg > 0 else lo + w)
        while (end - p) * sg > 1:
            q = p + sg * min(l, abs(end - p)); a, b = sorted((p, q)); b_ = (a, y - 14, o, b, y, o + w) if ax == 'x' else (o, y - 14, a, o + w, y, b); box('well', f'st{n}', 'flags', *b_); STEP.append(b_); n += 1; p = q; y -= d
            if y < -700: return n
        c = (hi - w if sg > 0 else lo); b_ = (c, y - 14, o, c + w, y, o + w) if ax == 'x' else (o, y - 14, c, o + w, y, c + w); box('well', f'st{n}', 'flags', *b_); STEP.append(b_); n += 1; y -= d
    return n
NSTEP = spiral()
for i in range(3, NSTEP, 6): a = STEP[i]; cx, cz = (a[0] + a[3]) / 2, (a[2] + a[5]) / 2; ux, uz = np.sign(cx) * (abs(cx) > 200), np.sign(cz - WL - SH / 2) * (abs(cz - WL - SH / 2) > 200); candle(cx + ux * 34, a[4], cz + uz * 34, 1., i % 12 != 9, .62, 80)
lamp(0, -660, WL + SH / 2, (.72, .74, .40), 250, 1.15, 40); lamp(0, 150, WL + SH / 2, (.36, .42, .60), 200, .6, 20)
wmark('well', 'x', x1, ('text', WL + 420, -60, "IT IS AWAKE", 26., 'blood')); wmark('well', 'z', z1, ('text', -150, -290, "JUMP", 58., 'blood')); wmark('well', '-x', x0, *[('hand', WL + R.uniform(60, 580), -520 + R.uniform(-50, 60), R.uniform(.9, 1.1), R.normal(0, .5), 'blood', R.choice([20, 50, 90])) for _ in range(18)])
# ---- what leans on the other side of the wallpaper: kind, along, up, size, how far out
# what's always there; the wall itself bulges
def pressed(i, s, *l): z0, z1, hw, hh = SEG[i]; PRESS.setdefault(('hall', f'{"l" if s < 0 else "r"}{i}', 0, -s, int(round(s * hw))), []).extend(l)
for i in (3, 4, 5, 6, 7):
    z0, z1, hw, hh = SEG[i]; s = 1 if i % 2 else -1; s = -s if (i + (s > 0)) % 2 else s; s = s if (i + (s > 0)) % 2 else -s       # the side without a door
    k = 1 - .055 * i; pressed(i, s, ('face', z0 + 30, .60 * hh, 31 * k, 15.), *([('face', z1 - 28, .50 * hh, 27 * k, 14.)] if i > 4 else [('hand', z1 - 40, .64 * hh, 18, 9.)]), *([('hand', (z0 + z1) / 2, .30 * hh, 15, 8.)] if i > 3 else []))
REACH = []      # what only pushes as Link passes: segment, side, along, up, kind, size, out
for i in range(8):       # beside the doors, and where nothing is yet
    z0, z1, hw, hh = SEG[i]; dr = 1 if i % 2 == 1 else -1
    for j, z in enumerate((z0 + 17, z1 - 17)): REACH.append((i, dr, z, hh * (.50 if j else .60), 'hand', 16.5, 13.))
    if i < 3: REACH.append((i, -dr, (z0 + z1) / 2, hh * .56, 'face', 32., 17.))
