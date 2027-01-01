#!/usr/bin/env bash
# Builds the engine simulator without its window, on Linux, into a folder outside the repository:
#   tools/revs/build.sh FOLDER
# engine-sim by AngeTheGreat (MIT), and the renderer without a window from tesla-pi (BSD 3-Clause), both
# fetched at a fixed commit. Needs: clang cmake flex bison libfl-dev libboost-filesystem-dev
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$1" && cd "$1"
at() { # FOLDER REPOSITORY COMMIT
    [ -d "$1/.git" ] && return
    git init -q "$1"
    git -C "$1" fetch -q --depth 1 "https://github.com/$2" "$3"
    git -C "$1" checkout -q FETCH_HEAD
}
at sim ange-yaghi/engine-sim 85f7c3b959a908ed5232ede4f1a4ac7eafe6b630
parts=sim/dependencies/submodules
at $parts/piranha ange-yaghi/piranha 432f0b122bb1663b686c553c7e7269300afac3bc
at $parts/simple-2d-constraint-solver ange-yaghi/simple-2d-constraint-solver e009f4ff1c9c4c5874e865e893cdb62e208fb2b3
at $parts/csv-io ange-yaghi/csv-io 2112c55e1e831c8f7a1b91de23722b7926ad3d00
at tesla elwinchia/tesla-pi ae0c236e2b50c7ea620ae688877307b8a89ed63d

renderer=tesla/scripts/engine-sim
# Each bank's pipe alone: ES_ONLY=0 or 1 leaves the other one silent.
sed -i 's|(float)ir->getVolume(), i)|getenv("ES_ONLY") \&\& std::atoi(getenv("ES_ONLY")) != i ? 0.0f : (float)ir->getVolume(), i)|' $renderer/render.cpp
grep -q ES_ONLY $renderer/render.cpp
# The same script is meant for a Mac; two more changes for Linux.
sed -i "s/sed -i ''/sed -i/" $renderer/make-tree.sh
sh $renderer/make-tree.sh sim tree
sed -i 's/ fpclassify(/ std::fpclassify(/; s/(fpclassify(/(std::fpclassify(/' tree/src/synthesizer.cpp
mkdir -p shim && cp /usr/include/FlexLexer.h shim/
cmake -S $renderer -B build -DES_TREE="$PWD/tree" -DES_SHIM="$PWD/shim" -DCMAKE_CXX_COMPILER=clang++ \
    -DCMAKE_CXX_FLAGS="-include cstring -include cmath" -Wno-dev >/dev/null
cmake --build build -j "${JOBS:-4}"
cp "$here"/*.mr sim/assets/
echo "$PWD/build/es-render"
