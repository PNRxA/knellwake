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
| `burrow {again, speed}` | Goes under the ground when it has not attacked for `again` seconds and comes up beside the target. Not hit down there; a Toll brings it up |
| `guard {degrees, through}` | Blows from the front do only `through`, unless it attacks or is off balance |
| `tend {behind}` | Stays behind the others |
| `stay {radius}` | Never farther than this from where it began (bosses) |
| `file {gap}` | Goes behind the one of its kind before it, until it is near the target |
| `pose {near, again}` | Stands like a thing of the place (`Act::Posed`) until somebody is as near as `near` or hits it (twice the damage). Poses again when nobody has been near for `again` seconds. When only posing ones are left of a group, they come by themselves |

| Attack | |
| --- | --- |
| `strike` | `arc {reach, degrees}`, `dash {length, width}`, `lane {length, width}` (all at once), `blast {radius, at, marks, spread}` (`at`: `{"ahead": m}`, `"target"`, `"around"`), `ring {inner, radius}`, `wave {radius, width}`, `shots {count, degrees, speed, size, reach}`, `aura {radius, heal, haste}`, `call {foe, count, radius, most}` (those are its own and end with it), `order {attack}` (its own do this attack now, towards it) |
| `range` | From how far it is begun |
| `windup`, `active`, `recover`, `cooldown` | The aim is fixed when `windup` begins. At least 0.25 s |
| `near`, `far` | What it takes of the attention of its target. A player has 5 of `near` and 2 of `far`, and at least 0.25 s between two attacks: that is what keeps 25 enemies fair |
| `firm` | Only a Toll breaks it off |
| `then` | Goes on into another attack |
| `leaves {radius, secs, damage, slick, fire}` | Danger that stays; a dash leaves it all along its way. `slick`: one slides. `fire`: sets fire to stubble |
| `push` | Metres away from it; negative: towards it |
| `lit` | `true`: only while it burns, `false`: only while it does not |
| `ends` | It is the end of the attacker, too |
| `crash` | A dash into something solid: off balance for so many seconds, armour gone |
| `ploughs`, `trips` | A dash leaves a furrow this wide; crossing an older one it is off balance for so long. One is slow in furrows (0.6); the last 6 stay |

`armour` takes 60 % of each blow until it has burst; `poise` is the stagger that throws it off balance (it fades). `phases` make a boss:
`below` (part of health), `lit` (burns from then on), `attacks`, `speed`, `pause`, `armour`, `first`.

Health grows with the area's level (14 % each) and the players there (35 % each, bosses 85 %), groups by 30 % each.

### Saint Ebb's Cloister

| Kind | Role | Body | Moves | What to do |
| --- | --- | --- | --- | --- |
| Gaunt | swarm | starved corpse, head in a gibbet cage, club | shambles; faster in a pack; many rise from the ground | Mow them down; step back from the slow overhead fall |
| Mourner | lunger | tall pointed shroud, empty face, sickle | circles wide towards your back, then glides 6.5 m through you | Step aside, hit it while it recovers |
| Penitent | bruiser | rusted plates, split helm, halberd | slow, wide sweeps that blows don't stop | Toll cracks the armour; stay out of the 150° in front |
| Pallbearer | shield | **new**: broad mourner in black, cloth tied over the mouth, a coffin lid held upright on the left arm, a maul in the right hand | always turns the lid to you, slowly; shoves you with it | Get behind it, or Toll |
| Candler | shooter, zoner, support | **new**: thin and stooped, blindfolded, tallow running down head and shoulders, a long pole with a burning cage | keeps 5.5 to 10 m away behind the others; throws embers, spills fire, rekindles the wounded | Reach it first |
| The Wheelbearer | boss | huge, iron muzzle, hooks in the hump, a cart wheel | three phases: blows and charges; then it calls gaunts, throws spokes and skulls; then quakes and double stamps | Two Tolls break its armour: 3 s to hit it |

No kind here uses `burrow`; it is ready (and tested) for another area.

Animation: `act` says what a body does; `Windup` lasts `windup`, `Strike` `active`, `Recover` `recover`; `Rise` 0.9 s, `Change` 1.6 s.

