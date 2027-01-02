# Releasing

**The owner's rule: the macOS build is never part of CI, only of releases, and no release may wait for it: Linux and Windows are
published as soon as they are ready, and macOS is added when it is done.** `scripts/test_release.py` fails if a workflow breaks it.

## Making a release

1. On `main`: `scripts/release.py set 0.2.0` (it changes `Cargo.toml`, `Cargo.lock` and `project.godot`), commit, push. Only plain
   `X.Y.Z` works.
2. GitHub, *Actions*, *Release*, *Run workflow*, branch `main`, tick *Publish this version as a release*. Or
   `gh workflow run release.yml -f publish=true`. Pushing a tag `vX.Y.Z` that fits the version does the same.

**Release notes:** the field *What is new* takes Markdown and stands first in the release's text, above the table of files; left empty, there is
none. It has one line on GitHub's page, so write `\n` for a new line. With `gh`, whole files work:
`gh workflow run release.yml -f publish=true -f notes="$(cat notes.md)"`. The run's summary shows the whole text, in a trial too. A pushed tag
takes no notes; edit the release afterwards.

Without the tick it is a trial: Linux and Windows are checked, built and started, and stay with the run for 14 days.

The run makes the tag and the release once the checks, Linux and Windows have passed. The release then has the game and the
[server](NETWORK.md#dedicated-server) for both, `SHA256SUMS`, and a text that says macOS follows.

## When the Mac is late, or fails

Nothing has to be done while it is waited for. When its two files are ready the same run adds them, `SHA256SUMS` first, and
corrects the text. A green run means that everything is there.

If it fails, or never gets a machine (GitHub gives up after a day), the release stays as it is, complete for the others. *Re-run
failed jobs* then repeats only the Mac, also when a newer version is out: "latest" stays where it is. GitHub offers that button when the run
has ended; if a Mac is still being waited for, *Cancel workflow* first. Files that are published are never replaced.

## When something else fails

* Before the release was made: *Re-run failed jobs*, or a fix on `main` and a new run. Nothing has been published.
* "There is a release v… already": raise the version, or delete the release, draft or tag if it is a leftover.
* "Resource not accessible by integration": `main` has got a change to a workflow file since. Start a new run from `main`.
* A crate's licence "is not allowed" or "has no file with that licence's text": see `ALLOWED` and `FROM_REPOSITORY` in
  `scripts/third_party.py`. CI looks at this for all systems on every push.

## What is in the packages

`scripts/export.sh` makes them; `just package` does so here, for Linux, without an online server. Each is one folder with the program, `LICENSE` and
`THIRD_PARTY.txt` (all crates, Rust, and for the game Godot and the fonts); the game's also has `LICENSE-AUDIO.md` and `PLAYING.md`. The names and the
folder are what [Lily Launcher](https://github.com/PNRxA/lily-launcher) looks for.

The address of the Lilypad server is built into the released game only, by one step of `release.yml` (the repository variable
`LILYPAD_SERVER` replaces it). No check of CI or of a release meets that server: `scripts/smoke.sh` and the step that
starts the packages give the game an address where nobody listens (`scripts/test_release.py` looks). Only `online.yml`, started by hand, plays over it. Nothing is signed by a known developer; the `.app` has the "ad-hoc" signature that Apple's processors demand.
