#!/bin/bash
# The real client plays itself, without a screen. Fails if the run fails, or if there are errors in a log.
#   scripts/smoke.sh solo [outdir]       a new warden, by the menus, clears the area with the boss (pictures of moments into outdir)
#   scripts/smoke.sh hurt [outdir]       the same by somebody who dodges nothing
#   scripts/smoke.sh players [outdir]    eight kinds of players, good and bad, one after the other; a table of how they fared
#   scripts/smoke.sh short               title, menus, bag, settings: for CI
#   scripts/smoke.sh together [outdir]   two clients through a Lilypad server on this computer; the guest is killed and comes back
set -uo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd); WHAT=${1:-short}; OUT=${2:-}; T=$(mktemp -d); PIDS=()
end() { for p in "${PIDS[@]:-}"; do [ -n "$p" ] && kill -KILL -- "-$p" 2>/dev/null; done; rm -rf "$T"; }
trap end EXIT INT TERM
[ -n "$OUT" ] && OUT=$(realpath -m "$OUT") && mkdir -p "$OUT"
keep() { [ -n "$OUT" ] && cp "$T"/*.log "$OUT/"; }
case $WHAT in
short) "$ROOT/scripts/play.sh" 400 "$T/short.log" --smoke=look --seed=5 --user="$T/u" ${OUT:+--out=$OUT}; RC=$?; keep; exit $RC ;;
solo | hurt)
  P=good; [ "$WHAT" = hurt ] && P=careless
  "$ROOT/scripts/play.sh" 1500 "$T/$WHAT.log" --smoke=solo --seed=5 --steps=6 --player=$P --user="$T/u" ${OUT:+--out=$OUT}; RC=$?; keep; exit $RC ;;
players)
  # Everybody in turn, those who play badly too; what they went through ends up in one table.
  [ -n "$OUT" ] || { OUT=$ROOT/out/players; mkdir -p "$OUT"; }
  rm -f "$OUT"/report-*.json; BAD=0
  for P in ${PLAYERS:-good careless idler masher pad desk quitter packrat}; do
    "$ROOT/scripts/play.sh" 1500 "$T/$P.log" --smoke=solo --player=$P --seed=${SEED:-5} --steps=6 --shots=none --limit=1100 --user="$T/$P" --out="$OUT" || { BAD=1; echo "$P FAILED"; }
  done
  keep; python3 "$ROOT/scripts/players.py" "$OUT" | tee "$OUT/players.md"; exit $BAD ;;
together)
  TARGET=${CARGO_TARGET_DIR:-$ROOT/target}/debug/examples/pond; [ -x "$TARGET" ] || { echo "first: cargo build -p knell-client --example pond"; exit 1; }
  setsid "$TARGET" "$T/pond" >"$T/pond.log" 2>&1 & PIDS+=($!)
  for _ in $(seq 100); do [ -s "$T/pond" ] && break; sleep 0.1; done; [ -s "$T/pond" ] || { echo "no lilypad server"; exit 1; }
  export LILYPAD_SERVER; LILYPAD_SERVER=$(cat "$T/pond")
  export RES=${RES:-960x540} LP_NUM_THREADS=2
  client() { setsid "$ROOT/scripts/play.sh" 600 "$T/$1.log" --smoke="$2" --quality=0 --limit=520 --seed="$3" --cloak="$4" --user="$T/$1" --code-file="$T/code" ${OUT:+--out=$OUT/$1} & PIDS+=($!); }
  heard() { for _ in $(seq 600); do grep -q "$2" "$T/$1.log" 2>/dev/null && return 0; sleep 0.5; done; echo "not heard in $1: $2"; keep; exit 1; }
  [ -n "$OUT" ] && mkdir -p "$OUT/ada" "$OUT/bryn" "$OUT/bryn_again"
  client ada host 5 3; ADA=${PIDS[-1]}
  client bryn join 9 2; BRYN=${PIDS[-1]}
  heard ada "a friend is here"; sleep 14
  echo "the guest is cut off"; kill -KILL -- "-$BRYN"
  heard ada "the friend is lost"
  client bryn_again join 11 1; AGAIN=${PIDS[-1]}
  wait "$ADA"; RA=$?; wait "$AGAIN"; RB=$?
  CODE=$(cat "$T/code"); keep
  # A code belongs into no log, with or without its dash.
  if grep -qiE "$CODE|${CODE//-/}" "$T"/*.log; then echo "the code is in a log"; exit 1; fi
  echo "host $RA, guest $RB"; [ $RA = 0 ] && [ $RB = 0 ] ;;
*) sed -n 2,8p "$0"; exit 1 ;;
esac
