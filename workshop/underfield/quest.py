"""The clock in Sable House (MANOR.md): who says what about it, who stands where in the house before and after it strikes, and what moves there."""
import json, os, re
import numpy as np
from where import KEEP, WORLD, HOME
import manor
from manor import UP1, UP2, DOWN, GATE, CHAIR, WAYS
FACTS = ('knows_clock', 'harl_wants', 'apron_had', 'key_had', 'cobb_told', 'nobb_wants', 'pendulum_had', 'dunstan_wants', 'mushrooms_had', 'tibb', 'key_in', 'pendulum_in', 'hand_in', 'struck', 'woken', 'cage_open')
L = lambda says=None, when=None, then=None, **k: {a: b for a, b in dict(says=says, when=when, then_=then, **k).items() if b is not None}
A = lambda says, then: dict(says=says, then_=then)
# ---------------------------------------------------------------- what they say about it. What they said before (folk.py) comes when nothing here holds
LINES = dict(
    harl=[
        L('Is that...\n\nDid you steal it? No. It\'s IRONED.', 'has apron', 'swap', takes='apron'),
        L('Here\'s your pin. The strings will hold the bellows. They\'re good strings.\n\nIf you see Mott, tell her... No. Don\'t tell her anything.', id='swap', when='not key_had', gives='clock_key', sets=dict(key_had=1)),
        L('No apron, no pin. She has it on the line, and she\'ll have it there till somebody\'s polite to her.\n\nIt won\'t be me.', 'harl_wants and not key_had'),
        L('A key? I\'ve no key. I\'ve a brass pin that Grubb sold me for scrap. It holds my bellows together.\n\nWith a sort of a bow on it. And teeth.', 'knows_clock and not harl_wants', 'wants'),
        L('...\n\nIt\'s a key.\n\nWell, I can\'t spare it. I could tie the bellows up with the strings of my good apron, if I HAD my good apron.\n\nMott has it in the wash. She won\'t give it back. She says I\'ve no manners.', id='wants', sets=dict(harl_wants=1))],
    mott=[
        L('What.', 'harl_wants and not apron_had', 'ask'),
        L(id='ask', asks='What is it?', answers=[A('Harl wants his apron.', 'wants'), A('Thank you, Mott.', 'thanks'), A('Nothing.', 'nothing')]),
        L('Harl wants! They all want. Mott, my shirt. Mott, my apron. Mott, why is it warm?\n\nThere it hangs, and there it stays, till one of you says what nobody has said in forty years.', id='wants'),
        L('Then go and do it somewhere else.', id='nothing'),
        L('...\n\nWhat did you say?', id='thanks', then='gives'),
        L('Forty years.\n\nHere. It\'s dry, and it\'s ironed. Take it, quick, before I say something nice as well.', id='gives', gives='apron', sets=dict(apron_had=1)),
        L('I\'ve got something in my eye. It\'s the soap.\n\nGo on. Shoo.', 'apron_had and not spring.on', once=True),
        L('COLD! It\'s cold! Forty years of warm water, and this morning it\'s cold.\n\nMy sheets have never been so white. I don\'t know what to complain about.', 'spring.on', once=True), L('I\'ll think of something.', 'spring.on')],
    dreb=[L('Hear that? That\'s my hoist. Goes round as sweet as the day I built it.\n\nI said it was never the hoist.', 'spring.on', once=True), L('Somebody was drinking the river? What, all of it?\n\nNo manners.', 'spring.on')],
    sprake=[L('The falls have been altered. The walkway has been raised. I have not seen one form.\n\nIt is a great improvement. Do not do it again.', 'spring.on', once=True)],
    wenna=[L('The falls woke me at noon. Such a noise.\n\nI had forgotten they did that. Leave them on.', 'spring.on', once=True)],
    cobb=[L('The round brass thing? Out of the old house? It was just LYING there. Inside the clock.\n\nIt skims. It skims BRILLIANTLY. Eleven hops, right out over the deep.', 'knows_clock and not pendulum_had', 'then', once=True), L('Then the old man on the jetty started shouting, so I think it hit his boat.', id='then', sets=dict(cobb_told=1)),
        L('Little ones keep coming out from behind the falls. With shells on. One of them looked at me.\n\nI\'m not tying ANYTHING shut this time.', 'spring.on', once=True),
        L('That\'s mine. That\'s MY slingshot.\n\n...\n\nWas it very dark in there?', 'has slingshot', once=True), L('Keep it. I throw things now. It\'s quicker.', 'has slingshot')],
    nobb=[
        L('Is that hot? Give it here. Mind the crust.\n\n...\n\nMushroom. That Dunstan\'s a rogue, but he can bake.', 'has pie', 'swap', takes='pie'),
        L('Take your brass. The fish never liked it.\n\nIt used to swing by itself, some nights. When there was no wind.', id='swap', gives='clock_pendulum', sets=dict(pendulum_had=1)),
        L('No pie, no brass. A HOT one, mind. Dunstan bakes them, by the well.', 'nobb_wants and not pendulum_had'),
        L('Something came skipping over my pond, eleven hops, and went down by the boat. I had it up again before supper.\n\nBest weight I ever had on a line. Goes down straight as a grudge.', 'knows_clock and not nobb_wants', 'wants'),
        L('You want it? For nothing, I suppose.\n\nBring me a pie, then. A hot one. I\'ve had nothing hot since the stove went in the water.', id='wants', sets=dict(nobb_wants=1)),
        L('Look at that. LOOK at it. Clear to the bottom, like the day I told you of.\n\nOne door in the north side, one right down by the light. Said so, didn\'t I?', 'spring.on', once=True), L('I can see every fish I ever missed.\n\nThey can see me and all.', 'spring.on')],
    dunstan=[
        L('Look at the SIZE of those. And he says he has only got cheese down there.\n\nStand back.', 'has mushrooms and nobb_wants and not pendulum_had', 'bakes', takes='mushrooms'),
        L('There. Don\'t run with it. Don\'t sit on it.\n\nAnd don\'t tell Nobb what was in it on Tuesday.', id='bakes', gives='pie'),
        L('It\'s hot. What are you still doing here with it? Nobb\'s on the jetty, out west, where he always is.', 'has pie'),
        L('Still no mushrooms, still no pie. Gribbold\'s hole. Past the pumpkins, and down.', 'dunstan_wants and not mushrooms_had'),
        L('A pie? A HOT pie? For NOBB?\n\nHe threw the last one at me.', 'nobb_wants and not dunstan_wants', 'wants'),
        L('I\'ve no mushrooms. Gribbold\'s hole is full of them, down behind his pumpkins. He can\'t see them, so he won\'t miss them.', id='wants', sets=dict(dunstan_wants=1)),
        L('Mushrooms! Who are those for? I don\'t light the oven for nobody.', 'has mushrooms')],
    gribbold=[L('Mushrooms? Is that what those are? I thought they were neighbours.\n\nTake them. They never say anything.', 'dunstan_wants and not mushrooms_had', once=True)],
    # the house, as it has been for forty years
    quill=[
        L('The clock! Yes. It is all written down. One moment.\n\n"The key was sold to a dealer in lamps, who ate it."\n\n"The pendulum was thrown over the sea by a child eleven feet high."', 'knows_clock', 'hand', once=True),
        L('"The hand was carried off by the general of an army. He wore a helmet with a handle."\n\nThere. History.', id='hand'),
        L('All of it is true. Some of it is in another order.', 'knows_clock')],
    ambrose=[
        L('Broken?\n\nNobody told me it was BROKEN.', 'knows_clock', 'broken', once=True),
        L('Then what have I been listening to?\n\nWell, go and mend it, child. I can\'t open this till it strikes. I gave my WORD.', id='broken'),
        L('Twelve strokes. Not eleven. I shall count.', 'knows_clock')])
