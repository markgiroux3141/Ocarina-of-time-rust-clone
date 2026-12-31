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
# the Tor, people of stone (designs/tors.py). Those who fight can be friends as well: they have something to say, too
STONE = snd(voice='GOLON_WAKE_UP', strikes='NA_SE_EV_STONE_BOUND', hurt='DODO_K_DAMAGE', dies='NA_SE_EV_ROCK_BROKEN', steps='AMOS_WALK')
E.update(
    hobnail=dict(health=9, hurts=1, steady=True, values=dict(speed=40, guards=True, how='knock', shakes=3, rest=2, turns=100, **STONE)),      # behind his door until he has struck
    scarp=dict(health=10, hurts=1.5, steady=True, values=dict(speed=66, haste=1.5, lunge=40, how='fire', shakes=4, rest=2.2, sees=520, **{**STONE, **snd(voice='DODO_K_OTAKEBI')})),
    halfmend=dict(health=8, hurts=1, steady=True, values=dict(speed=50, how='knock', shakes=2, rest=1.7, **{**STONE, **snd(strikes='IRONNACK_HIT_GND', steps='IRONNACK_WALK')})),
    ram=dict(health=12, hurts=1.5, steady=True, values=dict(speed=74, lunge=170, turns=60, how='knock', shakes=5, rest=2.8, sees=560, **{**STONE, **snd(strikes='NA_SE_EV_WALL_BROKEN')})),      # it can't turn as it charges: step aside
    portcullis=dict(health=14, hurts=2, steady=True, values=dict(speed=28, guards=True, how='knock', shakes=4, rest=2.6, turns=80, **{**STONE, **snd(strikes='IRONNACK_HIT_GND', steps='IRONNACK_WALK')})),
    quarry=dict(health=6, hurts=1, values=dict(speed=52, rest=1.6, **STONE)),
    lamellar=dict(health=8, hurts=1, steady=True, values=dict(speed=44, how='knock', shakes=2, rest=1.8, **STONE)),
    gateplate=dict(health=10, hurts=1.5, steady=True, values=dict(speed=34, guards=True, rest=2.2, turns=90, **{**STONE, **snd(strikes='IRONNACK_SWING_AXE', steps='IRONNACK_WALK')})),
    parade=dict(health=9, hurts=1, steady=True, values=dict(speed=40, how='knock', rest=1.8, **{**STONE, **snd(steps='IRONNACK_WALK')})),
    overburden=dict(health=38, hurts=2, values=dict(speed=32, wave='fire', runs='NA_SE_EV_STONE_ROLLING', rest=2.4, **{**GREAT, **snd(voice='DODO_K_OTAKEBI', strikes='NA_SE_EV_WALL_BROKEN', hurt='DODO_K_DAMAGE', dies='DODO_K_DEAD')})))
TALK.update(
    dunt=('Hold this. No, not with your hands.\n\nSoft people. How do you ever get anything done?', 'Lost the arm at the Long Gate. It was only an arm, then.\n\nNow it is the best anvil in the hold.', 'When I am cross, I hit it twice.'),
    clinker=('Mind the door, it swings.\n\nHave you eaten? I have. I am always eating.', 'My mother lit me, and hers lit her. It is all the one fire.\n\nIt has never been out. Do not breathe on it.', 'If you find any coal, I will not ask whose it was.'),
    haul=('Up is heavy. Down is quick.\n\nI like up.', 'They tell me it is a road. It was a hill when I began.', 'Is there somebody sitting on top?\n\nThere mostly is.'),
    cairn=('...', '... Good morning.\n\nIt was morning, when you spoke.', 'There was a bird in the tree. I was going to tell it something.\n\nThat was its grandmother.'),
    lode=('Do not tell me your name. It is written under the hill, in a vein of tin.\n\nIt is spelled wrong.', 'I hear water where there is none. I hear hammers where nobody has dug yet.\n\nI hear you, in a while, shouting.', 'You have a long way to go down.\n\nThat was not about the stairs.'),
    pebble=('Are you a grown-up? You are very small.\n\nI am nine. I ate a horseshoe.', 'On Thursday I get my hammer. This one is only for now.\n\nIt is for hitting Wednesday.', 'Do you want to see me fall off something?'),
    hobnail=('This is the line. You are on the wrong side of it.\n\nNow you are on the right side. See how easy?', 'It was a good town. It was a very good door.', 'I do not get tired. I get moss.'),
    scarp=('Stand back a bit. Your hat is smoking.', 'They let me out for battles, and on my birthday.\n\nIt is not my birthday.'),
    halfmend=('The arm is new. The leg is new. The temper is the old one.', 'When we break, the smith fills the crack with brass.\n\nSo count the brass before you pick a fight.', 'One more good war and I will be a gate.'),
    ram=('WHAT?', 'YOU WILL HAVE TO SPEAK UP.\n\nDOORS.'),
    portcullis=('Shut.', 'I open for the king, for coal, and for funerals.\n\nWhich are you?', 'Still shut.'),
    quarry=('I have a pot lid, a pick and a strap. That is one of everything.', 'You start with the small stones. Then one day you hit one, and it says ow.\n\nThen you apologise.'),
    lamellar=('Two hundred little plates, and I laced them all myself.\n\nOne of them is upside down. I am not saying which.', 'If I fall over, do not stand below.'),
    gateplate=('It goes on hot. You get used to it.\n\nNo. You do not. But it goes on hot.', 'There is an itch, on my left shoulder. I have had it since the spring my father died.'),
    parade=('We buried nine today and won twice.\n\nHave a cake. They are made of slate.', 'Red is for the living. The black cape is in case.'),
    overburden=('You came up my stairs with a sword.\n\nSo did they. Look closely. I wear them.', 'Everything that is on top gets dug away in the end.\n\nNot today.'))
