#!/usr/bin/env python3
"""Measures every shipped sound against what is expected of its category; exit 1 on any outlier.

  measure.py            only the outliers and a summary
  measure.py --table    a line for every file as well

These are measurements, not a listening test: they find a silent, clipped, late, badly looped or
mistuned file, not an ugly or wrong one.
"""
import json, os, sys
import numpy as np
import dsp
from dsp import SR

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
AUDIO = os.path.join(ROOT, "godot", "assets", "audio")
MAX_TOTAL_MB = 140
# (loudest 400 ms in LUFS, tolerance down): short clicks stay below when the limiter has done all it may.
LOUD = {"hero": (-20, 4), "bowl": (-17, 4), "bowl/splash": (-21, 4), "break": (-19, 4), "skill": (-20, 5), "gaunt": (-20, 4), "mourner": (-20, 4), "penitent": (-20, 4),
        "wheelbearer": (-17, 3), "world": (-22, 4), "ui": (-26, 4), "relic": (-22, 4), "nest_root": (-19, 4),
        "stookling": (-23, 4), "rook": (-23, 4), "hurdle_ram": (-20, 4), "gleaner": (-20, 4), "pressman": (-20, 4),
        "rookwife": (-20, 4), "tatterjack": (-20, 4), "old_harrow": (-17, 3),
        "voice_a": (-20, 2), "voice_b": (-20, 2), "pallbearer": (-20, 4), "candler": (-20, 4), "cockler": (-23, 4), "creelman": (-20, 4),
        "netmender": (-20, 4), "grey_angler": (-20, 4), "shallow_twin": (-20, 4), "strandling": (-20, 4), "tidewife": (-17, 3),
        "boxhound": (-20, 4), "trellis_crawler": (-20, 4), "pitcher_monk": (-20, 4), "skepbearer": (-20, 4), "shriekroot": (-20, 4),
        "graftling": (-22, 4), "root": (-20, 4), "heartroot": (-20, 4), "mother_vetch": (-17, 3), "elite": (-19, 4), "event": (-17, 4),
        "novice": (-21, 4), "people": (-22, 3), "dog": (-22, 4), "penny": (-22, 4), "house": (-22, 4), "step": (-19, 4), "thing": (-19, 4), "the_heap": (-18, 4), "drover": (-20, 4), "salt_saint": (-20, 4), "oarsman": (-20, 4), "buoyman": (-20, 4), "wrackman": (-20, 4), "harbourmaster": (-18, 4), "eel_father": (-17, 4), "windfall": (-21, 4), "toper": (-20, 4), "the_reeve": (-18, 4), "mother_rook": (-17, 4), "strawbeast": (-19, 4), "weathercock": (-20, 4),
        "choirmaster": (-18, 4), "delver": (-20, 4), "scrivener": (-20, 4), "thurifer": (-20, 4), "chorister": (-20, 4)}
BED, MUSIC = -26, -18
LONGEST = {"relic": 1.4, "nest_root": 1.8, "hero": 2.7, "bowl": 4.6, "break": 1.1, "skill": 0.8, "gaunt": 2, "mourner": 2, "penitent": 2, "wheelbearer": 4.5, "world": 4.1, "ui": 3.1,
           "stookling": 1, "rook": 0.8, "hurdle_ram": 2, "gleaner": 2, "pressman": 2.3, "rookwife": 2, "tatterjack": 2, "old_harrow": 5,
           "voice_a": 1.6, "voice_b": 1.6, "pallbearer": 2.2, "candler": 2, "cockler": 1, "creelman": 2, "netmender": 2, "grey_angler": 1.5,
           "shallow_twin": 2, "strandling": 2, "tidewife": 4.6,
           "boxhound": 2, "trellis_crawler": 2, "pitcher_monk": 2.2, "skepbearer": 2, "shriekroot": 2.6, "graftling": 1.2, "root": 1.8,
           "heartroot": 3.6, "mother_vetch": 7, "elite": 3, "event": 11.1,
           "novice": 1.5, "drover": 2.2, "salt_saint": 2, "oarsman": 2, "buoyman": 2.2, "wrackman": 1.8, "harbourmaster": 3.3, "eel_father": 4, "windfall": 1.2, "toper": 2.6, "the_reeve": 4.6, "mother_rook": 5, "strawbeast": 2.3, "weathercock": 2.5, "people": 4.2, "dog": 1.6, "penny": 1.8, "house": 6.7, "step": 13.1, "thing": 3.3, "the_heap": 3.6, "choirmaster": 3, "delver": 2,
           "scrivener": 1.6, "thurifer": 2, "chorister": 2.2}
