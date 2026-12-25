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
| `burrow {.., sand: true}` | Only in sand (`flats`): at stone it has to come up and walk |
| `heed {}` | Sees only who moves; attacks nobody who stands still |
| `twin {near}` | Does the target's steps mirrored; attacks only as an answer to a blow from within `near` |
| `pair {apart}` | Two, one on each side of the target, sweep their `net` over it |
| `water {}` | Does not leave the water; on dry ground it lies there |
| `hug {}` | Stays at the walls |
| `feed {radius, most}` | Grows harder with everybody who dies near it; after `most` of them it bursts (its attack that `ends`) |
| `ride {reach}` | Sits on another (`Act::Riding`), who is quicker and heals; can't be hit there |
| `potter {}` | Walks about without any aim |

| Attack | |
| --- | --- |
| `strike` | `arc {reach, degrees}`, `dash {length, width}`, `lane {length, width}` (all at once), `blast {radius, at, marks, spread}` (`at`: `{"ahead": m}`, `"target"`, `"around"`), `ring {inner, radius}`, `wave {radius, width}`, `shots {count, degrees, speed, size, reach}`, `aura {radius, heal, haste}`, `call {foe, count, radius, most, places}` (those are its own and end with it; `places`: at the first free one of these), `order {attack}` (its own do this attack now, towards it), `sweep {reach, width, degrees}` (the hand of a clock, over so many degrees while it is active), `water {high}` (calls the tide), `roots {}` (calls the roots of the area that have `again` 0) |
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
| `holds` | Whoever is hit is held fast for so long; a dodge frees |
| `downs` | Throws enemies near it off balance for so long, too |
| `water` | Only at high (`true`) or low water (`false`) |
| `cloud {radius, secs, speed, damage, seeks, flash}` | A cloud goes out from it. It drifts, or follows somebody (`seeks`); `damage` for each breath. With `flash` a flame, a Candler's fire or anything else that burns sets it off: so much damage at once, three times as much to enemies |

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
`fall {secs, times}` (off balance it lies there for so long and takes so many times the damage),
`leaps` (over railings and water), `swims` (water carries it nowhere, and it is fast there), `strands` (seconds the ebb throws it off balance for, away from stone), `thing` (belongs to the place or to somebody; a group is
cleared without it), `stump {..}` (what it leaves instead of dying, and what grows from that again), `last` (an attack it does when it dies), `warded` (blows do only this part while one it has called lives), `net {..}`.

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
| `rails` | Stop feet, but no shots and no eyes, like `water` |
| `tide {low, rise, high, fall}` | Seconds of each. It goes by the clock of the world, plus what was added by those who call the water |
| `flats` | `{shape, without, wade, deep}`: ground the tide comes over. From level `wade` (0 to 1) on one wades (0.66 as fast), from `deep` on one swims (0.4), and a current of 4.6 m/s carries everybody to the nearest shore. Never a wall. `without`: stone that stands out |
| `rafts` | `{shape, floats}`: dry from this level on, whatever is below |
| `roots` | `{key, wall, foe, again}`: a passage that grows shut (never onto a player) and is cut open by killing `foe`; grows again after `again` seconds, or with 0 only when called |
| `flames` | Places where a flame sets off clouds |
| `events` | `points` with a `radius` have to be full all at the same time: by standing there (`hold` seconds for one; more are faster), or by Tolls (`toll`: the part each fills; a peal fills it). `keep`: how long a full one stays full. `dry`: only while the ground is. `waves` come against it. `loot`, `gold` for everybody there |
| `hazards` | With `cloud` and `vents`: a cloud from one of these places. Else: something that comes down near players in `zone`, `every` so many seconds. Enemies are hurt by it, too. `sets_fire`; or `gust {metres, secs}`: wind that pushes everybody in the zone who has nothing solid within 2.6 m on the side it comes from |

Doors should be 3 m wide or more: large enemies have to get through. The Cloister: lychgate (start) - arcade - garth, a square with a
well - down to the round ossuary, where they rise around you - refectory, a hall with columns - up the stair to the bell walk with falling masonry - court of the Wheelbearer.
From the bell walk a gate opens back into the garth.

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

**The Tidewife** (boss): three men tall, ribs of a ship under a skirt of nets, a bell buoy where the head should be, an anchor on a chain. The chapel floor is a basin with four stone islands. **She calls
the water.** Low: she wades heavily, swings the anchor, and drags it back through the line it has drawn. High: she dives and circles the islands, throws up spouts under your feet and sends a wave across
that one meets on another island or with a dodge. When the ebb takes her by surprise she lies stranded: that is the time to hit her. Each phase the water changes faster; in the last one it no longer goes quite away.

**Way through** (the groups in `saltmere.json`): landing - causeway - saltern; quay to the east; the sands between them, which only the ebb leaves dry, with a sandbank and a boat; the nave of the chapel - its gate opens when saltern, quay
and nave are cleared - the basin. The sands need not be cleared for the gate.

