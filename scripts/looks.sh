#!/bin/bash
# Mockups of other looks (throwaway): scripts/looks.sh <a|b|c> <night|day|layout> <out.png> [k=v ...]
ROOT=$(cd "$(dirname "$0")/.." && pwd); LIB=${CARGO_TARGET_DIR:-$ROOT/target}/debug/libknell_client.so
exec 9>/tmp/knell.render; flock 9; cmp -s "$LIB" "$ROOT/godot/bin/libknell_client.so" || cp "$LIB" "$ROOT/godot/bin/"
export VK_ICD_FILENAMES=${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}
timeout -k 5 500 xvfb-run -a -s "-screen 0 1920x1080x24" godot --path "$ROOT/godot" --resolution 1920x1080 --fixed-fps 30 --disable-vsync --audio-driver Dummy res://looks/looks.tscn -- "$@" 2>&1 9>&- | grep -E 'ERROR|error|rror:|looks|gd:[0-9]' | head -${LOGLINES:-12} | cut -c1-240
