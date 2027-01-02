# Next update

The list from the first play by hand (0.1.1, with a pad). Points marked done are done; nothing else is begun. Causes marked "guess" have not been looked into.

## How far this goes (decided)
**Hunger takes its place in the whole project** (below): every act, act 3 and its branches (`act3-later`, `act3-art-later`), the plans for acts 4 to 7, docs, tools, tests, film. Only the game's name stays for now.
**Everything else is only for act 1 and the mechanics**: in the other acts nothing changes but what belongs to the old theme. No new houses, maps, portraits or other work there.
What all acts share (skills, the bowl, potion, things, menus, arrow, how doors work) changes for all; act 2 stays playable to its end and its tests green. Wherever a point below says acts
1 and 2, act 1 is meant, hunger apart.

## Hunger instead of the old theme: done but for the film
Decided by the owner, with the attack and the names, on 1 January: everywhere, as listed in `docs/HUNGER.md`. **The game stays *Knellwake* for now**: the name, the ids, file names and the launcher's entry are not touched; a new name is a question for later.
All eight slices are done: the attack (Pouring and Feast), saved names, words, models, icons and sounds, act 3 with both its branches, the plans of acts 4 to 7, the cover, and a test (`crates/sim/tests/old_words.rs`) that reads every text file and every file name for the old words.
Saved wardens, their steps and things go on. The plan of the ending says now where the seventh cup is (`docs/CONTENT.md`, "The ending"): the owner has not seen that yet.
Open:
* Somebody listens to the new sounds (`docs/AUDIO.md` says which are most in doubt).
* The film is of 0.1.1 and shows the old attack; its captions in `scripts/video.txt` are changed already. It is recorded anew when the maps of act 1 are done.

## Faults, first: done
1 to 5 (the pad's B, doors, gates that can't be seen, the dark before a shut gate, enemies out of nothing) are mended for act 1 and in what all acts share.
`scripts/smoke.sh doors` said of any map but the lane that a shut gate had let one through: the check was wrong, not a gate. All eleven gates and ways that wait for something are tried in `a_gate_stays_shut_until_the_last_thing_it_waits_for_is_done`, in three seconds.
Tests: `crates/sim/tests/doors.rs`, `comes.rs`; `logic/ways.rs`, `view/ways.rs`, `game/ui.rs`; in the client `scripts/smoke.sh doors`.
Mended since: whoever stood at the first waystone of the undercroft could not travel, as the Grey Cloak waits beside it and counted as an enemy (`at_peace` in `world.rs`; `one_gets_away_from_every_waystone`).
Open: the ways out of act 2 have no `door` yet (their maps are not touched): one can still walk past their pictures. What is shut there says why, too, and it does not become dark.

## Finding one's way and reading things
6. **Better directions: done.** `logic/signpost.rs` says which place, which door and where at the edge; `atlas::next`, both maps, the arrow and the mark all
   ask there (`game/guide.rs`, `view/signpost.rs`). A test goes through all of act 1, and to each of its errands, by the arrow alone.
   Open: it points straight at the place, not along the road; a guest is shown the step of the world they are in, as only that can be done there;
   errands are chosen by a button, not yet in the diary; which one is shown is forgotten when the game is left.
7. **Things side by side: done.** Bag, stash, smith, trade and on the ground (`game/cards.rs`, `logic/compare.rs`). No thing goes into one of two places yet;
   if rings come, both have to be shown.
8. **One window with tabs: done** (`game/window.rs`, `logic/tabs.rs`). Select/Tab opens it, LB and RB turn the tabs, pressing the sticks sorts the bag; Start has only
   settings, inviting, joining and leaving. Open: a try by hand with a pad, above all whether pressing the sticks is a good place for sorting.
9. **Portraits: done for act 1** (`tools/artgen/portraits.py`, `view/talk.rs`). Wat, the ghost and the dead monk have figures of their own now, and each of the six novices has the wreath of their portrait. Open: a look at all of them by hand.

## The look of act 1 (chosen: a mix)
**The owner has seen the farm and said yes (1 January): the rest of act 1 is built like it.**

Models, stages and pictures' scripts are on the branch `act1-look` (`tools/artgen/oldhouses.py`, `looks_act1.py`, `scripts/look.sh`).
**A, crooked old village**, is the base; **B, ruined since the tables are bare**, comes in more and more the nearer the cloister is, so that one sees the hunger spread:
Lych Lane nearly all A, the Almonry mixed, its far end mostly B. A fight among B houses has to be looked at first: it is busier.
* **The farm of the Lych Lane is done** (docs/STYLE.md, "Crooked houses"): five houses, solid, wall and roof apart, cheaper than before. Open: a walk through it by hand; whether the thatch is too bright;
  The piece `farm` is still what the map tool lays out; `farm_now` takes its place at the end.
* **The rest of the Lych Lane is done**: eight houses more, among them the first two ruins, before the last bend; field-stone walls; the barn yard and the garden. Open: a walk through it by hand.
* **The Almonry is done**: 39 houses where its long rows were, whole in the west, fallen in towards the cloister, halls without roofs, and hunger wherever one looks. It was rather dark:
  its stones are paler now, and more moon comes in where no pack waits. Open: a walk through it by hand.
* **The Gatehouse is done** (docs/STYLE.md, "Rooms built by hand"): three crooked houses joined, a beam across that gives way, a floor worn where people walk, a table laid with empty bowls, and the yard with the front of the same house. Nothing solid and nobody has
  moved. Open: a walk through it by hand; whether the beam is in the way of anybody's eye; the frame with a candle for every table is still the old, straight one.
