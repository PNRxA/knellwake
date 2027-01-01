# Audio

**Nobody has listened to these files yet.** They were made, picked and checked by measurement and by looking at spectrograms.
That finds a silent, clipped, late, mistuned or badly looped file. It does not find an ugly one, or one that sounds like
something else than its name. Somebody has to play them all; most in doubt are the voices (`hurt`, `death`, `idle`,
`wheelbearer/intro`, `phase`), `ui/bag_open` and `world/candle`; in act 3 `eel_father`, `people/fenn` and `children`, `oarsman/ram`, `thing/bottle`;
of slice 5 (2027-01-01) `bowl/full` and every other hum of the rim (is it warm, or a tone generator?), `novice/alarm`, `hero/flask_drink`, `event/dry_*`;
in the second round of acts 1 and 2 `people/tree_call` and `tree_down`, `relic/bellows`, `ui/trade_open` and all new music;
in act 2 the animals (`strawbeast`, `mother_rook`), `weathercock/crow`, `toper` and
`house/fiddle_loop`; in act 1 the murmurs of `people`, `house/novices_loop`, the notes of the Choristers,
`dog` and `penny`; in Rowanfall the animal voices (`old_harrow`, `hurdle_ram`, `rook`),
`gleaner/topple`, `tatterjack/reveal`, `hero/bloom` and `world/smith` (the hiss of the quench may be missing).

## For the game
`godot/assets/audio/manifest.json` lists every sound under `sounds["category/name"]`:

| Field | Meaning |
| --- | --- |
| `files`, `seconds` | the variants and their lengths; pick one at random, not the same twice running |
| `volume_db` | suggested volume. Files are equally loud within a category, so this alone makes the mix |
| `loop`, `loop_start_s`, `loop_end_s` | play from 0 to the end of the file (= `loop_end_s`), then go on from `loop_start_s` (Godot: `loop_offset`). The seam is baked in: no crossfade needed |
| `key`, `bpm`, `meter`, `loop_bars`, `first_beat_s` | music only; `meter` is beats in a bar, 4 if missing. `first_beat_s` is an estimate (about 20 ms) and may be half a beat out in slow pieces |
| `count_first_s`, `count_every_s` | `mini_boss` and `choirmaster` only: its strong beat, see below |
| `pitch` | sounds with a note |
| `prompt`, `date`, `credits`, `also_from` | where it came from. `credits` counts unused takes too; `also_from` names raw material, whose prompts are at the end of the file |

One-shots are mono, for playing at a place; music and world beds are stereo. Ogg Vorbis, 44.1 kHz.

| Category | Loudness | Files |
| --- | --- | --- |
| relic | -22 LUFS (loudest 400 ms) | one-shots |
| hero, skill and all enemies not named below | -20 LUFS (loudest 400 ms) | one-shots |
| stookling, rook, cockler: many at once | -23 LUFS (loudest 400 ms) | one-shots |
| graftling | -22 LUFS (loudest 400 ms) | one-shots |
| elite, step, thing, break, nest_root | -19 LUFS (loudest 400 ms) | one-shots |
| strawbeast | -19 LUFS (loudest 400 ms) | one-shots |
| the_heap, choirmaster, the_reeve, harbourmaster | -18 LUFS (loudest 400 ms) | one-shots |
| novice, windfall | -21 LUFS (loudest 400 ms) | one-shots |
| people, dog, penny, house | -22 LUFS (loudest 400 ms) | one-shots |
| bowl, event, wheelbearer, old_harrow, tidewife, mother_vetch, mother_rook, eel_father | -17 LUFS (loudest 400 ms) | one-shots |
| world | -22 LUFS (loudest 400 ms) | one-shots |
| ui | -26 LUFS (loudest 400 ms) | one-shots |
| loops that are not music | -26 LUFS integrated | `*_loop`, `hero/area_linger` |
| music | -18 LUFS integrated | `music/*` |

Very short clicks stay up to 4 dB below: their peaks may not go higher.

## The warden's voice
`voice_a` is the woman, `voice_b` the man: the same seven names, equally loud. The body is separate, in `hero/`, and is always played along.

| Moment | Voice | Body |
| --- | --- | --- |
| wounded | `hurt` (5) | `hero/hurt` |
| a heavy blow | `effort` (4), about every second or third time | the blow itself |
| dodge | `dodge` (3), breath only, about every third time | `hero/dodge` |
| goes down | `downed` (2) | `hero/downed`: the fall, the bowl rolls away on its rim |
| stands up again | `revive` (2) | `hero/revive`: the glow |
| breathes spores | `cough` (3), at most every 2 s | none |
| new level, Feast | `cheer` (3) | `hero/level_up`; with `bowl/feast` |

`hero/hurt`, `hero/downed` and `hero/revive` no longer have a voice in them. No voice was cloned and no person named: each take is a new
voice from the same description. Takes were picked by pitch to fit together, and most of the man's are lowered by 8 to 15 %. Whether each set sounds like one person needs an ear.

## The key is D
All that has a note shares **D minor** with the music (A = 440 Hz). Later areas should stay on D as well (D minor, dorian, phrygian).

**There is no bell any more, nor a chime, nor a gong** (docs/HUNGER.md, slice 5). What carried the notes of the bells is a **wooden bowl**: struck with a spoon and choked at once (`knock`), a bar of wood (`note`),
or a wet thumb going round its rim (`rim`, `hum`), which swells and is let go. Never a blow with a long, falling tone after it: that is what makes a bell. Around it: clay cups set down, a cloth shaken out, a table top set on
its trestles, drops, and many people breathing out. Measured over all one-shots: what still fades
evenly and slowly after a beginning are voices, thumps and the hum, each one note with its overtones. Of struck metal there are left the blows on armour (`hero/hit_iron`), the Weathercock and the Thurifer's censer: dull, and gone within a second.

