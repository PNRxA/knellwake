# audiogen

Makes everything in `godot/assets/audio/` with the ElevenLabs API. What the sounds are and how the game uses them: `docs/AUDIO.md`.
These scripts and prompts are MIT; the audio is not (`LICENSE-AUDIO.md`). Needs Python 3, numpy, scipy and ffmpeg with libvorbis.

1. `prompts.json`: prompt, seconds, number of takes, suggested volume and use of every sound; a composition plan for the longer music.
2. `generate.py <prefix>...` buys the missing takes into `out/audiogen/raw/` (not in git) and writes each one to `ledger.json`.
   `--dry-run` shows the price first, `--more 2` buys takes on top, and it refuses to pass `--budget` in total.
3. `build.py [prefix]...` turns takes into game files and writes the manifest. Its `RECIPES` table says which take became what.
   `music_loop.py` finds key, tempo and loop point, and bakes the loop.
4. `measure.py [--table]` checks every shipped file and exits 1 on an outlier.

A track whose plan has `like` needs that track's `song_id` in the ledger: generate the other one first.
Generation is not repeatable. Without the raw takes `build.py` cannot run; buying them again gives different sounds, so the
take numbers in `RECIPES` have to be chosen anew.

No key is sent or stored: the project's cloud environment adds it. Elsewhere set `ELEVENLABS_API_KEY`. Prompts never name a game,
soundtrack, artist or composer.
