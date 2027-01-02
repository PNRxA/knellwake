# Content

All of it is in `godot/data/*.json` and is compiled into both the game and the server (`knell_sim::Content`). A mistake is an error
of the tests: unknown fields, unknown keys, places out of reach, attacks nobody can react to. Metres, x to the right, z down the screen; seconds.

`cargo test -p knell-sim --test play -- --nocapture` prints a map of the area and how bots fare in it. Run it after every change.

## foes.json

`id` never changes (it travels). `mind` is a list of habits, `attacks` what it can do; the code knows no kind by name.

| Habit | |
| --- | --- |
| `circle {radius, speed}` | Waits for its turn at this distance, walking around the target (`speed` is a part of its own) |
| `keep {min, max}` | Stays away, and attacks from there |
| `flank {}` | Goes for the back of the target |
| `pack {each, most}` | Faster for each of its kind nearby |
| `burrow {again, speed}` | Goes under the ground when it has not attacked for `again` seconds and comes up beside the target. Not hit down there; a Pouring brings it up |
| `guard {degrees, through}` | Blows from the front do only `through`, unless it attacks or is off balance |
| `tend {behind}` | Stays behind the others |
| `stay {radius}` | Never farther than this from where it began (bosses) |
| `file {gap}` | Goes behind the one of its kind before it, until it is near the target |
| `pose {near, again}` | Stands like a thing of the place (`Act::Posed`) until somebody is as near as `near` or hits it (twice the damage). Poses again when nobody has been near for `again` seconds. When only posing ones are left of a group, they come by themselves |
| `burrow {.., sand: true}` | Only in sand (`flats`): at stone it has to come up and walk |
| `heed {}` | Sees only who moves; attacks nobody who stands still |
| `twin {near}` | Does the target's steps mirrored; attacks only as an answer to a blow from within `near` |
| `pair {apart}` | Two, one on each side of the target, sweep their `net` over it |
| `water {}` | Does not leave the water; on dry ground it lies there |
| `hug {}` | Stays at the walls |
| `feed {radius, most}` | Grows harder with everybody who dies near it; after `most` of them it bursts (its attack that `ends`) |
| `ride {reach}` | Sits on another (`Act::Riding`), who is quicker and heals; can't be hit there |
| `potter {}` | Walks about without any aim |
| `row {}` | Eight in two rows, as in a boat (`crew.rs`): they go one stroke, then the left side does `stroke`, then the right side, each third count all do `ram`. With two off balance, or fewer than five, nobody counts for 6 s |
| `reel {}` | Every half second another way: one in three to its target, the others anywhere |
| `perch {radius, hurt}` | Sits on a post of the area (`perches`; speed 0), looks where the wind blows, and hops to another within `radius` when it has lost the part `hurt` of its health there (`Act::Hopping`, 0.55 s) |
| `runs {}` | Strikes nobody: runs to the next pack within 70 m that is not awake, and raises the alarm there (its attack with `alarm`). Then it only keeps away |

| Attack | |
| --- | --- |
| `strike` | `arc {reach, degrees}`, `dash {length, width}`, `lane {length, width}` (all at once), `blast {radius, at, marks, spread}` (`at`: `{"ahead": m}`, `"target"`, `"around"`), `ring {inner, radius}`, `wave {radius, width}`, `shots {count, degrees, speed, size, reach}`, `aura {radius, heal, haste}`, `call {foe, count, radius, most, places}` (those are its own and end with it; `places`: at the first free one of these), `order {attack}` (its own do this attack now, towards it), `sweep {reach, width, degrees}` (the hand of a clock, over so many degrees while it is active), `water {high}` (calls the tide), `alarm {radius}` (wakes all groups there), `drive {radius}` (frightens those there who have `startles`, away from it), `turn {}` (turns the wind by a quarter, towards the target), `roots {}` (calls the roots of the area that have `again` 0) |
| `range` | From how far it is begun |
| `windup`, `active`, `recover`, `cooldown` | The aim is fixed when `windup` begins. At least 0.25 s |
| `near`, `far` | What it takes of the attention of its target. A player has 5 of `near` and 2 of `far`, and at least 0.25 s between two attacks: that is what keeps 25 enemies fair |
| `firm` | Only a Pouring breaks it off |
| `then` | Goes on into another attack |
| `leaves {radius, secs, damage, slick, fire}` | Danger that stays; a dash leaves it all along its way. `slick`: one slides. `fire`: sets fire to stubble |
| `push` | Metres away from it; negative: towards it |
| `lit` | `true`: only while it burns, `false`: only while it does not |
| `wild` | May miss its aim by so many degrees, to both sides together; announced as it comes |
| `foes` | Hurts its own side as well, so many times as much (all strikes that touch something) |
| `wind` | Flies with the wind, not at somebody; only begun if the target stands where it blows (24 degrees to each side) |
| `ties {length, secs, cuts}` | Whoever is hit hangs on a rope: whoever walks gets no farther than that, a dodge drags the enemy along; so many blows on it cut the rope. `mirror.ties`, `hero.tied` |
| `tied` | Only while somebody hangs on its rope |
| `takes` | The part of their gold whoever is hit loses for now; it lies in the scales (`counts`) |
| `ward` | Only while some of those it has called live (`true`), or none (`false`) |
| `ends` | It is the end of the attacker, too |
| `crash` | A dash into something solid: off balance for so many seconds, armour gone |
| `ploughs`, `trips` | A dash leaves a furrow this wide; crossing an older one it is off balance for so long. One is slow in furrows (0.6); the last 6 stay |
| `wiped` | With `at: "line"` (`marks` places in a row through the target, `spread` apart, one written every 0.2 s): whoever stands at the last one when it is written stops the attack |
| `holds` | Whoever is hit is held fast for so long; a dodge frees |
| `downs` | Throws enemies near it off balance for so long, too |
| `water` | Only at high (`true`) or low water (`false`) |
| `cloud {radius, secs, speed, damage, seeks, flash}` | A cloud goes out from it. It drifts, or follows somebody (`seeks`); `damage` for each breath. With `flash` a flame, a Candler's fire or anything else that burns sets it off: so much damage at once, three times as much to enemies |

`armour` takes 60 % of each blow until it has burst; `poise` is the stagger that throws it off balance (it fades). `phases` make a boss:
`below` (part of health), `lit` (burns from then on), `attacks`, `speed`, `pause`, `armour`, `first`.

Every boss has `fame`, and nobody else: `title` (under the name when it gets up), `cup` (holds one of the seven cups and has the pieces `music/<key>` and `music/<key>_phase2`; the others are lesser bosses with `music/mini_boss`), `fall` (the large and the small line when it falls) and `changes`, one `{ "line", "sound" }` for each phase after the first. Every area has a `line` that stands under its name; for a map from a recipe it is in the recipe. The check of the content refuses whatever lacks one of them.

Health grows with the area's level (14 % each) and the players there (35 % each, bosses 85 %), groups by 30 % each.

### Saint Ebb's Cloister

| Kind | Role | Body | Moves | What to do |
| --- | --- | --- | --- | --- |
| Gaunt | swarm | starved corpse, head in a gibbet cage, club | shambles; faster in a pack; many rise from the ground | Mow them down; step back from the slow overhead fall |
| Mourner | lunger | tall pointed shroud, empty face, sickle | circles wide towards your back, then glides 6.5 m through you | Step aside, hit it while it recovers |
| Penitent | bruiser | rusted plates, split helm, halberd | slow, wide sweeps that blows don't stop | Pouring cracks the armour; stay out of the 150° in front |
| Pallbearer | shield | **new**: broad mourner in black, cloth tied over the mouth, a coffin lid held upright on the left arm, a maul in the right hand | always turns the lid to you, slowly; shoves you with it | Get behind it, or Pouring |
| Candler | shooter, zoner, support | **new**: thin and stooped, blindfolded, tallow running down head and shoulders, a long pole with a burning cage | keeps 5.5 to 10 m away behind the others; throws embers, spills fire, rekindles the wounded | Reach it first |
| The Wheelbearer | boss | huge, iron muzzle, hooks in the hump, a cart wheel | three phases: blows and charges; then it calls gaunts, throws spokes and skulls; then quakes and double stamps | Two Pourings break its armour: 3 s to hit it |

Of the same act, for its other maps (not in any map of the game yet):

| Kind | Role | Moves | What to do |
| --- | --- | --- | --- |
| Novice | fetches others | runs away from you to the next pack, beats its pan for 1.4 s | Catch it, or be ready |
| Delver | source | keeps away, digs from place to place; opens up to three **open graves** that give a Gaunt every few seconds | Stand in a grave for a second, or a Pouring; with the Delver its graves end, the Gaunts stay |
| Scrivener | zoner | walks backwards; writes eight letters in a row across your way, 0.2 s each; 0.4 s after the last all go off | Out to the front or back, or stand where the last one will be |
| Thurifer | presence | slow; a censer goes round him at 3 m, 1.7 s a turn | Close to him it passes overhead |
| Chorister | support, three together | keep away; while all three sing, none of theirs can die | Any blow silences one for 4 s |
| The Heap | mini-boss | bones; its armour is its **arms**, two at first, six at most. Whoever falls within 8 m becomes one; each blow of its own costs one | Kill the others away from it. Without arms it runs for 4.5 s and takes 1.6 times the damage |
| The Choirmaster | mini-boss | on a lectern with wheels, keeps away; the blows of all others land **on his beat**, every 3 s, and only then. Each fourth time he holds his hands up for 2 s | Be elsewhere at the beat. A Pouring while his hands go up: 6 s of silence, and the others turn on each other: each hits the nearest, for 35 % of their health. Hit him while he holds: that beat is silent |

Animation: `act` says what a body does; `Windup` lasts `windup`, `Strike` `active`, `Recover` `recover`; `Rise` 0.9 s, `Change` 1.6 s.

