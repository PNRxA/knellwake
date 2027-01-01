#!/bin/bash
# Runs the game without a screen, under xvfb with a software renderer: play.sh <seconds at most> <log> [--smoke=...] [...]
# ENGINE="--rendering-driver opengl3": words for Godot itself. Several may run at once (scripts/smoke.sh together). Returns the exit code of the game, or 3 if the log has errors in it.
set -uo pipefail
MOST=$1; LOG=$2; shift 2; ROOT=$(cd "$(dirname "$0")/.." && pwd); LIB=${CARGO_TARGET_DIR:-$ROOT/target}/${PROFILE:-debug}/libknell_client.so
for i in /usr/share/vulkan/icd.d/lvp_icd.json /usr/share/vulkan/icd.d/lvp_icd.x86_64.json; do [ -f $i ] && export VK_ICD_FILENAMES=${VK_ICD_FILENAMES:-$i}; done
# GAME=out/export/linux/knellwake.x86_64: the exported game instead of the project
if [ -n "${GAME:-}" ]; then RUN=("$(realpath "$GAME")"); else
  RUN=(godot --path "$ROOT/godot")
  mkdir -p "$ROOT/godot/bin" "$ROOT/godot/.godot"; cmp -s "$LIB" "$ROOT/godot/bin/libknell_client.so" || { cp "$LIB" "$ROOT/godot/bin/new.$$" && mv "$ROOT/godot/bin/new.$$" "$ROOT/godot/bin/libknell_client.so"; } || exit 1
  [ -f "$ROOT/godot/.godot/extension_list.cfg" ] || echo "res://knell.gdextension" >"$ROOT/godot/.godot/extension_list.cfg"
fi
export LP_NUM_THREADS=${LP_NUM_THREADS:-2}
timeout -k 10 "$MOST" xvfb-run -a -s "-screen 0 1920x1080x24" "${RUN[@]}" --resolution "${RES:-1280x720}" --disable-vsync --audio-driver Dummy ${FIXED:+--fixed-fps $FIXED} ${ENGINE:-} -- "$@" >"$LOG" 2>&1
RC=$?
grep -E 'SMOKE' "$LOG"
# (Two games that begin at once with the same user:// folder both want to make the one for shaders.)
if grep -qE 'SCRIPT ERROR|SHADER ERROR|panicked|^ERROR|USER ERROR|no sound:' <(grep -vE 'leaked|still in use|ObjectDB|RID|PagedAllocator|resources still|Unable to create shader cache directory' "$LOG"); then
  echo "errors in $LOG:"; grep -E -A2 'SCRIPT ERROR|SHADER ERROR|panicked|^ERROR|USER ERROR|no sound:' "$LOG" | head -20; [ $RC = 0 ] && RC=3
fi
# (Whoever ends without a word has not said that all is well.)
case "$*" in *--smoke=*) [ $RC = 0 ] && ! grep -q "SMOKE ok" "$LOG" && { echo "no verdict in $LOG"; RC=4; } ;; esac
exit $RC
