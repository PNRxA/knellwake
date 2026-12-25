#!/usr/bin/env python3
"""Raw takes -> the files the game ships, and godot/assets/audio/manifest.json.

  build.py                 everything
  build.py bell ui/move    names with these prefixes

RECIPES is the record of which take became which file and what was done to it. What one-shots go
through: high-pass, trim, optional edits, loudness match (loudest 400 ms) with a limiter, 5 ms or longer
fades, mono Ogg Vorbis. Beds and music are stereo, matched by integrated loudness, and their loop
is baked into the file: play from 0 to the end, then go on from loop_start_s.
"""
import json, os, sys
import numpy as np
import dsp
from dsp import SR
from music_loop import build_track

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
RAW = os.path.join(ROOT, "out", "audiogen", "raw")
OUT = os.path.join(ROOT, "godot", "assets", "audio")
CEILING = -2.0  # dBTP aimed at before the Vorbis encoder, which overshoots a little
# Loudest 400 ms (LUFS) of the one-shots of a category; beds by integrated loudness.
TARGET = {"hero": -20, "bell": -17, "gaunt": -20, "mourner": -20, "penitent": -20, "wheelbearer": -17,
          "world": -22, "ui": -26, "bed": -26, "music": -18}
D3, D4, D5, A5, D6, A6 = 146.83, 293.66, 587.33, 880.0, 1174.66, 1760.0


def raw(name, take, channels=1):
    return dsp.decode(os.path.join(RAW, f"{name}.{take}.mp3"), channels)


def take(name, n, hp=60, lp=None, head=-34, tail=-46, max_s=None, level=0.0, fade=0.03):
    """One take, cleaned. `level` 0..1 evens out a swell, so that a quiet beginning is heard."""
    x = dsp.highpass(raw(name, n), hp)
    if lp:
        x = dsp.lowpass(x, lp)
    x = dsp.trim(x, head, tail)
    if level:
        w = int(0.06 * SR)
        e = np.sqrt(np.convolve(x ** 2, np.ones(w) / w, "same")) + 1e-9
        x = dsp.fades(x * np.maximum(e / e.max(), 0.03) ** -level, 0.003, fade)
    if max_s and len(x) > max_s * SR:
        x = dsp.fades(x[:int(max_s * SR)], 0, min(0.25, max_s / 3))
    return x


def tuned(name, n, source_hz, target_hz, **kw):
    """The take resampled so that its partial near `source_hz` lands on `target_hz`."""
    x = take(name, n, tail=-60, **kw)
    near = [f for f, _ in dsp.partials(x, 10) if abs(f / source_hz - 1) < 0.03]
    if not near:
        sys.exit(f"{name}.{n}: no partial near {source_hz} Hz")
    y = dsp.speed(x, target_hz / near[0])
    return y / np.abs(y).max()


def mix(*parts):
    """parts: (seconds, dB, sound)"""
    out = np.zeros(max(int(t * SR) + len(x) for t, _, x in parts))
    for t, g, x in parts:
        out[int(t * SR):int(t * SR) + len(x)] += x * 10 ** (g / 20)
    return out


def norm(x):
    return x / np.abs(x).max()


def cut(x, seconds, fade):
    return dsp.fades(x[:int(seconds * SR)], 0, fade)


def damp(x, tau):
    return x * np.exp(-np.arange(len(x)) / SR / tau)


# The hand bell. Clean strikes and the partial that is heard as their note.
HAND = {2: 764.8, 3: 720.5, 4: 725.7}
LOW = {2: 282.6, 3: 280.6}


def hand(n, hz):
    return tuned("bell/src_full", n, HAND[n], hz)


def tower(n, hz):
    return tuned("bell/src_low", n, LOW[n], hz)


def choir(n):
    return tuned("bell/src_choir", n, 293.9, D4)


def weak(n, rattle):
    """Cracked: the strike beside a copy of itself 80 cents sharp, both choked at once, and a loose rattle."""
    a, b = hand(n, D5), hand(n, D5 * 2 ** (80 / 1200))
    r = norm(dsp.lowpass(dsp.speed(take("bell/src_weak", rattle), 0.5), 3000))
    return cut(mix((0, 0, damp(a, 0.07)), (0.004, -3, damp(b, 0.06)), (0, -9, damp(r, 0.12))), 0.6, 0.2)


def full(n, low):
    return cut(mix((0, 0, hand(n, D5)), (0, -5, tower(low, D4))), 3.4, 1.6)


def peal(a, b, low):
    return cut(mix((0, 0, hand(a, D5)), (0.17, -1, hand(b, A5)), (0, -2, tower(low, D3)), (0, -6, tower(low, D4)),
                   (0.62, -5, hand(b, D5)), (0.80, -6, hand(a, A5)), (0.05, -14, choir(1))), 5.0, 2.4)


