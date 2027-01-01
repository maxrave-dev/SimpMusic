#!/bin/bash
# Runs the Rust Desktop app. Hot reload works on your own data in ~/.simpmusic, everything else on a COPY of it:
# the server may upgrade the database, and an older installed SimpMusic could not open it afterwards.
#
#   desktopRust/run.sh            build the Kotlin server if it changed, then run
#   desktopRust/run.sh --fresh    start over from a new copy of your data
#   desktopRust/run.sh --empty    start over signed out, with no library
#   desktopRust/run.sh --hot      hot reload on ~/.simpmusic: every change of the Rust code is in the window seconds later,
#                                 music goes on. With --fresh or --empty it takes the copy.
#   desktopRust/run.sh --gallery [--shots DIRECTORY]   standalone design system gallery
#   desktopRust/run.sh --compare   render Compose reference and open the comparison report
set -euo pipefail
cd "$(dirname "$0")/.."

# prebuilt/ holds what one Apple Silicon Mac built for another. It is used only while it is newer than the code.
prebuilt=no
if [ "$(uname -sm)" = "Darwin arm64" ]; then prebuilt=yes; fi

# Wayland lets no window hide and come back. Through XWayland it does, as for the Compose app.
if [ "$(uname -s)" = Linux ] && [ -n "${DISPLAY:-}" ]; then unset WAYLAND_DISPLAY; fi

need_cargo() {
  # Machine-specific paths (cargo registry, target directory); not committed.
  if [ -f toolchain.local.sh ]; then . ./toolchain.local.sh; fi
  export PATH="$HOME/.cargo/bin:$PATH"
  if ! command -v cargo >/dev/null; then
    echo "Rust is not installed. Get it from https://rustup.rs, then run this again." >&2
    exit 1
  fi
  if [ "$(uname -s)" = Linux ] && ! pkg-config --exists fontconfig freetype2 xkbcommon xkbcommon-x11 xcb 2>/dev/null; then
    echo "Libraries the window needs are missing. On Ubuntu or Debian:" >&2
    echo "  sudo apt install build-essential pkg-config cmake libfontconfig-dev libfreetype-dev libxkbcommon-dev libxkbcommon-x11-dev libxcb1-dev mesa-vulkan-drivers" >&2
    exit 1
  fi
}

run_gallery() (
  cd desktopRust
  gallery=prebuilt/simpmusic-gallery
  if [ $prebuilt = yes ] && [ -x "$gallery" ] && [ -z "$(find src build.rs Cargo.toml Cargo.lock assets ../composeApp/src/commonMain/composeResources -type f -newer "$gallery" -print -quit)" ]; then
    exec "$gallery" "$@"
  fi
  need_cargo
  exec cargo run --locked --features capture --bin simpmusic-gallery -- "$@"
)

case "${1:-}" in
  --gallery)
    shift
    run_gallery "$@"
    exit
    ;;
  --compare)
    if [ "$#" -ne 1 ]; then echo "Usage: desktopRust/run.sh --compare" >&2; exit 2; fi
    reference="$PWD/composeApp/build/ui-reference"
    UI_REFERENCE_DIR="$reference" ./gradlew :composeApp:jvmTest --tests "com.maxrave.simpmusic.ui.UiReferenceTest" --rerun
    result=0
    run_gallery --compare "$reference" "$reference/report" || result=$?
    if [ -f "$reference/report/report.html" ]; then
      if [ "$(uname -s)" = Darwin ]; then open "$reference/report/report.html"
      else xdg-open "$reference/report/report.html"
      fi
    fi
    exit "$result"
    ;;
esac

data=keep hot=no
for arg in "$@"; do
  case "$arg" in
    --hot) hot=yes prebuilt=no ;;
    --fresh) data=copy ;;
    --empty) data=empty ;;
    *) sed -n '2,11p' desktopRust/run.sh; exit 1 ;;
  esac
done
own=no
if [ $hot = yes ] && [ $data = keep ]; then own=yes; fi

# Closing its window only hides SimpMusic in the menu bar or tray; it still holds the data and the lock.
if pgrep -xi simpmusic >/dev/null || pgrep -f 'com\.maxrave\.simpmusic\.MainKt' >/dev/null; then
  echo "SimpMusic is still running. Quit it from its menu bar or tray icon, then run this again." >&2
  exit 1
fi
if pgrep -f '/(simpmusic-desktop-rust|hot/simpmusic_desktop)$' >/dev/null; then
  # Closing its window only hides this one too.
  echo "The Rust app is already running. Quit it from its menu bar or tray icon, then run this again." >&2
  exit 1