SAYS = dict(
    quill=('Do not touch the third shelf. It is holding up the fourth.\n\nI am writing down everything that ever happened. I have got as far as breakfast.', 'You are not in it yet. How do you spell "short"?'),
    nod=('Oh! You made me jump. You have not seen a bed, have you?\n\nI only got up for a glass of water. The clock was just about to strike.', 'It has a blue blanket. I have been up and down this passage, and it is longer than it was.\n\nI do not like to try the doors. It is so late.', 'Do not mind Marrow. It is only soup.\n\nI think it is only soup.'),
    marrow=('Have some soup.', 'All six of them had the soup.\n\nThey hang on the stairs now. Such good likenesses.', 'I send some down to the old man, by the cellar steps. The bowl always comes back empty.\n\nHe never says a word about it. You are not eating.'),
    ambrose=('Shh.\n\n...\n\nNo. I thought I heard it.', 'You want what\'s behind those bars. They all did, the first year.\n\nI locked it up because it hummed. I said I would let it out when the clock struck twelve, and I am a man of my word.', 'That was forty years ago.\n\nI am still listening.'),
    dunstan=('Pie\'s not ready. It is never ready when you lot come in.', 'Mushroom pie, in a mushroom. Go on, say something clever. I have heard all of it.'))
AWAKE = dict(
    quill=('Twelve strokes! I counted thirteen. I shall write thirteen.\n\nYou are in it now. "A tall stranger with a beard mended the clock."', 'I have got as far as this morning. It is going very fast.'),
    nod=('Mmf.\n\nIt was behind the door. All this time. It was behind the DOOR.', 'Blow the candle out, there\'s a good boy.'),
    marrow=('Twelve! Then supper is forty years late.\n\nHave some soup.', 'It was only ever soup, you know. They were not young men.', 'He came up and said thank you. The old man. I did not know where to look.'),
    madam=('Midnight. At last. One does not receive before midnight.\n\nWell? You are received.', 'I have had my good pearls on the whole time. Nobody came to see them.', 'My brother is below. He gave his word on something. He does that.\n\nLook at the stair. Dust! Whatever have they been doing?'))
