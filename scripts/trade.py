#!/usr/bin/env python3
"""Counts what two wardens own together: trade.py <before ada> <before bryn> <after ada> <after bryn>
Things and gold must be exactly as many as before, every single thing there once, and nothing may still be put aside."""
import collections, json, sys

def owns(path):
    s = json.load(open(path))["save"]
    laid = [d["gives"] for d in s.get("deals", [])]
    things = s["worn"] + s["pack"] + s["stash"] + [i for l in laid for i in l["items"]]
    return collections.Counter(json.dumps(i, sort_keys=True) for i in things), s["gold"] + sum(l["gold"] for l in laid), len(laid)

(a, ga, _), (b, gb, _), (c, gc, oc), (d, gd, od) = map(owns, sys.argv[1:5])
print(f"before {sum(a.values())}+{sum(b.values())} things, {ga}+{gb} gold; after {sum(c.values())}+{sum(d.values())} things, {gc}+{gd} gold; put aside {oc}+{od}")
lost, twice = (a + b) - (c + d), (c + d) - (a + b)
# (In a fight there is gold to be won.)
wrong = gc + gd < ga + gb if "--earns" in sys.argv else ga + gb != gc + gd
if lost or twice or wrong or oc + od:
    sys.exit(f"WRONG: {sum(lost.values())} things lost, {sum(twice.values())} twice, gold {gc + gd - ga - gb:+}, put aside {oc + od}")
