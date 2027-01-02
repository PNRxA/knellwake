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
| `rebuilt` | places that are built anew when all else lies where it lies: `{"farm": "farm_now"}`, the place and the piece that takes over. Nothing else of the map moves; the tool says so if somebody or something no longer has room |
| `plots` | pieces put down anywhere when the map is done, breakable things too: `piece`, `at` (its origin, in metres of the map), `takes` (what lies at these spots goes: masses, walls, hedges, single things; the tool says so if there is nothing), `r` (so far round it nothing is strewn by chance). Nothing else moves, neither on the ground nor in the picture: the looks keep what was there before, and `area.py` strews that map first and builds on it then (`tools/artgen/plots.py`). `art.clear` names what chance has put in the way |
| `packs` | in the order of the way, each with `waves` (and `place`, as below) and a `mood`: `awake`, `asleep` and `busy` (see 0.35 and 0.6 as far), `walks` (on a round). `off`: beside the way. `at`: in this place. At most 32 |
| `finds` | how many `chest`, `shrine`, `note`, `gold`, `pot` |
| `lights` | what stands beside the way every 24 m, so that one finds it without a map |
| `strewn` | things that stand around between the places, `n` of each |
| `road` | the main way becomes a road (`kind`, `width`) with pieces of `hedge` on both sides (`off` from its middle, `long`, `gap`: least and most metres) and `fields` more between the fields. No path is ever shut by one. In the looks: `hedges` (`kind`, `shape`) |
| `rows` | between the places everything is planted: `trees` and what is seldom `between` them (`mesh`, `r`, `of`: how often), `under` a tree (nobody bumps into it), `gap` from tree to tree, `lane` from row to row, `block` (each is shifted a little), `off` ways, free around `fights`. Added last: nothing else moves |
| `sturdy`, `helpers` | as in an area |
| `breaks {sets, each}` | what can be broken (`crates/maps/src/breaks.rs`): what stands there anyway and is made of wood, clay or straw becomes breakable, and at each fight heaps (`sets`, by name, in turn) are put down until there are `each` (least, most) things to break within 9 m, rather at walls, never on the way, on a place of an errand, a find, a waystone or where enemies stand. Between two heaps, and between a heap and a wall, there is room for the biggest enemy (1.25 m), or none at all. Comes last, with random numbers of its own: nothing else of a map moves. New things have meshes `br_...` (in act 1 `area.py` puts crooked ones of the same size in their place: `tools/artgen/loose.py`); they are not in the scenery that `area.py` builds, but in its list `breaks`, and what is only strewn makes room for them |
| `calm`, `chaff` | so many legs at the end of the way are left without packs, for a flight; `chaff`: something as wide as that lies on the floor there, and burns |
| `tide`, `flats {wade, deep, dry, bank, sunk, mounds, mound, only}` | the water comes over the whole map (or `only` around some places and between them), but for the `dry` places, a `bank` so wide along the way (but not on the legs `sunk`), and some `mounds` |
| `sluices` with `pool` | a sluice: the shape (metres from the middle of the place) fills while it is shut |
| `topples` | walls that fall, as in an area, with `place` and `by`; in a mirrored place they fall to the other side |
| (`godot/stones/<map>.json`) | many small things that stand close together, as the painter of the picture has put them (props with `mesh`, `at`, `r`): made solid. Two in a row with a narrow gap move together to a couple; whatever still leaves less than 1.25 m, or stands on a path, where one fights, rests, talks or finds something, is left out. For the recipe's own seed only. The graveyard keeps 610 of 913 |
| `people`, `hums` | as in an area, with `place` and `by` (metres from its middle) instead of `at` |
| `events` | as in an area, with `place` instead of `points`, and names of places in `to` (`farm/1`: the second of its places for events) |
| `brook {through, width}` | water all across the map, through places (their pieces bring the ford or the bridge) and points (0 to 1) |
| `sluices` | gates with a `lever`, with `place`; `wall` and `lever.at` in metres from its middle |
| `by` (of a wave of an event) | where they come from, in metres from the middle of the place |
| `posts` (of a pack) | so many posts for Weathercocks around it (`perches` of the area; the looks get a `vane_post` on each) |
| `ground` | the kind that covers all, and that of the trodden ways |

The looks (`godot/assets/areas/<map>.json`) get: `masses` (each hole in the ground: `kind`, `shape`; `rim` is what grows in from the edge of the map), `ground` (`kind`, `shape`, later ones over earlier ones), `paths` (`kind`, `points`, `width`), `seed`, `pieces`.

