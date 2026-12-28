#!/usr/bin/env bash
# Makes the AppImage of what ../build.sh has staged: linux.sh STAGE SYSROOT RUNTIME VERSION OUT.AppImage
# That is what appimagetool does, which has no build for the Mac: a compressed picture of the folder behind the program
# that mounts it, the RUNTIME. The AppDir stays in STAGE.
set -euo pipefail

fail() { printf 'Packaging stopped: %s\n' "$1" >&2; exit 1; }
[ $# = 5 ] || fail 'usage: linux.sh STAGE SYSROOT RUNTIME VERSION OUT.AppImage'
stage=$1 sysroot=$2 runtime=$3 version=$4 out=$5
root=$(cd "$(dirname "$0")/../.." && pwd)

app=$stage/SimpMusic.AppDir
mkdir -p "$app/lib"
install -m 755 "$stage/simpmusic" "$app/simpmusic"
# What AI apps speak to. They start it as "SimpMusic.AppImage mcp" (AppRun).
install -m 755 "$stage/simpmusic-mcp" "$app/simpmusic-mcp"
install -m 644 "$root/composeApp/icon/circle_app_icon.png" "$app/simpmusic.png"
# Where file managers look for the icon of the file itself.
ln -s simpmusic.png "$app/.DirIcon"
# server/runtime.rs looks for it beside the binary.
mv "$stage/companion" "$app/companion"
mv "$stage/licenses" "$app/licenses"

# Every desktop has these, and a second copy of one in the process is what breaks (scripts/mpv-linux/stage.sh).
host=' libc.so.6 libm.so.6 libdl.so.2 libpthread.so.0 librt.so.1 libgcc_s.so.1 libstdc++.so.6 ld-linux-x86-64.so.2 '
host+='libfontconfig.so.1 libfreetype.so.6 libxcb.so.1 '
# These not: a desktop without Qt can lack the X11 half of xkbcommon.
bundled=' libxkbcommon.so.0 libxkbcommon-x11.so.0 libxcb-xkb.so.1 '
take() {
  local name path
  while read -r name; do
    case "$host" in *" $name "*) continue ;; esac
    case "$bundled" in *" $name "*) ;; *) fail "$(basename "$1") needs $name now: linux.sh has to say where it comes from" ;; esac
    [ ! -e "$app/lib/$name" ] || continue
    path=$sysroot/usr/lib/x86_64-linux-gnu/$name
    [ -f "$path" ] || fail "$name is not in the sysroot"
    cp -L "$path" "$app/lib/$name"
    take "$app/lib/$name"
  done < <(objdump -p "$1" | sed -n 's/^ *NEEDED *//p')
}
take "$app/simpmusic"
take "$app/simpmusic-mcp"
[ "$(objdump -p "$app/simpmusic" | grep -c 'RPATH *$ORIGIN/lib')" = 1 ] || fail 'the binary does not look into its own lib folder'

cat > "$app/simpmusic.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Version=1.0
Name=SimpMusic
Comment=SimpMusic v$version - FOSS YouTube Music Client
Exec=simpmusic %u
Icon=simpmusic
Terminal=false
Categories=Audio;AudioVideo;
StartupWMClass=com-maxrave-simpmusic-MainKt
MimeType=x-scheme-handler/simpmusic;x-scheme-handler/wordbyword;
DESKTOP

# What the AppRun of the Compose app's AppImage does (desktopApp/build.gradle.kts, where each part is explained).
cat > "$app/AppRun" <<'APPRUN'
#!/bin/sh

SELF=$(readlink -f "$0")
HERE=${SELF%/*}

# Before anything that could print: its stdout is for the AI app alone.
if [ "${1:-}" = mcp ]; then
    shift
    exec "$HERE/simpmusic-mcp" "$@"
fi

# The icon and the entry in the user's own folders: that is what opens the app's links and names it in the dock.
ICON_DIR="$HOME/.local/share/icons/hicolor/256x256/apps"
if [ ! -f "$ICON_DIR/simpmusic.png" ] || [ "$HERE/simpmusic.png" -nt "$ICON_DIR/simpmusic.png" ]; then
    mkdir -p "$ICON_DIR"
    cp "$HERE/simpmusic.png" "$ICON_DIR/simpmusic.png"
    gtk-update-icon-cache -f -t "$HOME/.local/share/icons/hicolor" 2>/dev/null || true
fi
DESKTOP_DIR="$HOME/.local/share/applications"
ENTRY=com-maxrave-simpmusic-MainKt.desktop
mkdir -p "$DESKTOP_DIR"
{
    grep -v -e '^Exec=' -e '^Icon=' "$HERE/simpmusic.desktop"
    printf 'Icon=%s\nExec="%s" %%u\n' "$ICON_DIR/simpmusic.png" "${APPIMAGE:-$SELF}"
} > "$DESKTOP_DIR/$ENTRY"
update-desktop-database "$DESKTOP_DIR" 2>/dev/null || true
xdg-mime default "$ENTRY" x-scheme-handler/simpmusic x-scheme-handler/wordbyword 2>/dev/null || true

# glibc gives every busy thread 64 MB of its own and never takes it back. It also learns from the first picture that is
# let go to keep the room of all that follow, unless it is told from what size on to ask the system.
export MALLOC_ARENA_MAX=2 MALLOC_MMAP_THRESHOLD_=131072 MALLOC_TRIM_THRESHOLD_=131072

# Wayland lets no window hide and come back. Through XWayland it does, as for the Compose app.
if [ -n "$DISPLAY" ]; then unset WAYLAND_DISPLAY; fi

exec "$HERE/simpmusic" "$@"
APPRUN
chmod 755 "$app/AppRun"

mksquashfs "$app" "$stage/squashfs" -all-root -noappend -no-xattrs -comp zstd -b 128K -quiet -no-progress ||
  fail 'mksquashfs could not pack the folder'
cat "$runtime" "$stage/squashfs" > "$out"
chmod 755 "$out"