# Who is met together: only their telegraphs have to be told apart.
TOGETHER = [{"gaunt", "mourner", "penitent", "pallbearer", "candler"}, {"gaunt", "wheelbearer"},
            {"gaunt", "mourner", "penitent", "novice"}, {"gaunt", "mourner", "penitent", "pallbearer", "delver"}, {"gaunt", "mourner", "candler", "pallbearer", "scrivener"},
            {"gaunt", "penitent", "delver", "chorister", "thurifer"}, {"gaunt", "chorister", "choirmaster"}, {"gaunt", "mourner", "the_heap"},
            {"stookling", "hurdle_ram", "gleaner", "pressman", "rookwife", "rook", "tatterjack"}, {"stookling", "old_harrow"}, {"salt_saint", "cockler", "grey_angler", "netmender"}, {"salt_saint", "wrackman"}, {"oarsman", "buoyman", "creelman", "netmender", "cockler"},
            {"shallow_twin", "wrackman", "buoyman", "salt_saint"}, {"harbourmaster", "cockler"}, {"creelman", "wrackman", "cockler"}, {"gleaner", "toper", "stookling", "tatterjack"}, {"toper", "pressman", "gleaner"}, {"the_reeve", "stookling"},
            {"mother_rook", "rook"}, {"mother_rook", "nest_root"}, {"windfall", "stookling", "tatterjack"}, {"windfall", "drover", "weathercock"}, {"stookling", "drover", "strawbeast", "weathercock", "gaunt"},
            {"cockler", "creelman", "netmender", "grey_angler", "shallow_twin", "strandling"},
            {"boxhound", "trellis_crawler", "pitcher_monk", "skepbearer", "shriekroot", "graftling"}, {"mother_vetch", "heartroot", "shriekroot"}]
TELEGRAPH_MAX_S, TELEGRAPH_AUDIBLE_S = 0.6, 0.06
# The notes a tuned sound must ring (Hz), each within 15 cents.
NOTES = {"step/cup_1": [146.83], "step/cup_2": [440.0], "step/two_tables": [146.83], "the_reeve/collection": [277.18], "ui/trade_done": [587.33, 880.0],
         "bowl/full": [293.66, 587.33], "bowl/feast": [146.83, 293.66], "ui/skill_learned": [587.33, 880.0],
         "hero/level_up": [293.66, 587.33], "hero/revive": [293.66], "world/player_joined": [440.0],
         "world/player_left": [293.66], "world/drop_relic": [587.33, 880.0, 293.66], "world/drop_rare": [587.33, 880.0],
         "hero/heal": [587.33], "hero/boost": [293.66, 440.0], "hero/cool": [1174.66], "ui/learn": [587.33, 880.0],
         "world/waypoint": [293.66, 587.33, 880.0], "world/travel": [293.66],
         "world/tide_warn": [293.66, 587.33], "tidewife/call": [293.66],
         "event/begin": [293.66, 440.0], "event/done": [293.66, 587.33, 880.0], "event/dry_answer_3": [146.83], "event/dry_feast": [146.83, 220.0, 293.66],
         "mother_vetch/hum": [293.66],
         "scrivener/letter_1": [293.66],
         "scrivener/letter_2": [329.63],
         "scrivener/letter_3": [349.23],
         "scrivener/letter_4": [392.0],
         "scrivener/letter_5": [440.0],
         "scrivener/letter_6": [466.16],
         "scrivener/letter_7": [523.25],
         "scrivener/letter_8": [587.33],
         "chorister/note_1_loop": [293.66], "chorister/note_2_loop": [349.23], "chorister/note_3_loop": [440.0],
         "choirmaster/fermata": [146.83, 293.66, 349.23, 440.0], "choirmaster/downbeat": [146.83],
         "step/shrine_1": [293.66], "step/shrine_2": [349.23], "step/shrine_3": [440.0],
         "step/trestle_1": [293.66], "step/trestle_2": [440.0], "step/trestle_3": [293.66, 440.0, 587.33],
         "the_reeve/reckoning": [277.18], "step/post_in": [293.66], "step/bread": [440.0, 587.33],
         "house/foghorn": [146.83], "step/ebb_way": [293.66, 440.0], "step/drowned_table": [146.83], "step/three_tables": [293.66],
         "step/cow_home": [587.33, 880.0], "step/someone_home": [293.66, 440.0, 587.33],
         "ui/step_done": [293.66, 440.0, 587.33], "ui/side_done": [440.0, 587.33]}
