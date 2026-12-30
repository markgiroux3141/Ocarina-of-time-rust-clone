"""What each asset is: its kind, the countries it suits, and what a place has to know about it to use it. Everything else (its size, where its doors
are, its lamps, what moves on it) is measured on the thing itself, so it's never written down twice.

kind: 'building' (has doors; inside: the room behind each), 'scenery' (stands there). suits: tags, as many as fit; a cottage goes in the snow as well."""
S = lambda name, suits, about, **k: dict(kind='scenery', name=name, suits=suits.split(), about=about, **k)
B = lambda name, suits, about, inside, **k: dict(kind='building', name=name, suits=suits.split(), about=about, inside=inside, **k)
# where to stand in a room to see it best, and what to look at, for pictures. Left out: IN
IN = ('-100,112,88:30,38,-60', '100,112,60:-50,34,-50')
VIEWS = dict(castle_in=('-40,110,240:14,56,-200', '84,60,70:-40,66,-260'), manor_in=('-150,150,125:60,40,-90', '170,150,110:-110,50,-60'), townhall_in=('-30,118,138:14,48,-120', '165,104,-20:-90,44,-110'), temple_in=('-26,96,286:8,120,-280', '70,60,60:-24,120,-300'), palace_in=('-60,170,215:20,60,-160', '196,150,120:-70,50,-130'), mansion_in=('-160,150,140:30,60,-90', '160,150,130:-50,50,-90'),
    chapel_in=('-40,96,180:14,56,-170', '50,60,10:-36,90,-196'), mausoleum_in=('-40,100,165:14,50,-130', '110,96,60:-60,40,-110'), maw_in=('-54,70,124:26,44,-70', '116,84,64:-60,44,-60'), sunken_in=('-20,96,112:56,34,-90', '104,92,66:-96,22,-30'), growth_in=('-40,96,92:20,50,-80', '104,100,66:-50,40,-60'))
