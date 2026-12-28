"""What each creature is in the game: a person or an enemy, which script it has, and what that's told.
Its size, its reach and its pace are measured on the body; the rest is said here, or left as its kind has it."""
import numpy as np
from roster import all_, BIG
S = 'NA_SE_EN_'
def snd(**k): return {a: (b if b.startswith('NA_') else S + b) for a, b in k.items()}
DEAD = snd(voice='REDEAD_CRY', strikes='REDEAD_ATTACK', hurt='REDEAD_DAMAGE', dies='REDEAD_DEAD')
HAND = snd(voice='DEADHAND_LAUGH', strikes='DEADHAND_BITE', hurt='DEADHAND_DAMAGE', dies='DEADHAND_DEAD', steps='DEADHAND_WALK')
FALL = snd(voice='FALL_AIM', strikes='FALL_CATCH', hurt='FALL_DAMAGE', dies='FALL_DEAD', steps='FALL_WALK')
BONE = snd(voice='STAL_SAKEBI', strikes='STALKID_ATTACK', hurt='STAL_DAMAGE', dies='STAL_DEAD', steps='STAL_WALK')
SLOP = snd(voice='LIKE_UNARI', strikes='LIKE_EAT', hurt='LIKE_DAMAGE', dies='LIKE_DEAD', steps='LIKE_WALK')
FLAP = snd(voice='BUBLE_LAUGH', strikes='BUBLE_BITE', hurt='BUBLE_DAMAGE', dies='BUBLE_DEAD', steps='BUBLE_MOUTH')
GHOST = snd(voice='PO_LAUGH', strikes='PO_CRY', hurt='SHADEST_DAMAGE', dies='PO_DEAD')
GREAT = snd(voice='SHADEST_TAIKO_LOW', strikes='SHADEST_CLAP', hurt='SHADEST_DAMAGE', dies='SHADEST_DEAD', pleased='DEADHAND_LAUGH')
# health in blows of the Kokiri Sword; hurts in hearts. In `values`: hunt.luau and boss.luau say what each does
E = dict(
    tallowick=dict(health=2, hurts=.5, values=dict(speed=52, roams=90, **snd(voice='NUTS_FAINT', hurt='NUTS_DAMAGE', dies='NUTS_DEAD'))),
    quintle=dict(health=6, hurts=1, steady=True, values=dict(speed=46, guards=True, rest=1.8, shakes=2, **snd(hurt='TEKU_DAMAGE', dies='TEKU_DEAD'))),
    gormag=dict(health=30, hurts=1.5, values=dict(speed=34, wave='dust', **snd(voice='DODO_K_CRY', hurt='DODO_K_DAMAGE', dies='DODO_K_DEAD'))),
    hexhair=dict(health=4, hurts=.5, values=dict(speed=95, wakes=130, rest=1.2, **FALL)),                              # a heap of hair on the floor, until it isn't
    backbend=dict(health=4, hurts=1, values=dict(speed=120, lunge=70, rest=1.5, sees=480, **DEAD)),
    trailjaw=dict(health=6, hurts=.5, values=dict(speed=34, how='shock', rest=1.6, **DEAD)),                             # its scream stops him where he stands
    swellsack=dict(health=8, hurts=1, steady=True, values=dict(speed=30, rest=1.6, **SLOP)),
    file=dict(health=10, hurts=1, steady=True, values=dict(speed=52, rest=1.4, turns=110, **DEAD)),                      # seven can't turn quickly: get round behind it
    rackwheel=dict(health=5, hurts=1, values=dict(pace=120, speed=130, lunge=110, turns=130, rest=2, sees=520, **snd(voice='DEADHAND_LAUGH', strikes='STALWALL_DASH', hurt='REDEAD_DAMAGE', dies='REDEAD_DEAD', steps='STALWALL_ROLL'))),
    gibbet=dict(health=5, hurts=1, values=dict(speed=48, guards=True, rest=1.6, **snd(voice='REDEAD_AIM', strikes='STALTU_DOWN', hurt='REDEAD_DAMAGE', dies='REDEAD_DEAD', steps='NA_SE_EV_CHAIN_KEY_UNLOCK_B'))),   # the cage is in the way until he has swung
    eyesore=dict(health=4, hurts=.5, values=dict(speed=40, sees=560, rest=1.2, **snd(voice='GOMA_DEMO_EYE', strikes='LIKE_THROW', hurt='LIKE_DAMAGE', dies='LIKE_DEAD', steps='LIKE_WALK'))),
    mawk=dict(health=3, hurts=.5, values=dict(speed=70, wakes=110, rest=.9, **SLOP)),
    quarterer=dict(health=10, hurts=1.5, steady=True, values=dict(speed=40, how='knock', shakes=4, rest=2, turns=140, **snd(voice='MORIBLIN_VOICE', strikes='MORIBLIN_ATTACK', hurt='REDEAD_DAMAGE', dies='MORIBLIN_DEAD'))),
    slough=dict(health=3, hurts=.5, values=dict(speed=80, wakes=120, rest=1, **FALL)),                                    # an empty skin lying there
    rind=dict(health=6, hurts=1.5, values=dict(speed=44, haste=1.6, rest=1.4, **HAND)),
    clapper=dict(health=5, hurts=1, values=dict(speed=48, guards=True, rest=1.6, **snd(voice='STAL_SAKEBI', strikes='NA_SE_EV_SHIP_BELL', hurt='STAL_DAMAGE', dies='STAL_DEAD'))),
    ribgape=dict(health=5, hurts=1, values=dict(speed=64, rest=1.2, **FLAP)),
    almost=dict(health=6, hurts=1, values=dict(speed=150, shy=True, rest=1, sees=700, leash=1600, **snd(voice='NA_SE_VO_LI_BREATH_REST', strikes='NA_SE_VO_LI_SWORD_L', hurt='NA_SE_VO_LI_DAMAGE_S', dies='NA_SE_VO_LI_FALL_L'))),   # it has his voice; it only moves while he looks away
    lullaby=dict(health=8, hurts=1.5, values=dict(speed=42, haste=2.4, rest=1.6, **snd(voice='DEADHAND_LAUGH', strikes='DEADHAND_BITE', hurt='DEADHAND_DAMAGE', dies='DEADHAND_DEAD'))),       # far off she runs, close by she takes her time
    nobody=dict(health=6, hurts=1, values=dict(speed=50, rest=1.4, **GHOST)),
    knot=dict(health=5, hurts=1, values=dict(speed=105, wakes=150, rest=1.2, **BONE)),
    listen=dict(health=6, hurts=2, values=dict(speed=70, wakes=140, rest=1.8, **snd(voice='LIKE_UNARI', strikes='LIKE_EAT', hurt='LIKE_DAMAGE', dies='LIKE_DEAD', pleased='LIKE_DRINK'))),       # in the dark there's only the light, and it doesn't stir until he's close
    grin=dict(health=4, hurts=1, values=dict(speed=170, shy=True, rest=1.2, sees=800, leash=1800, **GHOST)),
    veil=dict(health=6, hurts=1, values=dict(speed=115, shy=True, rest=1.6, sees=700, leash=1600, **snd(voice='REDEAD_AIM', strikes='REDEAD_CRY', hurt='REDEAD_DAMAGE', dies='REDEAD_DEAD'))),
    congregation=dict(health=30, hurts=1.5, values=dict(speed=30, wave='dust', **{**GREAT, **snd(voice='REDEAD_CRY')})),
    bottomless=dict(health=30, hurts=1.5, values=dict(speed=34, wave='splash', runs='NA_SE_EV_BOMB_DROP_WATER', **{**GREAT, **snd(voice='MOFER_LASTVOICE', dies='MOFER_DEAD')})),
    saint=dict(health=30, hurts=1.5, values=dict(speed=38, wave='fire', runs='NA_SE_EV_FIRE_PILLAR', **{**GREAT, **snd(voice='FANTOM_VOICE', dies='FANTOM_DEAD')})),
    voxhumana=dict(health=36, hurts=2, values=dict(speed=24, wave='dust', rest=2.4, **{**GREAT, **snd(voice='GANON_VOICE_DEMO', dies='FANTOM_LAST')})))