* **The Cloister is done** (docs/STYLE.md, "The Cloister"): arcades, walls and houses of pale stone, laid round the ground with its steps rounded off; nothing solid, nobody and no step has moved. Open: a walk through it by hand; the
  dead trees are still the old, straight ones; open grass between the places is still mostly grass.
* **The Scriptorium is done** (docs/STYLE.md, "The Scriptorium"): walls of sagging shelves, racks, chained books, heaps, a thing to remember in every room, in brown dark. Nothing solid, nobody and no step has moved. Open: a walk through it by hand.
* **The Graveyard is done** (docs/STYLE.md, "The Graveyard"): field-stone walls, leaning stones, angels, a broken crypt, a chapel without a roof, a hut under coffin lids; nothing solid, nobody and no step has moved. Open: a walk through it by hand; the
  washing lines are still nearly the old ones; large meadows between the places are mostly grass.
* **The High Table is done** (docs/STYLE.md, "The High Table"): a great hall without a roof, long tables laid for the dead and laid with nothing, the keeper's wall with six of them at the table. Nothing solid, nobody and no step has moved. Open: a walk through it by hand;
  large floors between the tables are mostly floor.
* **The Undercroft is done** (docs/STYLE.md, "The Undercroft"), and with it all seven maps of act 1: low arches with earth on them, squat pillars, casks, bones stacked like firewood, a choir of skulls, one bay of the vault that still stands in black water. Nothing solid, nobody and no step has
  moved. Open: a walk through it by hand; `vault_pillar` is still the name in the data, and `vault_wall` stands in the root cellar of act 2.
* **What stands about and breaks is done** (docs/STYLE.md, "What stands about"): crates, jars, barrels, sacks, stools, tables, beds, fences, carts, coffins, hay and the lift, in all eight maps, as large as before; what is left of them, too. Open: a try by hand;
  of `breakprops.py` no map uses anything any more but the flying leaves, straws, twigs and wax.
* **The last straight things are done** (docs/STYLE.md, "Ironwork and what one finds"): iron lamps, braziers, the anvil, the coach, the broken cart, the fallen lectern, the chests and pots of act 1; the crypt has a door of boards, and the
  haycocks are as brown as their field. Act 2 keeps the old ones. Meshes nobody used any more are gone (`shelf...`, `glass`, `far_wall`, `vault_low`, `vault_side`). Open: a look by hand; gold, notes, wayside shrines and campfires are still the old ones.
* **Light falls on the right side of things: done for act 1** (docs/STYLE.md, "The side light falls on"): walls beside a fire are warm, and the moon lies on tops, no longer on fronts. Open: acts 2 and 3 are lit from behind as before, as they are not to change.
* Houses solid, together with fault 2. Wall and roof are parts of their own, so that only what hides somebody fades.
* 8 to 10 houses, none beside its twin. Fewer triangles than in the draft (twice those of today), simpler ones for shadows.
* Soon and cheap: floors without an even grid, smoke from lived-in chimneys, no more square orange and blue chimneys, a light at the end of each lane.

## Seeing more of the world: done in 0.1.2
Settings, Picture, "Camera distance": near (640 x 360), middle (800 x 450), far (960 x 540, the normal view). See docs/STYLE.md, "How much one sees". Open: a try on a real
graphics card, and the drawing cost of the new houses of act 1 at this distance.

## How it plays
10. **A flask of broth** instead of healing after a fight: **done** (`flask.rs` in sim and client, `docs/CONTENT.md`, "The flask"). Open: a try by hand, above all the pad's button (the left stick, pressed). Act 2 has the same rules, but nothing there was tuned for them.
11. **Skills to choose: done** (`skills.rs` and `crafts.rs` in sim, `game/skills.rs` and `game/crafts.rs` in the client; `docs/CONTENT.md`, "Skills"). Nine skills, three variants each, by level; a tab of their own.
    The tree has twelve nodes more: two for each of the five new ones, and two for a mixed set (`docs/CONTENT.md`, "growth.json"; measured there). Old saves keep all they had learned.
    Open: a try by hand, above all with the pad, and above all *At the Last Knock*, which bots play badly; act 2 was not tuned for them.
12. **Things that break: done for act 1** (`crates/sim/src/breaks.rs`, `view/breaks.rs`, `docs/CONTENT.md`, "Things that break"; the map tool puts them, `docs/MAPS.md`). Open: a try by hand; act 2 has none yet.

## From before
* Groups had it too easy: mended for packs (`docs/CONTENT.md`, "Packs for four"). At bosses four are as they were.
* **Playing by pad alone: done.** A keyboard on the screen for names, codes and gold (`logic/keyboard.rs`, `game/keys.rs`), vibration in three steps (the one table of strengths is in `logic/feel.rs`; only
  `game/feel.rs` tells the engine), and `scripts/smoke.sh pad`, a part of `short`, which goes from the first start to joining with events of a pad only.
  Open: a try by hand with real pads, above all whether the strengths are right, and on Windows and macOS.
* Act 3 (branches `act3-later`, `act3-art-later`; both are up to date with `hunger`).
* A menu for a warden's file kept aside; sounds not yet heard in the game: the Reeve's collection, `step/cup_1`, `thing/hurdle_rattle`.
