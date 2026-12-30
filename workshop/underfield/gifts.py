"""What Link fetches and carries in the quest for the clock: the things themselves, their words, and their pictures for the pause screen."""
import hashlib, json, os
import numpy as np
from PIL import Image, ImageDraw
from land import Level
from where import KEEP, WORLD, src
from buildings.site import Site
from buildings.form import Build
from objects.kit import Thing, studs, vec
GOLD, BRASS_, STEEL = ('metal', dict(pal='gold')), ('metal', dict(pal='brass')), ('metal', dict(pal='black'))
UPRIGHT = np.eye(3); FLAT = np.array([[1., 0, 0], [0, 0, -1], [0, 1, 0]])          # its top turned towards who looks
def key(flat=False):
    """for winding: a bow for two hands. flat: as it sits in the clock, its bow towards the room"""
    b = Thing(3001, 2.4); b.frame((0, 0, 0), 0, FLAT if flat else None); y = 0 if flat else 9; b.rod((0, y - 9, 0), (0, y + 11, 0), 1.5, BRASS_, 9); [b.turned([(1.6, y + q + 1.2), (2.7, y + q), (1.6, y + q - 1.2)], BRASS_, 10) for q in (9, 5.4)]; [b.hoop((e * 4.1, y + 14, 0), 3.7, 1.15, BRASS_, 'z', 7, 16) for e in (-1, 1)]; b.hoop((0, y + 19, 0), 3.4, 1.1, BRASS_, 'z', 7, 16); b.ball(0, y + 14.6, 0, 1.9, BRASS_, sides=9, n=6)
    b.bx(2.7, y - 8.6, 0, 4.4, 2.2, 1.7, BRASS_); b.bx(2.4, y - 5.2, 0, 3.6, 1.8, 1.7, BRASS_); b.bx(4.2, y - 7.6, 0, 1.4, 3.4, 1.7, BRASS_); return b.frame()
def bob(b, y, r=14.): b.puff(0, y - r, 0, 2 * r, 2 * r, 6.4, GOLD, 2., 2., 20, 10); b.hoop((0, y, 0), r - .2, 1.3, BRASS_, 'z', 6, 24); [b.oval((0, y, e * 3.35), 9, 9, ('carved', dict(pal=('#4a2c06', '#96640e', '#d89e24', '#f8d050', '#fffac8'), what='sun')), turn=0 if e > 0 else 180) for e in (-1, 1)]; return b
def pendulum(L=140.):
    """hung from where it swings"""
    b = Thing(3002, 2.4); b.rod((0, 2, 0), (0, -L + 12, 0), 1.3, BRASS_, 7); b.ball(0, 0, 0, 2.6, BRASS_, sides=8, n=6); bob(b, -L); b.rod((0, -L - 13, 0), (0, -L - 19, 0), .9, BRASS_, 6); return b
def pendulum_held(): b = Thing(3003, 2.); b.rod((0, 44, 0), (0, 24, 0), 1.4, BRASS_, 7); b.hoop((0, 46.6, 0), 2.6, .8, BRASS_, 'z', 6, 12); bob(b, 13, 12.); return b
def hour(L=24., y=0.):
    """the hand a boy might take for a sword"""
    b = Thing(3004, 2.); k = L / 24; b.hoop((0, y, 0), 3.2 * k, 1.0 * k, GOLD, 'z', 6, 14); b.tube([(0, y + 3 * k, 0), (0, y + 8 * k, 0), (0, y + 13 * k, 0), (0, y + 16.4 * k, 0), (0, y + 24 * k, 0)], [.8 * k, 1.1 * k, .8 * k, 2.0 * k, .08], STEEL, 4, up=(0, 0, 1)); b.pipe([(np.sin(a) * 3.6 * k, y + (14.6 + 3.6 - 3.6 * np.cos(a)) * k, 0) for a in np.linspace(-1.9, 1.9, 9)], [.15 * k, .55 * k, .7 * k, .75 * k, .8 * k, .75 * k, .7 * k, .55 * k, .15 * k], GOLD, 6, 1); return b
def minute(L=35.):
    b = Thing(3005, 2.); b.hoop((0, 0, 0), 2.6, 1.0, GOLD, 'z', 6, 14); b.ball(0, 0, 1.2, 1.7, GOLD, sides=9, n=6); b.tube([(0, 2.4, 0), (0, L * .55, 0), (0, L * .72, 0), (0, L, 0)], [.8, .7, 1.5, .08], STEEL, 4, up=(0, 0, 1)); b.rod((0, -2.4, 0), (0, -8, 0), .8, STEEL, 5); b.ball(0, -9, 0, 1.6, STEEL, sides=8, n=6); return b
