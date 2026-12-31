#!/usr/bin/env bash
# dist/ as it goes online, into site/. The page stays at the top, and all it loads lies in a folder
# with the commit's name, so that nobody's browser ever mixes the files of two builds.
set -euo pipefail
cd "$(dirname "$0")/.."

build=${GITHUB_SHA:-$(git rev-parse HEAD)}
build=${build:0:12}
rm -rf site
mkdir site
cp -R dist "site/$build"
rm "site/$build/index.html"
sed "s#^<head>\$#<head><base href=\"./$build/\">#" dist/index.html >site/index.html
grep -q "<base href=\"./$build/\">" site/index.html
# What a link to the game shows in a chat.
cp docs/view.jpg site/view.jpg