| Sound | What | Plays when |
| --- | --- | --- |
| `bowl/full` | 1 s: a drop, a spoon on the rim, and the rim hums on D4 and D5 | the bowl is full |
| `bowl/pour` (5) | 1.15 s: its weight, the wet slap, a low wave that runs off, a last drop | the Pouring, one's own |
| `bowl/pour_friend` (3) | the same from some way off, without the weight | a friend pours |
| `bowl/feast` (4) | 4.4 s: two at once, a cloth over a long table, seven cups, a long breath, D3 A3 D4, and one last cup | a Feast. The music steps back by 5 dB |
| `bowl/weak` (4) | 0.35 s: a knock on the empty bowl, two drops | the button while it is not full |
| `bowl/splash` (6) | 0.3 s: a handful on stone | small splashes of skills and relics, a friend's too; one in 0.25 s |
| `bowl/again` (2) | the Pouring through a wall | Second Helping, a second later |
| `bowl/point` | spoon on the rim, twice, D5 A5 | somebody points at a place |

**How clear the full bowl is.** Measured, not guessed: a fight mixed from the game's own files at its own levels (one warden, four or five enemies, music; and the same 1.6 times as dense), the cue laid into it at 60 places, band by band
against what masks it. The bell that was here before stood 10.8 dB above the mask (median; 6.0 dB in the worst tenth) for 0.33 s, and was heard clearly in 88 % of the places. `bowl/full` stands 16.4 dB above it (11.9) for 0.70 s, in 100 %.
In a take of the game itself (two wardens, the cloister, with its music) it stood 19 to 24 dB above what else was heard, five times; the fights were thin at those moments.
In the same way, old and new: Feast 28 and 34 dB, Pouring 25 and 23, friend pointing 11 and 15, turning tide 14 and 16, level up 21 and 20, downed 21 and 18, novice 28 and 18, rare drop 10 and 12, relic 15 and 18.

## Telegraphs
All start at full strength within 0.05 s and last at most 0.6 s. Each has its own band: gaunt a cage rattle around 2 kHz, mourner a steel shing
around 8 kHz, penitent an iron groan around 600 Hz, the Wheelbearer a ratcheting wooden creak below 1.5 kHz. `measure.py` fails if two of
those met together share more than 65 % of their energy by band. Keep them louder than everything but the hero's own hits.

| Rowanfall | Telegraph |
| --- | --- |
| Stookling | bright straw crackle around 9 kHz, light |
| Hurdle Ram | hoof scrape and snort around 550 Hz |
| Gleaner | two wooden clacks, high then low, around 1.8 kHz |
| Pressman | groan of the press around 400 Hz |
| Rookwife | one hoarse croak around 1.7 kHz |
| Rook | wing flutter around 2.3 kHz, light |
| Tatterjack | ringing whetstone stroke, 3 kHz and up |
| Old Harrow | chains jerk tight, snort; `old_harrow/rear` for the stamp |
| Pallbearer | two hollow knocks on the lid, around 600 Hz |
| Candler | flame flares up, around 1 kHz |
| Cockler | clatter of shells around 4.5 kHz, light |
| Creelman | squeaking rope and wicker around 7.5 kHz |
| Netmender | wet net jerked tight around 2.1 kHz |
| Grey Angler | very short deep croak around 650 Hz |
| Shallow Twin | flicked glass, 1.2 to 2.4 kHz |
| Strandling | gurgle around 320 Hz |
| The Tidewife | anchor chain runs out; `tidewife/spout_warn` for the spout |
| Boxhound | growl through leaves, around 1.1 kHz |
| Trellis-Crawler | ivy torn off a wall, around 2.2 kHz |
| Pitcher Monk | deep wet gulp around 520 Hz |
| Skepbearer | a knock on straw, then angry bees around 850 Hz |
| Shriekroot | a small breath drawn in, around 3.6 kHz: the scream follows |
| Graftling | two clicks of a knife around 8 kHz, light |
| Heartroot, Mother Vetch | wood under tension, 1.4 and 1.8 kHz |
| Novice | a gasp around 1.1 kHz, then it runs; `novice/alarm` at the goal |
| Delver | spade dragged over stone, around 3 kHz |
| Scrivener | a quill screeches once, around 3.8 kHz |
| Thurifer | chain gathered up, 6 kHz and more |
| Chorister | breathes in, a dull vowel around 420 Hz |
| The Heap | bones cock like a ratchet, below 1.2 kHz |
| Choirmaster | the baton twice through the air, around 1 kHz |
| Drover | the iron rings on his pole rattle dully, 4 kHz and more (they jingled before), and the pole knocks; `drover/whistle` for the whistle |
| Straw Cattle | snort and tearing straw, around 1.5 kHz: they run |
| Weathercock | iron feathers fan open, 2 to 4 kHz; `weathercock/crow` for the wind |
| Toper | a wheezing breath, around 1.2 kHz |
| The Reeve | a scale pan drops, around 2 kHz |
| Mother Rook | one very deep croak, below 1 kHz |
| Salt Saint | salt crackles and grows, around 8.6 kHz; `salt_saint/gaze_loop` (A5) while it sees you |
| Oarsman | four breathe in and lift their oars, around 1 kHz |
| Buoyman | a chain slips, around 2 kHz |
| Wrackman | weed swung round three times, below 1.1 kHz |
| Harbourmaster | a key grates, 7 kHz and more |
| Eel Father | water boils and a deep gulp, around 500 Hz |

