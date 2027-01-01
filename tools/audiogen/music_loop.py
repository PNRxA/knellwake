"""Music: key, tempo, and a loop point that lands on a bar and on like-sounding material.

build_track() bakes the loop: the last CROSSFADE seconds of the file fade from the end of the loop
into the music just before loop_start_s, so that jumping there continues it without a step.
"""
import os
import numpy as np
from scipy import signal
import dsp
from dsp import SR

HOP, CROSSFADE = 441, 0.6  # features every 10 ms
NOTES = "C C# D Eb E F F# G Ab A Bb B".split()
_MAJ = np.array([6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88])
_MIN = np.array([6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17])


def features(m):
    f, _, s = signal.stft(m, SR, nperseg=4096, noverlap=4096 - HOP, boundary=None)
    s = np.abs(s)
    chroma = np.zeros((12, s.shape[1]))
    for k in np.nonzero((f > 65) & (f < 2000))[0]:
        chroma[int(round(12 * np.log2(f[k] / 261.63))) % 12] += s[k] ** 2
    edges = 60 * 2 ** np.arange(0, 8.1, 0.5)
    b = np.log(np.array([(s[(f >= a) & (f < c)] ** 2).sum(0) for a, c in zip(edges, edges[1:])]) + 1e-6)
    onset = np.maximum(np.diff(b, axis=1, prepend=b[:, :1]), 0).sum(0)
    return chroma, b, onset - signal.savgol_filter(onset, 101, 1)


def key(chroma):
    """Best key by Krumhansl's profiles, how much better D minor does or how much worse, share of energy in D minor's notes."""
    c = chroma / (chroma.sum(0) + 1e-9)
    c = c.mean(1)
    fit = {(n, q): np.corrcoef(np.roll(p, i), c)[0, 1] for i, n in enumerate(NOTES) for q, p in (("major", _MAJ), ("minor", _MIN))}
    best = max(fit, key=fit.get)
    return " ".join(best), round(float(fit[("D", "minor")] - fit[best]), 3), round(float(c[[2, 4, 5, 7, 9, 10, 0]].sum()), 3)


def tuning(m):
    """Cents the music as a whole is off A = 440, from its strongest peaks."""
    n = 2 ** 17
    w, a = np.hanning(n), []
    for i in range(0, len(m) - n, n):
        s = np.abs(np.fft.rfft(m[i:i + n] * w))
        f = np.fft.rfftfreq(n, 1 / SR)
        p = signal.find_peaks(s, height=s.max() * .05)[0]
        p = p[(f[p] > 150) & (f[p] < 2000)]
        a += [(np.exp(2j * np.pi * (12 * np.log2(f[k] / 440))) * s[k]) for k in p]
    return round(float(np.angle(sum(a)) / 2 / np.pi * 100), 1)


def tempo(onset, near):
    """BPM within 5 % of the one asked for whose beat best repeats over many beats, and how clearly it does (0..1)."""
    x = onset - onset.mean()
    ac = signal.correlate(x, x, "full", "fft")[len(x) - 1:]
    ac /= ac[0]
    # Coarse, then fine: many beats away only the exact tempo still lines up.
    best, span = near, 0.05
    for beats in (range(1, 9), range(4, 33), range(16, 65)):
        c = np.linspace(best * (1 - span), best * (1 + span), 401)
        score = [np.mean([np.interp(6000 / b * k, np.arange(len(ac)), ac) for k in beats if 6000 / b * k < len(ac) * .8]) for b in c]
        best, span = c[int(np.argmax(score))], span / 6
    return float(best), float(max(score))


def first_beat(onset, bpm):
    """Seconds (to about 20 ms) from the start of the take to its first beat."""
    beat, best = 6000 / bpm, (-1, 0)
    for p in range(int(beat)):
        i = np.round(np.arange(p, len(onset) - 1, beat)).astype(int)
        best = max(best, (onset[i].sum(), p))
    return best[1] / 100 + 2048 / SR


