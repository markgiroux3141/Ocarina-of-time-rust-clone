"""The plan of the Whorl, drawn from its rock and from what's placed in it: python workshop/whorl/plan.py [OUT.png]"""
import json, os, sys
os.environ.setdefault('WORKSHOP_WORLD', 'whorl'); H = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [H, os.path.join(os.path.dirname(H), 'craft')]
from shape import *
from where import KEEP, WORLD
from PIL import Image, ImageDraw, ImageFont
S, X0, Z0, W, D = .56, -1180, -940, 2840, 2620                # pictures' points for each unit; where it begins; how much there is
def grid(step=2 / S): x, z = np.meshgrid(np.arange(X0, X0 + W, step), np.arange(Z0, Z0 + D, step)); return np.stack([x, 0 * x, z], -1).astype(np.float32)
def cut(P, y): P = P.copy(); P[..., 1] = y; return np.concatenate([solid(q[None])[0] for q in np.array_split(P, 24)]) < 0
P = grid(); t = turn(P)[0]; r = np.hypot(P[..., 0], P[..., 2]); core = r < heart_r(P) - 20
m, hw, _, _ = tube(np.clip(t, 0, CORE)); low = np.where(core, cut(P, 320.), cut(P, floor_(np.clip(t, -.5, CORE)) + 62.)); above = cut(P, GUTTER + 30.) & ~cut(P, GUTTER - 16.) & ~core & (t > RUNS[0][0] - .1) & (t < RUNS[1][1] + .1) & (r - m + hw < WIDE + 12) & (r - m + hw > 0); above &= (t < RUNS[0][1] + .03) | (t > RUNS[1][0] - .03); under = cut(P, LOW + 40.) & (r < 520)
im = np.zeros((*low.shape, 3)) + [38, 41, 48]; c = np.stack([np.interp(t, [0, 3, 6, 8.8], q) for q in ([212, 226, 240, 250], [224, 220, 205, 184], [208, 204, 188, 150])], -1); c[core] = [252, 190, 140]; im[low] = c[low]
wet = low & ~core & (t > 4.93) & (t < 5.62) & (far_floor(P) < WATER); im[wet] = [110, 182, 204]; im[above] = im[above] * .25 + np.array([226, 150, 60]) * .75; im = Image.fromarray(im.astype(np.uint8)).resize((im.shape[1] * 2, im.shape[0] * 2), Image.LANCZOS)
e = Image.fromarray((under * 255).astype(np.uint8)).resize(im.size, Image.BILINEAR); a = np.asarray(e) > 127; edge = a ^ (np.roll(a, 3, 0) & np.roll(a, -3, 0) & np.roll(a, 3, 1) & np.roll(a, -3, 1) & a); ii, jj = np.nonzero(edge); q = np.asarray(im).copy(); k = (ii + jj) % 16 < 10; q[ii[k], jj[k]] = [40, 96, 150]; im = Image.fromarray(q); d = ImageDraw.Draw(im)
F = lambda n, b=False: ImageFont.truetype('arialbd.ttf' if b else 'arial.ttf', n); xy = lambda p: ((p[0] - X0) * S, (p[2] - Z0) * S)
KIND = [('eye_', (255, 200, 40), 'an eye that is a lock'), ('spit_', (196, 60, 60), 'a Spitter'), ('lodger_', (120, 70, 170), 'a Lodger, in a shell'), ('young', (240, 120, 170), 'a hatchling, in an egg'), ('borer', (110, 40, 40), 'the Borer'), ('tenant', (40, 110, 60), 'the tenant'), ('hanger', (60, 60, 60), 'a snail to shoot down: a step'), ('plug', (20, 90, 150), 'the loose rock: lets the water out'), ('knot', (90, 60, 30), 'what holds the ladder up')]
things = [q for q in json.load(open(os.path.join(WORLD, 'places', 'whorl', 'place.json')))['things'] if q['id'] not in ('eye_l', 'eye_r')]
def dot(x, y, c, b=8): d.ellipse([x - b, y - b, x + b, y + b], fill=c, outline=(20, 20, 24), width=2)
for q in things:
    for n, c, _ in KIND:
        if q['id'].startswith(n): dot(*xy(q['at']), c, 14 if n in ('borer', 'tenant') else 8 if n != 'young' else 6)
def say(p, big, small=''):
    x, y = xy(p); d.text((x, y), big, (30, 26, 24), F(21, True), 'mm'); d.text((x, y + 20), small, (30, 26, 24), F(16), 'mm')
say(at(2.80, .25), '1 First chamber', 'pool, daylight'); say(at(4.02, .15), '2 Second', 'the shield'); say(at(5.28, -.05), '3 Drowned'); say(at(6.35, .05), '4'); say(at(7.86, 0), '5 Nursery'); say(np.array([20, 0, -75.]), '6 Heart', 'slingshot'); say(at(.62, .3), '7 The tenant', 'boss')
x, y = xy(out(CRACK) * (float(R(CRACK)) + 660)); d.text((x + 110, y + 6), 'Way in, from the falls', (240, 236, 220), F(18), 'lm')
y = 40; d.text((1130, y), 'The Whorl', (244, 240, 226), F(28, True), 'lm')
for n, c, s in KIND: y += 32; dot(1144, y, c); d.text((1166, y), s, (232, 228, 214), F(18), 'lm')
for c, s in (((226, 150, 60), 'the way above, once the hatch is open'), ((40, 96, 150), 'the way below, once the water is out')): y += 32; d.rectangle([1132, y - 6, 1156, y + 6], fill=c); d.text((1166, y), s, (232, 228, 214), F(18), 'lm')
im.save(sys.argv[1] if len(sys.argv) > 1 else os.path.join(KEEP, 'plan.png')); print(im.size)