## Rowanfall: what is for what
Every kind has `idle`, `telegraph`, `attack`, `hurt`, `death`. Beyond these:

| Sound | Attack or moment |
| --- | --- |
| `stookling/flare` | `flare` |
| `hurdle_ram/charge`, `crash` | `charge`; it ran into something and lies open |
| `gleaner/sweep`, `topple` | `sweep`; off balance, she falls |
| `pressman/cask_throw`, `cask_burst`, `tread` | `cask` at the end of its wind-up and where it lands; `tread` |
| `rookwife/send`, `call_home` | the same attacks; `attack` is `scold` |
| `tatterjack/pose`, `reveal`, `leap` | now and then while it poses, the only hint; the pose ends; `leap` |
| `old_harrow/plough`, `attack` | `plough` and `fire_plough`; `swing` |
| `old_harrow/rear`, `stamp` | wind-up and landing of `stamp`, `stamp_hard`; `stamp` for `tremor` too |
| `old_harrow/chaff`, `stumble`, `ignite`, `burn_loop` | `chaff`; tripped by a furrow; the phase in which he burns begins; as long as he burns |
| `world/gust_warn`, `gust`, `wind_loop` | the 1.6 s before a gust; the gust; the open field, louder during a gust |
| `world/fire_start`, `fire_loop` | stubble or brushfire; once for all burning squares, by how many are near |
| `world/smith`, `stash`, `gold_spent`, `waypoint`, `travel`, `ui/learn`, `ui/forget` | as named; `waypoint` when it opens |

## Act 2: what is for what
| Sound | Moment |
| --- | --- |
| `drover/whistle` | begins with the wind-up of `whistle` (1.3 s) and is its whole announcement: one long note from D7 upwards |
| `strawbeast/telegraph`, `attack` | startled; `stampede`. `idle` while they potter |
| `strawbeast/content` | the ribbon cows, now and then while they follow and in the barn. `step/cow_bolts` when one runs from a Pouring, `step/cow_home` for each that arrives |
| `weathercock/crow`, then `world/wind_turn` | the wind-up of `crow`; when the wind has turned. `weathercock/hop` to another post |
| `windfall/roll_loop`, `bump`, `burst`, `wasps_loop`, `baked` | rolls; `bump`; struck; as long as its cloud lives; fire has reached it. `windfall/idle` tells what is inside |
| `toper/attack`, `fall`, `home` | `swipe`; `fall`; The Drunk is home |
| `the_reeve/attack`, `seize`, `tithe`, `reckoning` | `rod`; `seize`; each hit of his; `reckoning`: a C sharp, a half-tone below everything else, on purpose |
| `the_reeve/count`, `spill` | exactly 3.000 s, stop it when he is struck; everything is spilt |
| `mother_rook/wing`, `branches`, `attack`, `grounded` | `wing`; `branches` land; `peck`; the nest tree is felled. Its roots: `root/hurt`, `root/death`, `root/grow` |
| `people/jory`, `haw`, `oldman`, `woman`, `hungry` | one murmur when a text opens. In the data Aunt Haw is `villager_a` and Berrin Holt, the miller, is `villager_b`: `haw` and `oldman`. `toper_home` is `toper/home`, `ribbon_cow` is `strawbeast/content` |
| `thing/mill_loop`, `grind_loop`, `mill_stop` | the wheel; inside, while the flour is ground; the wheel stops or starts |
| `step/bread`, `thing/knock`, `people/hungry` | bread is given; at a door; those who are hungrier |
| `thing/beam_fall` | flight from the barn, with `world/fire_loop` and `old_harrow/burn_loop` |
| `step/post_in` | each of the three posts, with the Pouring that drives it in |
| `thing/field_gate`, `straw_search` | gates; ricks and heaps that hide something |
| `world/table_missing` | every two to four minutes on the open maps, from far away and to one side: where supper should be laid, a bench is pulled up and one empty plate set down (not wired) |

**The inn gets livelier.** `step/someone_home` for each person who comes back, `house/roof_mend` with it. After the first, `house/inn_two_loop`; after the third, `house/inn_full_loop` instead, and
`house/fiddle_loop` from the barn. Music: `safe_place` as long as Jory is alone; then `rowan_inn`, which has the same tempo and key (72 BPM, D major), so change on a beat. Now and then `house/oven`, `hens`, `sign`.

| Map | Ambience | Music |
| --- | --- | --- |
| `drove_road` | `world/drove_road_loop` | `drove_road_explore`, `drove_road_combat` |
| `rowan_inn` | `world/rowan_inn_loop`, inside also `house/hearth_loop` | `safe_place`, then `rowan_inn` |
| `orchards` | `world/orchards_loop` | `rowanfall_explore`, `rowanfall_combat` |
| `root_cellar` | `world/root_cellar_loop` | `rookery_explore` |
| `mill_brook` (it has no ambience of its own name) | `world/orchards_loop` and `world/brook_loop` | `drove_road_explore`, `drove_road_combat` |
| `rowanfall` | `world/rowanfall_loop` | `rowanfall_explore`, `rowanfall_combat` |
| `rookery`, `tithe_barn` | `world/rookery_loop`, `world/tithe_barn_loop` | `rookery_explore`, `drove_road_combat`; `mother_rook`; flight: `old_harrow_phase2` |
| `threshing_hill` | `world/threshing_hill_loop` | `rookery_explore`, `rowanfall_combat`, `old_harrow` |

