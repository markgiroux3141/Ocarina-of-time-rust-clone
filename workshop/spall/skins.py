"""The pictures only Spall needs: stone as its people leave it, and what's carved on the four tablets."""
import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import gaussian_filter, zoom
from buildings.skins import skin, hsh, tint
from land import noise, cells
from lib import sm, mix, ramp, hexc
SANDP = ('#2c1c12', '#5e4229', '#94714a', '#bd986a', '#dfc298'); SLATEP = ('#0f0d15', '#262233', '#474058', '#6e6684', '#a097b2')
@skin
def hewn(q, pal=SANDP, stroke=4.6, tone=.50, edge=1., wide=0., **_):
    """a dressed block: strokes of the chisel all one way, its edges knocked about. wide: more than one, that long"""
    u = q.U; i = 0 * u; d = np.minimum(np.minimum(u, q.W - u), np.minimum(q.V, q.H - q.V))
    if wide: n = max(1, round(q.W / wide)); w = q.W / n; i = np.floor(u / w); d = np.minimum(np.minimum(u - i * w, (i + 1) * w - u), np.minimum(q.V, q.H - q.V))
    a = .5 + 1.1 * hsh(i, q.seed % 7); n1, n2, n3 = q.n(48, 3, 901), q.n(13, 3, 902), q.n(4, 2, 903); l = -u * np.sin(a) + q.V * np.cos(a); g = (u * np.cos(a) + q.V * np.sin(a)) / stroke + .10 * q.n(9, 2, 904); j = np.floor(g); m = np.floor(l / 23. + 9 * hsh(j + 31 * i, 6.)); k = g % 1; z = hsh(j + 31 * i + 77 * m, 2.); w = sm(.6, -.5, q.n(40, 3, 905)) * (z > .22); e = sm(.2, 3.2, d + 1.6 * n2 * edge); v = tone + (hsh(i, 5. + q.seed % 9) - .5) * .12 + .05 * n1 + .035 * n2 + .02 * n3 + .045 * q.n((90, 9, 90), 3, 906) + (.05 * (z - .5) + .075 * (k - .5)) * w
    c = ramp(v, *pal); c = mix(c * .55, c, e) + (sm(4.5, 2.5, d) * e * .05)[..., None]; return c, (1.2 * k ** .7 * w + .4 * n2 + 2.2 * e)
def person(D, x, y, s, lean=0., tool=None, load=None, left=False):
    """one of them, from the side, as they cut themselves: all shoulders. x, y: between the feet"""
    f = -1 if left else 1; p = lambda a, b: (x + f * (a * np.cos(lean) + b * np.sin(lean)) * s, y - (b * np.cos(lean) - a * np.sin(lean)) * s); P = lambda *l, v=255: D.polygon([p(*q) for q in l], fill=v); O = lambda a, b, r, v=255: D.ellipse([p(a, b)[0] - r * s, p(a, b)[1] - r * s, p(a, b)[0] + r * s, p(a, b)[1] + r * s], fill=v)
    P((-7, 0), (-1, 0), (-1, 14), (-8, 14)); P((2, 0), (9, 0), (7, 14), (1, 14)); P((-10, 12), (9, 12), (15, 30), (11, 41), (-6, 44), (-15, 34)); O(-4, 36, 10); O(15, 37, 7.5); P((13, 28), (24, 29), (23, 35), (14, 36)); P((21, 33), (23.5, 33), (23, 40), v=0); O(18, 39, 1.3, 0); P((4, 34), (11, 34), (20, 21), (14, 17), v=215)
    if tool == 'pick': D.line([p(13, 16), p(27, 46)], fill=255, width=max(1, int(2.6 * s))); D.line([p(17, 50), p(27, 46), p(37, 38)], fill=255, width=max(1, int(3.4 * s)))
    if tool == 'rope': D.line([p(17, 19), p(-60, 16)], fill=235, width=max(1, int(2 * s)))
    if load: P((-20, 40), (-3, 47), (-7, 64), (-24, 57), v=235)
