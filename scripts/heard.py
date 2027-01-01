#!/usr/bin/env python3
"""Which sounds of a list were asked for in these runs, and which never: heard.py <log> [<log> ...]

The list is everything that was made for acts 1 and 2 in the second round (docs/AUDIO.md)."""
import os, re, sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
doc = open(f"{ROOT}/docs/AUDIO.md").read().split("## Acts 1 and 2: the second round")[1].split("### Music: two tunes")
made = set()
for line in doc[0].splitlines():
    cells = [c.strip() for c in line.strip().strip("|").split("|")]
    if not line.startswith("|") or len(cells) < 2:
        continue
    # The first cell of the sounds, the second of what is worn; short names belong to the group of the one before.
    group = None
    for name in re.findall(r"`([\w/]+)`", cells[0] if "/" in cells[0] else cells[1]):
        group = name.split("/")[0] if "/" in name else group
        if group:
            made.add(name if "/" in name else f"{group}/{name}")
for line in doc[1].split("**Each boss")[0].splitlines():
    cells = line.split("|")
    if len(cells) > 3:
        made |= {f"music/{n}" for c in cells[2:4] for n in re.findall(r"`(\w+)`", c)}
made |= {"music/the_heap", "music/the_reeve", "music/choirmaster", "music/harvest_home"}
made -= {"thing/hurdle_open", "thing/beam_fall", "world/fire_loop"}
heard, silent = set(), []
for f in sys.argv[1:]:
    text = open(f).read()
    for m in re.finditer(r"SMOKE: all that was heard: (.*)", text):
        heard |= set(m[1].split())
    silent += re.findall(r"longest without music: ([\d.]+)", text)
never = sorted(made - heard)
print(f"{len(made & heard)} of {len(made)} were asked for; longest without music, by run: {', '.join(silent)} s")
print("never:", " ".join(never) or "none")
sys.exit(bool(never))