More keys of a kind: `flies` (no walls, no water), `tinder {secs, speed}` (can be set on fire: faster, sets fire to stubble and its like, and that is its end),
`fall {secs, times}` (off balance it lies there for so long and takes so many times the damage),
`startles {attack, hears, fire}` (strikes at nobody; a Pouring within `hears`, a fire within `fire` or somebody who drives it makes it do that attack away from there, over friend and foe),
`leaps` (over railings and water), `swims` (water carries it nowhere, and it is fast there), `strands` (seconds the ebb throws it off balance for, away from stone), `friend` (on the players' side: nobody can hurt it), `thing` (belongs to the place or to somebody; a group is
cleared without it), `stump {..}` (what it leaves instead of dying, and what grows from that again), `last` (an attack it does when it dies), `warded` (blows do only this part while one it has called lives), `gaze {reach, secs, slow, guard, most, bursts}` (whom it sees grows a crust of salt, a layer each `secs`: each makes slower and harder to hurt by this part; the last bursts for this part of their health; water washes it off, out of sight it crumbles: `hero.layers()`, `mirror.gazes`), `aloft` (hangs out of reach while the water is high; a Pouring brings it down for 5 s), `below` (nothing reaches it but when it is off balance), `tires [n, secs]` (after n attacks it lies there), `moves` (at the highest water it goes somewhere else, at most so far from home), `soaks` (seconds it is helpless when water comes to it; it never walks into any), `counts` (the attack it does when its scales are full: with it, `takes` weighs), `net {..}`, `closes` (a hole: no blow hurts it; standing in it for so many seconds or a Pouring ends it), `orbit {radius, size, secs, damage, push}` (goes round it while it is on its feet), `choir` (while so many of these sing in a group, nobody of it dies; a blow silences one for as long as its `fall`). `beat {secs, signs, hushed, part}` (beats time for its group, `beat.rs`: its attacks `signs`, one after the other, each land on a beat, by the clock of the world), `arms {most, first, radius, speed, secs, times}` (its armour is arms; attacks use them with `arms`, negative: gives some, and `needs`). `relic: true` (leaves one for everybody, for certain). `soft` of an attack: while it is announced, blows put off balance so many times as much. `call` with `stalls`: they come out of things of that mesh within 20 m, if there are any (the Choirmaster: `choir_stall`). `call` with `stays`: those called do not end with whoever called them.

### Rowanfall

| Kind | Role | Moves | What to do |
| --- | --- | --- | --- |
| Stookling | swarm | hops in files; lit ones run at you, spread fire and end in a flare | Sweep them; light them among their friends, not beside you |
| Hurdle Ram | lunger | circles wide, then 14 m straight ahead | Stand in front of a wall, a tree or the press and step aside: it breaks open for 2.8 s |
| Gleaner | zoner | on stilts, keeps 3.6-6 m away, drags you in with the rake, sweeps the ring around her | Staggering topples her for 3.2 s; inside the ring is safe |
| Pressman | bruiser | slow, throws casks that leave slippery must | Don't fight on it: one goes on the way one went |
| Rookwife | support, shooter | sends four rooks, calls them home through you | The rooks fall at a blow; all end with her |
| Drover | herdsman | keeps 6 to 12 m away, behind his Straw Cattle | They run away from his whistle, from a fire and from your Pouring, 14 m, over everybody. Don't stand on the other side; pour on theirs |
| Straw Cattle | thing | graze | Harmless until frightened. Nobody has to kill them |
| Weathercock | shooter | sits on a post, hops to another when it is hurt | Its feathers only fly with the wind. Come from where it blows; every 8 s at the earliest it turns the wind towards you |
| Windfall | thing | rolls after you, 14 m from its place at most | It only bumps. Struck, it bursts into wasps that follow for 6 s (a Pouring scatters them). Fire bakes it. Nobody has to kill it |
| Toper | bruiser | reels | Strikes hard, but somewhere, and his friends three times as hard: stand so that they are there |
| Tatterjack | ambusher | stands among the scarecrows | Find the one that is none, and strike first |
| The Reeve | lesser boss | each blow takes a tenth of your gold and lays it into his scales; after four he counts for 3 s, and then comes the Collection: both pans tipped out over the floor | One good blow or a Pouring while he counts, and all of it spills, and a quarter more. If he falls it comes back as well |
| Mother Rook | lesser boss | nearly out of reach while one of the four roots of her tree stands (blows do 3 %); branches fall on marks, a wing pushes, rooks come in fours | Cut the four roots: she lies on the ground for 5 s, and fights as a bird until they grow again after 22 s |
| Salt Saint | zoner | stands, arms open; after the highest water it stands somewhere else | Break its view, or stand in water; the crust also protects, up to the fifth layer |
| Oarsman | pack | eight in two rows, a boat that is not there | Left row, right row, 1.2 s apart: go through on the off beat, or throw two of them off balance |
| Buoyman | shooter | hangs from a cask as high as the water stands, drops weights | Wait for the ebb, or answer with a Pouring: he comes down for 5 s |
| Wrackman | bruiser | shuffles, throws a rope of weed | It has two ends: dodge, and he is dragged; three blows cut it |
| The Harbourmaster | lesser boss | thrusts with his keys, opens sluices where you stand | He never walks into water. Turn a wheel while he stands in a dry pool: helpless for 4.5 s |
| The Eel Father | lesser boss | a wave that bites | After three bites he lies there for 6 s |
| Old Harrow | boss | ploughs 16 m, rears and stamps, swings the harrow; calls stooklings; burns in the end | Lure him over his own furrows: he stumbles for 3 s |

(Against more players a boss has 85 % more health, armour and poise for each, strikes more often, calls more helpers and hits 15 % harder for each: each of four should have as much to do as one alone. `a_boss_grows_with_those_who_come`.)

## hero.json

The same attack format, `damage` being a part of the weapon's power. `chain`: three blows, `skills`: nine to choose from (see "Skills"), `pour`. A blow fills the bowl by `charge_hit`,
a wound by `charge_hurt`; full at 100. `mend`: seconds without a wound, the part of health that then comes back each second, and up to which part (0.35; at a waystone and in areas without groups all of it).

**The flask** (`flask`, rules in `flask.rs`): `draughts` 3, each `heals` 0.4 of one's health in `secs` 1.2; `sip` 0.6 s at the mouth, walking at `walk` 0.6 of one's speed and striking nothing; `pause` 2.5 s between two. `blow` 0.005 of a draught for each
blow that lands (hallowed ground 0.3 of that), `foe` 0.02 for each enemy that falls within reach of its experience. Full at a waystone (3 m, nobody after one) and on waking; not when a friend helps one up. Like health and skills it is decided by each player's own
game at once; the world only tells the friends (`Drink`). What is left is saved (`save.flask`; not there: full), at once with each draught, so leaving the game gives nothing back that the waystone one wakes at would not give.
A pack fills it by about a quarter of a draught. Nothing in tree, relics or things was built on the healing after a fight: leech, Sap, the Borrowed Shroud, the Lantern of the Drowned, the Last Penny, the Reeve's Scale and Jory's Last Button all heal *in* one, and are
worth more than before.

