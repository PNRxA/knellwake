#!/usr/bin/env python3
"""Raw takes -> the files the game ships, and godot/assets/audio/manifest.json.

  build.py                 everything
  build.py bowl ui/move    names with these prefixes

RECIPES is the record of which take became which file and what was done to it. What one-shots go
through: high-pass, trim, optional edits, loudness match (loudest 400 ms) with a limiter, 5 ms or longer
fades, mono Ogg Vorbis. Beds and music are stereo, matched by integrated loudness, and their loop
is baked into the file: play from 0 to the end, then go on from loop_start_s.
"""
import glob, json, os, sys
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
TARGET = {"hero": -20, "bowl": -17, "bowl/splash": -21, "break": -19, "skill": -20, "gaunt": -20, "mourner": -20, "penitent": -20, "wheelbearer": -17,
          "world": -22, "ui": -26, "relic": -22, "nest_root": -19,
          "hurdle_ram": -20, "gleaner": -20, "pressman": -20, "rookwife": -20, "tatterjack": -20, "old_harrow": -17,
          "stookling": -23, "salt_saint": -20, "oarsman": -20, "buoyman": -20, "wrackman": -20, "harbourmaster": -18, "eel_father": -17, "windfall": -21, "toper": -20, "the_reeve": -18, "mother_rook": -17, "drover": -20, "strawbeast": -19, "weathercock": -20, "novice": -21, "people": -22, "dog": -22, "penny": -22, "house": -22, "step": -19, "thing": -19, "the_heap": -18, "choirmaster": -18,
          "delver": -20, "scrivener": -20, "thurifer": -20, "chorister": -20,
          "rook": -23, "cockler": -23, "graftling": -22, "tidewife": -17, "mother_vetch": -17, "event": -17, "elite": -19,
          "boxhound": -20, "trellis_crawler": -20, "pitcher_monk": -20, "skepbearer": -20, "shriekroot": -20, "root": -20, "heartroot": -20,
          "voice_a": -20, "voice_b": -20,
          "pallbearer": -20, "candler": -20, "creelman": -20, "netmender": -20, "grey_angler": -20, "shallow_twin": -20, "strandling": -20,  # many at once
          "bed": -26, "music": -18}
D3, D4, D5, A5, D6, A6 = 146.83, 293.66, 587.33, 880.0, 1174.66, 1760.0
D7 = 2349.32
WHISTLE = ((2, 2371.0), (5, 2381.5), (4, 2513.2))  # takes and the note they begin on
FOG = (4, 204.1, 146.83)  # its second partial, brought down to D3: the horn itself is D2


used = []  # what the recipe at work has read, for the manifest


def raw(name, take, channels=1):
    used.append(name)
    return dsp.decode(os.path.join(RAW, f"{name}.{take}.mp3"), channels)


def take(name, n, hp=60, lp=None, head=-34, tail=-46, max_s=None, level=0.0, fade=0.03):
    """One take, cleaned. `level` 0..1 evens out a swell, so that a quiet beginning is heard."""
    x = dsp.highpass(raw(name, n), hp)
    if lp:
        x = dsp.lowpass(x, lp)
    x = dsp.trim(x, head, tail)
    if level:
        w = int(0.06 * SR)
        e = dsp.smooth(x ** 2, w) + 1e-9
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


# A big wooden bowl struck with a spoon: the note that is heard in each take. A second one, 2.6 times as high, is taken out of it
# (it is what would make it ring), and it is choked as wood is.
KNOCK = {1: 505.0, 2: 448.0, 3: 463.0, 4: 467.0, 5: 469.0, 6: 453.0}
# A wet thumb on the rim of a wooden bowl: takes, the note, and from where to where it is steady.
RIM = {1: (152.0, 0.6, 3.9), 4: (301.0, 1.0, 3.95), 5: (471.0, 0.9, 3.8)}


def knock(n, hz, ring=0.1):
    from scipy import signal
    x = tuned("bowl/src_knock", n, KNOCK[n], hz)
    for f in (hz * 2.35, hz * 2.58, hz * 2.66):
        if f < 18000:
            x = signal.lfilter(*signal.iirnotch(f, 6, SR), x)
    return norm(cut(damp(x, ring), min(0.45, len(x) / SR), 0.1))


def steady(x, f, hz):
    """The held note near `f` brought to `hz` for as long as it lasts: a thumb speeds up and slows down."""
    from scipy import signal
    from scipy.ndimage import uniform_filter1d
    band = signal.sosfiltfilt(signal.butter(2, (f * 0.9, f * 1.1), "bandpass", fs=SR, output="sos"), x)
    now = np.gradient(np.unwrap(np.angle(signal.hilbert(band, 2 ** 18)[:len(x)]))) * SR / 2 / np.pi
    w = int(0.25 * SR)
    now = np.clip(uniform_filter1d(now, w, mode="nearest"), f * 0.94, f * 1.06)
    now = np.median(now) * (now / np.median(now)) ** 0.7  # (A little of it stays, or no thumb is heard.)
    at = np.cumsum(now / hz)  # where each sample is to be heard
    return np.interp(np.arange(at[0], at[-1]), at, x)


def rim(hz, seconds, rise=0.3, fall=0.5):
    """One held note of the rim. It swells and is let go: never a blow that dies away."""
    n = 1 if hz < 200 else 4 if hz < 400 else 5
    f, a, b = RIM[n]
    x = dsp.highpass(raw("bowl/src_rim", n), 90)[int(a * SR):int(b * SR)]
    x = steady(x, f, hz)
    w = int(0.08 * SR)
    x = x / (dsp.smooth(x ** 2, w) + 1e-4)
    while len(x) < seconds * SR:  # the thumb goes round once more: joined where the two waves fit best
        k = int(0.15 * SR)
        s = max(range(0, int(0.3 * SR), 3), key=lambda s: float(x[-k:] @ x[s:s + k]))
        t = np.linspace(0, 1, k)
        x = np.concatenate([x[:-k], x[-k:] * (1 - t) + x[s:s + k] * t, x[s + k:]])
    return norm(dsp.fades(x[:int(seconds * SR)], rise, fall))


def hum(hz, seconds, rise=0.3, fall=0.5, bright=-9):
    """The rim as one hears it from near: with its octave, and a little of the fifth above that."""
    return norm(mix((0, 0, rim(hz, seconds, rise, fall)), (0, bright, rim(hz * 2, seconds, rise * 1.2, fall)), (0, bright - 7, rim(hz * 3, seconds, rise * 1.4, fall))))


def choir(n):
    return tuned("people/src_choir", n, 293.9, D4)


def slow(name, n, ratio, lp=3000, **kw):
    """Something small made big."""
    return norm(dsp.lowpass(dsp.speed(take(name, n, **kw), ratio), lp))


def cups(*ns, apart=0.09):
    """Thick clay cups, set down one after the other."""
    return mix(*((apart * i * (1 + 0.15 * (i % 2)), -1.5 * (i % 3), damp(layer("bowl/src_cups" if n > 0 else "bowl/src_cup", abs(n), hp=120, lp=7000, head=-20), 0.09)) for i, n in enumerate(ns)))


def table(n, ratio=1.0):
    return slow("bowl/src_table", n, ratio, hp=45, head=-16)


def pour(n, k, w, weight):
    """A full bowl thrown out: its weight, the wet slap, the low wave that runs off, and the last drops out of it."""
    return cut(mix((0, 0, table(weight, 0.75)), (0, 0, slow("bowl/src_pour", n, 0.62, 5000, hp=70, head=-14)), (0, -5, layer("bowl/src_pour", k, hp=150, lp=8000, head=-14)),
                   (0.02, -3, slow("world/src_gulp", 1 + n % 5, 0.9, 1600, hp=60, head=-12, max_s=0.7)), (0.06, -3, layer("bowl/src_wave", w, hp=45, lp=3000, head=-18)),
                   (0.74, -11, layer("bowl/src_drops", 1 + k % 2 * 3, hp=150, max_s=0.3))), 1.15, 0.4)


def feast(a, b, w):
    """Two bowls at once; then a cloth is shaken out over a long table, cups are set down, and many breathe out."""
    x = mix((0, 0, pour(a, b, w, 3)), (0.14, -1, pour(b, a, 1 + w % 4, 5)), (0, -2, table(1, 0.5)),
            (0.35, -3, hum(D3, 3.6, 0.9, 1.4)), (0.55, -7, rim(A5 / 4, 3.3, 0.9, 1.4)), (0.75, -6, rim(D4, 3.0, 0.9, 1.3)),
            (0.62, -2, slow("bowl/src_cloth", 1 + a % 5, 0.8, 6000, hp=70, head=-20)), (1.12, -2, table(2, 0.85)),
            (1.18, -3, cups(1, 3, -2, 5, 6, -3, 4, apart=0.1)), (1.0, -6, norm(dsp.speed(choir(1 + a % 2), 1))), (1.5, -5, layer("bowl/src_breath", 1 + a % 4, hp=80, lp=5000, head=-26)),
            (3.35, -7, cups(-4)))
    return cut(x, 4.5, 1.1)


def full(n, d):
    """The bowl is full: a drop that does not go in any more, a spoon on the rim, and the rim itself begins to hum."""
    return cut(mix((0, 0, layer("bowl/src_spoon", n, hp=200)), (0, -2, knock(n, D5, 0.06)), (0.03, -4, layer("bowl/src_drops", d, hp=200, max_s=0.25)),
                   (0.04, 0, hum(D4, 0.95, 0.12, 0.3, -2))), 1.0, 0.2)


def note(hz):
    x = tuned("ui/src_wood", 4, 263.4, hz)
    from scipy import signal
    b, a = signal.iirnotch(hz * 331.5 / 263.4, 8, SR)  # its own major third would fight a minor tune
    x = damp(norm(signal.lfilter(b, a, x)), 0.16)  # dry, as wood is: nothing of it rings on
    return norm(mix((0, 0, x), (0, -13, layer("bowl/src_spoon", 6, hp=250, lp=5000, max_s=0.1))))


def two_notes(first, second):
    return cut(mix((0, 0, note(first)), (0.24, 0, note(second))), 1.2, 0.5)


def far_tables(*laid):
    """Tables that lay themselves, each at its own distance: the farther, the duller. 13 s."""
    one = lambda k, hz: mix((0, -3, layer("bowl/src_cloth", 1 + k, hp=90, head=-20)), (0.45, 0, table(1 + k, 0.7)), (0.5, -3, cups(1 + k, 5, -3)), (0.3, 0, hum(hz, 3.4, 0.9, 1.6)))  # noqa: E731
    x = mix(*((t, 0, norm(dsp.lowpass(one(k, hz), lp))) for k, (t, hz, lp) in enumerate(laid)))
    return cut(dsp.hall(cut(x, 12.0, 3.0), 2.4, 0.5, 1800), 13.0, 3.5)


def stone(n, ratio=0.45, lp=2000, **kw):
    """The Dry Cup itself: higher than a man."""
    return slow("event/src_stone", n, ratio, lp, hp=90, **kw)


def fill(n, seconds, up=1.0):
    """Something deep fills up. `up` above 1: it rises as it gets full."""
    x = slow("event/src_fill", n, 1.5, 2500, hp=45, head=-26, level=0.4)
    r = np.linspace(1, up, len(x) * 2)
    pos = np.cumsum(r)
    x = np.interp(pos[pos < len(x) - 1], np.arange(len(x)), x)
    return norm(dsp.fades(x[:int(seconds * SR)], 0.1, 0.4))


def hits(name, n, at, seconds=0.15):
    """Single blows out of a take that holds a row of them."""
    x = dsp.highpass(raw(name, n), 250)
    return [norm(damp(dsp.fades(x[int((t - 0.006) * SR):int((t + seconds) * SR)], 0.002, 0.03), 0.07)) for t in at]


def alarm():
    """A spoon beaten on a pan in fear, 1.4 s to the millisecond, faster and louder. Each blow is choked: a pan, held tight."""
    blows = hits("novice/src_pan", 3, (0.24, 0.57, 0.88)) + hits("novice/src_pan", 2, (0.24, 0.64, 1.13))
    y, t, i = np.zeros(int(1.4 * SR)), 0.0, 0
    while t < 1.36:
        x = blows[i % len(blows)][:len(y) - int(t * SR)]
        y[int(t * SR):int(t * SR) + len(x)] += x * (0.5 + 0.5 * t / 1.4) * (1 if i % 2 else 0.8)
        t += 0.15 - 0.055 * t / 1.4
        i += 1
    return dsp.fades(y, 0, 0.01)


def unring(x, tau=0.15, low=1000):
    """A rattle of iron without the tones in it that would make it jingle."""
    from scipy import signal
    for f in [f for f, _ in dsp.partials(x, 8, low=low, start=0.0, seconds=0.5)][:5]:
        x = signal.lfilter(*signal.iirnotch(f, 6, SR), x)
    return norm(damp(x, tau))


CS4 = D4 * 2 ** (-1 / 12)  # the Reeve's: a half-tone below everybody else


SUNG = {("d", 1): 293.6, ("d", 2): 294.2, ("d", 3): 294.4, ("f", 3): 347.6, ("a", 1): 440.8, ("a", 2): 437.4, ("a", 3): 437.7}


def giant(name, n, ratio, **kw):
    """A voice slowed to a body many times the size."""
    return norm(dsp.speed(take(name, n, hp=90, **kw), ratio))


def feathers(n):
    """Five blades, one after the other, none like the one before."""
    x = take("weathercock/attack", n, hp=900, head=-16, max_s=0.35)
    return mix(*((0.055 * i, -1.0 * abs(2 - i), norm(dsp.speed(x, r))) for i, r in enumerate((1.0, 1.19, 0.89, 1.33, 1.06))))


def slide(x, end):
    """Falls in pitch to `end` times as high by its end."""
    r = np.linspace(1, end, len(x))
    pos = np.cumsum(r)
    return np.interp(pos[pos < len(x) - 1], np.arange(len(x)), x)


def sung(c, n, hz, seconds=3.0, k=0.35):
    """One held note as a loop of exactly `seconds`. Its end is faded into what comes before its beginning,
    at the place where the two waves fit best."""
    x = dsp.speed(dsp.highpass(raw("chorister/src_" + c, n), 150), hz / SUNG[c, n])
    w = int(0.12 * SR)
    x = x / (dsp.smooth(x ** 2, w) + 1e-3)
    length, k = int(round(seconds * SR)), int(k * SR)
    if len(x) < length + k + 6000:
        sys.exit(f"chorister/src_{c}.{n} is too short")
    fit = lambda s: float(np.corrcoef(x[s - k:s], x[s + length - k:s + length])[0, 1])  # noqa: E731
    s = max(range(k + 200, len(x) - length - int(1.0 * SR), 7), key=fit, default=k + 200)
    t = np.linspace(0, 1, k)
    y = x[s:s + length].copy()
    y[-k:] = y[-k:] * (1 - t) + x[s - k:s] * t
    return y


def turn(seconds, *parts):
    """A loop of exactly `seconds`: whatever goes over its end comes in again at its beginning."""
    n = int(round(seconds * SR))
    y = np.zeros(n)
    for t, g, x in parts:
        i = (int(t * SR) + np.arange(len(x))) % n
        np.add.at(y, i, x * 10 ** (g / 20))
    return y


def letter(hz, k):
    x = mix((0, 0, note(hz)), (0, -6, layer("hero/spark", 1, hp=2500, max_s=0.12)), (0.01, -9, layer("scrivener/telegraph", 2 + k, hp=2500, lp=8000, max_s=0.15)))
    return cut(x, 0.4, 0.2)


def tap(n):
    return layer("choirmaster/src_tap", n, hp=300, head=-12, max_s=0.2)


def upbeat():
    """Three taps, a beat of 160 to the minute apart (0.375 s). THE beat is where the fourth would be: at 1.125 s."""
    return mix((0, -4, tap(2)), (0.375, -2, tap(4)), (0.75, 0, tap(2)))


def downbeat(n, k):
    return cut(mix((0, 0, layer("choirmaster/src_stomp", n, hp=55, head=-12, max_s=0.5)), (0, -1, table(k, 0.55)), (0, -1, knock(5, D3, 0.3)), (0, -4, tap(4))), 1.2, 0.6)


def fermata():
    """D minor over a low D, swelling for exactly two seconds, then nothing."""
    parts = [sung("d", 2, D4), sung("f", 3, 349.23), sung("a", 2, A5 / 2), sung("d", 1, D3)]
    y = sum(p[:2 * SR] / np.abs(p).max() for p in parts)
    return dsp.fades(y * np.linspace(0.25, 1, len(y)), 0.05, 0.012)


def shrine(n, hz):
    return cut(mix((0, -2, layer("step/shrine", n, hp=150, lp=6000, max_s=1.0)), (0, -4, layer("world/candle", 2, hp=150, lp=6000, max_s=0.4)), (0.15, 0, hum(hz, 2.0, 0.4, 1.0)), (0.25, -2, note(hz))), 2.2, 1.0)


def murmur(who, n, start, end, ratio=1.0):
    x = dsp.highpass(raw(f"people/src_{who}", n), 80)[int(max(0, start - 0.06) * SR):int((end + 0.15) * SR)]
    x = dsp.trim(x, -30, -40, 0.08)
    return dsp.speed(x, ratio) if ratio != 1 else x


def murmurs(who, *cuts):
    return [lambda c=c: murmur(who, *c) for c in cuts]


def layer(name, n, **kw):
    return norm(take(name, n, **kw))


def layer_slow(name, n, ratio):
    return cut(norm(dsp.lowpass(dsp.speed(take(name, n), ratio), 2800)), 0.8, 0.4)


def spoken(who, kind, n, start, end, ratio=1.0):
    """One utterance out of a take that holds several, `ratio` times as high (the takes differ a little)."""
    x = dsp.highpass(raw(f"voice_{who}/src_{kind}", n), 90)[int(max(0, start - 0.06) * SR):int((end + 0.12) * SR)]
    x = dsp.trim(x, -30, -40, 0.08)
    return dsp.speed(x, ratio) if ratio != 1 else x


def voice(who, kind, *cuts):
    return [lambda c=c: spoken(who, kind, *c) for c in cuts]


def gallop(a, b, c, drag):
    """Three groups of hoof beats over an iron harrow torn through the ground."""
    h = [layer("old_harrow/plough", n, hp=45, head=-20) for n in (a, b, c)]
    d = norm(dsp.lowpass(dsp.speed(take("gleaner/attack", drag, level=0.5), 0.45), 3500))
    return cut(mix((0, 0, h[0]), (0.40, -1, h[1]), (0.80, -3, h[2]), (0.05, -9, d), (0.55, -11, d)), 1.7, 0.5)


def clacks(a, b):
    """Two knocks, the second lower: nothing else in Rowanfall has this rhythm."""
    return cut(mix((0, 0, layer("gleaner/telegraph", a, max_s=0.25, lp=2500)),
                   (0.14, 0, norm(dsp.speed(take("gleaner/telegraph", b, max_s=0.3, lp=2500), 0.84)))), 0.45, 0.15)


def chains(horse, chain):
    return cut(mix((0, 0, layer("old_harrow/telegraph", horse, level=0.5, head=-18, hp=70)),
                   (0, -4, layer("old_harrow/telegraph", chain, level=0.5, head=-18, hp=200, lp=6000))), 0.58, 0.15)


def singles(name, takes, **kw):
    return [lambda n=n: take(name, n, **kw) for n in takes]


