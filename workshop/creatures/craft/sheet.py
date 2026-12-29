"""What each creature is in the game: a person or an enemy, which script it has, and what that's told.
Its size, its reach and its pace are measured on the body; the rest is said here, or left as its kind has it."""
import numpy as np
from roster import all_, is_boss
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
E.update(
    # the works
    comber=dict(health=4, hurts=1, values=dict(speed=50, rest=1.6, **FALL)),
    gaffer=dict(health=10, hurts=1.5, steady=True, values=dict(speed=42, reach=62, how='knock', shakes=3, rest=2, turns=130, **snd(voice='MORIBLIN_VOICE', strikes='MORIBLIN_ATTACK', hurt='LIKE_DAMAGE', dies='MORIBLIN_DEAD'))),
    jangle=dict(health=4, hurts=1, values=dict(speed=90, wakes=130, rest=1.4, **snd(voice='NA_SE_EV_CHAIN_KEY_UNLOCK_B', strikes='NA_SE_EV_TRAP_BOUND', hurt='STAL_DAMAGE', dies='STAL_DEAD', steps='STALKID_WALK'))),      # a heap of scrap, until it isn't
    lathe=dict(health=6, hurts=1.5, values=dict(speed=48, rest=1.8, **snd(voice='DEADHAND_LAUGH', strikes='STALTU_DOWN', hurt='REDEAD_DAMAGE', dies='REDEAD_DEAD'))),
    mewler=dict(health=4, hurts=1, values=dict(speed=34, haste=3, rest=1.5, sees=480, **snd(voice='GOMA_BJR_CRY', strikes='LIKE_EAT', hurt='GOMA_BJR_DAM1', dies='GOMA_BJR_DEAD', pleased='LIKE_DRINK'))),      # from far off it comes much too fast
    redkite=dict(health=3, hurts=.5, values=dict(speed=105, lunge=80, rest=1.6, sees=520, **FLAP)),
    uncle=dict(health=8, hurts=1.5, steady=True, values=dict(speed=58, how='knock', shakes=3, rest=1.9, **snd(voice='NA_SE_EV_GANON_HORSE_GROAN', strikes='WOLFOS_ATTACK', hurt='REDEAD_DAMAGE', dies='REDEAD_DEAD'))),
    ampoule=dict(health=4, hurts=.5, values=dict(speed=70, how='shock', rest=1.7, **snd(voice='BIRI_FLY', strikes='BIRI_SPARK', hurt='BIRI_JUMP', dies='BIRI_DEAD', steps='TEKU_WALK'))),
    kiln=dict(health=30, hurts=1.5, values=dict(speed=26, wave='fire', runs='NA_SE_EV_FIRE_PILLAR', rest=2.4, **{**GREAT, **snd(voice='VALVAISA_ROAR', dies='VALVAISA_DEAD')})),
    babel=dict(health=32, hurts=1.5, values=dict(speed=30, wave='dust', rest=2.2, **{**GREAT, **snd(voice='FANTOM_VOICE', dies='FANTOM_LAST')})),
    # out of doors
    hollowhart=dict(health=6, hurts=1, values=dict(speed=115, lunge=100, turns=120, how='knock', rest=2, sees=560, **snd(voice='NA_SE_EV_GANON_HORSE_NEIGH', strikes='NA_SE_EV_HORSE_LAND', hurt='NA_SE_EV_HORSE_GROAN', dies='NA_SE_EV_GANON_HORSE_GROAN', steps='NA_SE_EV_HORSE_WALK'))),      # it can't turn as it charges
    bellowsback=dict(health=6, hurts=1, steady=True, values=dict(speed=40, how='fire', rest=1.8, **snd(voice='NA_SE_EV_FLAME_IGNITION', strikes='DODO_J_FIRE', hurt='TEKU_DAMAGE', dies='TEKU_DEAD', steps='TEKU_WALK'))),
    oilskin=dict(health=6, hurts=1, values=dict(speed=46, rest=1.4, **SLOP)),
    dromedread=dict(health=8, hurts=1, steady=True, values=dict(speed=64, rest=1.7, **snd(voice='NA_SE_EV_COW_CRY', strikes='LIKE_EAT', hurt='NA_SE_EV_HORSE_GROAN', dies='MORIBLIN_DEAD'))),
    ringbell=dict(health=4, hurts=1, values=dict(speed=38, wakes=130, rest=1.5, **{**DEAD, **snd(voice='NA_SE_EV_SHIP_BELL')})),      # one more grave, until it rings
    coldsnap=dict(health=8, hurts=1, steady=True, values=dict(speed=34, how='ice', rest=2, **snd(voice='FREEZAD_BREATH', strikes='NA_SE_EV_ICE_BROKEN', hurt='FREEZAD_DAMAGE', dies='FREEZAD_DEAD'))),
    cradle=dict(health=5, hurts=1, values=dict(speed=95, wakes=120, rest=1.4, **snd(voice='GOMA_BJR_CRY', strikes='STALTU_DOWN', hurt='GOMA_BJR_DAM1', dies='GOMA_BJR_DEAD', steps='TEKU_WALK'))),
    gristmill=dict(health=34, hurts=2, values=dict(speed=34, wave='dust', runs='NA_SE_EV_STONE_ROLLING', rest=2.4, **{**GREAT, **snd(voice='NA_SE_EV_WIND_TRAP', dies='SHADEST_DEAD')})),
    # the large ones
    overlong=dict(health=8, hurts=1, steady=True, values=dict(speed=34, rest=2, turns=100, sees=520, **{**DEAD, **snd(voice='REDEAD_AIM', strikes='NA_SE_EV_GANON_MANTLE')})),      # slow, and his arms get there before he does
    wartlord=dict(health=12, hurts=1.5, steady=True, values=dict(speed=62, lunge=70, how='knock', shakes=4, rest=2.2, turns=110, **snd(voice='MORIBLIN_VOICE', strikes='MORIBLIN_ATTACK', hurt='WOLFOS_DAMAGE', dies='MORIBLIN_DEAD', steps='MORIBLIN_WALK'))),
    marabou=dict(health=7, hurts=1, values=dict(speed=58, rest=1.5, sees=520, **snd(voice='KAICHO_CRY', strikes='KAICHO_ATTACK', hurt='EIER_DAMAGE', dies='KAICHO_DEAD'))),
    gallowsback=dict(health=12, hurts=1.5, steady=True, values=dict(speed=32, how='knock', shakes=4, rest=2.4, turns=100, **snd(voice='NA_SE_EV_WOODDOOR_OPEN', strikes='NA_SE_EV_WOOD_BOUND', hurt='REDEAD_DAMAGE', dies='MORIBLIN_DEAD', steps='MORIBLIN_WALK'))),
    hayward=dict(health=7, hurts=1, values=dict(speed=66, wakes=170, rest=1.7, sees=520, **snd(voice='KAICHO_CRY', strikes='NA_SE_EV_KAKASHI_SWING', hurt='NA_SE_EV_KAKASHI_ROLL', dies='REDEAD_DEAD'))),      # only a scarecrow, until he's close
    conger=dict(health=8, hurts=1, values=dict(speed=74, lunge=50, rest=1.5, **SLOP)),
    poppet=dict(health=8, hurts=1, values=dict(speed=50, haste=2.2, rest=1.6, sees=560, **snd(voice='TWINROBA_YOUNG_LAUGH', strikes='STALTU_DOWN', hurt='GOMA_BJR_DAM1', dies='GOMA_BJR_DEAD', pleased='TWINROBA_YOUNG_LAUGH'))),
    underking=dict(health=36, hurts=2, values=dict(speed=30, wave='dust', rest=2.4, **{**GREAT, **snd(voice='MGANON_BREATH', dies='SHADEST_DEAD')})))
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
    kindly=('Hello! I am so glad you came! Everybody goes away again, but you came!\n\nWhere do you sleep? Is there a window?', 'Do not look up. It is rude to look up.\n\nHe only wants to hold your hand. He is holding mine, and look how well I am doing!', 'We could be brothers.\n\nHe has more string.'),
    mott=('Mind where you put those boots. I scrubbed that step this morning.\n\nIt did not help. It never helps. But I scrubbed it.', 'It rains down here two days after it has stopped up there. You try drying a sheet.\n\nWell? Are you going to hold that basket, or just look at it?', 'Still here? So is the mud.'),
    harl=('No.', 'Whatever it is you broke, you broke it. Hit it again and see if it likes that better.\n\nThat is all I do.', 'You are standing in my light. There was little enough of it.'),
    sprake=('Name. No, do not tell me. I have you down already.\n\nOne pair of boots, worn. One air of importance, unearned.', 'I have been over these figures nine times. They are correct. It is the village that is wrong.', 'You owe for the looking.'),
    nobb=('Shh.\n\n... No. Gone. You breathe like a cow.', 'It is deeper than my pole, that pond. It is deeper than two of my poles. I had two.\n\nThere is a door down there. I have only the one eye, but I have seen it.', 'It had the other eye off me. I would like it back. I am not in a hurry.'),
    dreb=('Hundred and ninety steps I cut in that wall. Know how many are left?\n\nNo. Nor does anybody. They went down one at a time, with somebody on them.', 'This lump? Forty years of carrying other people\'s stairs.\n\nDo not touch it.', 'Feet up when you walk. You are wearing it out.'),
    cobb=('What.', 'I am not doing anything. I was not doing anything before, either.\n\nWhoever told you, it was not me.', 'My nose does that. Go and look at somebody else\'s.'))
