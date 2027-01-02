# Playing

## Starting it
Unpack the archive for your system from the [releases](https://github.com/PNRxA/knellwake/releases), keep its files together, and start
`knellwake.exe`, `knellwake.x86_64` or `Knellwake.app`. Nothing is signed by a developer known to Microsoft or Apple, so they ask first:

* Windows, "Windows protected your PC": *More info*, *Run anyway*.
* macOS (11 or later): try to open it once, then *System Settings*, *Privacy & Security*, *Open Anyway*. If it is said to be damaged:
  `xattr -cr Knellwake.app` in the Terminal.

It needs a graphics card and driver with Vulkan support (on Windows Direct3D 12 may do, on a Mac it is Metal); otherwise it only says so.

### From the source
Rust (stable), [Godot 4.7.1](https://godotengine.org) as `godot`, and [just](https://just.systems):

```sh
just play          # builds, imports the sounds the first time, and starts the game
```

Without `just`: `cargo build -p knell-client`, copy `target/debug/libknell_client.so` (`.dll`, `.dylib`) to `godot/bin/`,
`godot --headless --path godot --import` once, then `godot --path godot`.

## Buttons
All can be changed under Settings, Buttons. The names on the screen are those of whatever you used last.

| | Keyboard and mouse | Pad (Xbox names) |
| --- | --- | --- |
| Walk | W A S D | left stick |
| Aim | mouse | right stick; without it the nearest enemy ahead is meant |
| Attack: three blows, the third is heavy | left button, held | X |
| Skill 1 (at first Mown Field) | right button | Y |
| Skill 2 (at first Coffin Nail) | 1 | RB |
| Skill 3 | 2 | LB |
| Skill 4 | 3 | RT |
| Dodge: nothing hurts for 0.28 s | space | A |
| Empty the bowl, when it is full | Q | LT |
| Drink from the flask | R | press the left stick |
| Take, talk, read, help a friend up (hold), go on | E | B |
| Point at something | middle button | RS |
| Which errand is shown: the next one, then the story again | F | D-pad down |
| The window: bag, skills, tree, map, diary, friends | Tab | Back (Select) |
| Straight to the map | M | D-pad up |
| Menu: settings, inviting and joining, leaving | Esc | Start |
| Accept, refuse what a friend asks | T, N | D-pad right, left |

### The window and the menu
**One window** holds the *bag*, the *skills*, the *tree*, the *map*, the *diary* and the *friends*. It opens at the tab that was open last.

| In the window | Keyboard and mouse | Pad |
| --- | --- | --- |
| From tab to tab | Q, E, or a click on a tab | LB, RB |
| Close it, or first out of a part of it (all places of the map, the auto-sell rules) | Esc | B |
| Close it at once | Tab | Back (Select) |
| Bag: put on or take off, drop, give | click, X, G | A, X, Y |
| Bag and stash: next order, the other way round | R, F | press the right stick, the left stick |
| Scroll by pages | Page Up, Page Down, wheel | LT, RT |

At a waystone and in the settings LB and RB (Q and E) turn the pages as well. *Friends* shows who is here, with level, health and place; from there you can trade
with them, and at a waystone go to them. The **menu** has only settings, inviting friends, joining a friend, and leaving.

### With a pad alone
Everything can be reached without mouse and keyboard. Where there is something to write (the name of a new warden, a friend's code) a **keyboard opens on the screen** by itself if
the pad was used last; for gold in a trade go to the amount and press A.

| On it | Pad |
| --- | --- |
| From key to key, write it | left stick or D-pad, A |
| Delete, space (in names) | X, Y |
| Back and forth in the line | LB, RB |
| Finished | Start |
| Put it away; what is written stays, and A on the line opens it again | B |

Words of a name begin with a capital letter by themselves; *Capital letter* turns that round for one letter. For a code there are only the signs that codes have, and **Paste** if the clipboard holds one.
Whoever types on a real keyboard meanwhile simply goes on there, and the one on the screen is gone.

**Vibration** (Settings, Sound): *off*, *light* or *normal*; each change can be felt at once. The pad shakes shortly when you are hit, the harder the blow the more; at your third blow when it lands, at critical hits,
at skills with weight and at the full special attack; when you fall and when you are up again; when a boss's large blow comes down near you; and lightly at a shut gate or when something can't be done.
It is still in menus otherwise, while another window is in front, and while you play with mouse and keyboard. Not every pad can do it on every system.

## Beginning
A new warden is a man or a woman, with a colour of hair, skin and cloak and a voice; all of it can be changed later at a
waystone, under *Mirror*. Under Settings, Playing, the difficulty is *gentle*, *normal* or *hard*, at any time; among friends
the host's counts. *Gentle* takes a quarter of the health and forgives one deadly blow in each fight.
Whoever falls three times at the same place, or before the same boss, is asked once whether it shall be gentler, and never again.

Under Settings, Picture, the *camera distance* is *near*, *middle* or *far* (as it comes); it changes at once, and only for you. On a slow graphics card try
*near*, and a lower *quality* beside it.

**What to do next** stands in the diary (in the window) and over the map, in one sentence, and the red sign on the map shows
where. The map is drawn as you go; the small one in the corner can be switched off. People speak by themselves when you come
near, and again when asked; in a fight only a short line stands over their heads. What they said, and what you read, stays in
the diary.

**An arrow** with the same red sign stands at the edge of the picture and points to the next step; when its place comes into view,
the sign hangs over it: over the thing, the person or the door. If the step is in another part of the vale it points to the door
that leads there, and if that is shut, to what opens it. Where something is to be looked for it leads only to the part of the map
in which it lies (a ring of dots on the map); the rest is up to you. It goes when you are there, while somebody talks and while a
boss is up. **F** (D-pad down) shows the way to an errand instead, one after the other, of those whose place you have seen, and after
the last the story again. Every player sees their own. It can be switched off under Settings, Playing.

## How a fight goes
Red marks on the floor show where a blow lands, and when: it falls as the bright front reaches the edge. Walk out, or dodge
through. A button pressed up to 0.18 s early still counts; a dodge breaks off your own blow.

Blows that land fill the wooden bowl. The **Pouring** throws everybody around you off balance and cracks armour: that is the way to open a
Penitent, a Pallbearer and the boss. When two wardens pour within a second it is a **Feast**: larger, stronger, and it lifts
friends who are down.

**The flask** at your belt holds three draughts of broth; it stands beside the skills, with a stroke for each draught and one that grows. A draught gives back 40 % of your health in about a second. You can walk
while you drink, and no blow stops it, but you cannot strike for a moment, and the next draught has to wait 2.5 s. Blows that land and enemies that fall near you fill it again; waiting does not. At a waystone, and
when you wake after a fall, it is full.

No fight heals you when it is over. When nothing has hurt you for 5 s health comes back by itself only up to a third; at a waystone and where nobody fights, all of it. Whoever is down stays so until a
friend helps, for as long as one of you stands. Helping takes 2.2 s, and any blow begins it anew. When nobody does, all wake after 3 s at the last quiet place, with everything
they carry; what has been cleared stays so.

Things lie in a column of light: white, blue, gold, green, and violet for relics. Everybody sees only their own. Wherever you look at
one, in the bag, the stash, at the smith, in a trade, or lying before you while nobody attacks, its card stands beside the card of what you wear in that place, marked
**Worn now**: the same values in the same lines, and what would change, with an arrow up or down, a sign and a colour. What you put on is seen on you at once, by your friends as well.

### The bag and the stash

Both have no end. The line above the things says in which order they stand and which are shown:

* **Order**: newest, rarity, type, level, name, price, or "better than what I wear", each both ways. **R** goes to the next order and **F** turns
  it round (pad: press the **right** and the **left stick**), or click on it. Bag and stash each keep their own, also when you come back another day.
* **Only some**: for one slot, of one quality.
* **Scrolling**: the mouse wheel, the arrow keys or the cross beyond the last row, Page Up and Page Down (pad: the triggers), or the bar at the side.
* A green corner marks what is new since you last closed the bag.
* **Drop all** (in the bag) and **Sell all** (at a waystone) take everything of one quality at once, after a question; with a filter on, only what is shown. What you wear, relics, charms
  and what lies in a trade stay.
* **Buy back** (at a waystone, beside the stash): the last 20 things that were sold, for what you got for them.

### Auto-sell

Rules for things you would only sell anyway, in the bag or under Settings, Playing. A rule is a sentence, such as "Sell gloves and boots of quality
Worn or Kept at least 5 levels below you", and you can see which things of your bag match before you turn it on. Anything that matches is sold the moment you
pick it up; several at once are told of in one line. All rules are off at first. Rewards, gifts, relics (unless a rule names them) and what you have
dropped yourself are never sold, and the last 20 can be bought back.

## Skills
There are nine skills and four slots. You begin with Mown Field and Coffin Nail and learn the others by your level, the first two of them already at level 2 and the last at level 8; each has three **ways** besides the plain one, which change how it
works, and those come up to level 17. A skill you learn while a slot is empty goes into it by itself. What is new has a green mark until you have looked at it.

| Skill | From level | What it does | Its ways (level) |
| --- | --- | --- | --- |
| Mown Field | 1 | a full turn that pushes everybody away | Half Moon (5), Walking Field (9), Gleaning (12) |
| Coffin Nail | 1 | flies straight through everybody | Handful of Nails (4), Nailed Down (7), Drawn Nail (13) |
| Hallowed Ground | 2 | the ground you point at burns | Walking Ground (6), Turned Earth (9), Row of Graves (15) |
| Warden's Leap | 2 | through everybody, blade ahead | Heavy Landing (8), Parting Earth (10), Nobody There (14) |
| Coffin Lid | 3 | held up for a second: the first blow or shot does nothing and is answered | Shut Fast (7), Splinters (11), Slammed Shut (16) |
| Winding Sheet | 4 | thrown out, it draws everybody to you | Gathered Folds (8), The Other End (12), Tight Knot (17) |
| Grave Candle | 5 | stands there and strikes the nearest by itself | Three Stubs (10), Vigil Light (11), Waiting Wick (15) |
| Grave Salt | 6 | thrown ahead for as long as you hold the button | Salt Ring (11), Full Hand (13), Salted Earth (16) |
| Black Ribbon | 8 | tied to one enemy, keeps a part of what you do to them and bursts with it | Passed On (12), Tied Together (14), Heavy Ribbon (17) |

**To change them**: in the window, under *Skills*, choose a slot, then a skill for it, then one of its ways. It costs nothing and can be done whenever no enemy is after you and no boss is awake. What comes into a slot anew, or in another
way, has to recover first as if you had just used it. What the tree or a thing says of a skill holds in whatever slot it is; if it is in none, the tree and the thing say so.

## Between the fights
Each level gives a point for the **tree** (in the window, under *Tree*; points are spent when no enemy is near). It has 36 nodes, and about 8 points by the end of act 1: one chooses. All points come back for 25 gold each.
Each skill has something there. Some of it changes what you do: hold up the Coffin Lid at the last moment and it is ready again soon; press the button of the Black Ribbon once more and it bursts at once (its slot has a
golden edge meanwhile); set two Grave Candles and there is fire between them; walk as fast as ever while you cast Grave Salt. *Four Courses* wants four different skills one after the other: a golden stroke over a slot says that it counts already.
**Waystones** wake when you come near; at one of
them you can travel to any other that is awake, or to a friend, put things into the **stash**, sell them for gold, have the
**smith** change one value of a thing, and begin a harder **night** once the boss has fallen.

## The acts
This version has acts 1 and 2. Act 3 comes as an update, and wardens keep everything.
**Saint Ebb's Cloister**, eight maps: the Lych Lane, the Gatehouse, the Almonry, the Sisters' Graveyard, the Cloister, the
Scriptorium, the Undercroft and the High Table. The Gatehouse is the safe place; people you have helped move in there, a
smith and a mule with your stash among them.
* Shrines are lit by standing beside them. Some things want you to empty your bowl beside them. What has to be done in a time shows it.
* While enough Choristers sing, nobody near them dies: green threads show whom they hold. Strike the singers.
* Walls of books creak before they fall. Barrels roll the way you strike them, over friend and foe.

**Rowanfall**
* Stubble burns, and the fire spreads. A square hurts from a moment after it catches until it is black; black ground is safe.
* Furrows slow you down. Spilt must is slippery and hurts nobody.
* When the wind rises it is announced; get behind something solid.
* Some scarecrows are not scarecrows.

## Friends
Released versions can do this at once. One built from the source needs the address of a [Lilypad](https://github.com/PNRxA/lilypad)
server (`LILYPAD_SERVER` when building or starting, or `lilypad` in `settings.json`); otherwise the buttons are not there.

* **Invite**: Menu, Invite friends, Open the world. The code is hidden until you ask for it, and can be copied without showing
  it. Nothing stops: friends appear beside you.
* **Join**: from the title or the menu. You play on in your own world until the way there stands.
* "Hide my IP address (slower)" for hosting and for joining; hosting with it hides your friends' as well.
* The host can send somebody away; then there is a new code.
* If the connection breaks, the game tries again for a few seconds and then goes on alone from the same place.

Alone, the world waits while a screen is open. With friends it does not.

### Giving and trading
Anybody can give anything to anybody, wherever the two are.

* **A gift**: open the bag, point at a thing and press **G** (pad: **Y**). Your friend sees it at the side of the screen and only has to accept.
* **A trade**: walk up to a friend and press **E** (pad: **B**), or choose *Trade* beside their name under *Friends* in the window. They accept with **T** or refuse with **N** (pad: the
  cross, right or left). Both sides lie on one table: things from the bag, and gold by steps or typed. The cards show whatever you point
  at, theirs as well, beside what you wear.
* Nothing changes hands until both agree. **Whoever changes something takes back both words**, and that is said.
* Bag and stash have no end. At most 24 things lie on one side of the table at once.
* Settings, Playing: "Nobody asks me to trade".
* If the line breaks or a game ends in the middle, nothing is lost. What you gave is "put aside" at the foot of the bag until the two of you meet
  again, and then it is settled by itself. "Settle without them" ends it at once; that is the one case in which things can exist twice
  ([NETWORK.md](NETWORK.md), "Trading").

## Where things are saved
In Godot's user folder for the game: `characters/warden-N.json`, `settings.json`, each with the version before it as `.bak`. A
removed warden is only renamed. Wardens keep level, things, looks, the story, the diary, the maps and the waystones.

## Checking it
```sh
just check                    # formatting, clippy, tests
just smoke                    # by pad alone from the first start to joining a friend; then title, menus, bag, settings in the real client
just smoke pad                # only the first of these
just smoke no_vulkan          # with OpenGL there is a message instead of the game
just smoke solo               # a bot plays the whole campaign in the real client (hours); time, waits and falls by map
scripts/smoke.sh area almonry:2 out/smoke   # one map, by somebody of that level
just smoke hurt               # the same by a bot that dodges nothing
just smoke players            # eight kinds of players, good and bad, and a table of how they fared
just smoke together           # two clients through a Lilypad server on this computer; the guest is killed and comes back
ORPHAN=1 just smoke together  # the host is killed: the guest goes on alone
just smoke trade              # two trade, with a pad, a full bag, far apart, two pairs at once; then one is killed at each of ten moments: nothing is lost
just smoke killed             # the game is killed at six moments and begun again: nothing is lost
just smoke sight              # recorded fights: how well one sees the warden and the warnings; QUALITY=0, 1 or 2
just smoke tapes              # records those fights anew, after a change of the protocol or of their maps
just smoke broken             # breaks one thing after the other on purpose: each of these checks has to notice
```
They need xvfb and a Vulkan driver; software is enough. Pictures of moments can be chosen with `--shots=boss_fight,loot`; the
names are in `crates/client/src/game/smoke.rs`.