def note(hz):
    x = tuned("bell/src_marimba", 4, 263.4, hz)
    from scipy import signal
    b, a = signal.iirnotch(hz * 331.5 / 263.4, 8, SR)  # its own major third would fight a minor tune
    return norm(signal.lfilter(b, a, x))


def two_notes(first, second):
    return cut(mix((0, 0, note(first)), (0.24, 0, note(second))), 1.2, 0.5)


def singles(name, takes, **kw):
    return [lambda n=n: take(name, n, **kw) for n in takes]


RECIPES = {
    "hero/step_wet_stone": singles("hero/step_wet_stone", (2, 3, 4, 6), max_s=0.3, hp=90),
    "hero/cloak": singles("hero/cloak", (1, 3, 4), hp=120),
    "hero/dodge": singles("hero/dodge", (1, 2, 4), hp=90),
    "hero/blade_1": singles("hero/blade_1", (1, 3), hp=180),
    "hero/blade_2": singles("hero/blade_2", (1, 2), hp=140),
    "hero/blade_3": singles("hero/blade_3", (2, 3), hp=100),
    "hero/swing_heavy": singles("hero/swing_heavy", (2, 3), hp=70, head=-26),
    "hero/hit_flesh": singles("hero/hit_flesh", (2, 3, 6, 7), max_s=0.28),
    "hero/hit_bone": singles("hero/hit_bone", (1, 2, 3), head=-22, max_s=0.3, lp=9000),
    "hero/hit_iron": singles("hero/hit_iron", (1, 2, 4), max_s=0.5),
    "hero/crit": singles("hero/crit", (1, 3)),
    "hero/proj_charge": singles("hero/proj_charge", (2,), hp=90),
    "hero/proj_shoot": singles("hero/proj_shoot", (1, 3), hp=80, head=-24),
    "hero/proj_impact": singles("hero/proj_impact", (2, 3), head=-20),
    "hero/area_cast": singles("hero/area_cast", (1,), head=-26),
    "hero/area_release": singles("hero/area_release", (2, 3), hp=40),
    "hero/hurt": singles("hero/hurt", (1, 2, 4), head=-24),
    "hero/downed": singles("hero/downed", (1,)),
    "hero/revive": [lambda: cut(mix((0, -4, norm(take("hero/revive", 1, hp=120))), (0.25, -4, choir(2)),
                                    (0.35, -10, hand(2, D5))), 2.6, 1.0)],
    "hero/level_up": [lambda: cut(mix((0, 0, tuned("hero/level_up", 3, 585.9, D5)), (0, -8, hand(4, D5))), 2.5, 0.8)],
    "bell/toll_weak": [lambda: weak(2, 2), lambda: weak(3, 3), lambda: weak(4, 4)],
    "bell/toll_full": [lambda: full(2, 3), lambda: full(3, 2), lambda: full(4, 3)],
    "bell/toll_peal": [lambda: peal(2, 4, 3), lambda: peal(4, 3, 2)],
    "bell/toll_ready": [lambda: cut(hand(2, D6), 1.2, 0.6)],
    "gaunt/idle": singles("gaunt/idle", (1, 2), hp=90, level=0.4),
    "gaunt/telegraph": singles("gaunt/telegraph", (2, 3), head=-20, max_s=0.4, lp=4500),
    "gaunt/attack": singles("gaunt/attack", (1, 3), head=-24),
    "gaunt/hurt": singles("gaunt/hurt", (1, 2), head=-24),
    "gaunt/death": [lambda: mix((0, -4, norm(take("gaunt/src_breath", 1, hp=90, max_s=0.9))), (0.5, 0, norm(take("gaunt/death", 3)))),
                    lambda: mix((0, -4, norm(take("gaunt/src_breath", 2, hp=90, max_s=0.9))), (0.55, 0, norm(take("gaunt/death", 1))))],
    "mourner/idle": singles("mourner/idle", (1, 3), hp=120),
    "mourner/telegraph": singles("mourner/telegraph", (1, 2), hp=700, head=-18, level=0.5, max_s=0.45),
    "mourner/attack": singles("mourner/attack", (1, 3), hp=250, head=-18),
    "mourner/hurt": singles("mourner/hurt", (2, 3), hp=150, head=-24),
    "mourner/death": singles("mourner/death", (2, 3), hp=120, head=-24),
    "penitent/idle": singles("penitent/idle", (1, 3), lp=6000),
    "penitent/telegraph": singles("penitent/telegraph", (1, 2), lp=2500, head=-18, level=0.6, max_s=0.55),
    "penitent/attack": singles("penitent/attack", (1, 2), head=-22),
    "penitent/hurt": singles("penitent/hurt", (1, 3), head=-24),
    "penitent/death": singles("penitent/death", (1, 3), head=-22, lp=9000),
    "wheelbearer/intro": singles("wheelbearer/intro", (2,), hp=40, level=0.2),
    "wheelbearer/windup": singles("wheelbearer/windup", (1, 3), head=-20, level=0.4, lp=3000, max_s=0.55),
    "wheelbearer/slam": singles("wheelbearer/slam", (1, 3), hp=35),
    "wheelbearer/sweep": singles("wheelbearer/sweep", (1, 3), hp=45, head=-22),
    "wheelbearer/phase": singles("wheelbearer/phase", (1,), hp=45),
    "wheelbearer/stagger": singles("wheelbearer/stagger", (1,), hp=45, head=-24),
    "wheelbearer/death": singles("wheelbearer/death", (3,), hp=40, level=0.25, fade=0.4),
    "world/candle": singles("world/candle", (2, 3), hp=120, head=-24, max_s=0.5),
    "world/door": singles("world/door", (1,)),
    "world/gate": singles("world/gate", (2,), hp=50),
    "world/chest": singles("world/chest", (1,), head=-24),
    "world/gold": singles("world/gold", (1, 2, 4), head=-22, lp=6500, max_s=0.4),
    "world/drop_common": singles("world/drop_common", (2, 3), hp=80, max_s=0.25),
    "world/drop_magic": [lambda: cut(mix((0, 0, norm(take("world/drop_magic", 2))), (0.03, -9, hand(4, A6))), 0.8, 0.4),
                         lambda: cut(mix((0, 0, norm(take("world/drop_magic", 1))), (0.03, -9, hand(2, A6))), 0.8, 0.4)],
    "world/drop_rare": [lambda: cut(mix((0, 0, norm(take("world/drop_rare", 1, max_s=0.4))), (0.08, -4, hand(4, D6)),
                                        (0.24, -4, hand(2, A6))), 1.6, 0.8)],
    "world/drop_relic": [lambda: cut(mix((0, 0, norm(take("world/drop_relic", 2, hp=40))), (0.05, -3, tower(3, D3)),
                                         (0.12, -3, choir(1)), (0.18, -5, hand(4, D5)), (0.42, -6, hand(2, A5)),
                                         (0.66, -7, hand(4, D6))), 3.6, 1.4)],
    "world/pickup": singles("world/pickup", (1, 2), hp=100, max_s=0.3),
    "world/player_joined": [lambda: two_notes(D4, A5 / 2)],
    "world/player_left": [lambda: two_notes(A5 / 2, D4)],
    "ui/move": singles("ui/move", (1, 3), max_s=0.08, hp=200, lp=6000),
    "ui/confirm": [lambda: mix((0, 0, norm(take("ui/confirm", 2, hp=100, max_s=0.2))), (0.01, -10, cut(hand(2, D6), 0.35, 0.3)))],
    "ui/back": singles("ui/back", (6,), hp=80, max_s=0.2),
    "ui/bag_open": singles("ui/bag_open", (2,), hp=120, head=-26),
    "ui/bag_close": singles("ui/bag_close", (2,), hp=100),
    "ui/equip": singles("ui/equip", (1, 2), hp=80, max_s=0.4),
    "ui/error": singles("ui/error", (2,), hp=80, max_s=0.25),
}
# name: (take, from s, to s, crossfade s, high-pass Hz, dB above the mean level left to single peaks)
LOOPS = {
    "hero/area_linger": (2, 0.0, 6.0, 0.5, 50, 14),
    "wheelbearer/roll_loop": (3, 0.0, 6.0, 0.4, 40, 10),
    "world/rain_loop": (1, 0.0, 20.0, 1.5, 60, 12),
    "world/cloister_loop": (3, 0.0, 22.0, 2.0, 40, 12),
}


