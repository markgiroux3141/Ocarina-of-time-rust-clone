"""The Gorons of the Hold: six, each on a chain on the wall between two houses, like a sad pet. Whoever knocks his ring off the wall has set him free.
Only things and four small models, so the city needn't be painted again: python workshop/make.py hold winding things"""
import os, sys
import numpy as np
SHOP = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); sys.path += [p for p in (SHOP, os.path.join(SHOP, 'concepts')) if p not in sys.path]
import winding as W
GORON, SIT, CRY, HANG, HANDS = 'object_oF1d_map/gGoronSkel', 'gGoronAnim_00161C', 'gGoronAnim_000750', 'gGoronAnim_000D5C', 'gGoronAnim_003768'
LOW = {SIT: 2., CRY: 10., HANG: 11., HANDS: 7.}          # how far under the joint of his neck the collar lies, as his head hangs
RING = "The ring's only iron, goro. If somebody gave it a good whack...\n\nNo. Bad Goron. Stay."
# name: ring, bearing, how he moves, eyes, whether he has a bowl; what he says, one after another; what he says once he's off it
PETS = dict(
    biscuit=(4, 172.5, SIT, 1, True, ("Shh! No talking to the pet, goro.\n\nThat's me. I'm the pet.", "My name's Gorbo. They call me Biscuit.\n\nI've started to answer to it.", RING), "It's off! It's off, goro!\n\nI don't know what to do with my neck!"),
    dodo=(3, 239, CRY, 3, False, ("I only came in to ask the way, goro.\n\nThat was nine years ago.", "Do you know what they feed me?\n\nGravel. The CHEAP gravel.", RING), "Nine years!\n\nI still don't know the way, goro. But I'll ask somewhere else."),
    lump=(3, 304, HANG, 2, True, ("There's a bowl with my name on it.\n\nIt isn't my name, goro.", "He used to pat me every morning.\n\nThen he got a cart.", RING), "You can have the bowl.\n\nNo, I'll have the bowl. Goodbye, goro!"),
    pudding=(2, 124, SIT, 1, True, ("On feast days I'm allowed to bark.\n\nI'm quite good at it, goro.", "Woof.\n\n...You see?", RING), "WOOF!\n\nSorry. Habit. Thank you, goro!"),
    button=(2, 266.5, HANDS, 3, False, ("Sit. Roll. Fetch the coal.\n\nI had a SHOP, goro!", "One of the little ones comes and tells me about her day.\n\nThat's the worst part. I like it.", RING), "Tell the little one I...\n\nNo. Tell her I bit you, goro."),
    crumb=(1, 356, HANG, 0, False, ("It's warm down here, at least.\n\nIt's very, very warm, goro.", "Is it still blue outside?\n\nUp there, I mean. The big part.", RING), "Blue! I'm going to look at the blue, goro!"))