KEEPER = dict(first='It struck.\n\nI counted. Twelve.\n\nI gave my word, and I am a man of it. Come.', after='There. It has stopped humming. I think it was listening as well.\n\nHarl made it, and I never paid him. Take it up out of this hole.', waits='Go on. It\'s only a sword.\n\nThat is what I told myself, too.', done='It never liked the dark.\n\nNor did I. I think I shall go up and see whether there is any soup.')
TIBB = [
    dict(when='tibb = 0', at='green', wants='knows_clock', before=['Halt! Who goes there?\n\nOh. It\'s only you. This is my army. This is my sword. I won it off a giant.', 'He was asleep. It still counts.'],
         asks='What are YOU looking at?', answers=['That clock hand', 'Nothing'], no='Good. Then march on.', goes='It is NOT a clock hand. It\'s a sword. It\'s got a handle, and a pointy bit.\n\nYou want it? Then find me. Three times! Nobody has ever found me three times.\n\nShut your eyes! No peeking! And I am NOT going behind the big stump!', found=1),
    dict(when='tibb = 1', at='stump', says='That doesn\'t count. You looked.', goes='All right, it counts. ONE.\n\nNow I\'m going over the water. You\'ll never think of it.\n\nEyes shut!', found=2),
    dict(when='tibb = 2', at='rock', says='You AGAIN? It\'s the pot, isn\'t it. It shines.\n\nTWO.', goes='The last one\'s the best one. It\'s up a tree, and nobody is ever in. Not even the one who lives there!\n\nEyes!', found=3)]
HOME_ = dict(says='Halt! This is my castle now. It has got a blanket.\n\n...Oh. It\'s YOUR castle.\n\nThat\'s three, then. Nobody ever found me three times. I don\'t think anybody ever tried.', gives='clock_hand', found=4)
SPOON = ['It was a rubbish sword anyway. It wouldn\'t even cut cheese.\n\nYou want a REAL one. The old man at Sable House has got one in a cage. I looked through the bars.', 'This is a spoon. It\'s better. It\'s got a round bit.']
def grubb(): return [dict(when='knows_clock and not key_had and not harl_wants', says='A key? Out of a clock?\n\nThat old brass thing. I sold it to\nHarl for scrap. He ties things\ntogether with what other folk\nopen things with.')]
TOP = dict(     # what the Kokiri say first, while it holds
    saria=[('tibb = 1', 'Tibb? He ran right past me, going\nsouth. He had a cooking pot on\nhis head.\n\nHe likes the far side of the big\nstump. You can see the pot from\nthe path, but don\'t tell him.'), ('knows_clock and tibb = 0', 'A clock\'s hand? No. But Tibb has\na new sword, and he won\'t say\nwhere it came from.\n\nHe\'s on the green by the elder\'s\nhouse, being an army.'), ('hollow.spring.on', 'Did you hear the falls? The whole\nvillage ran out to look!\n\nYou were in there, weren\'t you?\nYou\'ve got snail on your hat.')],
    fado=[('tibb = 2', 'I dreamt of a boy with a pot on\nhis head. He sat behind the\nboulder house, over the water,\nand he was holding his nose.'), ('tibb = 3', 'I dreamt your house. Somebody was\njumping on the bed.\n\nIt wasn\'t you.'), ('hollow.spring.on', 'I dreamt that something lay in the\nriver with its mouth open. It was\never so thirsty.\n\nThen it wasn\'t.')],
    mido=[('hollow.spring.on', 'See the falls? That was ME. I told\nthem to do that.\n\nYou can look at them for nothing.\nToday.')],
    kokiri_d=[('hollow.spring.on', 'The wheel went round, and the\nwalkway went up all by itself!\nYou can go right along behind the\nfalls now.\n\nIt doesn\'t hum any more. I sort of\nmiss it.')],
    kokiri_c=[('tibb = 3', 'Somebody went up your stairs. He\nhad a pot on his head, and he\nsaid I hadn\'t seen him.\n\nI haven\'t seen him.')])
