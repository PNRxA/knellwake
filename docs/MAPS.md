# The map tool

`cargo run -p knell-maps -- <recipe> [--seeds N] [--draw folder] [--keep]`

Joins courts made by hand to a map. It runs when somebody makes maps, **never in the game**: what comes out are ordinary files, `godot/data/<map>.json` (the ground) and `godot/assets/areas/<map>.json` (the looks), the same as those made by hand.

1. Try seeds: `-- almonry --seeds 20 --draw /tmp/maps`. For each it says what is wrong, how long bots need, alone and four of them, and draws a plain picture (PPM; red: fights and enemies, yellow: gates, orange: fires, green: ways out).
2. **Look at the pictures**, choose a seed, write it into the recipe.
3. `-- almonry --keep` writes the two files. Then the builder of pictures, as for any area.

There are two kinds of recipe. **Landscapes** (with `places`) are the usual ones; **rooms and passages** (with `courts`) only where a corridor is the idea: scriptorium, crypt.

## Landscapes: `godot/recipes/graveyard.json`

One connected ground of 160 to 220 m, on squares of 2 m (`land.rs`). Each place takes the ground nearest to it, with ragged borders. Along the borders masses grow, 3 to 7.5 m thick; neighbours that are joined have a gap of 8 to 17 m between them, a quarter of them no border at all. Most places have two ways in or more, so one can go round.
Only places with `after` have a single way in, with a gate: for bosses and steps of the story, not for fights.

| Key | |
| --- | --- |
| `size` | metres each way |
| `places` | a piece with `land` (the radius it needs), by `tags` or `piece`. `near`: where about, 0 to 1 each way. `way`: it is on the way, in this order. `fire`, `after`. `lit`: its fire burns only after these events |
| `masses` | how much of `building`, `ruin`, `rock`, `thicket`, `graves`, `water` |
| `packs` | in the order of the way, each with `waves` (and `place`, as below) and a `mood`: `awake`, `asleep` and `busy` (see 0.35 and 0.6 as far), `walks` (on a round). `off`: beside the way. `at`: in this place. At most 32 |
| `finds` | how many `chest`, `shrine`, `note`, `gold`, `pot` |
| `lights` | what stands beside the way every 24 m, so that one finds it without a map |
| `strewn` | things that stand around between the places, `n` of each |
| `road` | the main way becomes a road (`kind`, `width`) with pieces of `hedge` on both sides (`off` from its middle, `long`, `gap`: least and most metres) and `fields` more between the fields. No path is ever shut by one. In the looks: `hedges` (`kind`, `shape`) |
| `people`, `hums` | as in an area, with `place` and `by` (metres from its middle) instead of `at` |
| `events` | as in an area, with `place` instead of `points`, and names of places in `to` (`farm/1`: the second of its places for events) |
| `ground` | the kind that covers all, and that of the trodden ways |

The looks (`godot/assets/areas/<map>.json`) get: `masses` (each hole in the ground: `kind`, `shape`; `rim` is what grows in from the edge of the map), `ground` (`kind`, `shape`, later ones over earlier ones), `paths` (`kind`, `points`, `width`), `seed`, `pieces`.

Bots play it three ways: one who only looks at what is seen on the way, one who goes to every pack, and four. A person is taken to be somewhere in between, 2.6 times as slow: **a guess, since nobody has played any of it**, so the length of a map is always given as a range (the graveyard: 8 to 20 minutes).

How dangerous it is: the part of their health a bot loses for each pack that overlooks one blow in four (`Bot::lapse` 0.25), at the level of the map. Aim: about 10 % in the first map, 15 to 20 % in the graveyard, 30 % at the end of act 1. The mean of three runs, since one is much like dice. The tool always counts with the experience of the long campaign (`CONTENT.md`, "Acts"). It also sends bots three levels above the map (there should still be something to do) and two below (possible, but hard: in the graveyard 43 % a pack and 8 falls in three runs).