VOICE.update({i: 'GOLON_CRY' for i in ('dunt', 'haul', 'lode', 'halfmend', 'quarry', 'lamellar', 'parade')}, cairn='GOLON_WAKE_UP', clinker='GOLON_GOOD_BIG', pebble='GOLON_GOOD_BIG', hobnail='GOLON_EYE_BIG', scarp='DODO_K_BREATH', ram='GOLON_WAKE_UP', portcullis='GOLON_EYE_BIG', gateplate='GOLON_EYE_BIG', overburden='DODO_K_CRY')
# the Tor who stayed in Spall (designs/spall_folk.py)
TALK.update(
    vug=('Stand to one side. No. The other side.\n\nThat side falls down.', 'It broke me open, the hill. I looked in, and I thought: well. Look at that.\n\nYou do not know what you have in you until something falls on it.', 'You hit it where it is dark. The light is behind.'),
    druse=('Sh. It has an edge. Everything has an edge.\n\nThere.', 'I do not dig. Digging is for people with no patience.\n\nI ask it, and then I ask it again a bit to the left.', 'It gets on you, the damp. Then it grows.\n\nI used to brush it off. Now I think it suits me.'),
    tumble=('Hm hm hm.\n\nOh! You are a soft one. Mind your toes, I have only the two speeds.', 'I was a hundred years in the brook. Round and round. You stop minding what shape you are.\n\nThat is why I got the basket.', 'Hm hm hm.'),
    burin=('Do not lean on him. That ear took me forty years.\n\nThat is not the ear. That is where the ear is going to be.', 'He has been dead nine hundred years, the king. So he can not complain.\n\nBut I look at that cheek, and I think he would have.', 'Stone does not make mistakes. You make them, and it keeps them for you.'))
VOICE.update(vug='GOLON_CRY', druse='GOLON_GOOD_BIG', tumble='GOLON_CRY', burin='GOLON_WAKE_UP')
# the Tor of the Hold (designs/hold_folk.py), who don't care for visitors
E.update(goad=dict(health=11, hurts=1.5, steady=True, values=dict(speed=36, reach=120, how='knock', shakes=3, rest=2.2, turns=90, **{**STONE, **snd(strikes='IRONNACK_SWING_AXE')})))
TALK.update(
    tamp=('You are standing where I hit.\n\nI hit in a moment.', 'Flat is not how a floor starts. Flat is what is done to it.', 'There is somebody under this one. He said it could not be done.'),
    rove=('WHAT.\n\nNO. I AM NOT SHOUTING.', 'EIGHT THOUSAND IN THIS WALL. IF ONE GOES THEY ALL GO.\n\nDO NOT LEAN.'),
    sledge=('He holds. I hit.\n\nThere was another one who held.', 'Put your hand there. Go on.\n\nNo? Then you are cleverer than you look.'),
    slice=('It is hungry. It is always hungry.\n\nHow much do you weigh?', 'In goes the black. That is all there is to know, and you did not know it.', 'You are in the way of the shovel.'),
    windlass=('Up.\n\nThen down.', 'If I let go to shake your hand, somebody down there has a very short day.', 'Do you know what is on the other end?\n\nNo. Nor I.'),
    puff=('Mind the front of him. He bites.\n\nHe is a bellows. He can not help it.', 'In. Out. That is marriage.', 'You breathe very fast. Is something the matter with you?'),
    grit=('Hot hot hot hot hot.', 'No stopping! He counts when we stop!', 'You are the same as us!\n\nWhere is your pail?'),
    snuff=('Feet.', 'They come in with their wars on their boots.\n\nFeet!', 'Everything goes in the pit in the end. I only hurry it along.'),
    chip=('Mmf. Mmf mmf mmf.\n\nMmf.', 'Mmf!\n\n(She means the plank you are on. It is not nailed yet.)'),
    tong=('Do not touch the end.\n\nNot that end either.', 'He says hold it still. Then he hits it as hard as he can.\n\nThen he says I said still.'),
    goad=('WHO IS NOT WORKING?\n\nYou. You are not working.', 'Every one of these was idle once. Look at them now.', 'I count to three. I have only ever got as far as one.'),
    lintel=('Way.', 'It is not heavy. Heavy is the next one.'),
    gantry=('Just a moment, he said. Hold this, he said.', 'Do not stand under it.\n\nThe last one did, and I have never found out which day that was.'),
    bedrock=('...', 'SMALL.'))