There is no rain in act 2: turn `world/rain_loop` off. `world/wind_loop` on top only where a gust or the Weathercock's wind blows.

## The Cloister's late comers, and Saltmere
| Sound | Attack or moment |
| --- | --- |
| `pallbearer/attack`, `lid`, `block` | `maul`; `lid`; a blow from the front that the lid stops |
| `candler/attack`, `spill`, `rekindle` | the attacks `embers`, `spill`, `rekindle` |
| `cockler/rise` | comes out of the sand |
| `creelman/set`, `snap` | sets a creel; it closes on somebody. A creel that is broken: `creelman/hurt` |
| `netmender/alone` | the other one has died |
| `strandling/stranded` | now and then while it lies on dry ground |
| `tidewife/attack`, `anchor`, `drag` | swings the anchor; it hits the ground; it comes back |
| `tidewife/wade`, `dive`, `swim_loop` | steps at low tide; goes under; as long as she circles |
| `tidewife/spout_warn`, `spout`, `wave`, `call`, `stranded` | as named; `call` when she calls the water |
| `world/tide_warn`, `tide_in`, `tide_out`, `tide_loop` | a cask knocks twice, the sea is drawn in, D4 swells: 6 s before the turn; the foam arrives; the water leaves; quietly for the 12 s it moves |
| `hero/step_sand`, `step_wade`, `world/current_loop`, `world/raft` | bare flats; shallows; deep water; a raft lifts off or settles |

## Acts 1 and 2: the second round
Made on 2026-12-26. "Instead of" is what the game plays there until it is wired; an empty field means silence.

| Sound | Moment | Instead of |
| --- | --- | --- |
| `windfall/telegraph`, `hurt`, `wasps_out`, `sting`, `wasps_gone` | its skin swells; struck; the swarm comes out; a wasp has stung you (limit: one in 0.5 s); the cloud is over | `windfall/idle`, `burst` |
| `nest_root/idle`, `telegraph`, `attack`, `hurt`, `death`, `grow` | the four roots of the nest tree; `grow` when they are back after 20 s | `root/*` |
| `mother_rook/roots` | attack `roots` | `root/grow` |
| `mother_rook/send_warn`, `send` | attack `send`: announced, and the rooks fly out | `rookwife/send`, lowered |
| `mother_rook/flap` | attack `flap` | `mother_rook/wing` |
| `mother_rook/fall`, `rise` | the last root is cut: the tree goes and she falls, 3 s (then `grounded` only when she is thrown off balance); she is up again | `grounded` |
| `the_reeve/collection_warn`, `collection` | attack `collection`: both pans tipped out over the floor, over a C sharp, a half-tone below you, on purpose | |
| `the_reeve/full`, `sway`, `summon` | his scales are full; now and then, in turn with `idle`; attack `summon` | |
| `old_harrow/gather_warn`, `gather`, `blaze` | attacks `gather` and `blaze` | `rookwife/send`, `old_harrow/chaff` |
| `wheelbearer/summons`, `skulls`, `quake` | attacks of these names | `phase`, `slam` |
| `hero/hit_straw` | a blow on `stookling`, `gleaner`, `tatterjack`, `drover`, `strawbeast`, `ribbon_cow`, `toper`, `old_harrow` | `hero/hit_flesh` |
| `hero/hit_wood` | on `hurdle_ram`, `wine_barrel`, `candle`, `root`, `nest_root` | `hero/hit_flesh` |
| `hero/hit_cloth` | on `mourner`, `candler`, `novice`, `scrivener`, `thurifer`, `chorister`, `choirmaster` | `hero/hit_flesh` |
| `hero/hit_bone` (it is there) | also on `the_heap`, `delver` | `hero/hit_flesh` |
| `thing/beam_crack`, `beam_land` | with the mark of a beam; when it lands. `beam_fall` holds both and is spare then | `beam_fall` |
| `thing/stone_loose`, `stone_land` | the same for falling masonry | `world/door` |
| `thing/pot_break` | a pot | `thing/wall_break` |
| `world/shrine_light` | a wayside shrine | `event/brazier_light` |
| `world/fire_wall_loop`, `fire_wall_surge` | the fire behind you in the flight, from its place; when it jumps on | `world/fire_loop` |
| `world/barn_burning_loop` | ambience of the tithe barn while it burns, instead of `tithe_barn_loop` | |
| `world/fire_out` | a fire goes out, a brazier too | |
| `people/tree_call`, `tree_shake`, `tree_down` | Aunt Haw in her tree: when somebody comes within 12 m, then every 8 to 15 s; she climbs down | |
| `thing/hurdle_shut`, `hurdle_rattle`, `hurdle_open` | the hurdle on the road to the sea: when Osk says that it is shut; somebody walks against it; for the update with act 3 | |
| `step/cup_1`, `cup_2` | a cup is taken up: the table it belongs to answers, D and A | `ui/step_done` |
| `step/two_tables` | the end of act 2: far away the Cloister's table is laid, Rowanfall's, the Cloister's, at 0, 3 and 6 s. Start `music/harvest_home` 7 s after it begins | |
| `thing/take`, `put` | any other thing of a task is picked up, or is where it belongs | |
| `ui/trade_ask`, `trade_open`, `trade_lay`, `trade_agree`, `trade_done`, `trade_off` | the request; the table; either side changes; one side has agreed; done; broken off or refused | |

**What wardens wear.** One sound for each thing instead of the sound of its rule. Limit each to one in a second, `scale`, `quill` and `chaff` to one in 0.6 s.

