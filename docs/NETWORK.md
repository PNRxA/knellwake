# Worlds, connections, and what the client's glue has to call

The world (`knell-sim`) runs where the session lives: in the game's own process, or in `knell-server`. Everything between it
and a player is a `ClientMsg` or a `ServerMsg` (`knell-protocol`). Solo hands them over in memory; online they go through a
WebSocket. The glue does not see the difference.

## For the glue: `knell_client::net::Session`

One object, no threads to think about, nothing blocks (exceptions: `quit`, and `stop_hosting`/`leave`, a few ms).

```rust
let content = Content::game()?;                         // Arc<Content>: godot/data, built in
let mut hero = Hero::new(content.clone(), save, seed);  // save: knell_sim::Save, serde; sheet, xp, worn, pack
let mut session = Session::alone(content.clone(), seed, &hero);

// every frame
let input = Input { go, aim, attack, skill, keep, dodge, pour, help };   // ground metres; aim is a place, not a direction
for s in session.update(dt, &input, &mut hero) {
    match s {
        Show::World(msg) => ...,     // ServerMsg, to be shown or heard; state has been taken in already
        Show::Own(out) => ...,       // Out: Swing, Skill, Falls, Struck, Hurt, Evaded, Dodge, Pour, Level, Down, Up
        Show::Notice(n) => ...,      // Joined, CouldNotJoin, Reconnecting, Reconnected, Alone: texts are in it
    }
}
```

