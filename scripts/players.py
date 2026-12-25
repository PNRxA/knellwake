#!/usr/bin/env python3
"""Makes one table of the reports that the players of scripts/smoke.sh have written: players.py <folder>"""
import glob, json, os, sys

all_ = [json.load(open(f)) for f in sorted(glob.glob(os.path.join(sys.argv[1], "report-*.json")))]
print("# How they fared\n")
print("| Player | Result | Time | First fight after | Times down | Level | Things | Gold |")
print("| --- | --- | --- | --- | --- | --- | --- | --- |")
for r in all_:
    downs = ", ".join(f"{n} in {a}" for a, n in r["deaths"].items()) or "0"
    first = "-" if r["first_fight"] is None else f"{r['first_fight']:.0f} s"
    print(f"| {r['player']} | {r['result']} | {r['seconds']:.0f} s | {first} | {downs} | {r['level']} | {r['things']} | {r['gold']} |")
names = []
for r in all_:
    for f in r["fights"]:
        if f[0] not in names:
            names.append(f[0])
print("\nDamage taken in each fight, and the least health in it (the last time, if it was fought more than once):\n")
print("| Player | " + " | ".join(names) + " |")
print("| --- |" + " --- |" * len(names))
for r in all_:
    got = {f[0]: f"{f[2]:.0f} ({f[3]:.0f} %)" for f in r["fights"]}
    print(f"| {r['player']} | " + " | ".join(got.get(n, "") for n in names) + " |")
