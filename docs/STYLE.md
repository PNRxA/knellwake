# Style: how the picture is made

The look is called *pixelnight*: a live 3D world drawn as pixel art, 960 x 540 real pixels (640 x 360 in the near view; a little more on other window shapes), enlarged.
Everything is in `crates/client/src/view` (Rust) and `godot/shaders`. The GDScript count is zero.

## Pipeline
1. **Data pass** in a small `SubViewport`, orthographic, no anti-aliasing. Materials write data, not colour: class and ramp, shade level, flags (`common.gdshaderinc`).
2. **`resolve.gdshader`**, once per low-resolution pixel: palette, stepped light, one-pixel lines, moonlight through the window mask, reflections in wet stone, shafts, fog.
3. The picture is enlarged with nearest filtering. The camera moves in whole pixels; the remainder shifts the enlarged picture.

Rules that keep it still: figures stand on the pixel grid (`fx::snap`), poses are held at 12 drawings a second in 16 facings while the root moves every frame, the ground
has one texel per pixel, and every dither pattern is anchored to the **world**, never to the screen.

## The side light falls on (`outward`, `facing` in `common.gdshaderinc`)
All faces of our meshes run against the clock (the builder turns them so that their normals look outwards). The engine takes such faces for backs, and turns their `NORMAL` over before `fragment()` sees it: `resolve` then lit every wall, figure and roof from
behind. A wall beside a fire stayed blue, its top glowed from the candle below it, and the moon, which stands in the north-west, lay on the fronts and not on the tops.
- **One rule**: `facing` takes the normal as the mesh has it, if the global shader value `outward` is set. `Area::load` sets it for the maps in `OUTWARD` (`view/area.rs`), the eight of act 1; a test compares that list with the game's. It holds for houses, things, the warden, their cloak and all
  enemies there. The maps of acts 2 and 3 were painted with light from behind and stay as they are, to the pixel; whoever wants it there adds their names and looks at each of them again.
- No mesh was changed for it, and it does not matter which way round the faces of a new one are. Nothing more is drawn or read.
- Measured before and after: draws and triangles are the same (73 places, and 567 on a grid, far); reduced flash in twelve packs and one boss's fight is the same but for one square of 144 more or less (raw at most 6.2 %, before 6.2 %); more than 3 changes in a second in one fight, on one square (`almonry/last`, before too).
  Still at most 9.0 %, but 10.2 % in one picture at `cloister/stair` (before: 9.4 %, and 10.9 % there); still over 0.1 s above a tenth in two to six pictures of eight of these fights, when a bowl is poured out, at most 11.6 % (before: nine fights, 12.0 %).
- The dark behind an arch or a broken wall (`ink` on a thing that stands) takes no light there: a pool of light on it would make a wall of a hole.

## View API (`view::View`)
The view knows no rules; it is told who stands where and what happens. Metres, x right, z down the screen; yaw 0 looks down the screen.

| Call | What |
| --- | --- |
| `View::new(parent, Options)`, `resize`, `set_options`, `load_area(name)` | set-up; options: `quality`, `reduced_flash`, `shake`, `outline`, `camera` |
| `spawn(Kind, pos, yaw) -> Id`, `despawn`, `place(id, pos, yaw)` | standing, walking and running follow from the motion |
| `act(id, Act, rate) -> seconds` | one-shot action with its own trail, dust and footwork; returns the time until the blow lands |
| `settle(id)`, `watch(id, other)` | break off an action; turn the head |
| `hit(id, dir, power, mine)`, `clang(id, dir)`, `hitstop(ids, s)` | impact with blood, recoil, flash, shake; a blocked blow; freeze |
| `kill(id, Death, dir, power)` | the body belongs to the view from then on: `Burst`, `Thrown`, `Fold`, `Dissolve`, `Wheel` |
| `warn(Shape, at, yaw, s) -> id`, `fx.unwarn(id)` | circle, cone, lane, ring; the front reaches the rim when the blow lands |
| `charge(id, s)`, `muzzle(id)`, `fx.bolt(id, p, dir, hostile)`, `fx.bolt_end(id, hit)` | projectiles; call `bolt` every frame |
| `fx.nova(p, r, s)`, `fx.pour(p, r, how)`, `fx.loot(p, tier) -> id`, `fx.loot_taken(id)` | spells, the Pouring, loot beams |
| `dress(id, Outfit)` | a warden, or their reflection, changes what they wear, or body, hair and skin |
| `tide(level, turns)` | how high the sea stands, 0..=1; `Some(true)`: about to rise |
| `choir(singers, kept)` | a green thread with notes from the nearest singer to everybody who cannot die while the choir sings; all of them, whenever they change |
| `walls(&[Wall])` | every frame, all walls of books: `Stands`, `Falls { left }` (seconds until the first part is down), `Lies` |
| `barrel(id, p, yaw)`, `fx.barrel_end(id, broken)` | a barrel that rolls; water or dust follows from what lies under it |
| `tables(n)` | how many of the eight candles burn on the hearse in the gatehouse |
| `figure_mut(id)`: `talking`, `swing`, `arms` | somebody speaks (hands and head); the way a censer has swung; which arms The Heap still has |
| `fx.arm(a, b, s)` | The Heap throws an arm |
| `nets(&[(id, id)])` | all nets that hang between two figures now; a missing one falls |
| `fx.wheel(id, p, yaw, lit)`, `fx.wheel_end(id)` | the boss's wheel on its own, between `Act::WheelRoll` and `Act::WheelCatch` |
| `follow(id)`, `frame(point)`, `cut_to`, `shake` | camera; `frame` every frame to lead towards a threat |
| `to_window(p)`, `to_floor(pixel)` | for text and for the mouse |
| `advance(dt)` | once per frame, after everything else |

**The way on** (`view/signpost.rs`): `hud.lead` is the present step. Out of view an arrow stands at the edge, in view a mark hangs over the place: the red sign of the map, both in the pixels of the texts, nothing that blinks or bobs, half a second to come and to go. `Hud::boxes` lists what else is written there; the arrow slides along the edge past it.

`view::hud::Hud` draws text and gauges on the same grid: `talk` (somebody speaks: name, text letter by letter, and their portrait, or without one their face, cut out of the living picture and enlarged), `health`, `pour`, `slots`, `boss`, `card`, `plate`, `tip`, `number()`. Dim is set by the nova itself.

**Kinds**: `Warden(Outfit)` (see below), `Gaunt`, `Mourner`, `Penitent`, `Pallbearer`, `Candler`, `Wheelbearer`. Only wardens wear strong red.
**Advice for the simulation**: give attackers *below* the hero about 0.7 m more distance than those beside him; whoever stands there covers him.

## What a warden wears (`view::outfit`)
`Outfit` = colour (0..=3: red, gold, ice, bone) and for weapon, hood, coat, gloves, boots a look and a rarity. It is plain data and knows nothing of the engine.

| Call | What |
| --- | --- |
| `Outfit::of(&content.loot, first, &save.worn)` | from the things worn; `first` = the whole first byte of `Sheet.look` (colour, body, hair, skin) |
| `outfit.on(body, hair, skin)`, `outfit.first()` | choose them (`BODIES` 2, `HAIRS` 6, `SKINS` 5, any mix); the byte to save |
| `outfit.pack(&mut sheet.look)`, `Outfit::unpack(&sheet.look)` | the eight bytes friends receive; anything unknown becomes the plain look |
| `spawn(Kind::Warden(outfit), pos, yaw)`, `view.dress(id, outfit)` | `dress` changes a living figure in the middle of whatever it does |
| `Outfit::plain(c)`, `Outfit::knight(c)` | nothing worn; the warden of the title |

