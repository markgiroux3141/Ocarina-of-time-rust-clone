"""The kinds of faces of the Shoal, and who has which (WHOSE). To see somebody with another: FACE=cold python workshop/races/see.py shoal face gar (FACE=plain: the first, smiling ones)
Each takes what a design says to `fair` and says it differently. Their colours, fins and marks stay."""
from shoal import *
def soft(col, P, r, a, s_=1.): return on_face(col, P, r, a, soft=s_)
def dusk(P, r, a, s_=1., tint=(.80, .92, 1.)):
    """shade, drawn on: the skin's own colour, darker and a little cooler"""
    def f(X, N, C, k):
        if not k['head']: return C
        L = k['local']; m = (seg(np.stack([np.abs(L[:, 0]), L[:, 1]], 1), P, r, s_) * sm(-.5, 1.5, L[:, 2]) * a)[:, None]; return C * (1 - m * (1 - .45 * np.array(tint)))
    return f
def hood(col, dark, y=-2.4, rise=.30, nose=-2.0):
    """the head's colour over all of the upper face, darkest round the eyes; only the cheeks and the chin stay pale"""
    def f(X, N, C, k):
        if not k['head']: return C
        L = k['local']; x = np.abs(L[:, 0]); e = y + rise * x + (nose - y) * sm(1.6, .5, x); m = (sm(e - 1.3, e + 1.1, L[:, 1]) * sm(-13, -9, L[:, 2]))[:, None]; g = sm(6.5, 1.0, np.hypot(L[:, 1] + .6, (x - 3) * .6))[:, None]; return C * (1 - m) + (hue(col) * (1 - g) + hue(dark) * g) * m
    return f
def ridge(x0=1.3, y0=.9, z0=7.1, x1=5.6, y1=2.2, z1=4.9, r=.85, b=1.2):
    """a brow that stands out over the eyes"""
    return lambda f: [f.path([(s * x0, y0, z0), (s * (x0 + x1) / 2, (y0 + y1) / 2 + .25, (z0 + z1) / 2 + .55), (s * x1, y1, z1)], (r * .8, r, r * .5), b) for s in (-1, 1)]
def bones(x=4.9, y=-2.7, z=3.7, r=(1.5, .9, 1.7)):
    return lambda f: [f.ell((s * x, y, z), r, 1.6, turn=(0, 0, s * 24)) for s in (-1, 1)]
def both(*F):
    F = [x for x in F if x]
    return lambda f: [x(f) for x in F]
def said(o, **k): return {**o, **k}
def cold(o):
    """grown up: a longer face, a brow, level narrow eyes under heavy lids, a mouth that gives nothing away"""
    e, m = dict(o['eye'] or {}), dict(o['mouth'] or {}); a, b = e.get('size', (2.75, 1.75))
    e.update(size=(a * .98, min(b, 1.7) * .92), lids=.40, low_=.52, tilt=min(e.get('tilt', 17), 15), wing=.35, lash=1.15, glint=.25, iris_=.80, look=(-.04, .10), pupil=.36, ha=.6, brow=0)
    m.update(level=True, smile=-.22, w=m.get('w', 1.9) * .82, full=m.get('full', .3) * .7)
    return said(o, eye=e, mouth=m, long=o['long'] * 1.08, jaw=o['jaw'] * .94, nose=o['nose'] * 1.1, full=o['full'] * .6, more=both(o['more'], ridge(r=.7), bones()), marks=[*o['marks'], dusk([(5.6, -4.0), (3.6, -7.2)], .7, .35, 1.3), dusk([(1.7, .5), (2.6, .9)], .5, .5, .9)])
def river(o):
    """the river guard's: dark slanting eyes without any white, a sharp nose, hardly a mouth"""
    e = dict(o['eye'] or {}); e = dict(style='dark', col='#8a949c', at=e.get('at', (3.45, -.6)), size=(2.45, 1.28), tilt=27, wing=.9, lash=.8, halo=e.get('halo', '#3a9a9a'), ha=.75, line='#0a0c14', glint=.30, lids=.12)
    m = dict(level=True, smile=-.15, w=1.25, full=0, y=-6.9 * o['long'], line='#3a3444')
    return said(o, eye=e, mouth=m, nose=o['nose'] * .9 + .45, chin=o['chin'] * .85, jaw=o['jaw'] * .90, tail_=max(o['tail_'], 1.5), full=o['full'] * .6, more=both(o['more'], bones(r=(1.2, .7, 1.4))), marks=[*o['marks'], dusk([(5.4, -4.2), (3.4, -7.4)], .6, .28, 1.3)])
