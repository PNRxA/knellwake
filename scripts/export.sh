#!/bin/bash
# Exports the game for one system and packs it, and the server, into out/release/*.zip, each with one folder in it.
#   [GODOT=/path/to/godot] scripts/export.sh linux-x86_64|windows-x86_64|macos-universal [folder with the built library and server]
# The folder is cargo's target/release if none is named. Godot needs its export template (scripts/templates.py), and to load the
# project a library in godot/bin for the system this runs on, which is the same one if it runs on what it exports for.
set -euo pipefail
cd "$(dirname "$0")/.."
PLATFORM=${1:?see the top of this file}; NATIVE=${2:-${CARGO_TARGET_DIR:-target}/release}; GODOT=${GODOT:-godot}
SERVER=knell-server
case $PLATFORM in
linux-x86_64) PRESET=Linux LIB=libknell_client.so EXE=knellwake.x86_64 ;;
windows-x86_64) PRESET=Windows LIB=knell_client.dll EXE=knellwake.exe SERVER=knell-server.exe ;;
macos-universal) PRESET=macOS LIB=libknell_client.dylib EXE= ;;
*) echo "unknown: $PLATFORM"; exit 2 ;;
esac
PY=$(command -v python3 || command -v python)
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | tr -d '\r')
GAME=knellwake-$VERSION-$PLATFORM; HOST=knellwake-server-$VERSION-$PLATFORM
rm -rf out/stage; mkdir -p "out/stage/$GAME" "out/stage/$HOST" out/release godot/bin

cp "$NATIVE/$LIB" godot/bin/
"$PY" scripts/third_party.py game "$PLATFORM" godot/bin/THIRD_PARTY.txt --godot "$GODOT"
"$PY" scripts/third_party.py server "$PLATFORM" "out/stage/$HOST/THIRD_PARTY.txt"

# Godot 4.7.1 crashes while it shuts down after the first import of any project with an extension, when all work is done. So the first
# run may fail; the second one, which finds everything imported, has to end well.
"$GODOT" --headless --path godot --import || echo "first import ended with $?"
"$GODOT" --headless --path godot --import
if [ -n "$EXE" ]; then
  "$GODOT" --headless --path godot --export-release "$PRESET" "../out/stage/$GAME/$EXE"
else
  # The .app comes in an archive of its own.
  "$GODOT" --headless --path godot --export-release "$PRESET" ../out/stage/app.zip
  unzip -q out/stage/app.zip -d "out/stage/$GAME"
fi

cp godot/bin/THIRD_PARTY.txt LICENSE LICENSE-AUDIO.md docs/PLAYING.md "out/stage/$GAME/"
cp "$NATIVE/$SERVER" LICENSE "out/stage/$HOST/"
for D in "$GAME" "$HOST"; do
  # (Python's zip, as Windows has no other. It keeps the permission to run.)
  (cd out/stage && "$PY" -m zipfile -c "../release/$D.zip" "$D")
done
rm -rf out/stage
ls -l out/release