Every base in `loot.json` that is worn where one can see it has a look of its own (a test asks for it). To add one: a mesh in `tools/artgen/outfits.py`, its key at the **end** of its list in `LOOKS`.
Four skinned pieces (coat, hood, gloves, boots) share the hero's skeleton. Each owns its region of the body, so nothing lies under anything and nothing can poke through.
They carry one class and number, so `resolve` draws them as one figure. Red cloth takes the player's colour; whatever is modelled in `gold` takes the trim of the rarity: bronze, steel, gold, the green of souls, embers.
Trails of the sword chain and the leap scale with the blade (`Outfit::sweep`); the whirl keeps the radius that really hits.

## The keyboard on the screen (`game/keys.rs`)
A plate with a brass edge in the middle of the darkened screen, in the pixels of the texts: what is being written above, the keys below, the buttons at its foot. Names have keys of 29 x 21, codes and numbers larger ones with plain letters twice
as large (in those of titles C and E look alike, so no code is ever written with them); a code has a place for each of its eight signs. The key with the focus is gold and filled, as buttons are. It has to fit into 480 x 270, the largest letters at 1080p (`everything_has_room_at_the_largest_letters`).

## Portraits (`tools/artgen/portraits.py`, `faces.py`)
Everybody who speaks in act 1 has one, `assets/gen/portrait/<who>.kpng`: three pictures of 96 x 96 side by side, calm, eyes shut, speaking. One pixel of theirs is one of the texts. `view/talk.rs` draws them; whoever is not in its
list `PORTRAITS` is shown by their figure as before, and a test compares list, files and speakers. A head is modelled out of solids that melt together, lit from the left and brought down to the tones of the ramps; eyes, brows, mouth
and folds are set by hand (`stamp`, `dab`, `stroke`, at places of the face). To look at some: `python3 portraits.py osk,maud out.png calm,shut,say`. Clothes and colours are those of the figure.

## Those of act 1 who have stayed (`tools/artgen/people.py`, `view/figure/stays.rs`)
Three of the dead one talks to, each told by his outline alone at the far view, and each with something to do while nobody asks. Spoken to, they turn to whoever asks, and their hands join in.
- **Wat**: long and bent, a rod of hardening candles across his shoulders, a cap of wax with lights on it, bandaged thumbs. He shelters his light with one hand; every nine seconds he looks after the others and nods.
- **The ghost of the refectory** has no feet and no shadow: below the girdle he is two pieces more, each more thinly drawn (`FADES`). He holds six spoons like a fan, goes from one to the next with a finger, shakes his head and begins again.
- **The dead copyist** kneels among his pages, a white quill in his hands; he rocks, and now and then his forehead goes down to them. He has no legs: the figure is let down by `KNEELS`, and his habit ends there.
- The six novices at home differ by their wreaths and skulls (`NOVICES` in people.py, the flowers of their portraits): at most five draw calls more in the picture of the gatehouse once all six are there, and as many in the shadow (not counted).
To look at them: `render.sh beasts <out> --who=stay` (or `wat`, `ghost`, `dead_monk`, `novices`).

## How much one sees
Settings, Picture, "Camera distance", each player for themselves: near 640 x 360, middle 800 x 450, far 960 x 540 (the normal view), wider in wide windows. A figure has the same pixels in all three.
`fit` in `view/mod.rs` gives size and magnification. A whole number (near; far at 1080p and 4K, or within 4 % of one) is enlarged as it is; anything else goes through `sharp.gdshader`: square pixels with
sharp edges, only what lies on an edge is mixed, and the picture then moves by fractions of a pixel of the window, or edges would tremble. `Glass` holds where the picture lies: mouse, names, sounds
all go through it. Texts and gauges go by the magnification of the near view (`View::plain`), so they are as large at every distance.
**No rule may depend on this setting.** At far one sees 10.5 m to each side of the middle, and on the floor 10.7 m up and 7.7 m down from the warden (a head shows from 10.4 m down); the camera runs up to 2.6 m ahead.
Packs therefore stand there, asleep, before anybody is within 20 m of one of their places (`UNSEEN` in `run.rs`); later waves climb out of the ground.

## Finding the hero
At night the line round the local warden is pale instead of dark, and his light a little larger, both more so the further out the camera is (`own_line` in `resolve`); by day the dark line is seen better. The setting "Outline your warden" makes it brighter, day and night.
Saturated red, a soft light of his own, and a second drawing of him nearer to the eye (every other pixel): where somebody covers him, `resolve` turns it into an outline with sparse dots.

## The ground is painted in the game (`view/painter.rs`, `view/ground.rs`)
No picture of a floor is stored. `area.json` holds a recipe (which kind of ground lies where, ways, puddles, trees), and threads paint squares of 6 x 6.25 m from it, 276 x 184 pixels, ahead of the camera.
- **Same place, same picture**: every stone, blade and crack follows from its place and the seed (`Dice::new(seed, a, b, salt)`, `noise(world pixel)`), never from the order of work. A canvas has a margin of 34 pixels, so whatever
  reaches across an edge is painted by both neighbours. Anything on a coarse grid must have a step that divides 276 and 184. `squares_meet_without_a_seam` checks all of it.
- **Nobody sees it happen**: squares are wanted in the order in which they come into the picture (`needed`), and on arrival the picture and its nearest neighbours are waited for. `somebody_runs_and_the_ground_is_there` runs at 12 m/s over
  three maps by the painter's own processor time, so a busy machine does not turn it red; `numbers_of_a_run` does it in real time and belongs to a release. A square costs 9-27 ms of one processor in the test build.
- **Three painters**: night and rooms (`painter.rs`), fields by day with their plants (`painter/land.rs`), the shore with its tide (`painter/shore.rs`).
- **What makes ground good**: large quiet pieces first, detail only at their edges and in a few places; nothing equally rich everywhere. Soft steps between three or four tones. No straight edge that nobody has built. Grass hangs over a way, water keeps its colour in lamp light.
  Light comes in patches (rents in the clouds, windows, lamps), and between them there is dark.

## Places of the night (`tools/artgen/openland.py`)
Maps with `ground` in their looks. The generator puts something on every edge of the walkable ground, and the painter does the rest.
- Without an entry in `WALLED` the land ends in thorn, cypress and ruins (Lych Lane; the graveyard has walls of its own, `graves.py`). With one, every edge gets a wall: north high, south low, sides from above. `FLOOR` says what `flagstone` means there, `SWAP` what a thing is made of there.
- Each place has to differ from the others **at first glance**, in light, colour and ground: Lych Lane wet mud and thorn; gatehouse the one warm room; graveyard grass, crosses, candles; almonry red tiles under halls without roofs, one great oven, empty tables; cloister grey slabs and moonlight;
  scriptorium boards and walls of books; undercroft pond-black, mud, water, as far as one's own lamp (`dark`); the High Table cobbles, rounds of pale stone, the most moon.
- **Something to remember on every screen**: along the way somebody really walks, wherever only ground would be seen, the generator lays something low (`LIE`: a fallen tree, a camp with embers, a broken cart ...), never two of a kind within 42 m. Check with stills every 12 m: `tour --stops=x:z,x:z,...`, half a second each.
- **What one sees is solid, or low**: `the_built_area_reads_back_and_names_known_meshes` lists everything higher than 0.62 m that one could walk through, and everything solid that is invisible. Its list of exceptions only shrinks.
- The gatehouse shows how far one is: eight candles on an iron frame, one for each finished place, and the room grows brighter with each.

## Crooked houses (`tools/artgen/oldhouses.py`, `view/homes.rs`)
The look of act 1: houses built by hand that nobody has kept straight. The Lych Lane (ten kinds, thirteen houses) and the Almonry (sixteen kinds, 39 houses) are built of them; the rest of act 1 follows with the same parts.
- **A new house is a line in `HOMES`**: a body (`gable`, `long`, `barn`, `byre`) with its size, seed and lean, and what is put on it: lean-to, gablet, hood, chimney, doors, windows, ivy; walls of plaster, boards or
  field stones; roofs of thatch, shingles or slabs. All is bent as one at the end (`bent`), so nothing comes apart. A house may be turned by up to 14 degrees and mirrored; no twin stands beside its twin.