def find_loop(m, bpm=None, meter=4, least=0.55):
    """(start, end) in seconds, a whole number of bars apart (any distance if bpm is None), where 3 s on both sides sound most alike."""
    chroma, bands, onset = features(m)
    c = chroma / (np.linalg.norm(chroma, axis=0) + 1e-9)
    b = (bands - bands.mean(1, keepdims=True)) / (bands.std() + 1e-9)
    o = onset / (onset.std() + 1e-9)
    bar, w, n = 6000 * meter / bpm if bpm else 10, 300, c.shape[1]
    level = np.array([bands[:, i:i + 100].mean() for i in range(n)])
    power = np.concatenate([[0], np.cumsum(m ** 2)])
    db3 = lambda i: 10 * np.log10((power[min(len(m), (i + w) * HOP)] - power[i * HOP]) / w + 1e-9)  # noqa: E731 - 3 s from i
    top = []
    for s in range(w + 20, int(n * .35), 5):
        for bars in range(int((n * least) / bar), int((n - w - s) / bar) + 1):
            e = int(round(s + bars * bar))
            if e + w >= n - 150:
                continue
            i, j = slice(s - w, s + w, 5), slice(e - w, e + w, 5)
            score = (c[:, i] * c[:, j]).sum(0).mean() - 0.35 * np.abs(b[:, i] - b[:, j]).mean() - 0.05 * abs(level[s] - level[e]) + 0.05 * (bpm is not None and bars % 4 == 0)
            score -= 0.1 * max(0, abs(db3(s) - db3(e - w)) - 2.5)  # a jump in loudness is heard first of all
            score -= 0.1 * max(0, abs(db3(s - w) - db3(e - w)) - 2.0)  # and a hole where the end fades into a quieter bar
            top.append((score, s, e))
    top.sort(reverse=True)
    best = None
    for score, s, e in top[:60]:  # the attacks have to meet as well
        i = o[s - w:s + w]
        for d in range(-6, 7):
            r = np.corrcoef(i, o[e + d - w:e + d + w])[0, 1]
            if best is None or score + .5 * r > best[0]:
                best = (score + .5 * r, s, e + d, score, r)
    _, s, e, like, attacks = best
    # 10 ms steps are too coarse for attacks: line up the waveforms' envelopes to the sample.
    s, e, k = s * HOP, e * HOP, int(1.5 * SR)
    a = np.abs(signal.hilbert(m[s - k:s + k]))
    r = np.abs(signal.hilbert(m[e - k - 600:e + k + 600]))
    e += int(signal.correlate(r - r.mean(), a - a.mean(), "valid", "fft").argmax()) - 600
    return s / SR, e / SR, float(like), float(attacks)


def analyse(path, bpm=None):
    x = dsp.decode(path, 2)
    chroma, _, onset = features(x.mean(1))
    out = {"key": key(chroma), "tuning_cents": tuning(x.mean(1))}
    if bpm:
        out["bpm"], out["pulse"] = tempo(onset, bpm)
        out["beat"] = first_beat(onset, out["bpm"])
    return x, out


def under_water(x, surf, bpm):
    """The same battle from below: dull, wide, and swelling like surf once in two bars."""
    rng = np.random.default_rng(3)
    t = np.arange(int(2.4 * SR)) / SR
    room = rng.standard_normal((len(t), 2)) * np.exp(-t / 0.55)[:, None]
    room = dsp.lowpass(room / np.sqrt((room ** 2).sum(0)), 2500)
    dull = dsp.lowpass(x, 1800)
    wet = np.stack([signal.fftconvolve(dull[:, c], room[:, c])[:len(x)] for c in (0, 1)], 1)
    swell = 0.5 - 0.5 * np.cos(2 * np.pi * np.arange(len(x)) / SR / (480 / bpm))
    y = 0.62 * dull + 0.22 * x + 0.5 * wet
    y *= (0.82 + 0.3 * swell)[:, None]
    s = np.resize(surf, len(x)) * swell ** 2
    s *= 0.16 * np.sqrt((y ** 2).mean()) / np.sqrt((s ** 2).mean()) * 2
    return y + s[:, None]


