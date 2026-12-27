#!/bin/bash
# Stills of the look proposals: scripts/look.sh <area> <x,z> <out.png> [WxH] [seconds] [scene and more ...]
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd); T=$(mktemp -d); trap 'rm -rf "$T"' EXIT; A=$1; P=$2; O=$3; R=${4:-1920x1080}; S=${5:-2.0}; C=${6:-tour}; shift $(($#<6?$#:6))
"$ROOT/scripts/render.sh" "$C" "$T" "$R" --area="$A" --at="$P" --times="$S" "$@" | grep -v _free_rids || true
mkdir -p "$(dirname "$O")"; mv "$T"/t*.png "$O"
