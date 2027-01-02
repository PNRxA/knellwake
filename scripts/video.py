#!/usr/bin/env python3
"""Cuts takes of scripts/video.sh to one film: video.py <list> <folder with the takes> <out.mp4>

Lines of the list, parts between |:
  cut | take | from (seconds of the game, as in the log of the take) | how long | caption, if any | how far down, if not 880 | its own sound, so many dB louder
  still | large line | small lines ...        words on the picture of the cut that follows, as long as it lasts
  music | track | from (second of the film) | to | where the track begins | so many dB louder
The words are in the game's own font, the music is its own; both are read from godot/assets."""
import json, re, subprocess, sys
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
GEN = ROOT / "godot/assets/gen"
FONT = json.loads((GEN / "font.json").read_text())
SHEET = Image.open(GEN / "tex/font.kpng").convert("RGBA")
W, H, FPS, RATE = 1920, 1080, 60, 48000


def words(text, face, scale, colour):
    """One line, with a dark edge, as a picture."""
    g = FONT[face]["g"]
    marks = [g[c] if c in g else (g.get("?") if c != " " else [0, 0, 0, 0, 0, 4]) for c in text]
    high = max(m[3] for m in marks)
    line = Image.new("L", (sum(m[5] for m in marks) + 8, high + 4))
    x = 3
    for sx, sy, w, h, dx, step in marks:
        if w:
            a = SHEET.crop((sx, sy, sx + w, sy + h)).getchannel("A")
            line.paste(255, (x + dx, 2), a)
        x += step
    out = Image.new("RGBA", line.size)
    for dx, dy in [(-1, 0), (1, 0), (0, -1), (0, 1), (1, 1), (-1, -1), (1, -1), (-1, 1)]:
        out.paste((12, 10, 20, 255), (dx, dy), line)
    out.paste(colour, (0, 0), line)
    return out.resize((out.width * scale, out.height * scale), Image.NEAREST)


def frame_of(log, t):
    """Which picture of the film the engine wrote shows this second."""
    on = [(float(a), int(b)) for a, b in re.findall(r"VIDEO on ([\d.]+) frame (\d+)", log)]
    a, b = max(x for x in on if x[0] <= t)
    return b + round((t - a) * FPS)


