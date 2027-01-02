#!/bin/bash
# What the running app and its server hold, on a Mac or on Linux: desktopRust/measure.sh
# It only reads, takes about half a minute, and prints sizes and names of classes and threads, nothing of the library or
# the sign-in.
set -uo pipefail
# With run.sh --hot the window runs from a folder of its own, and the server belongs to the process that stays behind it.
app=$(pgrep -nf '/(simpmusic-desktop-rust|hot/windows/[0-9]+/SimpMusic|SimpMusic\.app/Contents/MacOS/[Ss]imp[Mm]usic)$')
if [ -z "$app" ]; then echo "The Rust app is not running." >&2; exit 1; fi
server=$(pgrep -P "$app,$(ps -o ppid= -p "$app" | tr -d ' ')" -nf 'com\.maxrave\.simpmusic\.server\.MainKt')
case "$(ps -o args= -p "$app")" in */hot/windows/*) echo "== a hot reload build, which takes more than the app people run" ;; esac

if [ "$(uname -s)" = Linux ]; then
  # What System Monitor calls Memory is what no file or other process has as well, without the graphics.
  held() {
    echo "== $1: $(awk '/^RssAnon|^VmRSS/ { printf "%s %d MB  ", $1, $2 / 1024 }' "/proc/$2/status"), $(ls "/proc/$2/task" | wc -l) threads"
    awk '
      /^[0-9a-f]+-[0-9a-f]+ / {
        name = $6; for (i = 7; i <= NF; i++) name = name " " $i
        sub(/.*\//, "", name); kind = $2; next
      }
      /^Size:/ { size = $2; next }
      /^Anonymous:/ && $2 > 0 {
        if (name == "") {
          if (size >= 60000 && size <= 65536) name = "(malloc of a thread)"
          else if (size == 2048 || size == 8192 || size == 1024 || size == 1016) name = "(stacks)"
          else name = sprintf("(unnamed, %s)", size < 1024 ? "under 1 MB" : size < 16384 ? "1 to 16 MB" : size < 65536 ? "16 to 64 MB" : "64 MB and more")
        }
        held[name] += $2; count[name]++
      }
      END { for (name in held) if (held[name] >= 700) printf "%7.1f MB %5dx %s\n", held[name] / 1024, count[name], name }
    ' "/proc/$2/smaps" | sort -rn | head -16
  }
  held app "$app"
  echo "== app: graphics"
  cat "/proc/$app"/fdinfo/* 2>/dev/null | grep -E '^drm-(driver|total|resident|purgeable|shared)' | grep -vE ':[[:space:]]*0$' | sort -u
  # A build with debug assertions asks Vulkan for its validation, which keeps a record of everything drawn.
  if grep -qi 'khronos_validation' "/proc/$app/maps"; then echo "Vulkan's validation layer: loaded"; else echo "Vulkan's validation layer: not loaded"; fi
  echo "== app: threads"
  cat "/proc/$app"/task/*/comm | sed -E 's/[0-9]+/N/g' | sort | uniq -c | sort -rn | head -14
  [ -n "$server" ] || { echo "The server is not running."; exit; }
  held server "$server"
  jcmd=$(dirname "$(readlink -f "$(dirname "$(dirname "$(readlink "/proc/$server/exe")")")/lib")")/bin/jcmd
  [ -x "$jcmd" ] || jcmd=jcmd
  "$jcmd" "$server" GC.heap_info 2>&1 | sed -n '2,8p' | cut -c1-120
  "$jcmd" "$server" Compiler.codecache 2>&1 | grep -E 'used=' | cut -c1-110
  exit
fi
archive=$(ls -t "${TMPDIR:-/tmp}"/simpmusic-server-*.jsa "${TMPDIR:-/tmp}"/simpmusic-server-*.log 2>/dev/null | head -1)
archive="${archive%.*}.jsa"
if [ -n "$server" ] && [ ! -f "$archive" ]; then
  echo "== The server has no class file yet, so it takes far more than it will. Java writes the file as the app quits:"
  echo "   quit with Cmd+Q, wait ten seconds, open the app again and measure then."
  # Java keeps the logs of the runs before under a number. Any at all means that one of them should have written the file.
  for log in "${archive%.jsa}".log.*; do
    if [ -f "$log" ]; then echo "   An earlier run ended without it:"; grep -iE 'error|fail|warn|skip|dump|written' "$log" | cut -c1-150 | tail -5; fi
  done
  exit
fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

held() {
  footprint -p "$1" 2>/dev/null | sed -n 's/^.*\(Footprint: .*MB\).*$/\1/p; /Dirty/,$p' | sed -n '1p;4,13p'
}
threads() {
  grep -o 'Thread_[0-9a-f]*.*' "$1" | sed -E 's/^Thread_[0-9a-f]*:? *//; s/DispatchQueue_[0-9]+: //; s/[0-9]+/N/g; s/^$/(no name)/' | sort | uniq -c | sort -rn | head -"$2"
}

sample "$app" 2 -file "$work/app" >/dev/null 2>&1 &
[ -z "$server" ] || sample "$server" 1 -file "$work/server" >/dev/null 2>&1 &
wait
echo "== display"
system_profiler SPDisplaysDataType 2>/dev/null | grep -E 'Resolution|Looks like|Hz' | sed 's/^ */  /'
echo "== app: $(ps -o %cpu= -p "$app" | tr -d ' ')% CPU"
held "$app"
echo "== app: its largest graphics buffers"
vmmap "$app" 2>/dev/null | grep -E '\(graphics\)|IOSurface' | grep -F '[' |
  sed -E 's/^(owned unmapped|IOAccelerator|IOSurface).*\[ *([0-9.]+[KM]).*/\1 \2/' | sort | uniq -c |
  awk '{ size = $NF; n = size + 0; if (size ~ /M/) n *= 1024; if (n >= 1000) print n * $1, $0 }' | sort -rn | cut -d' ' -f2- | head -14
echo "== app: where its time goes"
sed -n '/Sort by top of stack/,/^Binary Images/p' "$work/app" | sed '1d;/^$/d;/^Binary/d' |
  grep -vE 'kernreturn|_trap |_wait |mutexwait|cvwait|ulock|accept|recvfrom|kevent|  read |start_wqthread' | head -14 | cut -c1-110
[ -n "$server" ] || { echo "The server is not running."; exit; }
echo "== server"
held "$server"
echo "== server: memory outside Java, by the size of its blocks"
heap --showSizes "$server" 2>/dev/null | grep 'non-object' |
  awk '{ size = $3 + 0; band = size < 64 ? "under 64 B" : size < 1024 ? "64 B to 1 KB" : size < 16384 ? "1 to 16 KB" : size < 262144 ? "16 to 256 KB" : size < 2097152 ? "256 KB to 2 MB" : "2 MB and more"; bytes[band] += $2; count[band] += $1 }
    END { for (band in bytes) printf "%7.1f MB %7dx %s\n", bytes[band] / 1048576, count[band], band }' | sort -rn
heap --showSizes "$server" 2>/dev/null | grep 'non-object' | sort -k2 -rn | head -6 | awk '{ printf "%7.1f MB %7dx %d bytes\n", $2 / 1048576, $1, $3 }'
echo "== server: classes in $(ls -l "$archive" 2>/dev/null | awk '{print int($5 / 1048576) " MB of", $6, $7, $8}')"
grep -iE 'error|fail|mismatch|disabled|unable|written|not |dynamic archive|alternative address' "${archive%.jsa}.log" 2>/dev/null | sed -E 's/^\[[^]]*\]//' | cut -c1-150 | tail -6
echo "== server: threads"
threads "$work/server" 12
if [ -z "${JAVA_HOME:-}" ]; then JAVA_HOME=$(/usr/libexec/java_home -v 21+ 2>/dev/null || true); fi
jcmd=${JAVA_HOME:+$JAVA_HOME/bin/}jcmd
echo "== server: Java"
"$jcmd" "$server" GC.heap_info 2>&1 | sed -n '2,8p' | cut -c1-120
"$jcmd" "$server" GC.class_histogram 2>&1 | sed -n '4,20p' | cut -c1-100
"$jcmd" "$server" Compiler.codecache 2>&1 | grep -E 'used=' | cut -c1-110
echo "== server: what holds Java's byte arrays"
# The dump holds everything Java has in memory, the sign-in too: it stays in a folder of its own and goes with it.
"$jcmd" "$server" GC.heap_dump "$work/heap" >/dev/null 2>&1 && python3 "$(dirname "$0")/heap.py" "$work/heap"