def early(first, beat):
    """The beat after it, if the first is on the start of the file: a change that aims at it needs a little room before it."""
    return first if first >= 0.05 else round(first + beat, 2)


def build_track(name, spec, raw, out, target):
    x, a = analyse(os.path.join(raw, f"{name}.{spec.get('pick', 1)}.mp3"), spec.get("bpm"))
    if spec.get("low_shelf_db"):  # a drone that small speakers cannot play would eat the loudness
        x = dsp.low_shelf(x, 160, spec["low_shelf_db"])
    more = {"key": spec.get("key", a["key"][0])}
    if spec.get("loop"):
        steady = a["pulse"] > 0.1  # a tune in free time has no bars to go by
        if "loop_with" in spec:  # both must loop at the same place: search in the sum of the two
            y = dsp.decode(os.path.join(raw, spec["loop_with"] + ".1.mp3"), 2)
            n = min(len(x), len(y))
            x, y = x[:n], y[:n]
            s, e, like, attacks = find_loop((x + y).mean(1), spec["bpm"], spec.get("meter", 4))
            e = s + round((e - s) * spec["bpm"] / 240) * 240 / spec["bpm"]
        elif "grid_s" in spec:  # something else keeps time with it: the loop is exactly so many times that long
            g = spec["grid_s"]
            s, e, like, attacks = find_loop(x.mean(1), 60, g)
            e = s + round((e - s) / g) * g
        else:
            s, e, like, attacks = find_loop(x.mean(1), a["bpm"] if steady else None, spec.get("meter", 4), spec.get("min_loop", 0.55))
        if spec.get("under_water"):
            x = under_water(x, dsp.highpass(dsp.decode(os.path.join(raw, "world/tide_loop.1.mp3")), 200), spec["bpm"])
        lead = 0 if "loop_with" in spec or "grid_s" in spec else max(0, int(np.nonzero(np.abs(x).max(1) > 0.001)[0][0]) - 44)
        i, j, k = int(s * SR), int(e * SR), int(CROSSFADE * SR)
        t = np.linspace(0, np.pi / 2, k)[:, None]
        y = x[lead:j].copy()
        # Aligned material is alike but not the same: fades that add up to more than 1 keep its level.
        y[-k:] = y[-k:] * np.cos(t) + x[i - k:i] * np.sin(t)
        if steady:
            more |= {"first_beat_s": early(round((a["beat"] - lead / SR) % (60 / a["bpm"]), 2), 60 / a["bpm"]), "bpm": round(a["bpm"], 2), "loop_bars": round((j - i) / SR * a["bpm"] / 60 / spec.get("meter", 4), 2), "meter": spec.get("meter", 4)}
        if "grid_s" in spec:
            more |= {"count_first_s": spec["count_first_s"], "count_every_s": spec["grid_s"]}
        more |= {"loop_start_s": round((i - lead) / SR, 5), "loop_end_s": round(len(y) / SR, 5)}
        body = y[i - lead:]
        gain = target - dsp.integrated(body)
        print(f"  likeness {like:.2f}, attacks {attacks:.2f}, pulse {a['pulse']:.2f}, tuning {a['tuning_cents']} cents")
    else:
        y = dsp.fades(dsp.trim(x, -40, -55), 0.002, 0.15)
        gain = target - dsp.integrated(y)
    y = y * 10 ** (gain / 20)
    if dsp.true_peak(y) > -1.5:
        y = dsp.limit(y, -1.5)
    dsp.encode(y, out, spec.get("quality", 6))
    return {"seconds": round(len(y) / SR, 4), **more}