- **Three meshes each**: `_w` walls, `_r` roof with chimney, `_s` a few boxes that only throw the shadow. The first two hold only what the camera can see of them.
- **What hides somebody gives way, and only that.** A part knows for every quarter of a metre of floor how far south the spot is that covers it (`Veil`); it turns to a grid when a good part of somebody is behind it. So behind a house the
  roof goes and the front stays, and whoever stands before a house changes nothing.
- **What one sees is solid**: `plan(name)` is the ground a house takes, sheds and chimneys too; the pieces of the map tool ask for it. `a_crooked_house_stands_where_its_walls_are` compares it with the meshes,
  `the_houses_of_the_lane_are_solid_and_hold_nobody` runs against every wall from 48 sides. Leave 1.6 m between two solid things, or none at all.
- **Ruined since the tables are bare** (`fallen`, `torn`, `shell`): the same house with something gone. `breach` says where a wall ends, `holed` where a roof does, `rafters` and `rubble` what is left and what came down,
  `void` is the dark behind a gap. That dark is what keeps a fight before a ruin readable: no lit room, no furniture to be seen in it. What has fallen stays within the plan or below the knee.
  In the lane only the last two houses are ruins; in the Almonry the west is whole, two in the middle have fallen in, and in the east only the bakers' house is lit.
- Low walls are field stones without mortar (`oh_wall`, `oh_wall_b`, a third of the triangles of `ruin`), in `area.py` for the whole lane and the Almonry.
- Houses between the places are `plots` (docs/MAPS.md; `Plot`, `lay_lane` and `lay_almonry` in `tools/maps/act1.py`, in metres of the map). `tools/maps/gaps.py`, which `act1.py` calls, names every
  gap under 1.6 m, every pack, find, way or step that loses its room, whatever is cut off, and twins in one picture: before the map tool runs.
- **The Almonry's edges** are thorn, with field stones where an edge runs straight for 5.5 m (`openland.py`); of the walls round its yards some are hedges, some field stones (`of_stone`). Its halls have lost their
  roofs: to the north stand bays of timber and plaster (`oh_bay` and three more, 2.25 m, 1 250 to 1 400 triangles), broken more the further east.
- The hedge of lane and Almonry (`laneprops.py`) sags and bulges between its ends, and no piece is as high as the next; as many triangles as before, and the solid line is where it was.
- Fences are `rails`: they stop feet, not shots. Doors are shut to be seen: a latch, or a beam in irons.
- Smoke and lit windows only where somebody lives. Around the houses the generator strews nothing of its own.
- As most windows of the Almonry are dark, its stones are a little paler than in the lane (`pale`), and more moon comes through the clouds (`RENTS`, both in `openland.py`), but nowhere within 14 m of a pack: there a pale floor would flash with every stroke.
- Hunger: tables laid with empty plates, a cold oven, empty sacks, a garden dug over for the last root, a rack without hay, a threshing floor swept to the last grain (`THINGS`).
  In the Almonry a table of five metres with nothing on it, a hatch with an empty tray, baskets without bread, bowls in a line on the ground: all low, or solid, and none of it bright.

| | triangles, walls + roof + shadow | KB |
| --- | --- | --- |
| dwelling, with lean-to and dormer | 4 140 + 4 307 + 72 | 221 |
| barn | 3 394 + 5 131 + 72 | 248 |
| byre | 2 820 + 834 + 36 | 78 |
| the far one | 3 679 + 3 216 + 48 | 181 |
| empty cottage, with a shed | 4 018 + 1 828 + 60 | 163 |
| tall one, with a stone shed | 5 188 + 2 911 + 60 | 219 |
| low one, with a shed | 4 289 + 2 753 + 72 | 177 |
| ruin, fallen in | 4 059 + 2 835 + 48 | 169 |
| ruin, half gone | 4 488 + 1 860 + 48 | 169 |
| ruin, four walls and rafters (not placed yet) | 3 756 + 167 + 12 | 78 |
| before: a house of five bays | 22 000, all of them in the shadow, too | 7 to 28 a part, 5 parts |

Far (960 x 540), picture + shadow map, before and now, at the same places (render.sh, `tour`):

| | before: draws; triangles | now: draws; triangles |
| --- | --- | --- |
| 40,106 | 73 + 49; 82 000 + 124 000 | 75 + 48; 75 000 + 97 000 |
| 32,100 | 70 + 34; 75 000 + 197 000 | 75 + 36; 93 000 + 194 000 |
| 47,104 | 76 + 48; 96 000 + 167 000 | 78 + 49; 104 000 + 155 000 |
| 40.5,95.2, behind the dwelling | 77 + 45; 127 000 + 185 000 | 84 + 46; 141 000 + 179 000 |

So five houses cost about what one long one did: a little more in the picture, less in the shadow.

The rest of the lane, counted in the same way (`tour`, far):

| | before: draws; triangles | now: draws; triangles |
| --- | --- | --- |
| 52,191, the first house | 82 + 46; 140 000 + 157 000 | 71 + 38; 102 000 + 110 000 |
| 58,95, by the thorn | 93 + 60; 191 000 + 289 000 | 89 + 50; 186 000 + 224 000 |
| 113,41, the first ruin | 55 + 39; 66 000 + 228 000 | 63 + 38; 63 000 + 191 000 |
| 99,33, the second | 85 + 47; 154 000 + 321 000 | 83 + 44; 131 000 + 285 000 |
| 40,106, the farm | 78 + 54; 79 000 + 104 000 | 79 + 49; 80 000 + 97 000 |

The Almonry, in the same way:

| | before: draws; triangles | now: draws; triangles |
| --- | --- | --- |
| 66,97, before the hatch | 65 + 48; 131 000 + 216 000 | 69 + 54; 100 000 + 117 000 |
| 132,26, the bakers' house | 71 + 48; 145 000 + 193 000 | 67 + 38; 113 000 + 139 000 |
| 112,92, the first ruin | 95 + 39; 328 000 + 540 000 | 85 + 40; 184 000 + 220 000 |
| 166,56, the far end | 81 + 47; 190 000 + 233 000 | 82 + 46; 152 000 + 199 000 |
| mean of 90 places all over the map | 72 + 41; 144 000 + 187 000 | 76 + 42; 151 000 + 164 000 |
| the dearest of them | 362 000 + 483 000 triangles | 272 000 + 374 000 |

The Gatehouse, in the same way, 28 places all over it (three candles lit on the frame):

| | before: draws; triangles | now: draws; triangles |
| --- | --- | --- |
| 14,2, before the hearth | 58 + 52; 160 000 + 135 000 | 58 + 41; 87 000 + 65 000 |
| 18,10, on the steps | 56 + 60; 129 000 + 155 000 | 55 + 52; 72 000 + 80 000 |
| 15,22, by the well | 40 + 73; 106 000 + 178 000 | 50 + 75; 70 000 + 98 000 |
| mean of all | 48 + 51; 111 000 + 127 000 | 48 + 46; 69 000 + 67 000 |
| the dearest of them | 168 000 + 180 000 triangles | 94 000 + 98 000 |


## Rooms built by hand (`tools/artgen/halls.py`)
The insides of act 1: the Gatehouse is a room of this sort, the Cloister, the Scriptorium and the Graveyard (below) are built with the same parts.
- **A room is a line in `ROOMS`**, and `area.py` then puts up that instead of bays: `pieces` (what stands round it), `open` (edges that get field stones and fences; where a door of the map is, nothing), `beams`, `swap` (what its things are made of),
  `floors` (other floors within one), `ways`, `spots`, `candles`. The game's data know nothing of it: nobody, no step and no solid line moves, so saves do not either.
