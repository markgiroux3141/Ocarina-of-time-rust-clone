"""What each object is: its name, the countries and rooms it suits, and a line about it. Everything else (its size, whether it stands on the floor, on a
table, on a wall or hangs from a ceiling, its lamps, what on it works) is measured on the thing itself, so it's never written down twice.

suits: 'home', 'shop', 'castle', 'farm', 'forest', 'shore', 'desert', 'mountain', 'swamp', 'graveyard', 'dungeon', 'magic', as many as fit."""
import re
GROUPS = dict(store='To keep things in', tables='Tables', seats='To sit on', shelves='Shelves, racks and cupboards', beds='Beds', lights='Lights', work='For work', play='Music, pictures and curiosities', yard='Out of doors', dark='Dungeons, graves and worse')
ROWS = dict(
store='''chest Chest home,castle,dungeon Oak and iron, the one by the bed.
greatchest Great chest castle,dungeon Iron and gold, and as large as Link.
pearlchest Clam chest shore A clam that keeps other people’s things.
toothchest Chest with teeth dungeon,swamp,magic It was a chest once.
rootchest Stump chest forest,swamp A stump with a lid, and moss on it.
trunk Trunk home,shore,shop It has been further than you.
strongbox Strongbox castle,shop,dungeon Iron all over, and more lock than box.
casket Casket home,castle,desert Small enough for a table.
barrel_ Barrel home,shop,farm,shore,dungeon Strike it.
crate_ Crate home,shop,shore,dungeon Strike it.
pots Pots home,desert,dungeon Three. Strike them one at a time.
urn Great urn desert,castle,dungeon As tall as Link, and older than anybody.
sacks Sacks farm,shop,home Grain, and one that has come open.
basket Basket of apples home,farm,shop,forest Full.
fishbarrel Barrel of fish shore,shop They were alive this morning.
keg Keg home,shop On its side, with a tap and a mug under it.''',
tables='''kitchentable Kitchen table home For four, if they get on.
laidtable Laid table castle,home Somebody was expecting guests.
roundtable Round table home,shop One leg, three feet.
clothtable Tea table with a cloth home Laid for tea.
desk Desk home,castle,magic A scholar’s, who’ll be back in a minute.
vanity Dressing table castle,home And whoever’s in its mirror.
teatable Low table desert,home For sitting on the floor.
stonetable Stone table mountain,dungeon,forest Three slabs. It was here before the house.
stumptable Stump table forest A tree’s, still in the ground.
shelltable Shell table shore A great shell on coral.
bonetable Bone table swamp,dungeon,graveyard Best not to ask who the legs were.
workbench Workbench home,shop With a vice, and what’s being made.
counter Counter shop One sells over it.''',
seats='''chair Chair home,shop Plain, and it lasts.
strawchair Painted chair home,farm With a woven seat.
highchair High-backed chair castle,home For the head of the table.
armchair Armchair home,castle Hard to get out of.
settee Settee castle,home For two, and whatever’s down the back.
rockingchair Rocking chair home,graveyard It rocks by itself. Nobody’s in it.
throne Throne castle Gold, and cold to sit on.
bench Bench home,shop,castle Long enough for three.
stool3 Milking stool farm,home Three legs, so it never wobbles.
barstool Bar stool shop Tall, with a ring for the feet.
pouffe Pouffe desert,home Leather, stuffed with old letters.
logseat Log bench forest,mountain Half a log, on two more.
capseat Toadstool seats forest Toadstools, for sitting under other toadstools.
shellchair Shell chair shore Half a scallop, lined with weed.
bonechair Bone chair swamp,dungeon Whoever it was had a good back.
swing Swing farm,forest,graveyard It moves when nobody’s near.''',
shelves='''bookcase Bookcase home,castle,magic Nobody’s read more than half of them.
lowcase Low bookcase home For by a bed, or under a window.
dresser Dresser home For the good plates.
wardrobe Wardrobe home,castle Its doors open. Look under the coats.
drawers Chest of drawers home One’s always open.
alchemy Alchemist’s shelves magic,shop,swamp What one shouldn’t drink.
winerack Wine rack castle,home,shop The dusty ones are the good ones.
weaponrack Weapon rack castle,shop,desert Swords, an axe, a spear, a shield.
armourstand Suit of armour castle,graveyard Nobody’s in it. Probably.
wallshelf Wall shelf home Two boards and what ended up on them.
hooks Coat hooks home,shop Coats, a hat and a lantern.
curios Glass cabinet castle,shop,magic Look, don’t touch.
scrollrack Scroll rack desert,magic,castle For those who don’t trust books.''',
beds='''fourposter Four-poster castle Curtains all round, for whoever’s afraid of the dark.
bunks Bunk beds home,shop Whoever’s first gets the top.
cradle Cradle home,graveyard It rocks when you come near.
hammock Hammock shore,forest Somebody has only just got up.
strawbed Straw bed farm,dungeon There are worse places. Not many.
shellbed Shell bed shore A clam’s lower half, with a mattress of weed.
leafbed Leaf bed forest One large leaf, folded.
coffinbed Coffin bed graveyard,dungeon For anyone who sleeps days.
bedroll Bedroll and pack desert,mountain,forest And room for a small fire.''',
lights='''candelabra Candelabra castle,home Five candles, as high as Link.
candlestick Candlestick home,castle For a table, or for going upstairs.
candles Cluster of candles magic,dungeon,graveyard Whoever lit them has been here a while.
torch Wall torch castle,dungeon,mountain On a wall.
greentorch Green torch dungeon,graveyard The kind that burns by itself for a hundred years.
brazier Brazier desert,castle,dungeon Iron, and too hot to stand near.
irontorch Standing torch castle,dungeon Tall, for either side of a door.
chandelier_ Chandelier castle Twelve candles and a lot of dust.
paperlamps Paper lanterns home,shop,desert Three on a string, for a feast.
caplamp Glowing toadstool forest,swamp It glows by itself.
skullcandle Skull candle magic,graveyard,swamp Somebody had to hold it.
jellylamp Jellyfish lamp shore It’s alive. It doesn’t mind.
eyelamp Eye lamp dungeon,swamp,magic It lights whatever it’s looking at.
crystallamp Crystals mountain,dungeon,magic They grew there.
fireflies Fireflies forest,home In a jar. Let them out some time.
streetlantern Shop lantern shop,home On a bracket, over a door.''',
work='''stove Tiled stove home,mountain Still warm.
oven Bread oven home,shop The whole street brings its dough.
cauldron Cauldron magic,swamp,home Over a fire. Something’s nearly done.
sink Stone sink home With the washing up.
buckets Buckets farm,home One full, one not.
churn Butter churn farm Half an hour, and don’t stop.
block Butcher’s block shop,home With the cleaver in it.
spit Spit mountain,castle,home A whole one. It goes round.
anvil Anvil shop,mountain On its log, with the hammer.
forge Forge shop,mountain With its bellows.
grindstone Grindstone shop,farm It turns.
loom Loom home,shop,desert Half a carpet.
spinningwheel Spinning wheel home,graveyard It turns. Don’t touch the spindle.
potterswheel Potter’s wheel shop,desert The pot on it turns too.
still Still magic,shop Glass, tubes, and a smell.
fishtable Fish stall shore,shop Caught this morning.''',
play='''harp Harp castle,shore As tall as whoever plays it.
organ Pipe organ castle,graveyard,dungeon Nobody has the key to it, but one hears it at night.
drum Drum desert,mountain Skin and rope.
lutestand Lute home,shop,forest On its stand, waiting.
gong Gong desert,castle Strike it.
globe Globe castle,home It turns. Half of it is guesswork.
orrery Orrery magic,castle The sky, if one believes whoever built it.
longclock Long clock home,castle,graveyard Its pendulum swings. It’s always a little late.
telescope Telescope magic,castle,shore Brass, on three legs.
hourglass Hourglass magic,home Turn it over and you’ve an hour.
chess Chess castle,home White moves next.
easel Easel home Half finished.
landscape Painting: hills home,castle The hills, on a good day.
seascape Painting: a ship home,shore Somebody’s ship.
portrait Portrait castle,home The founder of the place.
nobody Portrait of nobody graveyard,dungeon It had a face yesterday.
mirror Tall mirror castle,home For looking at all of oneself.
tapestry Tapestry castle A beast and its hunter.
vase Vase of flowers home,castle Fresh.
bigplant Plant in a pot home,shop It was small when they bought it.
birdcage Birdcage home,castle The bird’s still there.
crystalball Crystal ball magic It shows you later.
trophy Stuffed head castle,mountain It looks surprised.
musicbox Music box home,graveyard Somebody has wound it up.
rockinghorse Rocking horse home,graveyard It rocks when you come near.
screen Folding screen castle,desert,home To undress behind.
bust Bust castle Of somebody important.
lectern Lectern magic,castle,graveyard Open at the page one shouldn’t read aloud.''',
yard='''cart Hay cart farm A load of hay, and nobody to pull it.
barrow Wheelbarrow farm Turnips.
haybale Hay bales farm Three, tied.
haystack Haystack farm With a fork in it, and probably a needle.
scarecrow Scarecrow farm,graveyard The crows have got used to it.
beehives Beehives farm,forest Three. Mind the left one.
trough Trough farm Hollowed out of one log.
noticeboard Notice board shop,home Work, lost cats, and one that says RUN.
letterbox Letter box home The flag’s up.
sundial Sundial castle,home Right twice a year.
birdbath Bird bath castle,home Two at a time.
windowbox Window box home On a wall, under a window.
flowerbed Flower bed home,castle Edged with stones.
cabbages Vegetable garden farm,home Cabbages, carrots, pumpkins.
pumpkins Pumpkins farm,graveyard One of them smiles.
campfire Campfire forest,mountain,desert With a pot over it.
ridgetent Small tent forest,mountain,desert For one, or two who don’t mind.
rowboat Rowing boat shore,swamp On the grass, and it leaks.
dryingrack Drying rack shore Fish, in the wind.
harbour Anchor and pots shore Pots for lobsters, floats, a rope.
washing Washing line home,farm It moves in the wind.
kennel Kennel home,farm Its dog is out.
coop Chicken coop farm Hens above, eggs below.
choppingblock Chopping block farm,forest,mountain And what’s been chopped.
waterpump Water pump farm,home It needs three goes.
dummy Training dummy castle Strike it: it doesn’t mind.
targets Archery target castle,forest With three arrows in it.
weathervane Weathervane farm,home It turns with the wind.
milestone Milestone farm,mountain Nobody can read how far any more.
flowerarch Rose arch home,castle For walking through on some better day.
parkbench Garden bench castle,home Iron and boards.
footbridge Footbridge farm,forest,castle Over whatever’s there. It can be walked on.''',
dark='''altar Altar dungeon,graveyard There is a channel in the top, and it drains to the left.
orbstand Orb dungeon,magic Four claws, holding it.
gargoyle Gargoyle castle,graveyard,dungeon It was facing the other way before.
gibbet Hanging cage graveyard,swamp,dungeon Still occupied.
stocks Stocks castle,dungeon For the head, and the hands. Somebody left one.
ironmaiden Iron maiden dungeon Opened, for the look of the thing. Ask it to close.
rack Rack dungeon Wheels at both ends.
sarcophagus Sarcophagus graveyard,dungeon,desert A king’s. The lid can be pushed, if one must.
shackled Shackled skeleton dungeon Against a wall. It waited.
bonepile Pile of bones dungeon,graveyard,swamp Sorted by nobody.
ritual Ritual circle dungeon,magic,graveyard Drawn on the floor. The candles are never out.
brokencolumn Broken column dungeon,desert,graveyard Half of it’s on the floor.
cocoon Cocoon dungeon,forest,swamp In a web, and it isn’t empty.
fleshpod Pod dungeon,swamp It breathes, and something inside turns over.
eyejars Jars of eyes magic,swamp,dungeon On a shelf.
deathbell Bell graveyard,dungeon Strike it and see who comes.
idol Idol dungeon,desert Six arms, and a bowl that’s kept full.
doll Doll graveyard,home It sits where it was put. Mostly.
hauntedglass Cracked mirror graveyard,dungeon Whoever looks in isn’t the only one.
puppet Puppet graveyard,home,shop Nobody’s holding the strings.
goldheap Heap of gold dungeon,castle More than anybody needs.
rubble_ Rubble dungeon,mountain,castle It was a wall.
guillotine Guillotine dungeon,castle The blade’s up. For now.
hands Hands dungeon,graveyard,swamp Up through the boards.
peeper Cupboard left ajar graveyard,dungeon Something in it would like the door shut.
snapper Snapping plant forest,swamp It likes visitors.''')
SUITS = 'home|shop|castle|farm|forest|shore|desert|mountain|swamp|graveyard|dungeon|magic'
def rows():
    n = 0
    for g, t in ROWS.items():
        for l in t.split('\n'): n += 1; i, name, s, about = re.fullmatch(rf'(\S+) (.+?) ((?:{SUITS})(?:,(?:{SUITS}))*) ([A-Z].+)', l).groups(); yield i, dict(n=n, group=g, name=name, suits=s.split(','), about=about)
SHEET = dict(rows())
# what a script does, in words for whoever picks
WORKS = dict(open='opens', door='opens', blade='falls when its handle’s pulled', pull='', struck='sounds when struck', breathe='moves', rock='moves', turn='turns', spin='turns', roll='turns', watch='watches you')
WORKS['break'] = 'breaks'
def works(b): return [w for w in dict.fromkeys('' if m['values'].get('by') and m['script'] == 'rock' else 'gives way when struck' if m['values'].get('struck') else WORKS[m['script']] for m in b.movers) if w]
