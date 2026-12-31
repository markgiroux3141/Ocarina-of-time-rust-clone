"""Saria in a plain undershirt and shorts, ready to have an outfit put on: base(). Her head, hair, ears and hands are the original's, corner for corner."""
import re
import numpy as np
from figure import *
from source import Source
OBJ, SKEL = 'object_sa', 'gSariaSkel'
NAMES = dict(Root='root', Waist='waist', RightChest='chest', Head='head', **{o + a: b + o[0] for o in ('Left', 'Right') for a, b in dict(Thigh='thigh', Shin='shin', Foot='foot', Shoulder='arm', Arm='fore', Hand='hand').items()})
AIM = dict(Waist=(0, -1, 0), RightChest=(0, 1, 0), Head=(0, 1, 0), LeftThigh=(.07, -1, 0), LeftShin=(.02, -1, 0), LeftFoot=(.12, 0, 1), LeftShoulder=(.5, -.86, 0), LeftArm=(.5, -.86, 0), LeftHand=(.5, -.86, 0))
ROOT_AT = (0, 21.0, 0)
#          number, bone, middle, front, back, side
SHAPE = dict(
    torso=[(-3.5, 'waist', 0, .5, .6, .9), (-2.7, 'waist', 0, 1.2, 1.5, 2.6), (-1.3, 'waist', 0, 1.95, 2.3, 3.7), (.2, 'waist', 0, 2.1, 2.15, 3.45), (1.6, 'chest', 0, 2.1, 1.9, 3.05), (4., 'chest', 0, 2.25, 2.0, 3.0), (6.6, 'chest', 0, 2.3, 2.2, 3.3), (8.2, 'chest', 0, 2.05, 2.25, 3.75), (9.2, 'chest', 0, 1.7, 2.0, 3.75), (9.9, 'chest', 0, 1.4, 1.65, 2.6), (10.4, 'chest', 0, 1.25, 1.4, 1.5)],
    neck=[(9.9, 'chest', 0, 1.1, 1.2, 1.3), (11.3, 'head', 0, 1.05, 1.15, 1.15), (12.6, 'head', .2, 1.0, 1.2, 1.1)],
    arm=[(-.1, 'armL', 0, .8, .8, .6), (.03, 'armL', 0, 1.3, 1.35, 1.15), (.28, 'armL', 0, 1.25, 1.3, 1.2), (.6, 'armL', 0, 1.1, 1.15, 1.05), (.9, 'armL', 0, .97, 1.05, .95), (1.1, 'foreL', 0, 1.0, 1.05, .95), (1.4, 'foreL', 0, 1.05, 1.05, .95), (1.75, 'foreL', 0, .95, .95, .85), (2., 'foreL', 0, 1.0, .95, .85)],
    leg=[(-.28, 'thighL', 0, 1.4, 1.6, 1.3), (.04, 'thighL', 0, 2.05, 2.3, 1.8), (.3, 'thighL', 0, 1.95, 2.1, 1.75), (.6, 'thighL', 0, 1.65, 1.7, 1.55), (.9, 'thighL', .1, 1.45, 1.4, 1.35), (1.1, 'shinL', .1, 1.4, 1.4, 1.3), (1.35, 'shinL', -.1, 1.3, 1.65, 1.35), (1.65, 'shinL', -.1, 1.05, 1.3, 1.1), (1.93, 'shinL', -.05, .95, 1.1, .95), (2.06, 'shinL', 0, .9, 1.0, .9)],
    #      number, bone, along, half as wide, high
    foot=[(0., 'footL', -1.5, .7, 1.5), (.15, 'footL', -.9, 1.0, 2.5), (.38, 'footL', .7, 1.1, 2.6), (.6, 'footL', 2.4, 1.35, 1.7), (.82, 'footL', 4.0, 1.5, 1.15), (.95, 'footL', 5.0, 1.25, .9), (1., 'footL', 5.4, .7, .6)],
    last=[(0., 'footL', -1.75, .9, 1.9), (.15, 'footL', -1.1, 1.2, 2.9), (.38, 'footL', .7, 1.3, 2.95), (.6, 'footL', 2.4, 1.5, 2.25), (.82, 'footL', 4.2, 1.5, 1.7), (.95, 'footL', 5.5, 1.05, 1.25), (1., 'footL', 6.1, .45, .8)])
