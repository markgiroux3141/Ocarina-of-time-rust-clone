"""What moves in the Gullet, and what each does."""
from base import *
def write():
    begin(); T_h = []; r = np.random.default_rng(5); th, fig = maker(T_h)
    model('flame', ring_glow(), (0, 0, 100), lightless=True)
    for i, (x, y, z, s, lit) in enumerate(CANDLES):
        if lit: fig(f'flame_{i}', 'flame', (x, y + 12.5 * s, z), 0, 'own/flame', scale=1, values=dict(size=float(s)))
    # the landing
    fig('knocking', 'knocking', (0, 50, 6)); fig('waiting', 'waiting', (30, 0, 24), 0, RD, AN + 'SobbingAnim', when='loops', stands=True)
    for i, (xa, xb, y) in enumerate(PLANKS): q = ((xa + xb) / 2, y, 11); model(f'plank_{i}', move(block(xa - q[0], 0, -1.8, xb - q[0], 13, 1.8, 'boards_', 40)), q, 1.5); fig(f'plank_{i}', 'still', q, 0, f'own/plank_{i}', scale=1, when='not loops')
    th('beyond_it', 'exits/box', (0, 0, 2), when='loops = 1', to='below.start', size=[84, 110, 62]); th('beyond_that', 'exits/box', (0, 0, 2), when='loops > 1', to='bearers.start', size=[84, 110, 62])
    model('dark', quad([(-43, 0, 0), (43, 0, 0), (43, 121, 0), (-43, 121, 0)], [(0, 0), (1, 0), (1, 1), (0, 1)], 'black'), (0, 0, 3.6), lightless=True); fig('open_now_dark', 'still', (0, 0, 3.8), 0, 'own/dark', scale=1, when='loops')
    # the cells
    for c, m_, an, face_to, scr in ((1, RD, 'IdleAnim', 90, 'watcher'), (3, GI, 'SobbingAnim', 60, 'sobbing')): s_, a, b = CELL[c]; fig(f'cell_{c}', scr, (s_ * 205, Y, (a + b) / 2 + 14), face_to, m_, AN + an, stands=True)
    s_, a, b = CELL[2]; fig('nobody', 'nobody', (s_ * 180, Y + 40, (a + b) / 2)); s_, a, b = CELL[5]; fig('came_back', 'watcher', (-196, Y, 1195), 90, RD, AN + 'IdleAnim', when='loops', stands=True)
    s_, a, b = CELL[4]
    for j in range(5): q = (s_ * 98, Y + 34 + 13 * (j % 3), a + 14 + 20 * j); model(f'reach_{j}', arm(np.random.default_rng(j), 50, 4, .8), q); fig(f'reaching_{j}', 'reaching', q, 90, f'own/reach_{j}', scale=1, values=dict(side=1.))
    # the washroom
    for i, (x, z, L) in enumerate(((-130, 1555, 26), (130, 1610, 18), (0, 1530, 14), (-130, 1735, 20), (130, 1780, 30), (0, 1690, 16), (-130, 1800, 12), (130, 1470, 22))):
        q = (x, Y + 172, z); ms = chain(0, 0, -L, 0, 7.) + move(bundle(np.random.default_rng(40 + i)), (0, -L, 0), i * 1.3); model(f'bundle_{i}', ms, q); fig(f'hanging_{i}', 'hanging', q, 0, f'own/bundle_{i}', scale=1, values=dict(twitches=1. if i in (4, 2) else 0., slow=float(r.uniform(.8, 1.3)), below=Y + 80.))
    fig('bather', 'bather', (0, Y - 128, 1700), 0, DH, 'object_dh/object_dh_Anim_005880', values=dict(up=78.))
    th('drip_1', 'sounds/here', (0, Y, 1664), what='dripping'); th('bubbles', 'sounds/here', (0, Y - 10, 1700), what='bubbles')
    # the ossuary: they come nearer whenever nobody looks
    for i, (x, z, f) in enumerate(((300, 2000, 90), (262, 2200, 90), (80, 2260, 0), (300, 2340, 90), (262, 2440, 0), (100, 2480, 0))): fig(f'still_{i}', 'unseen', (x, Y, z), f, RD if i % 2 else GI, AN + 'IdleAnim', stands=True, values=dict(step=float(26 + 5 * (i % 3)), low=1925., high=2540.))
    # the nave
    k = 0
    for i in range(20):
        s_ = 1 if i % 2 else -1; q = (NX + s_ * r.uniform(56, 82), W, 2700 + 27 * i + r.uniform(-6, 6))
        if 2590 < q[2] < 2750 and s_ < 0 or 3000 < q[2] < 3170 and s_ > 0: continue
        model(f'arm_{i}', arm(np.random.default_rng(100 + i), 62, 0, .9), q); fig(f'hand_{k}', 'hand', (q[0], q[1] - 96, q[2]), 90 * s_, f'own/arm_{i}', scale=1, values=dict(lean=float(-s_), up=94.)); k += 1
    for s_ in (-1, 1): q = (NX + s_ * 80, Y + 236, 3390 - 66); model('eye', ball(31), q, lightless=True); fig(f'eye_{"left" if s_ > 0 else "right"}', 'eye', q, 0, 'own/eye', scale=1)
    for s_ in (-1, 1): fig(f'eye_{"left" if s_ > 0 else "right"}_below', 'eye', (NX + s_ * 80, 2 * W - Y - 236, 3390 - 66), 0, 'own/eye', scale=1, values=dict(below=2. * W))
    fig('choir', 'choir', (NX, Y, 3000)); th('hum', 'sounds/everywhere', (0, 0, 0), what='deep_hum')
    # the gullet
    _, p = gullet_path(400)
    for i, (s, sd) in enumerate(((.30, 1), (.47, -1), (.64, 1), (.78, -1))): q0 = p[int(s * 399)]; q = (q0[0] + sd * 56, q0[1] + 46, q0[2]); model(f'heart_{i}', lump(np.random.default_rng(60 + i), 27, 14, 11, 'flesh', .9, .10), q, shade=(.62, .36, .34)); fig(f'beating_{i}', 'beating', q, 0, f'own/heart_{i}', scale=1, values=dict(late=i * .13))
    fig('breathing_all', 'breath_of_it', (NX, Y, 3700)); th('drip_2', 'sounds/here', (NX, Y, 3650), what='dripping')
    # the bedroom
    q = (NX + 81, BY + 29, BZ + 150); model('sleeper', blanket(True), q); model('blanket', blanket(False), q); fig('sleeper', 'asleep', q, 0, 'own/sleeper', scale=1, when='not loops'); fig('nobody_there', 'still', q, 0, 'own/blanket', scale=1, when='loops')
    fig('behind_you', 'behind_you', (NX - 80, BY, BZ + 215), 0, RD, AN + 'IdleAnim', when='loops', stands=True)
    fig('leaving', 'leaving', (NX, BY, BZ + 232)); th('back', 'exits/box', (NX, BY, BZ + 246), to='gullet.again', size=[60, 90, 22])
    sp = lambda x, y, z, f=180, **k: dict(at=P3(x, y, z), facing=fa(f), **k)
    d = dict(like='shadow_temple', light='inside_ganons_castle', music='bottom_of_the_well', spawns=dict(start=sp(0, 0, 96), again=sp(0, 0, 96), stairs=sp(0, -72, 440), cells=sp(0, Y, 740), washroom=sp(0, Y, 1490), ossuary=sp(150, Y, 1960), nave=sp(NX, Y, 2640), face=sp(NX, Y, 3120), gullet=sp(p[60][0], p[60][1] + 2, p[60][2]), bedroom=sp(NX, BY, BZ + 40), woken=sp(NX + 10, BY, BZ + 150, 90)), things=T_h)
    json.dump(d, open(os.path.join(WORLD, 'places', 'gullet', 'place.json'), 'w'), indent=1); json.dump(dict(format=1, name='The Gullet', start=dict(place='gullet', link='adult', time='00:00', hearts=6, has=['master_sword', 'hylian_shield']), facts=dict(loops=dict(starts=0), blink=dict(lasts='until_you_leave'), great_tilt=dict(lasts='until_you_leave'))), open(os.path.join(WORLD, 'project.json'), 'w'), indent=1); print(len(T_h), 'things', len(MODELS), 'models', sum(MODELS.values()), 'triangles in them')
