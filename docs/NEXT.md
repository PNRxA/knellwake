# Next update

The list from the first play by hand (0.1.1, with a pad). Points marked done are done; nothing else is begun. Causes marked "guess" have not been looked into.

## How far this goes (decided)
**The bells go in the whole project**: every act, act 3 and its branches (`act3-later`, `act3-art-later`), the plans for acts 4 to 7, docs, tools, tests, film. Only the game's name stays for now.
**Everything else is only for act 1 and the mechanics**: in the other acts nothing changes but what speaks of, shows or sounds like a bell. No new houses, maps, portraits or other work there.
What all acts share (skills, the bowl, potion, things, menus, arrow, how doors work) changes for all; act 2 stays playable to its end and its tests green. Wherever a point below says acts
1 and 2, act 1 is meant, the bells apart.

## No bells any more: hunger (decided)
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

## Faults, first
1. **Waystone with the pad:** B opens it and it is gone at once; E on the keyboard is fine. (Guess: the same press of B also counts as "back" in the
   menu that has just opened. Then every window opened with B has it: smith, stash, reading, trade.) Test with real press and release events.
2. **All doors and gates can be walked through** (seen by hand in act 1; act 2 is made the same way). They have to be solid while shut, for wardens, friends,
   enemies and bolts, and look it; the press opens them and leads on. A test walks against every one of them on every map, alone and as a guest. Nobody may be
   caught inside one, and no escort or step may be blocked by it.
3. **Gates that can't be seen:** the inner gate beside Tamsin Vane, and the one "to the Scriptorium". Check every gate for a picture, shut and open.
4. **The inner gate, pressed before it may open,** makes the screen dark for a second and leaves one where one was. A way that is shut has to
   say why ("Locked: ..."), without going dark.
5. **Enemies that appear out of nothing in view.** Whoever has a fixed place stands there from the start. Whoever comes later comes visibly: out of the
   ground, through a door, over a wall, with a sound, and can't strike until they are there. (Since 0.1.2 sleeping packs stand there before anybody can see their place, held by a test over all maps.)

## Finding one's way and reading things
6. **Better directions:** an arrow at the edge of the picture and a mark on the place itself for the present step, as in the kettle errand; for steps in
   another area to the right exit. For side errands too, once one is chosen. Can be switched off.
7. **Things side by side: done.** Bag, stash, smith, trade and on the ground (`game/cards.rs`, `logic/compare.rs`). No thing goes into one of two places yet;
   if rings come, both have to be shown.
8. **One window with tabs: done** (`game/window.rs`, `logic/tabs.rs`). Select/Tab opens it, LB and RB turn the tabs, pressing the sticks sorts the bag; Start has only
   settings, inviting, joining and leaving. Open: a try by hand with a pad, above all whether pressing the sticks is a good place for sorting.
9. **Portraits:** drawn portraits for everybody who speaks, instead of their small figure enlarged. In the look of the game, self-made.

## The look of act 1 (chosen: a mix)
Models, stages and pictures' scripts are on the branch `act1-look` (`tools/artgen/oldhouses.py`, `looks_act1.py`, `scripts/look.sh`).
**A, crooked old village**, is the base; **B, ruined by the silence**, comes in more and more the nearer the cloister is, so that one sees the silence spread:
Lych Lane nearly all A, the Almonry mixed, its far end mostly B. A fight among B houses has to be looked at first: it is busier.
* First the farm of the Lych Lane, to be walked about in by hand; then the rest of the lane, then the Almonry (its long rows become plots with single houses).
* Gatehouse: bent beams, uneven plaster, worn floor. Cloister and Scriptorium: worn floor, uneven stone, things that tell of people.
* Houses solid, together with fault 2. Wall and roof are parts of their own, so that only what hides somebody fades.
* 8 to 10 houses, none beside its twin. Fewer triangles than in the draft (twice those of today), simpler ones for shadows.
* Soon and cheap: floors without an even grid, smoke from lived-in chimneys, no more square orange and blue chimneys, a light at the end of each lane.

## Seeing more of the world: done in 0.1.2
Settings, Picture, "Camera distance": near (640 x 360), middle (800 x 450), far (960 x 540, the normal view). See docs/STYLE.md, "How much one sees". Open: a try on a real
graphics card, and the drawing cost of the new houses of act 1 at this distance.

## How it plays
10. **A healing potion that refills** instead of healing after a fight: a few draughts, filled again by fighting and at waystones, shown beside the skills, a button of its own.
    Changes the balance of everything: all bosses, packs and the rule for single blows are measured again.
11. **Skills to choose:** more skills than slots, put into the slots freely, each with variants that change how it works; found or learned on the way, changed at any quiet time.
    Saves have to be carried over. Belongs with the skill tree.
12. **Things that break:** crates, jars, fences, carts, tables, hay, shrubs, gravestones: they burst from blows of either side, some burn or fall on enemies, now and then
    something is in them. The same for all friends. Never what the story or a way needs.

## From before
* Groups have it too easy (a pack costs four slow players about 4 % of their health).
* An on-screen keyboard for the pad (names, join codes); vibration that can be switched off.
* Act 3 (branches `act3-later`, `act3-art-later`).
* A menu for a warden's file kept aside; new tapes for `sight`; sounds not yet heard in the game: the Reeve's own toll, `step/clapper_1`, `thing/hurdle_rattle`.