fi

# Before the copy and the server build: without it neither would be of use.
# One made before the code last changed would open the app of back then.
ready=desktopRust/prebuilt/simpmusic-desktop-rust
if [ $prebuilt = no ] || [ ! -x "$ready" ] || [ -n "$(cd desktopRust && find src build.rs Cargo.toml Cargo.lock assets vendor ../composeApp/src/commonMain/composeResources -type f -newer prebuilt/simpmusic-desktop-rust -print -quit)" ]; then
  prebuilt=no
  cd desktopRust
  need_cargo
  cd ..
fi

if [ -z "${JAVA_HOME:-}" ]; then
  # Without a registered JDK the app falls back to the java on PATH.
  found="$(/usr/libexec/java_home -v 21+ 2>/dev/null || true)"
  if [ -n "$found" ]; then export JAVA_HOME="$found"; fi
fi

if [ -z "${SIMPMUSIC_MPV:-}" ]; then
  case "$(uname -sm)" in
    Linux*) slice=linux-x64 library=libmpv.so.2 ;;
    *x86_64) slice=macos-x64 library=libmpv.dylib ;;
    *) slice=macos-arm64 library=libmpv.dylib ;;
  esac
  for dir in "$PWD/mpv-natives/$slice" /Applications/SimpMusic.app/Contents/Resources/mpv; do
    if [ -f "$dir/$library" ]; then SIMPMUSIC_MPV="$dir"; break; fi
  done
fi
if [ -z "${SIMPMUSIC_MPV:-}" ]; then
  echo "libmpv not found: run ./gradlew :composeApp:mpvSetupAll, or on a Mac install SimpMusic in /Applications." >&2
  exit 1
fi
export SIMPMUSIC_MPV

# As the package does (packaging/conveyor.conf): the system gives memory back once it is freed rather than keep it for later.
export MallocSpaceEfficient=1
# As linux.sh does. glibc gives every busy thread 64 MB of its own and never takes it back. It also learns from the first picture that is
# let go to keep the room of all that follow, unless it is told from what size on to ask the system.
export MALLOC_ARENA_MAX=2 MALLOC_MMAP_THRESHOLD_=131072 MALLOC_TRIM_THRESHOLD_=131072

if [ -z "${SIMPMUSIC_SERVER_LIB:-}" ]; then
  export SIMPMUSIC_SERVER_LIB="$PWD/desktopServer/build/install/desktopServer/lib"
  jar="$SIMPMUSIC_SERVER_LIB/desktopServer.jar"
  if [ ! -f "$jar" ] || [ -n "$(find desktopServer/src desktopServer/build.gradle.kts core -name build -prune -o \( -path 'desktopServer/*' -o -name '*.kt' -o -name '*.kts' \) -type f -newer "$jar" -print | head -1)" ]; then
    # installDist refuses a folder that a failed run left half filled.
    rm -rf desktopServer/build/install/desktopServer
    ./gradlew :desktopServer:installDist
  fi
  if [ $hot = yes ]; then
    # For the next one, while this one runs (src/hot/kotlin.rs). Gradle becomes the program itself, to be ended with it,
    # and does without what is set for the server further down: it would look for its own files in the other home.
    export SIMPMUSIC_HOT_JAVA_HOME="${JAVA_HOME:-}"
    export SIMPMUSIC_HOT_SERVER_BUILD='cd .. && rm -rf desktopServer/build/install/next && unset JAVA_TOOL_OPTIONS JAVA_HOME
if [ -n "$SIMPMUSIC_HOT_JAVA_HOME" ]; then export JAVA_HOME="$SIMPMUSIC_HOT_JAVA_HOME"; fi
exec ./gradlew --console=plain :desktopServer:installDist -PserverFolder=build/install/next 1>&2'
  fi
fi

# Everything that can fail comes before the data is touched.
if [ $prebuilt = no ]; then
  # rustup picks the pinned toolchain from the folder cargo runs in.
  cd desktopRust
  if [ $hot = yes ]; then
    # Straight into a program, without the library between (src/lib.rs).
    export SIMPMUSIC_HOT_BUILD="cargo rustc --locked --profile hot --features hot --lib --crate-type bin"
    sh -c "$SIMPMUSIC_HOT_BUILD"
  else
    cargo build --release --locked --bin simpmusic-desktop-rust
  fi
  # What AI apps talk to (Settings, AI apps). The app does without it when it does not build.
  mcp_target="${CARGO_TARGET_DIR:-$PWD/target}/mcp"
  if cargo build --locked --manifest-path mcp/Cargo.toml --target-dir "$mcp_target"; then
    export SIMPMUSIC_MCP="$mcp_target/debug/simpmusic-mcp"
  else
    echo "simpmusic-mcp did not build: AI apps cannot connect in this run." >&2
  fi
  cd ..
