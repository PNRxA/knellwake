# just <what>. Needs Rust, Godot 4.7.1 as `godot`, and for the runs without a screen xvfb and a software Vulkan driver.
lib := env("CARGO_TARGET_DIR", justfile_directory() / "target") / "debug/libknell_client.so"

# Build and play
play *args: build
    godot --path godot -- {{args}}

build:
    cargo build -p knell-client
    mkdir -p godot/bin && cp {{lib}} godot/bin/
    # (Godot 4.7.1 crashes at the end of the first import of a project with an extension; the work is done by then.)
    [ -d godot/.godot/imported ] || godot --headless --path godot --import || godot --headless --path godot --import

# What has to pass before a commit
check:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace

# The real client plays itself: short, solo, hurt, players, together
smoke what="short" out="out/smoke": build
    cargo build -p knell-client --example pond
    scripts/smoke.sh {{what}} {{out}}

# A server for friends in the same house
serve *args:
    cargo run -p knell-server -- {{args}}

# After a change of godot/data/<area>.json or godot/assets/areas/<area>.json (python3 with numpy, scipy, pillow)
area name="cloister":
    cd tools/artgen && python3 area.py {{name}}.json
