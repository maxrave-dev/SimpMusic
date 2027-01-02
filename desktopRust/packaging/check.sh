#!/usr/bin/env bash
# Starts the server of a bundle the way src/server.rs does, but as a run of ours, which the statistics count apart,
# on an empty library of its own, asks it for the library
# and lets it end: check.sh COMPANION. This is what finds a class ProGuard took away or a module jlink left out.
set -euo pipefail

[ $# = 1 ] || { echo 'usage: check.sh COMPANION' >&2; exit 2; }
companion=$(cd "$1" && pwd)
native() { printf '%s\n' "$1"; }
exe=''
case $(uname -s) in
  MINGW* | MSYS*) exe=.exe; native() { cygpath -w "$1"; } ;;
esac
command -v curl >/dev/null || { echo 'Packaging stopped: curl is missing' >&2; exit 1; }

work=$(mktemp -d)
server=''
finish() {
  [ -z "$server" ] || kill "$server" 2>/dev/null || true
  rm -rf -- "$work"
}
trap finish EXIT
fail() {
  # Not the line with the token.
  grep -v '^SIMPMUSIC_SERVER ' "$work/out" | tail -40 >&2 || true
  tail -40 "$work/err" >&2 || true
  printf 'Packaging stopped: %s\n' "$1" >&2
  exit 1
}

mkdir "$work/home" "$work/tmp"
touch "$work/on" "$work/out"
# The server ends when its input does: here, once the file is gone.
while [ -e "$work/on" ]; do sleep 0.2; done | "$companion/runtime/bin/SimpMusic Server$exe" -Xmx512m --add-opens=java.base/java.nio=ALL-UNNAMED -Djava.awt.headless=true \
  -Dstdout.encoding=UTF-8 -Dsimpmusic.dev=true \
  "-Dmpv.bundled.path=$(native "$companion/mpv")" "-Duser.home=$(native "$work/home")" \
  "-Djava.io.tmpdir=$(native "$work/tmp")" -cp "$(native "$companion/lib")/*" com.maxrave.simpmusic.server.MainKt \
  > "$work/out" 2> "$work/err" &
server=$!

ready=''
# Within seconds, but for an Intel Mac: Rosetta translates every library on its first start, which takes over a minute.
for _ in $(seq 960); do
  ready=$(tr -d '\r' < "$work/out" | sed -n 's/^SIMPMUSIC_SERVER port=\([0-9]*\) token=\([0-9a-f]*\)$/\1 \2/p')
  [ -z "$ready" ] || break
  kill -0 "$server" 2>/dev/null || fail 'the server ended before it was ready'
  sleep 0.25
done
[ -n "$ready" ] || fail 'the server was not ready after four minutes'

# Room, SQLite's native library, the repositories and the routes' serializers, all in one answer. The header goes
# in by a file, so the token shows in no list of processes.
printf 'header = "Authorization: Bearer %s"\n' "${ready#* }" > "$work/auth"
answer=$(curl -sS --max-time 30 --config "$work/auth" "http://127.0.0.1:${ready% *}/library" 2>> "$work/err") ||
  fail 'the server does not answer'
case $answer in
  '{'*'"items":['*) ;;
  *) fail "the server answered: $answer" ;;
esac

rm "$work/on"
for _ in $(seq 80); do
  kill -0 "$server" 2>/dev/null || break
  sleep 0.25
done
if kill -0 "$server" 2>/dev/null; then fail 'the server did not end when it was let go'; fi
code=0
wait "$server" || code=$?
server=''
[ $code = 0 ] || fail "the server ended with $code"
echo 'The server starts, answers and ends.'
