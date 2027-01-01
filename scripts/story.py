#!/usr/bin/env python3
"""Has somebody kept their own story in a friend's world? story.py <area:level where they stood> <file before> <file after> [own [<step that is theirs all the same> ...]]

Nothing done may be missing or changed, their level may not fall, they still stand in their own area, and of the friend's story
they have only what would have come next for them (whatever a step needs is there, too). `own`: the friend is far ahead, so there
is nothing at all of what is not in their own area."""
import json, os, sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../godot/data")
area = sys.argv[1].split(":")[0]
old, new = (json.load(open(f))["save"] for f in sys.argv[2:4])
bad = []
before, after = old.get("story", {}), new.get("story", {})
for k, v in before.items():
    if after.get(k) != v:
        bad.append(f"{k} was {v} and is {after.get(k)}")
if new["sheet"]["level"] < old["sheet"]["level"]:
    bad.append("a level is lost")
mine = json.load(open(f"{ROOT}/{area}.json"))
if not new.get("at") or new["at"][0] != mine["id"]:
    bad.append(f"stands in area {new.get('at')} instead of {area}")
for k in set(after) - set(before):
    key, step = k.split("/")[-2:]
    if "own" in sys.argv[4:] and key != area and k not in sys.argv[5:]:
        bad.append(f"{k} is the friend's")
    d = json.load(open(f"{ROOT}/{key}.json"))
    e = next(e for e in d["events"] if e["key"] == step)
    for need in e.get("after", []):
        need = need if "/" in need else f"{key}/{need}"
        if need not in after:
            bad.append(f"{k} without {need}")
print(f"{area}: {len(before)} steps before, {len(after)} after, level {old['sheet']['level']} to {new['sheet']['level']}, stands at {new.get('at')}",
      "; ".join(bad))
sys.exit(1 if bad else 0)
