"""Who lives in Ringstead, what they have to say, and the bridge."""
import json, math, os, shutil, subprocess, sys
import paints
from paints import SHOP
# who, where (x, z, and how high if not on the ground), facing, what they say
TOWN = [
 ('godwin', (262, 1905), 250, ["Rye. Some years.\n\nNot this one.", "It used to come up to my chin. Then my belt.\n\nI've stopped measuring."]),
 ('osric', (-86, 1052), 150, ["The bridge goes up at dark.\n\nIt's nearly always dark.", "Captain's orders. He's been dead since the spring, so nobody has changed them."], 'drawbridge.on'),
 ('nan', (196, 214), 300, ["Four times a day I come here.\n\nThere used to be nine of us drinking.", "It tastes of pennies now. You get to like it.", "There's music in it, some nights. Down the well.\n\nIt never gets to the end. I stand here waiting for it, with the bucket."]),
 ('cuthbert', (-346, 372), 95, ["No iron since the road went bad.\n\nI keep the fire in, so there's something to look at.", "I made the bars on the King's door. Good work, that.\n\nHe wanted them on the outside."]),
 ('edith', (-782, 498), 332, ["Two in the winter.\n\nOne last week.", "They said it would be better in the spring.\n\nThey always say the spring."]),
 ('ulf', (-905, 318), 60, ["That one isn't for anybody.\n\nYet.", "I keep a few ahead. It saves digging in the frost.", "I dug that one on Monday. By morning there was no bottom to it.\n\nI've put the ladder down. I haven't gone after it."]),
 ('linnet', (1088, 78), 60, ["That's Duchess. She's the last one.\n\nNobody has told her."]),
 ('hob', (1236, 92), 280, ["I can get out between the timbers there. I'm thin enough.\n\nMost of us are.", "The crows go quiet before something bad.\n\nThey've been quiet since Tuesday."]),
 ('wat', (168, -318), 190, ["The hall's open. Nobody has told me to shut it.", "I took the watch for the bread.\n\nThere isn't any bread."]),
 ('wren', (-1296, -252), 110, ["You didn't see me.\n\nNobody ever does. It's a sort of rule.", "You came up from below? Is it true that it's warm down there?", "Father hasn't come down since the harvest.\n\nAt night one can hear him walking.", "Grandmother had a tune for that. She played it at her window, and we all went off.\n\nI don't know how it ends. Nobody does. One was always asleep by then."])]
INSIDE = dict(
 keep=[('hild', (-4, -206, 9), 180, ["You must forgive the cold. We light one fire, and it doesn't reach this far.", "The King is resting.\n\nHe has been resting since the harvest.", "That door stays barred.\n\nIt was he who asked for it. From the other side."])],
 alehouse=[('maud', (112, -106, 0), 180, ["Turnip ale. It's that or the moat.", "Sit where you like. Nobody's coming.", "You've got colour in your face.\n\nWhere do they keep that?"])],
 longhouse=[('agnes', (40, 62, 0), 300, ["Shut the door. She's warm, and she's all we've got.\n\nThe cow, I mean.", "There were four of them. We ate two and the King had one."])],
 blackhouse=[('tam', (-58, 16, 0), 90, ["Is it still raining?\n\nThen it's still Tuesday.", "I had the pox, and it took my eyes.\n\nPeople tell me I haven't missed much."])],
 church=[('pell', (0, -168, 8), 180, ["Mind the puddle. That was the roof.", "I ring the bell at six. It used to be for prayers.\n\nNow it's so they know that I'm still here.", "That door goes down to the kings. It's barred.\n\nNo, I didn't. The bar is on the other side."])])