EYES = ('open', 'half', 'closed', 'surprised', 'sad'); MOUTHS = ('closed', 'closed2', 'smiling_open', 'frowning', 'surprised')
_F = {'surprised': 'Suprised'}      # as the file has it
def face(kind, name): return f'gSaria{kind}' + _F.get(name, ''.join(w.title() for w in name.split('_'))) + 'Tex'
def linen(c, hem, w=48, h=48, seed=3):
    """plain cloth, folded a little; hem: where its edges are, over its height"""
    p = Pic(w, h, c, seed, 'x'); p.mul(1 + .05 * p.noise(5, 9) + .015 * p.noise(.5)); p.mul(1 - .10 * np.clip(p.noise(2.2, 12) - .8, 0, 1))
    for y in hem: p.mul(1 - .22 * np.exp(-((p.y - y) / .55) ** 2)); p.mul(1 + .06 * np.exp(-((p.y - y - 1.3) / .6) ** 2))
    return p.done(contrast=1.0)
def toes(tone):
    """skin, with her toes on the front of it as her fingers are on her hands"""
    p = Pic(32, 64, '#ffffff', 5); p.c[:] = tone; p.mul(1 + .015 * p.noise(5)); d = tone * [.62, .45, .30]
    for x in (11.5, 13.8, 16., 18.2, 20.5): p.on(d, .8 * p.line([(x, 52), (x + (x - 16) * .1, 64)], .75, .5))
    return p.done(sat=1.0, contrast=1.0)
def skin(tone, seed=5):
    p = Pic(32, 32, '#ffffff', seed); p.c[:] = tone; p.mul(1 + .018 * p.noise(5)); return p.done(sat=1.0, contrast=1.0)
def base(sleeves=.6, shorts=.62, shirt='#cfc8b8', breeches='#cfc8b8', eyes='open', mouth='closed2', blinks=True, name='Saria'):
    """sleeves: how far down the undershirt's go (.28 to 2), shorts: the same down the leg (.3 to 1.93); shirt, breeches: their colours"""
    src = Source(OBJ, SKEL, 'gSaria'); sleeves, shorts = float(np.clip(sleeves, .28, 2)), float(np.clip(shorts, .3, 1.93))
    def keep(s):
        s.tone = src.prims[7]['tex'][0, 0, :3].copy(); s.pic('skin', skin(s.tone)); s.pic('foot', toes(s.tone), 'clamp'); s.pic('shirt', linen(shirt, (2, 47))); s.pic('sleeve', linen(shirt, (45.5,), seed=4), 'clamp'); s.pic('shorts', linen(breeches, (3,), seed=6)); s.pic('leg', linen(breeches, (45.5,), seed=7), 'clamp'); s.pic('hair', src.prims[8]['tex'], src.prims[8]['wrap'])
        s.piece(7, 'hands'); s.piece(8, 'hair'); s.piece(9, 'face'); s.piece(11, 'ears')
        s.piece(10, 'hair', where=lambda P: P[:, 0].mean() > 3)      # where her headband was there's hair: the same faces
        for p in (12, 13): s.piece(p, 'eyes', src.pic(face('Eye', eyes)))
        s.pics['eyes']['wrap'] = 'clamp'; s.piece(14, 'mouth', src.pic(face('Mouth', mouth)))
        if blinks: lids(s)
    s = Figure(name, src, NAMES, AIM, ROOT_AT, SHAPE, keep); T = [t[0] for t in SHAPE['torso']]
    s.flesh('torso', T[:4], 'shorts', 12, caps=('shorts', None), top=True); s.flesh('torso', T[2:][::-1], 'shirt', 12, out=.3); s.flesh('neck', [9.9, 11.3, 12.6], 'skin', 8, tint=[.8, .72, .6])
    for part, to, end, cloth in (('arm', sleeves, 2., 'sleeve'), ('leg', shorts, 2.06, 'leg')):
        s.flesh(part, s.places(part, SHAPE[part][0][0], to), cloth, 8, True, caps=(cloth, None), out=.3); s.flesh(part, s.places(part, to, end), 'skin', 8, True)
    s.flesh('foot', [t[0] for t in SHAPE['foot']], 'foot', 8, True, caps=('skin', 'skin'))
    dance(s, blinks); return s