def apron():
    """a smith's, washed and ironed"""
    L = ('leather', dict(col='#8a5a34')); b = Thing(3006, 2.4); b.puff(0, 0, 0, 25, 25, 2.6, L, 5, 5, 18, 8); b.puff(0, 22, 0, 15, 14, 2.4, L, 5, 5, 16, 7); b.puff(0, 5, 1.5, 14, 10, 1.6, ('leather', dict(col='#6e4526')), 5, 5, 14, 6); b.pipe([(-6.4, 34.6, 0), (-6.2, 40, -.6), (0, 44.6, -1), (6.2, 40, -.6), (6.4, 34.6, 0)], .7, ('leather', dict(col='#4e3018')), 6, 4); [b.pipe([(e * 11.6, 22, 0), (e * 15.4, 20, .4), (e * 16.4, 12, .8), (e * 14.8, 4, .4)], [.7, .65, .6, .3], ('leather', dict(col='#4e3018')), 6, 4) for e in (-1, 1)]; studs(b, [(e * 6.2, 33.6, 1.2) for e in (-1, 1)] + [(e * 6, 13.6, 2.4) for e in (-1, 1)], .9, BRASS_); return b
def pie():
    """hot"""
    b = Thing(3007, 2.2); b.turned([(13.6, 7.2), (14.2, 6.4), (10.4, 0)], 'clay', 20); b.disc((0, 0, 0), (0, -1, 0), 10.4, 'clay', sides=20); b.turned([(.1, 11.6), (5, 11.2), (9.4, 9.6), (12.4, 7.4), (13.2, 6.6)], 'crust', 20); a = np.linspace(0, 2 * np.pi, 19)[:-1]; [b.ball(np.sin(q) * 13, 7.4, np.cos(q) * 13, 1.75, 'crust', .8, 7, 5) for q in a]; [b.puff(np.sin(q) * 4.4, 10.7, np.cos(q) * 4.4, 1.3, .8, 4.8, ('leather', dict(col='#4a2410')), 2.4, 2., 8, 4, rot=np.degrees(q)) for q in np.arange(5) * 2 * np.pi / 5]; toad(b, 0, 11, 0, .42); return b
def toad(b, x, y, z, s=1., lean=0., col='#9a6236'):
    b.turned([(4.2 * s, y + 13 * s), (3.4 * s, y + 7 * s), (4.8 * s, y)], 'stalk', 12, (x, z)); b.turned([(.2, y + 20 * s), (5 * s, y + 19.2 * s), (9.4 * s, y + 16 * s), (11 * s, y + 12.4 * s), (10 * s, y + 11.2 * s)], ('dots', dict(col=col)), 16, (x, z)); return b.turned([(10.4 * s, y + 11.2 * s), (3.4 * s, y + 13.6 * s)], ('gills', dict(n=40)), 16, (x, z))
def mushrooms(): b = Thing(3008, 2.2); toad(b, 0, 0, 0, 1.1); toad(b, -11.5, 0, 4, .72, col='#a8703e'); toad(b, 10.5, 0, 5, .6, col='#8a5228'); toad(b, 4, 0, 11, .42); return b
def patch(): b = Thing(3009, 2.6); [toad(b, x, 0, z, s, col=c) for x, z, s, c in ((0, 0, 1.35, '#9a6236'), (-19, 6, 1.0, '#a8703e'), (17, 9, .85, '#8a5228'), (-7, 18, .62, '#a8703e'), (9, 22, .48, '#9a6236'), (-24, -9, .6, '#8a5228'))]; return b
MODELS = dict(clock_key=key, clock_pendulum=pendulum_held, clock_hand=lambda: hour(40., 5.), apron=apron, pie=pie, mushrooms=mushrooms, mushroom_patch=patch)
ITEMS = dict(
    clock_key=dict(name="the clock's key", says="You got the clock's key!\nIt smells of bellows."),
    clock_pendulum=dict(name="the pendulum", says="You got the pendulum!\nIt smells of fish."),
    clock_hand=dict(name="the clock's hand", says="You got the clock's hand!\nIt has seen a great many battles."),
    apron=dict(name="Harl's good apron", says="You got Harl's good apron!\nWashed, ironed, and still warm."),
    pie=dict(name="a hot pie", says="You got a hot pie!\nCarry it to somebody. Quickly."),
    mushrooms=dict(name="mushrooms", says="You got some mushrooms!\nFat ones, and not a worm in them."))
