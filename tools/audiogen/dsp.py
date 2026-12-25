"""Shared signal helpers: decode, encode, loudness, trimming, pitch. numpy, scipy and ffmpeg."""
import os, subprocess, tempfile
import numpy as np
from scipy import signal

SR = 44100


def db(v):
    return 20 * np.log10(max(float(v), 1e-9))


def decode(path, channels=1):
    raw = subprocess.check_output(["ffmpeg", "-v", "error", "-i", path, "-ac", str(channels),
                                   "-ar", str(SR), "-f", "f32le", "-"])
    x = np.frombuffer(raw, np.float32).astype(np.float64)
    return x.reshape(-1, channels) if channels > 1 else x


def encode(x, path, quality):
    ch = 1 if x.ndim == 1 else x.shape[1]
    os.makedirs(os.path.dirname(path), exist_ok=True)
    # A fixed stream serial, no metadata: the same input gives the same file.
    subprocess.run(["ffmpeg", "-y", "-v", "error", "-f", "f32le", "-ar", str(SR), "-ac", str(ch), "-i", "-",
                    "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact", "-serial_offset", "1",
                    "-c:a", "libvorbis", "-q:a", str(quality), path],
                   input=x.astype(np.float32).tobytes(), check=True)


# ITU-R BS.1770 K-weighting, designed for 48 kHz: 44.1 kHz input is resampled first.
_K1 = ([1.53512485958697, -2.69169618940638, 1.19839281085285], [1.0, -1.69065929318241, 0.73248077421585])
_K2 = ([1.0, -2.0, 1.0], [1.0, -1.99004745483398, 0.99007225036621])


def momentary(x):
    """K-weighted loudness (LUFS) of every 400 ms window, 100 ms apart. Shorter sounds are padded with
    silence, so a click and a long clang are compared by the energy they bring, as the ear roughly does."""
    x = x.reshape(len(x), -1)
    y = signal.resample_poly(x, 160, 147, axis=0)
    y = signal.lfilter(*_K2, signal.lfilter(*_K1, y, axis=0), axis=0)
    w, h = 19200, 4800
    y = np.concatenate([np.zeros((h * 3, y.shape[1])), y, np.zeros((w, y.shape[1]))])
    c = np.concatenate([[0], np.cumsum((y ** 2).sum(1))])
    e = np.array([c[i + w] - c[i] for i in range(0, len(y) - w, h)]) / w
    return -0.691 + 10 * np.log10(e + 1e-12)


def loudest(x):
    return float(momentary(x).max())


def integrated(x):
    """Gated programme loudness (LUFS), for beds and music."""
    m = momentary(x)
    m = m[m > -70]
    if not len(m):
        return -120.0
    p = 10 ** (m / 10)
    p = p[m > 10 * np.log10(p.mean()) - 10]
    return float(10 * np.log10(p.mean()))


def true_peak(x):
    return db(np.abs(signal.resample_poly(x, 4, 1, axis=0)).max())


def envelope(x, ms=5):
    n = max(1, int(SR * ms / 1000))
    x = x if x.ndim == 1 else x.mean(1)
    k = len(x) // n
    return np.sqrt((x[:k * n].reshape(k, n) ** 2).mean(1)) + 1e-9, n


def trim(x, head_db=-38, tail_db=-50, fade=0.03):
    e, n = envelope(x)
    on = np.nonzero(e > e.max() * 10 ** (head_db / 20))[0]
    off = np.nonzero(e > e.max() * 10 ** (tail_db / 20))[0]
    y = x[max(0, on[0] * n - 44):(off[-1] + 1) * n].copy()
    return fades(y, 0.001, fade)


def fades(x, a, b):
    x = x.copy()
    n, m = min(len(x), int(a * SR)), min(len(x), int(b * SR))
    if n:
        x[:n] *= np.linspace(0, 1, n).reshape((-1,) + (1,) * (x.ndim - 1))
    if m:
        x[-m:] *= (np.cos(np.linspace(0, np.pi, m)) / 2 + .5).reshape((-1,) + (1,) * (x.ndim - 1))
    return x


def highpass(x, hz):
    return signal.sosfilt(signal.butter(2, hz, "highpass", fs=SR, output="sos"), x, axis=0)