def lids(s):
    """Her eyes closed, on a bone of their own: it keeps them in the middle of her head and turns them to the front for a blink (the game can't change
    the pictures of a model of one's own)"""
    P = np.concatenate([s.src.prims[p]['P'] for p in (12, 13)]); P = np.array([s.at['head'] + s.stand['head'] @ p for p in P]); c = (P.min(0) + P.max(0)) / 2; at = np.array([0, c[1], P[:, 2].min() - 2.4]); s.bone('lids', 'head', at)
    away = rot(0, 180, 0)
    def turn(X, way=False): return X @ away.T if way else (X - at) @ away.T + at
    for p in (12, 13): s.piece(p, 'lids', s.src.pic(face('Eye', 'closed')), push=.05, bone='lids', move=turn)
    s.pics['lids']['wrap'] = 'clamp'
LOOPS = {'WaitArmsToSide', 'PlayingOcarina', 'Run', 'Wave', 'WaitOnBridge', 'HandsBehindBackWait', 'RightArmExtendedWait', 'HoldOutOcarina', 'HoldOcarina', 'StandHandsOnHips', 'Sitting3'}
def dance(s, blinks):
    """all of the original's movements by their own names (`run`, `hands_on_face`), and the three every script asks for: idle, walk, talk"""
    from scipy.spatial.transform import Slerp
    snake = lambda x: re.sub(r'(?<=[a-z0-9])(?=[A-Z])', '_', x).lower(); own = {m: s.src.turns(m) for m in s.src.moves}; again = lambda W, at, k: ({b: np.concatenate([r[:-1]] * (k - 1) + [r]) for b, r in W.items()}, np.concatenate([at[:-1]] * (k - 1) + [at]))
    for m, (W, at) in own.items(): s.move_as(snake(m), W, at, m in LOOPS)
    s.move_as('idle', *again(*own['WaitArmsToSide'], 4), True); s.move_as('talk', *again(*own['RightArmExtendedWait'], 3), True)
    # walking she never does: half of her running, half of her standing, and slower
    W, at = own['Run']; S, a0 = own['WaitArmsToSide']; n = 25; k = np.linspace(0, len(at) - 1, n); L = lambda W, at: {b: (r if s.src.up[b] is None else np.einsum('nji,njk->nik', W[s.src.up[b]], r)) for b, r in W.items()}; R, I = L(W, at), L(S, a0); out = {}
    for b in s.src.bones:
        q = Slerp(np.arange(len(at)), Q.from_matrix(R[b]))(k).as_matrix(); share = .38 if b == 'RightChest' else .5; r = np.stack([Slerp([0, 1], Q.from_matrix(np.stack([I[b][0], x])))(share).as_matrix() for x in q]); out[b] = r if s.src.up[b] is None else out[s.src.up[b]] @ r
    at = np.repeat(a0[:1], n, 0); sole = lambda o: np.minimum(*[(out[o + 'Thigh'][:, 1, 0] * s.src.off[o + 'Shin'][0] + out[o + 'Shin'][:, 1, 0] * s.src.off[o + 'Foot'][0] + np.minimum(out[o + 'Foot'][:, 1, 1] * 2.4 + out[o + 'Foot'][:, 1, 0] * e, 0)) for e in (-1.5, 5.)]) + out['Waist'][:, 1, 0] * s.src.off[o + 'Thigh'][0]
    at[:, 1] = -np.minimum(sole('Left'), sole('Right')); s.move_as('walk', out, at, True)
    if blinks:
        for name, m in s.moves.items():      # every three seconds or so, for three frames, as the original's
            n = m['n']; shut = np.zeros(n, bool); [shut.__setitem__(slice(i, i + 3), True) for i in range(17, n - 3, 58)]; m['T']['lids'] = m['T']['head'] @ np.where(shut[:, None, None], rot(0, 180, 0), np.eye(3))