`skill`, `dodge`, `pour`: true (or `Some(0..=3)`) in the frame of the press. `attack`, `help`, `keep` (each slot's button): while held. Presses a little too early
are remembered. **Pause**: do not call `update`; only while `session.state() == State::Alone`, since friends play on.

### What to draw

| | |
| --- | --- |
| Own character | `hero.pos`, `face` (radians, 0 = +x, a quarter turn = +z), `act` and `since` (seconds), `aim`, `hp`/`stats.hp`, `bowl` (0-100), `cooldowns`, `ready(i)` and `stock` (some skills have two charges), `downed`, `lifting` |
| Own shots, burning ground | `hero.flying`, `hero.burning` |
| What skills leave or hold | `hero.standing` (candles), `hero.stirring()` (earth about to heave), `hero.ribbon`, `hero.guards()` (the lid is up), `hero.holding()` (the slot whose button has to stay down) |
| Skills | `hero.kit.skills` are those in the four slots (an empty one has no `key`), `hero.skill_in(slot)` which and in what variant. `HeroAct::Skill1` to `Skill9` are the skills by their `id`, not the buttons; `PlayerState::way` is the variant |
| Enemies | `session.mirror.foes`: `pos`, `face`, and `snap` with `kind`, `act`, `attack`, `since` (1/50 s), `hp` (of 255), `armour` (of 127), `elite` |
| Friends | `session.mirror.friends`: `info` (name, level, look, area, host, downed), `pos`, `face`, `state`. `state` is `None` while they are in another area or nothing has come yet: don't draw them |
| Announced attacks | `session.mirror.threats`: `lands - at` is the whole wind-up, progress `(mirror.now - at) / (lands - at)`. Shape: `attack_def(&content, kind, attack)?.strike` from `from` along `dir`, blasts at `marks`. They disappear by themselves, also when called off. A `sweep` is a lane that begins along `dir` and turns by `degrees` during `active` |
| Shots of enemies | `session.mirror.shots`: `pos(mirror.now)`, `size` |
| Danger on the ground | `session.mirror.dangers`: `zone` (see `Zone`): announced until `at + windup`, burning until `+ life` |
| Doors, cleared groups, boss | `session.mirror.area` (`AreaState`): bits by index into the gates and groups of the area. Boss health: `foes[boss.enemy].snap.hp` |
| Fire | `session.mirror.fires`: piece of stubble -> when it caught fire (ms). `area.stubble.at(piece)` is its middle; burns for `BURNS` s, hurts after `CATCHES` s |
| Tide | `mirror.tide(&content)`: `level` (0 lowest, 1 highest), `rises` and `turns_in` (seconds to the next turn, and which way). `None`: no tide here. `mirror.turns(&content)` is `Some` in the 6 s before a turn: the line of foam. `mirror.depth(&content, pos)`: `Dry`, `Wade`, `Deep`. What is under water at which level: `flats` and `rafts` of the area |
| Clouds | `mirror.clouds`: `pos(mirror.now)`, `radius`, `seeks` (bees); `mirror.flashes`: where one has just gone off |
| What goes round an enemy | `mirror.orbit(&content, foe)`: where it is now, and its size. `None`: it hangs still |
| Lines of letters | a telegraph with eight marks (`Where::Line`): letter number i is written at `at + 200 ms * (i + 1)`. Show the last place from the beginning: that is where one can stop it |
| Choir | while three with `choir` are neither `Stagger` nor `Rise`, blows on their group that would kill come back as `Hit` with `blocked` |
| Falling walls | `ZoneKind::Topple(i)`: the area's `topples[i]` begins to creak; one zone for each part, all at the same `at`. Start the picture with the first: `View::topple(at, turn, many, wait)`. While its bit in `area.open` (after those of gates and roots) is set it stands; not set: it lies there, also for whoever comes later |
| Time for tables | an event that is filled and whose `keep` is counted: `mirror.errands[i].left` is how long the first full point still is |
| Places behind us | `mirror.behind(&content, act)`: how many places of an act come before the farthest fire one has been at: 0 to 8 in act 1, for the candles of the gatehouse |
| People | `mirror.people(&content, my_pos)`: who is here, and what they have to say now (`SayDef`: `content.said(&s.text)` has the speaker and the words, `s.hint` a text with `{pour}` and the like). Nothing of it goes over the network: each client finds it out from the state of the story |
| Arms | `mirror.arms(&content, foe)`: how many the Heap has just now, 0 to 6 (`None`: not one of those) |
| Beat | the telegraph of `downbeat`, `voices` (1.125 s) and `fermata` (2.0 s) lands on the beat, within 35 ms; beats are where the time of the world divides by 3000 ms. `Cancel` for him: that beat is silent. `Cracked` for him: a Pouring has broken it, 6 s of silence |
| A rope | `ClientMsg::Tied { enemy, on }` (the hero says by itself that it was caught, or has cut it), `ServerMsg::Tied { player, enemy, on }`: `mirror.ties` |
| The Reeve's scales | `ClientMsg::Tithe { enemy }` (the hero says by itself that it was struck), `ServerMsg::Scales { enemy, full }` (0 to 4: `mirror.scales`), `ServerMsg::Spill { at, enemy }`: everything comes back, and more. What he has taken is `save.weighed` until then, and comes back in any case when one leaves |
| Things that break | `area.things` (in the order of the props), `mirror.broken` and `mirror.took(i)`: what is broken, and how many blows others have taken. `mirror.broke`: what has happened in this frame, with the direction. For one's own blows and dodges `Out::Smashed` comes at once; the same word of the world later changes nothing. **What is in the way**: `hero.ways(&mirror)` for the own hero (what we have just broken ourselves is gone already), `mirror.open()` for all else; both go where a plain number for the gates went before (`Ground::clearance` and the like) |
| Being helped up | `ServerMsg::Lifting { player, part }`, ten times a second while it changes: `mirror.lifts` (0 to 1), for friends and for oneself. `ClientMsg::Lift` is gone: `HeroAct::Help` in one's state is enough, the world counts |
| Wind | The `face` of any Weathercock (kind 54) is where the wind blows to: all of them look the same way. Cloth and straw in the picture should follow it. It turns by a quarter when `crow` lands |
| From post to post | `Act::Hopping`, 0.55 s; `pos` goes along, the height of the jump is the picture's |
| Quarrel | `ServerMsg::Quarrel { at, by, enemy }`, 0.4 s ahead, after a Pouring into the beat: `by` turns to `enemy` and strikes it, the blow lands at `at` (then `enemy` staggers and loses 35 % of its health). Their `act` is `Stagger` all the while: the figure should play the blow instead until `at`. Each is struck once; `by` already faces the right way in the snapshots |
| Nets | `mirror.nets(&content)`: from where to where |
| Burning oil and hay | a danger with `ZoneKind::Thing(i)`: announced until `at + windup`, then burning, as all others |
| Roots | An enemy (`foe` in `roots`) and a bit in `area.open`, after those of the gates. `Act::Rise`: it is growing, the way is still open |
| Events | `mirror.events`: state, and how full each point is (0 to 1), in the order of the content |
| Things to find | `area.def.finds`, and `mirror.found`: indices of those that are open, broken or taken. `ServerMsg::Found { by, done }` when it happens; what is in it comes as `Loot` and `Gold` |
| Steps and errands | `mirror.ready(&content, i)`: can be begun now. `mirror.errands[&i]`: `by` (who carries it), `at` (the thing, or the front of what comes), `left` (seconds, 0: nobody counts). `mirror.carries()`: my hands are full. `mirror.story`: what is done in this world. Answer a question with `ClientMsg::Choose` (only the host's counts; show others what is being asked) |
| Figures on our side | in `mirror.foes`, with `friend`: `Idle`, `Move`, `Stagger` (cowers). No health bar |
| Elites | `snap.burden`: 0 none, 1 echoing (twice-served: a stack of plates on the back), 2 gorged (a cauldron chained round the neck), 3 candlebound (candle on the head). `Act::Riding`: draw it on the back of whoever is beside it |
| Held fast | `hero.held` (seconds; a dodge frees) |
| Furrows, wind | `mirror.furrows`; `mirror.gust` (announced from `at`, blows from `at + windup` of its hazard for `gust.secs`) |
| How far the world is | `mirror.realm`: `AreaState` of every area somebody has been in, `mirror.tier` |
| Walls | `content.area(id)?.def` (shapes) and `.ground` (`clearance`, `clear`, `slide`) |

`mirror.now` is world time in ms, 100 ms behind the newest word (`BEHIND`). **Use it as the clock for everything that comes from the
world**: a message with `at` belongs on the screen when `mirror.now >= at`. For sounds and sparks it may be shown at once.

A telegraph on the screen is what counts: `Hero` decides by the same shapes and the same clock whether something hits. Do not decide it
again in the glue.

### Messages worth showing (`Show::World`)

`Hit` has the real damage, after armour (`armoured`) and shields (`blocked`); `Out::Struck` comes at once, for sparks, sound and stop
frames. So: sparks from `Struck`, number from `Hit` (`by == mirror.me` is ours). `Cracked`, `Death` (`xp` is ours, `Hero` has added it),
`Loot { pos, item }` (ours alone; the world forgets it: the glue keeps what lies around, and puts it into `hero.save.pack` or calls
`hero.wear(item)`, which returns the old piece), `Pour`, `Feast`, `Cast` (a friend's skill: which, in what variant, how large and long; `then`: its end), `Drink` (a friend drinks), `Hurt`, `Downed`, `Lifted`, `Wake`, `Phase`, `Area`, `Joined`, `Left`, `Chat`,
`Ping`. `Welcome` and `Enter` mean: another world or area, build the place anew.
Item names and values: `knell_sim::loot::describe`.

`Joined`/`Left`/`Notice::Joined` do not stop anything: no pause, no loading, except that the guest changes to the host's place.

Two rules about numbers: take the hero's skills from `hero.kit`, not from the content (the tree changes them), and the level of enemies from `mirror.foe_level(&content)` (**new name**; `mirror.level` is that of the water).
`Out::Burst` and `Out::Splash` are what tree and relics do. `Gold` is in the purse already. `No(why)`: travelling was refused. `TierOpen`: the next tier can be chosen.

`Shoved` and `Out::Shoved`: something has caught up with us and we were put ahead of it. `Story`: a part of the story is done.

A world of one's own begins with `world.begin(&hero.save)` (the session does it): waypoints, story, quiet groups, and the fire where one rested last. `hero.save` keeps all of it by itself; **write it whenever `Story` or `Area` has come**. `World::set_patience(2.0)` is the setting "more time". `World::night(area)`: everything in a map one is not in comes back.

### Between fights

`hero.at_ease(&session.mirror)` says whether there is time (ask it before opening these screens; the functions themselves do not).

```rust
let mut hero = Hero::new(content.clone(), Save::read(&content, &text)?, seed);   // SaveError::Newer: leave the file alone
std::fs::write(.., hero.save.write());                  // write to a new file first, then rename
hero.put_skill(&mirror, slot, id)?; hero.choose_way(&mirror, id, way)?;   // Err(Refused::Fighting | Unknown); hero.may_change(&mirror) asks
hero.learn(node_id); hero.forget();                     // open_nodes(&content, &hero.save.learned), save.free_points(), save.respec_price(&content)
hero.wear(item); hero.reroll(Place::Pack(i), affix);    // save.reroll_price(..): None if there is nothing to reroll
hero.save.carry(&content, item); .stow(&content, Place::Pack(i)); .sell(&content, Place::Stash(i));
session.say(ClientMsg::Travel { area, way });           // way: index into the waypoints; open ones: AreaState::ways in mirror.realm
session.say(ClientMsg::Follow { friend });
session.set_tier(tier, &hero);                          // only in our own world; begins it anew for everybody
```

`hero.save.story`, the diary and the maps seen are kept by name. Whoever renames an area, a step or a text writes the old and the new name into `crates/sim/src/renamed.rs` (`name_now`) and raises `SAVE_VERSION`; older files are then read with the new names.

`ServerMsg::Pour` is a friend's Pouring: `radius` in eighths of a metre, `small` for the splash of a node or relic. `Feast` follows the `Pour` of `by`.

After changing `hero.save.worn` or `.learned` by hand call `hero.dress()`. Waypoints one has been at are kept in the save and open again in the next world of one's own.
Friends can be in different areas of one world at once; an area without anybody stands still, and remembers what was cleared.

To say something that is not fighting: `session.say(ClientMsg::Chat(Text::new(..)))`, `Ping`, `Exit { exit }` (index in the area; the
world checks distance and groups). After changing looks: `ClientMsg::Sheet(hero.save.sheet.clone())`.

`hero.struggles(&mirror)`: they have gone down three times at about the same place (25 m) or before the same boss, in their own world, which is not gentle: a good moment to offer it, once. Then call `hero.gentle_asked()`, whatever they answer; it is kept in the save, and nobody asks again.

### Playing with friends

```rust
let server = net::server_address(setting);     // None: hide "Invite" and "Join with code"
session.host(&server, seats, hide)?;           // from the running game. seats: with ours, 2..=8, normally 4
if let Some(h) = session.hosting() { h.line; h.code; h.guests }   // for the menu; ask when it is open
session.kick(player); session.new_code(); session.stop_hosting();

session.join_code(&server, typed, hide)?;      // Err: can't be a code. One plays on until Notice::Joined / CouldNotJoin
session.is_joining(); session.cancel_joining();
session.join_address("10.0.0.7:7717");         // or ws://, wss://: a dedicated server
session.leave(&mut hero);                      // our own world goes on from this place
session.state();                               // Alone, Hosting, Away { direct, ping }, Reconnecting
session.quit(Duration::from_millis(800));      // when the program ends, last of all
```

* `hide`: "Hide my IP address (slower)". When hosting it holds for everybody in the world.
* **Never log or save** a code; show it large with a copy button. There is no way to get at an address of a tunnel.
* Do not start a `Session` in the Godot editor process (`@tool`) and call `host` or `join_code` there: the library then stays loaded.
* `LILYPAD_SERVER` has to be set where the release is compiled (`option_env!`), or at run time.
* `Session::open(Entrance, seats)` opens a world without a tunnel (LAN, tests).

Without a screen: `cargo run -p knell-client --example bot -- ADDRESS` joins as a playing bot.

### Trading

One player is in one trade at a time; several trades go on beside each other. It does not matter where the two are, or whether somebody strikes them. It ends if one goes down or leaves.

```rust
let laid = hero.lay(&[0, 3], 50);                   // of the bag, by index, and gold: as much of it as there is
session.say(hero.ask(&mirror, friend, None)?);      // or Some(laid): a gift, which they only have to accept. None: we are at it with somebody
session.say(ClientMsg::TradeAnswer { yes });
session.say(hero.offer(laid));                      // all of our side, each time it changes
session.say(ClientMsg::TradeConfirm { turn });      // the `turn` of the view that was looked at
session.say(ClientMsg::TradeStop);
```

`mirror.trade` is what the window shows (`TradeView`): who, how far it is, both sides (`laid`, `ok`: agrees), and `wait`, ms until one may agree. `ServerMsg::TradeOver { why }` ends it. A bag has no end; one side holds 24 things at once. `hero.laid()` still lies in the bag: if something of it is worn or sold meanwhile the trade fails with `Unable`, and nobody has lost anything.

**When it counts.** Two saves on two computers cannot change in the same moment. So:

1. Both have agreed: each puts aside what they give (`save.deals`), **writes it to the disk**, and only then says so.
2. When both have, the host writes down that this trade counts (`save.judged`). **That is the moment.** Before it, it does not count, whatever happens; from then on it does.
3. Both are told, and take what they get.

For 1 and 2 `Hero` returns `Out::SaveThen(msg)`: write the character, wait until that has worked, then send `msg`; if it has not, send `hero.cannot(&msg)`. `Out::Save`: write it soon (nothing depends on when).
Each trade has a name for ever (`DealId`: the mark of the host's save and a number). Saves remember the last 256 that counted and that did not.

**Whoever is cut off in between** has it put aside in the save, neither given nor lost, and room for what was promised. When they come into a world the hero names it (`ClientMsg::Deals`), and the world asks around. Who knows the end: the host's save, in any world; the other one of the two, in any world; and if neither of the two knows and both are there it counts then. `tests/trade.rs` cuts each of three players off at each message and each writing, and lets four trade at random with over 300 cuts: once those have met, all things and all gold are there exactly once.

**What remains.** Somebody was cut off after they had put it aside and before they heard how it ended, **and never again meets the host or the other one**. Then nobody can tell them. It stays put aside, for as long as they like. `save.settle_alone(i)` ends it: they have back what they gave *and* get what was promised. **So nothing is ever lost, but in this one case things can exist twice.** A save that is put back by hand to an older one can do the same, of course; that is not looked at.

A world without a host among its players (the dedicated server) judges from memory: if it ends in just that moment only the other one of the two knows.

**What the world looks at**: no more than 24 things and 999,999,999 gold on a side (types and `MOST_GOLD`), every thing known to this version, with affixes that exist, each once (`trade::known`). It does not see the bags: whether somebody has what they lay out is found out when it is put aside, by their own game. There are no broken numbers on the wire, since there are no fractions.

### What is broken

The world counts the blows and is always right. `ClientMsg::Smash { area, thing, blows, dir }` says what a player has struck, `ServerMsg::Broke { at, thing, by, dir, left }` tells everybody in the area (at most 13 bytes, once for each blow). Whoever comes into
an area hears `Rubble` first: one bit for each broken thing, at most 32 bytes, and those that have taken blows. As nothing ever becomes whole but when the place begins anew (`Wake`, `Enter`, `Welcome`), the own hero may go through what they have broken
before the world has answered. A guest who loses the world goes on with what was broken (`World::keep_broken`). `Broth` is a sip out of one of them, for one player alone.

## Below it

* **Mirror** (`knell_sim::Mirror`): a client's picture of the world. **Hero**: the own character. Both know no engine and no network, and the
  headless bot of the tests uses them, so what the tests play is what players play.
* **`Link`**: `Own` (a `World`, here or in a hub) and `WsLink` (a thread with a tokio runtime).
* **Inviting** moves the running world into `knell_server::Hub`, which has one thread. The host's messages go through a queue in memory. The hub
  gives the world back in the end. So a host whose window hangs or is being dragged does not stop the others.
* **A guest who loses the world**: `World::go_on` makes a world from the last snapshot: same place, same enemies with their ids, wounds and
  armour, same gates, and what was done in the other areas. What it can't know: which wave a group was at (it takes the last), enemies more than 30 m away, zones on the ground.

### Times

| | |
| --- | --- |
| Simulation | 30 steps/s; `step(dt)` makes up for 0.25 s at most |
| Snapshots | 15/s, only the newest waits (`Outbox`); enemies within 30 m, at most 120; friends always |
| Events | in order, none left out; within 36 m or the whole area |
| Own state | 15/s |
| Guest gives up | 3 s of silence, then tries again for 6 s, then goes on alone. At once if the host says goodbye |
| Server gives up | 12 s of silence. The seat is kept for 10 minutes |

### Wire format

postcard, one message per binary frame. 13 bytes per enemy, 16 per player, 1/64 m, 1/256 turn. No floats. A client may send 1024 bytes at
once, a server 4096; lists and texts have limits in their types (`List<T, N>`, `Text<N>`). `Hello` and `Rejected` start with bytes that never change, so that every version can be told
who has to update. `PROTOCOL_VERSION` goes up with every change (a test in `knell-protocol` notices when the messages have changed and the number has not); `Content::hash` must be equal as well.

### Trust

* Cheating is not a concern: clients say what they hit. The world only keeps itself in order.
* What matters is the player's computer. **No message can do anything but play**: removing people, closing, changing seats are functions of
  `Hub`, for whoever has started it. `PlayerInfo::host` is set for the player in the same process alone, never for a connection.
* Guests come in through an `Entrance` of their own on `127.0.0.1:0`. `PeerTable::guest_ip` says who they are, right after `accept`; limits go by that.
  `X-Forwarded-For` is only looked at by `Entrance::public(.., true)`.
* Requests with an `Origin` header (web pages) are refused everywhere.
* Limits (`knell_server::limits`): 48 connections at an entrance, 4 per address, 5 s to say hello, 200 messages/s, chat 1.5/s.
* A joined world is somebody else's, though it is at 127.0.0.1: `Session::is_own` goes by how we got there. The token for a seat is kept under the
  proven key of the host (`lilypad:<host_id>`) and told to nobody else; it is forgotten when the game ends.
* SIGPIPE is blocked in all threads with sockets (`knell_server::sigpipe`).

## Dedicated server

`cargo run -p knell-server -- --help`. With `--features lilypad` it can be joined by a code, which it writes to a file, not to the log. An empty
world begins anew after 10 minutes. Nothing is saved: characters belong to the players' own games.