VOICE.update({i: 'GOLON_CRY' for i in ('tamp', 'rove', 'sledge', 'slice', 'windlass', 'lintel', 'gantry')}, puff='GOLON_GOOD_BIG', grit='GOLON_GOOD_BIG', snuff='GOLON_WAKE_UP', chip='GOLON_EYE_BIG', tong='GOLON_EYE_BIG', goad='DODO_K_OTAKEBI', bedrock='DODO_K_BREATH')
# the Shoal, people of the river (designs/shoals.py). Those who fight can be friends as well
RIVER = snd(voice='NA_SE_EV_WATER_BUBBLE', strikes='NA_SE_IT_SWORD_SWING_HARD', hurt='DAIOCTA_DAMAGE', dies='NA_SE_EV_DIVE_INTO_WATER_L', steps='NA_SE_PL_WALK_WATER0')
E.update(
    sterling=dict(health=8, hurts=1, values=dict(speed=64, haste=1.5, lunge=30, rest=1.5, sees=520, **RIVER)),      # the fastest swimmer in the river, as he'll tell you
    gar=dict(health=6, hurts=1, values=dict(speed=62, wakes=120, lunge=30, rest=1.5, **RIVER)),      # perfectly still, until he isn't
    mantle=dict(health=7, hurts=1, values=dict(speed=64, lunge=36, reach=62, rest=1.4, sees=520, **{**RIVER, **snd(strikes='NA_SE_EV_GANON_MANTLE')})),
    thermidor=dict(health=12, hurts=1.5, steady=True, values=dict(speed=36, guards=True, how='knock', shakes=3, rest=2.3, turns=90, **{**RIVER, **snd(voice='IRONNACK_WAKEUP', strikes='SHELL_MOUTH', steps='IRONNACK_WALK')})),      # his shell is in the way until the claw has come down
    mallet=dict(health=11, hurts=1.5, steady=True, values=dict(speed=48, how='knock', shakes=4, rest=2.2, turns=110, **{**RIVER, **snd(voice='DAIOCTA_VOICE', strikes='IRONNACK_HIT_GND')})),
    filament=dict(health=6, hurts=1, values=dict(speed=60, how='shock', rest=1.7, **{**RIVER, **snd(voice='BIRI_FLY', strikes='BIRI_SPARK', hurt='BARI_DAMAGE', dies='BARI_DEAD', steps='BIRI_BUBLE')})),
    lamplighter=dict(health=9, hurts=1.5, steady=True, values=dict(speed=38, haste=1.8, rest=1.9, sees=480, **{**RIVER, **snd(voice='MOFER_BUBLE_DEMO', strikes='LIKE_EAT', hurt='LIKE_DAMAGE', dies='LIKE_DEAD', pleased='LIKE_DRINK')})),
    undertow=dict(health=36, hurts=2, values=dict(speed=34, wave='splash', runs='NA_SE_EV_BOMB_DROP_WATER', rest=2.3, **{**GREAT, **snd(voice='MOFER_LASTVOICE', strikes='DAIOCTA_SPLASH', hurt='DAIOCTA_DAMAGE', dies='DAIOCTA_DEAD')})))