def flows(t): return re.sub(r'(?<!\n)\n(?!\n)', ' ', t)         # lines broken by hand: the message box breaks them itself, where it's full
# ---------------------------------------------------------------- putting it all there
def chat(c, T, who, at, facing, lines=None, says=(), name=None, when=None, **v):
    s = {k: v.pop(k) for k in ('radius', 'height', 'shadow', 'path', 'stands') if k in v}; return c(T, who, (-at[0], at[1], at[2]), facing=facing, name=name, when=when, script='chat', values=dict(lines=lines or [], says=list(says), **v), **s)
def fig(id_, script, at, facing=0, when=None, prefab='scripted/figure', **s): v = s.pop('values', {}); return dict(id=id_, prefab=prefab, at=np.round(np.array(at, float), 2).tolist(), facing=float(facing) % 360, **({'when': when} if when else {}), settings={**dict(script=script, scale=1, **({} if prefab.endswith('ground') else dict(radius=0, stands=False, shadow=0)), values=v), **s})
def tibb(c, T, place, spots):
    """spots: name -> (where, facing)"""
    for i, q in enumerate(TIBB): at, f = spots[q['at']]; q = {k: v for k, v in q.items() if k not in ('at', 'when')}; c(T, 'tibb', (-at[0], at[1], at[2]), facing=f, name=f'tibb{i}', when=TIBB[i]['when'], script='tibb', values=q)
def guests():
    """who has come to stay in the rooms that insides.py made: the baker's, and Link's own"""
    from creatures import creatures
    c = creatures('tibb', 'tibb_spoon', 'dunstan')
    def into(n, f):
        p = os.path.join(WORLD, 'places', n + '_inside', 'place.json'); d = json.load(open(p)); N = []; f(N); new = {t['id'] for t in N}; d['things'] = [t for t in d['things'] if t['id'] not in new] + N; json.dump(d, open(p, 'w'), indent=1)
    into('baker', lambda T: chat(c, T, 'dunstan', (52, 1, -8), 330, LINES['dunstan'], SAYS['dunstan']))
    bed = (96, 23.5, -30); f = 235
    def home(T): c(T, 'tibb', (-bed[0], bed[1], bed[2]), facing=f, name='tibb3', when='tibb = 3', script='tibb', radius=34, stands=False, values=dict(HOME_)); chat(c, T, 'tibb_spoon', bed, f, says=SPOON, when='tibb >= 4', radius=34, stands=False)
    into('home', home)
