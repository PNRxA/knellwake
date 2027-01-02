#!/bin/bash
# Rebuilds everything in godot/assets/gen (python3 with numpy, scipy, pillow, fonttools). Order matters: the palette names the ramps the others use.
set -euo pipefail
cd "$(dirname "$0")"; mkdir -p ../../godot/assets/gen/{mesh,tex,area}
for f in palette sprites icons font anim figures outfits flask props graveprops breakprops laneprops homeprops placeprops wayprops landprops saltprops beasts saltfolk people choirfolk roadfolk roadprops orchardfolk orchardprops reeve rookfolk barnprops oldhouses halls cloisters stacks graves hightable undercroft loose ironwork tableprops pells tidefolk shorefolk portraits area; do echo "== $f"; python3 -W ignore $f.py; done