TALK.update(
    meridian=('You may look. Everybody does.\n\nMind the hem. The hem is me.', 'It took sixty years to grow. It took one careless page boy to tread on.\n\nHe is a frog now. That is unrelated.'),
    sterling=('Did you see me swim just now?\n\nNo. That is how fast it was.', 'I have a cup for it. Hold it, if you like. Not by the handle.'),
    nacre=('Did I sing just now? You are crying, so I suppose I did.', 'It is a song about a door. Or a boy.\n\nNobody can ever tell me.'),
    sounding=('Eleven fathoms and a hand. It was eleven fathoms yesterday.\n\nIt is always a hand.', 'I told her mother. I told her mother\'s mother.\n\nThey both said: thank you, Sounding.'),
    minnow=('Kneel. No, properly.\n\nThis is my crab. He is the army.', 'When I am queen there will be no bedtime, and he will be a duke.'),
    oarlock=('Across is five. Back is ten.\n\nEverybody wants to come back.', 'If the pole is too short, I get out and push. Do not look over the side. I pull faces.'),
    dredge=('Lost something? I have very likely got it.\n\nI have very likely sold it.', 'A whole piano. It was still in tune.\n\nI keep the teeth. Do not ask which teeth.'),
    bloat=('Everything has a price on it, dear, and that is the price.', 'You were going to say a lower number.\n\nI can feel it. Look at me. I am getting bigger already.'),
    quaver=('Good... morning. I am on my way... to a wedding.', 'They will wait.\n\nThey have... children by now, I hear.'),
    balm=('Where does it hurt? Hm. I would just take that off and grow another.\n\nYou cannot? How do you manage?', 'This finger is from Tuesday. This one is still thinking about it.'),
    gar=('...', '... You saw me move. Tell no one.', 'Is it still Thursday?'),
    mantle=('It is not a cloak. Kindly do not hang your hat on it.', 'If I open it, look up.\n\nThat is all the warning I give. It is more than the last one had.'),
    thermidor=('Halt! Admire! Proceed!', 'Once a year I take it off. I go behind a rock.\n\nThere is a bell. When the bell rings, you look the other way.'),
    mallet=('Heavy? No. It is only an anchor.\n\nThe ship was heavy.', 'I see you with this eye, and the door with that one.\n\nSo do not try the door.'),
    filament=('I would shake your hand, but then I would have to carry you to Sister Balm.', 'When I am pleased, the whole hall gets lighter.\n\nThis is me being pleased.'),
    lamplighter=('Do not be afraid. You are not drowning.\n\nI would know.', 'I only hold the light. Where they go is up to them.\n\nThey all go towards the light.'),
    undertow=('I went down to see how deep it was.\n\nIt saw me, too.', 'Tell my sister it is hers again when it is dry.'))
VOICE.update({i: 'NA_SE_EV_WATER_BUBBLE' for i in ('sterling', 'oarlock', 'gar', 'mantle', 'mallet')}, meridian='TWINROBA_YOUNG_LAUGH', nacre='PO_LAUGH', sounding='LIKE_UNARI', minnow='BIRI_BUBLE', dredge='OCTAROCK_BUBLE', bloat='NA_SE_VO_KZ_MOVE', quaver='NA_SE_EV_WATERDROP', balm='BIRI_BUBLE', thermidor='IRONNACK_WAKEUP', filament='BIRI_FLY', lamplighter='MOFER_BUBLE_DEMO', undertow='MOFER_LASTVOICE')
OUCH = dict(tor='DODO_K_DAMAGE', shoal='DAIOCTA_DAMAGE')      # what a friend among them says when he's struck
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
LARGE = dict(bedrock=4., gantry=1.9)      # a bone can't be further than 320 from the middle in the file: these are enlarged in the game
def thing(id_, b, friend=False):
    """the thing for a place.json. friend: somebody who fights, but only talks here"""
    k = LARGE.get(id_, 1.); m = {a: v * (k if a != 'raise' else 1) for a, v in measure(b).items()}; r = lambda v: round(float(v), 1); big = is_boss(id_); body = float(np.clip(np.sqrt(m['wide'] * m['deep']) * (.34 if big else .4), 20 if 'strike' in b.anims else 14, 110)); s = dict(model='own/' + id_, scale=round(.01 * k, 4), radius=r(body), height=r(np.clip(m['height'], 24, 260)), shadow=r(np.clip(body * 1.1, 12, 90)))
    if 'strike' in b.anims and not friend:
        e = E.get(id_) or dict(health=5, hurts=.5, values={}); reach = max(m['reach'], body + 22); v = dict(pace=round(m['pace']), reach=round(reach), wide=round(float(np.clip(m['wide'] * .8, 44, 220))), **{'raise': round(m['raise'], 2)}); v.update(e['values']); k = 'boss' if big else 'hunt'
        if not m['pace']: v.update(stays=True, pace=None)
        if big: v.update(high=round(m['height']), health=e['health'], hurts=e['hurts']); s.update(steady=True)
        elif m['height'] > 130: v.update(size=1.6)
        s.update(script=k, health=e['health'], hurts=e['hurts'], **({'steady': True} if e.get('steady') else {})); s.update({'noticed_from': 700} if big or v.get('shy') else {}); fab = 'scripted/enemy'
    else: v = dict(says=list(TALK.get(id_) or (all_()[id_][1],)), watches=160, pace=round(m['pace'])); v.update({'voice': VOICE[id_] if VOICE[id_].startswith('NA_') else S + VOICE[id_]} if id_ in VOICE else {}); v.update({'hurt': S + OUCH[all_()[id_][0]]} if all_()[id_][0] in OUCH else {}); s['script'] = 'tell'; fab = 'scripted/figure'
    s['values'] = {a: x for a, x in v.items() if x is not None}
    return dict(id=id_, prefab=fab, at=[0, 0, 0], facing=0, settings=s)