# what the people say, one talk after the other; an empty line starts a new box
TALK = dict(
    scantle=('Step up, step up. Both feet.\n\nHm. You weigh more than you did when you came in.', 'It balances. It should not. Go away.'),
    usher=('Good evening. You are the right way up. We do not see that often.\n\nThis way, please. Mind the step. There is no step, but people like to be told.', 'Your seat has been kept warm for you.\n\nI would not ask by whom.'),
    nanny=('Shh. He has only just dropped off.\n\nWould you like to hold him? No. No, he does not like that. He says you smell of outside.', 'He has his father\'s hand.\n\nHis father wants it back. But he is asleep now.'),
    halves=('We tell the truth.\n\nHe does not.', 'If you find the man with the saw, tell him we are sorry.\n\nTell him we are not.'),
    delver=('Careful where you put your feet. I put mine somewhere, and look at them now.\n\nI dug forty years for the bottom. Then I heard digging. From the other side.', 'It has stopped, the digging.\n\nThat is because it is listening.'),
    confessor=('...\n\nIt turns every ear towards you, and waits.', 'It has heard that one before.\n\nIt heard it from you.'),
    mender=('Hold still, dear. No? Then later.\n\nYou have lovely elbows. I say it to everybody, but I only mean it now and then.', 'These eyes are from a woman who saw it coming.\n\nIt did not help her. It helps me a great deal.'),
    twins=('Seven. Eight. Nine.\n\nHe is hiding. I can feel him breathing, but that does not count.', 'Ninety-nine.\n\nWe know where you live now.'),
    borrow=('A fine face, that. How much?\n\nNo hurry. You will not always need it.', 'I had yours once. In a dream, or in a drawer.\n\nIt pinched at the ears.'),
    pardoned=('They pardoned me. I have it in writing. It is nailed up behind my head, where I cannot read it.\n\nWould you tell me what it says?', 'That is not what it said last time.'),
    ada=('Is the bucket coming down again?\n\nI was so thirsty when I fell in. I am not thirsty now.', 'You can drink from it. I only live there.'),
    larder=('Sit, sit! You are all bones. Bones are good too.\n\nShe eats first. Then you. Then, if there is a then, me.', 'She says you may knock.\n\nDo not knock.'),
    bram=('Do not talk to it. It answers.\n\nIt was a small worry, to begin with. I fed it, that is all. You would have done the same.', 'It says you will be back.\n\nIt is never wrong. That is what is so heavy.'),
    warden=('I lost the key.\n\nPlease do not look through. Somebody always looks back.', 'It turned, last night. The lock.\n\nI had both my hands in my lap.'),
    kindly=('Hello! I am so glad you came! Everybody goes away again, but you came!\n\nWhere do you sleep? Is there a window?', 'Do not look up. It is rude to look up.\n\nHe only wants to hold your hand. He is holding mine, and look how well I am doing!', 'We could be brothers.\n\nHe has more string.'))