elif [ -x desktopRust/prebuilt/simpmusic-mcp ]; then
  export SIMPMUSIC_MCP="$PWD/desktopRust/prebuilt/simpmusic-mcp"
fi
# What reaches the model of Apple Intelligence, which no Intel Mac has. The app does without it as well.
if [ "$(uname -sm)" = "Darwin arm64" ]; then
  apple_model="${CARGO_TARGET_DIR:-$PWD/desktopRust/target}/simpmusic-apple-model"
  if xcode-select -p >/dev/null 2>&1 && desktopRust/apple-model/build.sh "$apple_model"; then
    export SIMPMUSIC_APPLE_MODEL="$apple_model"
  else
    echo "simpmusic-apple-model did not build: there is no Apple Intelligence in this run." >&2
  fi
fi

home="$HOME/Library/SimpMusicRustTest"
if [ "$(uname -s)" != Darwin ]; then home="${XDG_DATA_HOME:-$HOME/.local/share}/SimpMusicRustTest"; fi
if [ "$data" != keep ]; then
  rm -rf "$home"
  # What the app shows until the server has read the new data (last_start.rs).
  if [ "$(uname -s)" = Darwin ]; then rm -rf "${TMPDIR:-/tmp}/simpmusic-last-start"
  else rm -rf "${XDG_CACHE_HOME:-$HOME/.cache}/simpmusic-last-start"
  fi
fi
if [ $own = yes ]; then
  export SIMPMUSIC_HOT_KEEP_DB="$PWD/desktopRust/keep_db.sh"
  "$SIMPMUSIC_HOT_KEEP_DB"
elif [ ! -d "$home" ]; then
  # Moved into place once complete, so an interrupted copy is never mistaken for your library.
  rm -rf "$home.partial"
  mkdir -p "$home.partial/.simpmusic"
  chmod 700 "$home.partial"
  if [ "$data" != empty ] && [ -d "$HOME/.simpmusic/db" ]; then
    echo "Copying your library and sign-in to $home"
    cp -R "$HOME/.simpmusic/db" "$HOME/.simpmusic/settings.preferences_pb" "$home.partial/.simpmusic/"
  fi
  mv "$home.partial" "$home"
fi
# Task lists show a program by the name of its file, so the server gets a Java launcher called what the package's is
# (runtime.sh). Where that does not start, the server runs as plain java.
if [ -n "${JAVA_HOME:-}" ]; then
  named="$home.java"
  if [ "$(uname -s)" != Darwin ]; then
    # It finds the rest of the JDK beside it.
    rm -rf "$named"
    mkdir -p "$named/bin"
    for part in "$JAVA_HOME"/*; do
      if [ "${part##*/}" != bin ]; then ln -s "$part" "$named/"; fi
    done
    cp "$JAVA_HOME/bin/java" "$named/bin/SimpMusic Server"
  elif ! cmp -s "$JAVA_HOME/release" "$named/made-from"; then
    # A JDK of its own, since classes.sh changes a file in it. On the same disk the copy takes up no room.
    rm -rf "$named"
    if cp -Rc "$JAVA_HOME/" "$named" && cp "$named/bin/java" "$named/bin/SimpMusic Server"; then
      desktopRust/packaging/classes.sh "$named" || echo "Java's class archive stays where it was: the server takes more memory." >&2
      cp "$named/release" "$named/made-from" || true
    fi
  fi
  if "$named/bin/SimpMusic Server" -version >/dev/null 2>&1; then export JAVA_HOME="$named"; fi
fi
if [ $own = no ]; then
  # Quoted for the JVM, which splits this at spaces.
  export JAVA_TOOL_OPTIONS="\"-Duser.home=$home\""
fi

if [ $prebuilt = yes ]; then
  desktopRust/prebuilt/simpmusic-desktop-rust --prepare
  echo "Starting the ready-made app of $(date -r desktopRust/prebuilt/simpmusic-desktop-rust '+%H:%M, %d/%m/%Y'): nothing to build."
  exec desktopRust/prebuilt/simpmusic-desktop-rust
fi
cd desktopRust
if [ $hot = yes ]; then exec "${CARGO_TARGET_DIR:-target}/hot/simpmusic_desktop"; fi
cargo run --release --locked --bin simpmusic-desktop-rust -- --prepare
exec cargo run --release --locked --bin simpmusic-desktop-rust
