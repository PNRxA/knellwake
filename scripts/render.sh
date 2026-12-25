#!/bin/bash
# Renders a review scene to pictures, and to a clip if asked. No game logic, fixed steps, same result every time.
#   scripts/render.sh <scene> <outdir> [WxH] [--times=1.2,3.4 | --from=0 --to=8] [--fps=30] [--soft] [--quality=low|medium] [--hud] [--reads] [--stats] [--mp4=file]
# Scenes: gallery crowd boss tour poses hud. One render at a time on this machine (lock file); a render that stands still for 300 s is killed.
set -uo pipefail
SCENE=$1; OUT=$(realpath -m "$2"); shift 2; RES=1280x720; [[ ${1:-} =~ ^[0-9]+x[0-9]+$ ]] && { RES=$1; shift; }
ROOT=$(cd "$(dirname "$0")/.." && pwd); LIB=${CARGO_TARGET_DIR:-$ROOT/target}/${PROFILE:-debug}/libknell_client.so; FPS=30; MP4=
for a in "$@"; do case $a in --fps=*) FPS=${a#*=};; --mp4=*) MP4=${a#*=};; esac; done
mkdir -p "$OUT" "$ROOT/godot/bin"; cmp -s "$LIB" "$ROOT/godot/bin/libknell_client.so" || cp "$LIB" "$ROOT/godot/bin/" || exit 1
[[ " $* " == *" --times="* ]] || find "$OUT" -maxdepth 1 -name 'f??????.png' -delete
exec 9>/tmp/knell.render; flock 9
export VK_ICD_FILENAMES=${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json} LP_NUM_THREADS=2
[ -f "$ROOT/godot/.godot/extension_list.cfg" ] || { mkdir -p "$ROOT/godot/.godot"; echo "res://knell.gdextension" >"$ROOT/godot/.godot/extension_list.cfg"; }
LOG=$(mktemp); setsid xvfb-run -a -s "-screen 0 2560x1440x24" godot --path "$ROOT/godot" --resolution "$RES" --fixed-fps "$FPS" --disable-vsync --audio-driver Dummy "res://scenes/$SCENE.tscn" -- --out="$OUT" "$@" >"$LOG" 2>&1 9>&- &
PID=$!; trap 'kill -KILL -- -$PID 2>/dev/null; rm -f "$LOG"' EXIT INT TERM; LAST=; BEAT=$SECONDS
while kill -0 $PID 2>/dev/null; do
  NOW=$(ls "$OUT" | wc -l; stat -c %Y "$OUT"); [ "$NOW" != "$LAST" ] && { LAST=$NOW; BEAT=$SECONDS; }
  [ $((SECONDS-BEAT)) -gt 300 ] && { echo "render.sh: stands still, killed"; kill -KILL -- -$PID; break; }; sleep 0.3
done
wait $PID; RC=$?
grep -vE '^$|Godot Engine|Vulkan 1|leaked|Leaked|at: cleanup|still in use|at: clear|PagedAllocator|Initialize godot-rust' "$LOG" | head -${LOGLINES:-40}
[ $RC = 0 ] && grep -qE 'SCRIPT ERROR|SHADER ERROR|panicked' "$LOG" && RC=3
[ $RC = 0 ] && [ -n "$MP4" ] && { ffmpeg -nostdin -y -loglevel error -framerate "$FPS" -i "$OUT/f%06d.png" -c:v libx264 -preset slow -crf 17 -pix_fmt yuv420p -movflags +faststart "$MP4"; RC=$?; }
exit $RC