Bots play it three ways: one who only looks at what is seen on the way, one who goes to every pack, and four. A person is taken to be somewhere in between, 2.6 times as slow: **a guess, since nobody has played any of it**, so the length of a map is always given as a range (the graveyard: 8 to 20 minutes).

`--keep --plain`: writes the files after looking at the ground only, without bots.

`--cost`: only how much of their health each fight costs one alone and each of four (the mean of eight runs), to set `danger` (how hard they hit) and `sturdy` (how much they stand). Longer fights are fairer than harder blows: with `danger` alone the falls grow faster than the losses.

How dangerous it is: the part of their health a bot loses for each pack that overlooks one blow in four (`Bot::lapse` 0.25), at the level of the map. Aim: 10 to 15 % alone, and no single blow beyond the limits in `CONTENT.md`, "How hard one blow may be". (The columns "Lost a pack" and "Each of four" below are from before those limits.) The mean of three runs, since one is much like dice. The tool always counts with the experience of the long campaign (`CONTENT.md`, "Acts"). It also sends bots three levels above the map (there should still be something to do) and two below (possible, but hard: in the graveyard 43 % a pack and 8 falls in three runs).

`road.fields`, `road.skew`: more pieces between the fields, and how far they are turned from square. A pack `at` `abbey/2` is at the third spot of that place. `hazards` with `place`, `by`, `within`: only there. `danger`: as in an area.

**The maps of act 1.** Bots with `lapse` 0.25; hurried: only what is on the way, everywhere: every pack and every side story. Minutes for a person are bots times 2.6, a guess.

| Map, seed | Metres | Hurried, s | Everywhere, s | Lost a pack | Person, min |
| --- | --- | --- | --- | --- | --- |
| `lych_lane` 6 | 152 x 224 | 236 | 385 | 7 % | 10 to 17 |
| `almonry` 1 | 196 x 156 | 180 | 422 | 15 % | 8 to 18 |
| `graveyard` 6 | 208 x 164 | 259 | 565 | 18 % | 11 to 24 |
| `cloister` 2 | 220 x 196 | 225 | 509 | 16 % | 10 to 22 |
| `scriptorium` 4 | 180 x 150 | 223 | 378 | 19 % | 10 to 16 |
| `undercroft` 3 | 196 x 164 | 219 | 406 | 21 % | 9 to 18 |
| `high_table` 1 | 180 x 176 | 248 | 413 | 23 % | 11 to 18 |

**The maps of act 2**, measured in the same way.

| Map, seed | Metres | Hurried, s | Everywhere, s | Lost a pack | Each of four | Person, min |
| --- | --- | --- | --- | --- | --- | --- |
| `drove_road` 6 | 224 x 168 | 226 | 424 | 9 % | 4 % | 10 to 18 |
| `orchards` 4 | 208 x 176 | 218 | 345 | 15 % | 7 % | 9 to 15 |
| `mill_brook` 4 | 220 x 172 | 477 | 519 | 15 % | 3 % | 21 to 22 |
| `rowanfall` 4 | 228 x 188 | 271 | 369 | 19 % | 6 % | 12 to 16 |
| `rookery` 5 | 204 x 188 | 305 | 436 | 18 % | 6 % | 13 to 19 |
| `tithe_barn` 4 | 216 x 188 | 215 | 384 | 22 % | 10 % | 9 to 17 |
| `threshing_hill` 1 | 208 x 184 | 251 | 507 | 21 % | 18 % | 11 to 22 |

**The maps of act 3**, measured in the same way. The tide comes over them; `lightship`, `captains_cabin` and `school` are made by hand.

| Map, seed | Metres | Hurried, s | Everywhere, s | Lost a pack | Each of four | Person, min |
| --- | --- | --- | --- | --- | --- | --- |
| `dunes` 3 | 232 x 192 | 204 | 479 | 11 % | 4 % | 9 to 21 |
| `saltmere` 2 | 228 x 196 | 377 | 722 | 14 % | 3 % | 16 to 31 |
| `salt_pans` 2 | 228 x 196 | 272 | 458 | 18 % | 7 % | 12 to 20 |
| `wreck_field` 3 | 228 x 196 | 504 | 758 | 18 % | 6 % | 22 to 33 |
| `drowned_village` 4 | 228 x 196 | 401 | 610 | 20 % | 3 % | 17 to 26 |
| `sea_wall` 3 | 376 x 124 | 179 | 256 | 21 % | 27 % | 8 to 11 |
| `low_chapel` 2 | 212 x 188 | 262 | 457 | 18 % | 12 % | 11 to 20 |