| Relic or charm | Sound |
| --- | --- |
| The Reeve's Scale, Mother Rook's Quill, The Core of the Windfall, Jory's Last Button | `relic/scale`, `quill`, `fruit`, `button` |
| Ember in a Tin, Rowan Weathercock, Stove Door, Little Straw Man, A Pair of Bellows, Bag of Chaff | `relic/ember`, `gust`, `stove` (with the cast of Hallowed Ground), `straw_man`, `bellows`, `chaff` |

**More variants.** Steps on grass, earth and wet stone have 9; blows on flesh, bone and iron 7 to 9; most enemies of acts 1 and 2 have 4 or 5 `idle`, 5 or 6 `hurt`, 5 `attack` and 4 `death`; the
wardens' voices up to 10 `hurt` and 9 `effort`; Jory, Tamsin, Osk and Maud 7 to 10 murmurs. They were chosen by measurement among new takes.

### Music: two tunes for each long map
A map takes about 20 minutes. Play the first tune three times round, let the second follow on a beat in 4 s, and so on; after a fight go on with the other one. In a fight take the two in turn, fight by fight.

| Map | Explore | Fight |
| --- | --- | --- |
| `lych_lane` | `lane_explore`, `cloister_explore` | `cloister_combat`, `almonry_combat` |
| `almonry` | `cloister_explore_2`, `lane_explore` | `almonry_combat`, `cloister_combat` |
| `graveyard` | `graveyard_explore`, `undercroft_explore` | `undercroft_combat`, `cloister_combat` |
| `cloister` | `cloister_explore`, `cloister_explore_2` | `cloister_combat`, `almonry_combat` |
| `scriptorium` | `scriptorium_explore`, `cloister_explore_2` | `high_table_combat`, `almonry_combat` |
| `undercroft` | `undercroft_explore`, `graveyard_explore` | `undercroft_combat`, `high_table_combat` |
| `high_table` | `high_table_explore`, `cloister_explore` | `high_table_combat`, `cloister_combat` |
| `drove_road` | `drove_road_explore`, `mill_explore` | `drove_road_combat`, `orchards_combat` |
| `orchards` | `orchards_explore`, `rowanfall_explore` | `orchards_combat`, `rowanfall_combat` |
| `root_cellar`, `hollow_elm` | `barn_explore`, `rookery_explore` | `rookery_combat` |
| `mill_brook` | `mill_explore`, `drove_road_explore` | `drove_road_combat`, `orchards_combat` |
| `rowanfall` | `rowanfall_explore`, `orchards_explore` | `rowanfall_combat`, `hill_combat` |
| `rookery` | `rookery_explore`, `barn_explore` | `rookery_combat`, `drove_road_combat` |
| `tithe_barn` | `barn_explore`, `rookery_explore`; flight: `barn_flight` | `rookery_combat`, `drove_road_combat` |
| `threshing_hill` | `hill_explore`, `rowanfall_explore` | `hill_combat`, `rowanfall_combat` |

**Each boss has a piece.** `the_heap`, `the_reeve` and `mother_rook` (made anew, 83 s instead of 51 s round). The Choirmaster keeps `mini_boss`, which nobody else has then; `choirmaster` is offered in its place: the same 160 BPM and 3.000 s,
strong beat at **0.06 s** (`count_first_s`), a round of 96.000 s, and by measurement its first beat stands out clearly (the other beats have at most 63 % of its accent, in `mini_boss` up to 98 %).

**Redone.** `cloister_explore`, `cloister_explore_2`, `undercroft_explore` and `cloister_combat` were, by measurement, one long D with hardly any tune: 69 to 78 % of their energy lay on one note, and nothing changed from bar to bar.
The new ones have chords (D minor, B flat, F, C, G minor, A) and a melody by the same measure. `rowan_inn` is longer.

## Act 1: what keeps time and pitch
All of it is in the common key and exact to the millisecond; `measure.py` checks both.

| Sound | Notes and times |
| --- | --- |
| `chorister/note_1_loop`, `_2_`, `_3_` | **D4, F4, A4** (293.66, 349.23, 440.00 Hz): D minor. Loops of 3.000 s. Start all three at the same moment, each from its singer; silence one by volume, not by stopping, so that they stay together |
| `chorister/attack` | the three variants are D4, F4, A4 in this order: choose by the singer, not by chance |
| `choirmaster/downbeat` | the blow is on the first sample. Every **3.000 s** |
| `choirmaster/upbeat` | taps at 0, 0.375 and 0.750 s; start it **1.125 s before** the blow, which is the fourth beat |
| `choirmaster/fermata` | D3 D4 F4 A4, swells for exactly 2.000 s and breaks off. The next blow is silent |
| `music/mini_boss` | 160 BPM: eight beats, two bars, are 3.000 s. Its strong beat is at 0.01 s and then every 3.000 s of the file. The loop is 72.000 s long, so this stays true for ever. To fit the Choirmaster to it, let the world's beat lead: start or shift the music so that `position mod 3` is 0.01 when he strikes |
| `scrivener/letter_1` to `_8` | D4 E4 F4 G4 A4 Bb4 C5 D5, one every 0.2 s: the scale tells how near the end is. Then `scrivener/burst`, or `scrivener/wipe` if somebody stood on the last |
| `thurifer/swing_loop` | one turn, 1.700 s. It passes in front at 0.85 s: start it so that this fits the picture |
| `novice/alarm` | 1.400 s; stop it when he is caught |
| `step/shrine_1` to `_3`, `step/trestle_1` to `_3` | D4 F4 A4; D4 A4 D5. In the order in which they are lit or laid, whichever stands where |

