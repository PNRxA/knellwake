#!/bin/bash
# The real client plays itself, without a screen. Fails if the run fails, or if there are errors in a log.
#   scripts/smoke.sh solo [outdir]       a new warden, by the menus, clears the area with the boss (pictures of moments into outdir)
#   scripts/smoke.sh hurt [outdir]       the same by somebody who dodges nothing
#   scripts/smoke.sh thorough | weak     the same by somebody who leaves nothing out; by a weak player on gentle
#   scripts/smoke.sh players [outdir]    eight kinds of players, good and bad, one after the other; a table of how they fared
#   scripts/smoke.sh sight [outdir]      recorded fights, always the same: how well one sees the warden and the warnings (the worst pictures into outdir)
#   scripts/smoke.sh tapes               records them anew (after a change of the protocol)
#   scripts/smoke.sh area <key:level> [outdir]   one area, by somebody who comes there with things of that level
#   FILM=1 FIXED=30 RES=640x360 scripts/smoke.sh tour <outdir>: every picture of the changes of map with reduced flash, for scripts/measure.py flash
#   scripts/smoke.sh tour                from waystone to waystone through all areas: how long each way is dark, and why
#   scripts/smoke.sh doors [outdir]      windows opened and closed by B; a shut gate says why; every door and gate of act 1, shut and open;
#                                        BEGIN=scriptorium:5: there the way out is pressed while it is shut
#   scripts/smoke.sh killed              the game is killed at six moments and begun again: nothing is lost
#   scripts/smoke.sh broken              breaks one thing after the other on purpose: each check has to notice
#   scripts/smoke.sh short               by pad from the first start to joining a friend; then title, menus, bag, settings: for CI
#   scripts/smoke.sh pad [outdir]        only the first of these
#   scripts/smoke.sh no_vulkan [outdir]  with OpenGL there is a message instead of the game, and no character is read or written
#   HOST=almonry:2 GUEST=cloister:4 scripts/smoke.sh together [outdir]   the same, at different points of the story
#   scripts/smoke.sh trade [outdir]      two clients trade by the buttons; then one of them is killed at each moment of a trade, and nothing is lost or doubled
#   LEAVES=60 HOST=threshing_hill:16 GUEST=lych_lane:1 scripts/smoke.sh together [outdir]   the guest leaves by the menu and begins again
#   scripts/smoke.sh story [outdir]      friends play a part of the story together, until UNTIL (steps) is done: the barn and the end of act 2;
#                                        CUT=tithe_barn/flight: the guest is killed just after that step, and comes back;
#                                        with FRIENDS=2 or 3 there are three or four of them
#   OLD=crates/client/tests/saves/v5.json scripts/smoke.sh solo | story   the warden is the one in this file, and not new; with friends
#                                        the host, and with a second file the guest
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
# No run knows a server but those that are told to (ONLINE=1: by hand only, .github/workflows/online.yml): a released game has the address
# of the real one built in, and that is somebody else's machine. This address is a port where nobody listens, and it goes before any other.
case ${ONLINE:+$WHAT} in together|trade|story) ;; *) export LILYPAD_SERVER=127.0.0.1:9 ;; esac
[ -n "$OUT" ] && [ "$WHAT" != area ] && OUT=$(realpath -m "$OUT") && mkdir -p "$OUT"
# The warden of an older version takes the place of a new one.
old() { [ -z "${2:-}" ] || { mkdir -p "$1/characters" && cp "$2" "$1/characters/warden-1.json"; } || { echo "no $2"; exit 1; }; }
keep() {
  if [ -n "${ONLINE:-}" ]; then
    # Over the real server: no code, no key and nobody's address leaves this script. (Such a log is not kept at all.)
    local C F P='[A-Za-z2-7]{52}|([0-9]{1,3}\.){3}[0-9]{1,3}|([0-9a-fA-F]{1,4}:){4}|:5459'; C=$(cat "$T/code" 2>/dev/null)
    [ -n "$C" ] && P="$P|$C|${C//-/}"
    for F in "$T"/*.log; do grep -qiE "$P" "$F" && { rm "$F"; echo "deleted, as a code or an address was in it: ${F##*/}"; LEAK=1; }; done
  fi
  [ -n "$OUT" ] && cp "$T"/*.log "$OUT/"
}
case $WHAT in
pad) FIXED=60 "$ROOT/scripts/play.sh" 400 "$T/pad.log" --smoke=pad --seed=5 --user="$T/u" ${OUT:+--out=$OUT}; RC=$?; keep; exit $RC ;;
short)
  FIXED=60 "$ROOT/scripts/play.sh" 400 "$T/pad.log" --smoke=pad --seed=5 --user="$T/p" ${OUT:+--out=$OUT} || { RC=$?; keep; exit $RC; }
  "$ROOT/scripts/play.sh" 400 "$T/short.log" --smoke=look --seed=5 ${THINGS:+--things=$THINGS} --user="$T/u" ${OUT:+--out=$OUT}; RC=$?; keep; exit $RC ;;
no_vulkan)
  RC=0
  for BY in pad key mouse; do
    ENGINE="--rendering-driver opengl3" "$ROOT/scripts/play.sh" 120 "$T/no_vulkan_$BY.log" --smoke=no_vulkan --by=$BY --user="$T/u" ${OUT:+--out=$OUT} || RC=1
  done
  [ -e "$T/u" ] && { echo "something was written:"; find "$T/u"; RC=1; }
  keep; exit $RC ;;
sight) "$ROOT/scripts/play.sh" 900 "$T/sight.log" --smoke=tapes --quality=${QUALITY:-2} --tapes="$ROOT/crates/client/tests/tapes" --steps=6 --shots=${SHOTS:-none} --user="$T/u" ${OUT:+--out=$OUT}; RC=$?; keep; exit $RC ;;
killed)
  # The game is killed at five exact moments and once at any moment from outside, and begun again each time.
  BAD=0
  for W in ${WHEN:-saving picked bag maps boss fight}; do
    # (The boss is at the end of act 1: that one begins there.)
    B=; [ $W = boss ] && B=--begin=high_table:7
    U=$T/$W; ARGS=($B --smoke=solo --seed=${SEED:-5} --steps=6 --shots=none --die=$W --user="$U" ${BREAK:+--break=$BREAK})
    setsid "$ROOT/scripts/play.sh" 1500 "$T/$W.log" "${ARGS[@]}" >/dev/null & P=$!; PIDS+=($P)
    if [ $W = fight ]; then
      for _ in $(seq 1200); do grep -q "fight 3 over" "$T/$W.log" 2>/dev/null && break; kill -0 $P 2>/dev/null || break; sleep 0.5; done; sleep 6
      cut $P || { echo "$W: the game was not killed"; BAD=1; continue; }; wait $P 2>/dev/null
    else
      wait $P; grep -q "SMOKE: dies $W" "$T/$W.log" || { echo "$W: this moment never came"; tail -3 "$T/$W.log"; BAD=1; continue; }
      for _ in $(seq 50); do pgrep -s $P >/dev/null || break; sleep 0.1; done
      pgrep -s $P >/dev/null && {
        # (Said by name, now and five seconds later: is it the game, or only slow to go?)
        echo "$W: something of the game goes on:"; ps -o pid,ppid,stat,etime,args -s $P | cut -c1-150
        sleep 5; echo "$W: five seconds later:"; ps -o pid,ppid,stat,etime,args -s $P | cut -c1-150; BAD=1; continue
      }
    fi
    [ $W != saving ] || [ -s "$U/characters/warden-1.tmp" ] || { echo "$W: no half-written file is left"; BAD=1; }
    cp "$U/characters/warden-1.json" "$T/$W.json" || { BAD=1; continue; }
    "$ROOT/scripts/play.sh" 400 "$T/$W-2.log" --smoke=look --user="$U" >/dev/null || { echo "$W: the next run fails"; BAD=1; }
    echo -n "$W: "; python3 "$ROOT/scripts/killed.py" "$T/$W.log" "$T/$W.json" "$T/$W-2.log" 2>&1 || BAD=1
  done
  keep; exit $BAD ;;
broken)
  # Checks for the checks: something is wrong on purpose, and the run has to fail, for that reason.
  BAD=0
  try() { # <name> <the words it has to fail with> <arguments ...>
    local n=$1 words=$2; shift 2
    [ -n "${ONLY:-}" ] && [[ " $ONLY " != *" $n "* ]] && return
    "$ROOT/scripts/play.sh" 900 "$T/$n.log" --seed=5 --steps=6 --shots=none --user="$T/$n" "$@" >"$T/$n.txt" 2>&1; local rc=$?
    if [ $rc = 0 ]; then echo "NOT NOTICED: $n"; BAD=1
    elif ! grep -qE "$words" "$T/$n.log" "$T/$n.txt"; then echo "$n: failed for another reason ($rc):"; tail -3 "$T/$n.txt"; BAD=1
    else echo "noticed: $n ($rc): $(grep -hoE "$words.{0,90}" "$T/$n.txt" "$T/$n.log" | head -1)"; fi
  }
  TAPES="$ROOT/crates/client/tests/tapes"; mkdir -p "$T/none"
  try dodge "a dodge does not begin" --smoke=look --break=dodge
  try turn "a dodge goes the wrong way" --smoke=look --break=turn
  try clothes "new clothes are not seen" --smoke=look --break=clothes
  try saves "no game has begun" --smoke=look --break=saves
  try error "on purpose" --smoke=look --break=error
  try panic "on purpose" --smoke=solo --break=panic --limit=60
  try leak "times as much as before" --smoke=maps --break=leak
  try wall "one can't see enough" --smoke=tapes --tapes="$TAPES" --break=wall
  try air "more in the air" --smoke=tapes --tapes="$TAPES" --break=air
  try unwarned "one can't see enough" --smoke=tapes --tapes="$TAPES" --break=unwarned
  try no_tapes "no tapes in" --smoke=tapes --tapes="$T/none"
  try slow "not done after" --smoke=solo --limit=25
  try nan "the hero is out of order" --smoke=solo --break=nan
  try lies "down for ten seconds" --smoke=solo --break=lies
  try bag "things are missing" --smoke=solo --break=bag
  try packrat "things are missing" --smoke=solo --player=packrat --break=bag
  try pause "the world went on behind" --smoke=solo --player=idler --break=pause
  try leaving "something was lost by leaving" --smoke=solo --player=quitter --break=leaving
  try unhurt "nothing has hurt" --smoke=solo --begin=almonry:2 --only=1 --break=unhurt
  try mute "never heard" --smoke=solo --begin=almonry:2 --only=1 --break=mute
  keep; exit $BAD ;;
tour) "$ROOT/scripts/play.sh" ${WALL:-3600} "$T/tour.log" --smoke=solo $([ -n "${GATES:-}" ] && echo --gates=1 || echo --tour=1) ${FILM:+--film=1 --out=$OUT} --begin=${BEGIN:-gatehouse:7} --seed=5 --shots=none ${QUALITY:+--quality=$QUALITY} --user="$T/u"; RC=$?; keep; exit $RC ;;
doors)
  # In the lane (a shut gate, a waystone) and in the gatehouse (stash, smith); the pictures of all doors only once.
  RC=0
  for B in ${BEGIN:-gatehouse:7 lych_lane:1}; do
    "$ROOT/scripts/play.sh" ${WALL:-1500} "$T/doors_${B%:*}.log" --smoke=solo --doors=1 --begin=$B --only=1 --seed=5 --steps=6 --pad=1 --quality=${QUALITY:-2} --user="$T/${B%:*}" ${OUT:+--out=$OUT} || RC=1
    [ $RC = 0 ] || break
  done
  keep; exit $RC ;;
tapes)
  # From the areas in which these fights are; whoever plays has things of that level.
  mkdir -p "$ROOT/crates/client/tests/tapes"; BAD=0
  for B in ${BEGIN:-cloister:4 high_table:7 threshing_hill:16 rowanfall:9}; do
    "$ROOT/scripts/play.sh" 3000 "$T/tapes_${B%:*}.log" --smoke=solo --seed=${SEED:-5} --steps=6 --shots=none --begin=$B --only=1 --limit=1500 --tapes="$ROOT/crates/client/tests/tapes" --user="$T/${B%:*}" || BAD=1
  done
  keep; exit $BAD ;;
area)
  # One area: scripts/smoke.sh area almonry:2 [outdir]
  B=${2:?which area, and what level}; OUT=${3:-}; [ -n "$OUT" ] && OUT=$(realpath -m "$OUT") && mkdir -p "$OUT"
  "$ROOT/scripts/play.sh" 3600 "$T/area_${B%:*}.log" --smoke=solo --seed=${SEED:-5} --steps=${STEPS:-6} --begin=$B --only=1 --limit=${LIMIT:-1500} ${QUALITY:+--quality=$QUALITY} --shots=${SHOTS:-none} --user="$T/u" ${OUT:+--out=$OUT}; RC=$?; keep; exit $RC ;;
solo | hurt | thorough | weak)
  P=$WHAT; [ "$WHAT" = solo ] && P=good; [ "$WHAT" = hurt ] && P=careless; old "$T/u" "${OLD:-}"
  "$ROOT/scripts/play.sh" ${WALL:-9000} "$T/$WHAT.log" --smoke=solo --seed=5 --steps=${STEPS:-6} --player=$P ${BEGIN:+--begin=$BEGIN} ${WEARS:+--wears=1} ${BLIND:+--blind=1} ${QUALITY:+--quality=$QUALITY} ${ACTS:+--acts=all} ${DRAFT:+--draft=$DRAFT} ${SHOTS:+--shots=$SHOTS} --limit=${LIMIT:-6000} --user="$T/u" ${OUT:+--out=$OUT}; RC=$?; keep; exit $RC ;;
players)
  # Everybody in turn, those who play badly too; what they went through ends up in one table.
  [ -n "$OUT" ] || { OUT=$ROOT/out/players; mkdir -p "$OUT"; }
  rm -f "$OUT"/report-*.json; BAD=0
  for P in ${PLAYERS:-good careless idler masher pad desk quitter packrat}; do
    "$ROOT/scripts/play.sh" 2400 "$T/$P.log" --smoke=solo --player=$P --seed=${SEED:-5} --steps=6 --begin=${BEGIN:-almonry:2} --only=1 --shots=${SHOTS:-behind_20,behind_21} --limit=1800 --user="$T/$P" --out="$OUT" || { BAD=1; echo "$P FAILED"; }
  done
  keep; python3 "$ROOT/scripts/players.py" "$OUT" | tee "$OUT/players.md"; exit $BAD ;;
together|trade|story)
  if [ -n "${ONLINE:-}" ]; then
    # ONLINE=1: over the server this game was built for (or LILYPAD_SERVER). See .github/workflows/online.yml.
    echo "over the real server"
  else
    TARGET=${CARGO_TARGET_DIR:-$ROOT/target}/debug/examples/pond; [ -x "$TARGET" ] || { echo "first: cargo build -p knell-client --example pond"; exit 1; }
    setsid "$TARGET" "$T/pond" >"$T/pond.log" 2>&1 & PIDS+=($!)
    for _ in $(seq 100); do [ -s "$T/pond" ] && break; sleep 0.1; done; [ -s "$T/pond" ] || { echo "no lilypad server"; exit 1; }
    export LILYPAD_SERVER; LILYPAD_SERVER=$(cat "$T/pond")
  fi
  export RES=${RES:-960x540} LP_NUM_THREADS=2
  client() { setsid "$ROOT/scripts/play.sh" ${WALL:-900} "$T/$1.log" --smoke="$2" --quality=${QUALITY:-0} --limit=${LIMIT:-520} --seed="$3" --cloak="$4" --user="$T/${5:-$1}" --player="${PLAYER:-good}" --code-file="$T/code" ${MORE:-} ${OUT:+--out=$OUT/$1} & PIDS+=($!); }
  heard() { for _ in $(seq 600); do grep -q "$2" "$T/$1.log" 2>/dev/null && return 0; sleep 0.5; done; echo "not heard in $1: $2"; keep; exit 1; }
  [ -n "$OUT" ] && mkdir -p "$OUT"/{ada,bryn,bryn_again,cyd,dara}
  now() { date +%s%3N; }
  if [ "$WHAT" = trade ]; then
    # Who dies when: nobody; the guest or the host before their part is written, after it, when they have said so, and when they hear the
    # end; the host also before and after writing down that the trade counts.
    BAD=0
    # First that it works: plainly, with a pad, with a full bag, with one of them in another area, and two pairs at once.
    trades() {
      local D=$T/$1; shift; mkdir -p "$D"; rm -f "$T/code"; local P N=() R=0
      for P in "$@"; do
        local ME=${P%%:*} ROLE=join; [ "$ME" = ada ] && ROLE=host
        MORE="--begin=${AT_AREA:-gatehouse:7} ${P#*:}" client "$ME" $ROLE 5 3 "${D##*/}/$ME"; N+=("${PIDS[-1]}:$ME")
      done
      for P in "${N[@]}"; do heard "${P#*:}" "a friend is here"; cp "$D/${P#*:}/characters/warden-1.json" "$D/${P#*:}.before.json"; done
      for P in "${N[@]}"; do wait "${P%%:*}" || { echo "${D##*/}: ${P#*:} failed"; R=1; }; mv "$T/${P#*:}.log" "$T/${D##*/}-${P#*:}.log"; done; keep
      set -- "${N[@]#*:}"
      while [ $# -gt 1 ]; do echo -n "${D##*/}: "; "$ROOT/scripts/trade.py" "$D/$1.before.json" "$D/$2.before.json" "$D/$1/characters/warden-1.json" "$D/$2/characters/warden-1.json" ${EARNS:-} || R=1; shift 2; done
      return $R
    }
    for W in ${HOW-pad full far four fight}; do
      case $W in
      four) trades four "ada:--trade=1 --name=Ada --friend=Bryn" "bryn:--trade=1 --name=Bryn --friend=Ada" "cyd:--trade=1 --name=Cyd --friend=Dara" "dara:--trade=1 --name=Dara --friend=Cyd" || BAD=1 ;;
      pad) trades pad "ada:--trade=1 --pad=1" "bryn:--trade=1 --pad=1" || BAD=1 ;;
      fight) AT_AREA=almonry:7 EARNS=--earns trades fight "ada:--trade=fight" "bryn:--trade=fight" || BAD=1 ;;
      full|far) trades $W "ada:--trade=$W" "bryn:--trade=$W" || BAD=1 ;;
      esac
    done
    for W in ${WHEN-none bryn:aside bryn:held bryn:said bryn:done ada:aside ada:held ada:said ada:log ada:logged ada:done}; do
      WHO=${W%:*}; AT=${W#*:}; D=$T/$WHO-$AT; mkdir -p "$D"; rm -f "$T/code"; A=; B=; H=cut; [ "$WHO" = none ] && H=1
      [ "$WHO" = ada ] && A=--die=trade_$AT; [ "$WHO" = bryn ] && B=--die=trade_$AT
      MORE="--begin=gatehouse:7 --trade=$H $A" client ada host 5 3 "$WHO-$AT/ada"; ADA=${PIDS[-1]}
      MORE="--begin=gatehouse:7 --trade=$H $B" client bryn join 9 2 "$WHO-$AT/bryn"; BRYN=${PIDS[-1]}
      # (Before anything has changed hands.)
      heard ada "a friend is here"; heard bryn "a friend is here"
      for P in ada bryn; do cp "$D/$P/characters/warden-1.json" "$D/$P.before.json"; done
      wait "$ADA"; RA=$?; wait "$BRYN"; RB=$?
      for P in ada bryn; do mv "$T/$P.log" "$T/$WHO-$AT-$P.log"; done; keep
      if [ "$WHO" = none ]; then [ $RA = 0 ] && [ $RB = 0 ] || { echo "$W: host $RA, guest $RB"; BAD=1; continue; }
      else
        grep -q "SMOKE: dies $AT" "$T/$WHO-$AT-$WHO.log" || { echo "$W: nobody was killed"; BAD=1; continue; }
        # Whoever is left goes on, and is not caught behind the table.
        LEFT=ada; [ "$WHO" = ada ] && LEFT=bryn
        grep -q "SMOKE ok" "$T/$WHO-$AT-$LEFT.log" || { echo "$W: $LEFT does not go on"; BAD=1; }
        rm -f "$T/code"
        MORE=--trade=meet client ada host 5 3 "$WHO-$AT/ada"; ADA=${PIDS[-1]}
        MORE=--trade=meet client bryn join 9 2 "$WHO-$AT/bryn"; BRYN=${PIDS[-1]}
        wait "$ADA"; RA=$?; wait "$BRYN"; RB=$?
        for P in ada bryn; do mv "$T/$P.log" "$T/$WHO-$AT-$P-again.log"; done; keep
        [ $RA = 0 ] && [ $RB = 0 ] || { echo "$W: the next time: host $RA, guest $RB"; BAD=1; }
      fi
      echo -n "$W: "; "$ROOT/scripts/trade.py" "$D/ada.before.json" "$D/bryn.before.json" "$D/ada/characters/warden-1.json" "$D/bryn/characters/warden-1.json" || BAD=1
    done
    exit $BAD
  fi
  if [ "$WHAT" = story ]; then
    B=${BEGIN:-tithe_barn:15}; N=(); BAD=0; read -r OLD_A OLD_B <<<"${OLD:-}"; old "$T/ada" "$OLD_A"; old "$T/bryn" "$OLD_B"
    for P in "ada host 5 3" "bryn join 9 2" "cyd join 11 1" "dara join 13 0"; do
      [ ${#N[@]} -gt ${FRIENDS:-1} ] && break
      set -- $P; AT=--begin=$B; [ -d "$T/$1/characters" ] && AT=
      MORE="$AT --until=${UNTIL:-tithe_barn/flight,threshing_hill/cup} ${STEPS:+--steps=$STEPS}" client "$@"; N+=("${PIDS[-1]}:$1")
    done
    if [ -n "${CUT:-}" ]; then
      # The guest is killed as soon as this step is done: it is theirs. They come back and see the rest through.
      BRYN=${N[1]%%:*}
      for _ in $(seq ${WALL:-900}); do grep -q "step $CUT done" "$T/bryn.log" && break; sleep 1; done
      sleep 0.7; cut "$BRYN" || { echo "the guest was not killed"; BAD=1; }
      python3 -c 'import json, sys; sys.exit(sys.argv[2] not in json.load(open(sys.argv[1]))["save"]["story"])' "$T/bryn/characters/warden-1.json" "$CUT" \
        && echo "bryn has kept $CUT" || { echo "bryn has lost $CUT"; BAD=1; }
      MORE="--until=${AFTER:-threshing_hill/cup}" client bryn_again join 9 2 bryn; N[1]=${PIDS[-1]}:bryn_again
    fi
    for P in "${N[@]}"; do wait "${P%%:*}" || { echo "${P#*:} failed"; BAD=1; }; grep -hE "SMOKE( ok|: step| FAILED)" "$T/${P#*:}.log" | sed "s/^/${P#*:}: /"; done
    keep; exit $((BAD + ${LEAK:-0}))
  fi
  if [ -n "${GUEST:-}" ] && [ -n "${LEAVES:-}" ]; then
    # LEAVES=60: the guest goes by the menu after so many seconds, and begins again alone: their story is still their own.
    MORE=--begin=${HOST:-threshing_hill:16} client ada host 5 3; ADA=${PIDS[-1]}
    MORE="--begin=$GUEST --parts=$LEAVES" client bryn join 9 2; BRYN=${PIDS[-1]}
    # (As they were before they knew each other.)
    heard bryn "begins at level"; cp "$T/bryn/characters/warden-1.json" "$T/before.json"
    grep -q "a friend is here" "$T/bryn.log" && { echo "copied too late"; keep; exit 1; }
    heard bryn "a friend is here"; wait "$BRYN"; RB=$?; cp "$T/bryn/characters/warden-1.json" "$T/left.json"; heard ada "the friend is lost"
    "$ROOT/scripts/play.sh" 400 "$T/bryn_alone.log" --smoke=look --user="$T/bryn" >/dev/null; RL=$?
    cut "$ADA"; keep; cp "$T"/{before,left}.json "$OUT/" 2>/dev/null; cp "$T/bryn/characters/warden-1.json" "$OUT/alone.json" 2>/dev/null
    python3 "$ROOT/scripts/story.py" "$GUEST" "$T/before.json" "$T/left.json" own; RC=$?
    python3 "$ROOT/scripts/story.py" "$GUEST" "$T/before.json" "$T/bryn/characters/warden-1.json" own almonry/iron; RD=$? # (which --smoke=look does itself)
    echo "guest $RB, alone again $RL, stories $RC $RD"; exit $((RB + RL + RC + RD))
  fi
  if [ -n "${GUEST:-}" ]; then
    # They are at different points of the story: HOST=almonry:2 GUEST=cloister:4. The guest is killed, too, and comes back.
    python="python3 $ROOT/scripts/story.py"
    MORE=--begin=${HOST:-lych_lane:1} client ada host 5 3; ADA=${PIDS[-1]}
    MORE=--begin=$GUEST client bryn join 9 2; BRYN=${PIDS[-1]}
    heard bryn "a friend is here"; cp "$T/bryn/characters/warden-1.json" "$T/before.json"; sleep 25
    cut "$BRYN" || { echo "the guest was not killed"; keep; exit 1; }
    cp "$T/bryn/characters/warden-1.json" "$T/killed.json"; heard ada "the friend is lost"
    $python "$GUEST" "$T/before.json" "$T/killed.json" || { keep; exit 1; }
    client bryn_again join 9 2 bryn; AGAIN=${PIDS[-1]}
    wait "$ADA"; RA=$?; wait "$AGAIN"; RB=$?; keep
    $python "$GUEST" "$T/killed.json" "$T/bryn/characters/warden-1.json"; RC=$?
    $python "${HOST:-lych_lane:1}" "$T/ada/characters/warden-1.json" "$T/ada/characters/warden-1.json"; RD=$?
    echo "host $RA, guest $RB, stories $RC $RD"; exit $((RA + RB + RC + RD))
  fi
  if [ -n "${ORPHAN:-}" ]; then
    # It is the host who is killed: the guest has to go on alone.
    client ada host 5 3; ADA=${PIDS[-1]}; MORE=--orphan=1; client bryn join 9 2; BRYN=${PIDS[-1]}
    heard ada "a friend is here"; heard bryn "a friend is here"; sleep 10; FROM=$(now)
    cut "$ADA" || { echo "the host was not killed"; keep; exit 1; }
    for _ in $(seq 1200); do grep -q "goes on alone" "$T/bryn.log" && break; sleep 0.05; done
    grep -q "goes on alone" "$T/bryn.log" || { echo "the guest does not go on alone within a minute"; keep; exit 1; }
    echo "the guest goes on alone $(($(now) - FROM)) ms after the host was killed"
    wait "$BRYN"; RB=$?; keep; echo "guest $RB"; exit $RB
  fi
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
  echo "host $RA, guest $RB"; [ $RA = 0 ] && [ $RB = 0 ] && [ -z "${LEAK:-}" ] ;;
*) sed -n 2,25p "$0"; exit 1 ;;
esac