RECIPES = {
    "hero/step_wet_stone": singles("hero/step_wet_stone", (2, 3, 4, 7, 9, 10), max_s=0.3, hp=90),
    "hero/cloak": singles("hero/cloak", (1, 3, 4), hp=120),
    "hero/dodge": singles("hero/dodge", (1, 2, 4, 6), hp=90),
    "hero/blade_1": singles("hero/blade_1", (1, 3, 4, 6), hp=180),
    "hero/blade_2": singles("hero/blade_2", (1, 2, 6, 8), hp=140),
    "hero/blade_3": singles("hero/blade_3", (2, 3, 6), hp=100),
    "hero/swing_heavy": singles("hero/swing_heavy", (2, 3, 4), hp=70, head=-26),
    "hero/hit_flesh": singles("hero/hit_flesh", (2, 3, 6, 7, 9), max_s=0.28),
    "hero/hit_bone": singles("hero/hit_bone", (1, 2, 3, 8), head=-22, max_s=0.3, lp=9000),
    "hero/hit_iron": singles("hero/hit_iron", (1, 2, 4, 6, 8), max_s=0.5),
    "hero/crit": singles("hero/crit", (1, 3, 4)),
    "hero/proj_charge": singles("hero/proj_charge", (2,), hp=90),
    "hero/proj_shoot": singles("hero/proj_shoot", (1, 3, 6), hp=80, head=-24),
    "hero/proj_impact": singles("hero/proj_impact", (2, 4, 6), head=-20),
    "hero/area_cast": singles("hero/area_cast", (1,), head=-26),
    "hero/area_release": singles("hero/area_release", (2, 3), hp=40),
    # The body alone: the voice is voice_a or voice_b.
    "hero/hurt": [lambda n=n, k=k: mix((0, 0, layer("hero/src_fall", n, hp=60, lp=2500, max_s=0.3)), (0, -2, layer("hero/hit_flesh", k, lp=1200, max_s=0.25)))
                  for n, k in ((1, 2), (2, 3), (3, 6), (4, 7))],
    "hero/downed": [lambda n=n, k=k: mix((0, 0, layer("hero/src_fall", n, hp=50)), (0.34, -3, layer("bowl/src_roll", k, hp=120, lp=6000)))
                        for n, k in ((2, 1), (4, 4))],
    "hero/revive": [lambda: cut(mix((0, -4, choir(2)), (0, -5, hum(D4, 2.2, 0.5, 1.0)), (0.1, -9, note(D4)), (0.3, -9, note(D5))), 2.6, 1.0)],
    "hero/level_up": [lambda: cut(mix((0, 0, note(D4)), (0.11, 0, note(A5 / 2)), (0.22, 0, note(D5)), (0.22, -6, cups(3, -2)), (0.2, -3, hum(D4, 2.1, 0.35, 1.0, -4)), (0.2, -7, rim(A5 / 2, 2.0, 0.4, 1.0)), (0.1, -4, choir(1))), 2.5, 0.9)],
    "bowl/weak": [lambda n=n, k=k, d=d: cut(mix((0, 0, knock(n, hz, 0.05)), (0, -3, layer("bowl/src_spoon", k, hp=120)), (0.13, -7, layer("bowl/src_drops", d, hp=150, max_s=0.18))), 0.36, 0.12)
                       for n, k, d, hz in ((2, 2, 1, 233.0), (4, 4, 4, 220.0), (5, 6, 2, 247.0), (6, 3, 5, 226.0))],
    "bowl/pour": [lambda a=a: pour(*a) for a in ((1, 3, 2, 3), (2, 5, 4, 1), (3, 7, 2, 5), (5, 4, 4, 2), (7, 1, 2, 4))],
    "bowl/feast": [lambda a=a: feast(*a) for a in ((3, 2, 2), (5, 1, 4), (2, 7, 2), (7, 3, 4))],
    "bowl/full": [lambda: full(1, 1), lambda: full(5, 4)],
    "gaunt/idle": singles("gaunt/idle", (1, 2), hp=90, level=0.4),
    "gaunt/telegraph": singles("gaunt/telegraph", (2, 3, 4), head=-20, max_s=0.4, lp=4500),
    "gaunt/attack": singles("gaunt/attack", (1, 3, 4), head=-24),
    "gaunt/hurt": singles("gaunt/hurt", (1, 2, 4), head=-24),
    "gaunt/death": [lambda: mix((0, -4, norm(take("gaunt/src_breath", 1, hp=90, max_s=0.9))), (0.5, 0, norm(take("gaunt/death", 3)))),
                    lambda: mix((0, -4, norm(take("gaunt/src_breath", 2, hp=90, max_s=0.9))), (0.55, 0, norm(take("gaunt/death", 1))))],
    "mourner/idle": singles("mourner/idle", (1, 3), hp=120),
    "mourner/telegraph": singles("mourner/telegraph", (1, 2, 7), hp=700, head=-18, level=0.5, max_s=0.45),
    "mourner/attack": singles("mourner/attack", (1, 3, 4), hp=250, head=-18),
    "mourner/hurt": singles("mourner/hurt", (2, 3, 5), hp=150, head=-24),
    "mourner/death": singles("mourner/death", (2, 3), hp=120, head=-24),
    "penitent/idle": singles("penitent/idle", (1, 3), lp=6000),
    "penitent/telegraph": singles("penitent/telegraph", (1, 2, 7), lp=2500, head=-18, level=0.6, max_s=0.55),
    "penitent/attack": singles("penitent/attack", (1, 2, 5), head=-22),
    "penitent/hurt": singles("penitent/hurt", (1, 3, 6), head=-24),
    "penitent/death": singles("penitent/death", (1, 3), head=-22, lp=9000),
    "wheelbearer/intro": singles("wheelbearer/intro", (2,), hp=40, level=0.2),
    "wheelbearer/windup": singles("wheelbearer/windup", (1, 3), head=-20, level=0.4, lp=1500, max_s=0.55),
    "wheelbearer/slam": singles("wheelbearer/slam", (1, 3, 5), hp=35),
    "wheelbearer/sweep": singles("wheelbearer/sweep", (1, 3, 6), hp=45, head=-22),
    "wheelbearer/phase": singles("wheelbearer/phase", (1,), hp=45),
    "wheelbearer/stagger": singles("wheelbearer/stagger", (1,), hp=45, head=-24),
    "wheelbearer/death": singles("wheelbearer/death", (3,), hp=40, level=0.25, fade=0.4),
    "world/candle": singles("world/candle", (2, 3), hp=120, head=-24, max_s=0.5),
    "world/door": singles("world/door", (1,)),
    "world/gate": singles("world/gate", (2,), hp=50),
    "world/chest": singles("world/chest", (1,), head=-24),
    "world/gold": singles("world/gold", (1, 2, 4, 6), head=-22, lp=6500, max_s=0.4),
    "world/drop_common": singles("world/drop_common", (2, 3), hp=80, max_s=0.25),
    "world/drop_magic": [lambda n=n, k=k, c=c: cut(mix((0, 0, layer("world/drop_common", n, hp=80, max_s=0.25)), (0.05, -1, layer("bowl/src_cup", c, hp=250, max_s=0.2)), (0.05, -3, knock(k, A5, 0.07)), (0.12, -9, rim(A5, 0.5, 0.1, 0.3))), 0.7, 0.3) for n, k, c in ((2, 2, 2), (3, 4, 4))],
    "world/drop_rare": [lambda: cut(mix((0, 0, layer("bowl/src_cup", 2, hp=150)), (0, -3, note(D5)), (0.16, 0, layer("bowl/src_cup", 4, hp=150)), (0.16, -1, note(A5)), (0.18, -3, rim(D5, 1.1, 0.2, 0.5)), (0.24, -5, rim(A5, 1.05, 0.25, 0.5)), (0.3, -10, rim(D6, 0.9, 0.3, 0.5))), 1.4, 0.5)],
    "world/drop_relic": [lambda: cut(mix((0, 0, table(4, 0.7)), (0.02, -4, cups(1, 5)), (0.1, -2, hum(D3, 3.0, 0.6, 1.2)), (0.18, -2, rim(D4, 2.9, 0.5, 1.2)), (0.3, -4, rim(A5 / 2, 2.7, 0.5, 1.2)), (0.5, -5, rim(D5, 2.4, 0.5, 1.2)),
                                             (0.12, -2, choir(1)), (0.16, -2, note(D5)), (0.40, -2, note(A5)), (0.40, -7, layer("bowl/src_cup", 4, hp=150))), 3.4, 1.2)],
    "world/pickup": singles("world/pickup", (1, 2), hp=100, max_s=0.3),
    "world/player_joined": [lambda: two_notes(D4, A5 / 2)],
    "world/player_left": [lambda: two_notes(A5 / 2, D4)],
    "voice_a/hurt": voice("a", "hurt", (1, 0.07, 0.55), (2, 0.10, 0.79), (4, 0.05, 0.65), (4, 6.09, 6.51), (2, 6.16, 6.50)),
    "voice_a/effort": voice("a", "effort", (1, 0.11, 0.57), (1, 1.66, 2.03), (3, 3.06, 3.37), (4, 3.29, 3.69)),
    "voice_a/dodge": voice("a", "dodge", (2, 2.75, 3.10), (3, 2.82, 3.14), (1, 1.52, 1.73)),
    "voice_a/downed": voice("a", "downed", (2, 0.11, 1.13), (3, 0.15, 1.11)),
    "voice_a/revive": voice("a", "revive", (2, 0.11, 0.79), (3, 0.06, 0.64)),
    "voice_a/cheer": voice("a", "cheer", (2, 0.09, 0.88), (3, 0.05, 0.94), (5, 0.10, 0.97)),
    "voice_b/hurt": voice("b", "hurt", (4, 0.13, 0.73, 0.9), (4, 2.49, 2.94, 0.9), (1, 2.55, 3.23, 0.85), (3, 2.57, 3.06, 0.9), (4, 6.14, 6.62, 0.85)),
    "voice_b/effort": voice("b", "effort", (1, 0.06, 0.31, 0.92), (2, 4.16, 4.41, 0.92), (3, 2.15, 2.44, 0.9), (4, 5.38, 5.60, 0.9)),
    "voice_b/dodge": voice("b", "dodge", (3, 0.04, 0.45, 0.92), (3, 1.62, 2.05, 0.92), (1, 2.95, 3.40, 0.92)),
    "voice_b/downed": voice("b", "downed", (2, 0.10, 1.16, 0.9), (3, 0.11, 1.32, 0.9)),
    "voice_b/revive": voice("b", "revive", (1, 0.09, 1.06), (3, 0.08, 1.00)),
    "voice_b/cheer": voice("b", "cheer", (4, 0.05, 0.93, 0.9), (5, 0.13, 0.86), (2, 0.07, 0.95, 0.85)),
    "voice_a/cough": voice("a", "cough", (1, 2.02, 2.51), (2, 1.95, 2.37), (3, 0.08, 0.51)),
    "voice_b/cough": voice("b", "cough", (1, 1.90, 2.18, 0.92), (3, 1.81, 2.50, 0.92), (2, 0.12, 0.38, 0.9)),
    "boxhound/idle": singles("boxhound/idle", (1, 2), hp=250, lp=6000),
    "boxhound/telegraph": [lambda n=n, k=k: cut(mix((0, 0, norm(dsp.speed(take("old_harrow/idle", k, hp=70, lp=1400, head=-14, max_s=0.9), 1.6))),
                                                    (0, -5, layer("boxhound/telegraph", n, hp=1500, lp=6000, head=-14))), 0.5, 0.2) for n, k in ((1, 1), (3, 2), (5, 3))],
    "boxhound/attack": singles("boxhound/attack", (1, 2, 3), hp=200, lp=7000, head=-16, max_s=0.3),
    "boxhound/pounce": singles("boxhound/pounce", (1, 3), hp=70, lp=7000, head=-24),
    "boxhound/hurt": singles("boxhound/hurt", (1, 2, 3), hp=200, lp=6000, max_s=0.3),
    "boxhound/death": singles("boxhound/death", (2, 3), hp=120, lp=6500, max_s=0.7),
    "boxhound/grow": singles("boxhound/grow", (1, 2), hp=120, lp=7000, level=0.4),
    "boxhound/stump": singles("boxhound/stump", (1, 2), hp=80, max_s=0.5),
    "trellis_crawler/idle": singles("trellis_crawler/idle", (1, 2), hp=300, lp=6000),
    "trellis_crawler/telegraph": singles("trellis_crawler/telegraph", (1, 3, 5), hp=900, lp=6000, head=-16, level=0.4, max_s=0.5),
    "trellis_crawler/attack": [lambda n=n, k=k: mix((0, -4, layer("trellis_crawler/hurt", k, hp=400, lp=4000, max_s=0.35)), (0.09, 0, layer("trellis_crawler/attack", n, hp=120, head=-18, max_s=0.45))) for n, k in ((1, 1), (3, 2), (4, 4))],
    "trellis_crawler/hurt": singles("trellis_crawler/hurt", (1, 2, 4), hp=300, lp=6500, head=-20, max_s=0.25),
    "trellis_crawler/death": singles("trellis_crawler/death", (1, 3), hp=100, lp=7000, head=-24),
    "pitcher_monk/idle": singles("pitcher_monk/idle", (1, 2), hp=80),
    "pitcher_monk/telegraph": singles("pitcher_monk/telegraph", (1, 2, 3), hp=120, lp=1100, head=-14, level=0.3, max_s=0.5),
    "pitcher_monk/attack": singles("pitcher_monk/attack", (2, 3), hp=60),
    "pitcher_monk/spit": singles("pitcher_monk/spit", (1, 2), hp=100, lp=8000, head=-22),
    "pitcher_monk/drink": [lambda n=n: norm(dsp.speed(take("pitcher_monk/drink", n, hp=300, lp=6000, level=0.3), 0.75)) for n in (1, 2)],
    "pitcher_monk/swell": [lambda: dsp.speed(take("pitcher_monk/swell", 1, hp=80, lp=6000, level=0.4, fade=0.01), 0.87)],
    "pitcher_monk/burst": [lambda n=n, k=k: mix((0, 0, layer("pitcher_monk/burst", n, hp=40)), (0, -3, layer("pitcher_monk/spit", k, hp=100))) for n, k in ((1, 3), (2, 1))],
    "pitcher_monk/hurt": singles("pitcher_monk/hurt", (1, 2, 3), hp=150, lp=5500, max_s=0.3),
    "pitcher_monk/death": singles("pitcher_monk/death", (1, 2), hp=60),
    "skepbearer/idle": singles("skepbearer/idle", (1, 2), hp=100),
    "skepbearer/telegraph": [lambda n=n, k=k: cut(mix((0, -2, layer("skepbearer/telegraph", n, hp=80, max_s=0.25)), (0.04, 0, layer("skepbearer/bees", k, hp=150, lp=2600, head=-12, level=0.3))), 0.55, 0.2)
                             for n, k in ((2, 2), (4, 1), (5, 3))],
    "skepbearer/attack": singles("skepbearer/attack", (2, 3), hp=150, lp=5000, head=-22),
    "skepbearer/bees": singles("skepbearer/bees", (1, 2), hp=100, lp=7000, head=-22),
    "skepbearer/hurt": singles("skepbearer/hurt", (1, 2, 4), hp=120, lp=5500, max_s=0.4),
    "skepbearer/death": singles("skepbearer/death", (1, 2), hp=70),
    "shriekroot/idle": singles("shriekroot/idle", (2, 3, 4), hp=300),
    "shriekroot/telegraph": singles("shriekroot/telegraph", (3, 4), hp=1000, lp=4000, head=-16, level=0.4, max_s=0.55),
    "shriekroot/attack": [lambda n=n: dsp.hall(take("shriekroot/attack", n, hp=250, head=-20), 0.8, 0.4) for n in (5, 7, 8)],
    "shriekroot/hurt": singles("shriekroot/hurt", (1, 2, 4), hp=250),
    "graftling/idle": singles("graftling/idle", (1, 2), hp=250, lp=6000),
    "graftling/leap": singles("graftling/leap", (1, 3), hp=150, lp=7000),
    "graftling/mend": singles("graftling/mend", (1,), hp=300, lp=6000),
    "graftling/telegraph": [lambda n=n, k=k: cut(mix((0, 0, layer("graftling/telegraph", n, hp=4000, head=-20)), (0.09, -2, layer("graftling/telegraph", k, hp=4000, head=-20))), 0.35, 0.15)
                            for n, k in ((2, 3), (4, 5), (3, 2))],
    "graftling/attack": singles("graftling/attack", (1, 2, 3), hp=600, lp=8000, head=-20, max_s=0.3),
    "graftling/hurt": singles("graftling/hurt", (1, 2, 4), hp=200, lp=7000, max_s=0.3),
    "graftling/death": singles("graftling/death", (1, 3), hp=200, lp=7000, head=-28),
    "root/grow": singles("root/grow", (1, 3), hp=70, lp=7000, head=-26, level=0.2),
    "root/hurt": [lambda n=n, k=k: mix((0, 0, layer("root/hurt", n, hp=80, lp=5000, max_s=0.25)), (0, -2, layer("mother_vetch/hurt", k, hp=90, max_s=0.15))) for n, k in ((1, 1), (2, 3), (4, 4), (5, 1))],
    "root/death": singles("root/death", (2, 3), hp=80, lp=6500, head=-26, level=0.2),
    "heartroot/idle": [lambda: dsp.hall(take("heartroot/idle", 1, hp=45, max_s=0.8), 1.2, 0.4), lambda: dsp.hall(take("heartroot/idle", 2, hp=45, max_s=0.8), 1.2, 0.4)],
    "heartroot/telegraph": singles("heartroot/telegraph", (1, 3), hp=80, lp=3000, head=-20, max_s=0.56),
    "heartroot/attack": [lambda n=n, k=k: mix((0, 0, layer("mother_vetch/embrace", n, hp=80, lp=7000, max_s=0.6)), (0.02, -2, layer("root/death", k, hp=300, head=-14, max_s=0.5))) for n, k in ((3, 1), (4, 3))],
    "heartroot/hurt": [lambda n=n, k=k: mix((0, 0, layer("heartroot/hurt", n, hp=70, max_s=0.4)), (0, -4, layer("pitcher_monk/hurt", k, hp=300, lp=4000, max_s=0.2))) for n, k in ((1, 1), (3, 2), (4, 4))],
    "heartroot/death": [lambda: dsp.hall(mix((0, 0, layer("heartroot/death", 2, hp=45)), (0.05, -5, layer("pitcher_monk/burst", 3, hp=60))), 1.6, 0.4)],
    "mother_vetch/intro": singles("mother_vetch/intro", (1,), hp=45, level=0.3),
    "mother_vetch/idle": [lambda n=n: dsp.hall(take("mother_vetch/idle", n, hp=60, level=0.3, max_s=1.9), 1.8, 0.5) for n in (1, 2)],
    "mother_vetch/hum": [lambda n=n, ratio=ratio: dsp.hall(dsp.speed(take("mother_vetch/src_hum", n, hp=150, head=-24, tail=-30), ratio), 2.2, 0.55) for n, ratio in ((1, 1.0045), (3, 0.9934))],
    "mother_vetch/telegraph": singles("mother_vetch/telegraph", (1, 2, 4), hp=70, lp=3500, head=-16, level=0.3, max_s=0.57),
    "mother_vetch/attack": singles("mother_vetch/attack", (1, 3, 4), hp=50, lp=9000, head=-26),
    "mother_vetch/embrace": singles("mother_vetch/embrace", (1, 2), hp=45),
    "mother_vetch/children": [lambda: dsp.hall(cut(mix((0, -2, norm(dsp.speed(take("mother_vetch/src_hum", 3, hp=150, head=-24, max_s=1.6), 2 * D4 / 295.6))),
                                                       (0, 0, layer("heartroot/idle", 1, hp=45, max_s=0.8)), (0.2, -4, layer("mother_vetch/idle", 2, hp=100, max_s=1.0))), 1.3, 0.4), 1.6, 0.6)],
    "mother_vetch/part": singles("mother_vetch/part", (2,), hp=45),
    "mother_vetch/breath": [lambda: mix((0, 0, layer("mother_vetch/breath", 1, hp=70, level=0.4)), (0.15, -4, norm(dsp.speed(take("world/spores_scatter", 2, hp=300, lp=6000), 0.7))))],
    "mother_vetch/bloom": [lambda n=n, k=k: mix((0, 0, layer("mother_vetch/embrace", n, hp=45, lp=900)), (0, -2, norm(dsp.speed(take("event/bud_open", k, hp=300, lp=7000, level=0.5), 1.3))),
                                                (0, -7, layer("mother_vetch/bloom", 1, hp=500, lp=5000, max_s=1.0))) for n, k in ((3, 1), (4, 2))],
    "mother_vetch/exposed": singles("mother_vetch/exposed", (1,), hp=50, head=-26),
    "mother_vetch/hurt": [lambda n=n, k=k: mix((0, -2, layer("mother_vetch/hurt", n, hp=60, max_s=0.45)), (0, 0, layer("root/hurt", k, hp=80, lp=4000)), (0.02, -3, layer("pitcher_monk/hurt", k, hp=200, lp=4000, max_s=0.3))) for n, k in ((3, 2), (4, 4))],
    "mother_vetch/death": [lambda: mix((0, 0, layer("mother_vetch/death", 2, hp=40, level=0.2, fade=0.5)), (1.65, -5, layer("world/glass_fall", 1, hp=200)), (1.95, -7, layer("world/glass_fall", 3, hp=200)),
                                       (2.5, -10, layer("world/glass_fall", 2, hp=200)))],
    "hero/step_leaves": singles("hero/step_leaves", (1, 2, 4, 5, 7), hp=120, lp=5500, head=-20, max_s=0.26),
    "world/spores_burn": [lambda n=n, k=k: mix((0, 0, layer("world/spores_burn", n, hp=60, head=-20)), (0, -4, layer("stookling/flare", k, hp=300, max_s=0.5))) for n, k in ((2, 2), (3, 4))],
    "world/spores_scatter": singles("world/spores_scatter", (1, 3), hp=200, lp=6000, head=-22),
    "world/bees_scatter": singles("world/bees_scatter", (2,), hp=150),
    "world/glass_fall": singles("world/glass_fall", (1, 3), hp=100, lp=9000),
    "elite/appear": [lambda: dsp.hall(cut(mix((0, 0, table(1, 0.55)), (0.34, -1, table(5, 0.5)), (0.05, -4, hum(D3, 1.5, 0.5, 0.7)), (0.1, -10, slow("elite/src_cauldron", 3, 0.6, 1800, hp=100))), 1.7, 0.7), 1.0, 0.4)],
    "elite/echo": [lambda n=n, k=k: dsp.hall(cut(mix((0, 0, layer("elite/src_plates", n, hp=120, lp=7000)), (0, -3, table(k, 1.0))), 0.5, 0.2), 0.35, 0.3, 2000) for n, k in ((1, 2), (5, 4), (3, 1))],
    "elite/cauldron_sway": [lambda n=n: dsp.lowpass(damp(layer("elite/src_cauldron", n, hp=90, head=-22), 0.3), 2600) for n in (1, 2, 4)],
    "elite/cauldron_ward": [lambda n=n, k=k: cut(mix((0, 0, damp(layer("elite/src_burst", n, hp=100, lp=2200, max_s=0.25), 0.06)), (0, -2, layer("pallbearer/attack", k, hp=70, lp=1000, max_s=0.25))), 0.4, 0.15) for n, k in ((1, 1), (3, 2))],
    "elite/cauldron_burst": [lambda n=n, k=k: cut(mix((0, 0, layer("elite/src_burst", n, hp=70, lp=6000)), (0, -2, table(k, 0.6)), (0.05, 0, slow("bowl/src_pour", k, 0.55, 4500, hp=70, head=-14)), (0.2, -4, layer("bowl/src_wave", 2, hp=70, lp=3000, head=-18)), (0.55, -8, layer("bowl/src_splash", n + 2, hp=150, lp=6000))), 1.5, 0.5)
                                 for n, k in ((2, 3), (4, 5), (1, 2))],
    "elite/snuff": singles("elite/snuff", (1, 2), hp=150),
    "elite/stand_up": [lambda n=n, k=k: mix((0, -1, layer("elite/stand_up", 2, hp=100, max_s=0.9)), (0.35, 0, layer("elite/stand_up", n, hp=90)), (0.3, -4, layer("world/fire_start", k, hp=80))) for n, k in ((1, 1), (3, 3))],
    "event/begin": [lambda: cut(mix((0, 0, layer("bowl/src_cloth", 4, hp=80, head=-20)), (0.3, 0, table(4, 0.8)), (0.3, -2, note(D4)), (0.55, -2, note(A5 / 2)), (0.3, -3, hum(D4, 2.1, 0.6, 1.0)), (0.5, -6, rim(A5 / 2, 1.9, 0.6, 1.0)), (0.1, -6, choir(2))), 2.7, 1.1)],
    "event/done": [lambda: cut(mix((0, 0, table(3, 0.8)), (0.02, -3, cups(1, 3, -2, 5)), (0, 0, note(D4)), (0.16, 0, note(A5 / 2)), (0.32, 0, note(D5)), (0.48, -1, note(A5)), (0.3, -2, hum(D4, 2.8, 0.6, 1.4)), (0.4, -6, rim(A5 / 2, 2.6, 0.6, 1.4)), (0.5, -6, rim(D5, 2.4, 0.6, 1.3)), (0.1, -2, choir(1))), 3.6, 1.5)],
    "event/lost": [lambda: cut(mix((0, 0, note(A5 / 4 * 2)), (0.35, 0, note(D4)), (0.35, -3, slide(hum(D4, 1.5, 0.2, 0.9), 0.84)), (0.5, -2, layer("bowl/src_cloth", 5, hp=80, lp=3000, head=-20)), (0.9, -6, layer("bowl/src_drops", 4, hp=120))), 2.0, 0.8)],
    "event/dry_strain": [lambda n=n: dsp.hall(cut(stone(n), 3.2, 1.2), 1.2, 0.3) for n in (2, 4, 1)],
    "event/dry_answer_1": [lambda: dsp.hall(cut(mix((0, 0, table(1, 0.42)), (0.1, -3, stone(3, 0.5, 1500)), (0.9, -8, slow("bowl/src_drops", 1, 0.6, 2500, hp=90)), (1.35, -10, slow("bowl/src_drops", 4, 0.55, 2500, hp=90))), 2.6, 1.0), 1.0, 0.3)],
    "event/dry_answer_2": [lambda: cut(mix((0, 0, table(1, 0.42)), (0.1, -7, stone(3, 0.5, 1500)), (0.2, 0, fill(1, 3.0, 1.35)), (0.9, -5, hum(D3, 2.4, 1.2, 0.5))), 3.6, 0.8)],
    "event/dry_answer_3": [lambda: cut(mix((0, 0, table(1, 0.42)), (0.1, 0, fill(4, 3.0, 1.8)), (0.6, 0, hum(D3, 4.2, 1.5, 1.8, -4)), (1.0, -5, rim(D4, 3.6, 1.2, 1.7)), (2.6, -2, pour(3, 7, 4, 3))), 5.0, 1.8)],
    "event/dry_feast": [lambda: cut(mix((0, 0, table(1, 0.42)), (0.12, -2, table(5, 0.4)), (0.1, -2, fill(4, 3.0, 2.0)), (0.5, -2, hum(D3, 7.6, 2.0, 3.0, -4)), (1.3, -6, rim(A5 / 4, 6.6, 1.8, 2.8)), (1.8, -4, rim(D4, 6.2, 1.5, 2.8)), (2.4, -8, rim(A5 / 2, 5.4, 1.5, 2.6)),
                                        (2.9, 0, feast(3, 2, 2)), (2.9, -2, slow("bowl/src_pour", 5, 0.4, 2500, hp=60, head=-14)), (2.6, -4, choir(1)), (4.6, -5, choir(2)), (4.0, -4, layer("bowl/src_breath", 3, hp=80, lp=4000, head=-26))), 9.0, 3.0)],
    "event/dry_silent": [lambda: dsp.hall(cut(mix((0, 0, norm(dsp.fades(fill(2, 1.4, 0.55), 0.01, 0.9))), (0.3, -3, stone(5, 0.5, 1200, max_s=0.9))), 2.0, 0.9), 1.0, 0.3)],
    "event/brazier_light": [lambda n=n, k=k: mix((0, 0, layer("event/brazier_light", n, hp=60, head=-9)), (0, -1, layer("world/fire_start", k, hp=60))) for n, k in ((1, 1), (3, 3))],
    "event/brazier_out": singles("event/brazier_out", (2,), hp=70),
    "event/haul": singles("event/haul", (1, 2, 4), hp=80, lp=6000, head=-22),
    "event/boat_free": singles("event/boat_free", (1,), hp=50, head=-24),
    "event/bud_open": singles("event/bud_open", (1, 2), hp=200, lp=6500, level=0.4),
    "event/bud_close": [lambda: mix((0, 0, dsp.fades(norm(dsp.speed(take("event/bud_open", 3, hp=250, lp=5000, level=0.4), 1.5))[::-1], 0.01, 0.02)), (0.55, -3, layer("event/bud_close", 1, hp=80, head=-12, max_s=0.25)))],
    # Act 1: the new enemies.
    # Act 2: the drove road and the inn.
    "drover/idle": singles("drover/idle", (1, 2), hp=80, lp=6000),
    "drover/telegraph": [lambda n=n, k=k: cut(mix((0, 0, unring(take("drover/telegraph", n, hp=3000, head=-18, max_s=0.5))), (0, -13, layer("hero/hit_wood", k, hp=150, lp=350, max_s=0.25)), (0.2, -16, layer("hero/hit_wood", k, hp=150, lp=350, max_s=0.2))), 0.5, 0.1)
                         for n, k in ((3, 2), (5, 1), (4, 6))],
    "drover/whistle": [lambda n=n, hz=hz: dsp.hall(dsp.speed(take("drover/whistle", n, hp=800, head=-24), D7 / hz), 0.6, 0.25) for n, hz in WHISTLE],
    "drover/attack": singles("drover/attack", (1, 2, 4), hp=80, head=-22),
    "drover/hurt": singles("drover/hurt", (1, 2, 4), hp=120, lp=6000, max_s=0.35),
    "drover/death": [lambda n=n, k=k: mix((0, 0, layer("drover/death", n, hp=70, lp=7000)), (0.5, -6, unring(layer("drover/telegraph", k, hp=800), 0.25))) for n, k in ((1, 2), (2, 1))],
    "strawbeast/idle": [lambda n=n, k=k: mix((0, -2, norm(dsp.speed(take("strawbeast/content", n, hp=70, head=-20), 0.74))), (0, -7, layer("strawbeast/idle", k, hp=400, lp=6000))) for n, k in ((1, 1), (2, 2), (3, 4))],
    "strawbeast/telegraph": [lambda n=n, k=k: cut(mix((0, 0, layer("strawbeast/telegraph", n, hp=70, lp=5000, head=-14)), (0, -6, layer("strawbeast/death", k, hp=1500, lp=7000, max_s=0.4))), 0.58, 0.15) for n, k in ((2, 1), (4, 3))],
    "strawbeast/attack": [lambda n=n, k=k: mix((0, 0, layer("strawbeast/attack", n, hp=50, level=0.4)), (0.1, -3, layer("hurdle_ram/charge", k, hp=50)), (0, -9, layer("strawbeast/death", 2, hp=500, lp=5000))) for n, k in ((1, 2), (3, 4))],
    "strawbeast/hurt": singles("strawbeast/hurt", (1, 3), hp=120, lp=5000, max_s=0.35),
    "strawbeast/death": [lambda n=n, k=k: mix((0, 0, layer("strawbeast/death", n, hp=100, lp=6500)), (0, -2, slide(norm(dsp.speed(take("strawbeast/content", k, hp=70, head=-20, max_s=1.0), 0.7)), 0.6))) for n, k in ((1, 1), (3, 2))],
    "strawbeast/content": singles("strawbeast/content", (1, 2), hp=80, head=-20),
    "weathercock/idle": singles("weathercock/idle", (2, 3), hp=250, lp=6500),
    "weathercock/telegraph": singles("weathercock/telegraph", (2, 3, 4), hp=700, lp=4500, head=-16, max_s=0.45),
    "weathercock/attack": [lambda n=n: feathers(n) for n in (1, 3, 4)],
    "weathercock/crow": [lambda n=n, k=k: dsp.hall(mix((0, 0, layer("weathercock/crow", n, hp=200, head=-24)), (0, -9, layer("weathercock/idle", k, hp=1000, lp=6000))), 0.9, 0.3) for n, k in ((3, 2), (6, 3))],
    "weathercock/hop": singles("weathercock/hop", (1, 2), hp=80),
    "weathercock/hurt": singles("weathercock/hurt", (1, 2, 3), hp=150, lp=7500, max_s=0.45),
    "weathercock/death": singles("weathercock/death", (2, 3), hp=80, lp=8000),
    "people/jory": murmurs("jory", (1, 0.17, 0.69), (1, 1.84, 2.43), (1, 4.35, 4.54), (2, 0.20, 0.52), (2, 2.12, 2.67), (3, 0.28, 0.69)),
    "people/haw": murmurs("haw", (1, 0.22, 1.04), (1, 2.21, 2.95, 0.92), (2, 0.12, 0.67), (2, 1.49, 2.29), (2, 3.11, 3.37)),
    "house/roof_mend": singles("house/roof_mend", (2, 3), hp=90, lp=6500),
    "house/oven": singles("house/oven", (2,), hp=90, level=0.3),
    "house/hens": singles("house/hens", (1, 2), hp=250, lp=6000),
    "house/sign": singles("house/sign", (1,), hp=90, level=0.2),
    "thing/field_gate": [lambda: mix((0, -5, norm(dsp.speed(take("weathercock/idle", 2, hp=300, lp=4500, max_s=0.9), 0.8))), (0.75, 0, layer("thing/field_gate", 1, hp=70)))],
    "thing/straw_search": singles("thing/straw_search", (1, 2), hp=200, lp=6000),
    "world/wind_turn": [lambda n=n, k=k: mix((0, 0, dsp.fades(layer("world/wind_turn", n, hp=80, lp=6000), 0.1, 0.3)), (0.7, -5, layer("world/gust", k, hp=80)), (0.75, -6, layer("tatterjack/idle", k, hp=150))) for n, k in ((2, 2), (3, 3))],
    "world/table_missing": [lambda n=n: cut(dsp.hall(take("world/table_missing", n, hp=120, lp=2500, head=-26), 1.6, 0.8, 1500), 3.9, 1.0) for n in (1, 2, 4)],
    "step/cow_home": [lambda: cut(mix((0, 0, layer("strawbeast/content", 3, hp=80, head=-20)), (0.5, -4, note(D5)), (0.68, -4, note(A5))), 1.8, 0.6)],
    "step/cow_bolts": [lambda: mix((0, 0, layer("strawbeast/telegraph", 1, hp=80, head=-16)), (0.35, -4, layer("strawbeast/attack", 4, hp=60, max_s=1.1, fade=0.4)))],
    "step/someone_home": [lambda: cut(mix((0, 0, note(D4)), (0.16, 0, note(369.99)), (0.32, 0, note(A5 / 2)), (0.48, 0, note(D5)), (0.48, -5, cups(-2, -4)), (0.48, -8, layer("house/roof_mend", 2, hp=150, lp=5000)), (0.3, -10, hum(D4, 1.7, 0.5, 0.9))), 2.2, 0.9)],
    # Act 2: orchards to threshing hill.
    "windfall/idle": [lambda n=n: cut(norm(dsp.lowpass(dsp.speed(take("skepbearer/bees", n, hp=250), 1.35), 1600)), 0.8, 0.3) for n in (1, 2)],
    "windfall/bump": singles("windfall/bump", (2, 3), hp=80, lp=4000, max_s=0.3),
    "windfall/burst": [lambda n=n, k=k: mix((0, 0, layer("windfall/burst", n, hp=80, lp=7500, head=-16, max_s=0.5)), (0, -5, layer("pitcher_monk/hurt", k, hp=100, lp=4000)),
                                            (0.05, -3, cut(norm(dsp.speed(take("skepbearer/bees", 1 + k % 2, hp=300, lp=7000), 1.4)), 0.9, 0.5))) for n, k in ((1, 1), (3, 2), (4, 3))],
    "windfall/baked": [lambda: mix((0, 0, layer("windfall/baked", 2, hp=120, lp=6000)), (0, -4, layer("step/iron_cold", 1, hp=600, lp=6000, max_s=0.8)))],
    "toper/idle": [lambda n=n, k=k: mix((0, 0, layer("toper/idle", n, hp=80, max_s=0.5)), (0.3, -4, layer("pressman/idle", k, hp=90, max_s=1.0))) for n, k in ((1, 2), (2, 3), (4, 1))],
    "toper/telegraph": singles("toper/telegraph", (1, 2, 4), hp=100, lp=3500, head=-16, level=0.4, max_s=0.52),
    "toper/attack": [lambda n=n, k=k: mix((0, 0, layer("toper/attack", n, hp=150, lp=4000, head=-20)), (0, -1, layer("hero/swing_heavy", k, hp=70, head=-20))) for n, k in ((1, 2), (3, 4))],
    "toper/fall": [lambda n=n, k=k, h=h: mix((0, 0, layer("toper/fall", n, hp=50)), (0, -4, layer("strawbeast/death", k, hp=400, lp=5000, max_s=0.7)), (0.18, -4, layer("toper/hurt", h, hp=100))) for n, k, h in ((1, 1, 2), (4, 3, 4))],
    "toper/hurt": singles("toper/hurt", (1, 2, 4), hp=90, head=-24, max_s=0.4),
    "toper/death": [lambda n=n, k=k: mix((0, 0, layer("toper/death", n, hp=80)), (0.6, -4, layer("toper/fall", k, hp=60, max_s=0.6)), (0.9, -7, layer("pressman/idle", k, hp=200, max_s=0.8))) for n, k in ((1, 2), (2, 3))],
    "toper/home": singles("toper/home", (2,), hp=80),
    "the_reeve/intro": [lambda: mix((0, 0, layer("the_reeve/intro", 1, hp=60)), (0.2, -5, layer("the_reeve/idle", 2, hp=400, lp=7000)), (1.4, -6, layer("the_reeve/telegraph", 1, hp=200)))],
    "the_reeve/idle": singles("the_reeve/idle", (1, 2), hp=300, lp=7000),
    "the_reeve/telegraph": singles("the_reeve/telegraph", (1, 2, 4), hp=300, lp=6000, head=-18, max_s=0.5),
    "the_reeve/attack": singles("the_reeve/attack", (1, 3), hp=80, lp=7500, head=-18),
    "the_reeve/seize": [lambda n=n, k=k: mix((0, 0, layer("the_reeve/seize", n, hp=250, lp=7000, head=-24)), (0.3, -2, layer("pallbearer/lid", k, hp=60, max_s=0.3))) for n, k in ((1, 1), (3, 2))],
    "the_reeve/tithe": singles("the_reeve/tithe", (1, 2), hp=200, lp=8000),
    "the_reeve/count": [lambda: dsp.fades(dsp.speed(mix((0, 0, take("the_reeve/count", 1, hp=300, lp=8000)), (0, -2, take("the_reeve/count", 2, hp=300, lp=8000))), 0.88)[:int(3 * SR)], 0, 0.02)],
    "the_reeve/spill": [lambda: mix((0, 0, layer("the_reeve/spill", 3, hp=70, max_s=0.6)), (0.05, 0, layer("the_reeve/tithe", 1, hp=250, lp=8000)), (0.22, -1, layer("world/gold", 2, hp=300, lp=7500)),
                                    (0.4, -2, layer("the_reeve/tithe", 2, hp=250, lp=8000)), (0.6, -4, layer("world/gold_spent", 2, hp=300, lp=7500)), (0.85, -6, layer("the_reeve/tithe", 3, hp=300, lp=7500)))],
    "the_reeve/reckoning": [lambda: cut(mix((0, 0, layer("the_reeve/src_tip", 3, hp=70, lp=6000, head=-16)), (0, 0, table(5, 0.5)), (0, -4, layer("the_reeve/attack", 1, hp=300, lp=6000, head=-14)), (0.05, -3, hum(CS4, 1.9, 0.25, 1.0, -5))), 2.0, 0.8)],
    "the_reeve/hurt": singles("the_reeve/hurt", (1, 2, 4), hp=120, lp=7000, max_s=0.35),
    "the_reeve/death": [lambda: mix((0, 0, layer("the_reeve/death", 1, hp=50)), (0.35, -3, layer("the_reeve/death", 3, hp=200, lp=7500)), (1.7, -6, layer("the_reeve/tithe", 2, hp=300, lp=7000)))],
    "mother_rook/intro": [lambda: mix((0, 0, giant("mother_rook/intro", 3, 0.55, max_s=0.6)), (0.0, -2, norm(dsp.speed(take("mother_rook/wing", 2, hp=60), 0.8))), (0.75, -2, layer("mother_rook/branches", 1, hp=90)),
                                      (1.0, -5, norm(dsp.speed(take("mother_rook/wing", 3, hp=60), 0.75))))],
    "mother_rook/idle": [lambda n=n, k=k: mix((0, 0, norm(dsp.speed(take("rookwife/send", n, hp=200, max_s=0.9), 0.5))), (0.3, -6, layer("mother_rook/branches", k, hp=300, lp=4000, max_s=0.7))) for n, k in ((1, 3), (2, 1))],
    "mother_rook/telegraph": [lambda n=n: cut(giant("mother_rook/telegraph", n, 0.62), 0.57, 0.15) for n in (1, 3, 4)],
    "mother_rook/wing": [lambda n=n, k=k: mix((0, 0, layer("mother_rook/wing", n, hp=45, head=-18)), (0, -3, layer("world/gust", k, hp=120, lp=3500, head=-12, max_s=0.9))) for n, k in ((2, 1), (3, 4))],
    "mother_rook/branches": [lambda a=a, b=b, c=c: mix((0, 0, layer("mother_rook/branches", a, hp=55)), (0.24, -1, layer("mother_rook/branches", b, hp=55)), (0.5, 0, layer("thing/beam_fall", c, hp=70, lp=5000, max_s=0.9))) for a, b, c in ((2, 1, 1), (3, 2, 3))],
    "mother_rook/attack": [lambda n=n, k=k: mix((0, 0, norm(dsp.speed(take("grey_angler/attack", n, hp=80, head=-18), 0.75))), (0, -3, layer("thing/post", k, hp=60, max_s=0.3))) for n, k in ((2, 2), (3, 3))],
    "mother_rook/grounded": [lambda: mix((0, 0, layer("mother_rook/grounded", 1, hp=45)), (0.75, -2, giant("mother_rook/telegraph", 2, 0.7)), (0.95, -3, norm(dsp.speed(take("mother_rook/wing", 2, hp=60), 0.9))))],
    "mother_rook/hurt": [lambda n=n: cut(giant("rook/hurt", n, 0.5, head=-20), 0.55, 0.2) for n in (1, 2, 3)],
    "mother_rook/death": [lambda: mix((0, 0, slide(giant("mother_rook/intro", 2, 0.6, max_s=0.9), 0.6)), (0.9, 0, layer("toper/fall", 2, hp=45)), (0.6, -2, layer("mother_rook/death", 1, hp=70)), (1.5, -5, layer("mother_rook/death", 2, hp=120)))],
    "people/oldman": murmurs("oldman", (1, 0.25, 1.09, 0.72), (1, 2.41, 3.16, 0.7), (1, 3.76, 4.02, 0.72), (1, 4.56, 4.84, 0.7)),
    "people/woman": murmurs("woman", (1, 0.42, 0.97), (1, 1.57, 2.23), (1, 3.46, 3.78)),
    "people/hungry": [lambda c=c: dsp.hall(murmur("hungry", *c), 0.8, 0.3) for c in ((1, 0.16, 0.70), (1, 3.40, 4.67), (2, 0.35, 0.92), (2, 2.15, 2.96))],
    "thing/mill_stop": singles("thing/mill_stop", (1,), hp=60),
    "thing/beam_fall": singles("thing/beam_fall", (1, 3), hp=55),
    "thing/knock": singles("thing/knock", (1,), hp=80),
    "thing/post": singles("thing/post", (2, 3), hp=55),
    "step/post_in": [lambda: cut(mix((0, 0, layer("thing/post", 1, hp=55)), (0, -2, table(1, 0.6)), (0.02, -2, knock(4, D4, 0.16)), (0.08, -7, hum(D4, 1.1, 0.25, 0.6)), (0.05, -6, layer("bowl/src_splash", 3, hp=150, lp=6000))), 1.4, 0.5)],
    "step/bread": [lambda: mix((0, 0, layer("house/oven", 1, hp=100, head=-12, max_s=0.4)), (0.25, -3, note(A5 / 2)), (0.4, -3, note(D5)))],
    # Act 3.
    "salt_saint/idle": singles("salt_saint/idle", (1, 2), hp=150, lp=7000),
    "salt_saint/telegraph": singles("salt_saint/telegraph", (2, 4, 5), hp=2500, head=-16, level=0.4, max_s=0.45),
    "salt_saint/attack": [lambda n=n, k=k: mix((0, 0, layer("salt_saint/attack", n, hp=80, lp=8000)), (0, -3, layer("thing/post", k, hp=60, max_s=0.35))) for n, k in ((3, 1), (5, 2))],
    "salt_saint/crust": singles("salt_saint/crust", (2, 3, 5), hp=600, lp=7000, head=-22),
    "salt_saint/crust_burst": singles("salt_saint/crust_burst", (2, 3), hp=150, lp=8000),
    "salt_saint/wash": [lambda: mix((0, 0, layer("tidewife/dive", 1, hp=150, lp=6000, max_s=0.8, fade=0.3)), (0.05, -8, layer("salt_saint/crust", 1, hp=800, lp=6000)))],
    "salt_saint/hurt": singles("salt_saint/hurt", (1, 3, 5), hp=100, lp=7000, max_s=0.35),
    "salt_saint/death": singles("salt_saint/death", (1, 3), hp=90, lp=7500, level=0.3),
    "oarsman/idle": singles("oarsman/idle", (1, 2), hp=70),
    "oarsman/telegraph": singles("oarsman/telegraph", (1, 3, 5), hp=120, lp=2500, head=-14, max_s=0.5),
    "oarsman/attack": [lambda n=n, k=k: mix((0, 0, layer("oarsman/attack", n, hp=50, head=-14)), (0, -5, layer("creelman/attack", k, hp=60, max_s=0.35))) for n, k in ((1, 1), (3, 2), (5, 1), (6, 2))],
    "oarsman/ram": singles("oarsman/ram", (2, 4), hp=60, level=0.4),
    "oarsman/lost": singles("oarsman/lost", (1,), hp=80),
    "oarsman/hurt": singles("oarsman/hurt", (1, 2, 5), hp=90, head=-20, max_s=0.4),
    "oarsman/death": singles("oarsman/death", (1, 3), hp=60),
    "buoyman/idle": [lambda n=n, k=k: mix((0, 0, layer("buoyman/idle", n, hp=120, lp=5000)), (0.5, -7, layer("world/src_cask", k, hp=70, lp=2500, head=-16))) for n, k in ((1, 2), (3, 4))],
    "buoyman/telegraph": singles("buoyman/telegraph", (1, 3, 4), hp=500, lp=2200, head=-14, level=0.5, max_s=0.48),
    "buoyman/attack": singles("buoyman/attack", (1, 2), hp=50, lp=7000),
    "buoyman/slop": [lambda n=n, k=k: cut(mix((0, 0, layer("world/src_cask", n, hp=55, head=-14)), (0.02, -3, slow("world/src_gulp", k, 0.9, 2500, hp=80, head=-14, max_s=0.8)), (0.12, -2, slow("bowl/src_pour", k, 0.7, 5000, hp=100, head=-14))), 1.3, 0.5) for n, k in ((1, 1), (5, 4))],
    "buoyman/hurt": singles("buoyman/hurt", (1, 4, 5), hp=80, lp=6000, max_s=0.35),
    "buoyman/death": [lambda n=n, k=k: mix((0, 0, layer("buoyman/death", 1 if n == 1 else 3, hp=60)), (0.12, -1, layer("world/src_cask", k, hp=60, head=-14)), (0.3, -4, layer("buoyman/attack", n, hp=60))) for n, k in ((1, 2), (2, 4))],
    "wrackman/idle": singles("wrackman/idle", (1, 2), hp=120, lp=6000),
    "wrackman/telegraph": [lambda a=a, b=b, c=c: cut(mix((0, -4, layer("wrackman/telegraph", a, hp=120, lp=1100, head=-14, max_s=0.2)), (0.17, -2, layer("wrackman/telegraph", b, hp=120, lp=1100, head=-14, max_s=0.2)),
                                                         (0.32, 0, layer("wrackman/telegraph", c, hp=120, lp=1100, head=-14, max_s=0.25))), 0.55, 0.12) for a, b, c in ((1, 2, 3), (4, 5, 1), (3, 2, 4))],
    "wrackman/attack": singles("wrackman/attack", (2, 3), hp=100, lp=7000, level=0.3),
    "wrackman/haul": singles("wrackman/haul", (2, 4), hp=100, lp=5500),
    "wrackman/cut": singles("wrackman/cut", (2, 4), hp=120, lp=6000, max_s=0.3),
    "wrackman/hurt": singles("wrackman/hurt", (2, 3, 4), hp=120, lp=5500, max_s=0.3),
    "wrackman/death": singles("wrackman/death", (2, 3), hp=80, lp=6500, level=0.3),
    "harbourmaster/intro": singles("harbourmaster/intro", (1,), hp=70),
    "harbourmaster/idle": singles("harbourmaster/idle", (1, 2), hp=400, lp=7000),
    "harbourmaster/telegraph": singles("harbourmaster/telegraph", (1, 2, 5), hp=1000, lp=7000, head=-18, level=0.4, max_s=0.5),
    "harbourmaster/attack": singles("harbourmaster/attack", (1, 3), hp=100, lp=8000),
    "harbourmaster/open": [lambda: mix((0, 0, layer("harbourmaster/open", 4, hp=80, lp=8000)), (0.35, -1, layer("thing/sluice_open", 1, hp=60, max_s=1.3, fade=0.4)))],
    "harbourmaster/whistle": [lambda: dsp.hall(take("harbourmaster/whistle", 2, hp=700, lp=8000), 0.8, 0.3)],
    "harbourmaster/wet": [lambda: mix((0, 0, layer("harbourmaster/wet", 3, hp=90)), (0, -4, layer("tidewife/dive", 2, hp=120, lp=6000, max_s=0.9)))],
    "harbourmaster/hurt": singles("harbourmaster/hurt", (1, 2, 4), hp=120, lp=7000, max_s=0.4),
    "harbourmaster/death": singles("harbourmaster/death", (2,), hp=55, lp=9000, level=0.3),
    "eel_father/telegraph": [lambda n=n, k=k: cut(mix((0, 0, layer("eel_father/telegraph", n, hp=70, head=-16, max_s=0.35)), (0.05, -3, layer("tidewife/spout_warn", k, hp=100, level=0.4, head=-14, max_s=0.6))), 0.57, 0.15) for n, k in ((1, 3), (3, 4), (5, 1))],
    "eel_father/attack": [lambda n=n, k=k: mix((0, 0, layer("eel_father/attack", n, hp=50)), (0, -2, layer("tidewife/spout", k, hp=60, max_s=1.1, fade=0.3)), (0, -3, layer("pallbearer/lid", 1 + k % 2, hp=70, max_s=0.25))) for n, k in ((3, 1), (5, 4))],
    "eel_father/coil": [lambda: mix((0, 0, layer("eel_father/coil", 1, hp=50, head=-16)), (0.55, 0, layer("eel_father/coil", 4, hp=50, head=-16)))],
    "eel_father/spray": singles("eel_father/spray", (2,), hp=90),
    "eel_father/stranded": singles("eel_father/stranded", (2,), hp=55, level=0.3),
    "eel_father/hurt": singles("eel_father/hurt", (1, 3), hp=80, lp=6000, max_s=0.45),
    "eel_father/death": singles("eel_father/death", (3,), hp=45, level=0.2, fade=0.5),
    "people/fenn": murmurs("fenn", (1, 0.12, 0.89, 0.85), (1, 1.49, 2.14, 0.88), (1, 4.36, 4.68, 0.88), (2, 1.11, 1.67, 0.72), (2, 2.39, 2.84)),
    "people/fisher_a": murmurs("fisher_a", (1, 0.15, 0.76), (1, 1.61, 2.17), (1, 5.03, 5.31)),
    "people/fisher_b": murmurs("fisher_b", (1, 0.48, 0.77), (1, 1.69, 2.23), (1, 3.04, 3.45, 1.1)),
    "people/children": [lambda n=n: dsp.hall(take("people/children", n, hp=200, lp=3000), 1.6, 0.8, 2000) for n in (1, 3)],
    "house/lamp_light": [lambda: mix((0, -4, layer("world/fire_start", 3, hp=80)), (0.45, 0, layer("house/lamp_light", 3, hp=60, head=-10, max_s=0.6)), (0.5, -8, layer("shallow_twin/idle", 1, hp=300, max_s=1.2, fade=0.5)))],
    "house/foghorn": [lambda: dsp.hall(tuned("house/foghorn", FOG[0], FOG[1], FOG[2], hp=50), 2.4, 0.5, 1200)],
    "house/spar": singles("house/spar", (1,), hp=60),
    "thing/sluice_open": singles("thing/sluice_open", (3,), hp=50, fade=0.4),
    "thing/bottle": [lambda: mix((0, 0, layer("thing/bottle", 2, hp=120, max_s=0.25)), (0, -5, layer("shallow_twin/telegraph", 1, hp=900, max_s=0.25)), (0.22, -4, layer("ui/page", 3, hp=300, lp=6500, max_s=0.5)))],
    "thing/chalk": singles("thing/chalk", (1, 3), hp=500, lp=7000),
    "thing/dead_wake": [lambda: dsp.hall(take("thing/dead_wake", 1, hp=80, level=0.3), 1.2, 0.4)],
    "hero/step_wood": singles("hero/step_wood", (1, 2, 4, 6, 8), hp=80, max_s=0.24),
    "world/wave_break": singles("world/wave_break", (1, 3), hp=45, head=-26),
    "world/gull": singles("world/gull", (2, 3), hp=500),
    "world/mist_lifts": singles("world/mist_lifts", (1,), hp=80, fade=0.8),
    "step/ebb_way": [lambda: cut(mix((0, 0, note(A5 / 2)), (0.2, 0, note(D4)), (0, -5, layer("world/tide_out", 1, hp=150, lp=5000, max_s=1.8, fade=0.8))), 1.8, 0.8)],
    "step/drowned_table": [lambda: cut(mix((0, 0, slow("bowl/src_table", 3, 0.5, 600, hp=45, head=-16)), (0.1, 0, dsp.lowpass(hum(D3, 3.6, 0.9, 1.8, -5), 700)), (0.5, -5, dsp.lowpass(cups(1, 5, -3), 900)),
                                           (0.1, -9, layer("strandling/telegraph", 3, hp=100, lp=1500)), (0.9, -12, layer("strandling/telegraph", 5, hp=100, lp=1500))), 4.5, 2.2)],
    "step/three_tables": [lambda: far_tables((0, D3, 4000), (3.5, A5 / 4, 2600), (7.0, D4, 1500))],
    "novice/idle": singles("novice/idle", (1, 2), hp=120),
    "novice/telegraph": singles("novice/telegraph", (1, 2, 4), hp=150, head=-18, max_s=0.4),
    "novice/alarm": [alarm],
    "novice/hurt": singles("novice/hurt", (1, 2, 4), hp=150, head=-22, max_s=0.42),
    "novice/death": [lambda n=n, k=k, r=r: mix((0, 0, norm(dsp.speed(take("hero/src_fall", n, hp=80, lp=3500), r))), (0.2, -2, damp(layer("novice/src_fall", k, hp=180, lp=6000, head=-20), 0.3))) for n, k, r in ((1, 1, 1.1), (3, 3, 1.15), (2, 4, 1.05), (4, 2, 1.2))],
    "delver/idle": [lambda n=n, k=k: mix((0, 0, layer("delver/idle", n, hp=100, lp=6000)), (0.35, -5, layer("delver/dive", k, hp=150, max_s=0.6))) for n, k in ((1, 1), (2, 3))],
    "delver/telegraph": singles("delver/telegraph", (1, 2, 4), hp=1200, lp=6000, head=-14, level=0.4, max_s=0.5),
    "delver/attack": [lambda n=n, k=k: mix((0, 0, layer("delver/attack", n, hp=70, lp=7000, max_s=0.4)), (0, -3, layer("thing/grave_close", k, hp=60, max_s=0.3))) for n, k in ((1, 2), (2, 3), (4, 2))],
    "delver/dig": [lambda a=a, b=b, c=c: mix((0, 0, layer("delver/dig", a, hp=80, lp=6500, max_s=0.35)), (0.42, -1, layer("delver/dig", b, hp=80, lp=6500, max_s=0.35)), (0.84, 0, layer("delver/dig", c, hp=80, lp=6500, max_s=0.35)))
                   for a, b, c in ((1, 2, 3), (3, 1, 2))],
    "delver/dive": singles("delver/dive", (1, 2), hp=60),
    "delver/hurt": singles("delver/hurt", (1, 2, 3), hp=100, lp=7000, max_s=0.4),
    "delver/death": [lambda n=n, k=k: mix((0, 0, layer("delver/death", n, hp=70, lp=7500, head=-24)), (0.35, -4, layer("delver/dive", k, hp=60))) for n, k in ((1, 2), (2, 3))],
    "scrivener/idle": singles("scrivener/idle", (1, 2), hp=250, lp=6500),
    "scrivener/telegraph": singles("scrivener/telegraph", (2, 3, 4), hp=1500, lp=6000, head=-16, level=0.4, max_s=0.5),
    "scrivener/attack": singles("scrivener/attack", (2, 3), hp=80),
    **{f"scrivener/letter_{i + 1}": [lambda hz=hz, k=i % 2: letter(hz, k)] for i, hz in enumerate((D4, 329.63, 349.23, 392.0, A5 / 2, 466.16, 523.25, D5))},
    "scrivener/burst": [lambda n=n, k=k: mix((0, 0, layer("world/fire_start", k, hp=70)), (0, -1, layer("scrivener/hurt", n, hp=300, lp=7000)), (0.05, -4, layer("stookling/flare", 2 + 2 * (k % 2), hp=200, max_s=0.6))) for n, k in ((1, 1), (4, 2))],
    "scrivener/wipe": singles("scrivener/wipe", (2,), hp=150, lp=6000),
    "scrivener/hurt": singles("scrivener/hurt", (1, 2, 4), hp=250, lp=6500, max_s=0.3),
    "scrivener/death": singles("scrivener/death", (1, 2), hp=150, lp=7000, level=0.3),
    "thurifer/idle": singles("thurifer/idle", (1, 2), hp=120),
    "thurifer/telegraph": singles("thurifer/telegraph", (1, 2, 4), hp=3000, head=-16, max_s=0.5),
    "thurifer/attack": [lambda n=n, k=k: mix((0, 0, layer("thurifer/attack", n, hp=60, lp=8000)), (0.05, -8, layer("thurifer/telegraph", k, hp=2000, lp=8000, max_s=0.5))) for n, k in ((1, 3), (4, 1))],
    "thurifer/hurt": singles("thurifer/hurt", (1, 3, 4), hp=100, head=-12, max_s=0.35),
    "thurifer/death": [lambda n=n, k=k: mix((0, 0, layer("thurifer/death", n, hp=60)), (0.45, -5, layer("thurifer/telegraph", k, hp=1500, lp=7000)), (0.4, -4, layer("thurifer/attack", 3, hp=80, max_s=0.6))) for n, k in ((1, 2), (2, 3))],
    "chorister/telegraph": singles("chorister/telegraph", (1, 2, 4), hp=200, head=-12, level=0.4, max_s=0.5),
    "chorister/attack": [lambda c=c, n=n, hz=hz: dsp.hall(cut(dsp.speed(take("chorister/src_" + c, n, hp=150), hz / SUNG[c, n]), 0.55, 0.25), 1.0, 0.45) for c, n, hz in (("d", 2, D4), ("f", 3, 349.23), ("a", 3, A5 / 2))],
    "chorister/silenced": [lambda n=n: take("chorister/hurt", n, hp=200, max_s=0.35) for n in (2, 4)],
    "chorister/hurt": singles("chorister/hurt", (1, 2, 3), hp=200, max_s=0.4),
    "chorister/death": [lambda c=c, n=n, k=k: mix((0, -2, slide(cut(dsp.speed(take("chorister/src_" + c, n, hp=150), 1.0), 1.1, 0.7), 0.55)), (0.7, 0, layer("chorister/death", k, hp=60, head=-14))) for c, n, k in (("d", 1, 1), ("a", 1, 2))],
    # The mini-bosses of act 1.
    "the_heap/intro": singles("the_heap/intro", (1,), hp=70, level=0.3),
    "the_heap/idle": singles("the_heap/idle", (1, 2), hp=80),
    "the_heap/telegraph": [lambda n=n, k=k: cut(mix((0, 0, layer("the_heap/telegraph", n, hp=100, lp=1200, head=-18, max_s=0.3)), (0.05, -2, layer("the_heap/gather", k, hp=100, lp=900, head=-12, level=0.4, max_s=0.5))), 0.55, 0.15) for n, k in ((2, 1), (3, 2), (4, 3))],
    "the_heap/throw": singles("the_heap/throw", (1, 2), hp=90, head=-24),
    "the_heap/attack": singles("the_heap/attack", (1, 4), hp=60),
    "the_heap/embrace": [lambda n=n, k=k: mix((0, 0, layer("the_heap/embrace", n, hp=70, head=-12)), (0, -1, layer("the_heap/attack", k, hp=60, max_s=0.5)), (0, -3, layer("thing/grave_close", 2, hp=60, max_s=0.35))) for n, k in ((2, 2), (3, 3))],
    "the_heap/gather": singles("the_heap/gather", (1, 3), hp=80, level=0.3),
    "the_heap/arm_on": singles("the_heap/arm_on", (1, 3), hp=100, head=-24),
    "the_heap/small": [lambda: mix((0, 0, layer("the_heap/attack", 3, hp=70)), (0.45, -3, norm(dsp.speed(take("the_heap/small", 3, hp=300), 1.35))))],
    "the_heap/hurt": singles("the_heap/hurt", (1, 2, 3), hp=100, lp=7000, max_s=0.4),
    "the_heap/death": [lambda: mix((0, 0, layer("the_heap/death", 3, hp=55, level=0.2)), (0.9, -4, layer("the_heap/death", 1, hp=80, level=0.3)))],
    "choirmaster/intro": singles("choirmaster/intro", (1,), hp=80, level=0.3),
    "choirmaster/idle": singles("choirmaster/idle", (1, 2), hp=150, lp=6000, level=0.3),
    "choirmaster/upbeat": [upbeat],
    "choirmaster/downbeat": [lambda: downbeat(3, 1), lambda: downbeat(2, 5)],
    "choirmaster/telegraph": [lambda a=a, b=b: cut(mix((0, -3, layer("choirmaster/telegraph", a, hp=600, head=-14)), (0.16, 0, norm(dsp.speed(take("choirmaster/telegraph", b, hp=600, head=-14), 1.25)))), 0.4, 0.12) for a, b in ((1, 2), (3, 4), (4, 1))],
    "choirmaster/attack": singles("choirmaster/attack", (1, 4), hp=120),
    "choirmaster/fermata": [fermata],
    "choirmaster/broken": singles("choirmaster/broken", (1,), hp=120),
    "choirmaster/hurt": singles("choirmaster/hurt", (1, 2, 4), hp=180, head=-22, max_s=0.45),
    "choirmaster/death": [lambda: mix((0, 0, layer("choirmaster/death", 3, hp=120, max_s=1.1)), (0.9, 0, layer("thing/shelf_fall", 1, hp=60, max_s=1.3)), (0.95, -6, layer("choirmaster/idle", 1, hp=150)))],
    # People and animals: wordless.
    "people/tamsin": murmurs("tamsin", (1, 0.10, 0.65), (1, 2.11, 2.60), (1, 4.64, 4.84), (2, 0.22, 0.84, 0.8), (2, 4.20, 5.00, 0.8)),
    "people/osk": murmurs("osk", (2, 0.18, 1.00), (2, 1.88, 2.52, 0.9), (2, 3.32, 3.69), (1, 1.74, 2.42, 0.85)),
    "people/maud": murmurs("maud", (1, 0.12, 0.76), (1, 2.23, 2.63), (2, 0.24, 1.05, 0.92), (2, 2.30, 2.96)),
    "people/novice": murmurs("novice", (2, 0.35, 1.47), (2, 2.11, 2.99), (1, 2.16, 2.61, 0.75), (1, 4.50, 5.16, 0.75)),
    "people/grey": [lambda c=c: dsp.hall(murmur("grey", *c), 1.0, 0.35) for c in ((1, 0.47, 1.56, 0.92), (1, 2.70, 3.23), (2, 0.43, 1.33), (2, 2.80, 3.79, 0.92))],
    "dog/bark": singles("dog/bark", (2, 3, 4), hp=120),
    "dog/found": singles("dog/found", (1, 2), hp=120),
    "dog/whine": singles("dog/whine", (1, 2), hp=250, head=-20),
    "dog/eat": singles("dog/eat", (1,), hp=100, level=0.4),
    "dog/pant": singles("dog/pant", (1,), hp=200, lp=7000),
    "penny/idle": singles("penny/idle", (1, 2, 3), hp=120, lp=4500, head=-24),
    "penny/bray": singles("penny/bray", (1, 3), hp=120, head=-24),
    "penny/step": singles("penny/step", (1, 2), hp=80),
    "penny/pack": singles("penny/pack", (1,), hp=100, level=0.2),
    # The gatehouse.
    "house/kettle": singles("house/kettle", (2,), hp=300, lp=7000, max_s=2.0, fade=0.06),
    "house/pour": singles("house/pour", (2,), hp=200, lp=7000),
    "house/anvil": singles("house/anvil", (1, 3, 4, 5), hp=150, lp=7000),
    "house/quench": [lambda: mix((0, 0, layer("house/quench", 1, hp=80)), (0.02, -2, layer("step/iron_cold", 1, hp=500, lp=7000)))],
    # Steps and places.
    "step/shrine_1": [lambda: shrine(1, D4)], "step/shrine_2": [lambda: shrine(2, 349.23)], "step/shrine_3": [lambda: shrine(3, A5 / 2)],
    "step/iron_take": singles("step/iron_take", (2,), hp=120),
    "step/iron_cold": singles("step/iron_cold", (1,), hp=300, lp=7000),
    "step/freed": singles("step/freed", (1, 2), hp=100),
    "step/book_burn": [lambda: mix((0, 0, layer("step/book_burn", 1, hp=70, level=0.3)), (0.1, -4, layer("world/fire_start", 1, hp=60)))],
    "step/book_keep": singles("step/book_keep", (1,), hp=80, level=0.2),
    "step/plea": [lambda: dsp.hall(take("step/plea", 3, hp=150), 1.4, 0.4)],
    "step/lantern_out": singles("step/lantern_out", (1,), hp=150, lp=7000),
    "step/trestle_1": [lambda: cut(mix((0, 0, table(1, 0.8)), (0.06, -3, layer("bowl/src_cloth", 1, hp=80, head=-20)), (0.05, -3, note(D4)), (0.08, -1, hum(D4, 1.9, 0.4, 0.9)), (0.3, -6, cups(1, -2))), 2.2, 0.9)],
    "step/trestle_2": [lambda: cut(mix((0, 0, table(2, 0.8)), (0.06, -3, layer("bowl/src_cloth", 2, hp=80, head=-20)), (0.05, -3, note(A5 / 2)), (0.08, -1, hum(A5 / 2, 1.9, 0.4, 0.9)), (0.3, -6, cups(3, -4)), (0.1, -9, rim(D4, 1.8, 0.4, 0.9))), 2.2, 0.9)],
    "step/trestle_3": [lambda: cut(mix((0, 0, table(3, 0.7)), (0.06, -3, layer("bowl/src_cloth", 4, hp=80, head=-20)), (0.05, -3, note(D5)), (0.08, -2, rim(D5, 2.7, 0.4, 1.3)), (0.3, -4, cups(1, 5, -2, 6)), (0.1, -1, hum(D4, 2.8, 0.5, 1.4)), (0.15, -4, rim(A5 / 2, 2.7, 0.5, 1.4)), (0.2, -7, choir(1))), 3.2, 1.3)],
    "step/trestles_lost": [lambda: cut(mix((0, 0, layer("bowl/src_cloth", 5, hp=80, lp=4000, head=-18)), (0.12, 0, norm(dsp.lowpass(cups(6, 1, 4, -3, apart=0.07), 3000))), (0.5, -2, table(4, 0.8))), 1.2, 0.5)],
    "thing/coffin_open": singles("thing/coffin_open", (1, 2, 4), hp=80, level=0.2),
    "thing/barrel_burst": [lambda n=n, k=k: mix((0, 0, layer("thing/barrel_burst", n, hp=60)), (0.03, -3, layer("pressman/cask_burst", k, hp=100))) for n, k in ((1, 2), (3, 4))],
    "thing/shelf_fall": [lambda: mix((0, -4, layer("mother_vetch/telegraph", 2, hp=80, lp=2500)), (0.45, 0, layer("thing/shelf_fall", 3, hp=55, head=-14)), (0.75, -1, layer("thing/shelf_fall", 1, hp=55, head=-14)),
                                     (0.6, -7, layer("scrivener/death", 1, hp=300, lp=6000)))],
    "thing/grave_open": singles("thing/grave_open", (2, 3), hp=90, lp=6500, level=0.2),
    "thing/grave_close": [lambda n=n, k=k: mix((0, 0, layer("thing/grave_close", n, hp=50, head=-14)), (0, -4, layer("thing/coffin_open", k, hp=250, max_s=0.6)), (0.05, -4, layer("delver/attack", 3, hp=150, lp=3000, max_s=0.4))) for n, k in ((2, 2), (3, 4))],
    "thing/lift_stop": singles("thing/lift_stop", (1,), hp=70),
    "thing/rope_tie": singles("thing/rope_tie", (2,), hp=120, lp=7000),
    "thing/wall_break": singles("thing/wall_break", (3,), hp=55),
    "thing/spoon": singles("thing/spoon", (2, 3), hp=400, lp=8000, max_s=0.4),
    "thing/key": singles("thing/key", (1,), hp=150, level=0.2),
    "ui/page": singles("ui/page", (1, 3, 4), hp=200, lp=7000, head=-26),
    "ui/diary": singles("ui/diary", (2,), hp=300, lp=6500, max_s=1.1),
    "ui/talk_open": singles("ui/src_book", (3,), hp=250, lp=5000, max_s=0.4),
    "ui/talk_close": singles("ui/src_book", (1,), hp=250, lp=4000, head=-18, max_s=0.25),
    "ui/choice": [lambda: cut(mix((0, 0, table(2, 0.8)), (0.02, -4, layer("bowl/src_cup", 4, hp=150)), (0.02, -2, note(D4)), (0.05, -3, hum(D3, 1.9, 0.5, 1.0)), (0.1, -9, rim(A5 / 2, 1.8, 0.5, 1.0))), 2.2, 1.0)],
    "ui/step_done": [lambda: cut(mix((0, 0, note(D4)), (0.18, 0, note(A5 / 2)), (0.36, 0, note(D5)), (0.36, -7, cups(-2, 5)), (0.3, -8, hum(D4, 1.6, 0.4, 0.8))), 2.0, 0.9)],
    "ui/side_done": [lambda: cut(mix((0, 0, note(A5 / 2)), (0.16, 0, note(D5)), (0.16, -9, layer("bowl/src_cup", 2, hp=200))), 1.1, 0.5)],
    "pallbearer/idle": singles("pallbearer/idle", (1, 3), hp=70, head=-26),
    "pallbearer/telegraph": [lambda a=a, b=b: cut(mix((0, 0, layer("pallbearer/telegraph", a, hp=60, head=-16, max_s=0.2)),
                                                      (0.2, 0, layer("pallbearer/telegraph", b, hp=60, head=-16, max_s=0.3)),
                                                      (0, -7, layer("pallbearer/idle", 2, hp=100, lp=1500, head=-14, max_s=0.45))), 0.5, 0.2) for a, b in ((5, 6), (3, 5), (6, 3))],
    "pallbearer/attack": singles("pallbearer/attack", (1, 2, 4), hp=45, max_s=0.5),
    "pallbearer/lid": singles("pallbearer/lid", (1, 2), hp=60),
    "pallbearer/block": singles("pallbearer/block", (1, 2, 4), hp=90, head=-20, max_s=0.3),
    "pallbearer/hurt": singles("pallbearer/hurt", (1, 2, 4), hp=80, head=-12, max_s=0.4),
    "pallbearer/death": [lambda n=n, k=k: mix((0, -5, layer("pallbearer/hurt", k, hp=80, head=-14)), (0.3, 0, layer("pallbearer/death", n, hp=50))) for n, k in ((1, 3), (3, 4))],
    "candler/idle": singles("candler/idle", (1, 2), hp=120),
    "candler/telegraph": [lambda n=n, k=k: cut(mix((0, 0, layer("candler/telegraph", n, hp=250, lp=1800, head=-14, max_s=0.45)),
                                                   (0, -3, layer("world/fire_start", k, hp=150, head=-16, max_s=0.45))), 0.5, 0.2) for n, k in ((1, 1), (4, 2), (5, 3))],
    "candler/attack": singles("candler/attack", (3, 4), hp=120, head=-20),
    "candler/spill": singles("candler/spill", (1, 2), hp=70, lp=9000, head=-20),
    "candler/rekindle": [lambda: cut(mix((0, -2, layer("candler/idle", 3, hp=150, level=0.3)), (0, 0, layer("world/fire_start", 3, hp=80)), (0.1, -3, choir(2))), 1.8, 0.9)],
    "candler/hurt": singles("candler/hurt", (2, 3, 4), hp=150, head=-24, max_s=0.45),
    "candler/death": [lambda n=n, k=k: mix((0, -2, layer("candler/idle", k, hp=150, max_s=0.8)), (0.45, 0, layer("candler/death", n, hp=100, lp=8000, max_s=1.2))) for n, k in ((1, 2), (3, 1))],
    "cockler/idle": singles("cockler/idle", (1, 2, 4), hp=300, lp=7000, max_s=0.8),
    "cockler/rise": [lambda n=n, k=k: mix((0, 0, layer("cockler/rise", n, hp=150, lp=8000, level=0.5)), (0, -2, layer("strandling/attack", k, hp=100, max_s=0.5))) for n, k in ((1, 2), (2, 3))],
    "cockler/telegraph": singles("cockler/telegraph", (1, 2, 5), hp=1500, head=-14, max_s=0.32),
    "cockler/attack": singles("cockler/attack", (1, 2, 4), hp=300, lp=6500, head=-20, max_s=0.35),
    "cockler/hurt": singles("cockler/hurt", (2, 3, 4), hp=200, lp=7000, max_s=0.3),
    "cockler/death": singles("cockler/death", (1, 3, 4), hp=150, lp=7500, head=-22, max_s=0.7),
    "creelman/idle": singles("creelman/idle", (1, 3), hp=150, lp=5500),
    "creelman/telegraph": singles("creelman/telegraph", (3, 5, 6), hp=2500, head=-14, level=0.4, max_s=0.5),
    "creelman/attack": [lambda n=n, k=k: mix((0, 0, layer("creelman/attack", n, hp=60, head=-24)), (0.03, -5, layer("hero/step_wade", k, hp=300, max_s=0.35))) for n, k in ((1, 4), (2, 8))],
    "creelman/set": singles("creelman/set", (2, 3), hp=80, head=-24),
    "creelman/snap": singles("creelman/snap", (1, 3, 4), hp=80, lp=9000),
    "creelman/hurt": singles("creelman/hurt", (1, 3, 4), hp=150, lp=6000, head=-20, max_s=0.35),
    "creelman/death": singles("creelman/death", (1, 3), hp=80, lp=7000, head=-24),
    "netmender/idle": singles("netmender/idle", (1, 3), hp=120),
    "netmender/telegraph": singles("netmender/telegraph", (2, 4, 6), hp=700, lp=5000, head=-14, level=0.4, max_s=0.5),
    "netmender/attack": singles("netmender/attack", (2, 3, 4), hp=90, head=-18),
    "netmender/alone": singles("netmender/alone", (3,), hp=150),
    "netmender/hurt": singles("netmender/hurt", (2, 3, 4), hp=180, head=-24, max_s=0.45),
    "netmender/death": [lambda n=n, k=k: mix((0, 0, layer("netmender/death", n, hp=120)), (0.6, -3, layer("strandling/hurt", k, hp=80, max_s=0.4))) for n, k in ((2, 1), (3, 2))],
    "grey_angler/idle": singles("grey_angler/idle", (2, 3), hp=150),
    "grey_angler/telegraph": singles("grey_angler/telegraph", (2, 3, 6), hp=90, lp=1600, head=-20),
    "grey_angler/attack": [lambda n=n, k=k: mix((0, 0, layer("grey_angler/attack", n, hp=90, head=-18)), (0, -2, layer("pallbearer/block", k, hp=80, head=-14, max_s=0.2))) for n, k in ((2, 1), (3, 2), (1, 4))],
    "grey_angler/hurt": singles("grey_angler/hurt", (2, 4), hp=120, head=-22, max_s=0.5),
    "grey_angler/death": singles("grey_angler/death", (1, 3), hp=80),
    "shallow_twin/idle": singles("shallow_twin/idle", (1, 2), hp=200),
    "shallow_twin/telegraph": [lambda n=n, k=k: cut(mix((0, 0, norm(dsp.speed(take("shallow_twin/telegraph", n, hp=500), 1.5))), (0, -5, layer("shallow_twin/hurt", k, hp=3000, max_s=0.12))), 0.35, 0.15) for n, k in ((1, 2), (2, 1), (5, 4))],
    "shallow_twin/attack": singles("shallow_twin/attack", (1, 2, 4), hp=150, head=-22, max_s=0.35),
    "shallow_twin/hurt": singles("shallow_twin/hurt", (1, 2, 4), hp=300, lp=7500, head=-24, max_s=0.3),
    "shallow_twin/death": [lambda n=n, k=k: mix((0, 0, layer("shallow_twin/death", n, hp=200, lp=8000)), (0.15, -4, layer("strandling/idle", k, hp=150))) for n, k in ((1, 1), (3, 3))],
    "strandling/idle": singles("strandling/idle", (1, 2), hp=100),
    "strandling/stranded": singles("strandling/stranded", (1, 3), hp=120),
    "strandling/telegraph": singles("strandling/telegraph", (2, 3, 5), hp=120, lp=1200, head=-14, level=0.4, max_s=0.45),
    "strandling/attack": singles("strandling/attack", (1, 3, 4), hp=80),
    "strandling/hurt": singles("strandling/hurt", (1, 2, 4), hp=100, lp=7000, head=-20, max_s=0.35),
    "strandling/death": [lambda n=n, k=k: mix((0, 0, layer("strandling/death", n, hp=110)), (0, -4, layer("strandling/stranded", k, hp=150, max_s=0.7))) for n, k in ((2, 2), (3, 1))],
    "tidewife/intro": singles("tidewife/intro", (1,), hp=45, level=0.3),
    "tidewife/idle": [lambda: cut(norm(dsp.lowpass(dsp.speed(take("tidewife/stranded", 3, hp=50), 0.8), 1500)), 2.0, 0.6)],
    "tidewife/telegraph": singles("tidewife/telegraph", (1, 4, 6), hp=80, lp=3500, head=-16, max_s=0.56),
    "tidewife/attack": singles("tidewife/attack", (1, 3, 5), hp=45, lp=6000, head=-24),
    "tidewife/anchor": singles("tidewife/anchor", (1, 2), hp=45),
    "tidewife/drag": singles("tidewife/drag", (3, 4), hp=50, lp=7000, head=-24),
    "tidewife/wade": [lambda n=n, k=k: cut(mix((0, 0, layer("tidewife/wade", n, hp=45)), (0, 0, norm(dsp.speed(take("hero/step_wade", k, hp=120), 0.6)))), 1.1, 0.4) for n, k in ((2, 3), (4, 5), (5, 8))],
    "tidewife/dive": singles("tidewife/dive", (1, 2), hp=40),
    "tidewife/spout_warn": singles("tidewife/spout_warn", (3, 4), hp=70, level=0.4, head=-20),
    "tidewife/spout": singles("tidewife/spout", (1, 2, 5), hp=40),
    "tidewife/wave": singles("tidewife/wave", (2, 3), hp=50, head=-24, fade=0.3),
    "tidewife/call": [lambda: cut(mix((0, -1, table(1, 0.45)), (0, 0, hum(D3, 3.2, 0.5, 1.5, -3)), (0.05, -2, rim(D4, 3.1, 0.5, 1.5)), (0.3, -2, choir(1)), (0.2, -3, slow("world/src_gulp", 3, 0.8, 2000, hp=70, head=-14)), (0.5, -6, layer("world/tide_in", 2, hp=200, lp=5000))), 3.4, 1.4)],
    "tidewife/stranded": singles("tidewife/stranded", (3, 4), hp=50, head=-22),
    "tidewife/hurt": [lambda n=n, k=k: mix((0, 0, layer("tidewife/hurt", n, hp=60, max_s=0.5)), (0, -4, layer("pallbearer/lid", k, hp=70, max_s=0.3))) for n, k in ((1, 1), (3, 2))],
    "tidewife/death": singles("tidewife/death", (2,), hp=40, fade=0.5),
    "hero/step_sand": singles("hero/step_sand", (1, 4, 6, 7, 9), hp=100, lp=6000, head=-20, max_s=0.26),
    "hero/step_wade": singles("hero/step_wade", (1, 3, 5, 7, 9), hp=100, lp=7000, head=-22, max_s=0.5),
    "world/tide_in": singles("world/tide_in", (2,), hp=100, lp=8000, head=-28, fade=0.4),
    "world/tide_out": singles("world/tide_out", (1,), hp=100, lp=8000, head=-28, fade=0.4),
    "world/tide_warn": [lambda: cut(mix((0, 0, layer("world/src_cask", 5, hp=70, head=-14)), (0.42, -1, layer("world/src_cask", 6, hp=70, head=-14)), (0.0, -3, note(D4)), (0.42, -3, note(D5)), (0.5, -1, hum(D4, 2.0, 0.5, 0.9, 0)), (0.7, -2, slow("world/src_gulp", 1, 0.85, 2500, hp=80, head=-16)),
                                        (1.5, -3, layer("world/src_cask", 5, hp=70, head=-14)), (1.92, -3, layer("world/src_cask", 6, hp=70, head=-14))), 3.0, 0.9)],
    "world/raft": singles("world/raft", (1, 3), hp=70, head=-24),
    "stookling/idle": singles("stookling/idle", (1, 2, 4), hp=500, lp=7000, head=-22, max_s=0.6),
    "stookling/telegraph": singles("stookling/telegraph", (1, 2, 5), hp=1500, head=-18, max_s=0.3),
    "stookling/attack": [lambda n=n: mix((0, 0, layer("stookling/attack", n, hp=300, lp=7000, head=-22, max_s=0.2)),
                                        (0.01, -7, layer("stookling/hurt", n, hp=600, lp=6000, head=-20, max_s=0.2))) for n in (2, 3, 4)],
    "stookling/hurt": singles("stookling/hurt", (1, 2, 4), hp=300, lp=6000, head=-22, max_s=0.25),
    "stookling/death": singles("stookling/death", (1, 3, 5, 6), hp=300, lp=6500, head=-22, max_s=0.45),
    "stookling/flare": [lambda: mix((0, 0, layer("stookling/flare", 2, hp=80, lp=8000)), (0, -3, layer("world/fire_start", 1, hp=60))),
                        lambda: mix((0, 0, layer("stookling/flare", 4, hp=80, lp=8000)), (0, -3, layer("world/fire_start", 2, hp=60)))],
    "hurdle_ram/idle": singles("hurdle_ram/idle", (1, 2), hp=80, head=-24),
    "hurdle_ram/telegraph": singles("hurdle_ram/telegraph", (1, 2, 4), hp=80, lp=1300, head=-18, max_s=0.55),
    "hurdle_ram/attack": singles("hurdle_ram/attack", (1, 3, 4), hp=50, max_s=0.35),
    "hurdle_ram/charge": singles("hurdle_ram/charge", (2, 4), hp=60, head=-20, level=0.2),
    "hurdle_ram/crash": [lambda: mix((0, 0, layer("hurdle_ram/crash", 2, head=-18, lp=8000)), (0, -2, layer("hurdle_ram/attack", 2, hp=45))),
                         lambda: mix((0, 0, layer("hurdle_ram/crash", 4, head=-18, lp=8000)), (0, -2, layer("hurdle_ram/attack", 4, hp=45)))],
    "hurdle_ram/hurt": singles("hurdle_ram/hurt", (1, 3, 4), lp=7000, head=-22, max_s=0.35),
    "hurdle_ram/death": singles("hurdle_ram/death", (1, 3), lp=7000, head=-24),
    "gleaner/idle": singles("gleaner/idle", (1, 3), hp=70),
    "gleaner/telegraph": [lambda: clacks(1, 5), lambda: clacks(4, 2), lambda: clacks(3, 1)],
    "gleaner/attack": singles("gleaner/attack", (2, 3, 4), hp=90, lp=8000, head=-18),
    "gleaner/sweep": singles("gleaner/sweep", (1, 3), hp=70, head=-24),
    "gleaner/topple": singles("gleaner/topple", (1, 2), hp=90, head=-22),
    "gleaner/hurt": singles("gleaner/hurt", (1, 2, 3), hp=150, head=-24, max_s=0.4),
    "gleaner/death": [lambda n=n, k=k: mix((0, 0, layer("gleaner/death", n, hp=100, head=-24)), (0.55, -3, layer("gleaner/idle", k, hp=70, max_s=0.45)))
                      for n, k in ((1, 1), (3, 3))],
    "pressman/idle": singles("pressman/idle", (2, 3), hp=60),
    "pressman/telegraph": singles("pressman/telegraph", (1, 3, 5), hp=70, lp=1100, head=-16, level=0.6, max_s=0.55),
    "pressman/attack": singles("pressman/attack", (1, 3, 4), hp=60, head=-24, max_s=0.5),
    "pressman/cask_throw": singles("pressman/cask_throw", (1, 3), hp=70, head=-20),
    "pressman/cask_burst": singles("pressman/cask_burst", (1, 3, 4), hp=60, lp=9000),
    "pressman/tread": singles("pressman/tread", (1, 3), hp=40, head=-22),
    "pressman/hurt": singles("pressman/hurt", (1, 2, 3), hp=80, lp=7000, max_s=0.45),
    "pressman/death": singles("pressman/death", (1, 2), hp=60),
    "rookwife/idle": singles("rookwife/idle", (2, 3), hp=200, lp=7000),
    "rookwife/telegraph": singles("rookwife/telegraph", (2, 4, 5), hp=500, head=-14, level=0.4, max_s=0.4),
    "rookwife/attack": singles("rookwife/attack", (1, 2, 4), hp=400, lp=7500, head=-20, max_s=0.4),
    "rookwife/send": singles("rookwife/send", (2, 3), hp=150),
    "rookwife/call_home": [lambda n=n: dsp.speed(take("rookwife/call_home", n, hp=500, head=-24), 0.96) for n in (2, 3)],
    "rookwife/hurt": singles("rookwife/hurt", (2, 3, 4), hp=200, head=-24, max_s=0.45),
    "rookwife/death": singles("rookwife/death", (1, 3), hp=150, head=-24),
    "rook/idle": singles("rook/idle", (1, 2, 4), hp=300, max_s=0.5),
    "rook/telegraph": singles("rook/telegraph", (2, 3, 4), hp=1500, lp=6000, head=-18, level=0.3, max_s=0.35),
    "rook/attack": singles("rook/attack", (1, 2, 3), hp=350, head=-22, max_s=0.35),
    "rook/hurt": singles("rook/hurt", (1, 3), hp=400, lp=7000, head=-22, max_s=0.25),
    "rook/death": singles("rook/death", (1, 2, 4), hp=200, head=-24),
    "tatterjack/pose": singles("tatterjack/pose", (1, 2), hp=100),
    "tatterjack/reveal": [lambda n=n, k=k: mix((0, 0, layer("tatterjack/reveal", n, hp=80, lp=9000)), (0, -2, layer("tatterjack/leap", k, hp=60)))
                          for n, k in ((3, 3), (4, 1))],
    "tatterjack/idle": singles("tatterjack/idle", (2, 3), hp=120, head=-24),
    "tatterjack/telegraph": [lambda n=n: cut(norm(dsp.speed(take("tatterjack/telegraph", n, hp=3000, tail=-55), 1.12)), 0.5, 0.2) for n in (1, 2, 3)],
    "tatterjack/attack": [lambda n=n, k=k: mix((0, -3, layer("hero/after_blow", k, hp=200, lp=5000, head=-20)),
                                               (0.07, 0, layer("tatterjack/attack", n, hp=120, lp=8500, head=-20))) for n, k in ((1, 1), (3, 3), (4, 4))],
    "tatterjack/leap": singles("tatterjack/leap", (1, 3), hp=80),
    "tatterjack/hurt": singles("tatterjack/hurt", (1, 2, 3), hp=100, lp=7000, max_s=0.3),
    "tatterjack/death": singles("tatterjack/death", (1, 2), hp=80, lp=9000),
    "old_harrow/intro": singles("old_harrow/intro", (2,), hp=45, level=0.3),
    "old_harrow/idle": singles("old_harrow/idle", (1, 2), hp=60, head=-24),
    "old_harrow/telegraph": [lambda: chains(3, 1), lambda: chains(5, 4), lambda: chains(3, 2)],
    "old_harrow/plough": [lambda: gallop(7, 4, 5, 2), lambda: gallop(4, 3, 6, 4)],
    "old_harrow/attack": singles("old_harrow/attack", (1, 2, 3), hp=50, lp=8000, head=-20),
    "old_harrow/rear": singles("old_harrow/rear", (1, 3), hp=60, head=-20, level=0.3),
    "old_harrow/stamp": [lambda n=n, k=k, c=c: mix((0, 0, layer("old_harrow/stamp", n, hp=38)), (0, -4, layer("pressman/tread", k, hp=60, head=-16)),
                                             (0, -5, layer("hurdle_ram/crash", c, hp=200, lp=3000, head=-12)))
                         for n, k, c in ((2, 1, 2), (3, 2, 4), (4, 3, 3))],
    "old_harrow/chaff": singles("old_harrow/chaff", (3,), hp=80, lp=8000, head=-20),
    "old_harrow/stumble": singles("old_harrow/stumble", (2, 3), hp=45, head=-14),
    "old_harrow/ignite": [lambda: mix((0, 0, layer("old_harrow/ignite", 2, hp=40)), (0.35, -2, layer("old_harrow/rear", 4, hp=80)),
                                      (0, -3, layer("world/fire_start", 1, hp=50)))],
    "old_harrow/hurt": singles("old_harrow/hurt", (2, 3), hp=70, max_s=0.5),
    "old_harrow/death": [lambda: mix((0, -5, norm(dsp.speed(take("old_harrow/rear", 3, hp=70), 0.8))), (0.1, 0, layer("old_harrow/death", 2, hp=40, level=0.2, fade=0.5)))],
    "hero/step_grass": singles("hero/step_grass", (1, 5, 6, 7, 8), hp=120, lp=6000, head=-20, max_s=0.28),
    "hero/step_earth": singles("hero/step_earth", (1, 3, 5, 6, 7), hp=90, head=-22, max_s=0.25),
    "hero/step_water": singles("hero/step_water", (1, 2, 4, 6, 7), hp=100, lp=8000, head=-22, max_s=0.35),
    "hero/after_blow": singles("hero/after_blow", (1, 2), hp=150, lp=6000, head=-24),
    "hero/burst": singles("hero/burst", (2, 4, 5), hp=60, lp=6000, head=-20, max_s=0.4),
    "hero/draw_in": singles("hero/draw_in", (1, 2), hp=100, lp=5000, level=0.5, head=-26),
    "hero/bleed": singles("hero/bleed", (1, 2), hp=200, lp=7000, head=-22, max_s=0.35),
    "hero/thorns_grow": singles("hero/thorns_grow", (1, 4, 5), hp=100, lp=7000, head=-22),
    "hero/bloom": [lambda n=n, k=k: mix((0, 0, layer("hero/bloom", n, hp=50)), (0, -6, layer("hero/thorns_grow", k, hp=300, lp=6000, head=-14)))
                   for n, k in ((3, 4), (1, 5))],
    "hero/nails": singles("hero/nails", (2, 4), hp=200, lp=8000, head=-22),
    "hero/spark": [lambda n=n: mix((0, 0, layer("hero/spark", 1, hp=300)), (0.06, 0, layer("world/fire_start", n, hp=80, max_s=0.5))) for n in (2, 1)],
    "hero/heal": [lambda: cut(mix((0, -3, choir(1)), (0.0, -2, note(D5)), (0.12, -4, note(A5))), 1.3, 0.7)],
    "hero/boost": [lambda: cut(mix((0, 0, note(D4)), (0.07, -1, note(A5 / 2)), (0.14, -2, note(D5)), (0, -8, layer("hero/after_blow", 2, hp=150, lp=3000))), 0.8, 0.35)],
    "hero/cool": [lambda: cut(mix((0, 0, note(A5)), (0.07, 0, note(D6))), 0.35, 0.2)],
    "world/gust_warn": singles("world/gust_warn", (1, 2), hp=80, level=0.5, head=-24, fade=0.15),
    "world/gust": singles("world/gust", (2, 4), hp=60, head=-20, fade=0.2),
    "world/fire_start": singles("world/fire_start", (1, 2, 3), hp=60, head=-22),
    "world/smith": singles("world/smith", (1, 4), hp=100, lp=9000),
    "world/stash": singles("world/stash", (2,), hp=60, head=-24),
    "world/gold_spent": singles("world/gold_spent", (2, 4), lp=6500, head=-22),
    "world/waypoint": [lambda: cut(mix((0, 0, table(3, 0.8)), (0.1, -2, hum(D4, 2.6, 0.5, 1.2)), (0.25, -6, rim(A5 / 2, 2.4, 0.5, 1.2)), (0.12, -2, note(D5)), (0.45, -3, note(A5)), (0.45, -8, layer("bowl/src_cup", 2, hp=150)), (0.1, -5, choir(2))), 3.0, 1.3)],
    "world/travel": [lambda: cut(mix((0, 0, layer("world/travel_src", 2, hp=70)), (0.05, -3, choir(2)), (0.2, -5, hum(D4, 2.3, 0.7, 1.2)), (0.1, -5, layer("bowl/src_cloth", 2, hp=90, head=-20))), 2.8, 1.4)],
    "bowl/splash": singles("bowl/src_splash", (1, 4, 5, 6, 8, 9), hp=150, lp=7500, head=-16, max_s=0.3),
    "bowl/again": [lambda a=a: dsp.hall(dsp.lowpass(pour(*a), 1100), 0.6, 0.4) for a in ((3, 7, 4, 3), (5, 4, 2, 1))],
    "ui/learn": [lambda: cut(mix((0, -4, layer("ui/learn_src", 3, hp=150, max_s=0.5)), (0.08, 0, note(D5)), (0.2, 0, note(A5)), (0.2, -8, layer("bowl/src_cup", 2, hp=200))), 0.8, 0.4)],
    "ui/forget": singles("ui/forget", (2,), hp=150, lp=7000, max_s=0.6),
    "ui/move": singles("ui/move", (1, 3), max_s=0.08, hp=200, lp=6000),
    "ui/confirm": [lambda: cut(mix((0, 0, layer("bowl/src_spoon", 6, hp=180, lp=6000)), (0.012, -6, layer("bowl/src_cup", 2, hp=250, lp=6000, max_s=0.15))), 0.2, 0.08)],
    "ui/back": singles("ui/back", (6,), hp=80, max_s=0.2),
    "ui/bag_open": singles("ui/bag_open", (2,), hp=120, head=-26),
    "ui/bag_close": singles("ui/bag_close", (2,), hp=100),
    "ui/equip": singles("ui/equip", (1, 2), hp=80, max_s=0.4),
    "ui/error": singles("ui/error", (2,), hp=80, max_s=0.25),
    # What wardens wear, by the thing itself: each at most once a second or so, and quiet.
    "relic/scale": singles("relic/scale", (1, 3, 4), hp=400, lp=8000, max_s=0.7),
    "relic/quill": singles("relic/quill", (1, 2, 4, 6), hp=300, lp=8000, head=-22, max_s=0.35),
    "relic/fruit": [lambda n=n, k=k: mix((0, 0, layer("relic/fruit", n, hp=60)), (0.02, -6, layer("windfall/hurt", k, hp=300, lp=6000))) for n, k in ((1, 2), (2, 4), (4, 6))],
    "relic/button": [lambda n=n: mix((0, 0, layer("relic/button", n, hp=100)), (0.14, -8, note(D5))) for n in (1, 4)],
    "relic/ember": [lambda n=n, k=k: mix((0, 0, layer("relic/ember", n, hp=200, head=-22)), (0.04, -5, layer("stookling/flare", k, hp=300, lp=6000, max_s=0.5))) for n, k in ((1, 2), (2, 4), (4, 2))],
    "relic/gust": [lambda n=n, k=k: mix((0, -6, layer("relic/gust", n, hp=500, lp=6000, head=-20, max_s=0.35)), (0.06, 0, layer("world/gust", k, hp=150, lp=4500, head=-12, max_s=0.6))) for n, k in ((2, 1), (4, 2), (5, 1))],
    "relic/stove": [lambda n=n, k=k: mix((0, 0, layer("relic/stove", n, hp=80, head=-20)), (0.08, -5, layer("world/fire_start", k, hp=70, max_s=0.7))) for n, k in ((2, 1), (3, 2))],
    "relic/straw_man": singles("relic/straw_man", (2, 3), hp=70),
    "relic/bellows": [lambda n=n, k=k: mix((0, -5, layer("relic/bellows", n, hp=80, max_s=0.4)), (0.03, 0, layer("world/gust", k, hp=100, lp=2500, head=-14, max_s=0.8))) for n, k in ((1, 2), (3, 1), (5, 2))],
    "relic/chaff": singles("relic/chaff", (1, 2, 3, 5), hp=300, lp=8000, head=-24),
    "windfall/telegraph": singles("windfall/telegraph", (1, 4, 6), hp=200, lp=5000, head=-22, level=0.3, max_s=0.5),
    "windfall/hurt": singles("windfall/hurt", (1, 2, 4, 3), hp=100, lp=6000, max_s=0.25),
    "windfall/wasps_out": singles("windfall/wasps_out", (1, 2, 4), hp=200, lp=7000),
    # One wasp close by: a slice of the swarm, higher, that breaks off.
    "windfall/sting": [lambda n=n, a=a, r=r: dsp.fades(dsp.speed(layer("windfall/wasps_out", n, hp=500, lp=7000)[int(a * SR):int((a + 0.42) * SR)], r), 0.08, 0.02) for n, a, r in ((1, 0.05, 1.5), (2, 0.2, 1.7), (4, 0.1, 1.4))],
    "windfall/wasps_gone": [lambda n=n, a=a: (lambda x: x * np.linspace(1, 0.02, len(x)) ** 1.5)(dsp.speed(layer("windfall/wasps_out", n, hp=400, lp=3500), a)) for n, a in ((2, 0.8), (1, 0.62))],
    "nest_root/idle": singles("nest_root/idle", (1, 2, 3), hp=120, lp=5000),
    "nest_root/telegraph": singles("nest_root/telegraph", (1, 2, 4), hp=900, lp=8000, head=-20, level=0.4, max_s=0.55),
    "nest_root/attack": [lambda n=n, k=k: mix((0, 0, layer("nest_root/attack", n, hp=45, head=-20)), (0, -4, layer("nest_root/grow", k, hp=200, head=-10, max_s=0.6))) for n, k in ((2, 1), (3, 2), (4, 3))],
    "nest_root/hurt": [lambda n=n, k=k: mix((0, 0, layer("nest_root/hurt", n, hp=70, max_s=0.3)), (0, -3, layer("hero/hit_wood", k, hp=120))) for n, k in ((3, 1), (7, 3), (6, 6), (4, 7), (2, 9))],
    "nest_root/death": singles("nest_root/death", (1, 2, 4), hp=60, lp=9000),
    "nest_root/grow": singles("nest_root/grow", (1, 3), hp=60, lp=8000, level=0.3),
    "mother_rook/roots": [lambda n=n, k=k: mix((0, 0, layer("mother_rook/roots", n, hp=45)), (0.25, -4, layer("nest_root/grow", k, hp=80, head=-14)), (0.1, -5, layer("nest_root/attack", 3, hp=45))) for n, k in ((1, 1), (3, 3))],
    "mother_rook/fall": [lambda: mix((0, -3, layer("nest_root/death", 2, hp=60)), (0.35, 0, layer("mother_rook/fall", 1, hp=45)), (0.9, -4, layer("mother_rook/branches", 2, hp=80)), (1.5, -1, norm(dsp.speed(take("mother_rook/fall", 3, hp=45), 0.8))), (1.55, -3, giant("mother_rook/telegraph", 2, 0.6)))],
    "mother_rook/rise": [lambda n=n: mix((0, 0, layer("mother_rook/rise", n, hp=50)), (0, -4, layer("mother_rook/wing", 2, hp=120, head=-18))) for n in (1, 2)],
    "mother_rook/send_warn": [lambda n=n: cut(giant("mother_rook/send_warn", n, 0.55), 0.95, 0.2) for n in (1, 4)],
    "mother_rook/send": singles("mother_rook/send", (1, 2), hp=200, lp=7000, head=-20),
    "mother_rook/flap": singles("mother_rook/flap", (1, 3, 4), hp=60, head=-24),
    "the_reeve/collection_warn": singles("the_reeve/collection_warn", (1,), hp=300, lp=7000, level=0.3),
    "the_reeve/collection": [lambda: cut(mix((0, 0, layer("the_reeve/src_tip", 1, hp=90, lp=7000, head=-16)), (0, -1, table(3, 0.55)), (0.1, -3, hum(CS4, 2.1, 0.35, 1.0, -7)), (0.05, -6, layer("the_reeve/full", 2, hp=300, lp=5000, max_s=0.5)), (0.3, -7, layer("the_reeve/tithe", 2, hp=300, lp=7000))), 2.3, 0.8)],
    "the_reeve/summon": [lambda a=a, b=b: mix((0, 0, layer("the_reeve/summon", a, hp=60)), (0.42, -1, layer("the_reeve/attack", b, hp=120, max_s=0.4)), (0.70, 0, layer("the_reeve/attack", b, hp=120, max_s=0.5))) for a, b in ((1, 1), (2, 3))],
    "the_reeve/full": singles("the_reeve/full", (3,), hp=100, lp=8000),
    "the_reeve/sway": [lambda n=n, k=k: mix((0, -4, layer("the_reeve/sway", n, hp=150)), (0.25, -3, layer("the_reeve/idle", k, hp=400, lp=7000))) for n, k in ((2, 1), (3, 2), (4, 3))],
    "old_harrow/gather": [lambda: dsp.speed(take("old_harrow/gather", 2, hp=150, lp=8000, level=0.5), 0.8)],
    "old_harrow/gather_warn": [lambda: giant("old_harrow/gather_warn", 1, 0.8)],
    "old_harrow/blaze": [lambda n=n, k=k: mix((0, 0, layer("old_harrow/blaze", n, hp=50)), (0, -4, layer("relic/straw_man", k, hp=200))) for n, k in ((1, 2), (3, 3))],
    "wheelbearer/summons": [lambda: mix((0, 0, layer("wheelbearer/summons", 1, hp=45, level=0.3)), (1.35, 0, layer("wheelbearer/slam", 3, hp=35)))],
    "wheelbearer/skulls": singles("wheelbearer/skulls", (1, 4), hp=90, lp=8000),
    "wheelbearer/quake": [lambda n=n, k=k: mix((0, 0, layer("wheelbearer/quake", n, hp=38)), (0.12, -5, layer("thing/stone_land", k, hp=100)), (0.4, -9, layer("thing/stone_land", 5, hp=200))) for n, k in ((1, 2), (3, 4))],
    "thing/beam_crack": singles("thing/beam_crack", (1, 2, 3, 5), hp=80, lp=9000),
    "thing/beam_land": singles("thing/beam_land", (1, 2, 4, 5), hp=45, head=-24),
    "thing/stone_loose": singles("thing/stone_loose", (2, 3, 4), hp=120, lp=6000),
    "thing/stone_land": singles("thing/stone_land", (1, 2, 4, 5), hp=50, head=-24),
    "thing/pot_break": singles("thing/pot_break", (2, 3, 4, 5, 7), hp=90),
    "thing/hurdle_shut": singles("thing/hurdle_shut", (3,), hp=100),
    "thing/hurdle_rattle": singles("thing/hurdle_rattle", (2, 3), hp=120),
    "thing/hurdle_open": singles("thing/hurdle_open", (3,), hp=100),
    "thing/take": singles("thing/take", (1, 2), hp=70),
    "thing/put": singles("thing/put", (1, 3), hp=60),
    "world/shrine_light": [lambda n=n, k=k: mix((0, 0, layer("world/shrine_light", n, hp=80, level=0.3)), (0.05, -7, note(D5)), (0.3, -8, note(A5)), (0.0, -6, layer("world/candle", k, hp=150))) for n, k in ((1, 2), (3, 3))],
    "world/fire_wall_surge": singles("world/fire_wall_surge", (1, 2, 4), hp=45, head=-26),
    "world/fire_out": [lambda n=n: dsp.trim(norm(take("world/fire_out", n, hp=300, lp=7000)), -26, -34) for n in (1, 3)],
    "people/tree_call": singles("people/tree_call", (1, 2, 3), hp=120),
    "people/tree_down": singles("people/tree_down", (4,), hp=80),
    "people/tree_shake": singles("people/tree_shake", (1, 3), hp=150, lp=8000),
    "ui/trade_ask": singles("ui/trade_ask", (1,), hp=120),
    "ui/trade_open": singles("ui/trade_open", (2,), hp=100),
    "ui/trade_lay": singles("ui/trade_lay", (2, 4, 5), hp=100),
    "ui/trade_off": singles("ui/trade_off", (2,), hp=80),
    "ui/trade_agree": [lambda: mix((0, 0, layer("ui/src_shake", 3, hp=120)), (0.02, -5, note(A5 / 2)))],
    "ui/trade_done": [lambda: cut(mix((0, 0, layer("ui/src_shake", 4, hp=120, max_s=0.3)), (0.08, -3, layer("world/gold", 2, hp=300, lp=7500)), (0.1, -4, note(D5)), (0.24, -4, note(A5))), 1.2, 0.5)],
    "hero/hit_straw": singles("hero/hit_straw", (1, 2, 3, 4, 7, 8), hp=120, lp=8000, head=-18, max_s=0.26),
    "hero/hit_wood": singles("hero/hit_wood", (1, 2, 3, 6, 7, 8), hp=90),
    "hero/hit_cloth": singles("hero/hit_cloth", (1, 3, 4, 6, 8), hp=100, lp=7000, head=-24, max_s=0.28),
    "step/cup_1": [lambda: cut(mix((0, -4, layer("bowl/src_cloth", 3, hp=90, head=-20)), (0.1, -4, layer("bowl/src_cup", 4, hp=120)), (0.7, 0, slow("bowl/src_table", 1, 0.55, 1800, hp=45, head=-16)), (0.75, -6, norm(dsp.lowpass(cups(1, 5, -3, 2), 2500))),
                                       (0.6, 0, hum(D3, 3.6, 0.9, 1.8, -5)), (0.9, -7, choir(1)), (0.7, -9, note(D4))), 4.5, 1.8)],
    "step/cup_2": [lambda: cut(mix((0, -5, layer("hero/hit_straw", 4, hp=200, lp=6000)), (0.1, -4, layer("bowl/src_cup", 2, hp=120)), (0.7, 0, slow("bowl/src_table", 2, 0.6, 1800, hp=45, head=-16)), (0.75, -6, norm(dsp.lowpass(cups(3, 6, -2, 4), 2500))),
                                       (0.6, 0, hum(A5 / 4, 3.6, 0.9, 1.8, -3)), (0.7, -6, note(A5 / 2)), (0.9, -8, layer("bowl/src_breath", 2, hp=90, lp=4000, head=-26))), 4.5, 1.8)],
    "step/two_tables": [lambda: far_tables((0, D3, 4500), (3.0, A5 / 4, 3500), (6.0, D3, 2500))],
    # Slice 5 of docs/HUNGER.md: the bowl, the flask, what breaks, and the five skills that had borrowed theirs.
    "bowl/pour_friend": [lambda a=a: dsp.hall(dsp.lowpass(cut(mix((0, 0, layer("bowl/src_pour", a[0], hp=150, head=-14)), (0, -2, slow("bowl/src_pour", a[1], 0.7, 4000, hp=120, head=-14)), (0.05, -3, layer("bowl/src_wave", a[2], hp=90, lp=2500, head=-18))), 0.9, 0.35), 4200), 0.7, 0.5)
                             for a in ((4, 2, 4), (6, 3, 2), (1, 7, 4))],
    "bowl/point": [lambda: cut(mix((0, 0, layer("bowl/src_spoon", 1, hp=250)), (0, -1, knock(1, D5, 0.06)), (0.13, 0, norm(dsp.speed(layer("bowl/src_spoon", 3, hp=250), 1.3))), (0.13, 0, knock(5, A5, 0.07))), 0.5, 0.2)],
    "ui/skill_learned": [lambda: cut(mix((0, -3, layer("bowl/src_cloth", 2, hp=150, lp=6000, head=-16, max_s=0.5)), (0.10, 0, note(D4)), (0.22, 0, note(D5)), (0.34, 0, note(A5)), (0.34, -8, cups(-2, -4)), (0.25, -9, rim(D5, 0.8, 0.2, 0.4))), 1.2, 0.5)],
    "hero/flask_drink": [lambda n=n, g=g: cut(mix((0, 0, layer("hero/flask_drink", n, hp=90, lp=7000, head=-16, max_s=0.25)), (0.16, -1, norm(dsp.speed(layer("hero/flask_drink", g, hp=90, lp=6000, head=-16, max_s=0.2), 0.9))), (0.34, -2, norm(dsp.speed(layer("hero/flask_drink", g, hp=90, lp=6000, head=-16, max_s=0.2), 1.05))), (0.5, -8, layer("gaunt/src_breath", 1, hp=500, lp=4000, max_s=0.2))), 0.7, 0.12) for n, g in ((2, 5), (4, 6), (1, 3))],
    "hero/flask_filled": [lambda n=n: cut(mix((0, 0, layer("break/sip", 3, hp=90, lp=6000)), (0.12, 0, layer("hero/flask_filled", n, hp=90, lp=6000, head=-18)), (0.16, -5, note(D4)), (0.24, -6, note(A5 / 2))), 0.7, 0.35) for n in (1, 4)],
    "hero/flask_empty": singles("hero/flask_empty", (1, 3, 5), hp=110, lp=8000, head=-20, max_s=0.4),
    "break/crate": [lambda n=n, k=k: cut(mix((0, 0, layer("break/crate", n, hp=80, head=-18)), (0.02, -5, layer("break/hurdle", k, hp=300, lp=7000)), (0.17, -7, layer("break/creak", k, hp=150, lp=6000)), (0.02, -7, layer("thing/post", 1 + k % 2, hp=80, max_s=0.2))), 0.55, 0.2) for n, k in ((2, 1), (3, 2), (4, 5), (6, 3))],
    "break/table": [lambda n=n, k=k: cut(mix((0, 0, layer("break/table", n, hp=60, head=-18)), (0.03, -3, table(k))), 0.7, 0.25) for n, k in ((1, 2), (2, 3), (5, 1))],
    "break/hurdle": [lambda n=n, k=k: cut(mix((0, 0, layer("break/hurdle", n, hp=200, lp=8000, head=-18)), (0.05, -4, layer("break/hurdle", k, hp=200, lp=6500, head=-18)), (0, -3, layer("hero/hit_wood", n, hp=100, max_s=0.25))), 0.45, 0.2) for n, k in ((1, 2), (3, 5), (2, 4))],
    "break/sack": singles("break/sack", (1, 3, 5), hp=90, lp=8000, head=-20, max_s=0.7),
    "break/shrub": singles("break/shrub", (1, 3, 4), hp=150, lp=8500, head=-20, max_s=0.35),
    "break/stone": singles("break/stone", (2, 3, 4), hp=60, head=-18, max_s=0.7),
    "break/heavy": [lambda n=n, k=k: cut(mix((0, -2, layer("break/heavy", n, hp=50, head=-22)), (0.3, 0, layer("break/crate", k, hp=70, head=-18)), (0.3, 0, table(1 + k % 5, 0.75)), (0.42, -5, layer("break/hurdle", 1 + k % 3, hp=250, lp=6000)), (0.62, -7, layer("break/creak", k, hp=120, lp=5000))), 1.05, 0.3) for n, k in ((2, 2), (4, 3), (1, 6))],
    "break/creak": singles("break/creak", (1, 3, 4, 5), hp=100, lp=7000, head=-20, max_s=0.4),
    "break/oil": [lambda n=n, k=k: cut(mix((0, 0, layer("thing/pot_break", k, hp=120, max_s=0.4)), (0, -3, layer("break/oil", n, hp=80, head=-18)), (0.06, -1, layer("world/fire_start", 1 + n % 3, hp=60, max_s=0.7))), 0.8, 0.3) for n, k in ((3, 2), (4, 4), (5, 5))],
    "break/candles": [lambda n=n, k=k: cut(mix((0, 0, damp(layer("hero/hit_iron", n, hp=120, lp=3000), 0.05)), (0.02, -2, layer("break/candles", k, hp=200, lp=7000)), (0.08, -3, layer("break/creak", n, hp=150, lp=3000)), (0.2, -6, layer("world/fire_out", 1, hp=500, lp=7000, max_s=0.4))), 0.65, 0.25) for n, k in ((1, 1), (4, 3))],
    "break/sip": singles("break/sip", (1, 3, 4), hp=100, lp=7000, head=-22, max_s=0.35),
    "skill/lid_up": singles("skill/lid_up", (1, 2, 4, 5), hp=80, lp=6000, head=-20, max_s=0.26),
    "skill/lid_catch": singles("skill/lid_catch", (1, 2, 4, 6), hp=60, lp=6500, head=-18, max_s=0.3),
    "skill/sheet_out": [lambda n=n, k=k: cut(mix((0, 0, layer("skill/sheet_out", n, hp=90, head=-20)), (0, -6, layer("skill/sheet_pull", k, hp=600, lp=5000, head=-20))), 0.42, 0.15) for n, k in ((1, 2), (3, 4), (5, 5))],
    "skill/sheet_pull": singles("skill/sheet_pull", (1, 2, 3, 4), hp=120, lp=7000, head=-20, max_s=0.5),
    "skill/candle_set": [lambda n=n, k=k: cut(mix((0, 0, layer("skill/candle_set", n, hp=80, lp=5000, head=-16, max_s=0.25)), (0.1, -2, layer("world/candle", k, hp=150, lp=7000, max_s=0.4))), 0.55, 0.2) for n, k in ((2, 2), (4, 3), (5, 2))],
    "skill/candle_leap": singles("skill/candle_leap", (2, 3, 5, 7), hp=160, lp=5000, head=-20, max_s=0.25),
    "skill/salt": singles("skill/salt", (2, 4, 6, 7, 8), hp=400, lp=9000, head=-12, max_s=0.17, fade=0.05),
    "skill/ribbon_tie": singles("skill/ribbon_tie", (2, 3, 4), hp=110, lp=7000, head=-20, max_s=0.35),
    "skill/ribbon_burst": [lambda n=n, k=k: cut(mix((0, 0, layer("skill/ribbon_burst", n, hp=110, lp=8000, head=-18)), (0.02, 0, layer("skill/sheet_pull", k, hp=500, lp=7000, head=-10, max_s=0.25)), (0.02, -3, layer("hero/burst", 1 + n, hp=60, lp=2500, max_s=0.3))), 0.45, 0.2) for n, k in ((1, 1), (4, 3), (3, 2))],
    "skill/earth_heaves": [lambda n=n, k=k: cut(mix((0, 0, layer("skill/earth_heaves", n, hp=45, lp=7000, head=-18)), (0, -2, table(k, 0.7))), 0.75, 0.3) for n, k in ((1, 1), (2, 3), (4, 5))],
}
# Loops whose length is exact, made by hand: name -> sound. They repeat without a gap from any start.
# More variants of what is heard most: takes chosen by measurement (colour near that of the first variants, attack, length).
MORE = {
    "chorister/hurt": singles("chorister/hurt", (4,), hp=200, max_s=0.4),
    "old_harrow/idle": singles("old_harrow/idle", (4, 6, 7,), hp=60, head=-24),
    "old_harrow/hurt": singles("old_harrow/hurt", (1, 6, 7,), hp=70, max_s=0.5),
    "old_harrow/attack": singles("old_harrow/attack", (4, 5,), hp=50, lp=8000, head=-20),
    "wheelbearer/sweep": singles("wheelbearer/sweep", (7, 8,), hp=45, head=-22),
    "wheelbearer/slam": singles("wheelbearer/slam", (2, 4,), hp=35),
    "wheelbearer/windup": singles("wheelbearer/windup", (4, 6,), head=-20, level=0.4, lp=1500, max_s=0.55),
    "wheelbearer/stagger": singles("wheelbearer/stagger", (3,), hp=45, head=-24),
    "world/fire_start": singles("world/fire_start", (5, 7,), hp=60, head=-22),
    "world/pickup": singles("world/pickup", (3, 6,), hp=100, max_s=0.3),
    "world/gold": singles("world/gold", (7, 11,), head=-22, lp=6500, max_s=0.4),
    "stookling/flare": singles("stookling/flare", (3, 6,)),
    "hero/nails": singles("hero/nails", (3, 7,), hp=200, lp=8000, head=-22),
    "hero/thorns_grow": singles("hero/thorns_grow", (3, 6,), hp=100, lp=7000, head=-22),
    "hero/step_earth": singles("hero/step_earth", (2, 8, 10, 11,), hp=90, head=-22, max_s=0.25),
    "hero/step_grass": singles("hero/step_grass", (3, 4, 9, 10,), hp=120, lp=6000, head=-20, max_s=0.28),
    "hero/step_wet_stone": singles("hero/step_wet_stone", (5, 12, 15,), max_s=0.3, hp=90),
    "hero/hit_flesh": singles("hero/hit_flesh", (11, 12, 14, 17,), max_s=0.28),
    "hero/hit_bone": singles("hero/hit_bone", (6, 10, 11,), head=-22, max_s=0.3, lp=9000),
    "hero/hit_iron": singles("hero/hit_iron", (3, 9, 12,), max_s=0.5),
    "hero/blade_1": singles("hero/blade_1", (9, 12,), hp=180),
    "hero/blade_2": singles("hero/blade_2", (3, 10,), hp=140),
    "hero/blade_3": singles("hero/blade_3", (1, 5,), hp=100),
    "hero/swing_heavy": singles("hero/swing_heavy", (8, 9,), hp=70, head=-26),
    "hero/crit": singles("hero/crit", (2, 10,)),
    "hero/dodge": singles("hero/dodge", (3, 11,), hp=90),
    "hero/cloak": singles("hero/cloak", (2, 8,), hp=120),
    "hero/burst": singles("hero/burst", (1, 8,), hp=60, lp=6000, head=-20, max_s=0.4),
    "hero/proj_shoot": singles("hero/proj_shoot", (4, 9,), hp=80, head=-24),
    "hero/proj_impact": singles("hero/proj_impact", (8, 9,), head=-20),
    "gaunt/idle": singles("gaunt/idle", (3, 4, 5,), hp=90, level=0.4),
    "gaunt/hurt": singles("gaunt/hurt", (8, 9, 11,), head=-24),
    "gaunt/attack": singles("gaunt/attack", (5, 10,), head=-24),
    "gaunt/death": singles("gaunt/death", (4, 5,)),
    "mourner/idle": singles("mourner/idle", (2, 5, 7,), hp=120),
    "mourner/hurt": singles("mourner/hurt", (6, 10,), hp=150, head=-24),
    "mourner/attack": singles("mourner/attack", (5, 10,), hp=250, head=-18),
    "mourner/telegraph": singles("mourner/telegraph", (8,), hp=700, head=-18, level=0.5, max_s=0.45),
    "penitent/idle": singles("penitent/idle", (4, 5, 6,), lp=6000),
    "penitent/hurt": singles("penitent/hurt", (7, 9, 10,), head=-24),
    "penitent/attack": singles("penitent/attack", (8, 10,), head=-22),
    "penitent/death": singles("penitent/death", (5, 6,), head=-22, lp=9000),
    "pallbearer/idle": singles("pallbearer/idle", (2, 4, 7,), hp=70, head=-26),
    "pallbearer/hurt": singles("pallbearer/hurt", (3, 7,), hp=80, head=-12, max_s=0.4),
    "pallbearer/attack": singles("pallbearer/attack", (5, 7,), hp=45, max_s=0.5),
    "pallbearer/death": singles("pallbearer/death", (5, 6,), hp=50),
    "candler/hurt": singles("candler/hurt", (1, 7, 8,), hp=150, head=-24, max_s=0.45),
    "candler/attack": singles("candler/attack", (1, 2, 7,), hp=120, head=-20),
    "candler/death": singles("candler/death", (5, 6,), hp=100, lp=8000, max_s=1.2),
    "stookling/idle": singles("stookling/idle", (3, 5,), hp=500, lp=7000, head=-22, max_s=0.6),
    "stookling/hurt": singles("stookling/hurt", (5, 7, 8,), hp=300, lp=6000, head=-22, max_s=0.25),
    "stookling/attack": singles("stookling/attack", (5, 7,), hp=300, lp=7000, head=-22, max_s=0.2),
    "stookling/telegraph": singles("stookling/telegraph", (7,), hp=1500, head=-18, max_s=0.3),
    "hurdle_ram/idle": singles("hurdle_ram/idle", (4, 7,), hp=80, head=-24),
    "hurdle_ram/hurt": singles("hurdle_ram/hurt", (2, 5, 6,), lp=7000, head=-22, max_s=0.35),
    "hurdle_ram/attack": singles("hurdle_ram/attack", (5, 6,), hp=50, max_s=0.35),
    "hurdle_ram/death": singles("hurdle_ram/death", (4, 6,), lp=7000, head=-24),
    "hurdle_ram/telegraph": singles("hurdle_ram/telegraph", (7,), hp=80, lp=1300, head=-18, max_s=0.55),
    "gleaner/idle": singles("gleaner/idle", (2, 4, 6,), hp=70),
    "gleaner/hurt": singles("gleaner/hurt", (6, 7, 8,), hp=150, head=-24, max_s=0.4),
    "gleaner/attack": singles("gleaner/attack", (5, 6,), hp=90, lp=8000, head=-18),
    "pressman/idle": singles("pressman/idle", (1, 5, 6,), hp=60),
    "pressman/hurt": singles("pressman/hurt", (4, 7, 8,), hp=80, lp=7000, max_s=0.45),
    "pressman/attack": singles("pressman/attack", (2, 5,), hp=60, head=-24, max_s=0.5),
    "pressman/death": singles("pressman/death", (4, 5,), hp=60),
    "pressman/telegraph": singles("pressman/telegraph", (2,), hp=70, lp=1100, head=-16, level=0.6, max_s=0.55),
    "rookwife/idle": singles("rookwife/idle", (4, 5, 6,), hp=200, lp=7000),
    "rookwife/hurt": singles("rookwife/hurt", (6, 7,), hp=200, head=-24, max_s=0.45),
    "rookwife/attack": singles("rookwife/attack", (3, 5,), hp=400, lp=7500, head=-20, max_s=0.4),
    "rookwife/death": singles("rookwife/death", (6,), hp=150, head=-24),
    "rookwife/telegraph": singles("rookwife/telegraph", (1,), hp=500, head=-14, level=0.4, max_s=0.4),
    "rook/hurt": singles("rook/hurt", (2, 4, 5,), hp=400, lp=7000, head=-22, max_s=0.25),
    "rook/attack": singles("rook/attack", (4, 6,), hp=350, head=-22, max_s=0.35),
    "rook/death": singles("rook/death", (3,), hp=200, head=-24),
    "tatterjack/idle": singles("tatterjack/idle", (1, 4, 7,), hp=120, head=-24),
    "tatterjack/hurt": singles("tatterjack/hurt", (4, 6, 7,), hp=100, lp=7000, max_s=0.3),
    "tatterjack/attack": singles("tatterjack/attack", (7,), hp=120, lp=8500, head=-20),
    "tatterjack/death": singles("tatterjack/death", (4, 5,), hp=80, lp=9000),
    "novice/idle": singles("novice/idle", (3, 4,), hp=120),
    "novice/telegraph": singles("novice/telegraph", (5,), hp=150, head=-18, max_s=0.4),
    "delver/idle": singles("delver/idle", (3, 4, 5,), hp=100, lp=6000),
    "delver/hurt": singles("delver/hurt", (4, 6, 7,), hp=100, lp=7000, max_s=0.4),
    "delver/attack": singles("delver/attack", (3,), hp=70, lp=7000, max_s=0.4),
    "delver/death": singles("delver/death", (3, 4,), hp=70, lp=7500, head=-24),
    "delver/telegraph": singles("delver/telegraph", (3,), hp=1200, lp=6000, head=-14, level=0.4, max_s=0.5),
    "scrivener/idle": singles("scrivener/idle", (3, 4, 6,), hp=250, lp=6500),
    "scrivener/hurt": singles("scrivener/hurt", (5, 6, 8,), hp=250, lp=6500, max_s=0.3),
    "scrivener/attack": singles("scrivener/attack", (4, 5, 6,), hp=80),
    "scrivener/death": singles("scrivener/death", (3, 5,), hp=150, lp=7000, level=0.3),
    "scrivener/telegraph": singles("scrivener/telegraph", (1,), hp=1500, lp=6000, head=-16, level=0.4, max_s=0.5),
    "thurifer/idle": singles("thurifer/idle", (3, 5, 6,), hp=120),
    "thurifer/hurt": singles("thurifer/hurt", (6, 7, 8,), hp=100, head=-12, max_s=0.35),
    "thurifer/attack": singles("thurifer/attack", (3, 5, 6,), hp=60, lp=8000),
    "thurifer/death": singles("thurifer/death", (3, 5,), hp=60),
    "thurifer/telegraph": singles("thurifer/telegraph", (6,), hp=3000, head=-16, max_s=0.5),
    "drover/idle": singles("drover/idle", (3, 5, 6,), hp=80, lp=6000),
    "drover/hurt": singles("drover/hurt", (5, 7, 8,), hp=120, lp=6000, max_s=0.35),
    "drover/attack": singles("drover/attack", (3, 6,), hp=80, head=-22),
    "drover/death": [lambda n=n: norm(dsp.lowpass(unring(take("drover/death", n, hp=70, lp=7000), 0.6, 2500), 3800)) for n in (3, 4)],
    "strawbeast/hurt": singles("strawbeast/hurt", (2, 4, 5, 7,), hp=120, lp=5000, max_s=0.35),
    "strawbeast/attack": singles("strawbeast/attack", (5, 6, 7,), hp=50, level=0.4),
    "strawbeast/telegraph": singles("strawbeast/telegraph", (3, 6,), hp=70, lp=5000, head=-14),
    "weathercock/idle": singles("weathercock/idle", (4, 5,), hp=250, lp=6500),
    "weathercock/hurt": singles("weathercock/hurt", (5, 7, 8,), hp=150, lp=7500, max_s=0.45),
    "weathercock/attack": singles("weathercock/attack", (5, 6,)),
    "weathercock/death": singles("weathercock/death", (4, 6,), hp=80, lp=8000),
    "weathercock/telegraph": singles("weathercock/telegraph", (6,), hp=700, lp=4500, head=-16, max_s=0.45),
    "toper/hurt": singles("toper/hurt", (6, 7, 8,), hp=90, head=-24, max_s=0.4),
    "toper/attack": singles("toper/attack", (2, 5, 6,), hp=150, lp=4000, head=-20),
    "toper/death": singles("toper/death", (3, 5,), hp=80),
    "toper/telegraph": singles("toper/telegraph", (6,), hp=100, lp=3500, head=-16, level=0.4, max_s=0.52),
    "the_heap/idle": singles("the_heap/idle", (3, 5, 6,), hp=80),
    "the_heap/hurt": singles("the_heap/hurt", (6, 7, 8,), hp=100, lp=7000, max_s=0.4),
    "the_heap/attack": singles("the_heap/attack", (3, 5, 7,), hp=60),
    "the_heap/death": singles("the_heap/death", (4, 5, 6,)),
    "choirmaster/idle": singles("choirmaster/idle", (4,), hp=150, lp=6000, level=0.3),
    "choirmaster/hurt": singles("choirmaster/hurt", (6, 7, 8,), hp=180, head=-22, max_s=0.45),
    "choirmaster/attack": singles("choirmaster/attack", (3, 5, 6,), hp=120),
    "choirmaster/death": singles("choirmaster/death", (2, 5, 6,)),
    "choirmaster/telegraph": singles("choirmaster/telegraph", (6,)),
    "the_reeve/idle": singles("the_reeve/idle", (3, 5,), hp=300, lp=7000),
    "the_reeve/hurt": singles("the_reeve/hurt", (3, 5, 7,), hp=120, lp=7000, max_s=0.35),
    "the_reeve/attack": singles("the_reeve/attack", (2, 5, 6,), hp=80, lp=7500, head=-18),
    "the_reeve/death": singles("the_reeve/death", (4,)),
    "the_reeve/telegraph": singles("the_reeve/telegraph", (5,), hp=300, lp=6000, head=-18, max_s=0.5),
    "voice_a/hurt": voice("a", "hurt", (5, 0.06, 0.44), (7, 1.56, 1.88, 0.9), (7, 4.36, 4.73), (2, 2.50, 3.09), (5, 6.12, 6.38)),
    "voice_a/effort": voice("a", "effort", (6, 0.08, 0.50, 0.92), (6, 2.13, 2.39, 0.88), (6, 3.03, 3.33), (6, 5.44, 5.74), (7, 5.18, 5.51, 0.95)),
    "voice_a/dodge": voice("a", "dodge", (5, 2.74, 3.23), (6, 3.33, 3.71)),
    "voice_b/hurt": voice("b", "hurt", (7, 0.10, 0.65), (7, 3.15, 3.33)),
    "voice_b/effort": voice("b", "effort", (6, 1.91, 2.33), (6, 3.45, 3.69), (6, 4.89, 5.24, 0.95), (5, 5.18, 5.56), (4, 1.33, 1.86)),
    "people/jory": murmurs("jory", (4, 0.22, 0.97), (4, 2.50, 3.35, 0.95), (6, 0.14, 0.69), (6, 3.57, 3.79)),
    "people/tamsin": murmurs("tamsin", (3, 0.16, 0.89), (3, 1.70, 2.33, 0.9), (5, 0.12, 0.73)),
    "people/osk": murmurs("osk", (4, 0.17, 0.88), (4, 2.33, 3.15), (5, 0.27, 0.81, 0.7)),
    "people/maud": murmurs("maud", (3, 0.25, 0.92), (3, 4.69, 5.08), (5, 1.79, 2.61), (5, 4.57, 5.05)),
}
for _name, _more in MORE.items():
    RECIPES[_name] = RECIPES[_name] + _more