**Helping up**: `lift` seconds for one who kneels beside a friend, `lift_many` times as fast with one, two or three. The world counts (`World::help_up`). Light blows (less than 12 % of one's health) don't stop it; heavy ones, a dodge and walking away do, but what was done stays for `lift_grace` seconds and then goes back as slowly as it came.
In 108 falls in the middle of fights of act 1 (bots, four, middle tier) 80 % got up before, 41 % within ten seconds, and 12 % ended with all four down; now it is 95 %, 73 % and 4 % of 146, after 7 s on the mean instead of 15 (`tests/friends.rs`). A third less damage while kneeling changed nothing in that, so it is not in.

### Skills

`skills` in `hero.json`, the pool: `id` (1 to 9, in saves and messages, never changed), `level`, `text`, `blow` (an attack) and three `ways`, each with `key`, `name`, `text`, `level`, the parts of `blow` that are different (whole parts: a new `own` replaces the old one), and
`effects` as in the tree that hold while it is in a slot. A skill's `key` is the same in all its variants: whatever tree, relics and charms say `of` it holds for each of them. `growth::forged` makes one as somebody has it; `hero.kit.skills` are the four in the slots.
`own` is what only skills can do:

| | |
| --- | --- |
| `again`, `walk`, `held` | Goes on while it is `active`: falls anew each `again` seconds from where one is and points by then, walking at `walk` of one's speed; with `held` no longer than the button |
| `gathers [least, most]` | Falls when the button is let go: so many times as hard, from a tap to all of `active` |
| `trail [every, ahead]` | Leaves its ground ahead meanwhile |
| `counts` | What one hit counts for bowl, flask and leech; a blow is 1. For everything that hits often |
| `stops`, `returns` | Shots: they end in the first one, or come back |
| `follows`, `row`, `later` | Ground that goes along; so many places in a row; comes down so many seconds later |
| `safe`, `back`, `starts`, `ends` | A dash that nothing hits; away from the target; what bursts where it begins and ends (`ends` also for a lid) |
| `hauls` | Draws us to the farthest it touches. (`push` below 0 draws them) |
| `stands {secs, every, reach, damage, many, apart, heals, near, waits, bursts}` | Something that stands there. It strikes nobody who sleeps |
| `guards {answers, nails, heals, lends, idle}` | No blow and no shot gets through while it is `active`; `heals` and `lends` (power, seconds) come with each that is caught; fire on the ground, clouds and nets do. `idle`: the part of the wait if nothing was caught |
| `ribbon {secs, keeps, least, most, radius, passes, ties, trips}` | Tied to whoever is nearest to where one points |

**Learning** is only the level: nothing about it is saved but what was looked at. `save.skills`: `slots` (by id, 0: none), `ways` (the chosen variants, also of skills in no slot), `had` (known whatever the level), `seen`. An empty slot takes the first skill that is free (`Save::fill_slots`).
**Saves up to version 5** had the same four skills from level 1 on: they keep them in their slots, `had` whatever their level is, and know at once what their level gives; that has the mark of new things.
**Changing** (`Hero::put_skill`, `choose_way`): only if `Hero::may_change`, that is `at_ease` and no boss awake in the area. What is new in a slot has no use ready and its whole wait before it; two that change places keep what they have.
**What decides what**: a skill, its hits and its wait are decided by the player's own game like everything of the warden; the world gets `Hit`s. Friends get a `Cast` (which skill and variant, how large, how long, how many, tied to whom; `then`: what comes at its end) and the variant in `PlayerState`, for the picture only.

`cargo test --release -p knell-sim --test balance -- --ignored --nocapture` plays each skill and variant alone, and with three of the usual ones, through maps of act 1 (`RUNS`, `ONLY`, `MAPS`, `HOW`).
Bots who notice slowly and overlook one blow in four, through graveyard, cloister, scriptorium and undercroft, six worlds each: with one of them in the place of the leap (or of its plain self) a map takes from 4 % less to 9 % more time than with the usual four; alone it takes 8 to 32 % more, with none 27 %.
What a bot does badly looks weaker than it is: the lids (a person sees the blow coming), Parting Earth, Full Hand. Below a difference of 10 % in health lost the numbers say nothing.

## loot.json

`bases` (slot, one stat that grows with the level), `rarities` (weight, number of affixes, factor for the base), `affixes`, `relics`. `id`s are in people's saves: never change or
reuse one. Everybody rolls for themselves; `loot` of an enemy is the chance, 1 and more means so many things, the first of them at least hallowed.
Every base falls as often as any other; those with a rule of their own share what the plain ones of their slot have, so that they make nothing else rarer.
A **relic** is an item of the last rarity with a rule of its own (`effects`, see below), from `from_level` on: 14 from the beginning, four more from level 9, in act 2.
A **charm** from level 9 on is a base with a small rule: `text` and `effects` on the base itself. Six of them, of fire and wind. A relic never lies on such a base.

## Acts, and what is in this release

`growth.json`, `acts`: `released` (its areas can be entered; the ways into others are shut, and the boss of the last open area opens the next tier) and `whole` (all of its maps are in the game). Areas and kinds have an `act` (1 if nothing is said). `content.released(act)` tells which figures and sounds have to be there.
**The switch for an act** is its `released` in `growth.json`. While it is `false` each host refuses to let anybody into its areas (`Content::is_open`: ways, waypoints, saves from later, friends, worlds that go on without their host), and its maps are not played by the tests. A gate with `act` stays shut until that act is released; a person with `before` is there only until then. `--acts` and `--draft` of the client work in debug builds only. `tests/release.rs` proves all this, and that a character saved at the end goes on after the switch.
`Content::game()` is this release; `Content::everything()` has all ways open, for tests.

**Experience.** Until act 1 is `whole`, levels come as in the short version (`xp.first`, `grow`). From then on `xp.long` counts: `each` for one level, times what the level makes of enemies, and by how far somebody is above the place: `above` [1, 0.6, 0.25, 0.08, 0.02], `below` 1.25. So one map is about one level, and whoever clears everything
or helps a friend is at most two levels ahead (`nobody_runs_away_from_the_level_of_the_maps`; it counts with the graveyard as the measure of every map until the others are there). **Set `whole` for act 1 in the same commit that puts its maps into the game, never apart**: the four maps of now would leave people at level 5 in front of enemies of level 13.

## growth.json

`tree`: 36 nodes in three branches (`blade`, `bowl`, `rose`), one point for each level after the first. `after`: one of these has to be learned before; empty: a beginning. `at`: column and row in the picture, three columns to a branch.
**There are fewer points than nodes, and that is meant**: about 8 at the end of act 1, about 24 at the end of act 2, all 36 only from level 37 on. Forgetting everything gives all points back for 25 gold each, as before.
The ids 1 to 28 are those of before, where they were. **31 to 42** are the third column of each branch: two nodes for each of the five newer skills, a plain one and one that changes how it is used, and two for a mixed set.
Lower in the tree they are only *added* to `after` of those of before (`nothing_of_before_has_moved`), so whatever somebody had learned can still be learned: no new version of saves. `SAVE_VERSION` stays 8, `PROTOCOL_VERSION` 14.
Whoever plays the newer skills never has to go through a node that is about an old one: lid, sheet, candle and salt are beginnings, and what leads to the ribbon and to the mixed two is about chain, bowl, lid or sheet.

| Node | After | What it does |
| --- | --- | --- |
| 31 Good Oak | | Coffin Lid: two fifths more of what it gives back (blow, nails, slam; health and strength with Shut Fast), a quarter sooner |
| 32 At the Last Knock | 31 | caught in the first 0.34 s: four seconds sooner, and a third stronger for three seconds (not the answer itself). Held up early it is as before |
| 33 Widow's Yard | 2, 3, 32 | Black Ribbon: half as much again (also what the others get), a quarter farther |
| 34 Pulled Bow | 33 | the button once more: it bursts at once, and half the time it had left comes off its wait |
| 35 Wide Linen | | Winding Sheet: a quarter larger, a third harder |
| 36 Both Corners | 35 | two uses, and 4 for the bowl for each it touches |
| 37 Mixed Company | 12, 13, 36 | each of the first four brings the newer five back a second sooner, and the other way round. Nothing with only one kind, and it says so |
| 38 Four Courses | 37, 14, 15 | four different ones in a row: a splash of 4.5 m, and two seconds off all four. One twice begins anew; a stroke over the slot shows which count |
| 39 Tallow to Spare | | Grave Candle: three seconds longer, a third harder |
| 40 Lit at Both Ends | 39 | two uses, a quarter sooner, two at once, and whoever is awake between them burns (0.35 each half second, over at most 10 m) |
| 41 Coarse Salt | | Grave Salt: a fifth farther, a quarter harder |
| 42 Sower's Walk | 41 | one walks at full speed while casting, guarded by a quarter for three seconds |

**Measured** (`cargo test --release -p knell-sim --test balance -- --ignored --nocapture`; `sets_of`, `what_nodes`; `RUNS`, `SETS`, `ONLY`, `MORE`): the slow and careless bots from above on the six maps of act 1 with fights in them, each at its own level, so with 1 to 6 points.
Seconds with somebody after one, for each map, against the best set of before (eight runs of each map; below 4 % the numbers say nothing):

| Set | Points as one has them | Six more |
| --- | --- | --- |
| the first four: rose / rose and blade / blade / bowl | 118 s / +2 / +11 / +15 % | +5 / +11 / 84 s / +8 % |
| lid, sheet, candle, salt: with what there was before / with theirs | +5 / +1 % | +10 / +13 % |
| sheet, candle, salt, ribbon: before / now | +8 / +5 % | +6 / +12 % |
| lid, ribbon, candle, sheet | +5 % | +13 % |
| field, nail, candle, salt | -1 % | +10 % |
| field, ground, sheet, candle | +6 % | +12 % |
| field, leap, lid, ribbon | +12 % | +18 % |

With very many points the general ends of the branches (The Last Word above all) are worth more to everybody than what is about one skill; that was so before.
One skill beside three others, without nodes and with its two, in all four variants: sheet 10 to 14 % less time, candle 9 to 18, salt 7 to 16, ribbon 3 to 17, lid 1 to 7. (The old ones, as a measure: nail 8 to 24, ground 10 to 14; Second Swath alone 12 to 14, Long Stride alone 2 to 14.)
Mixed Company with Four Courses: 8 to 12 %, Four Courses for the first four 3 %. **The lid is what bots play worst**: they seldom hold it up at the right moment, so these numbers say little about 31 and 32, and about 34 with Tied Together.
None of the nine skills and 27 variants was far from the others without nodes (145 to 174 s, the same order as before), so none of their own numbers was changed.

Reduced flash, both kinds of linked candles in a fight (14 s, 1280 x 720 at 30 a second): at most 2.6 % raw, 0.9 % still. `--smoke=solo --crafts=7:0 --nodes=39,40` shows a skill with nodes of the tree.

They also lead on: 32 to 4 and 5, 34 to 8, 36 to 14 and 15, 37 to 17, 38 to 18, 40 to 24 and 25, 42 to 28.
`tiers`: the whole world once more, harder; the next one opens when the last boss falls. `prices`: gold for the smith, forgetting, what things are sold for.

**Bag and stash have no end.** `save.rules` (`SellRule`: `rarities` by number, `slots`, `below` so many levels under one's own, `worse` than what is worn; all of it has to be so) sell what is picked up: `hero.pick(item, free)`, where `free` is false for what one has dropped oneself and for rewards (`ServerMsg::Loot { gift }`). A relic is only meant by a rule that names rarity 4, and what the game does not know by none. Sales, by hand too, are the last 20 in `save.sold`; `save.buy_back(i)` takes one back for what it went for. `tests/bag.rs`.

Nodes and relics have `effects`:

| Effect | |
| --- | --- |
| `stat {stat, value}` | As on items |
| `kit {of, damage, cooldown, time, size, stagger, shots, degrees, charges, lasts, burns, walk, links, unties}` | Changes attacks of the hero by `key` (or `pour`): of a skill in whatever slot and in whatever variant. `lasts` and `burns`: seconds more of the ground it leaves, and what its wounds are multiplied with |
| `when {on, of, chance, every, nth, below, early, turns, do}` | When this happens, that is done. `early`: with `catches`, only if the lid was not up longer. `turns`: only when so many different ones of `of` have come in a row |

`damage` and `size` also hold for what is not the blow itself: the answer of a lid, the flame and the bursting of a candle, all that a ribbon gives. `lasts` also for candle and ribbon. `walk`: at least at this part of one's speed while it goes on. `links`: two sets of candles,
fire between them (`crafts::linked`). `unties`: the button pulls the ribbon open, and this part of the time left comes off the wait. Friends see a linked candle by 128 in `many` of the `Cast`.

`on`: `begins` (the button of a skill), `falls` (a blow comes down), `lands` (it hits somebody), `crits`, `kills`, `dodges`, `evades` (a dodge that saved us), `pours`, `hurt`, `catches` (a lid). `of`: only these attacks; `ground` is hallowed ground.
`do`: `blast`, `shots`, `grow` (hallowed ground), `bloom` (all hallowed ground bursts), `bleed`, `splash` (a little of the bowl), `heal`, `charge` (the bowl), `cool` (cooldowns), `boost`, `spark` (sets fire to stubble).
What a rule does sets off no other rule, except by killing. The tests refuse a node or relic that changes nothing in a fight.

## An area

| | |
| --- | --- |
| `walk`, `block`, `props` | Ground is the union of `walk` without `block` and the bodies of `props`. Shapes: `{"poly": [[x,z],..]}`, `{"circle": [x,z,r]}`, `{"wall": [x1,z1,x2,z2,thickness]}` |
| `water` | Stops feet, but no shots and no eyes. Lies inside of `walk`, without a wall at its edge; fords are gaps in it |
| `patches` | `{"kind": "stubble", "shape"}`: burns in squares of 1 m, each for 3 s, and goes on to its neighbours, faster with the wind. Bare for 40 s afterwards. Lanes between patches stop it. Hurts enemies (5.5 % of their health each half second, bosses not) |
| `waypoints` | Places to come back to; open once somebody has been within 4.5 m. At most 32 |
| `gates` | A wall until the groups in `after` are cleared. At most 32 gates and 32 groups; the order is on the wire |
| `groups` | `zone` (x, z, radius) wakes them; they stand there from 15 m farther. `waves`: the next comes when `left` or fewer are alive. `buried`: under the ground until then. `posed`, `lit`: see above. `rest`: where one wakes after it has been cleared |
| `exits` | To another area, by key. One that does not exist stays shut. `door` (x1, z1, x2, z2, thickness; in a recipe beside `arrive`, on the finished map): solid for everybody at all times, drawn as piers and leaves (`view/ways.rs`); a press before it leads on, or says in one line what is missing (`logic/ways.rs`; words of its own: the text `act1/shut_<area>_<key>`). Every exit of act 1 has one, but for the lift |
| `rails` | Stop feet, but no shots and no eyes, like `water` |
| `tide {low, rise, high, fall}` | Seconds of each. It goes by the clock of the world, plus what was added by those who call the water |
| `flats` | `{shape, without, wade, deep}`: ground the tide comes over. From level `wade` (0 to 1) on one wades (0.66 as fast), from `deep` on one swims (0.4), and a current of 4.6 m/s carries everybody to the nearest shore. Never a wall. `without`: stone that stands out |
| `rafts` | `{shape, floats}`: dry from this level on, whatever is below |
| `roots` | `{key, wall, foe, again}`: a passage that grows shut (never onto a player) and is cut open by killing `foe`; grows again after `again` seconds, or with 0 only when called |
| `flames` | Places where a flame sets off clouds |
| `perches` | Posts to sit on. They stop feet, no shots |
| `gates` with `lever {at, radius, hold, shut, again}` | Open, until somebody has stood at `at` for `hold` seconds: then shut for `shut` seconds, and after `again` more it can be used once more. Whoever stands in it is put beside it. In the mill the bit of the gate in `area.open` says whether the wheel turns |
| `gates` with `pool` | A sluice: it stops nobody; while it is shut (by its `lever`, or by the strike `sluice {}`, which fills the pool at its target) this shape stands under water, and one wades |
| `side` | A side place (`root_cellar`): in the order of the areas it lies before the one it is entered from, has no fire of its own and is no step of the act |
| `events` | `points` with a `radius` have to be full all at the same time: by standing there (`hold` seconds for one; more are faster), or by Pourings (`pour`: the part each fills; a Feast fills it). `keep`: how long a full one stays full. `dry`: only while the ground is. `high`: only while the water is high. `waves` come against it. `loot`, `gold` for everybody there |
| `events`, what they are worth | Each wave of an event gives experience and things once, however often it begins anew; of a `defend` only the first one does. So nobody farms a defence |
| `events`, more | One thing each: `hold` or `pour` (above); `carry {to, secs}` (the thing lies at the first point; full hands, a dodge or a wound drops it, after `secs` it is back there; 0: no hurry); `lead {foe, to, near, ahead}` (a figure with `friend`: goes while somebody is within `near`; `ahead`: it knows the way and waits, else it follows; it cowers from enemies and never dies); `outrun {to, speed, wait, load, fire}` (comes from the first point along the way to `to`; whoever is caught is put 7 m ahead for a tenth of their health; `load`: somebody has to be carried, whoever is nearest has them on their back and cannot strike, and nobody can lose them; `fire`: what comes is a fire, and what can burn so far around its front does); `defend` (seconds; `waves` come again and again; a point that is lost begins anew; each time it was lost it has to be held a fifth less long, down to two fifths, and from the third try on one wave comes after the other); `choose` (so many answers; the host decides) |
| `events`: `story`, `after` | `story`: stays done, is saved with the character (`area/event`), counts in `after` of gates and exits like a group. `after`: what has to be done before: events or groups here, or `area/event`. `fire` (of a `carry`): when it is there it sets fire to what can burn so far around. **None can get stuck:** whatever goes wrong begins again close by. `crates/sim/tests/errands.rs` tries each kind alone, with four, with people coming and going, without the host, and done badly |
| `waves`: `unless` | They do not come if one of these was done, or answered so: `rowanfall/house_1=2` (whoever was fed does not stand in the way at the hill) |
| `finds` | Things that lie around, at most 128: `chest` (things and gold for everybody near), `pot` (breaks at a blow), `gold`, `shrine` (half the health back, a full bowl, 45 s of strength for those within 9 m), `note` (`text`: key of a text). `after` as for gates. Each once |
| `people` | who talks: `who` (figure; of several of the same kind only the nearest is there), `at`, `yaw`, `after`, `until` (groups or events here, or `area/event`; `book=2`: if the second answer was given), `does` (`smith`, `stash`), `says`: `text`, `hint` (what to press), `after`, `fallen` (only after one was struck down here); the last one that is due is said. The world knows nothing of them, so nothing can depend on them |
| `hums` | fill the bowls of all near: `at`, `radius`, `charge` a second (of 100), `until` |
| `topples` | walls that creak and come down once on whoever comes near: `at` (middle of the foot), `turn` (0: to the south, 90: to the east), `many` parts of 2.25 m, `wait` seconds until they fall (0.55 s more until they hit), `near`, `damage` (twice that for enemies). They reach 3.4 m, then lie there and block: gate bits after those of the roots, open while they stand. The content is refused if anything could be cut off by them (`topple.rs`; the picture: `view/topple.rs`) |
| `danger` | how hard enemies and dangers hit here, compared with others of their level (1). It evens out which enemies a map has: many slow strikes hurt less than many quick ones. It is not there for what one wears; the map tool measures it |
| `sturdy` | how much its enemies stand, compared with others of their level (1): so many times the health. From the second act on, those who play have grown faster than their level says |
| `helpers` | kinds that want an answer: against three players or more one of them comes with each wave that has none and no boss |
| `waypoints`, more | `after`: does not burn before. In maps with packs one gets up at the last fire one has been at |
| `events`, more | `gives`: a thing for this slot for certain, besides `loot`. `side`: nobody has to. `options`: the answers of `choose`, as texts. A point with nobody near stays full for its `keep` if no waves come. `name` and `text` may be keys of texts |
| `groups`, more | `side`: nobody has to clear it. `sight`: how far they see before they are awake, as part of what their kind sees. `walks`: places they go round to until they see somebody. `pack`: they gather out of reach first, up to 2.6 s, on two sides and with one or two behind, then come together; one pack in eight calls the nearest one (`ServerMsg::Called`). In all maps no more wake while 12 + 7 for each player are awake; the last pack may go beyond that. `ground`, `new`: for the check of variety only |
| `hazards` | With `cloud` and `vents`: a cloud from one of these places. Else: something that comes down near players in `zone`, `every` so many seconds. Enemies are hurt by it, too. `during`: only while this event runs. `sets_fire`; or `gust {metres, secs}`: wind that pushes everybody in the zone who has nothing solid within 2.6 m on the side it comes from |

### Things that break (`breaks.json`, `crates/sim/src/breaks.rs`)

A prop with `"breaks": "crate"` is a thing of that kind: solid like every prop until it is broken, then in nobody's way. At most 256 in an area. Act 1 only, so far.
**What it is made of says whether it breaks**: wood, clay, straw, cloth and wax do, everywhere in the act; stone and iron hold, but for small gravestones with a crack that one can see.

| Of a kind | |
| --- | --- |
| `blows` | so many it holds. One that throws somebody off balance (`stagger` 12 and more: the third of the chain, most skills), and every blast, ring and wave of an enemy, counts twice; a charge bursts everything |
| `light` | whoever dodges into it bursts it |
| `holds` | how often something is in it, compared with `gold`, `broth` and `thing`; without it: never |
| `does` | `falls`: 0.3 s after the last blow it comes down 1.3 m farther on, the way it was struck, on enemies within 1.25 m (34 at level 1, throws them off balance). Players are never hurt by it. `oil`: is on fire. `hay`: catches fire from what burns beside it. `dark`: its light goes out |

- **Fire** (`fire`): a warning on the floor for 0.6 s, then 2.5 s of flames, 1.5 m round. A player loses 4 health each half second (at level 1, `danger` counts), an enemy 5 % of its own, bosses nothing. The jar of oil shows it before:
  a flame burns at its mouth. `fair.rs` counts such a fire as what is on its way.
- **Who breaks**: blows, skills, shots, bursts of rules and dodges of players; blows, shots, leaps and charges of enemies; what falls from above; the Pouring within 0.6 of its radius, one blow. A shot goes on through what it has broken and
  ends at what still stands.
- **Little is in them**, and for each player their own, whoever broke it and wherever they are in the area. For each thing with `holds` 1: 16 % a little gold (0.9 at level 1, growing as all gold does), 10 % 0.05 to 0.1 of a draught of broth, 0.6 % a thing.
  Measured: everything of 240 crates is some 37 gold and 1.7 draughts; a map has 78 to 249 things, most with less in them. One fight gives more than smashing a whole map.
- **How hard the act is has stayed**: part of their health lost for each pack, mean of eight runs, without them and with them (`knell-maps <map> --cost`): Lych Lane 5 and 5 % alone, 5 and 5 % with four; Almonry 8, 8 and 6, 8; graveyard 13, 15 and 11, 11;
  cloister 13, 12 and 10, 8; scriptorium 11, 12 and 15, 15; undercroft 14, 14 and 11, 14; High Table 18, 19 and 20, 19. (The heaps have moved a little since.)
- Whole again only when the place begins anew: after everybody was down, or in another night. Nothing of it is saved.
- **Never**: what stands beside a waystone, a door, a gate, somebody who talks, a place of an errand, a find. `crates/sim/tests/breaks.rs` looks at all areas for that, and that nobody is shut in or gets stuck, whatever is broken.

Doors should be 3 m wide or more: large enemies have to get through. The Cloister: lychgate (start) - arcade - garth, a square with a
well - down to the round ossuary, where they rise around you - refectory, a hall with columns - up the stair to the cellarer's walk with falling masonry - court of the Wheelbearer.
From the cellarer's walk a gate opens back into the garth.

Rowanfall: orchard with loose rows of rowans (windfall, scarecrows) - the brook with two fords - the stubble field, three patches with bare lanes between them - south of it the cider yard, which a lane
also joins to the orchard - the threshing floor in the north, open when stubble field and cider yard are cleared.
`many_worlds_and_all_tiers` in `crates/sim/tests/play.rs` plays 30 worlds and all tiers; run it after changes of balance.

# Saltmere (area 3)

**Place.** Tidal flats before sunrise: pale pink sky in mirror water, mist, black causeway stones, rotten groynes, a drowned chapel. **The tide is the area.** It follows the clock of the world, so
everybody sees the same water: about 34 s low, 12 s rising, 34 s high, 12 s falling, and the line of foam shows the turn 6 s before. Low: the flats are bare sand and lead everywhere.
High: only causeways and islands are dry, shallows slow you to two thirds, and in deep water a current carries you to the nearest shore. It hurts nobody and shuts nobody in. Rafts that lie in the
channels at low tide float at high tide: so every state of the water shuts one way and opens another.

| Name | Silhouette | Movement | Tactic | What the player learns |
| --- | --- | --- | --- | --- |
| **Cockler** | bent double under a basket of shells, rake for a hand | in the sand it is only a moving ripple; on stone it must walk | many come up around you, but only out of sand | Choose the ground: fight on the causeway |
| **Creelman** | broad back stacked with wicker eel traps, wide flat hat | retreats, always along the way you want to go | sets **creels**; whoever steps near one is held fast for a moment (a dodge frees) | Break the traps; don't chase through them |
| **Netmender** | two gaunt women with a dripping net between them | always a pair, one on each side of you | the net between them slows and cuts whatever it sweeps over | Go round the end, and kill one: the other is helpless for a while |
| **Grey Angler** | a man-high heron in a priest's stole, on one leg | stands still for long, then one long stalking step | sees only what **moves**: a very hard, very quick thrust at walkers | Standing still is an answer, too |
| **Shallow Twin** | your own outline in wet glass, upside-down hood | does your steps mirrored: you go left, it goes right | does nothing by itself; **answers** each of your blows with one of its own | Steer it with your feet; strike, then step |
| **Strandling** | long drowned swimmer, hair like weed, no legs to speak of | fast and nearly unseen in water; lies gasping on dry ground | drags at the feet at every shore while the water is high | Time is a weapon: wait for the ebb |

**The Tidewife** (boss): three men tall, ribs of a ship under a skirt of nets, a ship's copper where the head should be, its lid half open, an anchor on a chain. The chapel floor is a basin with four stone islands. **She calls
the water.** Low: she wades heavily, swings the anchor, and drags it back through the line it has drawn. High: she dives and circles the islands, throws up spouts under your feet and sends a wave across
that one meets on another island or with a dodge. When the ebb takes her by surprise she lies stranded: that is the time to hit her. Each phase the water changes faster; in the last one it no longer goes quite away.

**Way through** (the groups in `saltmere.json`): landing - causeway - saltern; quay to the east; the sands between them, which only the ebb leaves dry, with a sandbank and a boat; the nave of the chapel - its gate opens when saltern, quay
and nave are cleared - the basin. The sands need not be cleared for the gate.

**Things** (new meshes): `causeway_stone`, `groyne`, `raft` (3 x 6 m), `mooring_post`, `boat_wreck`, `chapel_pillar`, `tide_bowl` (each flood fills it), `eel_rack`, `salt_pan`, `lamp_post`, `creel` (is an enemy that stands still).

# The Vetch Glasshouse (area 4)

**Place.** Humid green under broken panes, sun in bars, iron ribs. Narrow halls, and galleries with a railing: one sees and shoots across, but has to go round. **Spores** drift through the halls as
clouds: breathing them hurts. The Pouring blows them away; fire burns them off with a flash that hurts whoever is in them, enemies too. **Roots** grow across passages (announced, never onto anybody) and
are cut open like an enemy.

| Name | Silhouette | Movement | Tactic | What the player learns |
| --- | --- | --- | --- | --- |
| **Boxhound** | clipped hedge in the shape of a hound, one ear cut wrong | trots in wide rings, jumps railings | falls to a **stump** and grows again in 5 s | Finish what you start |
| **Trellis-Crawler** | ivy with too many hands, flat like a cloth | only ever along walls, fast, round every corner | whips straight out from its wall | The middle of the room is safe |
| **Pitcher Monk** | a swaying pitcher plant with a cowl for a lid | hardly moves, leans | drinks everybody who dies near it, grows harder and wider, and at the fifth it bursts | Where somebody dies matters: draw them away |
| **Skepbearer** | beekeeper with a straw hive for a head | strolls, never hurries | its bees are a cloud that **follows** you, slowly and without end | Keep moving in rings; the Pouring scatters them |
| **Shriekroot** | a swaddled root child with a black mouth | potters about aimlessly | harmless, but its **death** is a scream that throws down everybody near, friend and foe | A weapon, if you choose the place |
| **Graftling** | a pale thing like a hand with a knife for a thumb | rides on the back of another and leaps to the next when that one falls | whom it rides is quicker and mends; it can't be hit there | Watch who is quick: strike the rider while it is on the ground |

**Mother Vetch** (boss): a vast trunk rooted in the middle of the round palm house, a crown of tendrils, a child's face in the bark. **She never moves; the fight is about space.** One long arm goes round like the
hand of a clock and one goes with it. Three **heartroots** at the rim keep her from harm: while one lives, blows hardly mark her, so one leaves the middle to come back to it. Then her roots part the hall
into sectors that have to be cut open while spores fill them; in the end the ground itself flowers in rings, inside and outside by turns, and one moves with it.

**Way through**: door - seedling hall (two rows of planters) - ferns to the west with a gallery, or by the side door to the tank room - vines, which both lead to - the palm house, open when ferns, tank and vines are cleared.

**Things** (new meshes): `iron_column`, `planter`, `palm_tub`, `glass_table`, `watering_tank`, `spore_pod`, `railing_iron`, `root_wall` (is an enemy: 0 to 1 grown), `heartroot`, `stump_box`, `skep`.

# The Cinder Kilns (area 5, design)

Key `kilns`, level 17, exit from the Glasshouse. Nothing of this is in the data yet; numbers are where to begin.

**Place.** The kilns where the seven cups were fired, and the bricks of half the vale. Black brick, ember orange from below, ash falling like slow snow, sky the colour of a bruise. Three round kilns, each with a ring gallery around it, joined by
narrow brick bridges over the clay pit. **The floor is the area.** Between the brick ribs lies **crust**: slag that has skinned over the embers. It carries whoever keeps moving. Whoever stands on one plate (3 m) for 1.6 s
in all sees it glow, hears it tick, and 0.9 s later it breaks. Falling costs a tenth of one's health and puts one back on the nearest brick; nobody is stuck and nobody dies of the fall. Enemies break it too and fall for good, unless they are light. A plate is whole again after
18 s. Brick (dark, with a raised edge) always carries, and there is a way over brick alone to everywhere. Second hazard: **kiln doors** breathe out in turn (`every` 14 s, cone of 9 m, announced 1.4 s by a rising glow and by ash drawn *towards* the door).

| Name, key | Silhouette | Movement | Tactic | What the player learns |
| --- | --- | --- | --- | --- |
| **Clinker** `clinker` | squat lump of fused slag with two thick arms, no head; glowing cracks when hot | hot: a fast rolling waddle; cold: one grinding step a second | goes **hot** (4 s) and **cold** (3 s) by turns; hot it takes full damage and one and a half times the push, cold a fifth of it, but then it hits hardest | Strike while the iron is hot, walk while it is cold |
| **Bellowsman** `bellowsman` | wide man bent under a leather lung as big as himself, brass nozzle for a mouth | side steps, always so that crust or an edge lies behind you | draws a long breath (pulls you 3 m), then blows (pushes 6 m in a cone); no wound at all. Its breath heats every Clinker in it | Where you stand matters more than what hits you; stand before a wall |
| **Emberfoot** `emberfoot` | a pair of small burning shoes and a wisp of child above them, often six in a row | walks **exactly the way you walked**, 2.5 s behind, wherever that led; no pathfinding of its own | burns what it touches. Where your trail crosses itself they run into each other and go out | Your own way is a weapon: draw loops |
| **Hodman** `hodman` | tall, a hod of bricks over the shoulder, trowel, apron stiff with mortar | walks a wide arc, putting down a course of wall behind himself | **builds**: low walls (2.4 m, stop feet and shots, three at most) that shut you in with the others. A blow takes a wall down slowly, a Pouring throws it over onto whoever stands behind it | Break out early, or let him build and then pour |
| **Temperer** `temperer` | smith in seven aprons of scale, face behind a quenching mask; his plates show the colour of what they know | strides straight on, never fast, never stops | is **tempered** against whatever hit him last: the same blow, skill or Pouring twice running does nothing but clank. Any other does all | Use everything you have |
| **Fusekeeper** `fusekeeper` | thin, crouching, a reel of fuse for a belly, a spark held in tongs | keeps 8 to 12 m away and circles, paying out fuse | sets a **keg** near you and lights a fuse 9 m long (the spark runs 3 m/s). Whoever walks across the fuse, or strikes it, puts it out; the keg goes off among friend and foe | Look at the floor; cut it, or lead them to the keg |

| Attacks | |
| --- | --- |
| Clinker | `slap` (hot; arc 1.8 m, 100 degrees, 0.6 s), `drop` (cold; falls forward: lane 2.6 x 1.4 m, 1.1 s, heavy). `quench`: turns cold, a puff of steam, no wound |
| Bellowsman | `draw` (cone 7 m, 60 degrees, 1.0 s, pulls), then `blow` (cone 8 m, 60 degrees, 0.5 s after it, pushes); `nozzle` (arc 1.6 m, 0.6 s) when somebody is close |
| Emberfoot | no windup: its trail is the announcement, drawn as small scorched prints ahead of it. Touch: a small wound every 0.5 s; one good blow ends it |
| Hodman | `course` (wall, 1.0 s, marked on the floor), `trowel` (arc 1.9 m, 0.65 s), `brick` (one slow lob, circle 1.2 m, 1.0 s) |
| Temperer | `hammer` (circle 1.7 m ahead, 0.9 s), `anvil` (ring of 3.2 m, 1.2 s, when surrounded) |
| Fusekeeper | `keg` (blast 3.4 m when the spark arrives, 3 s or longer), `flick` (one spark, 8 m/s, 0.7 s) |

**The Stoker** (`stoker`, boss; the fifth cup hangs in his door, white-hot): four metres of soot and muscle, arms to the ground, **his belly is a furnace with an iron door**, a coal shovel like a boat. Round kiln floor, 13 m: a hub and a rim of brick, crust between them, four **dampers** (iron wheels) on the
rim, a coal heap in the north. **The fight is about how he is fed.** His heat is a gauge that everybody sees (the glow of his ribs, and the bar under his health). It falls by itself, and he goes to the heap to eat. *Cold*: slow, armoured, hits like a wall. *Hot*: quick, throws, but
his armour is soft. *Overfed*: the door bursts open, he kneels 5 s and takes twice the damage, and the room is hot. Turning a damper (2 s of standing there, or one Pouring) sends heat to him or takes it from him: so the players set the pace, and a good group feeds him on purpose.
- *First* (all): `shovel` (arc 4.5 m, 130 degrees, 1.0 s), `stoke` (eats: heat up, 1.6 s, can be broken off by a Pouring), `rake_out` (embers in a lane of 12 m that stay 4 s, 1.1 s).
- *Second* (from 65 %): eats Clinkers whom he calls, one bite much heat; `slab` (tears up a plate and throws it: circle 2.6 m, 1.2 s; the hole stays 18 s); `chimney` (all four kiln doors one after another, the order shown by their glow).
- *Third* (from 30 %): never quite cold again; `run` (dash of 11 m across the crust, which breaks behind him 0.8 s later); the rim is whole, the middle comes and goes. Never more than half of the crust is open at once.

**Event** `last_firing`, *The Last Firing*: in the second kiln stands a small cup, half fired. It needs an even heat for 25 s: two bellows, 9 m apart, each raises its side, and both have to stay between two marks. Alone: run between them, the marks are wide enough. Together: one each. Clinkers come to the warmth.

**Way through**: `yard` (clay carts, first crust with much brick) - `first_kiln` (ring gallery, Emberfeet) - bridge - `drying_lofts` (narrow lanes between racks of bricks, Hodmen) and `second_kiln` (kiln doors, the event), either first - `clay_pit` (wide, mostly crust, Fusekeepers) - `stoker_floor`, open when lofts, second kiln and pit are cleared.

**Things** (new meshes): `brick_rack`, `clay_cart`, `kiln_dome` (background, 9 m), `kiln_door` (0 to 1 open), `crust_plate` (whole, ticking, broken), `iron_bridge_rail`, `damper_wheel`, `coal_heap`, `keg`, `fuse` (a strip on the floor), `brick_wall_low` (0 to 1 built; falling), `cup_half_fired`, `bellows_stand`, `chimney_stub`.
**Sound.** Bed: a low furnace breath in D that swells before a door opens, ticking crust, ash. Telegraph bands: Clinker a stony crack at 500 Hz, Bellowsman an indrawn wheeze (noise, 1 to 3 kHz), Hodman a trowel's scrape at 4 kHz, Temperer an anvil at 1.2 kHz, Fusekeeper a hiss above 6 kHz, the Stoker a grate's groan below 400 Hz. A blow that a Temperer
knows sounds like a dull ting: one has to *hear* that it did nothing. Music: `kilns_explore` 66 BPM, `kilns_combat` 132 BPM, D phrygian, hammers on iron; `stoker` 126 BPM.

# Hartsnow Pass (area 6, design)

Key `hartsnow`, level 21, exit from the Kilns.

**Place.** The road over the mountain by which the dead were once carried down to Orrow Vale. White glare and blue shadow; wayside shrines up to the roof in snow, cairns with red rags, a hut, a frozen tarn. **The whiteout is the area.** Every 55 s, by the clock of the world, the horn of the wind sounds; 6 s later the snow closes for 16 s. Then one sees **5 m**; beyond that nothing but what glows,
and the tracks in the snow, which stay 12 s. Never a blow out of the white: every mark on the floor is drawn through it, and an enemy that has never been in sight begins nothing. Fires hold it off: 8 m of clear air around a burning **brazier**; and a Pouring tears a hole of 10 m into it for 4 s. Second hazard: **thin ice** (dark blue; the thick is white): one slides on all ice, and thin ice breaks where a
heavy blow or somebody big comes down. The hole is cold water: one is carried to its edge in a second and walks 0.7 as fast for 3 s. It freezes again in 14 s.

| Name, key | Silhouette | Movement | Tactic | What the player learns |
| --- | --- | --- | --- | --- |
| **Roped Pilgrim** `roped_pilgrim` | hooded, a bundle on the back, **a rope to the next**; always four in a line | the four move as one string: the first leads, the rest swing out behind like a whip | whatever pushes one pulls all; a dead one is an anchor the others have to drag. The last one swings in with a hook | Choose whom you kill: the middle one ties them down, the first one leaves them blind. Into the water with one, and all go |
| **Lantern Widow** `lantern_widow` | very tall, bent, a lantern on a long pole hanging before a face that is only a shawl | in clear air she is far off and only walks away; in the white she comes to 7 m and waits | her light looks like a brazier or the glow in a friend's bowl. Whoever comes within 2 m of it is wound into the shawl (held 1.2 s, a dodge frees) and struck | True lights stand still; **hers sways**. (Never only by colour) |
| **Hallooer** `hallooer` | broad old man on a ledge with an alphorn twice his length | never leaves his ledge; one gets up there by a side path, or shoots | calls down **snow slides**: a lane of 5 m right across the ground, marked 2.2 s, sweeps everybody 9 m along, friend and foe, and lies there as a drift one has to wade | Read the slope; stand so that it takes the others |
| **Skater** `skater` | long legs, one blade for a foot, arms on the back, head low; a scarf of ice | only on ice, on great smooth curves, very fast; cannot stop | does not aim at you: it **cuts a ring** around you. When the ring closes, all inside breaks and sinks | Leave the ring before it closes, or stand in its way: a blow from the front throws it |
| **Rimeling** `rimeling` | a snowball with fingers, ten or more | hops, scatters when one runs at it, comes back | strikes nobody. **Clings**: each one on you slows by 8 % (at most five); at five one freezes for 1 s. A dodge shakes off all, fire melts them | Small things add up; don't waste your dodge |
| **Hearthless** `hearthless` | naked, grey, hollow belly, hands spread before it as if to warm them | walks past you, straight to the nearest **fire** | cares for no player: it *eats fires*. While it warms itself (3 s) it can be struck freely; a brazier it has eaten is dark until somebody holds a burning one's flame to it | Not every enemy is after you; guard what you need |

| Attacks | |
| --- | --- |
| Roped Pilgrim | `hook` (arc 2.0 m, 0.7 s), `crack` (the string swings: a sweep of 6 m and 120 degrees in 0.8 s, windup 1.1 s; not with fewer than three) |
| Lantern Widow | `wind_in` (circle 2 m around the lantern, 0.8 s, holds), `pole` (lane 4.5 x 0.8 m, 0.8 s) |
| Hallooer | `slide` (lane 5 m wide, 2.2 s), `breath` (cone 4 m, 0.7 s, pushes; only on his ledge) |
| Skater | `ring` (radius 3.5 m in 2.6 s; the cut shows behind it as a bright line, the rest of the circle as dots), `pass` (dash 10 m, 0.8 s) |
| Rimeling | `leap` (0.6 s, 2 m, no wound, clings) |
| Hearthless | `swat` (ring of 1.8 m, 0.7 s, only if struck while it warms itself) |

**The Ninth Hart** (`ninth_hart`, boss; the sixth cup is frozen in its throat): white, three metres at the shoulder, thin as in the last month of winter, **antlers of ice with nine tines**, a drinking horn where the throat should be. Eight harts drew the winter sledge that brought the dead over the pass to their last meal; the ninth was the one that walked beside them. The frozen tarn, 15 m, thick ice at the rim
and around three standing stones, thin in patches between; two braziers. **The fight is about finding it.** It has nine tines, and they are its armour: each time it is brought down one breaks.
- *First* (all, clear air): `sweep` (antlers, arc 4 m, 160 degrees, 0.95 s), `toss` (circle 1.6 m ahead, 0.8 s, throws 5 m), `gallop` (dash 18 m, 1.2 s, breaks thin ice behind itself). Lured over ice it has broken before, it goes in and lies 4 s.
- *Second* (from 66 %): it lowers its head and the white closes. **Nine harts** walk around you. Eight are snow: their blows are drawn paler, do nothing but push, and **leave no tracks**. Strike the true one and all fall apart; strike a wrong one and it bursts into Rimelings. A Pouring shows for a moment who casts a shadow.
- *Third* (from 33 %): white and clear by turns; its gallops leave floes, `stamp` (wave 14 m wide in reach, 1.3 s) tips them, and it calls through the horn in its throat: `lament` (three rings around it, one after another, 0.7 s apart, the middle stays free). It eats fire, too: whoever keeps one brazier alight keeps one place where it can be seen.

**Event** `cold_watch`, *The Cold Watch*: three beacons on the pass want lighting. The flame has to be **carried** from the hut in a bowl, and goes out if its bearer dodges, falls or is struck; the wind slows them. Alone: by the sheltered way behind the shrines, when the air is clear. Together: one carries, the others keep the way. Each lit beacon stays lit and holds off the white for good.

**Way through**: `hut` (fire, the flame bowl) - `lower_road` (Roped Pilgrims, first white) - `shrines` (narrow, Lantern Widows) - `ledges` (a wide slope under two Hallooers) and `tarn_shore` (first ice, Skaters), either first - `cairn_field` (braziers, Hearthless) - `tarn`, open when ledges, shore and cairns are cleared.

**Things** (new meshes): `wayside_shrine`, `cairn_rag`, `snow_hut`, `brazier_iron` (lit, dark), `beacon`, `flame_bowl` (carried), `sledge_wreck`, `standing_stone`, `snow_drift` (0 to 1), `icicle_row`, `ice_plate` (thick, thin, broken), `rope` (between two figures), `prayer_flags`, `alphorn_ledge`.
**Sound.** Bed: wind; in the white it drops to a muffled hush, one's own breath and steps, so that the ear feels closed in. The horn before it: A2, 3 s. Telegraph bands: Pilgrims a rope's creak at 700 Hz, Widow a lantern's squeak at 3 kHz, Hallooer the alphorn D3 to A3, Skater a singing blade at 5 kHz, Rimelings a dry crunch, Hearthless no telegraph but an indrawn shiver; the Hart a
horn with ice in it under a stag's roar below 900 Hz. Music: `hartsnow_explore` 60 BPM, almost nothing, open fifths; `hartsnow_combat` 120 BPM, D dorian, low strings; `ninth_hart` 138 BPM.

# The Underhall (area 7, design)

Key `underhall`, level 25, exit from the Pass, behind the tarn: the hole in the ice is a stair.

**Place.** Under each of the seven tables lies its shadow, and here all seven have grown together: a dining hall that hangs **upside down** under the world, one floor below the other into a violet nothing, laid in gold for everybody who ever died here. One walks on the undersides of the floors, between tables that nobody can reach; stars below. **The Stroke is the area.** The hall is driven like a spit, by a clockwork as large as a house: every 12 s it lets go one tooth, and four lamps in the floor count the last 4 s before it. At each stroke the **turning floors** (discs with bridges)
go round by a quarter, 1.5 s, carrying whoever stands on them; the bridges then lead elsewhere. Nobody is crushed or thrown down: rails rise while it turns. Which way the next stroke turns is on the lamps: they light up in that direction. This last area **turns earlier lessons upside down**: whoever plays by habit does the wrong thing.

| Name, key | Silhouette | Movement | Tactic | Which lesson it turns round |
| --- | --- | --- | --- | --- |
| **Averted** `averted` | thin, hands before its face, its back always bent away; a dozen at once | **flees from your gaze** (60 degrees where you aim), rushes in from where you don't look, at double speed | claws at backs. Seen, it cowers and takes twice the damage | *The Gaunts came at you.* These you must look at: turn, stand back to back |
| **Starveling** `starveling` | a guest with a sack over the head, all ribs, and an empty bowl held out | follows your bowl by its smell, the fuller the surer; else stands and waits to be served | **a Pouring within 7 m of it is swallowed**, and its own bowl fills with it: its next blow is your wave, against you. Without that it is weak | *The Pouring answers everything.* Here one keeps the bowl full |
| **Counterweight** `counterweight` | two hulking figures on the ends of one chain that runs up into the dark over a wheel | one down on the floor and slow, the other hanging 3 m up; whenever the lower is hurt it rises and the other comes down | **what one loses the other gains**, half of it. Only if both are below a fifth of their health do they fall, together | *Finish what you start.* Here one has to keep the balance |
| **Belated** `belated` | a warden's outline in tarnished gold, blurred like a figure that moved in a photograph | walks where you were **4 s ago**, does what you did there | your own blows and skills, late, against you. It has no other | *The Twin answered at once.* This one plans with you: strike where you will not be in 4 s |
| **Confessor** `confessor` | huge, folded in a cope of iron leaves like a closed flower; a lit candle inside | glides slowly, closed; opens only to strike | can be hurt **only while it strikes**: from the beginning of its windup until 0.5 s after the blow | *Step back from a windup.* Here one steps in |
| **Winder** `winder` | long-armed, walks on its hands, with feet on a crank | sits on the axle of a turning floor and never leaves it | winds the floor **between** the strokes, and brings you to where the others wait. Walking against it, or a second player on the counter-crank, stops it; stopped, its spring breaks and it lies there | *The place was yours to choose.* Here it moves under you |

| Attacks | |
| --- | --- |
| Averted | `claw` (arc 1.4 m, 0.5 s, only from outside your gaze; heard before: a quick breath) |
| Starveling | `nod` (arc 1.8 m, 0.8 s, weak), `stolen_supper` (ring of 6 m, 1.2 s, with your own sound backwards) |
| Counterweight | `drop` (the upper one comes down: circle 2.4 m, 1.2 s), `chain` (sweep of 5 m, 200 degrees in 1.4 s, 1.0 s) |
| Belated | your chain and skills with a windup of at least 0.6 s, at a third of your power, never more than two on the way at once |
| Confessor | `absolve` (cone 5 m, 70 degrees, 1.1 s), `kneel` (ring of 3 m, 1.3 s), `leaves` (eight blades around, 7 m/s, 1.0 s) |
| Winder | `wind` (the floor turns 60 degrees in 2 s, lamps show it 1 s before), `kick` (ring of 2 m, 0.7 s) |

**The Cupbearer** (`cupbearer`, last boss): a warden like you, hood, wooden bowl, **a red cloak that has gone grey**, seven empty hooks at the belt where the cups hung. Not large: a head taller than you, and that is all. The lowest floor: a disc of 14 m over the void, the seven great tables hanging around it upside down, bare, their cloths falling *upwards*. **The fight is a conversation.** Whatever they pour can be
**answered**: a Pouring within 0.5 s of theirs (the ring on the floor closes on the moment) turns it back and throws them off balance for 4 s. A bowl emptied at any other time gives them strength. Wounds they get fill your bowl faster than usual, so there is an answer about every 15 s; two wardens can take turns, and a Feast as an answer counts twice.
- *First* (all): `offer` (a wave of 13 m, 1.4 s, to be answered or dodged), `cup` (chain of three: arc 2.4 m, 0.7 / 0.5 / 0.8 s), `step` (is somewhere else at the next stroke; the lamps show where).
- *Second* (from 70 %), *the seven courses*: at each stroke one of the great tables lights up, and the rule of whoever kept its cup holds until the next: **1** a wheel rolls along the rim; **2** furrows that trip *them*; **3** water to the knee, falling; **4** two roots part the floor; **5** the middle is crust; **6** the white closes to 6 m; **7** nothing but the Cupbearer, quick. On the table that comes next a first candle
  burns already. Nothing new, and all of it to be used against them.
- *Third* (from 25 %): they let the bowl fall, and **all sound goes**: music, blows, steps, the clockwork; only the marks on the floor and the lamps remain. They fight with bare hands and what they know: `cup` without a pause, `last_orders` (three waves, one from each side and one from the middle, 0.9 s apart). There is nothing to answer in the silence, so the bowl in your own hand fills by itself, slowly: when it is full,
  pour. That Pouring is the first sound, and it ends the fight.

**Event** `eighth_place`, *The Eighth Place*: seven places are kept around the third floor, each with a plate turned down, and an eighth in the middle that nobody was ever asked to. Four of them are called, one after the other, each by its lamp and a knock on its table; turn the plates up in that order, 2 s each at most, three times, longer each time. Alone: remember. Together: share them out. Whoever is wrong is shown it again and has the Averted at the door. The floors go on turning meanwhile.

**Way through**: `stair` (one sees the whole hall upside down) - `first_floor` (one turning disc, Averted) - `plate_loft` (Starvelings) and `gallery_of_shadows` (Belated, alone at first), either first - `third_floor` (three discs, Winders, the event) - `counting_room` (Confessor, Counterweight; the great clockwork) - `head_of_the_table`, open when loft, gallery and counting room are cleared.

**Things** (new meshes): `table_hanging` (upside down, seven kinds, bare to laid 0 to 1), `plate_turned` (down, up), `chain_wheel`, `turning_floor` (disc, 6 and 9 m), `floor_lamp` (off, on, direction), `clockwork_wall` (background, moving), `rail_rising` (0 to 1), `crank`, `iron_leaves` (the Confessor's, 0 to 1 open), `hanging_stair`, `shadow_hall` (background), `star_below` (background).
**Sound.** Bed: no wind; the hum of the hall, D1 with its fifth, and the ticking of the last 4 s, one tick a second, the stroke itself a knock of wood on wood on D2. Telegraph bands: Averted a quick breath at 4 kHz, Starveling a cloth-dull knock on an empty bowl at 300 Hz, Counterweight chain links at 2 kHz, Belated your own sounds, reversed, Confessor iron leaves opening at 900 Hz, Winder a ratchet at 1.5 kHz; the Cupbearer a thumb round the rim of a bowl, a semitone too low, that is in
tune again when it has been answered. Music: `underhall_explore` 60 BPM (three bars of four are exactly one stroke of 12 s), `underhall_combat` 120 BPM, `cupbearer` 120 BPM on the same bars; in the third phase none at all.

# The ending (design)

**What was wrong.** The supper never fed the dead. It kept them quiet: a cup each evening that nobody explained, and they lay under Orrow Vale, awake and polite, with all they had wanted to say. The Cupbearer was a warden, the first of them who sat down and listened, and cleared the tables so that the dead would say it. Then they got up; and each cup, lying where it had been thrown, drew somebody to itself who grew around it and could not be filled: the Wheelbearer's hub, Old Harrow's breast, the Tidewife's copper,
Mother Vetch's face, the Stoker's door, the Hart's throat. The seventh the Cupbearer did not throw. It broke, and a piece of it is what closes the crack in the bowl at your belt. That is why the bowl takes in what no cup could, and why it can stand on the seventh table now: it has been listening at every blow.
This is told in few lines and without a speech: by one sentence under the name of each area, by what bosses drop (`cup_1` to `cup_6`, shown at the belt of the figure), and by what the Cupbearer says between the phases, three lines in all: *"Do you know what they were given?"* / *"I cleared the table so they would say it."* / *"Then lay it better than I did."*

**The last supper laid** (about 70 s, can be broken off after 5 s; the player plays it, it is no film). The Cupbearer kneels and holds out a folded cloth. The seven tables turn over and stand the right way up. Each cup goes to its table, in the order in which they were won, and at each lamp whoever plays fills it with a Pouring: seven Pourings, each with the picture of its area above the hall for a moment, its enemies standing still and looking up; they sit down, the living who were met there sit down
beside them, and when they have eaten, the dead lie down. A Pouring that comes late is simply late; nobody can fail here. Friends share the seven; one after another is as good as all together. On the seventh table stands one's own bowl, and it is not cracked any more: this time the warden eats, too. Then it is quiet, and it stays quiet: morning over the Cloister, the first daylight of the game. The plates are empty, and nobody is at the window. The Cupbearer is not there. The grey cloak hangs on the lychgate, and is ours (a cloak colour, `look`). Names of those who played, the time, then the credits over the morning; then back to the Cloister, by day, without
enemies, until somebody lays the wayside table at the lychgate.

**What the tiers mean.** One last supper lays one night to rest. The vale has buried its dead for a thousand years, in layers, and under those who sleep now lie older ones, who were kept quiet for longer and are hungrier. Laying the table at the lychgate goes down one layer: **it is the same vale, one night deeper.** So the tiers keep their names: *The Silence* (this story), *The Second Night*, *The Third Night*, *Dead of Night*, and *The Eighth Cup*: the one that stands at the eighth place in the
Underhall, that nobody has fired and nobody was ever asked to drink from.
- `TierOpen` comes from the Cupbearer's end alone (now: from whichever area is the last). Choosing a tier stays as it is; the way to choose it is the wayside table at the lychgate, and a list in the menu.
- What changes with the tier besides numbers, one thing each, always shown on the screen when it is chosen: **second** burdens come twice as often, and one elite in each area is always there; **third** groups borrow one kind from the area before; **dead of night** bosses begin in their second phase; **the eighth cup** the Stroke of the Underhall is felt everywhere: every 12 s enemies in sight are quicker for 2 s, and so are you.
- After the first time the ending is short (the seventh Pouring, the morning, 12 s), and the cups at the belt count nights: bronze, silver, gold, black, and one that shines.
- At the end of *The Eighth Cup* the Cupbearer lies down on the last floor and does not get up. Nothing deeper opens. One may go on as long as one likes.

**What the rules need for it** (nothing here is built): an area flag `ends` with the list of the seven tables; `ServerMsg` for one Pouring of the last supper (who, which) so that friends see the same; a save field for the nights that were ended; the Cloister by day (another look of the same area, `groups` asleep). It must work alone, as host and as guest, and for somebody who joins in the middle: they see the supper from where it is.

## New parts the last areas need (for whoever writes the rules)

| Part | For | Near to what exists |
| --- | --- | --- |
| Plates that count how long somebody has stood on them | crust, thin ice | burning squares (`stubble`): bits per cell, one message per change |
| Walls that enemies put up | Hodman | `roots`, but at places of their own |
| A trail of each player for some seconds | Emberfoot, Belated | furrows; kept by the world |
| A state that changes by itself, and damage by state | Clinker, Confessor | `lit`, `phases`, `guard` |
| The last thing that hit it | Temperer | `ClientMsg::Hit.source` is there already and unused |
| Sight on the client only, a clock like the tide's | the whiteout | `tide`: same clock, same `Mirror` call |
| Several bodies on one string or chain | Pilgrims, Counterweight | `net` |
| Floors that carry | turning floors | the hardest one: ground that moves. Build it as a few fixed positions with the way recomputed at each, and carry everybody in between |
| Something one carries | flame bowl | none; a flag on the player that a dodge takes away |
| Answering in time | the Cupbearer | the Feast: two Pourings within a second |

# Elites and events

A rare elite carries one of three **burdens**, which change how it fights; each shows by a thing it wears:
**twice-served** (`echoing`; a stack of plates on the back): each of its attacks falls a second time on the same place, 0.9 s later and half as hard. **Gorged** (`gorged`; a cauldron chained round the neck): while it stands, blows throw nobody near it off balance; but a Pouring
that reaches it bursts the cauldron and throws down all of them. **Candlebound** (a candle on the head): when it dies the candle stays; if nobody snuffs it within 5 s, the enemy stands up again with half its health.

A burden comes by chance (3 %, and 1.2 % more in each tier) to those of `more` groups who have at least 60 health and can walk; `"burden": "echoing"` in a wave sets one. It is to be drawn by `snap.burden`; so far one only hears which it is (`elite/...`).

One **event** in each area, not needed for anything, with good loot for everybody there. Alone it takes legs or patience, together it takes agreement:

| Area | Event | Alone | Together |
| --- | --- | --- | --- |
| Cloister | *The Dry Cup*: a cup of stone, higher than a man, wants to be filled; the dead come to have it first | three Pourings beside it, one after the other, before it is dry again | one Feast |
| Rowanfall | *Three Fires*: three braziers around the stubble field have to burn at once, and go out after a while | run | one each |
| Saltmere | *The Ferryman's Rope*: a boat is stuck in the sand; haul while it is dry | two ebbs | the more hands the faster |
| Glasshouse | *The Night Flower*: four buds open to whoever stands by them, and close again | run in the right order | one each |
| Kilns (design) | *The Last Firing*: a small cup in the kiln needs even heat from two bellows | run between them | one each |
| Hartsnow (design) | *The Cold Watch*: carry a flame to three beacons; a dodge puts it out | the sheltered way, in clear air | one carries, the others guard |
| Underhall (design) | *The Eighth Place*: turn up the plates in the order in which their places were called | remember | share them out |

### What keeps it fair

`crates/sim/tests/fields.rs` tries each attack against somebody who reacts after 0.3 s, and **every pair** two enemies of one area may use at once (over 3000 cases: three angles, landing 0, 0.25 and 0.5 s apart): whoever answers the first
and sees the second 0.3 s after it was announced has to have a way out of both. All attacks of Saltmere are tried in the water as well. It is open ground, though: walls, fires and a third attack are not in it.

## Texts: `godot/text/<act>.json`

All that is said and read in an act, in one file, ready to be translated: key -> `who` (empty: a thing, or what one sees) and `text`. Written `act1/osk_meets` in the data; every key is checked. Keys never change once released: characters remember what they have heard by them.
In hints `{pour}`, `{tree}`, `{use}`, `{dodge}`, `{strike}` stand for the button of the device in use. Said with enemies near: two short sentences at most.

## Always a way out (`fair.rs`)

Before an enemy announces a blow, the world looks at whether everybody within 24 m could still get away unhurt from that one **and** from all that is on its way (blows, echoes, shots, falling things, fires, a censer), if they begin to react 0.3 s from now, from where they are, with the dodge they have; also if they stop or turn round before they have seen it. If not, the enemy waits 0.1 to 0.3 s or does something else; a boss keeps the first strike of a phase in mind. Whoever stands where not even that single blow leaves a way (in a corner, or right beside a boss while running away from him) has chosen that: it comes all the same. On open ground dodging twice gets one out of each (`Yard::cornered`, tested).
`tests/fields.rs` draws 7700 threesomes at random, bosses and their helpers among them, and wants a way out of each; `tests/fair.rs` lets one and four perfect dodgers live through mixed packs and mini-bosses (fewer than one blow in 500 may hit).

**Slower people** (`tests/slow.rs`, three times straight through act 1, alone, one blow in four overlooked). So much later than the announcement the bot does something:

| | normal: blows that hit, lost a pack, falls in the act | gentle |
| --- | --- | --- |
| at once | 10 %, 24 %, 3.3 | 10 %, 13 %, 0 |
| 0.3 s | 11 %, 24 %, 0.7 | 11 %, 13 %, 0 |
| 0.45 s | 12 %, 26 %, 2.7 | 11 %, 14 %, 0 |
| 0.6 s | 16 %, 31 %, 3.3 | 17 %, 19 %, 0 |

So gentle needs no longer announcements: less damage is enough. (A bot is slow here, but never clumsy. Gentle was 60 % of the damage then; now it is 25 %.)

**Somebody who never dodges** is stuck at bosses on normal: 60 tries and more. That is what the offer is for (`hero.struggles`, `NETWORK.md`). `a_careless_bot_falls_and_gets_there` plays on normal, takes it when the game makes it, may fall 1.2 times a map in all (it is 0.5), and has to get past every boss in three tries after that. In 48 fights each on gentle one alone needed more than three tries at Mother Rook once, four together never.

**Packs for four.** In 0.1.2 a pack cost each of four about 40 % of what it cost one alone. Two things were behind that: four who strike at once kept every enemy off its feet, and killed it before its first blow. More enemies *alone* made it easier still.
Now with each further player there are 50 % more of them (`MORE` in `run.rs`), each with 85 % more health (`STURDY`), twice as hard to throw off balance as for one alone, and so on (`STEADY` in `foe.rs`), and with 70 % shorter pauses (`PACKED`). There is always a way out
as before, and no single blow is harder. Experience, gold and things grow as if there were only 30 % more (`PAID`). `a_pack_is_as_hard_for_four_as_for_one` holds it, on average over maps and worlds.

Health lost to a pack, by each, in per cent (0.45 s slow; before: 16 worlds, after: 12):

| | alone: before, after | two | three | four | draughts alone, left before the boss |
| --- | --- | --- | --- | --- | --- |
| lych_lane | 6, 5 | 3, 7 | 3, 6 | 2, 6 | 0.8, 2.9 |
| almonry | 9, 9 | 6, 10 | 4, 10 | 3, 10 | 1.2, 2.8 |
| graveyard | 15, 13 | 8, 15 | 6, 13 | 5, 11 | 1.8, 2.8 |
| cloister | 13, 13 | 8, 14 | 6, 11 | 5, 10 | 1.7, 2.6 |
| scriptorium | 12, 13 | 8, 14 | 6, 9 | 5, 11 | 1.6, 2.7 |
| undercroft | 10, 8 | 8, 14 | 8, 11 | 6, 12 | 1.2, 2.7 |
| high_table | 15, 13 | 7, 10 | 7, 9 | 6, 10 | 0.8, 2.9 |
| mean | 11.4, 10.6 | 6.9, 12.0 | 5.7, 9.9 | 4.6, 10.0 | |

How long a boss of act 1 takes, before and after (0.45 s slow, 16 fights each, `how_often_a_boss_is_tried`): the Heap alone 28 s and 28 s, for four 25 s and 28 s; the Choirmaster 39 and 39, for four 38 and 38; the Wheelbearer 49 and 48, for four 44 and 46.

Drawn from `WHO=1:450,4:450 MAP=almonry RUNS=12 cargo test --release -p knell-sim --test slow how_each -- --ignored --nocapture`.

## How hard one blow may be (`hits.rs`)

As a part of the full health of somebody who has just come to that map, dressed in the best of 14 finds from the level before. `no_single_blow_is_too_hard` holds every enemy of the release to it, new ones too:

| | at most |
| --- | --- |
| ordinary enemy, warned less than 0.9 s | 25 % |
| ordinary enemy, warned 0.9 s and more | 45 % |
| elite (1.35 times), lesser boss, also against four | 60 % |
| boss with a cup, also against four | 75 % |

Nobody ordinary, elite or not, kills whoever is dressed worse than 85 of 100. On later nights light blows do not either. `cargo test --release -p knell-sim --test hits -- --nocapture` shows the hardest of each map, `ALL=1` all, `TIER=4` those of the fifth night. So the way to more pressure is not `danger` but more and quicker small blows: cooldowns, `GAP`, `helpers`, `sturdy`.

## How enemies grow

`level_times`: 14 % more with each level. From level 4 on there is something in every slot, and what one wears and has learned grows a little faster than that; `xp.long.foes` in `hero.json` lets enemies keep up (1 % damage and 2.2 % health a level more). `what_one_wears_keeps_pace_with_the_enemies` holds it within 20 % up to level 25.

**The numbers, for whoever makes later acts** (measured with twelve Wardens of the Blade who had each chosen from 36 things of the last two levels, against enemies of the same level, before `xp.long.foes`):

| From level to level | How long one lasts | How hard one strikes | Why |
| --- | --- | --- | --- |
| 2 to 4-6 | about 1.4 times | about 1.4 times | the empty slots are filled, each with something |
| 4 to 25 | +23 % | +54 % | better things of the same slots, and the tree |

- So enemies above level 4 have 1 % more damage and 2.2 % more health for each level (at 25: 1.21 and 1.46 times), and the two stay together. The first rise is left as it is: that is what the first hour feels like.
- **`danger` of an area need not rise from act to act.** Differences between maps come from *which* enemies stand there: slow, heavy blows are avoided more often than quick, small ones. In acts 1 and 2 the factors go from 0.8 to 1.75; more than that, and single blows are too hard.
- Measured up to level 25 only. **Whatever gives power after that (mastery, relics, runes) has to be measured in the same test before `foes` is trusted for acts 4 to 7**: raise its last level, and look whether one straight line still fits.
