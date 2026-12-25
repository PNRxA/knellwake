#!/bin/bash
# A folder that can be played on another computer, to try the game out. Not a release: it brings the whole engine along instead of an export.
#   scripts/testbuild.sh linux|windows <library> [Godot archive to download, or - for the installed one]
set -euo pipefail
NAME=$1; LIB=$2; ZIP=${3:--}; ROOT=$(cd "$(dirname "$0")/.." && pwd); OUT=$ROOT/out/testbuild/$NAME; V=${GODOT:-4.7.1}
rm -rf "$OUT"; mkdir -p "$OUT/game/bin" "$ROOT/out"; touch "$ROOT/out/.gdignore"
if [ "$ZIP" = - ]; then cp "$(command -v godot)" "$OUT/knellwake-engine"
else
  D=$(mktemp -d); curl -fsSLo "$D/g.zip" "https://github.com/godotengine/godot/releases/download/$V-stable/$ZIP"; unzip -q "$D/g.zip" -d "$D/g"
  if [ "$NAME" = windows ]; then cp "$(ls "$D"/g/*.exe | grep -v console | head -1)" "$OUT/knellwake-engine.exe"; else cp "$D"/g/Godot* "$OUT/knellwake-engine"; fi
fi
cp -r "$ROOT/godot/project.godot" "$ROOT/godot/knell.gdextension" "$ROOT/godot/assets" "$ROOT/godot/data" "$ROOT/godot/shaders" "$ROOT/godot/scenes" "$OUT/game/"
cp "$LIB" "$OUT/game/bin/"; mkdir -p "$OUT/game/.godot"; echo "res://knell.gdextension" >"$OUT/game/.godot/extension_list.cfg"
cp "$ROOT/LICENSE" "$ROOT/LICENSE-AUDIO.md" "$ROOT/docs/PLAYING.md" "$OUT/"
if [ "$NAME" = windows ]; then
  printf '@echo off\r\ncd /d "%%~dp0"\r\nif not exist game\\.godot\\imported knellwake-engine.exe --headless --path game --import\r\nstart "" knellwake-engine.exe --path game\r\n' >"$OUT/Knellwake.bat"
else
  printf '#!/bin/sh\ncd "$(dirname "$0")" || exit 1\n[ -d game/.godot/imported ] || ./knellwake-engine --headless --path game --import\nexec ./knellwake-engine --path game "$@"\n' >"$OUT/knellwake.sh"
  chmod +x "$OUT/knellwake.sh" "$OUT/knellwake-engine"
fi
du -sh "$OUT"
