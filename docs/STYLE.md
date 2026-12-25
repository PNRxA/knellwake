# Style: how the picture is made

The look is called *pixelnight*: a live 3D world drawn as pixel art, 640 x 360 real pixels (a little more on other window shapes), enlarged by whole numbers.
Everything is in `crates/client/src/view` (Rust) and `godot/shaders`. The GDScript count is zero.

## Pipeline
1. **Data pass** in a small `SubViewport`, orthographic, no anti-aliasing. Materials write data, not colour: class and ramp, shade level, flags (`common.gdshaderinc`).
2. **`resolve.gdshader`**, once per low-resolution pixel: palette, stepped light, one-pixel lines, moonlight through the window mask, reflections in wet stone, shafts, fog.
3. The picture is enlarged with nearest filtering. The camera moves in whole pixels; the remainder shifts the enlarged picture.

Rules that keep it still: figures stand on the pixel grid (`fx::snap`), poses are held at 12 drawings a second in 16 facings while the root moves every frame, the floor map
has one texel per pixel, and every dither pattern is anchored to the **world**, never to the screen.

## View API (`view::View`)
The view knows no rules; it is told who stands where and what happens. Metres, x right, z down the screen; yaw 0 looks down the screen.

| Call | What |
| --- | --- |
| `View::new(parent, Options)`, `resize`, `set_options`, `load_area(name)` | set-up; options: `quality`, `reduced_flash`, `shake`, `outline` |
| `spawn(Kind, pos, yaw) -> Id`, `despawn`, `place(id, pos, yaw)` | standing, walking and running follow from the motion |
| `act(id, Act, rate) -> seconds` | one-shot action with its own trail, dust and footwork; returns the time until the blow lands |
| `settle(id)`, `watch(id, other)` | break off an action; turn the head |
| `hit(id, dir, power, mine)`, `clang(id, dir)`, `hitstop(ids, s)` | impact with blood, recoil, flash, shake; a blocked blow; freeze |
| `kill(id, Death, dir, power)` | the body belongs to the view from then on: `Burst`, `Thrown`, `Fold`, `Dissolve`, `Wheel` |
| `warn(Shape, at, yaw, s) -> id`, `fx.unwarn(id)` | circle, cone, lane, ring; the front reaches the rim when the blow lands |
| `charge(id, s)`, `muzzle(id)`, `fx.bolt(id, p, dir, hostile)`, `fx.bolt_end(id, hit)` | projectiles; call `bolt` every frame |
| `fx.nova(p, r, s)`, `fx.toll(p, r, peal)`, `fx.loot(p, tier) -> id`, `fx.loot_taken(id)` | spells, the Toll, loot beams |
| `fx.wheel(id, p, yaw, lit)`, `fx.wheel_end(id)` | the boss's wheel on its own, between `Act::WheelRoll` and `Act::WheelCatch` |
| `follow(id)`, `frame(point)`, `cut_to`, `shake` | camera; `frame` every frame to lead towards a threat |
| `to_window(p)`, `to_floor(pixel)` | for text and for the mouse |
| `advance(dt)` | once per frame, after everything else |

`view::hud::Hud` draws text and gauges on the same grid: `health`, `toll`, `slots`, `boss`, `card`, `plate`, `tip`, `number()`. Dim is set by the nova itself.

**Kinds**: `Warden(0..3)` (red, gold, ice, bone cloak), `Gaunt`, `Mourner`, `Penitent`, `Pallbearer`, `Candler`, `Wheelbearer`. Only wardens wear strong red.
**Advice for the simulation**: give attackers *below* the hero about 0.7 m more distance than those beside him; whoever stands there covers him.

## Finding the hero
Saturated red, a soft light of his own, and a second drawing of him nearer to the eye (every other pixel): where somebody covers him, `resolve` turns it into an outline with sparse dots.

## Area description
`godot/assets/areas/<name>.json` -> `tools/artgen/area.py` -> `godot/assets/gen/area/<name>/`. After any change run the build; the floor map is not made at run time.

| Key | Meaning |
| --- | --- |
| `geometry` | object, or the path of another JSON file: `walk` (polygons `[[x,z],...]`, may overlap), `spawns` (`id`, `x`, `z`). Unknown keys are ignored |
| `courts` | `rect` [x0,z0,x1,z1], `floor` slab / garden / cobble / ledger, `north` arcade / glass / ossuary / ruin, `south` railing / parapet |
| `features` | `roses` [x,z,r], `ledgers` [x,z,(w,h)], `puddles` [x,z,rx,rz] |
| `windows` | groups of moonlit lancets on the floor: `x`, `z`, `n`, `w`, `h` |
| `props` | [mesh, x, z, yaw, scale] |
| `lights` | `candles` [x,z,n,spread], `lantern` [x,z,side], `brazier` [x,z], or a raw light |
| `wetness`, `fog`, `look`, `weather`, `moon` | share of puddles, fog at the walls, tints, rain |

Walls are placed by the builder from the polygon edges: tall towards the north, low towards the south. A tall wall hides 1.44 m of floor behind it for each metre of height: leave **4.5 m**
between a court and the one north of it. What can hide the hero (`occl`) turns into a grid while he is behind it. Slanted edges get a low wall; they are not tested with a real area.

## Reduced flash
Wired through `Fx::soft`. No white figures, crescents and stars capped below white, light swells over 0.1 s to 60 %, lightning redrawn 4 times a second instead of 15, no candle flicker, dimming eased,
half the shake. In both modes nothing flashes the whole screen and only one struck figure at a time turns white, for 0.06 s.

## Cost (counted, never timed: there is no GPU on the build machine, so no frame rate is known)
Crowd scene, 40 enemies and a warden, 648 x 368:

| | High | Medium (no reflections) | Low (also no shafts, 2048 shadow map) |
| --- | --- | --- | --- |
| Texture reads per pixel in `resolve`: mean / 95 % / most | 33.8 / 107 / 206 | 20.5 / 31 / 56 | 19.6 / 30 / 55 |

The prototype marched the shafts in 16 reads per pixel; they are summed at build time now and cost one.
Draw calls 80 (visible) + 75 (shadow), triangles 390 000 + 406 000 as reported by the engine. The visible ones are drawn twice, by the depth/normal pre-pass and the colour pass.
Passes: shadow map, depth + normals, colour, copy of the picture, resolve, tone mapping, enlargement (from how Godot's Forward+ works, not measured).
At most 64 lights in the picture, 8 per 16 px tile, 8 shadow bodies per light. Skinned vertices are the likeliest limit on weak hardware: 3 000-5 000 per enemy, 16 000 for the boss.

## Tools
- `tools/artgen/build.sh` rebuilds all generated art. Ramp numbers are baked into the meshes: after a change of the palette always run all of it, and add new ramps at the end.
- `scripts/render.sh <scene> <outdir> [WxH] ...` renders `gallery crowd boss tour hud` without the game; options are in its head.
- `scripts/strip.sh` makes contact sheets; `scripts/measure.py crawl|flash|reads|colours` gives the numbers above.
- `*.kpng` are PNG files under another name, so that Godot neither imports nor strips them. An export preset must include `*.kpng,*.kmsh,*.kanm,*.json` under `assets/gen`.
