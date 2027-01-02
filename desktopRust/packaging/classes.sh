#!/usr/bin/env bash
# Writes a Java runtime's archive of its own classes anew, for an address macOS leaves free: classes.sh JAVA_HOME
# Java 21 wants it at 0x800000000, which is taken in every program on macOS 27 with Apple Silicon. Java then moves it,
# and with it the server's classes that go on top (server.rs): that writes to every page, 66 MB that count as memory.
set -euo pipefail
[ "$(uname -sm)" = 'Darwin arm64' ] || exit 0

archive=$1/lib/server/classes.jsa
"$1/bin/SimpMusic Server" -Xshare:dump -XX:SharedBaseAddress=0x8000000000 "-XX:SharedArchiveFile=$archive.new" >/dev/null
mv -f "$archive.new" "$archive"
