#!/usr/bin/env bash
# What a change does to the picture: takes the same pictures with main's game and with yours, and
# says how much each differs. Needs no screen and no graphics card, only a Vulkan driver such as
# Mesa's. `tools/check.sh pictures` runs it.
#   tools/pictures.sh            against the commit your branch left main at
#   tools/pictures.sh COMMIT     against another one
# Afterwards: target/pictures/changed/ has before, after and the difference side by side.
set -euo pipefail
cd "$(dirname "$0")/.."

# name: what to picture. Add a line for a place that yours changes, or that nobody should break.
PLACES=(
    "1-lake: --at 100 --weather 0,0,0,0 --others 12"
    "1-woods: --at 785 --weather 0,0,0,0"
    "1-bonnet: --at 300 --weather 0,0,0,0 --view bonnet --hud yes"
    "2-dusk: --at 2000 --weather 0.45,0,0,0 --others 14"
    "3-storm: --at 3860 --weather 0.5,1,1,0.3 --others 12"
    "3-night: --at 4850 --weather 1,0,0.2,0"
    "car-dented: --at 100 --weather 0,0,0,0 --orbit 150,14,6 --crash tree --after 5"
    "car-other: --at 100 --weather 0,0,0,0 --orbit 30,10,7 --others 12 --whom 1 --looks 0"
)
SIZE=${SIZE:-480x270}

all=$PWD/target/pictures
base=$(git rev-parse "${1:-$(git merge-base origin/main HEAD)}")
# Main's game stays here for the next time.
games=${GAMES:-$all/games}
mkdir -p "$all" "$games"

# Builds the game in the folder $1 and copies it to $2. Both share target/, so that the engine is
# built once.
build() {
    local name
    # It was called something else once.
    name=$(sed -n 's/^name = "\(.*\)"/\1/p' "$1/game/Cargo.toml" | head -1)
    (cd "$1" && CARGO_TARGET_DIR="$all/../" cargo build --locked -q -p "$name") &&
        cp "target/debug/$name" "$2"
}
# All pictures by the game $1, into the folder $2, two at a time.
take() {
    rm -rf "$2" && mkdir -p "$2"
    printf '%s\n' "${PLACES[@]}" | xargs -P 2 -I{} bash -c '
        place=$3; name=${place%%:*}
        read -ra how <<<"${place#*:}"
        timeout 300 "$1" --screenshot "$2/$name.png" --size "$4" --frames 12 "${how[@]}" >"$2/$name.txt" 2>&1
        [ -s "$2/$name.png" ] || { echo "No picture of $name; the game said:"; tail -15 "$2/$name.txt"; exit 1; } >&2
    ' take "$1" "$2" {} "$SIZE"
}

before=$games/$base
if [ ! -x "$before" ]; then
    echo "Building the game as it was at ${base:0:7}"
    git worktree add --force --detach "$all/source" "$base" >/dev/null
    # A main that doesn't build is no reason to turn down what repairs it.
    build "$all/source" "$before" || echo "Main doesn't build at ${base:0:7}, so there's nothing to compare with."
    git worktree remove --force "$all/source"
fi
if [ "$base" = "$(git rev-parse HEAD)" ] && git diff --quiet HEAD; then
    [ -x "$before" ] || exit 1
    echo "Nothing changed since ${base:0:7}. Its game is there for whatever comes next."
    exit
fi
build . "$all/yours"
# What only your game can picture is new, not wrong.
rm -rf "$all/before" && mkdir -p "$all/before"
[ ! -x "$before" ] || take "$before" "$all/before" || echo "The game before yours can't take those; yours has to."
take "$all/yours" "$all/after"
rm -rf "$all/changed"
cargo run --locked -q -p pictures -- "$all/before" "$all/after" "$all/changed" | tee "$all/table.md"
