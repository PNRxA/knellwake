# The map tool

`cargo run -p knell-maps -- <recipe> [--seeds N] [--draw folder] [--keep]`

Joins courts made by hand to a map. It runs when somebody makes maps, **never in the game**: what comes out are ordinary files, `godot/data/<map>.json` (the ground) and `godot/assets/areas/<map>.json` (the looks), the same as those made by hand.

1. Try seeds: `-- almonry --seeds 20 --draw /tmp/maps`. For each it says what is wrong, how long bots need, alone and four of them, and draws a plain picture (PPM; red: fights and enemies, yellow: gates, orange: fires, green: ways out).
2. **Look at the pictures**, choose a seed, write it into the recipe.
3. `-- almonry --keep` writes the two files. Then the builder of pictures, as for any area.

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
Joined maps are trees: no round ways yet.