def finish(x, target):
    """Loudness match; where the peaks stand in the way they are limited, by 8 dB at most."""
    for _ in range(3):
        x = x * 10 ** ((target - dsp.loudest(x)) / 20)
        over = dsp.true_peak(x) - CEILING
        if over > 8:
            x = x * 10 ** ((8 - over) / 20)
        if over > 0:
            x = dsp.limit(x, CEILING)
    over = dsp.true_peak(x) - CEILING
    x = x * 10 ** (-max(0, over) / 20)
    return dsp.fades(x, 0.0007, 0.005)


def bed(name):
    n, a, b, xf, hp, peaks = LOOPS[name]
    ch = 2 if name.startswith("world/") else 1
    x = dsp.highpass(raw(name, n, ch), hp)[int(a * SR):int(b * SR)]
    if name == "wheelbearer/roll_loop":  # its loudness wanders: even it out over half seconds
        w = int(0.5 * SR)
        e = np.sqrt(np.convolve(x ** 2, np.ones(w) / w, "same"))
        x = x * (np.maximum(e, 0.1 * e.max()) / e.max()) ** -0.8
    k = int(xf * SR)
    t = np.linspace(0, np.pi / 2, k).reshape((-1,) + (1,) * (ch - 1))
    y = x[k:].copy()
    y[-k:] = y[-k:] * np.cos(t) + x[:k] * np.sin(t)
    target = TARGET["bed"]
    for _ in range(4):
        y *= 10 ** ((target - dsp.integrated(np.concatenate([y, y])[:len(y) + SR])) / 20)
        y = dsp.limit(np.concatenate([y, y, y]), target + peaks)[len(y):2 * len(y)]
    return y