def main(listed, takes, out):
    takes, tmp = Path(takes), Path(takes) / "cut"
    tmp.mkdir(exist_ok=True)
    cuts, music, still, at = [], [], None, 0.0
    for raw in Path(listed).read_text().splitlines():
        p = [x.strip() for x in raw.split("|")]
        if p[0] == "music":
            music.append((p[1], float(p[2]), float(p[3]), float(p[4]), float(p[5]) if len(p) > 5 else 0.0))
        elif p[0] == "still":
            still = p[1:]
        elif p[0] == "cut":
            cuts.append((p[1], float(p[2]), float(p[3]), p[4] if len(p) > 4 else "", int(p[5]) if len(p) > 5 else 880,
                         float(p[6]) if len(p) > 6 else 0.0, still))
            still = None
    names = []
    for i, (take, start, long, caption, down, loud, still) in enumerate(cuts):
        n = round(long * FPS)
        top = Image.new("RGBA", (W, H))
        if caption:
            top.alpha_composite(words(caption, "small", 4, (236, 226, 200, 255)), (40, down))
        if still:
            y = 330
            for k, line in enumerate(still):
                w = words(line, "title" if k == 0 else "head", 9 if k == 0 else 3, (236, 206, 130, 255) if k == 0 else (236, 226, 200, 255))
                top.alpha_composite(w, ((W - w.width) // 2, y))
                y += w.height + (30 if k == 0 else 14)
        top.save(tmp / f"{i:02}.png")
        first = frame_of((takes / f"{take}.log").read_text(), start) / FPS
        name = tmp / f"{i:02}.mkv"
        names.append(name)
        print(f"{int(at // 60)}:{at % 60:04.1f}  {take} {start:g}  {caption}")
        at += n / FPS
        shade = f"fade=in:d=0.25:alpha=1,fade=out:st={long - 0.3}:d=0.3:alpha=1" if caption or still else "null"
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-ss", f"{first:.4f}", "-t", f"{long + 0.1:.3f}", "-i", takes / f"{take}.avi",
            "-loop", "1", "-framerate", str(FPS), "-t", f"{long + 0.1:.3f}", "-i", tmp / f"{i:02}.png", "-filter_complex",
            f"[1]{shade}[t];[0:v]setpts=PTS-STARTPTS,fps={FPS}[p];[p][t]overlay=0:0:format=auto,format=yuv420p[v];"
            f"[0:a]asetpts=PTS-STARTPTS,volume={loud}dB,apad=whole_dur={n / FPS:.5f},atrim=0:{n / FPS:.5f},afade=in:d=0.04,afade=out:st={n / FPS - 0.06:.4f}:d=0.06[a]",
            "-map", "[v]", "-map", "[a]", "-frames:v", str(n), "-c:v", "libx264", "-preset", "ultrafast", "-crf", "8",
            "-c:a", "pcm_s16le", name], check=True)
    (tmp / "all.txt").write_text("".join(f"file '{n.name}'\n" for n in names))
    args, mix = ["-f", "concat", "-safe", "0", "-i", tmp / "all.txt"], ["[0:a]volume=5dB[own]"]
    for i, (track, a, b, begin, loud) in enumerate(music, 1):
        args += ["-stream_loop", "1", "-ss", str(begin), "-i", ROOT / f"godot/assets/audio/music/{track}.ogg"]
        b = min(b, at)
        mix.append(f"[{i}:a]aresample={RATE},aformat=channel_layouts=stereo,atrim=0:{b - a},asetpts=PTS-STARTPTS,volume={loud - 3}dB,"
                   f"afade=in:d=1.2,afade=out:st={b - a - 2.2}:d=2.2,adelay={round(a * 1000)}:all=1[m{i}]")
    mix.append("[own]" + "".join(f"[m{i + 1}]" for i in range(len(music)))
               + f"amix=inputs={len(music) + 1}:normalize=0:duration=first,afade=in:d=0.6,afade=out:st={at - 1.6}:d=1.6[mix]")
    # Measured first, then only made louder or softer as a whole, with a guard against peaks.
    first = subprocess.run(["ffmpeg", "-hide_banner", *args, "-filter_complex", ";".join(mix) + ";[mix]ebur128[x]",
        "-map", "[x]", "-f", "null", "-"], capture_output=True, text=True).stderr
    gain = -16.0 - float(re.findall(r"I:\s+(-?[\d.]+) LUFS", first)[-1])
    print(f"{at:.1f} s; as a whole {gain:+.1f} dB")
    mix.append(f"[mix]volume={gain}dB,alimiter=limit=0.8:level=disabled:attack=3:release=80,aresample={RATE}[a]")
    # The sound by itself: together with the second pass ffmpeg waited for itself for ever.
    subprocess.run(["ffmpeg", "-v", "error", "-y", *args, "-filter_complex", ";".join(mix), "-map", "[a]", "-t", f"{at:.5f}", tmp / "sound.wav"], check=True)
    # The picture twice, so that the whole film stays below 50 MB and the lively cuts get most of it.
    rate = min(7000, int(47e6 * 8 / at / 1000) - 192)
    film = ["-an", "-vf", f"fps={FPS},fade=in:d=0.5,fade=out:st={at - 0.9}:d=0.9", "-c:v", "libx264", "-preset", "slow", "-b:v", f"{rate}k",
        "-maxrate", f"{rate * 2}k", "-bufsize", f"{rate * 4}k", "-profile:v", "high", "-pix_fmt", "yuv420p", "-passlogfile", tmp / "pass",
        "-fps_mode", "passthrough"]
    for n, to in [(1, ["-f", "null", "-"]), (2, [tmp / "film.mp4"])]:
        subprocess.run(["ffmpeg", "-v", "error", "-y", *args[:6], *film, "-pass", str(n), *to], check=True)
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", tmp / "film.mp4", "-i", tmp / "sound.wav", "-c:v", "copy", "-c:a", "aac", "-b:a", "192k",
        "-map_metadata", "-1", "-movflags", "+faststart", out], check=True)


main(*sys.argv[1:])
