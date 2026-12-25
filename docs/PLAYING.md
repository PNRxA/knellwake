# Playing

## Starting it
Unpack the archive for your system from the [releases](https://github.com/PNRxA/knellwake/releases), keep its files together, and start
`knellwake.exe`, `knellwake.x86_64` or `Knellwake.app`. Nothing is signed by a developer known to Microsoft or Apple, so they ask first:

* Windows, "Windows protected your PC": *More info*, *Run anyway*.
* macOS (11 or later): try to open it once, then *System Settings*, *Privacy & Security*, *Open Anyway*. If it is said to be damaged:
  `xattr -cr Knellwake.app` in the Terminal.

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
| Mown Field: a full turn, 3 m | right button | Y |
| Coffin Nail: flies 13 m | 1 | RB |
| Hallowed Ground: burns for 4 s where you point | 2 | LB |
| Warden's Leap: 5.5 m through everybody | 3 | RT |
| Dodge: nothing hurts for 0.28 s | space | A |
| Toll the bell, when it is full | Q | LT |
| Take, help a friend up (hold), go on | E | B |
| Point at something | middle button | RS |
| Bag / menu | Tab / Esc | Back / Start |

## How a fight goes
Red marks on the floor show where a blow lands, and when: it falls as the bright front reaches the edge. Walk out, or dodge
through. A button pressed up to 0.18 s early still counts; a dodge breaks off your own blow.

Blows charge the hand bell. The **Toll** throws everybody around you off balance and cracks armour: that is the way to open a
Penitent, a Pallbearer and the boss. When two wardens toll within a second it is a **peal**: larger, stronger, and it lifts
friends who are down.

Health comes back when nothing has hurt you for 5 s, and half of it when a group is cleared. Whoever is down stays so until a
friend helps, for as long as one of you stands. When nobody does, all wake after 3 s at the last quiet place, with everything
they carry; what has been cleared stays so.

Things lie in a column of light: white, blue, gold, green, and violet for relics. Everybody sees only their own. The bag
compares them with what you wear; what you put on is seen on you at once, by your friends as well.

## Between the fights
Each level gives a point for the **tree** (in the menu, when no enemy is near). **Waystones** wake when you come near; at one of
them you can travel to any other that is awake, or to a friend, put things into the **stash**, sell them for gold, have the
**smith** change one value of a thing, and begin a harder **night** once the boss has fallen.

Behind the cloister's boss a gate leads on to **Rowanfall**. There:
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

## Where things are saved
In Godot's user folder for the game: `characters/warden-N.json`, `settings.json`, each with the version before it as `.bak`. A
removed warden is only renamed. Wardens keep level, things and looks; so do
the waystones; what was cleared fills anew each time.

## Checking it
```sh
just check                    # formatting, clippy, tests
just smoke                    # title, menus, bag, settings in the real client
just smoke solo               # the real client clears both areas, by a bot; pictures in out/smoke
just smoke hurt               # the same by a bot that dodges nothing
just smoke players            # eight kinds of players, good and bad, and a table of how they fared
just smoke together           # two clients through a Lilypad server on this computer; the guest is killed and comes back
```
They need xvfb and a Vulkan driver; software is enough. Pictures of moments can be chosen with `--shots=boss_fight,loot`; the
names are in `crates/client/src/game/smoke.rs`.
