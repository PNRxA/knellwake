#!/bin/bash
# The real client plays itself, without a screen. Fails if the run fails, or if there are errors in a log.
#   scripts/smoke.sh solo [outdir]       a new warden, by the menus, clears the area with the boss (pictures of moments into outdir)
#   scripts/smoke.sh hurt [outdir]       the same by somebody who dodges nothing
#   scripts/smoke.sh players [outdir]    eight kinds of players, good and bad, one after the other; a table of how they fared
#   scripts/smoke.sh sight [outdir]      recorded fights, always the same: how well one sees the warden and the warnings (the worst pictures into outdir)
#   scripts/smoke.sh tapes               records them anew (after a change of the protocol)
#   scripts/smoke.sh killed              the game is killed in a fight and begun again: nothing that was saved is lost
#   scripts/smoke.sh short               title, menus, bag, settings: for CI
#   scripts/smoke.sh together [outdir]   two clients through a Lilypad server on this computer; the guest is killed and comes back
set -uo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd); WHAT=${1:-short}; OUT=${2:-}; T=$(mktemp -d); PIDS=()
# Everything that belongs to a run started with setsid. (Not by its group: `timeout` makes a group of its own, and the game
# would go on without anybody noticing.) Fails if something of it is still there, or if there was no game to kill.
cut() {
  local had; had=$(pgrep -s "$1" -f "[-]-smoke=" | wc -l)
  pkill -KILL -s "$1"; for _ in $(seq 50); do pgrep -s "$1" >/dev/null || break; sleep 0.1; done
  ! pgrep -s "$1" >/dev/null && [ "$had" -gt 0 ]
}
end() { for p in "${PIDS[@]:-}"; do [ -n "$p" ] && pkill -KILL -s "$p" 2>/dev/null; done; rm -rf "$T"; }
trap end EXIT INT TERM
[ -n "$OUT" ] && OUT=$(realpath -m "$OUT") && mkdir -p "$OUT"
keep() { [ -n "$OUT" ] && cp "$T"/*.log "$OUT/"; }
case $WHAT in
short) "$ROOT/scripts/play.sh" 400 "$T/short.log" --smoke=look --seed=5 --user="$T/u" ${OUT:+--out=$OUT}; RC=$?; keep; exit $RC ;;
sight) "$ROOT/scripts/play.sh" 900 "$T/sight.log" --smoke=tapes --quality=${QUALITY:-2} --tapes="$ROOT/crates/client/tests/tapes" --steps=6 --shots=${SHOTS:-none} --user="$T/u" ${OUT:+--out=$OUT}; RC=$?; keep; exit $RC ;;
killed)
  # The game is killed in the middle of a fight (kill -9), and begun again: the warden is as the file says.
  setsid "$ROOT/scripts/play.sh" 900 "$T/one.log" --smoke=solo --seed=5 --steps=6 --shots=none --user="$T/u" & PIDS+=($!); P=$!
  for _ in $(seq 1200); do grep -q "fight 3 over" "$T/one.log" 2>/dev/null && break; kill -0 $P 2>/dev/null || break; sleep 0.5; done; sleep 6
  cut $P || { echo "the game was not killed"; exit 1; }; wait $P 2>/dev/null
  WANT=$(python3 -c "
import json,sys; s=json.load(open(sys.argv[1]))['save']
print('level', s['sheet']['level'], 'with', len(s.get('worn',[]))+len(s.get('pack',[]))+len(s.get('stash',[])), 'things')" "$T/u/characters/warden-1.json") || exit 1
  "$ROOT/scripts/play.sh" 400 "$T/two.log" --smoke=look --user="$T/u"; RC=$?; keep
  echo "saved: $WANT"; grep -q "begins at $WANT" "$T/two.log" || { echo "that is not what it began with"; exit 1; }; exit $RC ;;
tapes)
  mkdir -p "$ROOT/crates/client/tests/tapes"
  "$ROOT/scripts/play.sh" 1500 "$T/tapes.log" --smoke=solo --seed=${SEED:-5} --steps=6 --shots=none --tapes="$ROOT/crates/client/tests/tapes" --user="$T/u"; RC=$?; keep; exit $RC ;;
solo | hurt)
  P=good; [ "$WHAT" = hurt ] && P=careless
  "$ROOT/scripts/play.sh" 2700 "$T/$WHAT.log" --smoke=solo --seed=5 --steps=6 --player=$P ${ACTS:+--acts=all} ${SHOTS:+--shots=$SHOTS} --limit=1500 --user="$T/u" ${OUT:+--out=$OUT}; RC=$?; keep; exit $RC ;;
players)
  # Everybody in turn, those who play badly too; what they went through ends up in one table.
  [ -n "$OUT" ] || { OUT=$ROOT/out/players; mkdir -p "$OUT"; }
  rm -f "$OUT"/report-*.json; BAD=0
  for P in ${PLAYERS:-good careless idler masher pad desk quitter packrat}; do
    "$ROOT/scripts/play.sh" 2400 "$T/$P.log" --smoke=solo --player=$P --seed=${SEED:-5} --steps=6 --shots=${SHOTS:-behind_20,behind_21} --limit=1800 --user="$T/$P" --out="$OUT" || { BAD=1; echo "$P FAILED"; }
  done
  keep; python3 "$ROOT/scripts/players.py" "$OUT" | tee "$OUT/players.md"; exit $BAD ;;
together)
  TARGET=${CARGO_TARGET_DIR:-$ROOT/target}/debug/examples/pond; [ -x "$TARGET" ] || { echo "first: cargo build -p knell-client --example pond"; exit 1; }
  setsid "$TARGET" "$T/pond" >"$T/pond.log" 2>&1 & PIDS+=($!)
  for _ in $(seq 100); do [ -s "$T/pond" ] && break; sleep 0.1; done; [ -s "$T/pond" ] || { echo "no lilypad server"; exit 1; }
  export LILYPAD_SERVER; LILYPAD_SERVER=$(cat "$T/pond")
  export RES=${RES:-960x540} LP_NUM_THREADS=2
  client() { setsid "$ROOT/scripts/play.sh" 600 "$T/$1.log" --smoke="$2" --quality=0 --limit=520 --seed="$3" --cloak="$4" --user="$T/$1" --player="${PLAYER:-good}" --code-file="$T/code" ${OUT:+--out=$OUT/$1} & PIDS+=($!); }
  heard() { for _ in $(seq 600); do grep -q "$2" "$T/$1.log" 2>/dev/null && return 0; sleep 0.5; done; echo "not heard in $1: $2"; keep; exit 1; }
  [ -n "$OUT" ] && mkdir -p "$OUT/ada" "$OUT/bryn" "$OUT/bryn_again"
  client ada host 5 3; ADA=${PIDS[-1]}
  PLAYER=quitter client bryn join 9 2; BRYN=${PIDS[-1]}
  heard ada "a friend is here"; sleep 14
  echo "the guest is cut off"; cut "$BRYN" || { echo "the guest was not killed"; keep; exit 1; }
  grep -q "left while joining" "$T/bryn.log" || { echo "the guest has not left while joining"; keep; exit 1; }
  heard ada "the friend is lost"
  client bryn_again join 11 1; AGAIN=${PIDS[-1]}
  wait "$ADA"; RA=$?; wait "$AGAIN"; RB=$?
  CODE=$(cat "$T/code"); keep
  # A code belongs into no log, with or without its dash.
  if grep -qiE "$CODE|${CODE//-/}" "$T"/*.log; then echo "the code is in a log"; exit 1; fi
  echo "host $RA, guest $RB"; [ $RA = 0 ] && [ $RB = 0 ] ;;
*) sed -n 2,11p "$0"; exit 1 ;;
esac