VOICE = dict(nanny='DEADHAND_LAUGH', larder='DEADHAND_LAUGH', ada='LIKE_UNARI', delver='REDEAD_AIM', pardoned='REDEAD_AIM', borrow='PO_LAUGH2', kindly='STALKID_WALK', bram='REDEAD_AIM', mender='PO_LAUGH')
WALKS = {'nanny', 'bram', 'ada', 'warden', 'usher'}      # who can be given a path to go up and down
def ends(b, name, t, lo=1, hi=99):
    P = np.concatenate([p['P'][np.unique(p['F'])] for p in b.move(name, t)]); return np.percentile(P, lo, 0), np.percentile(P, hi, 0)
def pace(b, name='walk', n=24):
    """how far a second its walk would carry it: what the soles do while they're down"""
    if name not in b.anims: return 0.
    k = b.anims[name][0]; Q = [np.concatenate([p['P'] for p in b.move(name, j / n)]) for j in range(n + 1)]; Y = np.array([q[:, 1] for q in Q]); low = np.nonzero(Y.min(0) < Y.min() + 4)[0]
    Y0 = Y[0]; Y, Z = Y[:, low], np.array([q[low, 2] for q in Q]); d = np.diff(Z, axis=0) * n / (k / 20); down = (Y[:-1] < Y.min() + 3) & (d < 0); guess = .6 * np.percentile(Y0, 99) / (k / 20); return float(np.clip(np.percentile(-d[down], 60) if down.any() else guess, .7 * guess, 2 * guess))      # what glides, drags or hangs has no soles to go by
RAISE = .42      # of its strike: the lifting; the rest is the blow itself
def measure(b):
    lo, hi = ends(b, 'idle', 0); o = dict(height=float(hi[1]), wide=float(hi[0] - lo[0]), deep=float(hi[2] - lo[2]), pace=pace(b))
    if 'strike' in b.anims:
        q = [ends(b, 'strike', t) for t in (.46, .52, .58, .64)]; o['reach'] = float(max(h[2] for _, h in q)); o['raise'] = b.anims['strike'][0] / 20 * RAISE
    return o
def thing(id_, b):
    """the thing for a place.json"""
    m = measure(b); r = lambda v: round(float(v), 1); big = all_()[id_][0] in BIG or id_ in ('gormag', 'voxhumana'); body = float(np.clip(np.sqrt(m['wide'] * m['deep']) * (.34 if big else .4), 20 if 'strike' in b.anims else 14, 110)); s = dict(model='own/' + id_, scale=.01, radius=r(body), height=r(np.clip(m['height'], 24, 260)), shadow=r(np.clip(body * 1.1, 12, 90)))
    if 'strike' in b.anims:
        e = E.get(id_) or dict(health=5, hurts=.5, values={}); reach = max(m['reach'], body + 22); v = dict(pace=round(m['pace']), reach=round(reach), wide=round(float(np.clip(m['wide'] * .8, 44, 220))), **{'raise': round(m['raise'], 2)}); v.update(e['values']); k = 'boss' if big else 'hunt'
        if not m['pace']: v.update(stays=True, pace=None)
        if big: v.update(high=round(m['height']), health=e['health'], hurts=e['hurts']); s.update(steady=True)
        elif m['height'] > 130: v.update(size=1.6)
        s.update(script=k, health=e['health'], hurts=e['hurts'], **({'steady': True} if e.get('steady') else {})); s.update({'noticed_from': 700} if big or v.get('shy') else {}); fab = 'scripted/enemy'
    else: v = dict(says=list(TALK.get(id_) or (all_()[id_][1],)), watches=160, pace=round(m['pace'])); v.update({'voice': S + VOICE[id_]} if id_ in VOICE else {}); s['script'] = 'tell'; fab = 'scripted/figure'
    s['values'] = {a: x for a, x in v.items() if x is not None}
    return dict(id=id_, prefab=fab, at=[0, 0, 0], facing=0, settings=s)