def gaunt(o):
    """old blood: narrow, hollow under the cheekbones, small eyes far back under the brow, a wide thin mouth that turns down"""
    e = dict(o['eye'] or {}); e.update(style='white', at=(3.35, -.75), size=(2.25, 1.10), lids=.30, low_=.60, tilt=12, wing=0, lash=1.0, glint=.2, iris_=.95, pupil=.30, look=(-.02, .12), ha=.75, brow=0, white='#d8dcd0', line='#0e0c14')
    m = dict(level=True, smile=-.6, w=2.4, full=0, y=-7.2 * o['long'] * 1.12, line='#1c141c')
    cut = lambda f: [f.ell((s * 5.7 * o['wide'], -5.4, 5.6), (1.7, 2.9, 2.0), 1.8, cut=True, turn=(0, 0, s * -18)) for s in (-1, 1)]
    return said(o, eye=e, mouth=m, long=o['long'] * 1.16, wide=o['wide'] * .94, jaw=o['jaw'] * .92, chin=o['chin'] * 1.1, nose=o['nose'] * 1.2, full=o['full'] * .4, more=both(o['more'], ridge(r=1.15, y0=.7, z0=7.5, b=1.), bones(y=-2.4, r=(1.6, .85, 1.8)), cut), marks=[*o['marks'], dusk([(5.6, -4.3), (3.8, -8.4)], .5, .50, 1.4), dusk([(1.8, .3), (4.6, .9)], .5, .75, .9), dusk([(2.0, -2.5), (4.0, -2.6)], .15, .35, .5), dusk([(1.7, -5.8), (2.9, -7.8)], .06, .40, .35)])
def pike(o):
    """less like us: no nose to speak of, small black eyes far apart that never shut, a long mouth down at its corners"""
    e = dict(o['eye'] or {}); w = o['wide']
    e.update(style='dark', col='#9aa4a0', at=(4.5 * w, -.1), size=(1.75, 1.05), lids=.10, low_=.85, tilt=10, wing=.2, lash=1., glint=.45, ha=.8, brow=0, line='#07080c')
    m = dict(level=True, smile=-.75, w=3.9, full=0, y=-6.0 * o['long'], line='#120e14')
    snout = lambda f: (f.path([(0, 1.5, 6.2), (0, -4.6, 8.0)], (2.4, 2.9), 3), f.ell((0, -7.4, 5.8), (2.7, 1.6, 2.6), 2.2, bone='jaw'))
    return said(o, eye=e, mouth=m, nose=-1.4, long=o['long'] * .98, jaw=o['jaw'] * 1.12, chin=o['chin'] * 1.5, full=o['full'] * .7, more=both(o['more'], snout, ridge(x0=2.2, y0=1.1, z0=6.6, x1=6.0, y1=1.9, z1=4.2, r=.8)), marks=[*o['marks'], dusk([(.8, -3.9), (1.15, -4.5)], .05, .8, .28), dusk([(2.4, 1.0), (5.4, 1.2)], .3, .5, .9), dusk([(4.6, -7.4), (2.0, -9.2)], .5, .3, 1.2)])
def hooded(o):
    """marked: the head's colour comes down over the eyes, nearly black there, and out of it look narrow eyes that only shine"""
    e = dict(o['eye'] or {}); c = o['cap_'] or {}; col = c.get('col', '#5a2c18'); dark = hue(c.get('dark') or col) * .34
    e.update(style='white', col=None, at=(3.5, -.35), size=(2.35, .82), lids=.25, low_=.55, tilt=15, wing=0, lash=.4, glint=0, ha=0, brow=0, white='#cfdcc8', line='#08080e')
    m = dict(level=True, smile=-.2, w=1.6, full=0, y=-7.0 * o['long'] * 1.08, line='#2a2030')
    return said(o, eye=e, mouth=m, cap_=dict(col=col, dark=c.get('dark'), at=c.get('at', 5)), long=o['long'] * 1.10, jaw=o['jaw'] * .96, nose=o['nose'] * 1.05, full=o['full'] * .5, more=both(o['more'], ridge(r=.8), bones()), marks=[*o['marks'], hood(col, dark), dusk([(5.6, -4.6), (3.7, -7.8)], .6, .3, 1.2)])
def shaded(o):
    """river and hooded in one: the river guard's dark slanting eyes and sharp nose, under a hood of the head's colour"""
    c = o['cap_'] or {}; col = c.get('col', '#5a2c18'); r = river(o); e = said(r['eye'], size=(2.5, 1.12), tilt=22, wing=.3, lash=.5, ha=0, col='#c4d4cc', glint=.35, lids=.15, line='#06070c')
    return said(r, eye=e, cap_=dict(col=col, dark=c.get('dark'), at=c.get('at', 5)), long=o['long'] * 1.05, more=both(r['more'], ridge(r=.75)), marks=[*r['marks'], hood(col, hue(c.get('dark') or col) * .62, y=-2.0)])
STYLES = dict(cold=cold, river=river, gaunt=gaunt, pike=pike, hooded=hooded, shaded=shaded)
KEPT = ('river', 'shaded', 'hooded')      # chosen on 2026-12-29; the others were passed over
WHOSE = {**dict.fromkeys(('nacre', 'minnow', 'dredge', 'bloat', 'quaver', 'balm', 'gar'), 'river'), **dict.fromkeys(('meridian', 'sterling', 'oarlock', 'filament'), 'shaded'), **dict.fromkeys(('sounding', 'mantle', 'thermidor', 'mallet', 'undertow'), 'hooded')}
