#!/usr/bin/env bash
# The checks every pull request has to pass, the same here and on GitHub.
#   tools/check.sh              the quick ones, one after the other
#   tools/check.sh spelling     one of them, or several
# A new check is a function that does it, and a line in `advice` that says what to do when it fails.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1

# In order of how soon they answer.
QUICK=(spelling format robot lint)

format() { cargo fmt --all --check; }
lint() { cargo clippy --locked --workspace --all-targets -- -D warnings; }
robot() {
    cargo test --locked -p road -p car -p robot -p sound -p traffic -p flashes -p pictures -- --nocapture &&
        node web/pacer.test.mjs
}
# Says how much the picture changed. A change isn't a fault; it only fails if there's no picture.
pictures() {
    tools/pictures.sh ${BASE:+"$BASE"} || return 1
    if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
        {
            printf '### What this changes in the picture\n\n'
            cat target/pictures/table.md
            printf '\nBefore, after and the difference side by side: `pictures`, under Artifacts. A change is no fault; it is there to see whether it is the one you meant.\n'
        } >>"$GITHUB_STEP_SUMMARY"
    fi
}
# The whole lap, frame by frame: about 20 minutes of processor time.
flashes() {
    cargo build --locked -p long-road && tools/flashes.sh
}
web() { web/build.sh && node web/shot.mjs web 320x180; }
spelling() {
    local typos
    typos=$(command -v typos || fetch_typos) || return 1
    "$typos"
}

# What to do next. One or two sentences: what's wrong, and the command or file that helps.
advice() {
    case $1 in
    format) echo "The code isn't laid out as rustfmt does it. Run 'cargo fmt --all' and commit what it changed." ;;
    lint) echo "Clippy found something; above, each 'error' names the file and line, and mostly says what to write instead. The limits are in Cargo.toml and clippy.toml. Too long or too complex: move a part into a function or file of its own." ;;
    robot) echo "A test failed; look above for 'panicked' and 'FAILED'. They need no screen: 'cargo test -p road -p robot' says at which metre of the road something is wrong, '-p car' how the car drives, '-p traffic' how the others get on." ;;
    web) echo "It doesn't build for the browser, or doesn't run there; the last lines above say which. On GitHub, the pictures it took are under 'Artifacts' on the run's page. Here: 'web/build.sh', then 'node web/shot.mjs out'." ;;
    pictures) echo "The game couldn't take one of its pictures; above is what it said, often a shader's error with its line. Take that one alone: 'cargo run -p long-road -- --screenshot out.png --at 3860'. The places are listed in tools/pictures.sh." ;;
    flashes) echo "Something flashes three times or more within a second over a quarter of the picture, which can give some people a seizure. Above, the drives with 3 or more: the metre where it began and the second when it was worst. Let a big light come once and fade, wait longer before the next, or make it cover less of the picture: Storm::flash in game/src/storm.rs does the first. If a drive says 'nothing came out', the game stopped: run that line of tools/flashes.sh alone." ;;
    spelling) echo "A word looks misspelt; above is where, and what it may be meant to be. Correct it, or if it's right, add it to typos.toml with what it means." ;;
    *) echo "Look above for the first error." ;;
    esac
}

# The spelling checker, one small file, into target/ where nothing else is touched.
fetch_typos() {
    local version=v1.53.0 machine sum place
    machine=$(uname -m)
    case "$(uname -s) $machine" in
    "Linux x86_64") sum=e9f7ad767336661a22b4977e929bdb8fef3d3d1ddb630e0cace651058e762681 ;;
    "Linux aarch64") sum=836dc050ba38f728ec8ed35ecb6d47d2959a8a6a9f22003c2dac0e08e605f7e6 ;;
    *) echo "Install the spelling checker first: cargo install typos-cli --locked" >&2; return 1 ;;
    esac
    place=target/typos-$version
    if [ ! -x "$place/typos" ]; then
        mkdir -p "$place"
        curl -sSfL --retry 5 --retry-all-errors -o "$place/typos.tar.gz" \
            "https://github.com/crate-ci/typos/releases/download/$version/typos-$version-$machine-unknown-linux-musl.tar.gz" &&
            echo "$sum  $place/typos.tar.gz" | sha256sum --check --quiet >&2 &&
            tar -xzf "$place/typos.tar.gz" -C "$place" ./typos || return 1
    fi
    echo "$place/typos"
}

failed=()
for check in "${@:-${QUICK[@]}}"; do
    if ! declare -F "$check" >/dev/null || [[ $check == advice || $check == fetch_typos ]]; then
        echo "There's no check called '$check'. The quick ones: ${QUICK[*]}; and: pictures web" >&2
        exit 2
    fi
    echo "== $check"
    "$check" && continue
    failed+=("$check")
    printf '\n%s failed. What to do next:\n%s\nThe same check on your computer: tools/check.sh %s\n\n' "$check" "$(advice "$check")" "$check"
    # GitHub shows the first on the pull request, and the second on the run's page.
    if [ -n "${GITHUB_ACTIONS:-}" ]; then
        echo "::error title=$check failed: what to do next::$(advice "$check") The same check on your computer: tools/check.sh $check"
        printf '### %s failed\n\n%s\n\nThe same check on your computer: `tools/check.sh %s`\n' "$check" "$(advice "$check")" "$check" >>"$GITHUB_STEP_SUMMARY"
    fi
done
[ ${#failed[@]} -eq 0 ] && echo "All good." || { echo "Failed: ${failed[*]}"; exit 1; }