READ = [('notice', (-151, 40, 884), "BY ORDER OF THE KING\n\nThe rest has washed off."), ('milestone', (86, 24, 2540), "RINGSTEAD\n\nSomebody has scratched out how far."), ('new_grave', (-826, 14, 418), "There's no name on it, and no bottom to it.\n\nA draught comes up out of it. It smells of candles.")]
# and once somebody has played the old queen's tune to its end (`later`), or the King has heard it
DONE, SLEEPS = 'catacombs.hush.on', 'keep.king.on'
LATER = dict(
 ulf=(DONE, ["You went down there? With those legs?", "I'll fill it in, then.\n\nWhen it stops raining."]),
 nan=(DONE, ["It's stopped. The music.\n\nThe water tastes the same."]),
 pell=(DONE, ["You came up through there. I heard the bar go.\n\nWho put it up, then? They're all dead down there.", "It's quiet under my feet. I hadn't known that it wasn't."]),
 wren=(DONE, ["Do it again. Slower.", "That's the end of it?\n\nIt's shorter than I thought it would be.", "Father ought to hear it. He's behind the barred door, up in the hall.\n\nHe won't open it. But it isn't a thick door."]),
 hild=(SLEEPS, ["Listen.\n\nNo, that's what I mean. There's nothing.", "He's stopped walking. He's asleep, I think.\n\nThat was his mother's. Where did you get that?"]),
 godwin=(SLEEPS, ["It's letting up.\n\nI'm not going to say anything about it. You say something and it comes back."]),
 tam=(SLEEPS, ["It's gone quieter on the roof.\n\nWhat day is it?"]))
PROJECT = dict(words=dict(fairy_ocarina="You took the ocarina out of\nhis hands!\nIt's small and blue, and still warm.\nWho would have kept it warm?"), songs=dict(lullaby=dict(name="the King's Lullaby", title='kings_lullaby', notes=[['left', .6], ['right', .3], ['down', .9], ['left', .6], ['right', .3], ['down', .9], ['a', 1.4]])))
_K = {}
def known(world):
    if not _K:
        ids = sorted({w[0] for w in TOWN} | {w[0] for q in INSIDE.values() for w in q}); r = subprocess.run([sys.executable, os.path.join(SHOP, 'creatures', 'make.py'), 'into', world, *ids, '--json'], capture_output=True, text=True, encoding='utf8'); r.returncode and sys.exit(r.stderr + r.stdout); _K.update(json.loads(r.stdout)); d = os.path.join(world, 'scripts'); [shutil.copy(os.path.join(paints.H, 'scripts', f), d) for f in os.listdir(os.path.join(paints.H, 'scripts'))]
    return _K
def someone(world, who, at, facing, id_=None, when=None, **v):
    if who in LATER and id_ is None: v.update(once=LATER[who][0], later=LATER[who][1])
    t = json.loads(json.dumps(known(world)[who])); d = t['settings']; d['values'] = {**d.get('values', {}), 'watches': 150, **v}; t.update(id=id_ or who, at=[round(float(a), 1) for a in at], facing=facing % 360); when and t.update(when=when); return t
def things(s, world):
    import town; T = [someone(world, w, (x, town.at_y(x, z) + 1, z), f, None, *(when or ()), says=says) for w, (x, z), f, says, *when in TOWN]
    # daylight on their faces, whichever way they look: under this sky the game leaves whoever is turned away from the sun nearly black
    T += [dict(id='day_' + w, prefab='lights/lamp', at=[round(x + 70 * math.sin(math.radians(f)), 1), town.at_y(x, z) + 75, round(z - 70 * math.cos(math.radians(f)), 1)], settings=dict(color='#8c8e8c', reach=260, flickers=False)) for w, (x, z), f, *_ in TOWN]
    t = someone(world, 'osric', (-24, town.GATE_TOP, town.GATE[1] + 26), 180, 'osric_above', 'not drawbridge.on', road=town.FAR, gate=town.GATE[1], calls="Who's that on the road?\n\nA child. Out of the ground, by the look of it.\n\nWell. It's too small to be trouble. Let it down!", inside="You're inside already? Then what do I keep the bridge up for?\n\nLet it down!"); t['settings']['script'] = 'caller'; T.append(t)
    h, l = town.HINGE, town.LEAF; still = dict(scale=1., remembered=True)
    T.append(dict(id='drawbridge', prefab='scripted/ground', at=[0, 0, h], facing=180, settings=dict(script='leaf', model='own/ringstead_drawbridge', shape='own/ringstead_drawbridge', scale=1., values=dict(falls='osric_above.on', raised=88, ex=-190, ey=70, ez=h + l + 330, lx=0, ly=120, lz=h, tx=0, ty=0, tz=h + l))))
    T += [dict(id=f'chain_{"wl"[0] if x < 0 else "e"}{i}', prefab='scripted/figure', at=[x, 212, h], facing=0, settings=dict(script='chain', model='own/ringstead_chain', scale=1., radius=0, stands=False, shadow=0, values=dict(leaf='drawbridge', i=i, k=30, x=x, hy=0, hz=h, l=l - 16, sy=town.SLOT, sz=h - 3))) for x in (-52, 52) for i in range(11)]
    T += [dict(id='read_' + n, prefab='scripted/figure', at=[x, town.at_y(x, z) + y - 20, z], facing=180, settings=dict(script='read', radius=0, height=60, stands=False, shadow=0, values=dict(says=t))) for n, (x, y, z), t in READ]
    T += [dict(id='grave_way', prefab='exits/box', at=[town.PIT['at'][0], round(town.at_y(*town.PIT['at']) - 100, 1), town.PIT['at'][1]], facing=0, settings=dict(to='catacombs.grave', size=[70, 46, 70]))]
    T += [dict(id='hums_' + n, prefab='scripted/figure', at=[x, round(town.at_y(x, z), 1), z], facing=0, settings=dict(script='hums', radius=0, stands=False, shadow=0, values=dict(within=w))) for n, x, z, w in (('well', 130, 164, 250), ('grave', *town.PIT['at'], 280))]
    return T
