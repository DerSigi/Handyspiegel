#!/bin/bash
# Baut dist/Handyspiegel.exe und dist/Handyspiegel-Setup.exe.  Aufruf: ./build.sh DEPS-ORDNER
set -euo pipefail
cd "$(dirname "$0")"; D=$(realpath "$1"); V=$(tr -d '[:space:]' < VERSION)
cmake -B build -G Ninja -DCMAKE_TOOLCHAIN_FILE=mingw.cmake -DCMAKE_BUILD_TYPE=Release -DDEPS="$D"
ninja -C build
mkdir -p dist; cp build/Handyspiegel.exe dist/
makensis -V2 -DVER="$V" -DEXE="$PWD/dist/Handyspiegel.exe" -DOUT="$PWD/dist/Handyspiegel-Setup.exe" installer/setup.nsi
(cd dist && sha256sum *.exe)