**Things** (new meshes): `causeway_stone`, `groyne`, `raft` (3 x 6 m), `mooring_post`, `boat_wreck`, `chapel_pillar`, `tide_bell` (rings at the turn), `eel_rack`, `salt_pan`, `lamp_post`, `creel` (is an enemy that stands still).

# The Vetch Glasshouse (area 4)

**Place.** Humid green under broken panes, sun in bars, iron ribs. Narrow halls, and galleries with a railing: one sees and shoots across, but has to go round. **Spores** drift through the halls as
clouds: breathing them hurts. The Toll blows them away; fire burns them off with a flash that hurts whoever is in them, enemies too. **Roots** grow across passages (announced, never onto anybody) and
are cut open like an enemy.

| Name | Silhouette | Movement | Tactic | What the player learns |
| --- | --- | --- | --- | --- |
| **Boxhound** | clipped hedge in the shape of a hound, one ear cut wrong | trots in wide rings, jumps railings | falls to a **stump** and grows again in 5 s | Finish what you start |
| **Trellis-Crawler** | ivy with too many hands, flat like a cloth | only ever along walls, fast, round every corner | whips straight out from its wall | The middle of the room is safe |
| **Pitcher Monk** | a swaying pitcher plant with a cowl for a lid | hardly moves, leans | drinks everybody who dies near it, grows harder and wider, and at the fifth it bursts | Where somebody dies matters: draw them away |
| **Skepbearer** | beekeeper with a straw hive for a head | strolls, never hurries | its bees are a cloud that **follows** you, slowly and without end | Keep moving in rings; the Toll scatters them |
| **Shriekroot** | a swaddled root child with a black mouth | potters about aimlessly | harmless, but its **death** is a scream that throws down everybody near, friend and foe | A weapon, if you choose the place |
| **Graftling** | a pale thing like a hand with a knife for a thumb | rides on the back of another and leaps to the next when that one falls | whom it rides is quicker and mends; it can't be hit there | Watch who is quick: strike the rider while it is on the ground |

**Mother Vetch** (boss): a vast trunk rooted in the middle of the round palm house, a crown of tendrils, a child's face in the bark. **She never moves; the fight is about space.** One long arm goes round like the
hand of a clock and one goes with it. Three **heartroots** at the rim keep her from harm: while one lives, blows hardly mark her, so one leaves the middle to come back to it. Then her roots part the hall
into sectors that have to be cut open while spores fill them; in the end the ground itself flowers in rings, inside and outside by turns, and one moves with it.

**Way through**: door - seedling hall (two rows of planters) - ferns to the west with a gallery, or by the side door to the tank room - vines, which both lead to - the palm house, open when ferns, tank and vines are cleared.

**Things** (new meshes): `iron_column`, `planter`, `palm_tub`, `glass_table`, `watering_tank`, `spore_pod`, `railing_iron`, `root_wall` (is an enemy: 0 to 1 grown), `heartroot`, `stump_box`, `skep`.

# Elites and events

A rare elite carries one of three **burdens**, which change how it fights; each shows by a thing it wears:
**echoing** (a cracked bell mouth on the back): each of its attacks falls a second time on the same place, 0.9 s later. **Bellbound** (a bell on a chain round the neck): while it stands, blows throw nobody near it off balance; but a Toll
that reaches it throws down all of them. **Candlebound** (a candle on the head): when it dies the candle stays; if nobody snuffs it within 5 s, the enemy stands up again with half its health.

A burden comes by chance (3 %, and 1.2 % more in each tier) to those of `more` groups who have at least 60 health and can walk; `"burden": "echoing"` in a wave sets one. It is drawn by `snap.burden`.

One **event** in each area, not needed for anything, with good loot for everybody there. Alone it takes legs or patience, together it takes agreement:

| Area | Event | Alone | Together |
| --- | --- | --- | --- |
| Cloister | *The Mute Bell*: the great bell on the bell walk wants to sound; the dead come to stop it | three Tolls at it, one after the other, before it falls silent again | one peal |
| Rowanfall | *Three Fires*: three braziers around the stubble field have to burn at once, and go out after a while | run | one each |
| Saltmere | *The Ferryman's Rope*: a boat is stuck in the sand; haul while it is dry | two ebbs | the more hands the faster |
| Glasshouse | *The Night Flower*: four buds open to whoever stands by them, and close again | run in the right order | one each |

### What keeps it fair

`crates/sim/tests/fields.rs` tries each attack against somebody who reacts after 0.3 s, and **every pair** two enemies of one area may use at once (over 3000 cases: three angles, landing 0, 0.25 and 0.5 s apart): whoever answers the first
and sees the second 0.3 s after it was announced has to have a way out of both. All attacks of Saltmere are tried in the water as well. It is open ground, though: walls, fires and a third attack are not in it.