def spots():
    import town; x, z = town.PIT['at']; t = town.PIT['turn']; a = math.radians(t); d = -66; x, z = x + d * math.cos(a), z - d * math.sin(a); return dict(grave=dict(at=[round(x, 1), round(town.at_y(x, z) + 3, 1), round(z, 1)], facing=round((90 + t) % 360, 1)))
def king(): return dict(id='king', prefab='scripted/figure', at=[-296, 10, -224], facing=90, settings=dict(script='king', radius=0, stands=False, shadow=0, remembered=True))
def titled(world):
    """the tune's name as the game shows such a thing: white letters on nothing"""
    from PIL import Image, ImageDraw, ImageFont
    f = ImageFont.truetype('georgiab.ttf', 52); d = ImageDraw.Draw(Image.new('L', (8, 8))); t = "King's Lullaby"; x0, y0, x1, y1 = d.textbbox((0, 0), t, font=f); m = Image.new('L', (512, 64)); ImageDraw.Draw(m).text(((512 - x1 - x0) / 2, (64 - y1 - y0) / 2), t, font=f, fill=255); m = m.resize((128, 16), Image.LANCZOS); o = Image.new('RGBA', (128, 16), (255, 255, 255, 0)); o.putalpha(m); os.makedirs(os.path.join(world, 'textures'), exist_ok=True); o.save(os.path.join(world, 'textures', 'kings_lullaby.png'))
def moved(T, d):
    """the same things where the town stands in a larger place: by d further on. The bridge, its chains and the guard know some spots by number"""
    T = json.loads(json.dumps(T)); on = dict(ex=0, lx=0, tx=0, x=0, ey=1, ly=1, ty=1, hy=1, sy=1, ez=2, lz=2, tz=2, hz=2, sz=2, road=2, gate=2)
    for t in T:
        t['at'] = [round(a + b, 2) for a, b in zip(t['at'], d)]; v = t.get('settings', {}).get('values', {})
        if t.get('settings', {}).get('script') in ('caller', 'leaf', 'chain'): v.update({k: round(v[k] + d[i], 2) for k, i in on.items() if k in v}); 'gate' in v and v.update(middle=d[0])
    return T
def paths(s): return {}
def insides(names, world):
    import within
    for n in names or [*within.ALL, 'catacombs']:
        s = paints.make(n); s.paint = lambda s=s: paints.shared(s)
        if n == 'catacombs': import under; known(world); under.write(s, world); continue
        s.write(world, 'links_house', music='none', time_passes=False, things=[someone(world, w, (x, y + 1, z), f, says=says) for w, (x, z, y), f, says in INSIDE.get(n, ())] + ([king()] if n == 'keep' else []))