## Act 1: the rest
| Sound | Moment |
| --- | --- |
| `delver/dig`, `dive` | `dig`; goes under the ground or comes up. `thing/grave_open` when a grave opens and each time somebody climbs out, `thing/grave_close` |
| `scrivener/attack`, `thurifer/attack` | `blot`; `drop` |
| `chorister/silenced` | a wound or a Pouring: 4 s without its note |
| `the_heap/throw`, `attack`, `embrace`, `gather` | `throw_arm` begins and lands; `embrace`; `gather` |
| `the_heap/arm_on`, `small` | somebody fell near it; no arm is left |
| `choirmaster/attack`, `broken` | `baton`; a Pouring in the beat |
| `people/tamsin`, `osk`, `maud`, `novice`, `grey` | one murmur when a text of theirs opens, not with each page |
| `dog/found`, `bark`, `whine`, `eat`, `pant` | something hidden is near; the rest as named |
| `penny/idle`, `bray`, `step`, `pack` | `pack` opens the stash; `bray` when it is full |
| `house/hearth_loop`, `kettle_loop`, `anvil`, `novices_loop`, `gate_loop` | from their places in the gatehouse; `gate_loop` is the rain outside, everywhere. `kettle`, `pour`, `quench` now and then |
| `step/iron_take`, `iron_loop`, `iron_cold` | the glowing iron: let the loop sink in pitch and loudness over the 50 s. `house/quench` when it arrives |
| `step/freed`, `book_burn`, `book_keep`, `plea` | the novices; the choice of the book; the dead monk |
| `step/lantern_loop`, `lantern_out` | from the lantern, so that one can follow it by ear; it is gone |
| `step/trestles_lost` | 12 s are over |
| `thing/*` | coffins, barrels, the wall of books, graves, rope and lift, the walled cell, spoons, keys |
| `ui/talk_open`, `page`, `talk_close`, `diary` | a text opens, goes on, closes; something new in the diary |
| `ui/choice`, `step_done`, `side_done` | a choice is remembered; a step; a side story |

| Map | Ambience | Music |
| --- | --- | --- |
| `lych_lane` | `world/lane_loop` | `cloister_explore` |
| `gatehouse` | `house/gate_loop`, `house/hearth_loop` | `safe_place` |
| `almonry` | `world/kitchen_loop` | `cloister_explore_2` |
| `graveyard` | `world/graveyard_loop` | `undercroft_explore` |
| `cloister` | `world/cloister_loop`, `world/rain_loop` | `cloister_explore` |
| `scriptorium` | `world/scriptorium_loop` | `cloister_explore_2` |
| `undercroft` | `world/undercroft_loop` | `undercroft_explore` |
| `high_table` | `world/rain_loop` | `cloister_explore`, then `wheelbearer` |

## Act 3: what is for what
The six enemies and the Tidewife are above. Beyond `idle`, `telegraph`, `attack`, `hurt`, `death`:

| Sound | Moment |
| --- | --- |
| `salt_saint/gaze_loop`, `crust`, `crust_burst`, `wash` | as long as its line of light lies on you; each layer; the fifth; water or cover takes it off. `attack` is `pillar` |
| `oarsman/attack` | `stroke`: once for a row of four, on the first sample; left row, then the right one **1.2 s** later |
| `oarsman/ram`, `lost` | `ram`; the row is broken |
| `buoyman/attack`, `slop` | `weight` lands; `clang` (in the data, until slice 6): his cask runs over |
| `wrackman/attack`, `haul`, `cut` | `tie`; `haul`; a blow on the weed |
| `harbourmaster/attack`, `open`, `whistle`, `wet` | `key`; `open`; `whistle`; he stands in water |
| `eel_father/wave_loop`, `attack`, `coil`, `spray`, `stranded` | from the place of the wave; `bite`; `coil`; `spray`; four misses |
| `people/fenn`, `fisher_a`, `fisher_b`, `children` | one murmur when a text opens; the children in the reflection |
| `house/spar`, `lamp_light`, `lamp_loop`, `foghorn` | a spar is fitted; the lamp is lit; turning the beam; the lightship lies somewhere new: D3 over D2 |
| `thing/sluice_open`, `dead_wake`, `wheel_loop` | the choice at the sluice: opened, and its dead wake; a wheel is turned |
| `thing/bottle`, `chalk`, `spoon`, `key` | bottles; the school; things found |
| `step/ebb_way` | the way to the lightship is dry; again when it will soon be shut |
| `world/flood_loop` | the spring tide behind you, louder the nearer it is |
| `world/wave_break`, `gull` | now and then: the sea wall; everywhere else |
| `step/drowned_table` | in the crypt: D3 under water. She answers with `tidewife/intro` |
| `step/three_tables`, `world/mist_lifts`, `music/epilogue` | the end: she falls, silence, `three_tables` (the Cloister at 0 s, Rowanfall at 3.5 s, hers at 7 s; D3, A3, D4), `mist_lifts` at about 8 s, `epilogue` from 12 s. It plays once, 72 s |
| `hero/step_wood` | decks, planks, roofs, bridges, in every act |

| Map | Ambience | Music |
| --- | --- | --- |
| `dunes` | `world/dunes_loop` | `dunes_explore`, `saltmere_combat` |
| `lightship` | `world/lightship_loop` | `lightship` |
| `saltmere` | `world/saltmere_loop` | `saltmere_explore`, `saltmere_combat` |
| `salt_pans` | `world/salt_pans_loop` | `dunes_explore`, `saltmere_combat`; `mini_boss` |
| `wreck_field`, `drowned_village` | `world/wreck_field_loop`, `world/drowned_village_loop` | `wreck_explore`, `wreck_combat` |
| `sea_wall` | `world/sea_wall_loop` | `wreck_combat`; the Eel Father and the flight: `flood_flight` |
| `bell_chapel` | `world/crypt_loop` | `wreck_explore`, `wreck_combat`; `tidewife`, `tidewife_high` |