def lowpass(x, hz):
    return signal.sosfilt(signal.butter(2, hz, "lowpass", fs=SR, output="sos"), x, axis=0)


def smooth(power, w):
    """Root of the mean of `power` over w samples around each one."""
    return np.sqrt(np.maximum(signal.fftconvolve(power, np.ones(w) / w, "same"), 0))


def low_shelf(x, hz, gain_db):
    """RBJ low shelf, slope 1."""
    a, w = 10 ** (gain_db / 40), 2 * np.pi * hz / SR
    c, k = np.cos(w), np.sin(w) * np.sqrt(2) * np.sqrt(a)
    b = [a * (a + 1 - (a - 1) * c + k), 2 * a * (a - 1 - (a + 1) * c), a * (a + 1 - (a - 1) * c - k)]
    d = [a + 1 + (a - 1) * c + k, -2 * (a - 1 + (a + 1) * c), a + 1 + (a - 1) * c - k]
    return signal.lfilter(np.array(b) / d[0], np.array(d) / d[0], x, axis=0)


def hall(x, seconds, wet, dull=4000):
    """Adds the echo of a large room (mono), `wet` against the dry sound."""
    t = np.arange(int(seconds * SR)) / SR
    room = np.random.default_rng(5).standard_normal(len(t)) * np.exp(-6.9 * t / seconds)
    room = lowpass(room, dull)
    y = np.concatenate([x, np.zeros(len(room))])
    r = signal.fftconvolve(x, room)[:len(y)]
    r = np.concatenate([r, np.zeros(len(y) - len(r))])
    return y + r * wet * np.sqrt((x ** 2).mean()) / (np.sqrt((r[:len(x)] ** 2).mean()) + 1e-12)


def limit(x, ceiling_db):
    """Look-ahead limiter: 2 ms attack, 60 ms release."""
    c = 10 ** (ceiling_db / 20)
    m = np.abs(x) if x.ndim == 1 else np.abs(x).max(1)
    from scipy.ndimage import minimum_filter1d, uniform_filter1d
    n = 2 * int(0.002 * SR) + 1
    g = minimum_filter1d(np.minimum(1, c / np.maximum(m, 1e-9)), 2 * n + 1)
    r, last = np.exp(-1 / (0.06 * SR)), 1.0
    out = np.empty_like(g)
    for i, v in enumerate(g):
        last = v if v < last else 1 - (1 - last) * r if 1 - (1 - last) * r < v else v
        out[i] = last
    g = uniform_filter1d(out, n)
    y = x * (g if x.ndim == 1 else g[:, None])
    return np.clip(y, -c, c)


def speed(x, ratio):
    """Plays `ratio` times as fast, so that pitch goes up by it."""
    from fractions import Fraction
    f = Fraction(ratio).limit_denominator(1000)
    return signal.resample_poly(x, f.denominator, f.numerator, axis=0)


def centroid(x):
    x = x if x.ndim == 1 else x.mean(1)
    s, f = np.abs(np.fft.rfft(x[:SR * 10])) ** 2, np.fft.rfftfreq(min(len(x), SR * 10), 1 / SR)
    return float((s * f).sum() / (s.sum() + 1e-12))


def partials(x, count=6, low=60, start=0.08, seconds=2.0):
    """[(Hz, dB below the strongest)] of a ringing sound, after its strike."""
    e, n = envelope(x)
    i = int(e.argmax()) * n + int(start * SR)
    y = x[i:i + int(seconds * SR)]
    if len(y) < 2000:
        return []
    s, f = np.abs(np.fft.rfft(y * np.hanning(len(y)), 2 ** 19)), np.fft.rfftfreq(2 ** 19, 1 / SR)
    s[f < low] = 0
    top, out = s.max(), []
    for _ in range(count):
        k = int(s.argmax())
        out.append((float(f[k]), db(s[k] / top)))
        s[(f > f[k] * .97) & (f < f[k] * 1.03)] = 0
    return out


def flat_tops(x):
    """Share of samples stuck at the peak: a clipped take."""
    m = np.abs(x).max()
    return float((np.abs(x) > .995 * m).mean())
