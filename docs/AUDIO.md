# Audio

**Nobody has listened to these files yet.** They were made, picked and checked by measurement and by looking at spectrograms.
That finds a silent, clipped, late, mistuned or badly looped file. It does not find an ugly one, or one that sounds like
something else than its name. Somebody has to play them all; most in doubt are the voices (`hurt`, `death`, `idle`,
`wheelbearer/intro`, `phase`), `ui/bag_open` and `world/candle`.

## For the game
`godot/assets/audio/manifest.json` lists every sound under `sounds["category/name"]`:

| Field | Meaning |
| --- | --- |
| `files`, `seconds` | the variants and their lengths; pick one at random, not the same twice running |
| `volume_db` | suggested volume. Files are equally loud within a category, so this alone makes the mix |
| `loop`, `loop_start_s`, `loop_end_s` | play from 0 to the end of the file (= `loop_end_s`), then go on from `loop_start_s` (Godot: `loop_offset`). The seam is baked in: no crossfade needed |
| `key`, `bpm`, `loop_bars`, `first_beat_s` | music only. `first_beat_s` is an estimate (about 20 ms) and may be half a beat out in `cloister_explore` |
| `pitch` | bells only |
| `prompt`, `date`, `credits`, `also_from` | where it came from. `credits` counts unused takes too; `also_from` names raw material, whose prompts are at the end of the file |

One-shots are mono, for playing at a place; music and world beds are stereo. Ogg Vorbis, 44.1 kHz.

| Category | Loudness | Files |
| --- | --- | --- |
| hero, gaunt, mourner, penitent | -20 LUFS (loudest 400 ms) | one-shots |
| bell, wheelbearer | -17 LUFS (loudest 400 ms) | one-shots |
| world | -22 LUFS (loudest 400 ms) | one-shots |
| ui | -26 LUFS (loudest 400 ms) | one-shots |
| loops that are not music | -26 LUFS integrated | `*_loop`, `hero/area_linger` |
| music | -18 LUFS integrated | `music/*` |

Very short clicks stay up to 4 dB below: their peaks may not go higher.

## The key is D
Bells and music share **D minor** (A = 440 Hz). Later areas should stay on D as well (D minor, dorian, phrygian), or the bells must be tuned again.

| Sound | Notes |
| --- | --- |
| `bell/toll_weak` | D5 beside a copy 80 cents sharp, choked at once, with a loose rattle: cracked |
| `bell/toll_full` | D5 over D4, rings 3.4 s |
| `bell/toll_peal` | two hand bells, D5 and A5, answering each other over a tower bell on D3 and D4 and a faint choir, 5 s |
| `bell/toll_ready` | D6, soft: the bell is charged |

The bells are open fifths and octaves plus a tower bell's own minor third (F), so they fit any D minor chord. Relic and rare drops, level
up, revive, confirm and the joined / left notes (D4 to A4, A4 to D4) use the same bells or notes.

## Telegraphs
All start at full strength within 0.05 s and last at most 0.6 s. Each has its own band: gaunt a cage rattle around 2 kHz, mourner a steel shing
around 8 kHz, penitent an iron groan around 600 Hz, the Wheelbearer a ratcheting wooden creak below 1.5 kHz. `measure.py` fails if two of
them share more than 65 % of their energy by band. Keep them louder than everything but the hero's own hits.

## Music
`cloister_combat` was generated to follow `cloister_explore` and runs at exactly twice its tempo (144 and 72 BPM), so the game can cross-fade
between them on a beat. They are matching tracks, not stems of one recording: do not play both at full volume. `wheelbearer` and
`wheelbearer_phase2` share 132 BPM in the same way. The title is in free time and has no bars. The low end of the two cloister tracks
is turned down (6 and 9 dB below 160 Hz), because their drone hid the rest on small speakers.

## Licence
Read on 2026-12-25. This is a reading of the terms, not legal advice. The account was on the paid Creator plan.

- [Sound effects](https://elevenlabs.io/sound-effects-terms) (ElevenCreative Terms, Exhibit 4, updated 18 December 2026): games may use
  the output, commercially if the plan allows it, but only **combined with other material**. It may not be sold or licensed on its own, nor made
  "available as isolated audio files or samples", nor as part of a sound library.
- [Music](https://elevenlabs.io/music-terms) (updated 9 October 2026), Creator plan: for individuals; online and offline commercial use except film, TV,
  radio and "Studio Games". An indie game is allowed: under $500,000 revenue since release, from somebody whose games made under
  $1,000,000 in the last financial year. No attribution needed. A "Music Library", a collection others can download for their own content, is forbidden.
- [Prohibited use policy](https://elevenlabs.io/use-policy) (updated 9 October 2026): do not disguise that the audio is AI-generated.

**Open question:** whether plain `.ogg` files in a public repository count as "isolated audio files". The terms do not mention source
repositories, and this could not be verified. `LICENSE-AUDIO.md` grants nobody any use outside the game, but the files can still be downloaded one
by one. To be sure, ask ElevenLabs for permission in writing, or keep the audio out of the public repository and ship it only inside builds.

Also not verified: which terms applied to the account before that day, and whether the plan carries a separate agreement.

## Credits
`tools/audiogen/ledger.json` has every paid request. Sound effects report their price (11 credits a second). Music does not: its figures
are 13.75 credits a second, measured on the account's counter.