def icon(n, S=128):
    """32 by 32 in the end: thick lines, and dark round the edge"""
    im = Image.new('RGBA', (S, S)); d = ImageDraw.Draw(im); g, l, k = (214, 160, 48), (255, 226, 130), (120, 78, 20)
    if n == 'clock_key': d.line((64, 52, 64, 116), fill=g, width=13); d.rectangle((64, 96, 90, 106), fill=g); d.rectangle((64, 80, 84, 88), fill=g); [d.ellipse((x - 21, y - 21, x + 21, y + 21), outline=c, width=w) for x, y in ((42, 38), (86, 38), (64, 22)) for c, w in ((g, 12), (l, 3))]
    if n == 'clock_pendulum': d.line((64, 6, 64, 70), fill=g, width=10); d.ellipse((30, 54, 98, 122), fill=g, outline=k, width=5); d.ellipse((42, 64, 76, 96), fill=l)
    if n == 'clock_hand': d.polygon(((64, 4), (80, 44), (68, 60), (70, 92), (58, 92), (60, 60), (48, 44)), fill=(66, 68, 80)); d.line((64, 10, 60, 88), fill=(150, 154, 170), width=4); d.arc((36, 22, 92, 70), 0, 180, fill=g, width=9); d.ellipse((46, 88, 82, 124), outline=g, width=10)
    if n == 'apron': d.line((44, 30, 50, 8, 78, 8, 84, 30), fill=(80, 48, 24), width=7); d.polygon(((42, 26), (86, 26), (90, 58), (112, 64), (106, 122), (22, 122), (16, 64), (38, 58)), fill=(150, 98, 56), outline=(84, 50, 26)); d.rectangle((40, 78, 88, 104), fill=(118, 74, 40), outline=(84, 50, 26), width=3)
    if n == 'pie': d.polygon(((8, 66), (120, 66), (98, 108), (30, 108)), fill=(150, 96, 66)); d.ellipse((8, 28, 120, 88), fill=(222, 160, 82), outline=(150, 92, 38), width=6); [d.line(q, fill=(110, 60, 24), width=6) for q in ((46, 48, 56, 60), (82, 48, 72, 60), (64, 42, 64, 54))]
    if n == 'mushrooms': [(d.rectangle((x - r * .32, y, x + r * .32, y + r * 1.1), fill=(224, 208, 176)), d.pieslice((x - r, y - r, x + r, y + r), 180, 360, fill=(166, 104, 58), outline=(96, 54, 26), width=4), d.ellipse((x - r * .5, y - r * .75, x - r * .1, y - r * .35), fill=(240, 224, 190))) for x, y, r in ((40, 78, 32), (90, 92, 24), (68, 58, 34))]
    a = np.array(im).astype(float); from scipy.ndimage import maximum_filter; m = maximum_filter(a[..., 3], 11); o = a[..., 3:] / 255; c = a[..., :3] * o + np.array([22, 14, 10]) * (1 - o); return Image.fromarray(np.dstack([c, m]).astype(np.uint8), 'RGBA').resize((32, 32), Image.LANCZOS)
def write():
    """their models and icons into the world, and what project.json says of them"""
    f = os.path.join(KEEP, 'gifts.key'); k = hashlib.sha1(src('gifts.py')).hexdigest(); own = lambda n: os.path.join(WORLD, 'models', n)
    if not (os.path.exists(f) and open(f).read() == k and all(os.path.exists(own(n) + '.json') for n in MODELS)):
        s = Site('gifts', sun=(.35, .8, .6), amb=(.34, .32, .30), weather=dict(green=0, damp=0, grime=.1)); q = Build(1); [q.mover(n, m(), (400. * i, 0, 0), 'turn') for i, (n, m) in enumerate(MODELS.items())]; s.put(q, name='it'); s.paint()
        for n, (o, turn, m) in s.movers.items(): p = own(m['id']); D = Level(p); s.pack(D, [i for i, c in enumerate(s.charts) if c[3] == 'model:' + n], o, turn); D.save('', (0, 0, 0), theme='kakariko'); json.dump(dict(about='Written by workshop/underfield. This file only gives its name: building it in the editor replaces the model by a box.', theme='kakariko', parts=[dict(box=[4, 4, 4], material='kakariko:wall')]), open(p + '.json', 'w'), indent=1)
        open(f, 'w').write(k)
    d = os.path.join(WORLD, 'textures'); os.makedirs(d, exist_ok=True); [icon(n).save(os.path.join(d, n + '.png')) for n in ITEMS]; return {n: dict(name=v['name'], model='own/' + n, scale=1.0, says=v['says'], icon=n) for n, v in ITEMS.items()}