def lived_in(awake):
    """everything in the manor that isn't its walls: (things, spawns, paths). What moves (manor.moving) is given its scripts here"""
    from creatures import creatures
    n = 'manor_awake' if awake else 'manor_inside'; own = lambda i: f'own/{n}_moves_{i}'; c = creatures('quill', 'nod', 'marrow', 'ambrose', *(('ambrose_up', 'madam') if awake else ())); T, P = [], {}; part = lambda i, is_, where_, when=None, **v: T.append(fig('clock_' + i, 'clock_part', where_, 0, when, model=own(i), values=dict({'is': is_, **({'runs': True} if awake else {})}, **v))); x, z = manor.CLOCK; f = z + 28.8
    # the clock
    ok = (lambda q: None) if awake else (lambda q: q); part('key', 'key', (x, 60, z + 24.4), ok('key_in'), **({} if awake else dict(n=1))); part('pendulum', 'pendulum', (x, 286, z + 4), ok('pendulum_in'), **({} if awake else dict(n=2))); part('hour', 'hour', (x, 342, f + 1.4), ok('hand_in'), at=-.5, **({} if awake else dict(n=3))); part('minute', 'minute', (x, 342, f + 3.), at=-6.)
    if awake: T.append(dict(id='clock', prefab='spots/to_read', at=[0, 40, -76], facing=180, settings=dict(says='It goes. It is a little fast, after so long a rest.')))
    else: T.append(fig('clock', 'clock', (0, 0, -82), 180, radius=46, height=100, remembered=False))
    # the cage, and the lady's door
    ground = lambda i, at, turn, solid, **v: T.append(fig(i, 'swings' if v.get('opens') else 'still', at, turn, prefab='scripted/ground', model=own(i), shape='own/' + solid, values=v)); w = WAYS['lady']; hinge = (w[0] - w[4] / 2 + 1, UP1, w[1] - 4)
    ground('gate', GATE[:3], 180, 'gate_solid', **(dict(opens='cage_open', far=-104, sound='NA_SE_EV_METALDOOR_OPEN') if awake else {})); ground('lady', hinge, 90, 'lady_solid', **(dict(opens='woken or strikes.count >= 2', far=100, sound='NA_SE_EV_WOODDOOR_OPEN') if awake else {}))
    T.append(dict(id='sword_chest', prefab='chests/big', at=[178, DOWN + 18, 40], facing=270, settings=dict(holds='kokiri_sword')))
    seat = (CHAIR[0], DOWN, CHAIR[1]); looks = 180 - CHAIR[2]
    who = lambda i, at, facing, **k: chat(c, T, i, at, facing, None if awake else LINES.get(i), (AWAKE if awake else SAYS)[i], **k)
    who('quill', (392, UP1 + 1, 74), 0); who('marrow', (300, 1, -396), 200)
    if awake:
        on = 'woken'; still = 'not woken'; go = lambda id_, who_, at, facing, path=None, **v: c(T, who_, (-at[0], at[1], at[2]), facing=facing, name=id_, when=still, script='wakes', remembered=False, stands=v.pop('stands', True), **(dict(path=id_) if path else {}), values=v) and P.update({id_: path} if path else {})
        bed = (-272, UP1 + 19, 2); who('nod', bed, 180, when=on, lies=-86, stays=True, radius=34, stands=False, shadow=0); go('nod_goes', 'nod', (-300, UP1 + 1, 96), 0, [[-306, UP1 + 1, 58], [-276, UP1 + 1, 66]], shows=1, gone=5, speed=46, waits=.3, faces=180, lies=-86, x=bed[0], y=bed[1], z=bed[2])
        stand = (-430, UP1 + 1, 176); who('madam', stand, 110, when=on, watches=110); go('madam_goes', 'madam', (-476, UP1 + 1, 84), 180, [[-476, UP1 + 1, 150], list(stand)], shows=2, gone=5, speed=40, waits=1.1, faces=110)
        go('ambrose_sits', 'ambrose', seat, looks, gone=4, stands=False); a = (CHAIR[0] + 36, DOWN + 1, CHAIR[1] + 32); go('ambrose_goes', 'ambrose_up', a, looks, [[-4, DOWN + 1, 0]], shows=4, gone=5, speed=30, waits=.8, faces=90)
        q = GATE; P['keeper'] = [[40, DOWN + 1, 40], [62, DOWN + 1, 62]]; c(T, 'ambrose_up', (-4, DOWN + 1, 0), facing=90, name='ambrose', when=on, script='keeper', path='keeper', values=dict(KEEPER, gate=90, x=20, y=DOWN + 1, z=-20)); T.append(fig('strikes', 'strikes', (0, 0, 60), remembered=False))
    else:
        P['nod'] = [[-250, UP1 + 1, 178], [-520, UP1 + 1, 178]]; who('nod', (-300, UP1 + 1, 178), 270, path='nod', walks=20, watches=70); who('ambrose', seat, looks, stays=True, radius=30, stands=False)
        T.append(fig('knocks', 'knock', (w[0], UP1, w[1] + 6), 180, radius=34, height=100, values=dict(says='Who is it? No. Do not tell me.', asks='What time is it?', answers=['Nearly midnight', 'I don\'t know', 'Time to come out'], replies=['Nearly! It has been nearly for a very long while.\n\nI do not receive before midnight. Go away, and be punctual.', 'Then how do you know you are not early?\n\nI do not receive before midnight.', 'I dare say. And in what? In daylight?\n\nI do not receive before midnight.'])))
        T.append(dict(id='drip', prefab='sounds/here', at=[-386, 60, -120], facing=0, settings=dict(what='dripping')))
    T.append(dict(id='ledge_chest', prefab='chests/small', at=[-512, UP1, -132], facing=90, settings=dict(holds='purple_rupee'), **({'when': 'not manor_inside.ledge_chest.opened'} if awake else {})))
    read = lambda i, at, facing, says, **k: T.append(dict(id=i, prefab='spots/to_read', at=list(at), facing=facing, settings=dict(says=says, **k)))
    read('dollhouse', (500, UP2 + 40, 22), 270 if awake else 270, 'This house, made small. All its rooms, and all their chairs.\n\n' + ('In the cellar the little cage stands open. You did not touch it.' if awake else 'In the cellar there is a very small cage. Something in it hums, very quietly.'))
    read('telescope', (330, UP2 + 54, -116), 270, 'Up out of the pit, and over its edge: grass, a great deal of sky, and hills.\n\nSomebody has scratched into the brass: "Tomorrow."'); read('lectern', (300, UP1 + 44, -110), 180, '"The house was built upside down, to begin with. One lived in the cellar and kept wine in the roof. It was found to leak."\n\nIn the margin: "Is this right? Q."'); read('empty_frame', (-196, 320 if False else UP1 + 40, 60), 90, 'A frame with nobody in it. The plate says: "Reserved."') if False else None
    sp = {k: dict(at=[*map(float, a)], facing=f_) for k, a, f_ in (('clock', (0, 2, 40), 0), ('cellar', (-328, DOWN + 2, -170), 180), ('cell', (-170, DOWN + 2, 60), 90), ('cage', (40, DOWN + 2, 40), 90), ('kitchen', (120, 2, -240), 0), ('library', (250, UP1 + 2, 60), 90), ('passage', (-240, UP1 + 2, 178), 270), ('nursery', (240, UP2 + 2, 110), 90), ('attic', (-240, UP2 + 2, 184), 270), ('tower', (240, UP2 + 2, -150), 90), ('guest', (-300, UP1 + 2, 110), 0), ('madam', (-476, UP1 + 2, 110 if awake else 40), 0))}; return T, sp, P