VOICE = dict(nanny='DEADHAND_LAUGH', larder='DEADHAND_LAUGH', ada='LIKE_UNARI', delver='REDEAD_AIM', pardoned='REDEAD_AIM', borrow='PO_LAUGH2', kindly='STALKID_WALK', bram='REDEAD_AIM', mender='PO_LAUGH')
TALK.update(
    plumb=('Is that you, up there? One pull for down, two for up.\n\nI have pulled two. I have been pulling two for a long while.', 'The rope still goes tight now and then.\n\nThey are not pulling me up. They are feeling what is on the end.'),
    gauze=('Visiting is over. Visiting was over before you were born.\n\nSay hello to the jar, then. He likes a new voice.', 'His colour is better today.\n\nYours is not. Do sit down.'),
    retort=('Do not touch! That one bites. That one is only pretty.\n\nEverything is something else, if you boil it for long enough. Hold out your arm.', 'I boiled down a man who was never sorry.\n\nThere was a spoonful of it at the bottom, after all.'),
    pobble=('Oo! A warm one! A warm one with legs!\n\nIt is so bright here. Is it bright where you are?', 'My friend went to look at the dark part.\n\nNow the dark part sounds like my friend.'),
    wager=('Sit down, sit down, there is a chair.\n\nDo not look at his cards. Do not look at mine. Look at what is on the table. Do you know it?', 'He is bluffing.\n\nHe has been bluffing since he died.'),
    nails=('...what was the...\n\nI had it. It was a short word. Everything down there was made for the sake of it.', 'Mind the nails. That one goes all the way to the bottom.\n\nSomebody down there has been biting it.'),
    vellum=('A map, my dear? It is my very best. Follow the blue line.\n\nThat is not ink. That is only where I was cold.', 'You have a good broad back. There is a whole country in a back like that.\n\nCome again when you are tired.'),
    burr=('Got you! No. Yes! I am on your sleeve. I am on everybody\'s sleeve.\n\nWhere are we going?', 'I was inside a deer once. It was dark, and then it was not a deer.'),
    scoria=('Come close, my duck, you are shivering. I am knitting you something.\n\nIt has to be put on hot. Lift up your arms.', 'My last one ran about so when he put it on!\n\nSo pleased. All the way down to the lake.'),
    brine=('She is a good boat. She was a good barrel. I row, and the shore keeps its distance.\n\nWe understand each other, the shore and I.', 'Never tell the crab your name. I did.\n\nHe sends the letters now.'),
    chirr=('And on the ninth day the sand said: be still. And on the tenth we ate.\n\nThere is no eleventh day. There is only a page that has been eaten.', 'We are a small order. I was forty brothers when the winter began.\n\nPeace be with you. You look nourishing.'),
    wick=('Good evening. It is evening. It is always evening, on my road.\n\nPlease do not blow. People do, for a joke.', 'There is no one to light them for. I light them so there will be no one there.\n\nIt is when a lamp is out that there might be.'),
    paddock=('Speak up. No, closer. Closer than that.\n\nI knew your grandfather. He is round the back. Say good evening to him.', 'I never forget a face.\n\nI have nowhere to put them down.'),
    littletom=('Hullo. I am being quiet.\n\nThis is Button. Button is quiet too. Button used to be louder.', 'Mother is coming back when I am small again.\n\nI am holding my knees in. Is it working?'))