def scene(D, W, H, what):
    s = W / 108; g = H * .88
    if what == 'cut':
        for i, (x, w) in enumerate(((.0, .46), (.0, .36), (.0, .24), (.0, .14))): y1 = g - i * H * .185; D.rectangle([W * x, y1 - H * .175, W * w, y1], fill=205 - 14 * i); [D.line([W * w * k, y1 - H * .175, W * w * k, y1], fill=60, width=2) for k in np.arange(.33 if i < 2 else .5, .99, .33 if i < 2 else .5)]
        person(D, W * .60, g, s * .62, .10, 'pick', left=True); person(D, W * .84, g, s * .55, .12, 'pick', left=True); person(D, W * .30, g - H * .185 * 3 + 2, s * .34, 0, 'pick', left=True)
    if what == 'haul':
        D.polygon([(W * .55, g), (W * .74, H * .30), (W * .80, H * .36), (W * .87, H * .14), (W, H * .34), (W, g)], fill=120); [D.rectangle([W * a, H * b, W * (a + .035), H * c], fill=225) for a, b, c in ((.83, .10, .40), (.88, .05, .40), (.93, .13, .40))]; D.rectangle([W * .81, H * .36, W * .99, H * .42], fill=225); D.polygon([(W * .885, H * .42), (W * .915, H * .42), (W * .915, H * .37), (W * .885, H * .37)], fill=30)
        D.rectangle([W * .05, g - H * .27, W * .31, g - H * .05], fill=240); [D.ellipse([W * x - H * .025, g - H * .05, W * x + H * .025, g], fill=200) for x in (.09, .18, .27)]; person(D, W * .47, g, s * .52, .26, 'rope'); person(D, W * .66, g, s * .52, .26, 'rope')
    if what == 'flood':
        D.polygon([(0, 0), (W * .30, 0), (W * .20, H * .16), (W * .25, H * .3), (W * .12, H * .5), (0, H * .56)], fill=95)
        for j in range(5): D.line([(W * t, H * (.60 + j * .068) + 5 * s * np.sin(t * 17 + j) * (1.1 - t)) for t in np.linspace(0, .62 - .05 * j, 40)], fill=210, width=max(2, int(3 * s)))
        for x, k, l in ((.50, .50, True), (.70, .54, False), (.89, .48, True)): person(D, W * x, g - H * .02, s * k, .06, load=l)
        [D.line([(W * .06, H * .05), (W * (.10 + .05 * i), H * .52)], fill=210, width=max(2, int(2 * s))) for i in range(3)]
    if what == 'stay':
        c = W * .5; [D.line([(c + np.sin(a) * H * .30, H * .42 - np.cos(a) * H * .30), (c + np.sin(a) * H * .60, H * .42 - np.cos(a) * H * .60)], fill=150, width=max(2, int(1.8 * s))) for a in np.linspace(-1.9, 1.9, 13)]
        for x, h, w, t in ((0, .62, .085, 0), (-.10, .40, .06, -.25), (.10, .44, .06, .22), (.17, .26, .045, .45), (-.17, .24, .045, -.5)): b = np.array([c + x * W, g]); u = np.array([np.sin(t), -np.cos(t)]); r = np.array([np.cos(t), np.sin(t)]); q = lambda a, z: tuple(b + r * a * W * w + u * z * h * H); D.polygon([q(-1, 0), q(1, 0), q(1, .78), q(.1, 1), q(-1, .74)], fill=250); D.line([q(.1, 0), q(.1, 1)], fill=110, width=2)
        person(D, W * .17, g, s * .50, .22); person(D, W * .83, g, s * .50, .22, left=True); person(D, W * .69, g, s * .25, .1, left=True)
@skin
def relief(q, what='cut', pal=SANDP, **_):
    """a picture cut into a stone, once painted"""
    H_, W_ = q.U.shape; im = Image.new('L', (W_, H_), 0); D = ImageDraw.Draw(im); scene(D, W_, H_, what); m = np.asarray(im, float) / 255; k = max(1., H_ / 90); a = gaussian_filter(m, k * .55); b = gaussian_filter(m, k * 1.6); n1, n2, n3 = q.n(40, 3, 911), q.n(9, 3, 912), q.n(3, 2, 913); x, y = q.U, q.V; e = np.minimum(np.minimum(x, q.W - x), np.minimum(y, q.H - y)); fr = sm(7.6, 6.4, e); worn = sm(.7, 1.5, n1 + .3 * n2); a = a * (1 - .55 * worn)
    c = ramp(.44 + .06 * n1 + .05 * n2 + .02 * n3 + .20 * a - .16 * np.clip(b - a, 0, 1) * 2, *pal); red = sm(.35, .8, a) * sm(.1, -.7, n1 + .5 * n2) * (1 - fr); c = mix(c, c * np.array([1.18, .60, .42]), red * .75); bg = (1 - sm(.1, .3, a)) * sm(-.2, -1.1, n1 - .4 * n2) * (1 - fr); c = mix(c, c * np.array([.60, .74, .86]), bg * .7); c = mix(c, ramp(.56 + .06 * n1 + .05 * n2, *pal), fr); return c, 5.5 * a * (1 - fr) + 4.4 * fr + .4 * n2
@skin
def stripes(q, pal=SLATEP, **_): n = q.n(30, 3, 921); return ramp(.45 + .08 * n + .04 * q.n(5, 2, 922), *pal), .6 * n
@skin
def pitch(q, **_):
    """a way through, where one can't see how far it goes"""
    return 0 * q.P, 0 * q.U
@skin
def melt(q, **_):
    """iron that runs, a skin on it here and there"""
    n = q.n(11, 3, 931); m = q.n((5, 5, 5), 2, 932); g = np.clip(.72 + .30 * n, 0, 1); c = ramp(g, '#401004', '#b03408', '#f88018', '#ffd050', '#fff4b0'); s = sm(.55, 1.1, m); return c * .1, .6 * s, dict(glow=c * (1 - .75 * s)[..., None])