def solids():
    """what one bumps into of the gate and of the lady's door: about the hinge, along -z"""
    from land import Level
    for n, w, h, d in (('gate_solid', GATE[3] - GATE[2] - 2, 112, 3.), ('lady_solid', WAYS['lady'][4] - 2, WAYS['lady'][5], 3.)):
        p = os.path.join(WORLD, 'models', n); D = Level(p); X = [(-d, d), (0, h), (w, 0)]; C = np.array([[X[0][i], X[1][j], X[2][k]] for i in (0, 1) for j in (0, 1) for k in (0, 1)], float); mid = C.mean(0)
        for a in ([0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]): q = C[a]; m = np.cross(q[1] - q[0], q[2] - q[0]); q = q if m @ (q.mean(0) - mid) > 0 else q[::-1]; D.add('collision', q, [[0, 1, 2], [0, 2, 3]], solid='metal' if n[0] == 'g' else 'wood')
        D.mat('dark', np.full((8, 8, 3), 16, np.uint8)); D.add('seen', mid + np.array([[0, 0, 0], [0, 1, 0], [0, 0, 1.]]), [[0, 1, 2]], mat='dark')          # a model has to have something to see: a speck inside the leaf
        D.save(n, (0, 0, 0), rim=(0., 0.)); json.dump(dict(about='Written by workshop/underfield: what one bumps into, and a speck.', theme='kokiri', parts=[dict(box=[4, 4, 4], material='kokiri:wall')]), open(p + '.json', 'w'), indent=1)
def write():
    """the people into the insides, over what insides.py painted"""
    import shutil
    shutil.copytree(os.path.join(HOME, 'scripts'), os.path.join(WORLD, 'scripts'), dirs_exist_ok=True); solids(); guests()
    for awake in (False, True):
        n = 'manor_awake' if awake else 'manor_inside'; b = os.path.join(KEEP, f'base_{n}.json')
        if not os.path.exists(b): continue
        d = json.load(open(b)); T, sp, P = lived_in(awake); d['things'] = [t for t in d['things'] if not t['id'].startswith('moves_')] + T; d['spawns'].update(sp); d['paths'] = P; json.dump(d, open(os.path.join(WORLD, 'places', n, 'place.json'), 'w'), indent=1)
