#!/usr/bin/env bash
# dist/ as it goes online, into site/. The page stays at the top, and all it loads lies in a folder
# named after what's in them: nobody's browser mixes the files of two builds, and a merge that leaves
# the game as it was makes nobody load it again.
set -euo pipefail
cd "$(dirname "$0")/.."

build=$(cat dist/* | shasum | cut -c1-12)
rm -rf site
mkdir site
cp -R dist "site/$build"
rm "site/$build/index.html"
sed "s#^<head>\$#<head><base href=\"./$build/\">#" dist/index.html >site/index.html
grep -q "<base href=\"./$build/\">" site/index.html
# What a link to the game shows in a chat.
cp docs/view.jpg site/view.jpg