More keys of a kind: `flies` (no walls, no water), `tinder {secs, speed}` (can be set on fire: faster, sets fire to stubble and its like, and that is its end),
`fall {secs, times}` (off balance it lies there for so long and takes so many times the damage).

### Rowanfall

| Kind | Role | Moves | What to do |
| --- | --- | --- | --- |
| Stookling | swarm | hops in files; lit ones run at you, spread fire and end in a flare | Sweep them; light them among their friends, not beside you |
| Hurdle Ram | lunger | circles wide, then 14 m straight ahead | Stand in front of a wall, a tree or the press and step aside: it breaks open for 2.8 s |
| Gleaner | zoner | on stilts, keeps 3.6-6 m away, drags you in with the rake, sweeps the ring around her | Staggering topples her for 3.2 s; inside the ring is safe |
| Pressman | bruiser | slow, throws casks that leave slippery must | Don't fight on it: one goes on the way one went |
| Rookwife | support, shooter | sends four rooks, calls them home through you | The rooks fall at a blow; all end with her |
| Tatterjack | ambusher | stands among the scarecrows | Find the one that is none, and strike first |
| Old Harrow | boss | ploughs 16 m, rears and stamps, swings the harrow; calls stooklings; burns in the end | Lure him over his own furrows: he stumbles for 3 s |

## hero.json

The same attack format, `damage` being a part of the weapon's power. `chain`: three blows, `skills`: four, `toll`. A blow charges the bell by `charge_hit`,
a wound by `charge_hurt`; full at 100. `mend`: seconds without a wound, and the part of health that then comes back each second; half of it comes back whenever a group is cleared.

## loot.json

`bases` (slot, one stat that grows with the level), `rarities` (weight, number of affixes, factor for the base), `affixes`, `relics`. `id`s are in people's saves: never change or
reuse one. Everybody rolls for themselves; `loot` of an enemy is the chance, 1 and more means so many things, the first of them at least hallowed.
A **relic** is an item of the last rarity with a rule of its own (`effects`, see below).

## growth.json

`tree`: 24 nodes in three branches (`blade`, `bell`, `rose`), one point for each level after the first. `after`: one of these has to be learned before. `at`: column and row in the picture.
`tiers`: the whole world once more, harder; the next one opens when the last boss falls. `prices`: gold for the smith, forgetting, what things are sold for, room in pack and stash.

Nodes and relics have `effects`:

| Effect | |
| --- | --- |
| `stat {stat, value}` | As on items |
| `kit {of, damage, cooldown, time, size, stagger, shots, degrees, charges, lasts, leaves}` | Changes attacks of the hero by `key` (or `toll`) |
| `when {on, of, chance, every, nth, below, do}` | When this happens, that is done |

`on`: `falls` (a blow comes down), `lands` (it hits somebody), `crits`, `kills`, `dodges`, `evades` (a dodge that saved us), `tolls`, `hurt`. `of`: only these attacks; `ground` is hallowed ground.
`do`: `blast`, `shots`, `grow` (hallowed ground), `bloom` (all hallowed ground bursts), `bleed`, `chime` (a small bell), `heal`, `charge` (the bell), `cool` (cooldowns), `boost`, `spark` (sets fire to stubble).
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
| `exits` | To another area, by key. One that does not exist stays shut |
| `hazards` | Something that comes down near players in `zone`, `every` so many seconds. Enemies are hurt by it, too. `sets_fire`; or `gust {metres, secs}`: wind that pushes everybody in the zone who has nothing solid within 2.6 m on the side it comes from |

Doors should be 3 m wide or more: large enemies have to get through. The Cloister: lychgate (start) - arcade - garth, a square with a
well - down to the round ossuary, where they rise around you - refectory, a hall with columns - up the stair to the bell walk with falling masonry - court of the Wheelbearer.
From the bell walk a gate opens back into the garth.

Rowanfall: orchard with loose rows of rowans (windfall, scarecrows) - the brook with two fords - the stubble field, three patches with bare lanes between them - south of it the cider yard, which a lane
also joins to the orchard - the threshing floor in the north, open when stubble field and cider yard are cleared.
`many_worlds_and_all_tiers` in `crates/sim/tests/play.rs` plays 30 worlds and all tiers; run it after changes of balance.
