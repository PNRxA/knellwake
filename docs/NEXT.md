# Next update

The list from the first play by hand (0.1.1, with a pad). Points marked done are done; nothing else is begun. Causes marked "guess" have not been looked into.

## How far this goes (decided)
**The bells go in the whole project**: every act, act 3 and its branches (`act3-later`, `act3-art-later`), the plans for acts 4 to 7, docs, tools, tests, film. Only the game's name stays for now.
**Everything else is only for act 1 and the mechanics**: in the other acts nothing changes but what speaks of, shows or sounds like a bell. No new houses, maps, portraits or other work there.
What all acts share (skills, the bowl, potion, things, menus, arrow, how doors work) changes for all; act 2 stays playable to its end and its tests green. Wherever a point below says acts
1 and 2, act 1 is meant, the bells apart.

## No bells any more: hunger (decided)
**The owner has said yes (1 January) to the new attack and to the names in `docs/HUNGER.md` (branch `hunger`): everywhere, as listed there.**

Bells are too common a theme. **Every trace goes**, and **hunger** takes their place. **The game stays *Knellwake* for now**: the name, the ids, file names and the launcher's entry are
not touched; a new name is a question for later. Rough count of what has bells: 200 files, 39 sounds, 12 models, some music, the drawings of act 3, the film.

A sketch, to be looked at by the owner before it is built (the words may all change):
* **Why the dead are up.** Every evening a supper was laid for the dead of Orrow Vale at seven great tables, and they lay still. One winter night the seven **cups** were gone and the
  tables bare. Now they come to eat. Later it shows that they say why: *the supper never fed us, it only kept us quiet.*
* **The warden is a sin-eater**: takes in what the dead leave behind. The hand bell becomes a **wooden bowl** at the belt that fills with every blow that lands.
* **The Toll becomes the Pouring**: the full bowl is emptied; a dark wave runs out in a ring, throws off balance and cracks armour. Rules and numbers stay as they are.
* **The peal becomes a Feast**: two who pour within a second share a table for a moment: larger, stronger, and it lifts friends who are down.
* The clappers become the cups; wayside bells wayside tables; the Belfry Court the court of the high table; the Wheelbearer the keeper who turned the great spit, bound to its wheel.
  The bread queue, the kettle, *Six Spoons*, the harvest and the Reeve's tithe fit as they are and are drawn closer to it.
* Charm, relic, skill and thing names with ringing in them get new ones; what they do stays.
* **Dark, with dry humour**; no gore of eating people.

Order: a picture and a few seconds of the new attack, and the words, shown first. Then texts and names, models and icons, sounds and music (credits are there), then the houses in the
new theme. Before new houses and new texts, so that nothing is made twice. Saved wardens, their steps and things go on. At the end a test looks for the old words, the name apart.

Done: the attack (Pouring and Feast), the names that are saved, the words of acts 1 and 2 and the interface, their models and icons, the sounds of all acts, and act 3 with both its branches (docs/HUNGER.md, slices 1 to 6). Next: somebody listens to the new sounds (`docs/AUDIO.md` says which are most in doubt), then slice 7, the plans.
The tapes of `sight` have to be recorded anew (they are of protocol 6, now it is 14).

## Faults, first: done
1 to 5 (the pad's B, doors, gates that can't be seen, the dark before a shut gate, enemies out of nothing) are mended for act 1 and in what all acts share.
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
9. **Portraits: done for act 1** (`tools/artgen/portraits.py`, `view/talk.rs`). Open: figures of their own for Wat, the ghost and the dead monk; the novices look alike.

## The look of act 1 (chosen: a mix)
**The owner has seen the farm and said yes (1 January): the rest of act 1 is built like it.**

Models, stages and pictures' scripts are on the branch `act1-look` (`tools/artgen/oldhouses.py`, `looks_act1.py`, `scripts/look.sh`).
**A, crooked old village**, is the base; **B, ruined by the silence**, comes in more and more the nearer the cloister is, so that one sees the silence spread:
Lych Lane nearly all A, the Almonry mixed, its far end mostly B. A fight among B houses has to be looked at first: it is busier.
* **The farm of the Lych Lane is done** (docs/STYLE.md, "Crooked houses"): five houses, solid, wall and roof apart, cheaper than before. Open: a walk through it by hand; whether the thatch is too bright;
  The piece `farm` is still what the map tool lays out; `farm_now` takes its place at the end.
* **The rest of the Lych Lane is done**: eight houses more, among them the first two ruins, before the last bend; field-stone walls; the barn yard and the garden. Open: a walk through it by hand.
* **The Almonry is done**: 39 houses where its long rows were, whole in the west, fallen in towards the cloister, halls without roofs, and hunger wherever one looks. Open: a walk through it by hand;
  whether it is too dark now that most windows are.