EXACT = {
    "chorister/note_1_loop": lambda: sung("d", 2, D4),
    "chorister/note_2_loop": lambda: sung("f", 3, 349.23),
    "chorister/note_3_loop": lambda: sung("a", 2, A5 / 2),
    "thurifer/swing_loop": lambda: turn(1.7, (0.85 - 0.95, 0, layer("thurifer/src_swing", 1, hp=250, lp=5000)), (0.55, 0, layer("hero/swing_heavy", 3, hp=80, head=-24)),
                                        (0.1, -13, layer("thurifer/src_swing", 3, hp=1000, lp=5000))),
}
# Loops made from the take of another one: name -> (source, speed, low-pass Hz).
DERIVED = {"windfall/wasps_loop": ("world/bees_loop", 1.45, 7000), "windfall/roll_loop": ("thing/barrel_loop", 1.7, 2500),
           "tidewife/swim_loop": ("world/current_loop", 0.55, 700), "house/gate_loop": ("world/rain_loop", 0.85, 650)}
# name: (take, from s, to s, crossfade s, high-pass Hz, dB above the mean level left to single peaks)
LOOPS = {
    "world/fire_wall_loop": (2, 0.0, 8.0, 1.0, 45, 11),
    "world/barn_burning_loop": (1, 0.0, 16.0, 2.0, 60, 11),
    "hero/area_linger": (2, 0.0, 6.0, 0.5, 50, 14),
    "wheelbearer/roll_loop": (3, 0.0, 6.0, 0.4, 40, 10),
    "world/rain_loop": (1, 0.0, 20.0, 1.5, 60, 12),
    "world/cloister_loop": (3, 0.0, 22.0, 2.0, 40, 12),
    "world/rowanfall_loop": (1, 0.0, 22.0, 2.0, 60, 12),
    "world/brook_loop": (1, 0.0, 12.0, 1.5, 80, 11),
    "world/wind_loop": (2, 0.0, 15.0, 2.0, 60, 12),
    "world/fire_loop": (1, 0.0, 10.0, 1.0, 60, 11),
    "old_harrow/burn_loop": (2, 0.0, 8.0, 1.0, 45, 11),
    "house/inn_two_loop": (1, 0.0, 12.0, 1.2, 120, 10),
    "house/inn_full_loop": (2, 0.0, 16.0, 1.5, 120, 10),
    "house/fiddle_loop": (2, 0.0, 14.0, 0.5, 200, 12),
    "world/drove_road_loop": (1, 0.0, 20.0, 2.0, 130, 11),
    "world/rowan_inn_loop": (1, 0.0, 16.0, 2.0, 130, 11),
    "thing/mill_loop": (1, 2.2, 8.0, 0.8, 60, 10),
    "thing/grind_loop": (1, 0.0, 8.0, 0.8, 50, 10),
    "world/orchards_loop": (1, 0.0, 18.0, 2.0, 120, 11),
    "world/rookery_loop": (1, 0.0, 18.0, 2.0, 120, 11),
    "world/tithe_barn_loop": (1, 0.0, 16.0, 2.0, 70, 11),
    "world/threshing_hill_loop": (1, 0.0, 16.0, 2.0, 90, 11),
    "world/root_cellar_loop": (1, 0.0, 12.0, 1.5, 80, 11),
    "windfall/wasps_loop": (1, 0.0, 6.0, 0.6, 250, 9),
    "windfall/roll_loop": (1, 0.0, 5.0, 0.5, 90, 10),
    "salt_saint/gaze_loop": (1, 0.0, 4.0, 0.5, 200, 10),
    "eel_father/wave_loop": (1, 0.0, 5.3, 0.8, 70, 10),
    "house/lamp_loop": (1, 0.0, 6.0, 0.7, 60, 10),
    "thing/wheel_loop": (1, 0.35, 2.89, 0.2, 200, 18),
    "world/flood_loop": (1, 0.0, 8.0, 1.0, 45, 10),
    "world/dunes_loop": (1, 0.0, 18.0, 2.0, 120, 11),
    "world/salt_pans_loop": (1, 0.0, 16.0, 2.0, 80, 11),
    "world/wreck_field_loop": (1, 0.0, 18.0, 2.0, 70, 11),
    "world/drowned_village_loop": (1, 0.0, 16.0, 2.0, 80, 11),
    "world/sea_wall_loop": (1, 0.0, 18.0, 2.0, 60, 11),
    "world/lightship_loop": (1, 0.0, 16.0, 2.0, 70, 16),
    "world/crypt_loop": (1, 0.0, 14.0, 2.0, 80, 11),
    "world/lane_loop": (1, 0.0, 18.0, 2.0, 60, 10),
    "world/kitchen_loop": (1, 0.0, 16.0, 2.0, 60, 11),
    "world/graveyard_loop": (1, 0.0, 18.0, 2.0, 60, 11),
    "world/scriptorium_loop": (1, 0.0, 13.0, 2.0, 60, 11),
    "world/undercroft_loop": (1, 5.0, 18.0, 2.0, 110, 11),
    "house/hearth_loop": (1, 0.0, 10.0, 1.0, 70, 11),
    "house/kettle_loop": (1, 0.0, 6.0, 0.8, 200, 10),
    "house/novices_loop": (1, 0.0, 14.0, 1.0, 120, 10),
    "house/gate_loop": (1, 0.5, 10.3, 1.5, 50, 12),
    "step/iron_loop": (1, 0.0, 5.0, 0.7, 300, 10),
    "step/lantern_loop": (1, 0.0, 6.0, 0.7, 100, 14),
    "thing/barrel_loop": (1, 0.0, 5.0, 0.6, 45, 10),
    "thing/lift_loop": (1, 0.0, 6.0, 0.7, 100, 16),
    "world/glasshouse_loop": (1, 0.0, 20.0, 2.0, 60, 10),
    "world/spores_loop": (2, 0.0, 6.0, 1.0, 200, 9),
    "world/bees_loop": (1, 0.0, 6.0, 0.8, 120, 9),
    "elite/candle_loop": (1, 0.0, 5.0, 0.6, 90, 10),
    "mother_vetch/hand_loop": (1, 0.0, 6.0, 0.7, 45, 10),
    "world/saltmere_loop": (1, 0.0, 18.0, 2.0, 60, 11),
    "world/tide_loop": (1, 0.0, 8.0, 1.2, 80, 11),
    "world/current_loop": (1, 0.0, 6.0, 0.8, 60, 10),
    "tidewife/swim_loop": (1, 0.0, 6.0, 1.0, 35, 10),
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
    ch = 2 if name.startswith("world/") or name == "house/gate_loop" else 1
    source, ratio, dull = DERIVED.get(name, (name, 1, 0))
    x = dsp.highpass(raw(source, n, ch), hp)[int(a * SR):int(b * SR)]
    if dull:
        x = dsp.lowpass(dsp.speed(x, ratio), dull)
    if name in ("wheelbearer/roll_loop", "world/wind_loop", "world/current_loop", "tidewife/swim_loop", "world/bees_loop", "mother_vetch/hand_loop",
                "world/undercroft_loop", "thing/barrel_loop", "world/rookery_loop",
                "eel_father/wave_loop", "world/crypt_loop", "world/wreck_field_loop", "world/dunes_loop", "salt_saint/gaze_loop"):  # its loudness wanders: even it out over half seconds
        w = int(0.5 * SR)
        p = x ** 2 if x.ndim == 1 else (x ** 2).mean(1)
        e = dsp.smooth(p, w)
        x = x * ((np.maximum(e, 0.1 * e.max()) / e.max()) ** -0.8).reshape((-1,) + (1,) * (x.ndim - 1))
    if name == "world/spores_loop":
        x = dsp.lowpass(x, 4500)
    k = int(xf * SR)
    t = np.linspace(0, np.pi / 2, k).reshape((-1,) + (1,) * (ch - 1))
    y = x[k:].copy()
    y[-k:] = y[-k:] * np.cos(t) + x[:k] * np.sin(t)
    return bed_level(y, peaks)


def bed_level(y, peaks):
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

    for name, spec in {**book["sounds"], **book.get("built", {})}.items():
        if (name not in RECIPES and name not in LOOPS and name not in EXACT) or not hit(name):
            continue
        for f in glob.glob(os.path.join(OUT, name + ".ogg")) + glob.glob(os.path.join(OUT, name + "_[0-9][0-9].ogg")):
            os.remove(f)
        used.clear()
        files, seconds = [], []
        if name in LOOPS:
            xs, q = [bed(name)], 4
        elif name in EXACT:
            xs, q = [bed_level(EXACT[name](), 12)], 6
        else:
            cat = name.split("/")[0]
            xs, q = [finish(f(), TARGET.get(name, TARGET[cat])) for f in RECIPES[name]], 5
        for i, x in enumerate(xs):
            rel = name + (f"_{i + 1:02d}" if len(xs) > 1 else "") + ".ogg"
            dsp.encode(x, os.path.join(OUT, rel), q)
            x = dsp.decode(os.path.join(OUT, rel))  # ffmpeg writes a very short file a few ms longer or shorter
            files.append("res://assets/audio/" + rel)
            seconds.append(round(len(x) / SR, 4))
        more = {"loop_start_s": 0.0, "loop_end_s": seconds[0]} if name in LOOPS or name in EXACT else {}
        if name in PITCH:
            more["pitch"] = PITCH[name]
        done[name] = entry(name, spec, files, seconds, set(used), **more)
        print(name, *seconds)
    for name, spec in book["music"].items():
        if not hit(name) :
            continue
        rel = name + ".ogg"
        info = build_track(name, spec, RAW, os.path.join(OUT, rel), TARGET["music"])
        done[name] = entry(name, spec, ["res://assets/audio/" + rel], [info.pop("seconds")], {name}, **info)
        print(name, done[name]["seconds"], info)
    sounds = {k: v for k, v in {**old.get("sounds", {}), **done}.items() if k in RECIPES or k in LOOPS or k in EXACT or k in book["music"]}
    for k, v in sounds.items():  # what it is for and how loud may change without mixing it anew
        spec = next(book[p][k] for p in ("sounds", "built", "music") if k in book[p])
        v["use"], v["volume_db"] = spec["use"], spec["volume_db"]
    parts = {n: book["sounds"][n]["prompt"] for n in sorted({p for v in sounds.values() for p in v.get("also_from", [])} & set(book["sounds"]))}
    man = {"version": 1, "licence": "Not MIT: see LICENSE-AUDIO.md", "source": "ElevenLabs", "key": "D minor",
           "auditioned": False, "sounds": dict(sorted(sounds.items())), "raw_material_prompts": parts}
    os.makedirs(OUT, exist_ok=True)
    with open(path, "w") as f:
        json.dump(man, f, indent=1, ensure_ascii=False)
        f.write("\n")


PITCH = {"bowl/full": "D4 and D5: the rim hums", "bowl/feast": "D3, A3, D4", "bowl/point": "D5 A5", "bowl/weak": "a dull knock near A3",
         "event/dry_answer_2": "D3, half", "event/dry_answer_3": "D3, D4", "event/dry_feast": "D and A in three octaves", "ui/skill_learned": "D4 D5 A5",
         "chorister/note_1_loop": "D4", "chorister/note_2_loop": "F4", "chorister/note_3_loop": "A4", "chorister/attack": "D4, F4, A4", "choirmaster/downbeat": "D3",
         "choirmaster/fermata": "D3 D4 F4 A4", "step/shrine_1": "D4", "step/shrine_2": "F4", "step/shrine_3": "A4", "step/trestle_1": "D4", "step/trestle_2": "A4",
         "step/trestle_3": "D5 over D4 and A4", "drover/whistle": "D7", "house/foghorn": "D3", "step/ebb_way": "A4 D4", "step/drowned_table": "D3, under water", "step/three_tables": "D3, A3, D4", "the_reeve/reckoning": "C#4: a half-tone below everything else, on purpose", "step/post_in": "D4", "step/bread": "A4 D5", "step/cow_home": "D5 A5", "step/someone_home": "D4 F#4 A4 D5", "ui/choice": "D3", "ui/step_done": "D4 A4 D5", "ui/side_done": "A4 D5",
         **{f"scrivener/letter_{i + 1}": n for i, n in enumerate("D4 E4 F4 G4 A4 Bb4 C5 D5".split())}}


if __name__ == "__main__":
    main()