Act 2: they begin easier than act 1 ends, and climb past it: aimed at 9, 14, 16, 18, 20, 22, 24 %. `rowan_inn` and the side places `root_cellar` and `hollow_elm` are made by hand. The first Rowanfall is a map of the tests now (`crates/sim/tests/data`); a save of version 3 that stood in it, or in the first Saltmere, goes on at the beginning of the Drove Road (`save.rs`, `moved`).

(What is lost a pack is the mean of seven runs; one run differs from the next by several percent.) One after the other (`nobody_leaves_the_levels_of_the_first_act_behind`): about 1700 s hurried and 3200 s everywhere, 75 to 140 minutes for a person; each map is entered at its own level or at most one off. `gatehouse` is made by hand (no enemies). The first cloister is the middle of the new one (piece `abbey`), its court is that of the High Table (`tools/maps/old`).
`lane.rs` keeps what the first minutes promise: two Gaunts in sight at once, no words before the first blow, a full bowl at the first Penitent, short lines. The files of the game have to be what the recipes make (`the_maps_are_made_of_their_recipes`): change the recipe, then `--keep`.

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
| `art` | `courts`, `features`, `windows`, `props`, `lights`, as in the looks of an area; `homes`: [name, x, z, yaw, side] of a crooked house (docs/STYLE.md), whose ground `oldhouses.plan` gives to the piece's `block` |

## Recipes: `godot/recipes/<map>.json`

`courts` in their order: first the main way, then branches (`from`). Each has `tags` or a `piece`, `after` (its way in is shut until these are cleared), `fire`, `event`, `hazards`, `new` (what there is besides a fight) and a `group`: `waves` as in an area, but instead of `at` a
`place` as seen by whoever comes in: `middle`, `far`, `left`, `right`, `near`, `behind`. `ways`: exits to other maps. `moved`: [from, to] of a find that chance has put where nobody gets to (it keeps its number). `secs`: how long a bot alone may take. `tide`, `art`, `passage`: into the files as they are.

The looks get a list `pieces`: which piece lies where (`at`, `mirrored`), so that something can be hung on a piece by its name.

## What it looks at

Ways in and out, gates that one could go round, ground that cannot be reached or where nothing happens, how far it is between fights, the tide (nobody trapped, every fight to be reached at some water), not more than three fights without a rest, something new often enough (`pace.rs`), and bots, alone and four. **What it cannot see: whether it is fun, and whether it looks like something.**
Maps of rooms and passages are trees: they have no round ways.

The ground is laid out in squares of 2 m, and its steps stop feet. What is seen there need not show them: `edges.lay`, called by `cloisters.lay`, puts walls along the edge with its steps rounded off (docs/STYLE.md, "The Cloister"). `tools/maps/gaps.py cloister` names
every wall that stands further in than feet are stopped; after a change of a recipe run `tools/artgen/area.py cloister.json`, and it. The houses of the Cloister stand in `HOUSES` of `cloisters.py`, by metres of the map: if its seed changes, they have to be placed anew.
The Scriptorium is laid in the same way by `stacks.lay`, and its free walls by `stacks.standing`; its rooms are found by the names of their pieces, but `HOLES` and the beams (`OVER`) stand in metres of the map: if its seed changes, they have to be placed anew.
The Graveyard, too (`graves.lay`, `graves.standing`): `HOUSES`, `LEFT` and the chapel stand in metres of the map. `tools/maps/gaps.py graveyard` also names every edge and every solid thing where nothing is seen.
The High Table, too (`hightable.lay`, `hightable.standing`): which free wall is which table is told by where it begins (`DEAD`, `NOTHING`, `UPRIGHT`), and `HOUSES`, `HALLS`, `CORNERS`, `BACK`, `MID` and the keeper's wall stand in metres of the map, too. `gaps.py` looks at it from both sides (`TWICE`).
The Undercroft, too (`undercroft.lay`, `undercroft.standing`): what fills each free wall is told by where it begins (`KINDS`), and `OVER`, `NAVE`, `CORNERS`, `NUDGE`, the choir and the two stairs stand in metres of the map; the kerb round the pool follows the water by itself, but what stands in it does not.
`gaps.py` counts the door of a way out as something that stops one: what stands in it is its frame.
