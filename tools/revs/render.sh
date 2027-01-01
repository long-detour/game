#!/usr/bin/env bash
# Runs an engine at steady revs, pulling and with the foot lifted, each bank's pipe alone:
#   tools/revs/render.sh FOLDER ENGINE OUT "RPM RPM .." PULL LIFT
# FOLDER is build.sh's, ENGINE one of the .mr files here. PULL and LIFT are how loud: no step may clip.
set -euo pipefail
folder=$(cd "$1" && pwd) engine=$2
mkdir -p "$3" && out=$(cd "$3" && pwd)
# The pipe without any exhaust or room behind it: pack.py adds that, evenly for all steps.
python3 - "$folder/click.wav" <<'PY'
import struct, sys, wave
with wave.open(sys.argv[1], "wb") as click:
    click.setparams((1, 2, 44100, 64, "NONE", ""))
    click.writeframes(struct.pack("<64h", 32767, *[0] * 63))
PY
export ES_SYNC=1 ES_CONV=1 ES_IR=$folder/click.wav
cd "$folder/sim"
for rpm in $4; do
    long=$(python3 -c "print(round(max(1.9, 18 * 120 / $rpm + 0.5), 2))")
    for load in 1 0; do
        gain=$5 && [ "$load" = 1 ] || gain=$6
        for bank in 0 1; do
            echo "ES_ONLY=$bank ES_GAIN=$gain '$folder/build/es-render' assets/$engine.mr '$out/$rpm-$load-$bank.wav' hold $rpm $load $long 1.6"
        done
    done
done | xargs -P "${JOBS:-4}" -I{} sh -c '{} 2>/dev/null'