def models(own):
    """the collar, the chain, what holds it on the wall, and a bowl. own(name): an empty model of the world's own"""
    import paints, dwell
    from buildings import form
    from buildings.form import Build, vec
    from buildings.site import Site
    from dwell import OLD, CAP, CAP2, K
    keep, form.DENS = form.DENS, 3.; s = Site('pets', sun=None, inside=True, amb=(.17, .145, .13), weather=dict(green=0, moss=0, damp=.1, grime=.2)); ring = lambda b, r, c, d, up=(0, 1, 0), n=15, f=lambda t: (np.sin(t), 0, np.cos(t)): b.tube([vec(*c) + vec(*f(t)) * r for t in np.linspace(0, 2 * np.pi, n)], d, OLD, 6, up=up)
    a = np.arange(10) * np.pi / 5
    c = Build(1); c.lathe([(15.6, 3.4), (16.8, 3.2), (17.2, 0), (16.8, -3.2), (15.6, -3.4)], CAP, 18, wear=0); c.lathe([(15.4, -3.4), (15.2, 0), (15.4, 3.4)], OLD, 18, wear=0); [c.beam((np.sin(t) * 16.6, 0, np.cos(t) * 16.6), (np.sin(t) * 19.4, 0, np.cos(t) * 19.4), 3, skin=OLD, **K) for t in a + .31]; c.disc((0, -6.4, 19.2), (0, 0, 1), 3.6, CAP2, sides=10, two=True, wear=0)
    n = Build(2); L = 100; sag = lambda z: -26 * (z / L) * (1 - z / L); m = 13
    for i in range(m):
        z0, z1 = L * i / m, L * (i + 1) / m; p, q = vec(0, sag(z0), z0), vec(0, sag(z1), z1); t = (q - p) / np.linalg.norm(q - p); u = vec(1, 0, 0) if i % 2 else np.cross(t, (1, 0, 0)); o = (p + q) / 2; n.tube([o + t * np.cos(x) * 5.6 + u * np.sin(x) * 3. for x in np.linspace(0, 2 * np.pi, 9)], 1.15, OLD, 5, up=np.cross(t, u))
    w = Build(3); w.beam((0, 0, -16), (0, 0, 5), 30, 34, (0, 1, 0), CAP, end=CAP, **K); [w.beam((x, y, 4), (x, y, 8), 5, skin=OLD, end=OLD, **K) for x in (-10, 10) for y in (-12, 12)]; ring(w, 7, (0, -5, 10), 1.9, (0, 0, 1), 13, lambda t: (np.sin(t), np.cos(t), .25 * np.cos(t)))
    d = Build(4); d.lathe([(10, 9), (12.4, 9.6), (13, 8.4), (11.4, 2), (9.6, 0)], CAP, 14, wear=.2); d.lathe([(10, 9), (7.5, 4), (.1, 3.2)], CAP2, 14, wear=0); r = np.random.default_rng(3); [d.turned([(.1, 5 * k), (2.6 * k, 4 * k), (3.4 * k, 1.6 * k), (2 * k, 0)], ('crag', dict(pal='grey')), 5, (np.sin(t) * e, np.cos(t) * e), y=4) if 0 else d.beam((np.sin(t) * e, 3.4, np.cos(t) * e), (np.sin(t) * e + k, 6.4 + k, np.cos(t) * e), 3.4 * k, skin=OLD, **K) for t, e, k in zip(r.uniform(0, 6.28, 9), r.uniform(0, 6, 9), r.uniform(.7, 1.3, 9))]
    B = dict(pet_collar=c, pet_chain=n, pet_ring=w, pet_bowl=d)
    for i, (k, b) in enumerate(B.items()): s.put(b, (300 * i, 60, 0), 180, name=k); s.lamps.append((vec(300 * i + 60, 90, -90), vec(.50, .35, .22), 160., 0)); s.lamps.append((vec(300 * i - 70, 10, -50), vec(.62, .25, .10), 120., 0))
    s.paint(); form.DENS = keep
    for i, k in enumerate(B): D = own(k); s.pack(D, [j for j, q in enumerate(s.charts) if q[3] == k], np.array([300. * i, 60, 0]), 0.); D.save(k, (0, 0, 0), rim=(0., 0.))
def things():
    """all of them, with their chains"""
    T = []; r1 = lambda p: [round(float(v), 1) for v in p]; ids = [f'goron_{n}' for n in PETS]; fig = lambda id, at, facing, script, model=None, **k: T.append(dict(id=id, prefab='scripted/figure', at=r1(at), facing=round(facing % 360, 1), settings=dict({'script': script, 'scale': 1., 'radius': 0, 'stands': False, 'shadow': 0, **({'model': model} if model else {})}, **k)))
    for i, (n, (k, b, anim, eyes, bowl, says, free)) in enumerate(PETS.items()):
        g = f'goron_{n}'; f = W.frame(W.RING[k] + W.WIDE, b, W.level(k)); x = 34 if i % 2 else -34; back = b + 180
        fig(g, f(-x * .5, 1, 66), back + (14 if i % 2 else -14), 'pet', GORON, scale=.011, radius=26, height=66, stands=True, shadow=26, animation=anim, values=dict(says=list(says), free=free, anim=anim, eyes=eyes, late=1.7 * i, all=ids, ring=f'ring_{n}'))
        fig(f'ring_{n}', f(x, 45, 15), back, 'shackle', 'own/pet_ring', radius=17, height=30, values=dict(pet=g))
        fig(f'collar_{n}', f(-x * .5, 50, 66), back, 'collar', 'own/pet_collar', remembered=False, values=dict(pet=g, low=LOW[anim])); fig(f'chain_{n}', f(x, 40, 26), back, 'chain', 'own/pet_chain', remembered=False, values=dict(pet=g, low=LOW[anim]))
        fig(f'ball_{n}', f(-x * .5, 1, 66), back, 'roll', 'object_oF1d_map/gGoronDL_00C140', scale=.011, remembered=False, values=dict(pet=g, out=W.WIDE - 66 - 175, way=1 if i % 2 else -1))
        if bowl: fig(f'bowl_{n}', f(-x * .5 + 40 * np.sign(-x), .5, 96), back, 'still_', 'own/pet_bowl', remembered=False, radius=11, height=10)
    return T
