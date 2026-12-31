# Where the kit differs from the original on purpose

The kit's behaviours are copies of the port's and must match it update by update
([ARCHITECTURE.md](ARCHITECTURE.md), section 6). Each deliberate difference is listed here, so that any other
difference `kit_compare` finds is a mistake.

## The original's mistakes, put right

| Thing | The original | The kit |
|---|---|---|
| Gates of bars | Closing again, they start at the speed they last fell with | They start slowly every time |
| Dampé's prize | It's meant to land 40 behind him, but his angle is taken for radians, so it lands anywhere around him | It lands 40 behind him |

## Rules it had and the kit doesn't

| Thing | The original | The kit |
|---|---|---|
| Gates | The great gate and the fences open once and stay open | Each is open while its condition holds, closes when it stops, and turns back halfway |
| The great gate's camera | A cutscene camera placed for its one spot in the fortress | The camera turns to it as to any other gate |
| Switches, chests, pots | A number from 0 to 63 (31 for chests) in the scene's flags, shared by whatever has the same number | A fact of its own, by name |
| Doors to other places | A place's exit list, and a floor that says which exit | The door says where it leads |
| Chests | The number for their facing points out of their back | `facing` is the way the front looks, as for everything else |
| Opening a chest | Slowly, bent over it, for an important item Link hasn't got yet, whatever the chest's size; its own small ones hold none | A small chest is always kicked open. The big ones go by what's in them, as before |
| Dampé | Only in the graveyard, only for a child, only from 18:00 to 21:00, looked at once when Link comes in | Anywhere, for as long as his `when` holds; he goes, out of Link's sight, when it stops |
| Dampé's words, price and treasure | Written into him, and a flag each | A conversation, a setting, and facts of his own |
| Dampé's path | The place's first | Any of the place's paths, or none |
| Keese | Five types: three elements, two of them also perching; all with one hit's health | Three things to place; `perches`, `hidden`, `health`, `hurts` and `drops` are settings of each, so an ice Keese can perch |
| What sets a Keese on fire | The torches near it, by their actor's number | Anything that burns |
| Torches | A type each for always lit, lit by fire and lit by a switch; the ones of a puzzle share a switch flag and a count | Settings, and each says when it burns (`lit_when`) |
| Enemies beaten | A room is cleared, by its number, whether or not anything there depends on it | A fact of each one's, `beaten`, and one of the room's, `room_3.cleared`, kept only if something asks for it |
| Sliding doors | What bars one is a type: a switch's number, the room's enemies, the door behind Link, a boss | A condition for each side (`opens_when`, `opens_behind_when`), `needs_key` and `one_way`, for any of the looks |
| A sliding door's look | By the scene, and by the room in the Water and the Shadow Temple | Chosen |
| Boss doors | The sign on one by the scene | Chosen (`sign`) |
| Passages | A type each, that says how wide, how near and how dark | A thing for each way of going, with `width` and `close` |
| Lights turned on by a passage | A switch flag in its params | `works_when`, a condition |
| "Continue? No" | The title screen | The saved game again, or a new one |
| What lies about, taken or found | A number from 0 to 63 in the scene's flags. Without one of its own, some are gone until the scene is left, others until the room is | `remembered`, or for as long as Link stays in the place |
| Bushes, rocks and groups of them | What they leave is a number | `drops`, by name |
| Hidden spots | One actor with a type for each way of being found, and sizes in the bits of its angle | A thing for each way (`walked_to`, `struck`, `trail`), with settings |
| A trail's points | An actor each, that find each other by number | A path |
| Gossip stones | The hint by a number | `hint`, or no hint |
| Boulders | The speed by the scene: 10, and 9.2 in the forest | `speed` |
| The bush that doesn't grow back | Gone once Link has Zelda's Letter | It stays. `when` can say the same |
| The fairies' lights in the forest | They do other things in two cutscenes in Kokiri Forest | The same everywhere |
| Sounds in a place | A type for each, some of them for one scene's music | A thing for each way of being heard, and the sound or the melody by name |
| What works what | A switch's number: one thing turns it on, others wait for it, whoever they are | A condition that names the thing: `burns_when` is `switch.on`. The converter works out which is which |
| What a switch works for a while | The platforms or the water count down, tick, and turn the switch off once they're back | The switch does it (`lasts`) and ticks, and comes up again as they start back |
| Webs on the floor | All of a place's share one shape, so one that sags changes the others' | Each has its own |
| Platforms that rise, water that sinks | 120 and 47, once each | `by`, for as long as their condition holds |
| Water that sinks | It moves the place's second water, 5 under the sheet that's drawn | It moves the water it's placed in, at its own height |
| The ladder that falls | A seed brings it down | So does a condition (`falls_when`), and `falls` is how far |
| Blocks to push | The colour by the dungeon. For one that stays on a switch there are two: one to push, and one that's on it when Link comes back | `color`. With `stays_on_switch` it remembers where it is |
| Platforms that give way | 0 to 6 half-seconds, and a type that waits 6 seconds and doesn't shake | `holds` and `shakes` |
| Walls and floors to bomb | One has a cutscene, and one a cover of lava for a boss's room | Neither: those belong to their places |
| Where Navi speaks | Gone, or only there, by a switch's number or once the room is cleared; set by its angle | `when` |
| Things that move and are solid | 50 in a place | As many as you like |
| Enemies' health, what they do to Link, what they leave | Fixed for each kind, or a drop table's number | `health`, `hurts` and `drops` of each one's. An Octorok with health left goes under when it's hit |
| Lizalfos and Dinolfos | A type each: a Lizalfos that falls in, a Dinolfos that's there from the start, and a pair of Lizalfos | Two things to place; `drops_in` and `takes_turns` are settings of both. A Lizalfos without either is there from the start |
| Lizalfos that fall in | From 300 up, whatever is there | From under a lower ceiling, or another floor |
| The Lizalfos that fight in turns | Two, in one room: the places they jump to are written into them. They're gone if Link is on another floor or a switch's number is set, have their own music, and jump to him from one platform to the next | As many as you like in any room, by `takes_turns`. The ones that wait jump away from Link to wherever there's floor, and hop in a corner. The one that fights moves as one alone does. No music of their own |
| When one of them has had enough | Under 4 of its 6 health. Beaten, it leaves the other with 3 at least | Under two thirds of `health`, and half of it |
| A Lizalfos beaten by ice | It leaves nothing | Nothing by chance; what `drops` names, it leaves |
| Withered Deku Babas | They grow back or not by their type | `grows_back` |
| Deku Scrubs in an order | Three, the wrong one first brings all back, and the room is marked cleared once they're beaten | As many as you like in a room, by their `order`; each stays beaten with `remembered` |
| A Deku Scrub that has talked | It leaves when its words say so | Also when they're over |
| Gold Skulltulas | A bit of an area's number, and the map counts by area | `taken`, a fact of each one's; the token counts as before |
| Soft soil | It holds the number of the Gold Skulltula in it | Two things: the soil, with the fact `fed`, and whatever is there `when` it's fed |
| Blocks that stay where they were pushed down to | One, with the two places written into it | `stays_down`: it stays wherever it falls |
| The Kokiri | A number says who one is. From it and the story come where they stand, how, what they say, and whether they're there at all | A boy and a girl, with a `pose`, colours, a conversation and a `when` each. The converter writes one for each time of the story |
| Mido and Saria | What each does is written for its place, by the scene | Settings, and what they're told to do in their conversations |
| Words | Each speaker's own code picks them | A conversation. The converter writes out what the code picked, with the original's texts by number |
| Gestures as they speak | By the text's number, a list for Saria and a list for Mido | Of any line, box by box |
| Speaking to somebody tall | Only while their head is in the picture | Also when a part of them at Link's height is |
| The brother on the shop's awning | Tilted as he sits | Upright |
| Shopkeepers | What they sell, say and call out, and whether they're in, by which of eleven they are | `sells`, `welcome` and `talks` of each one's, for any of their looks, and a `when` |
| What's for sale | A list of 50 goods, each with its own test: bombs once Link has the Goron's Ruby, masks lent and paid back | Anything Link can be given, at your price, as many as you say, `when` you say. Ammunition needs what holds it, as in the original |
| The Hylian Shield | Cheaper for a Link the guard sent | It costs what it says |
| The potion shop in Kakariko | Its keeper says something else by the back door | The same by both |
| The bazaar | Its keeper's words go by which town it's in | By Link's age |
| A shop with its keeper out | The goods stand there | They go with their keeper |
| Counters | Nothing's solid but the room they're in, which has the counter in it | They're solid themselves, as they can stand anywhere |
| Gohma's room | Written into her: where its middle is, where Link is stopped, how the camera stands, which light | She takes it all from where she's placed. `meets_at` says where Link is stopped, `light` which of the place's lights |
| Gohma until she's met | She hangs a little off the middle of the ceiling | In the middle, over where she's placed. What follows is the same |
| Gohma's health, what she does to Link, what she leaves | Fixed; a heart container, and the way to one place | `health`, `hurts`, `drops`, `leads_to` and `gives` |
| Met, and beaten | A bit in the scene's flags, and the room marked cleared | Facts of hers: `met` and `beaten` for good, `awake` for this time. So anything can wait for them |
| The slab behind Link | A part of hers. It's gone once she's beaten | A thing of its own, shut and open by a condition. It rises again if that stops |
| The heart container | Its taking is a number in the scene's flags | `taken`, a fact of the boss's |
| The blue warp | It leads where its place in the story says: a cutscene the first time, the same place after | `leads_to`, any place, and `gives`, any stone or medallion. No cutscene yet |
| Cows | Milk for Epona's Song, anywhere; the one Link wins is there once he has it | The song, what they give and what they say are settings. The one he wins has a `when` |
| Heat | The view wavers where Link burns without the red tunic | `shimmers` has the one without the other |
| Snow | 64 flakes, as weather, in a few scenes | `air/snow`: as much as one says, with wind, in the part of a place one says |
| Fire that belongs to a place | Each one a thing, or a picture that slides over itself | `flames` in its model: the torches' flame, as large and as wide as one says, with several tongues, or smoke |
| Trees by the hundred | Part of the scene's shape, or an actor each | `copies` in a place's model: where each stands, its size and its colour, drawn with a lighter model the further off it is; one gives way to the next in half a second ([ADR 0132](../adr/0132-trees-as-copies-that-give-way-to-lighter-ones.md)) |

## Not converted yet

Of the people: Fado's trade in the Lost Woods; Saria's greeting and her song, Mido's scene at the Deku Tree, the Deku Tree's words and the Emerald after Gohma, and the other cutscenes; the
Happy Mask Shop's lending; the race that wins the cow. A cow that leans against its stall stands straight.
What the map and the compass show: Link can find them, and they do nothing. In a place of the original's, the light of its
time of day; the original's forest is as light at night as by day for an adult.

Ice over a switch, and switches that aren't upright; chests that wait for a song; doors that stand ajar. The cameras 17 of the
original's doors have of their own. The ways back out of shops, fountains and grottos. An entrance's own fade and its place's
name on the screen. In a converted place, what waits for an enemy or a switch that isn't in the kit
yet: `kit place` names each. A door like that stands open, a chest is there from the start, and what would never do anything is
left out. The few actors the original places in a room that doesn't load what they're drawn from, such as the
Octorok in the Lost Woods, never come there, and are left out too.