## The Vetch Glasshouse
| Sound | Attack or moment |
| --- | --- |
| `boxhound/attack`, `pounce`, `death`, `grow`, `stump` | `snap`; `pounce`; falls to a stump; the last part of the 5 s in which the stump grows; the stump is destroyed (`boxstump`) |
| `pitcher_monk/attack`, `spit`, `drink`, `swell`, `burst` | `slam`; `spit`; somebody dies near it; the wind-up of `burst` (1.9 s); `burst` |
| `skepbearer/attack`, `bees`; `world/bees_loop`, `bees_scatter` | `smoke`; `bees`; the cloud that follows, louder the nearer; a Pouring scatters it |
| `shriekroot/attack` | `shriek`: this is also its death, there is no other |
| `graftling/leap`, `mend` | onto another; now and then while it rides |
| `root/grow`, `hurt`, `death` | the kind `root`: grows, is cut at, the way is free |
| `heartroot/idle`, `attack`, `death` | heartbeat; `thorns`; one protection less |
| `mother_vetch/hum` | before the fight from everywhere, and in pauses. It does not follow the beat of the music: turn that down |
| `mother_vetch/attack`, `hand_loop`, `embrace` | `lash`; as long as `hand` or `hand_back` goes round; `embrace` |
| `mother_vetch/part`, `breath`, `children`, `bloom` | `part`; `breath`; `children` and `hearts`; `inner` and `outer` |
| `mother_vetch/exposed` | the last heartroot is dead |
| `world/spores_loop`, `spores_burn`, `spores_scatter` | near a cloud; it burns off; a Pouring blows it away |
| `world/glass_fall`, `hero/step_leaves` | rarely, somewhere; feet on moss |

## Elites and events, in every area
| Sound | Moment |
| --- | --- |
| `elite/appear` | the first time one is near |
| `elite/echo` | twice-served: the second blow, the stack of plates jolts, with the attack's own sound a little quieter |
| `elite/cauldron_sway`, `cauldron_ward`, `cauldron_burst` | gorged: walks; a blow throws nobody; a Pouring bursts the cauldron and all fall |
| `elite/candle_loop`, `snuff`, `stand_up` | candlebound: the candle that stays (louder towards the end); snuffed; it stands up again |
| `event/begin`, `done`, `lost` | any event |
| `event/dry_strain` | The Dry Cup: every 6 to 10 s while it runs |
| `event/dry_answer_1`, `_2`, `_3` | the answer to each Pouring, 0.4 s after it: a dead blow and a few drops; half full; full |
| `event/dry_feast` | the answer to a Feast, 0.4 s after `bowl/feast`, 8 s: the great cup runs over and the whole table is laid; turn everything else down by about 8 dB meanwhile |
| `event/dry_silent` | the time has run out |
| `event/brazier_light`, `brazier_out` | Three Fires; `world/fire_loop` while one burns |
| `event/haul`, `boat_free` | The Ferryman's Rope |
| `event/bud_open`, `bud_close` | The Night Flower |

The Dry Cup is the biggest vessel of the game: D3, and the sound of something deep that fills. When it runs over, `event/done` is not needed.