SHEET = dict(
    cottage=B('Cottage', 'village mountain field', 'Plaster and timber under red tiles, with a woodpile and a stovepipe.', 'cottage_in'),
    inn=B('Inn', 'village town', 'Two storeys, the upper one out over the lower, slates and dormers. Its bar is behind the door.', 'inn_in'),
    windmill=B('Windmill', 'village field', 'Rough stone with a gallery and a shingled cap. The sails turn; the millstones are inside.', 'windmill_in'),
    stump=B('Stump house', 'forest swamp', 'What’s left of an old oak, hollowed out, with a hat of bark.', 'stump_in'),
    toadstool=B('Toadstool house', 'forest', 'One great toadstool with windows in its cap.', 'toadstool_in'),
    perch=B('Tree house', 'forest swamp', 'A hut on a deck among the branches. The ladder can be climbed.', 'perch_in'),
    witch=B('Witch’s house', 'swamp forest', 'A crooked hat of shingles on stilts and roots, hung with skulls.', 'witch_in'),
    boathouse=B('Boat house', 'shore swamp', 'A ship’s hull, upside down, for a roof.', 'boathouse_in'),
    hall=B('Mountain hall', 'mountain', 'Red timber and carved beasts, the roof down to the ground, a fire the length of the room.', 'hall_in'),
    boulder=B('Boulder house', 'mountain desert', 'A house in a rock.', 'boulder_in'),
    adobe=B('Mud-brick house', 'desert', 'Three blocks of mud brick with awnings. The ladder goes up to the roof.', 'adobe_in'),
    tent=B('Great tent', 'desert field', 'Striped cloth round one pole.', 'tent_in'),
    castle=B('Castle', 'city', 'A keep with round towers under blue slates, a gatehouse, a wing on either side. The throne is behind the gate.', 'castle_in'),
    manor=B('Manor', 'city village field', 'Two gabled wings, a porch on columns and more chimneys than fires.', 'manor_in'),
    townhall=B('Town hall', 'city', 'A market under its arches, a clock on top whose hands go round.', 'townhall_in'),
    temple=B('Temple', 'city', 'White stone, green copper, two spires and a rose window.', 'temple_in'),
    palace=B('Pearl palace', 'falls shore', 'Domes of pearl on legs of coral, with the river running down both sides of its stair.', 'palace_in'),
    shell=B('Shell house', 'falls shore', 'A great coiled shell, lived in ever since it washed up.', 'shell_in'),
    clam=B('Clam house', 'falls shore', 'A house like a pearl, between the two halves of its shell.', 'clam_in'),
    grotto=B('Waterfall house', 'falls mountain', 'A house in a cliff. One walks in through the water a stone fish lets fall.', 'grotto_in'),
    lotus=B('Lotus house', 'falls shore swamp', 'A flower on its leaf, with a door.', 'lotus_in'),
    mausoleum=B('Mausoleum', 'graveyard city', 'Columns, a copper dome, green fire, and walls of skulls inside.', 'mausoleum_in'),
    chapel=B('Ruined chapel', 'graveyard', 'Half its roof is on and its tower leans.', 'chapel_in'),
    digger=B('Gravedigger’s hut', 'graveyard swamp', 'Coffins hold the porch up. Its foot is of stones nobody missed.', 'digger_in'),
    mansion=B('Haunted mansion', 'graveyard', 'Nothing in it stands straight, and somebody has left a light on.', 'mansion_in'),
    maw=B('Skull house', 'mire desert', 'Something enormous lay down here. The door is behind its teeth.', 'maw_in'),
    growth=B('The growth', 'mire', 'Nobody planted it. It sees you.', 'growth_in'),
    sunken=B('Sunken house', 'mire swamp', 'The mud has it by the floor, something else has it by the roof.', 'sunken_in'),
    smithy=B('Smith’s hut', 'village field forest', 'Daub and oak under a thick hat of thatch, pushed back.', 'hut_in'),
    crooked=B('Crooked hut', 'village field forest', 'Its roof has begun to go its own way.', 'hut_in'),
    burrow=B('Burrow', 'village field', 'A green hill with a front door.', 'burrow_in'),
    watermill=B('Water mill', 'village field shore', 'Stone below, boards above. What stands beside it turns the wheel.', 'windmill_in'),
    oak=S('Oak', 'forest village field', 'Broad, with roots. Each seed grows another.', make='oak'), bush=S('Bush', 'forest village field', 'Three balls of leaves.', make='bush'), pine=S('Pine', 'mountain forest', 'With as much snow on it as you say.', make='pine', args=dict(snow=.7)),
    palm=S('Palm', 'desert shore', 'It leans.', make='palm'), cactus=S('Cactus', 'desert', 'With arms, and a flower on top.', make='cactus'), dead=S('Dead tree', 'swamp graveyard', 'Nobody mourned it.', make='dead'),
    rocks=S('Rocks', 'mountain desert forest', 'Three to a heap, in five kinds of stone.', make='rocks'), stones=S('Standing stone', 'mountain graveyard field', 'The writing on it glows.', make='stones'),
    fern=S('Fern', 'forest swamp', '', make='fern'), shrooms=S('Toadstools', 'forest swamp', 'Red, yellow or violet.', make='shrooms'), reeds=S('Reeds', 'swamp shore', 'With bulrushes.', make='reeds'), lilies=S('Water lilies', 'swamp shore', 'They lie on water.', make='lilies'),
    well=S('Well', 'village desert', 'With its roof, crank and bucket.'), signpost=S('Signpost', 'village forest mountain', 'As many arms as there are ways.'), lamppost=S('Lamp post', 'village town', 'Its light falls on what’s round it.'), stall=S('Market stall', 'village town desert', 'Pots or fruit, under any two colours of cloth.'), jetty=S('Jetty', 'shore swamp', 'As long as you like.'),
    corals=S('Coral', 'falls shore', 'Red, blue or yellow. Each seed grows another.', make='corals'), shells=S('Shells', 'falls shore', 'What the water leaves behind.', make='shells'), pearllamp=S('Pearl lamp', 'falls shore', 'A pearl held up by coral.'), waterfall=S('Waterfall', 'falls mountain forest', 'A stretch of cliff with a river coming over it. The water moves.', make='waterfall'),
    graves=S('Graves', 'graveyard', 'As many as you need.', make='graves'), irongate=S('Cemetery gate', 'graveyard', 'It was open when you came.'), ironfence=S('Iron fence', 'graveyard city', 'Along any line, on a low wall.'), angel=S('Mourning statue', 'graveyard city', 'Hands on a sword.', make='angel'), coffins=S('Coffins', 'graveyard', 'Three, and a crow.', make='coffins'),
    fountain=S('Fountain', 'city', 'Three bowls; the water falls from each to the next.'), knight=S('Statue', 'city', 'Someone the town is proud of.'), topiary=S('Clipped hedge', 'city field', 'A box, with a ball at either end.', make='topiary'), citywall=S('Town wall', 'city', 'With battlements and a round tower.'),
    eyestalks=S('Eyestalks', 'mire', 'They follow nobody in particular.', make='eyestalks'), eggs=S('Eggs', 'mire', 'Warm.', make='eggs'), ribs=S('Ribs', 'mire desert', 'Walk through, if you like.', make='ribs'), gibbet=S('Gibbet', 'graveyard mire', 'There’s a good view from up there.'), deadroots=S('Roots', 'mire swamp', 'They came up for air.', make='deadroots'))
def make(n, seed=1):
    """the thing itself"""
    from buildings.roster import find
    k = SHEET.get(n, {}); return find(k['make'])(seed, **k.get('args', {})) if 'make' in k else find(n)()