# Seconds that something else in the game counts with.
EXACT_S = {"chorister/note_1_loop": 3.0, "chorister/note_2_loop": 3.0, "chorister/note_3_loop": 3.0, "thurifer/swing_loop": 1.7, "choirmaster/fermata": 2.0, "novice/alarm": 1.4,
           "the_reeve/count": 3.0}


SQUEAKS = {"thing/wheel_loop"}  # separate squeaks with silence between: the level at the seam says nothing


def cents(x, hz):
    """How far the strongest partial within a semitone of hz is from it, and its level against the strongest of all."""
    y = x[:int(3 * SR)] * np.hanning(min(len(x), 3 * SR))
    s, f = np.abs(np.fft.rfft(y, 2 ** 20)), np.fft.rfftfreq(2 ** 20, 1 / SR)
    m = (f > hz * 2 ** (-.7 / 12)) & (f < hz * 2 ** (.7 / 12))
    k = int(np.where(m, s, 0).argmax())
    return 1200 * np.log2(f[k] / hz), dsp.db(s[k] / s.max())


def seam(x, start, window):
    """At the loop point: the step between two samples against the usual ones, and the level change (dB) over `window` s."""
    m = x if x.ndim == 1 else x.mean(1)
    i = int(round(start * SR))
    step = abs(m[-1] - m[i]) / (np.percentile(np.abs(np.diff(m)), 99.9) + 1e-9)
    n = int(window * SR)
    r = lambda v: dsp.db(np.sqrt((v ** 2).mean()))  # noqa: E731
    if window > 1 and i >= n:  # music: the end has to be as loud as what led to the loop point the first time
        return step, r(m[i - n:i]) - r(m[-n:])
    return step, r(m[i:i + n]) - r(m[-n:])


def bands(x):
    """Energy share in thirds of an octave, 100 Hz to 12 kHz: the colour of a sound."""
    s, f = np.abs(np.fft.rfft(x, 2 ** 16)) ** 2, np.fft.rfftfreq(2 ** 16, 1 / SR)
    e = 100 * 2 ** (np.arange(22) / 3)
    b = np.array([s[(f >= a) & (f < c)].sum() for a, c in zip(e, e[1:])])
    return b / b.sum()


