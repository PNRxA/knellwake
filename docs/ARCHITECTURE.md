# Architecture

## Goals, in order
1. Your own character never waits on the network.
2. Friends drop in and out of a running game: no lobby, no pause, no reload for anybody.
3. Solo needs no server, socket or thread. It is the same code path as online.
4. Crowds: 60 active enemies in an area with 4 players must be cheap to simulate and to send.
5. Cheating is not a concern (as in the sibling games). Security of the player's *computer* is.

## Crates
| Crate | Role |
| --- | --- |
| `knell-protocol` | Message enums, ids, quantised snapshots, postcard codec, `PROTOCOL_VERSION` |
| `knell-sim` | The world: areas, enemies, bosses, loot tables, content data. No engine, no network, no clock: `step(dt)`, inputs in, events out. Deterministic for a seed |
| `knell-server` | tokio WebSocket hub around `knell-sim`. Lib + bin; the client embeds the lib to host |
| `knell-client` | gdext cdylib. `logic/` engine-free and tested, `view/` draws, `game/` glue, `net/` connection |

## Who decides what
Unlike the side-view sibling (relay server, an enemy "authority" among the clients), the **world is
simulated where the session lives**: in the client's own process when solo or hosting, in the server binary when dedicated.
A crowd would make authority hand-over between clients costly and fragile, and with a simulation that needs no engine there is no reason for it.

| Thing | Decided by |
| --- | --- |
| Your movement, dodge, casts, cooldowns, health | your client, at once |
| Whether your blow or spell hits an enemy | your client, against the enemies it shows; reported as `Hit` and shown at once |
| Enemy health, death, AI, spawns, bosses, doors | the world |
| Whether an enemy's attack hits you | your client, against what it shows (a dodge on your screen is a dodge) |
| Loot | rolled by the world per player; everybody has their own drops |
| Character save | your client; travels to any world |

## One interface, two ways
`knell-sim::World` takes `(PlayerId, ClientMsg)` and yields `(Recipient, ServerMsg)`. Solo passes these in memory; online the hub
passes them through sockets. **Inviting** friends attaches a hub to the world that is already running: the host notices nothing.
A guest who loses the connection goes on alone in a world made from the last snapshot.

Snapshots: 15 Hz, latest-wins, only entities near the player, quantised, target <= 12 bytes per enemy. Events: reliable, ordered.
Remote things are shown ~100 ms in the past and interpolated. Enemy attacks are announced with their start time and wind-up, so
that every client can show the telegraph for its full length.

## Online by code
Lilypad v0.2.0. Its docs/INTEGRATING.md is binding, above all steps 4 and 6 and the required tests: guests get a listener of their own on
127.0.0.1:0 and never the rights of the local player; SIGPIPE is blocked in our runtimes. No code or tunnel address is ever logged.