- **Walls come in stretches, not in bays** (`Stretch`): five to nine metres as one mesh, out of `plaster`, `planks`, `masonry`, `window`, `shelf`, `joists`, `post`, `brace`, `plate`, bent as a whole by `settled`. Two that lean against each other are two houses that
  were joined; no two are equally high. One draw call for three bays, and about half the triangles of the old ones.
- What lies on the floor and never hides anybody (rugs, sacks of straw) is one mesh (`rags`): one draw call, not five.
- What is cut off so that one sees in (`side`, `sill`) ends raggedly: posts sawn at any height, stones, a plate with a length missing. `front` is the same house from its yard: a low front and a roof of slabs, no higher than the floor behind it allows
  (a metre of height covers 1.44 m).
- **A beam lies over nothing that lives or is looked at** when one stands in the middle of the room: in the Gatehouse it bows round the dog's basket and has broken off before the beds.
- **Beams** (`Beam`, names with `beam_`) are two parts of a `home`. They are thin, so they never cover "a good part" of anybody; they give way at a touch instead (`Veil::touches`), before whoever lives and before every rim of a warning, each half on its own.
  Their posts stand on the walls, outside of the ground one walks on.
- **Worn floors** (`worn` in the recipe of the ground, `view/painter.rs`): `walks` finds the shortest ways between the places named in `ways`, round everything solid; there stones and boards are paler and smoother, and nothing grows. Joints wander by up to a quarter of a
  metre, one stone in nine has sunk in, one in seven is cracked, a board may have split. All of it in the painted square: no mesh, no draw call. A map without `worn` is painted to the pixel as before (`what_is_painted` prints a number for each map).
  On an open map its ways are those of the map (`cloisters.worn`). `pale` in the same recipe makes slabs, cobbles and gravel so many steps lighter (`FLOOR` of a map's generator).
- `crooked(of, seed)` makes of a thing that stood straight one that somebody without a plane has made. `tools/maps/gaps.py <map>` looks at a room against the last commit, and whether a wall or post stands further in than feet are stopped.

## The Cloister (`tools/artgen/cloisters.py`)
Pale stone, arcades, moonlight: hewn stones set by hand, every face a little out of line (`ashlar`: two triangles for a face, two for its top, and the dark behind it).
- **Nothing that stops feet has moved.** `lay` follows the edge of the ground, rounds its steps off towards the solid and puts up stretches along that line, turned as it runs: to the north arcades and walls, to the south and where the solid is thin what is no
  higher than a hip (`low`), at the sides `along`. What is left over of a step gets fallen stone (`heap`). So a map laid out on a grid of 2 m no longer looks like one. `openland.py` asks for it instead of its own edges; `standing` makes of a free wall a broken arcade.
- **`arcade`**: bays of their own breadth and height, each with a fate: `whole`, `open` (its crown is gone), `stub` (only columns), `blind` (walled up). Behind them the walk, its slates, rafters where they are gone. No stretch twice within 15 m, if there is another that fits.
- **Houses** (`STONE`, `HOUSES`) are crooked houses of the same stone, all of them within what is solid on the map anyway.
- `SWAP` says what the old things are made of here; `LEFT` what somebody has left: benches with two hollows, rows of bowls, sandals by a door; `strew` lays fallen arches and footings into the grass where nothing else would be seen. Names and strokes are scratched
  into some walls, behind the arches of the refectory stands the long table with empty bowls. All that lies in the open is low enough to step over, and looks it.
- The moon falls through the arches of the courts (`windows`), and finds more of the ground than elsewhere (`MOON`).

Far, 91 places all over the map, before: 71 + 38 draws and 196 000 + 185 000 triangles on average, 404 000 + 666 000 at the dearest of them; now 69 + 37 draws and 159 000 + 45 000, 192 000 + 101 000 at the dearest. Reduced flash in two fights there: at most 5.6 % raw, 6.6 % still over 0.1 s. A square of its ground takes 16 ms instead of 12 (median), the slowest 28 as before.

## The Scriptorium (`tools/artgen/stacks.py`)
A great library gone quiet and hungry: shelves that sag and lean, timber and plaster between them, warm islands of candles in brown dark.
- **`bay`** is one stand of shelves with a fate (`full`, `thin`, `bare`, `fallen`, `bowls`, `burnt`); `books_`, `free_`, `rack`, `side_`, `low_` put them together to stretches of 2.3 to 6.7 m. A book is one face, a little crooked, and its upper edge, with the dark
  behind it; they come in sets, and lean into the gaps. Three bays cost 1 300 to 2 600 triangles instead of 12 000.
- `lay` follows the edge of the ground as in the Cloister, with pieces of its own, and puts heaps of books into the steps that are left over (one mesh, turned any way, so that the engine draws them in one call). `standing` makes the free walls:
  seen from the front shelves back to back, seen along them either racks or desks of chained books. `tools/maps/gaps.py scriptorium` looks at all of it.
- **Each room has one thing** (`rooms`): bowls in line round a candle and sandals in two rows at the door; shelves that lean on each other like dominoes; footprints of ink and pages on a line in the copying hall; a kettle with bindings in it in the bindery;
  trees that bear pages in the garden under the open roof; charred shelves; the valley with its seven tables on one hide; the desk on legs of books, with every book on the laying of tables open before it; shelves of bowls before the stair.
  Between them `strew` lays one of five low things wherever a picture would show only boards.
- `HOLES`: where the ceiling has come down there is moonlight, rubble, and rain (`dry` is the rest of the room).
- **Its own shade**: `"palette": "ramps_books"` (`BOOKS` in `palette.py`): the dark end of wood, earth, stone and leather is brown there, not blue. Strong red is left to the warden and the warnings: carpets on a `worn` map are faded brown and threadbare where
  people walk, and behind the walls of a room that is `shut` one sees joists in the dark, not land.
- What is lower than 0.62 m here, and the lamps, throw no shadow (`flat` in `view/area.rs`): half of the draw calls of the shadow map.

Far, 132 places all over the map, before: 66 + 34 draws and 134 000 + 165 000 triangles on average, 205 000 + 296 000 at the dearest of them; now 66 + 31 draws and 73 000 + 37 000, 86 000 + 55 000 at the dearest. Reduced flash in two fights there (14 s): at most 7.7 % raw, 5.0 % still, 6.8 % still over 0.1 s, nowhere more than 3 changes in a second.

## The Graveyard (`tools/artgen/graves.py`)
The Sisters' Graveyard: dark grass, leaning stones, a few warm islands; field stones in the west, hewn and fallen stone the nearer the way to the Cloister is (`Round.near`).
- **`edges.py`** lays what stands round the ground, here, in the Cloister and in the Scriptorium: one `lay`, and a `Pieces` for each that says which pieces there are for north, south and the sides, how long, how often, and what goes into a left-over step.
  A new map needs only a `Pieces` of its own.
- **`rocks`** is a wall of field stones out of flat faces (a stone: seven round a hump, and its upper edge): a fifth of the triangles of the round stones in `oldhouses.py`. `field`, `knee`, `row`: north, south, and a wall one looks along. `slab_` is one
  upright stone: its outline worn, damp below, light on its edge.
- **The 610 stones that stop feet are where they were**; `SWAP` says what each kind looks like, and the part of the map (`chosen`) which of two it is: no two parts are alike, and no picture has more sorts in it than it can pay for. The poor lie under their spoons.
- **Each place has one thing**: the crypt is three houses that were one, tipped over and sunk in each its own way (`rolled`), and behind its open door sits somebody who eats; the chapel has its window without glass and an altar laid for five with one bowl turned over;
  six angels hold out bowls, hide their faces or have lost their heads; the terrace has a wall of niches with a clean bowl in each; eight graves are open round a cloth on the grass; the gravedigger lives under coffin lids; the vault has the wall of skulls; the gate is two towers
  that have moved apart.
- Floors: `worn` as in the Cloister; `patched` lets grass and earth into every paved place, `LEFT` lays stones with names askew into it.
- `tools/maps/gaps.py graveyard` looks at it from both sides: nothing that looks solid may stand where one walks (tombs, angels, trunks and houses, too), and wherever feet are stopped something has to be seen (`unseen`).
- What is lower than 0.62 m here throws no shadow (`flat` in `view/area.rs`), as in the Scriptorium.

| far | before: draws; triangles | now: draws; triangles |
| --- | --- | --- |
| 126,95.5, the chapel | 71 + 50; 185 000 + 145 000 | 72 + 47; 105 000 + 51 000 |
| 72,55.5, the crypt | 62 + 46; 154 000 + 113 000 | 65 + 31; 109 000 + 39 000 |
| 178,119, the terrace | 69 + 43; 154 000 + 239 000 | 76 + 40; 100 000 + 58 000 |
| 170,20, the gate | 64 + 53; 169 000 + 324 000 | 69 + 54; 106 000 + 76 000 |
| mean of 145 places all over the map | 82 + 51; 213 000 + 253 000 | 80 + 46; 113 000 + 66 000 |
| the dearest of them | 421 000 + 646 000 triangles | 147 000 + 129 000 |

Reduced flash in two fights there (12 s each, `render.sh pack --soft`): at most 2.3 % raw, 1.2 to 3.3 % still, 3.3 % still over 0.1 s, nowhere more than 3 changes in a second.

## The High Table (`tools/artgen/hightable.py`)
The highest hall of the act and its last: the roof has gone, the windows stand open, the ribs of the vault reach for what they held.
- **Free walls are tables.** What the map calls a wall, 1.1 m broad and up to 18 m long, is a long table where it lies across the picture: `DEAD` has a cloth, a bowl for each and lights burnt down, `NOTHING` is bare and paler where the plates stood, short ones
  have been turned over to hide behind (`overturned`). Some that run up the picture are tables seen from their end (`UPRIGHT`), the others broken walls. One table is two or three pieces of two sorts.
- **`hall`** is a stretch of the great wall: bays with what is in them (`trace`, a window with some of its tracery; `open`; `feast`, the supper painted on the wall, its faces scratched out; `hearth`; `server`; `rack`, everything washed up and put away), a shaft between two bays, and on it
  what is left of its ribs (`rib`). Where the solid behind it is less than 6.4 m deep stand the lower walls of the Cloister, to the south a railing (`low_`), at the sides `side_`, in the steps what fell out of the vault.
- **The keeper's place**: the door under a window like a plate with seven bowls of glass, four of them left; to both sides of it the high table with places for six: five have sat down, one has put its head on the table, one holds its bowl up for more, one chair is free. It is seen whole at the
  upper end of the court; in its middle, where one fights, there is only floor: nothing is strewn there (`strew`). The leaves of the way out hang in that door; `Area::ways` knows by the mesh's name that it needs no piers of its own.
- **`plates`** in the recipe of the ground (`plate` in `view/painter.rs`): rounds of worn stones, rings about a middle, with a hollow for each of seven bowls. They took the place of the perfect rosettes here; no other map has them. Where a stone is missing one sees the floor below.
- Floors: slabs in uneven fields where rooms were (`HALLS`), cobbles in the yards, grass and earth wherever nobody walks (`patched`).
- The part of the map decides which sorts of wall there are (`Round.north`). What is lower than 0.62 m throws no shadow here, either.
- Which clouds there are is chosen (`CLOUDS`): the moon stands over the keeper's court and not where the packs wait, as every stroke lights up a pale floor in the moon. `MOON` and `FLOOR` are lower than in the Cloister for the same reason.

| far | before: draws; triangles | now: draws; triangles |
| --- | --- | --- |
| 102,19, the keeper's wall | 50 + 17; 137 000 + 106 000 | 48 + 16; 74 000 + 34 000 |
| 118,106, the long table laid for the dead | 69 + 39; 169 000 + 226 000 | 70 + 36; 73 000 + 54 000 |
| 54,104, the kitchen and the bare table | 80 + 44; 170 000 + 335 000 | 69 + 27; 74 000 + 28 000 |
| 22,149, the scullery | 70 + 28; 100 000 + 126 000 | 67 + 29; 81 000 + 51 000 |
| mean of 132 places all over the map | 67 + 30; 129 000 + 162 000 | 67 + 26; 72 000 + 40 000 |
| the dearest of them | 319 000 + 428 000 triangles | 92 000 + 65 000 |

Reduced flash, the keeper's whole fight (24 s, `render.sh boss --area=high_table --at=102,28 --camera=far --soft`): at most 4.9 % raw, 4.3 % still, 7.1 % still over 0.1 s. Two packs there (12 s each, `render.sh pack --soft`): 4.9 % raw, 4.7 % still; still over 0.1 s
8.3 %, and 11.5 % in two pictures of one of them, when a bowl is poured out (before: 12.3 % in four). Nowhere more than 3 changes in a second.

## The Undercroft (`tools/artgen/undercroft.py`)
The cellars under the abbey, where one sees only as far as one's lamp: everything worth looking at lies within a few steps of the ways. Low, broad and crooked, with the earth of the court coming in from above.
- **`vault`** is a stretch of wall: low round arches (`wedges`) between squat half pillars that still hold the stumps of their ribs, and behind each arch what was put away there (`inside`: `skulls`, `bowls`, `casks`, `dark`, `sitter`, `brick`, `roots`, `shore`, `niche`). Over it one sees the
  cut through the ground: earth, stones, roots. Where somebody could stand behind it there is `stub`, to the south and round the pool `kerb`, at the sides `flank`, in the steps what fell out of the vault.
- **Free walls are what fills a cellar** (`KINDS`): `casks` on their bed, `ossuary`, bones stacked like firewood with the heads on top, `crocks` in a trough for salt, and `carcass`, a length of the vault that came down in one piece. They are seen from all sides, as most lie aslant.
- **Pillars**: four, round and fat, strapped and propped, patched with a light in it, fallen; a part of the map has two of them. Between some, one arch of the vault is left (`span`, a pair of beams as in the Scriptorium, which gives way at a touch).
- **Each place has one thing**: the choir behind the Choirmaster (rows of skulls, all with their mouths open, a bowl for each), one bay of the vault that still stands in the pool with candles floating round it, four tuns with a small door in them, the novices' cells with their days
  scratched in the wall, the larder on both sides of the stair to the High Table.
- **Its own shade**: `"palette": "ramps_cellar"` (`CELLAR` in `palette.py`): shade is the black of a pond, stone the colour of tallow. Floors are trodden mud, slabs where there were rooms (`HALLS`), cobbles here and there.
- Here one first saw that lamplight fell on the wrong side of walls; now it is right on all of act 1 ("The side light falls on").
- Nothing is strewn where one fights (`fought`). What is lower than 0.62 m throws no shadow here, either, nor do the heaps.
- Candles are drawn by squares of 40 m now, on every map (`CANDLES` in `view/area.rs`); before, all candles of a map were drawn in every picture, 330 triangles each.

| far | before: draws; triangles | now: draws; triangles |
| --- | --- | --- |
| 142,45, the choir | 36 + 39; 142 000 + 187 000 | 42 + 34; 70 000 + 51 000 |
| 66,60, the nave | 28 + 38; 91 000 + 141 000 | 40 + 39; 53 000 + 46 000 |
| 110,107, the pool | 31 + 25; 92 000 + 82 000 | 37 + 22; 44 000 + 33 000 |
| 160,131, the wine cellar | 33 + 30; 105 000 + 93 000 | 37 + 28; 41 000 + 34 000 |
| 24,20, the foot of the stair | 35 + 25; 143 000 + 104 000 | 39 + 22; 50 000 + 31 000 |
| 44,116, before the tombs | 39 + 34; 118 000 + 114 000 | 45 + 30; 68 000 + 39 000 |
| mean of 147 places all over the map | 34.3 + 26.6; 107 000 + 108 000 | 36.1 + 22.6; 51 000 + 35 000 |
| the dearest of them | 182 000 + 214 000 triangles | 83 000 + 55 000 |

Reduced flash: a whole fight with a boss where the Choirmaster stands (24 s, `render.sh boss --area=undercroft --at=142,52 --camera=far --soft`; the demo only has the Wheelbearer): at most 4.9 % raw, 6.1 % still, 6.8 % still over 0.1 s. Four packs (12 s each, `render.sh pack --soft`): at most 6.2 % raw, 4.3 % still;
still over 0.1 s 8.0 %, 9.4 %, 10.2 % and 11.1 %, the last two in five pictures each, when a bowl is poured out (before: 16.0 % in fifteen, and 10.4 % raw). Nowhere more than 3 changes in a second.

## What stands about (`tools/artgen/loose.py`)
Crates, jars, barrels, sacks, stools, tables, beds, fences, shrubs, candle stands, hay, carts, coffins and the lift: meshes `lo_...`, in the eight maps of act 1 and nowhere else.
- **The old thing's name goes, the place stays.** The map's data still say `br_crate` or `cart`; `put`, which `area.py` calls last of all, writes another mesh into `area.json` for whatever is in `OLD`. Nothing else in that file changes, neither place nor turn.
- **As large as before**: within 13 cm in breadth, height and depth (`a_crooked_thing_is_as_large_as_the_straight_one`). So what stops feet, what hides somebody and what breaks stay true.
- **Which of them stands where** follows from the place on the map (`chosen`), and so does what is left of it (`Piece::new`): everybody sees the same. Within 22 m there are no more sorts than before, as every sort costs a draw call; only barrels and haycocks, of which many stand together, differ from their neighbours.
- **Parts**: `board` (never equally broad, its end splintered if asked), `lathe` (thrown or stuffed by hand, a shade for every face), `folds` (sacks), `solid`, `wheel`, `put_in` (something built by itself, set down in something else), `leans` (how it has settled). Flat faces, seen from all sides.
- Hunger in small things: bowls in the straw of a crate, a tap with nothing behind it, a cart with seven empty bowls, a spoon on a coffin.
- **What is left** (`lo_w_...`) is told by kind: a coffin opens to both sides, a cart leaves its wheels, a barrel opens like a flower. What was long lies where it stood. What is lower than 0.62 m throws no shadow (`lies_low` in `view/area.rs`).
- **Lamplight**: the faces run as those of every other map do; `TURN` at the head of the file turns them all over when they are written, as `lit` does in the Undercroft.
- Triangles, before and now: crate 1 944, 336 to 604; barrel 840 to 1 374, 273 to 293; stack 6 236, 1 540 to 1 960; cart 3 204, 1 144 to 1 313; haycock 2 360, 873 to 953; bed 1 800, 372 to 443; lift 1 040, 974. Jars, stools, coffins and candle stands cost about what they did.

Far, before the things there are to break (mean of so many places):

| | places | before: draws; triangles | now: draws; triangles |
| --- | --- | --- | --- |
| Gatehouse | 5 | 42.0 + 47.2; 64 200 + 69 900 | 42.0 + 43.2; 61 700 + 65 300 |
| Lych Lane | 45 | 71.3 + 42.0; 111 600 + 206 900 | 70.7 + 39.8; 108 500 + 201 900 |
| Almonry | 60 | 75.2 + 45.7; 109 200 + 155 000 | 75.0 + 43.0; 104 200 + 146 800 |
| Graveyard | 60 | 77.2 + 46.2; 65 300 + 64 500 | 76.7 + 45.2; 64 600 + 63 200 |
| Cloister | 41 | 70.4 + 42.2; 64 700 + 54 600 | 69.9 + 39.7; 60 400 + 48 300 |
| Scriptorium | 60 | 65.7 + 32.9; 48 900 + 40 000 | 65.4 + 30.9; 48 000 + 37 800 |
| Undercroft | 48 | 37.8 + 25.0; 50 700 + 36 400 | 37.8 + 23.3; 49 800 + 33 900 |
| High Table | 26 | 67.2 + 29.8; 53 300 + 44 000 | 66.9 + 27.0; 48 900 + 37 100 |

Everything within 9 m broken at once, at six such places: in that moment 2 to 4 draws more in the picture than with the old things at most, afterwards up to 3, in the shadow 5 to 10 fewer; triangles fewer every time.

## Ironwork and what one finds (`tools/artgen/ironwork.py`, `view/finds.rs`)
The last straight things of act 1: lamps (three sorts), braziers (two), the anvil, the coach, the cart whose axle has gone, the fallen lectern, chests and pots. Made of the parts of `loose.py` and by its rules; act 2 keeps the old meshes (`lantern`, `brazier`, `anvil`, `broken_cart`, `find_...`).
- **Light and flame stay**: the pane of a lamp hangs .40 to the side at 1.70 m, a fire burns at 1.08 m, where `area.py` puts the light. What stands for `lantern`, `brazier` and so on is in `loose.OLD` like everything else; the map's data do not change.
- **Chests and pots** are put there by the game and not by the map: `finds::meshes` says which, by act. A chest is boards between two straps of bronze with a lock of gold, open it has one piece left in it; all three pots keep the red line round the belly, by which one tells them from the
  jars that only break. As large as those of act 2 (`what_one_finds_in_act_one_is_as_large_as_elsewhere`). Of pots that stand together every second one is another: two sorts in one picture.
- **Hay is wet**: the ramp of its field (`mould`) and not that of straw.
- The door of the crypt is two wings of boards in straps of iron (`porch` in `graves.py`).

Triangles, before and now: lamp 1 518, 364 to 478; brazier 3 428, 606 and 769; anvil 588, 378; coach 9 484, 2 158; broken cart 4 376, 1 324; lectern 3 168, 422; chest 996, 698 (open 708, 769); pot 426, 159 to 254. The front of the crypt's porch has 838 instead of 703.
Far, before every lamp, fire, coach, cart, lectern and haycock (mean of so many places):

| | places | before: draws; triangles | now: draws; triangles |
| --- | --- | --- | --- |
| Gatehouse | 3 | 46.3 + 49.0; 67 000 + 72 100 | 46.3 + 49.0; 65 000 + 70 100 |
| Lych Lane | 24 | 72.6 + 39.9; 107 600 + 183 900 | 72.8 + 40.1; 105 500 + 181 200 |
| Almonry | 18 | 72.3 + 43.3; 82 500 + 131 400 | 72.6 + 43.3; 80 000 + 127 900 |
| Graveyard | 8 | 72.0 + 44.8; 68 000 + 63 900 | 72.0 + 44.8; 63 400 + 59 000 |
| Cloister | 35 | 72.0 + 43.1; 66 100 + 53 400 | 72.1 + 43.1; 63 400 + 49 500 |
| Scriptorium | 6 | 67.0 + 30.5; 52 200 + 40 800 | 67.0 + 30.2; 48 500 + 37 000 |
| High Table | 3 | 62.7 + 25.0; 58 800 + 39 500 | 63.0 + 24.7; 55 900 + 35 200 |

At the worst of these places 3 draws more than before. Haycocks: mean luminance 0.13 before, 0.075 now, on a field of 0.033. Six places of act 2 with lamps, fires, an anvil, a broken cart and the walls of the root cellar: not one pixel differs.

## Things that break (`tools/artgen/loose.py`, `view/breaks.rs`)
What stands is one mesh below 1.45 m; struck, it leans; broken, one flat mesh lies in its place until the place begins anew, and 5 to 14 bits fly for a second or two (`Fx::toss`, never more than 110 in the air).
Wood, clay, straw and cloth look whole; stones that will not hold have a crack. A jar of oil has a flame at its mouth. Everything within 9 m broken at once, far view, draw calls before, in that moment, afterwards:
Almonry 66, 77, 68; undercroft 26, 36, 25; graveyard 66, 75, 73; scriptorium 43, 53, 43; in the shadow up to 7 more for that moment (`render.sh tour --smash=1`). Reduced flash, oil and a cart in the lane: most 9.0 % raw, 6.4 % still.

## Daylight and open country
An area with `"palette": "ramps_day"` and `"land": true` (`rowanfall.json`): `tools/artgen/land.py` puts up hedges, dry-stone walls, hurdles, ropes, barns and trees and writes the recipe; ground, shade and plants are painted in the game.
- `resolve` has a branch for the sun: warm light, shade filled by a violet sky, no shafts, lamps at half strength. Crowns, hedges and walls throw their shade into the painted square. The sun lamp takes the direction of `moon`.
- Plants are drawn cards, 12 bytes each, that come with the square they are rooted in and go with it (`view/flora.rs`). Squares are wanted 6.5 m further south than the picture: a crown is seen before its foot. `foliage.gdshader` moves them and opens the crowns over the hero and up to seven others.
- Warnings on the floor get a black, pale, black rim by day; ground next to a foe is drawn darker. Straw stands out from straw by that, and because the field is browner than the folk.
- The rim of a warning always wins: every effect, blade of grass and other warning leaves its line free (`godot/shaders/warned.gdshaderinc`, `Fx::hot_rims`); only bodies and things lie over it. Inside a warning flames are lower and fewer. A new effect shader includes that file and calls `on_rim` first; its material goes into `Fx::cleared`.
- Whoever fights on bright ground is dark: the drove road's cattle are tarred, the Drover's coat is black. Gold is for what belongs to us.
- `tools/artgen/drove.py` turns the map tool's words (`ground`, `paths`, `masses`, `hedges`) into this daylight for act 2, and lays out the Rowan Inn. `grows` and `hens` in its `area.json` come with `View::mended(0..=7)`.
- Effects (`view/fx/harvest.rs`): `fx.gust(dir, warn, secs)`; `fx.burn(p, half, secs) -> id` for each square that catches fire and `fx.regrow(id)` when stubble stands there again; `fx.slick(p, r, secs)`; `fx.lob("pm_cask", a, b, secs)`; `fx.furrow(a, b, half, secs, hot) -> id` and `fx.mend(id)`; `fx.tremor(p, r, secs)`.

## Made things: figures without a skeleton (`view/beast.rs`)
`Stookling`, `HurdleRam`, `Gleaner`, `Pressman`, `Rookwife`, `Rook`, `Tatterjack`, `OldHarrow` are stiff parts (`tools/artgen/beasts.py`) that one function per creature puts together for every drawing.
Feet are placed by the distance walked, knees found by two-bone geometry. `Act::of(foe, attack)` names the motion for an attack of `foes.json`; the mark lands when `act` says so.
States to set on the figure: `lit` through `ignite()` (burns; Old Harrow turns to charcoal), `posed` (Tatterjack among the scarecrows; his pail turns now and then), `flock` (rooks at home, 0..=7).
They fall to pieces when killed; Old Harrow sinks down first (2.6 s).

## Water before sunrise (Saltmere)
- One number moves the sea (`View::tide`). The painter gives with every square, for every second pixel, the level at which it is covered and at which it is deep; the ground shader makes the foam line, the damp strip that dries, and shallow water that lets the sand show through. Deep water does not: that difference is information for the player.
- The sky is painted into open water in `resolve.gdshader`; reflections are marched only in tiles that something can be mirrored in (`view/mirror.rs`).
- The Shallow Twin is class 14: the figure as the eye sees it, turned over at its feet, flat tones, no outline, the sky mixed in. Only `glass_arm` and the blade are bodies.
- Whoever swims decides alone how deep they lie (`Now::wet`): Strandling and Tidewife. Everybody else sinks in by `Figure::wade`.
- `Fx::spout(p, r)` is a column of water, `Fx::wave` is a wall of water where there is a sea.
- Skin (`skin`, `skind`) takes little of the blue of night and shade.

## Area description
`godot/assets/areas/<name>.json` -> `tools/artgen/area.py` -> `godot/assets/gen/area/<name>/`. After any change of either file run `area.py <name>.json`: it makes one file, `area.json`.

| Key | Meaning |
| --- | --- |
| `geometry` | object, or the path of another JSON file: `walk` (polygons `[[x,z],...]`, may overlap), `spawns` (`id`, `x`, `z`). Unknown keys are ignored |
| `courts` | `rect` [x0,z0,x1,z1], `floor` slab / garden / cobble / ledger, `north` arcade / glass / ossuary / ruin, `south` railing / parapet |
| `features` | `roses` [x,z,r], `ledgers` [x,z,(w,h)], `puddles` [x,z,rx,rz] |
| `windows` | groups of moonlit lancets on the floor: `x`, `z`, `n`, `w`, `h` |
| `props` | [mesh, x, z, yaw, scale] |
| `lights` | `candles` [x,z,n,spread], `lantern` [x,z,side], `brazier` [x,z], or a raw light |
| `ground`, `paths`, `masses`, `hedges`, `pieces` | open maps, written by the map tool: kinds of ground, ways, what is solid, walls within, places with a name |
| `indoors`, `dark` | nothing grows, no rain; as far as one's own lamp |
| `wetness`, `fog`, `look`, `weather`, `moon` | share of puddles, fog at the walls, tints, rain |

Walls are placed by the builder from the polygon edges: tall towards the north, low towards the south. A tall wall hides 1.44 m of floor behind it for each metre of height: leave **4.5 m**
between a court and the one north of it. What can hide the hero (`occl`) turns into a grid while he is behind it. Slanted edges get a low wall; they are not tested with a real area.

## The Pouring (the words: HUNGER.md)
`pour.gdshader` finds the height of the wave along the line of sight, so it stands up from the floor and hides feet; dark wine (`plumcloth`) with a torn rim (`shell`), never green, gold or red.
Behind it a film of every other pixel dries within 2.6 s. `Fx::feast(a, b, r)` sends out both waves and lays the table of two. In the game: `--pour=18.2` pours in that second, `--pour=again` lets friends do it every ten.
`Poured` says whose it was: `Own`, `Friend` (a quarter lower, every other pixel, a darker rim, dry after 1.8 s, no shaking), `Splash` (what nodes and relics do: half as high, hardly any drops) and `Feast`.
**A Feast has one pale rim**, round all of it: a wave has none where it is inside the other one (`other` in the shader), nor what was poured before once the Feast has come past it (`under`), nothing splashes there, and it has
no second line behind the first. Inside there are only dark seams, so that the red of warnings is the brightest thing on the floor.
The table hides nobody: of its cloth one pixel in four is drawn, of the arms and cups every other one (`thin` in `figure.gdshader`), so whoever stands behind it and the rims on the floor are seen through it.
Reduced flash, 1280 x 720 at 30 a second, raw, most between two pictures, near: Pouring 7.6 % by night (`crowd --alone`), 8.2 % by day (`harvest --alone`); Feast with both its waves, as in the game, 8.7 % by night and by day, far 3.0 %.
There the Feast's wave is lower and half-drawn as well. In a fight of the running game (two wardens, the Almonry, far, 26 s with two Feasts; `SOFT=true scripts/video.sh friends ... --pour=again`): during the Feasts 3.3 %, and 5.7 % before
they had one rim; most of all 7.8 %, when neither pours; still at most 7.6 %.

## Reduced flash
Wired through `Fx::soft`. No white figures, crescents and stars capped below white, light swells over 0.1 s to 60 %, a bolt's light over 0.25 s to 0.9 instead of at once to 2.4, lightning redrawn 4 times a second instead of 15,
no candle flicker, dimming eased, half the shake. By day light swells even less. A warning goes away in 0.4 s instead of 0.14 s, its front line is half as wide (`calm` in `telegraph.gdshader`), and the card of a boss
opens evenly over 0.7 s. In both modes nothing flashes the whole screen, only one struck figure at a time turns white, for 0.06 s, and what gives way before somebody (`Thing::faded`) does so over 0.25 s: a wall of pale straw gone at once is a flash.

Limit: under 10 % of the picture changes by a tenth of full brightness from one picture to the next. Two ways to count it, on squares of 40 px:
- **raw**, `scripts/measure.py flash`: the same place of the screen against the last brightness that counted. A walk over pale cobbles counts too, although nothing flashes.
- **still**, `scripts/measure.py still`: a square counts only if it also differs from the same place in the world, that is after the picture before has been shifted by what the camera moved.

The real game with `--smoke=solo`, one player, one fight each, every step of 1/30 s a picture:

| | pictures | still, most | still, over 0.1 s | raw, most | raw, more than 3 changes in a second |
| --- | --- | --- | --- | --- | --- |
| The Reeve | 1187 | 6.8 % | 15.3 % | 21.2 % | 4.5 % |
| Mother Rook | 2087 | 8.5 % | 10.2 % | 16.5 % | 1.7 % |
| Old Harrow | 1739 | 7.5 % | 20.5 % | 26.4 % | 1.9 % |
| Out of the burning barn | 1025 | 6.2 % | 10.1 % | 12.0 % | 0.2 % |

Far (960 x 540), 38 s of Mother Rook, 1141 pictures: still at most 4.0 %, over 0.1 s 4.9 %, raw 7.7 %: flashes are as large as before, the picture is larger.

The skills (`--crafts`, 18 of the 36, one fight in the Lych Lane each, 79 pictures of each): still at most 3.1 %, over 0.1 s 4.7 % (Half Moon), raw 4.1 % (Warden's Leap); more than 3 changes in a second on 1.5 % (Grave Salt).

What is above a tenth over 0.1 s is a large warning that spreads over the floor, or a ring that runs outwards, once each time. The change of a map is not in the table: its fade is in `game/mod.rs`.
Review scenes with `--soft`, raw: at most 9.7 % (nova, night), 9.5 % in the stubble; at dawn on open water 9.5 % (spouts), 8.3 % (breaker), 7.8 % at most for the other attacks of the Tidewife that were measured, under 3 % for her people.
These were taken before the points above.

## Cost (counted, never timed: there is no GPU on the build machine, so no frame rate is known)
Texture reads per pixel in `resolve` (648 x 368), mean / 95 % / most, with the painted ground: `scripts/render.sh <scene> <out> --reads --stats --quality=..`, then `scripts/measure.py reads`.

| | High | Medium (no reflections) | Low (also no shafts, 2048 shadow map) |
| --- | --- | --- | --- |
| `crowd`, night, 40 enemies and a warden, nothing wet in view | 18.1 / 31 / 56 | 18.1 / 31 / 56 | 17.2 / 30 / 55 |
| `harvest`, day, plants, 23 figures | 22.7 / 36 / 50 | 22.7 / 36 / 50 | 21.6 / 35 / 49 |
| `tour`, cloister 66,169, wet stones | 25.7 / 99 / 183 | 16.9 / 24 / 27 | 15.9 / 23 / 26 |
| `tour`, High Table 60,60, wet stones | 28.2 / 99 / 146 | 13.6 / 18 / 25 | 12.7 / 17 / 24 |

Near against far, High (648 x 368 and 968 x 548 pixels, 2.2 times as many): reads mean / 95 % / most; draw calls and triangles, picture + shadow map:

| | near, reads | far, reads | near, draws; triangles | far, draws; triangles |
| --- | --- | --- | --- | --- |
| `crowd` | 17.5 / 27 / 41 | 14.8 / 26 / 42 | 86 + 60; 362 000 + 259 000 | 93 + 60; 377 000 + 274 000 |
| cloister 66,169 | 25.7 / 99 / 182 | 23.1 / 96 / 182 | 44 + 24; 152 000 + 79 000 | 64 + 27; 180 000 + 95 000 |
| High Table 60,60 | 28.2 / 99 / 152 | 29.8 / 99 / 180 | 43 + 13; 56 000 + 28 000 | 56 + 23; 78 000 + 84 000 |
| lych lane 84,190 | 19.7 / 42 / 162 | 22.5 / 96 / 162 | 48 + 29; 107 000 + 187 000 | 67 + 33; 122 000 + 290 000 |
| rowanfall 120,90 | 17.5 / 20 / 24 | 17.0 / 20 / 24 | 40 + 22; 176 000 + 70 000 | 54 + 29; 201 000 + 102 000 |

So a pixel costs the same, and far costs what its 2.2 times as many pixels cost. (Counted before the line round the warden was closed at night, which adds a read or two at his edge.)

So the reflections are the only thing that makes a pixel dear, and only where something is wet: there High reads up to seven times as often as Medium. The shafts cost one read.
As reported by the engine, picture + shadow map: crowd 83 + 60 draw calls, 362 000 + 259 000 triangles; harvest 77 + 59, 335 000 + 246 000 (plants are among them, two triangles a card); an empty place 43 + 13 to 44 + 24.
The visible ones are drawn twice, by the depth/normal pre-pass and the colour pass.
A warden is 6 meshes (4 pieces, weapon, cloak) where it used to be 3: four wardens cost 12 more draws in the picture, 12 more in the shadow map and 3 more for the second drawing of the local one,
if the engine merges none of them. Six standing side by side took it from 60 objects to 53 draw calls, scenery included.
Saltmere, High, mean / 95 % / most (not measured again): causeway at half tide 27.8 / 105 / 165, flats at high water 40.4 / 106 / 152, its six enemies 49.6 / 114 / 168, Tidewife 40.9 / 103 / 186. Open water costs more on average, not at the peaks.
Passes: shadow map, depth + normals, colour, copy of the picture, resolve, tone mapping, enlargement (from how Godot's Forward+ works, not measured).
At most 64 lights in the picture, 8 per 16 px tile, 8 shadow bodies per light. Skinned vertices are the likeliest limit on weak hardware: 3 000-5 000 per enemy, 16 000 for the boss.

## Tools
- The ramp table holds 128 (`R` = class * 64 + ramp % 64, the rest in `G` as 8 * (ramp / 64)); 61 are used.
- `tools/artgen/build.sh` rebuilds all generated art. Ramp numbers are baked into the meshes: after a change of the palette always run all of it, and add new ramps at the end.
- `scripts/render.sh <scene> <outdir> [WxH] ...` renders `gallery crowd boss tour hud beasts harvest harrow outfits` without the game; options are in its head; `tour --walk=x:z,x:z --speed=6` goes along a road.
- `scripts/strip.sh` makes contact sheets; `scripts/measure.py crawl|flash|still|reads|colours` gives the numbers above.
- `*.kpng` are PNG files under another name, so that Godot neither imports nor strips them. An export preset must include `*.kpng,*.kmsh,*.kanm,*.json` under `assets/gen`.