def main():
    man = json.load(open(os.path.join(AUDIO, "manifest.json")))
    bad, rows, listed, tele, total = [], [], set(), {}, 0
    for name, s in man["sounds"].items():
        cat, music = s["category"], name.startswith("music/")
        for i, res in enumerate(s["files"]):
            path = os.path.join(ROOT, "godot", res.removeprefix("res://"))
            listed.add(path)
            if not os.path.exists(path):
                bad.append(f"{name}: no file {res}")
                continue
            total += os.path.getsize(path)
            x = dsp.decode(path, 2 if music or s["loop"] and (cat == "world" or name == "house/gate_loop") else 1)  # those are stereo
            no = lambda why: bad.append(f"{os.path.basename(path)} ({name}): {why}")  # noqa: E731
            d, pk = len(x) / SR, dsp.true_peak(x)
            if abs(d - s["seconds"][i]) > 0.0005:
                no(f"{d:.4f} s, manifest says {s['seconds'][i]}")
            if name in EXACT_S and abs(d - EXACT_S[name]) > (0.001 if s["loop"] else 0.006):
                no(f"{d:.4f} s, has to be {EXACT_S[name]}")
            if pk > -0.3:
                no(f"true peak {pk:.1f} dB")
            if s["loop"] or music:
                loud, goal, tol = dsp.integrated(x), MUSIC if music else BED, 1.5
            else:
                loud, (goal, tol) = dsp.loudest(x), LOUD.get(name, LOUD[cat])
            if not goal - tol <= loud <= goal + 1:
                no(f"loudness {loud:.1f}, wanted {goal}")
            e, n = dsp.envelope(x)
            on = np.nonzero(e > e.max() * 10 ** (-40 / 20))[0]
            head, tail = on[0] * n / SR, (len(e) - 1 - on[-1]) * n / SR
            extra = ""
            if s["loop"]:
                step, change = seam(x, s["loop_start_s"], 3 if music else 0.1)  # a drum may well fall on the bar line
                extra = f"seam step {step:.2f} change {change:+.1f} dB"
                if step > 1.5 or abs(change) > (3 if music else 5) and name not in EXACT_S and name not in SQUEAKS:
                    no(extra)
                if abs(s["loop_end_s"] - d) > 0.0005 or not 0 <= s["loop_start_s"] < d - 1:
                    no("loop points")
            else:
                if head > 0.03:
                    no(f"starts {head:.3f} s late")
                if not music and d > LONGEST[cat]:
                    no(f"{d:.2f} s long")
            if name.endswith(("/telegraph", "/windup")):
                w = np.nonzero(e > e.max() * 10 ** (-15 / 20))[0][0] * n / SR
                extra = f"within 15 dB of its peak after {w:.3f} s"
                tele.setdefault(name, []).append(bands(x))
                if d > TELEGRAPH_MAX_S or w > TELEGRAPH_AUDIBLE_S:
                    no(f"telegraph {d:.2f} s, {extra}")
            for hz in NOTES.get(name, []):
                c, lev = cents(x, hz)
                extra += f" {hz:.0f} Hz {c:+.0f} cents {lev:.0f} dB"
                if abs(c) > 15 or lev < -30:
                    no(f"{hz} Hz: {c:+.0f} cents at {lev:.0f} dB")
            rows.append(f"{os.path.relpath(path, AUDIO):40}{d:7.2f} s  {loud:6.1f} LUFS  {pk:5.1f} dBTP  head {head:.3f}"
                        f"  tail {tail:.2f}  centroid {dsp.centroid(x):5.0f} Hz  {extra}")
    names = sorted(tele)
    for i, a in enumerate(names):
        for b in names[i + 1:]:
            if not any({a.split("/")[0], b.split("/")[0]} <= t for t in TOGETHER):
                continue
            far = min(1 - np.minimum(p, q).sum() for p in tele[a] for q in tele[b])
            rows.append(f"telegraphs {a} / {b}: {far:.0%} of the energy lies in other bands")
            if far < 0.35:
                bad.append(f"telegraphs {a} and {b} sound alike: only {far:.0%} different")
    for d, _, fs in os.walk(AUDIO):
        bad += [f"{f}: not in the manifest" for f in fs if f.endswith(".ogg") and os.path.join(d, f) not in listed]
    if total > MAX_TOTAL_MB * 1e6:
        bad.append(f"{total / 1e6:.1f} MB in all")
    if "--table" in sys.argv:
        print("\n".join(rows))
    print(f"{len(listed)} files, {len(man['sounds'])} sounds, {total / 1e6:.1f} MB, {len(bad)} outliers")
    print("\n".join("  " + b for b in bad))
    sys.exit(bool(bad))


if __name__ == "__main__":
    main()
