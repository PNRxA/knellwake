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

| Attack | |
| --- | --- |
| `strike` | `arc {reach, degrees}`, `dash {length, width}`, `blast {radius, at, marks, spread}` (`at`: `{"ahead": m}`, `"target"`, `"around"`), `ring {inner, radius}`, `wave {radius, width}`, `shots {count, degrees, speed, size, reach}`, `aura {radius, heal, haste}`, `call {foe, count, radius}` |
| `range` | From how far it is begun |
| `windup`, `active`, `recover`, `cooldown` | The aim is fixed when `windup` begins. At least 0.25 s |
| `near`, `far` | What it takes of the attention of its target. A player has 5 of `near` and 2 of `far`, and at least 0.25 s between two attacks: that is what keeps 25 enemies fair |
| `firm` | Only a Toll breaks it off |
| `then` | Goes on into another attack |
| `leaves {radius, secs, damage}` | Danger that stays |

`armour` takes 60 % of each blow until it has burst; `poise` is the stagger that throws it off balance (it fades). `phases` make a boss:
`below` (part of health), `attacks`, `speed`, `pause`, `armour`, `first`.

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

## hero.json

The same attack format, `damage` being a part of the weapon's power. `chain`: three blows, `skills`: four, `toll`. A blow charges the bell by `charge_hit`,
a wound by `charge_hurt`; full at 100. `mend`: seconds without a wound, and the part of health that then comes back each second; half of it comes back whenever a group is cleared.

## loot.json

`bases` (slot, one stat that grows with the level), `rarities` (weight, number of affixes, factor for the base), `affixes`. `id`s are in people's saves: never change or
reuse one. Everybody rolls for themselves; `loot` of an enemy is the chance, 1 and more means so many things, the first of them better than `worn`.

## An area

| | |
| --- | --- |
| `walk`, `block` | Ground is the union of `walk` without `block`. Shapes: `{"poly": [[x,z],..]}`, `{"circle": [x,z,r]}`, `{"wall": [x1,z1,x2,z2,thickness]}` |
| `gates` | A wall until the groups in `after` are cleared. At most 32 gates and 32 groups; the order is on the wire |
| `groups` | `zone` (x, z, radius) wakes them; they stand there from 15 m farther. `waves`: the next comes when `left` or fewer are alive. `buried`: under the ground until then. `rest`: where one wakes after it has been cleared |
| `exits` | To another area, by key. One that does not exist stays shut |
| `hazards` | Something that comes down near players in `zone`, `every` so many seconds. Enemies are hurt by it, too |

Doors should be 3 m wide or more: large enemies have to get through. The Cloister: lychgate (start) - arcade - garth, a square with a
well - down to the round ossuary, where they rise around you - refectory, a hall with columns - up the stair to the bell walk with falling masonry - court of the Wheelbearer.
From the bell walk a gate opens back into the garth.