## Skills and relics
By what a rule does: `blast` `hero/after_blow` (when enemies die: `hero/burst`), `push` below 0 `hero/draw_in`, `grow` `hero/thorns_grow`, `bloom` `hero/bloom`,
`bleed` `hero/bleed`, `shots` `hero/nails`, `spark` `hero/spark`, a splash `bowl/splash` (Second Helping: `bowl/again`), `heal` `hero/heal`, `boost` `hero/boost`, `cool` `hero/cool`.
Rules that go off many times a second (Sap, the Lantern of the Drowned, Widow's Thimble) should stay silent or be limited to one in a second or so.

## Music
The explore pieces of act 1 (all at 72 BPM) and its fights (all at 144) can follow each other on a beat, whichever they are; `wheelbearer` and
`wheelbearer_phase2` share 132 BPM in the same way. They are matching tracks, not stems of one recording: do not play two at full volume. The title is in free time and has no bars.
The same goes for act 2: 84 and 168 BPM. `rowanfall_*` and `orchards_*` have three beats in a bar, the rest four.

`rowanfall_explore` and `rowanfall_combat` are the same kind of pair at 84 and 168 BPM, but in three: village fiddles, plucked strings and a whistle
instead of viols. They stay on D and A and hardly use the third, so everything on D fits. `old_harrow` and `old_harrow_phase2` share 138 BPM, in four, D minor.

`saltmere_explore` and `saltmere_combat` are a pair at 60 and 120 BPM, in four, D minor. `tidewife` (low tide) and `tidewife_high` have the same length, tempo and
loop points: start both at the same moment, one of them silent, and cross-fade them with the water, at any time. The second was generated after the first,
then made dull, wide and swelling like surf by `music_loop.py`.

`glasshouse_explore` and `glasshouse_combat` are a pair at 76 and 152 BPM. `mother_vetch`, `_phase2` and `_phase3` share 112 BPM: change on a beat. Their loops are
short (43, 43 and 34 s), so change stage by stage rather than stay long in one.

`cloister_explore_2` and `undercroft_explore` have the tempo and key of `cloister_explore`, so `cloister_combat` answers all three on the beat. `safe_place` is for every safe
place of the campaign; it and `rowan_inn` are the calm ones in D major; the notes of the bowl (D and A) fit it, but the notes with an F in them do not. `mini_boss` is the Choirmaster's.

`drove_road_explore`, `drove_road_combat` and `rookery_explore` are at 84, 168 and 84 BPM, like the Rowanfall pair, so any of them can follow any other on a beat (the Rowanfall pair has three beats in
a bar, these four). They came out in D major.

`dunes_explore` and `wreck_explore` are at 60 BPM like `saltmere_explore`, `wreck_combat` at 120 like `saltmere_combat`: any can follow any other on a beat. `lightship` has the tempo of `safe_place`.
`flood_flight` is at 144 BPM. `mother_rook` is at 150 BPM in D minor.

### Is there a bell in the music?
Looked for in all 54 pieces by measurement: strikes after which three or more narrow partials that belong to no common note fall slowly. All prompts of the pieces with a plan forbid bells and chimes. **None was found, and none was made anew.**
The search is blunt: of five bells laid into each of four pieces on purpose, 8 dB below the loudest place, it found six of twenty, and one at 16 dB below. So a soft one could be there. Whoever listens may begin where most was found; seen closely
each of these was strings or a psaltery whose 7th, 11th and 13th overtones lie beside the scale:

| Piece | Seconds | |
| --- | --- | --- |
| `hill_explore` | 5, 23, 73, 107 | most of all, all the way through |
| `cloister_explore` | 14, 79, 109, 114 | psaltery |
| `harvest_home` | 15, 18, 45, 59 | |
| `high_table_explore` | 67, 70, 87, 93 | hard, slow strokes: the most like a strike |
| `cloister_combat` | 34, 68, 117, 119 | its prompt asks for *struck iron* |
| `graveyard_explore` | 15, 24, 29, 73 | bowed psaltery and harp |
| `cloister_explore_2`, `lane_explore` | 16, 28; 6, 71, 138 | |
| `wheelbearer`, `wheelbearer_phase2`, `old_harrow_phase2` | | nothing measured, but their prompts ask for a *struck anvil* |

## Licence
Read on 2026-12-25. This is a reading of the terms, not legal advice. The account was on the paid Creator plan; since 2026-12-26 it is on Pro.

- [Sound effects](https://elevenlabs.io/sound-effects-terms) (ElevenCreative Terms, Exhibit 4, updated 18 December 2026): games may use
  the output, commercially if the plan allows it, but only **combined with other material**. It may not be sold or licensed on its own, nor made
  "available as isolated audio files or samples", nor as part of a sound library.
- [Music](https://elevenlabs.io/music-terms) (updated 9 October 2026), Creator plan: for individuals; online and offline commercial use except film, TV,
  radio and "Studio Games". An indie game is allowed: under $500,000 revenue since release, from somebody whose games made under
  $1,000,000 in the last financial year. No attribution needed. A "Music Library", a collection others can download for their own content, is forbidden.
- [Prohibited use policy](https://elevenlabs.io/use-policy) (updated 9 October 2026): do not disguise that the audio is AI-generated.

**Not settled by the terms:** whether plain `.ogg` files in a public repository count as "isolated audio files". The terms do not mention source
repositories, and this could not be verified. The owner knows this and decided to keep the audio in the public repository. `LICENSE-AUDIO.md`
grants nobody any use outside the game.

Also not verified: which terms applied to the account before that day, and whether the plan carries a separate agreement.

## The flask, what breaks, and the five later skills
| Sound | Moment |
| --- | --- |
| `hero/flask_drink` (3) | 0.7 s: a cork, two gulps, a breath; a friend's from their place |
| `hero/flask_filled` (2), `flask_empty` (3) | a draught is back; lifted for nothing |
| `break/crate` (4), `table` (3), `hurdle` (3) | crates, beds and coffins; tables; fences, stools and crosses |
| `break/sack` (3), `shrub` (3), `stone` (3) | as named. Jars are `thing/pot_break`, barrels `thing/barrel_burst`, hay `thing/straw_search`, books `hero/hit_cloth` |
| `break/heavy` (3) | carts, stacks, shelves: 0.3 s of creaking, then the blow |
| `break/oil` (3), `candles` (2) | the jar and its fire in one; the stand falls and goes out |
| `break/creak` (4) | wood that has been struck and still stands (stone: `thing/stone_loose`) |
| `break/sip` (3) | a little broth runs into the flask |
| `skill/lid_up` (4), `lid_catch` (4) | Coffin Lid: lifted; it has caught a blow |
| `skill/sheet_out` (3), `sheet_pull` (4) | Winding Sheet: thrown; drawn tight |
| `skill/candle_set` (3), `candle_leap` (4) | Grave Candle: set up; a flame leaps (one in 0.3 s) |
| `skill/salt` (5) | Grave Salt: a handful, 0.17 s (one in 0.18 s) |
| `skill/ribbon_tie` (3), `ribbon_burst` (3) | Black Ribbon |
| `skill/earth_heaves` (3) | Hallowed Ground that comes later, and the leap |
| `ui/skill_learned` | a skill or a way of one can be chosen now, 1.1 s after the new level |

## Limits
The plan (Pro) has 304 minutes of music a month and a fixed number of credits. `generate.py` stops 10,000 credits before the plan's end, so that nothing beyond it is ever
charged. `measure.py` stops at 140 MB in all; music is three quarters of it. New music is encoded a step smaller (`quality` 5 in `prompts.json`).

## Credits
`tools/audiogen/ledger.json` has every paid request. Sound effects report their price (11 credits a second). Music does not: its figures
are 13.75 credits a second, measured on the account's counter.