VOICE.update(gauze='PO_LAUGH', retort='TWINROBA_YOUNG_LAUGH', pobble='BIRI_BUBLE', nails='REDEAD_AIM', wager='STALKID_WALK', vellum='TWINROBA_LAUGH', scoria='GOLON_CRY', burr='NUTS_FAINT', brine='LIKE_UNARI', wick='PO_KANTERA', paddock='NA_SE_EV_FROG_CRY_0', littletom='OCTAROCK_BUBLE')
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
    m = measure(b); r = lambda v: round(float(v), 1); big = is_boss(id_); body = float(np.clip(np.sqrt(m['wide'] * m['deep']) * (.34 if big else .4), 20 if 'strike' in b.anims else 14, 110)); s = dict(model='own/' + id_, scale=.01, radius=r(body), height=r(np.clip(m['height'], 24, 260)), shadow=r(np.clip(body * 1.1, 12, 90)))
    if 'strike' in b.anims:
        e = E.get(id_) or dict(health=5, hurts=.5, values={}); reach = max(m['reach'], body + 22); v = dict(pace=round(m['pace']), reach=round(reach), wide=round(float(np.clip(m['wide'] * .8, 44, 220))), **{'raise': round(m['raise'], 2)}); v.update(e['values']); k = 'boss' if big else 'hunt'
        if not m['pace']: v.update(stays=True, pace=None)
        if big: v.update(high=round(m['height']), health=e['health'], hurts=e['hurts']); s.update(steady=True)
        elif m['height'] > 130: v.update(size=1.6)
        s.update(script=k, health=e['health'], hurts=e['hurts'], **({'steady': True} if e.get('steady') else {})); s.update({'noticed_from': 700} if big or v.get('shy') else {}); fab = 'scripted/enemy'
    else: v = dict(says=list(TALK.get(id_) or (all_()[id_][1],)), watches=160, pace=round(m['pace'])); v.update({'voice': VOICE[id_] if VOICE[id_].startswith('NA_') else S + VOICE[id_]} if id_ in VOICE else {}); s['script'] = 'tell'; fab = 'scripted/figure'
    s['values'] = {a: x for a, x in v.items() if x is not None}
    return dict(id=id_, prefab=fab, at=[0, 0, 0], facing=0, settings=s)
