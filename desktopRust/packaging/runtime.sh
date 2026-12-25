#!/usr/bin/env bash
# Makes the Java runtime the server ships with, on a Mac for any system: runtime.sh JDK_21 JMODS OUT
# JMODS is the folder of that name out of the JDK 21 of the system the runtime is for.
set -euo pipefail

fail() { printf 'Packaging stopped: %s\n' "$1" >&2; exit 1; }
[ $# = 3 ] || fail 'usage: runtime.sh JDK_21 JMODS OUT'
here=$(cd "$(dirname "$0")" && pwd)
jdk=$1 jmods=$2 out=$3

# What the server's jars name, by the package of every class they refer to (what jdeps does), found on 2026-12-23:
#   java.desktop      BufferedImage for video frames, Swing's event queue as Dispatchers.Main, JNA; runs headless
#   java.xml          jsoup, the two YouTube extractors, D-Bus
#   java.logging      OkHttp, JNA, protobuf, Nucleus, BouncyCastle
#   java.management   Ktor asks whether a debugger is attached
#   java.naming, java.sql                BouncyCastle
#   java.scripting, jdk.dynalink         Rhino
#   java.instrument   coroutines' debug agent
#   jdk.net, jdk.security.auth           D-Bus over a Unix socket
#   jdk.unsupported   sun.misc.Unsafe for DataStore's protobuf, signals for coroutines
# and what nothing names, because it is looked up at run time:
#   jdk.crypto.ec     TLS with elliptic curves, which is every server the app talks to
# Left out on purpose: jdk.localedata. The Rust side writes every date and number people read.
modules=java.desktop,java.instrument,java.logging,java.management,java.naming,java.scripting,java.sql,java.xml
modules=$modules,jdk.crypto.ec,jdk.dynalink,jdk.net,jdk.security.auth,jdk.unsupported

# The archive of preloaded classes a full JDK has is not among it: only the Java of that system writes one, and the app
# has it do so (server.rs).
"$jdk/bin/jlink" --module-path "$jmods" --add-modules "$modules" --strip-debug --no-header-files --no-man-pages \
  --compress=zip-6 --output "$out" || fail 'jlink made no runtime'
# Task lists show a program by the name of its file. server/runtime.rs looks for it under this one.
if [ -f "$out/bin/javaw.exe" ]; then
  # java.exe brings a console process along, javaw.exe is the same without one. Windows also shows what is written into
  # the file.
  mv "$out/bin/javaw.exe" "$out/bin/SimpMusic Server.exe"
  "$here/cross/server-name" "$out/bin/SimpMusic Server.exe" "$here/../../composeApp/icon/circle_app_icon.ico" ||
    fail 'the server could not be given its name'
else
  mv "$out/bin/java" "$out/bin/SimpMusic Server"
fi
# The JDK's maker signs these two so that they load nothing somebody else has signed. Conveyor signs all of it anew and
# leaves them that, after which Java would refuse its own libraries.
[ ! -f "$out/lib/libjli.dylib" ] || codesign --force --sign - "$out/bin/SimpMusic Server" "$out/lib/jspawnhelper" ||
  fail 'the runtime could not be signed'