`road.fields`, `road.skew`: more pieces between the fields, and how far they are turned from square. A pack `at` `abbey/2` is at the third spot of that place. `hazards` with `place`, `by`, `within`: only there. `danger`: as in an area.

**The maps of act 1.** Bots with `lapse` 0.25; hurried: only what is on the way, everywhere: every pack and every side story. Minutes for a person are bots times 2.6, a guess.

| Map, seed | Metres | Hurried, s | Everywhere, s | Lost a pack | Person, min |
| --- | --- | --- | --- | --- | --- |
| `lych_lane` 6 | 152 x 224 | 220 | 375 | 8 % | 10 to 16 |
| `almonry` 1 | 196 x 156 | 174 | 432 | 14 % | 8 to 19 |
| `graveyard` 6 | 208 x 164 | 225 | 531 | 18 % | 10 to 23 |
| `cloister` 2 | 220 x 196 | 226 | 496 | 16 % | 10 to 21 |
| `scriptorium` 4 | 180 x 150 | 228 | 433 | 26 % | 10 to 19 |
| `undercroft` 3 | 196 x 164 | 229 | 483 | 17 % | 10 to 21 |
| `belfry_court` 1 | 180 x 176 | 193 | 378 | 24 % | 8 to 16 |

One after the other (`nobody_leaves_the_levels_of_the_first_act_behind`): 1585 s hurried, 3098 s everywhere, about 70 to 135 minutes for a person; each map is entered at its own level or at most one off. `gatehouse` is made by hand (no enemies). The first cloister is the middle of the new one (piece `abbey`), its court is that of the belfry (`tools/maps/old`).
`lane.rs` keeps what the first minutes promise: two Gaunts in sight at once, no words before the first blow, a full bell at the first Penitent, short lines. The files of the game have to be what the recipes make (`the_maps_are_made_of_their_recipes`): change the recipe, then `--keep`.

## Pieces: `godot/pieces/<act>.json`

Written by `tools/maps/<act>.py`, which is shorter to work with. Around their own origin, x right, z down the screen, metres.

| Key | |
| --- | --- |
| `key`, `tags` | what a recipe asks for |
| `ground` | one word; two fights in a row with the same enemies need another one |
| `mirror` | may be turned left to right. Pieces are never turned otherwise: walls are tall in the north |
| `sockets` | where others can be joined: `at` (the middle of a straight part of the edge), `out` (`north`...), `width` (4 m or more) |
| `spots` | `start`, `fire`, `fight` ([x, z, radius], one is drawn), `exit`, `event`, `find` |
| `area` | `walk`, `block`, `props`, `rails`, `water`, `patches`, `flats`, `rafts`, `flames`, as in an area |
| `art` | `courts`, `features`, `windows`, `props`, `lights`, as in the looks of an area |

## Recipes: `godot/recipes/<map>.json`

`courts` in their order: first the main way, then branches (`from`). Each has `tags` or a `piece`, `after` (its way in is shut until these are cleared), `fire`, `event`, `hazards`, `new` (what there is besides a fight) and a `group`: `waves` as in an area, but instead of `at` a
`place` as seen by whoever comes in: `middle`, `far`, `left`, `right`, `near`, `behind`. `ways`: exits to other maps. `secs`: how long a bot alone may take. `tide`, `art`, `passage`: into the files as they are.

The looks get a list `pieces`: which piece lies where (`at`, `mirrored`), so that something can be hung on a piece by its name.

## What it looks at

Ways in and out, gates that one could go round, ground that cannot be reached or where nothing happens, how far it is between fights, the tide (nobody trapped, every fight to be reached at some water), not more than three fights without a rest, something new often enough (`pace.rs`), and bots, alone and four. **What it cannot see: whether it is fun, and whether it looks like something.**
Maps of rooms and passages are trees: they have no round ways.
