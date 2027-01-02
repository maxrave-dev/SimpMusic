#!/usr/bin/env bash
# Builds the program that reaches the model of Apple Intelligence: apple-model/build.sh OUT. Nothing is done when OUT is
# newer than what it is made of. It needs the SDK of macOS 26 or later.
#
# It is built for macOS 15 like the app, which Conveyor packs no program for a newer one into, and there says that the
# system is too old: FoundationModels is linked weakly. The room in its head is for Conveyor, as in the other programs.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
sources=("$here/main.swift" "$here/../../iosApp/SimpMusic/AppleModel.swift")
if [ -x "$1" ] && [ -z "$(find "${sources[@]}" "$here/build.sh" -newer "$1")" ]; then exit; fi
mkdir -p "$(dirname "$1")"
xcrun --sdk macosx swiftc -O -swift-version 6 -module-name SimpMusicAppleModel -target arm64-apple-macos15.0 \
  -file-prefix-map "$here/../..=simpmusic" -Xlinker -headerpad -Xlinker 0xFF -o "$1" "${sources[@]}"