* **The Gatehouse is done** (docs/STYLE.md, "Rooms built by hand"): three crooked houses joined, a beam across that gives way, a floor worn where people walk, a table laid with empty bowls, and the yard with the front of the same house. Nothing solid and nobody has
  moved. Open: a walk through it by hand; whether the beam is in the way of anybody's eye; the lanterns, the anvil and the candle frame are still the old, straight ones.
* **The Cloister is done** (docs/STYLE.md, "The Cloister"): arcades, walls and houses of pale stone, laid round the ground with its steps rounded off; nothing solid, nobody and no step has moved. Open: a walk through it by hand; the iron lamps and braziers, the
  dead trees and the fences are still the old, straight ones; open grass between the places is still mostly grass.
* **The Scriptorium is done** (docs/STYLE.md, "The Scriptorium"): walls of sagging shelves, racks, chained books, heaps, a thing to remember in every room, in brown dark. Nothing solid, nobody and no step has moved. Open: a walk through it by hand; crates, jars,
  stools and the fallen lectern are still the old, straight ones; the old meshes `shelf...` and `glass` are used by nobody now and can go.
* **The Graveyard is done** (docs/STYLE.md, "The Graveyard"): field-stone walls, leaning stones, angels, a broken crypt, a chapel without a roof, a hut under coffin lids; nothing solid, nobody and no step has moved. Open: a walk through it by hand; carts, coffins, jars, crates and the
  washing lines are still nearly the old ones; large meadows between the places are mostly grass.
* **The High Table is done** (docs/STYLE.md, "The High Table"): a great hall without a roof, long tables laid for the dead and laid with nothing, the keeper's wall with six of them at the table. Nothing solid, nobody and no step has moved. Open: a walk through it by hand; crates, jars, carts and
  fences that break are still the old ones; large floors between the tables are mostly floor; `far_wall` is used by nobody now and can go.
* **Next: the Undercroft**, which has the old blocks still. It can be laid by `edges.lay`: it needs a `Pieces` with its own walls.
* Houses solid, together with fault 2. Wall and roof are parts of their own, so that only what hides somebody fades.
* 8 to 10 houses, none beside its twin. Fewer triangles than in the draft (twice those of today), simpler ones for shadows.
* Soon and cheap: floors without an even grid, smoke from lived-in chimneys, no more square orange and blue chimneys, a light at the end of each lane.

## Seeing more of the world: done in 0.1.2
Settings, Picture, "Camera distance": near (640 x 360), middle (800 x 450), far (960 x 540, the normal view). See docs/STYLE.md, "How much one sees". Open: a try on a real
graphics card, and the drawing cost of the new houses of act 1 at this distance.

## How it plays
10. **A flask of broth** instead of healing after a fight: **done** (`flask.rs` in sim and client, `docs/CONTENT.md`, "The flask"). Open: a try by hand, above all the pad's button (the left stick, pressed). Act 2 has the same rules, but nothing there was tuned for them.
11. **Skills to choose: done** (`skills.rs` and `crafts.rs` in sim, `game/skills.rs` and `game/crafts.rs` in the client; `docs/CONTENT.md`, "Skills"). Nine skills, three variants each, by level; a tab of their own.
    Open: a try by hand, above all with the pad; the tree has nothing yet that is about the five new ones; act 2 was not tuned for them.
12. **Things that break: done for act 1** (`crates/sim/src/breaks.rs`, `view/breaks.rs`, `docs/CONTENT.md`, "Things that break"; the map tool puts them, `docs/MAPS.md`). Open: a try by hand; act 2 has none yet.

## From before
* Groups had it too easy: mended for packs (`docs/CONTENT.md`, "Packs for four"). At bosses four are as they were.
* **Playing by pad alone: done.** A keyboard on the screen for names, codes and gold (`logic/keyboard.rs`, `game/keys.rs`), vibration in three steps (the one table of strengths is in `logic/feel.rs`; only
  `game/feel.rs` tells the engine), and `scripts/smoke.sh pad`, a part of `short`, which goes from the first start to joining with events of a pad only.
  Open: a try by hand with real pads, above all whether the strengths are right, and on Windows and macOS.
* Act 3 (branches `act3-later`, `act3-art-later`; both are up to date with `hunger` and have no bells).
* A menu for a warden's file kept aside; new tapes for `sight`; sounds not yet heard in the game: the Reeve's collection, `step/cup_1`, `thing/hurdle_rattle`.
