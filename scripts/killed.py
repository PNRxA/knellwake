#!/usr/bin/env python3
"""After the game was killed: does the file hold what the warden owned, and does the game begin with it again?
killed.py <log of the killed run> <file of the warden> <log of the next run>

A thing may be missing for as long as saving waits (half a second after picking it up), a level for a little longer."""
import json, re, sys

log, file, again = (open(f, errors="replace").read() for f in sys.argv[1:4])
owns = [(float(t), int(l), int(n)) for t, l, n in re.findall(r"^OWNS ([\d.]+) (\d+) (\d+)$", log, re.M)]
if not owns:
    sys.exit("the killed run has not said what it owned")
if owns[-1][2] == 0:
    sys.exit("failed setup: the warden owned nothing when the game was killed, so this shows nothing")
s = json.loads(file)["save"]
level, things = s["sheet"]["level"], sum(len(s.get(k, [])) for k in ("worn", "pack", "stash"))
end = owns[-1][0]
def lately(i, wait):
    """What was true at some moment of the last seconds."""
    before = [o for o in owns if o[0] < end - wait]
    return {o[i] for o in owns if o[0] >= end - wait} | {o[i] for o in before[-1:]}
m = re.search(r"begins at level (\d+) with (\d+) things", again)
if not m:
    sys.exit("the next run has not begun")
print(f"at the end level {owns[-1][1]} with {owns[-1][2]} things; saved: level {level} with {things}; begins with level {m[1]} and {m[2]}")
if (int(m[1]), int(m[2])) != (level, things):
    sys.exit("that is not what is in the file")
if things not in lately(2, 1.0):
    sys.exit(f"things are lost: lately there were {sorted(lately(2, 1.0))}")
if level not in lately(1, 8.0):
    sys.exit(f"levels are lost: lately it was {sorted(lately(1, 8.0))}")
