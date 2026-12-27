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
| Dampé | Only in the graveyard, only for a child, only from 18:00 to 21:00, looked at once when Link comes in | Anywhere, for as long as his `when` holds; he goes, out of Link's sight, when it stops |
| Dampé's words, price and treasure | Written into him, and a flag each | A conversation, a setting, and facts of his own |
| Dampé's path | The place's first | Any of the place's paths, or none |
| Keese | Five types: three elements, two of them also perching; all with one hit's health | Three things to place; `perches`, `hidden`, `health`, `hurts` and `drops` are settings of each, so an ice Keese can perch |
| What sets a Keese on fire | The torches near it, by their actor's number | Anything that burns |
| Torches | A type each for always lit, lit by fire and lit by a switch; the ones of a puzzle share a switch flag and a count | Settings, and each says when it burns (`lit_when`) |
| Enemies beaten | A room is cleared, by its number | A fact of each one's, `beaten` |
| "Continue? No" | The title screen | The saved game again, or a new one |
| Things that move and are solid | 50 in a place | As many as you like |

## Not converted yet

Ice and tilting switches; chests that wait for a song or for a room to be cleared; doors that stand ajar.
