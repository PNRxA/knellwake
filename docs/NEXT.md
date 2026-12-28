# Next update

The list from the first play by hand (0.1.1, with a pad). Nothing here is begun. Causes marked "guess" have not been looked into.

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
   ground, through a door, over a wall, with a sound, and can't strike until they are there.

## Finding one's way and reading things
6. **Better directions:** an arrow at the edge of the picture and a mark on the place itself for the present step, as in the kettle errand; for steps in
   another area to the right exit. For side errands too, once one is chosen. Can be switched off.
7. **Things side by side:** what is looked at beside what is worn, all values, the difference in colour. In bag, stash, trade and on the ground.
8. **One window with tabs:** bag, skills, map, diary, friends in the window on Select/Tab, LB and RB go from tab to tab (they sort and turn the figure in the bag now:
   find those another button). Start keeps only settings, inviting and leaving.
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

## Seeing more of the world (chosen: 50 % further out)
640 x 360 pixels are shown now. Pictures were made of 800 x 450 (25 % more each way) and 960 x 540 (50 %). At 1080p only the second is a whole number (2) of screen
pixels; the first needs sharp scaling. To see to: text and bars keep their size; packs must not wake or appear in what can now be seen; painted ground and
light reach far enough; 2.25 times the pixels at 50 %, to be tried on a real graphics card; warnings and hits stay readable. **960 x 540 becomes the normal view**, with a setting for the distance (as before,
25 %, 50 %; each player for themselves). In dark places and crowds the own warden has to stand out more: a clearer outline, or some light around them.
Count the drawing cost of the new houses of act 1 at this distance.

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
