#!/usr/bin/env python3
"""Ask ElevenLabs for the raw takes named in prompts.json.

  generate.py bell/ hero/dodge      every missing take of the names with these prefixes
  generate.py --more 2 gaunt/idle   two takes on top of those already there
  generate.py 'mother_rook/send$'   this name alone
  generate.py --dry-run ''          what it would cost

Raw takes go to out/audiogen/raw/<name>.<take>.mp3 (not in git). Every paid request is written to
ledger.json (in git): date, model, seconds, credits. The script stops before the ledger's total
would pass --budget, and before the account has fewer than KEEP credits left in its plan. Generation is not repeatable: the same prompt gives another take.

Auth: no key is sent. In the project's cloud environment the network proxy adds it. Elsewhere set
ELEVENLABS_API_KEY, which is sent as the xi-api-key header. Never commit a key.
"""
import argparse, datetime, glob, json, os, sys, urllib.error, urllib.request
from concurrent.futures import ThreadPoolExecutor
from threading import Lock

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
RAW = os.path.join(ROOT, "out", "audiogen", "raw")
LEDGER = os.path.join(HERE, "ledger.json")
API = "https://api.elevenlabs.io/v1/"
SFX_MODEL, MUSIC_MODEL = "eleven_text_to_sound_v3", "music_v2_5"
# Credits per second. Sound effects report what they cost in a header, which goes into the ledger; music does
# not, so the ledger has this rate for it, marked "estimated" (measured on the account on 2026-12-25).
RATE = {"sfx": 11, "music": 13.75}
KEEP = 10000  # credits that stay on the account
lock = Lock()


def headers():
    h = {"Content-Type": "application/json"}
    if os.environ.get("ELEVENLABS_API_KEY"):
        h["xi-api-key"] = os.environ["ELEVENLABS_API_KEY"]
    return h


def used():
    """Credits used on the account in this billing period, and how many the plan has."""
    with urllib.request.urlopen(urllib.request.Request(API + "user/subscription", headers=headers()), timeout=60) as r:
        s = json.load(r)
    return s["character_count"], s["character_limit"]


def plan(p, songs):
    """The chunks of a composition plan. `like` names an earlier track whose sound the first chunk follows."""
    out = []
    for i, c in enumerate(p["chunks"]):
        out.append({"text": f"[{c['name']}]", "duration_ms": round(c["seconds"] * 1000),
                    "positive_styles": p["styles"] + c["styles"], "negative_styles": p["avoid"]})
        if i == 0 and "like" in p:
            song, s = songs[p["like"]]
            out[0] |= {"conditioning_ref": {"song_id": song, "range": {"start_ms": 0, "end_ms": round(min(s, 30) * 1000)}},
                       "condition_strength": p["strength"]}
    return out


def request(name, spec, songs):
    if name.startswith("music/"):
        url = API + "music?output_format=mp3_48000_192"
        if "plan" in spec:
            body = {"composition_plan": {"chunks": plan(spec["plan"], songs)}, "model_id": MUSIC_MODEL,
                    "store_for_inpainting": True}
        else:
            body = {"prompt": spec["prompt"], "music_length_ms": int(spec["seconds"] * 1000),
                    "force_instrumental": True, "model_id": MUSIC_MODEL}
    else:
        url = API + "sound-generation?output_format=mp3_44100_192"
        body = {"text": spec["prompt"], "duration_seconds": spec["seconds"], "model_id": SFX_MODEL,
                "prompt_influence": spec.get("influence", 0.6), "loop": bool(spec.get("loop"))}
    req = urllib.request.Request(url, json.dumps(body).encode(), headers())
    with urllib.request.urlopen(req, timeout=600) as r:
        cost = r.headers.get("character-cost")
        return r.read(), None if cost is None else int(cost), body["model_id"], r.headers.get("song-id")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("prefix", nargs="+")
    ap.add_argument("--more", type=int, default=0)
    ap.add_argument("--budget", type=int, default=300000)
    ap.add_argument("--dry-run", action="store_true")
    a = ap.parse_args()
    book = json.load(open(os.path.join(HERE, "prompts.json")))
    book = {**book["sounds"], **book["music"]}
    ledger = json.load(open(LEDGER)) if os.path.exists(LEDGER) else []
    jobs = []
    for name, spec in book.items():
        if not any(name == p[:-1] if p.endswith("$") else name.startswith(p) for p in a.prefix):
            continue
        have = [int(f.split(".")[-2]) for f in glob.glob(os.path.join(RAW, name + ".*.mp3"))]
        last = max(have, default=0)
        n = a.more or max(0, spec["takes"] - len(have))
        jobs += [(name, last + i + 1, spec) for i in range(n)]
    if not jobs:
        sys.exit("nothing to do")
    est = lambda s, n: int(s * RATE["music" if n.startswith("music/") else "sfx"]) + 1  # noqa: E731
    spent = sum(e["credits"] for e in ledger)
    want = sum(est(s["seconds"], n) for n, _, s in jobs)
    print(f"{len(jobs)} takes, about {want} credits; {spent} spent so far of {a.budget}")
    if spent + want > a.budget:
        sys.exit("over budget: nothing sent")
    if a.dry_run:
        return
    before, limit = used()
    if before + want > limit - KEEP:  # never beyond the plan: that could cost money
        sys.exit(f"{limit - before} credits left on the account: nothing sent")
    songs = {e["name"]: (e["song_id"], e["seconds"]) for e in ledger if e.get("song_id")}

    def one(job):
        name, take, spec = job
        try:
            data, cost, model, song = request(name, spec, songs)
        except urllib.error.HTTPError as e:
            return f"{name}.{take}: HTTP {e.code} {e.read()[:300].decode(errors='replace')}"
        except OSError as e:
            return f"{name}.{take}: {e}"
        path = os.path.join(RAW, f"{name}.{take}.mp3")
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as f:
            f.write(data)
        with lock:
            ledger.append({"name": name, "take": take, "date": datetime.date.today().isoformat(),
                           "model": model, "seconds": spec["seconds"], "credits": est(spec["seconds"], name) if cost is None else cost,
                           **({"estimated": True} if cost is None else {}),
                           **({"song_id": song} if song else {})})
            with open(LEDGER, "w") as f:
                f.write("[\n" + ",\n".join(json.dumps(e) for e in ledger) + "\n]\n")
        print(f"{name}.{take}: {cost} credits", flush=True)
        return None

    # Two at a time: the account is shared, and its plan allows few requests at once.
    with ThreadPoolExecutor(2) as pool:
        errors = [e for e in pool.map(one, jobs) if e]
    print(f"account: {before} -> {used()[0]} credits used this period")
    if errors:
        sys.exit("FAILED:\n" + "\n".join(errors))


if __name__ == "__main__":
    main()
