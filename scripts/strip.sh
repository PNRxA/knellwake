#!/bin/bash
# strip.sh <framesdir> <out.png> [columns] [tile width] [every nth] [first] [count] : contact sheet, to judge motion
set -euo pipefail
D=$1; O=$2; C=${3:-6}; W=${4:-320}; N=${5:-1}; F=${6:-0}; CNT=${7:-1000}; T=$(find "$D" -maxdepth 1 -name 'f??????.png' | wc -l); L=$(( (T-F+N-1)/N )); [ $L -gt $CNT ] && L=$CNT
ffmpeg -nostdin -y -loglevel error -start_number $F -i "$D/f%06d.png" -vf "select='not(mod(n,$N))',${CROP:+crop=$CROP,}scale=$W:-2:flags=neighbor,tile=${C}x$(( (L+C-1)/C )):padding=3:color=black" -frames:v 1 -fps_mode passthrough "$O"