def main():
    want = sys.argv[1:] or [""]
    book = json.load(open(os.path.join(HERE, "prompts.json")))
    ledger = json.load(open(os.path.join(HERE, "ledger.json")))
    path = os.path.join(OUT, "manifest.json")
    old = json.load(open(path)) if os.path.exists(path) else {}
    done = {}
    hit = lambda n: any(n.startswith(p) for p in want)  # noqa: E731

    def entry(name, spec, files, seconds, sources, **more):
        paid = [e for e in ledger if e["name"] in sources]
        return {"category": name.split("/")[0], "use": spec["use"], "files": files, "seconds": seconds,
                "volume_db": spec["volume_db"], "loop": bool(spec.get("loop")), **more,
                "date": max((e["date"] for e in paid), default=None),
                "credits": sum(e["credits"] or 0 for e in paid if e["name"] == name),
                "prompt": spec.get("prompt"), **({"also_from": sorted(sources - {name})} if sources - {name} else {})}

    # Prompts of the raw material that a recipe takes from elsewhere.
    parts = {}
    for name, spec in {**book["sounds"], **book.get("built", {})}.items():
        if name not in RECIPES and name not in LOOPS:
            continue
        if not hit(name):
            continue
        for f in os.listdir(os.path.join(OUT, name.split("/")[0])) if os.path.isdir(os.path.join(OUT, name.split("/")[0])) else []:
            if f.rsplit("_", 1)[0] == name.split("/")[1] or f == name.split("/")[1] + ".ogg":
                os.remove(os.path.join(OUT, name.split("/")[0], f))
        used.clear()
        files, seconds = [], []
        if name in LOOPS:
            xs, q = [bed(name)], 4
        else:
            cat = name.split("/")[0]
            xs, q = [finish(f(), TARGET[cat]) for f in RECIPES[name]], 5
        for i, x in enumerate(xs):
            rel = name + (f"_{i + 1:02d}" if len(xs) > 1 else "") + ".ogg"
            dsp.encode(x, os.path.join(OUT, rel), q)
            x = dsp.decode(os.path.join(OUT, rel))  # ffmpeg writes a very short file a few ms longer or shorter
            files.append("res://assets/audio/" + rel)
            seconds.append(round(len(x) / SR, 4))
        more = {"loop_start_s": 0.0, "loop_end_s": seconds[0]} if name in LOOPS else {}
        if name.startswith("bell/"):
            more["pitch"] = PITCH[name]
        done[name] = entry(name, spec, files, seconds, set(used) | ({name} if name in LOOPS else set()), **more)
        print(name, *seconds)
    for name, spec in book["music"].items():
        if not hit(name) or not os.path.exists(os.path.join(RAW, f"{name}.1.mp3")):
            continue
        rel = name + ".ogg"
        info = build_track(name, spec, RAW, os.path.join(OUT, rel), TARGET["music"])
        done[name] = entry(name, spec, ["res://assets/audio/" + rel], [info.pop("seconds")], {name}, **info)
        print(name, done[name]["seconds"], info)
    sounds = {k: v for k, v in {**old.get("sounds", {}), **done}.items() if k in RECIPES or k in LOOPS or k in book["music"]}
    parts = {n: book["sounds"][n]["prompt"] for n in sorted({p for v in sounds.values() for p in v.get("also_from", [])})}
    man = {"version": 1, "licence": "Not MIT: see LICENSE-AUDIO.md", "source": "ElevenLabs", "key": "D minor",
           "auditioned": False, "sounds": dict(sorted(sounds.items())), "raw_material_prompts": parts}
    os.makedirs(OUT, exist_ok=True)
    with open(path, "w") as f:
        json.dump(man, f, indent=1, ensure_ascii=False)
        f.write("\n")


PITCH = {"bell/toll_weak": "D5, sour (a second partial 80 cents sharp)", "bell/toll_full": "D5 over D4",
         "bell/toll_peal": "D5 and A5 over D3 and D4", "bell/toll_ready": "D6"}
used = []
_decode_raw = raw


def raw(name, n, channels=1):  # noqa: F811 - notes what a recipe reads, for the manifest
    used.append(name)
    return _decode_raw(name, n, channels)


if __name__ == "__main__":
    main()
