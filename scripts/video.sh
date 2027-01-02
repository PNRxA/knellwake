#!/bin/bash
# Takes for a film of the game, by the real client that plays itself, with sound and every picture, however slow this machine is.
#   scripts/video.sh scout <name> [...]              draws nothing: out/video/<name>.log says second by second what happens
#   scripts/video.sh take <name> <seconds> [...]     the same again, with these seconds as a film: out/video/<name>.avi
#   scripts/video.sh friends <name> <seconds> <2|3> [...]   two or three clients in one world; the first of them is filmed
#   scripts/video.sh cut <list> <out.mp4>            puts takes together (scripts/video.py); scripts/video.txt is the list of the newest film, with its takes
# Seconds as `17-23,73.4-79`, `f3-40`, `b0-20`, `m0-30` (crates/client/src/game/smoke/video.rs). The rest goes to the client:
#   scripts/video.sh take gate 17-23 --begin=gatehouse:5 --name=Ada --looks=1:2:1 --cloak=1 --gear=3:3,11:2,21:3,31:2,41:2
#   scripts/video.sh take bag 4-17 --begin=rowan_inn:11 --show=bag        (also mood, new, rules, skills, stash, tree, travel)
#   scripts/video.sh take farm 96.4-111.4 --begin=lych_lane:1 --only=1 --walk='33,121;36,106'      when the packs there are done, only walks from place to place
# SOFT=true: with reduced flash, for scripts/measure.py still. --camera=0, 1 or 2: near, middle or far (as it comes).
# First: cargo build --release -p knell-client; cargo build -p knell-client --example pond
set -uo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd); WHAT=${1:?scout, take, friends or cut}; shift
OUT=$ROOT/out/video; mkdir -p "$OUT"; export PROFILE=${PROFILE:-release}
[ "$WHAT" = cut ] && exec "$ROOT/scripts/video.py" "$1" "$OUT" "$2"
NAME=${1:?a name}; shift; T=$(mktemp -d); PIDS=()
# The size of the film is the one of the project, not the one of the window. (Several takes at once: the last one tidies up.)
CFG=$ROOT/godot/override.cfg
printf '[editor]\nmovie_writer/video_quality=0.95\nmovie_writer/mix_rate=48000\n[display]\nwindow/size/viewport_width=1920\nwindow/size/viewport_height=1080\n' >"$CFG"
end() { for p in "${PIDS[@]:-}"; do [ -n "$p" ] && pkill -KILL -s "$p" 2>/dev/null; done; rm -rf "$T"; pgrep -f -- "--write-movie $OUT" >/dev/null || rm -f "$CFG"; }
trap end EXIT; trap 'exit 130' INT TERM
# (No music: that is laid under the whole film. MUSIC=0.7: with it, as loud as it comes, for a take that is heard as the game is.)
run() { # <user> <log> <role> <seconds> <film or nothing> [...]
  local U=$T/$1 LOG=$2 ROLE=$3 S=$4 FILM=$5 R=1920x1080; shift 5; mkdir -p "$U"; echo "{\"music\":${MUSIC:-0.0},\"quality\":2,\"reduced_flash\":${SOFT:-false}}" >"$U/settings.json"
  [ -n "$FILM" ] || R=320x180
  RES=$R FIXED=60 ENGINE="${FILM:+--write-movie $FILM}" setsid "$ROOT/scripts/play.sh" "${WALL:-7200}" "$LOG" --smoke="$ROLE" --video="$S" \
    --seed="${SEED:-5}" --limit="${LIMIT:-900}" --lapse=0.08 --reaction=320 --user="$U" "$@" & PIDS+=($!)
}
case $WHAT in
scout) run ada "$OUT/$NAME.log" solo "" "" "$@"; wait "${PIDS[0]}" ;;
take) S=$1; shift; run ada "$OUT/$NAME.log" solo "$S" "$OUT/$NAME.avi" "$@"; wait "${PIDS[0]}" ;;
friends)
  S=$1; N=$2; shift 2; mkdir "$T/pace"
  setsid "${CARGO_TARGET_DIR:-$ROOT/target}/debug/examples/pond" "$T/pond" >/dev/null 2>&1 & PIDS+=($!)
  for _ in $(seq 100); do [ -s "$T/pond" ] && break; sleep 0.1; done
  export LILYPAD_SERVER; LILYPAD_SERVER=$(cat "$T/pond") || exit 1
  ALL=("$@" --code-file="$T/code"); MORE=()
  [[ " $* " == *" --trade="* ]] && MORE=(--friend=Bryn)
  run ada "$OUT/$NAME.log" host "$S" "$OUT/$NAME.avi" "${ALL[@]}" "${MORE[@]}" --with="$T/pace/ada:$N" --name=Ada --looks=1:2:1 --cloak=1 --gear=3:3,11:2,21:3,31:2,41:2
  # (The others are never drawn, and go on until the first has what it wants.)
  run bryn "$T/bryn.log" join f900-901 "" "${ALL[@]}" --with="$T/pace/bryn:$N" --name=Bryn --looks=0:3:2 --cloak=0 --gear=2:3,10:3,21:2,31:3,41:3 --branch=bowl --friend=Ada >/dev/null
  [ "$N" -gt 2 ] && run cyd "$T/cyd.log" join f900-901 "" "${ALL[@]}" --with="$T/pace/cyd:$N" --name=Cyd --looks=1:4:3 --cloak=2 --gear=1:3,11:3,20:3,30:3,40:2 --branch=rose >/dev/null
  wait "${PIDS[1]}" ;;
*) echo "scout, take, friends or cut"; exit 2 ;;
esac
