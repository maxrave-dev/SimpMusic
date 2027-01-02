#!/usr/bin/env bash
# Builds what people install, for every system, on one Mac:
#
#   desktopRust/build.sh                  all four, into desktopRust/dist
#   desktopRust/build.sh windows-x64 ...  only these: macos-arm64, macos-x64, windows-x64, linux-x64
#
# The Mac has Apple Silicon, since only Macs link for Macs and this one starts both kinds. It needs Xcode's command
# line tools, Rust from rustup.rs, a JDK 21 in JAVA_HOME and `brew install squashfs`. Everything else is fetched once,
# about 2 GB, and kept beside cargo's builds.
#
# CONVEYOR_SIGNING_KEY: the key the releases are signed with. Without it the packages get one made for this build and
# gone after it, which is enough to try them.
set -euo pipefail

# Only Conveyor gets it, none of the programs that build.
signing_key=${CONVEYOR_SIGNING_KEY:-}
unset CONVEYOR_SIGNING_KEY

root=$(cd "$(dirname "$0")/.." && pwd)
packaging=$root/desktopRust/packaging
step() { printf '\n== %s\n' "$1"; }
fail() { printf 'Packaging stopped: %s\n' "$1" >&2; exit 1; }
wanted() { case " $slices " in *" $1 "*) ;; *) return 1 ;; esac; }

slices=${*:-macos-arm64 macos-x64 windows-x64 linux-x64}
for slice in $slices; do
  case $slice in
    macos-arm64 | macos-x64 | windows-x64 | linux-x64) ;;
    *) fail "there is no $slice: macos-arm64, macos-x64, windows-x64 or linux-x64" ;;
  esac
done

step 'Checking the tools'
[ "$(uname -sm)" = 'Darwin arm64' ] || fail 'this runs on a Mac with Apple Silicon'
cd "$root/desktopRust"
[ ! -f toolchain.local.sh ] || . ./toolchain.local.sh
export PATH="$HOME/.cargo/bin:$PATH"
command -v cargo >/dev/null || fail 'cargo is missing: install Rust from https://rustup.rs'
xcrun --find clang >/dev/null 2>&1 || fail 'clang is missing: xcode-select --install'
jdk=${JAVA_HOME:-$(/usr/libexec/java_home -v 21 2>/dev/null || true)}
case $("$jdk/bin/jlink" --version 2>/dev/null) in 21 | 21.*) ;; *) fail 'JAVA_HOME has to name a full JDK 21' ;; esac
! wanted linux-x64 || command -v mksquashfs >/dev/null || fail 'mksquashfs is missing: brew install squashfs'
version=$("$packaging/version.sh")
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail "version-name in gradle/libs.versions.toml is '$version'"

export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$root/desktopRust/target}
tools=$CARGO_TARGET_DIR/packaging dist=$root/desktopRust/dist
mkdir -p "$tools" "$dist"
# On the same disk as the tools, so that what is finished moves over in one go. Those of runs that were cut off go.
rm -rf -- "$tools"/work.*
work=$(mktemp -d "$tools/work.XXXXXX")
disk=$work/disk
trap '[ ! -d "$disk" ] || hdiutil detach -quiet -force "$disk" || true; rm -rf -- "$work"' EXIT
export SIMPMUSIC_STAGE=$tools/stage
rm -rf -- "$SIMPMUSIC_STAGE"

sum_of() { shasum -a 256 "$1" | cut -d' ' -f1; }

# fetch URL SHA256 OUT: what is there already stays, as long as it is that file.
fetch() {
  [ ! -f "$3" ] || [ "$(sum_of "$3")" != "$2" ] || return 0
  curl -fL --retry 3 --progress-bar -o "$work/fetched" "$1" || fail "could not fetch $1"
  [ "$(sum_of "$work/fetched")" = "$2" ] || fail "$1 is not the file it was"
  mv "$work/fetched" "$3"
}

# finished FILE: a package takes the place of the one before. The website downloads the four by these names, those of
# every release so far: do not change one.
packages=()
finished() {
  mv -f "$1" "$dist/"
  packages+=("$dist/${1##*/}")
}

# jmods SLICE: what the Java runtime of a system is made of, out of its JDK, in $jmods.
jmods() {
  local version=21.0.13.1 file sum
  case $1 in
    macos-arm64) file=macos-aarch64.tar.gz sum=7143871c53d952caaa5a47fdb172c931be0573abd8d67eebb5de87075014ca46 ;;
    macos-x64) file=macos-x64.tar.gz sum=aa2becdfb080cbaa0e4694cc10623295ade4b50c004dcceb55b6befb1795625e ;;
    linux-x64) file=linux-x64.tar.gz sum=103575ed91ff84647f9f5630b94bc5d172faf95432633e77d54343f13bbd0362 ;;
    windows-x64) file=windows-x64.zip sum=071c10e8e7fa62cfef83137b152f5f40e37012dd48e4d5586c5125667cf0b8de ;;
  esac
  jmods=$tools/jmods-$version-$1
  [ ! -d "$jmods" ] || return 0
  mkdir "$work/jdk"
  fetch "https://aka.ms/download-jdk/microsoft-jdk-$version-$file" "$sum" "$work/jdk.archive"
  tar -xf "$work/jdk.archive" -C "$work/jdk" --include '*/jmods/*' || fail "the JDK for $1 could not be unpacked"
  mv "$(find "$work/jdk" -type d -name jmods)" "$jmods"
  rm -rf -- "$work/jdk" "$work/jdk.archive"
}

step 'Building the server, and fetching mpv'
(cd "$root" && ./gradlew :desktopServer:proguardServer :composeApp:mpvSetupAll --no-configuration-cache) ||
  fail 'Gradle could not build the server or fetch mpv'
jar=$root/desktopServer/build/package/lib/desktopServer.jar
[ -f "$jar" ] || fail "there is no $jar"
named=$("$jdk/bin/jdeps" --multi-release 21 --ignore-missing-deps --print-module-deps "$jar") || fail 'jdeps could not read the server'

# What a program for Linux or Windows is compiled and linked with here: Xcode's clang, Rust's linker, and the headers and
# libraries of that system. tool NAME writes one that cargo starts, from its input.
sysroot=$tools/ubuntu-22.04-$(sum_of "$packaging/cross/ubuntu-22.04.txt" | cut -c1-12)
sdk_version=10.0.26100 crt_version=14.44.17.14
sdk=$tools/windows-sdk-$sdk_version-$crt_version bin=$tools/bin
rust=$(rustc --print sysroot)
lld=$rust/lib/rustlib/aarch64-apple-darwin/bin
mkdir -p "$bin"
tool() { { echo '#!/bin/sh'; cat; } > "$bin/$1" && chmod +x "$bin/$1"; }

prepare_linux() {
  if [ ! -d "$sysroot" ]; then
    local sum file deb data link
    mkdir -p "$tools/debs" "$work/ubuntu"
    while read -r sum file; do
      [ "$sum" != '#' ] || continue
      deb=$tools/debs/${file##*/}
      fetch "http://archive.ubuntu.com/ubuntu/$file" "$sum" "$deb"
      data=$(tar -tf "$deb" | grep '^data\.tar')
      tar -xOf "$deb" "$data" | tar -xf - -C "$work/ubuntu"
    done < "$packaging/cross/ubuntu-22.04.txt"
    # Some of its links start at the root of the system.
    find "$work/ubuntu" -type l | while read -r link; do
      case $(readlink "$link") in /*) ln -sfn "$sysroot$(readlink "$link")" "$link" ;; esac
    done
    mv "$work/ubuntu" "$sysroot"
  fi
  local clang="--target=x86_64-linux-gnu --sysroot='$sysroot' --gcc-toolchain='$sysroot/usr' -fuse-ld='$lld/gcc-ld/ld.lld' -Wno-unused-command-line-argument"
  tool linux-cc <<< "exec clang $clang \"\$@\""
  tool linux-c++ <<< "exec clang++ $clang \"\$@\""
  # The Mac's ar makes an index of its own kind of object files alone, and lld reads an archive that has none.
  tool linux-ar <<'AR'
operation=$1
shift
case $operation in s | sD) exit 0 ;; esac
exec /usr/bin/ar "$(printf %s "$operation" | tr -d sD)S" "$@"
AR
  tool linux-pkg-config <<'PKG_CONFIG'
for word; do
  case $word in
    --version | --modversion) echo 99.0.0; exit ;;
    fontconfig*) libraries="$libraries -lfontconfig" ;;
    freetype2*) libraries="$libraries -lfreetype" ;;
    xkbcommon-x11*) libraries="$libraries -lxkbcommon-x11 -lxkbcommon" ;;
    xkbcommon*) libraries="$libraries -lxkbcommon" ;;
    xcb-xkb*) libraries="$libraries -lxcb-xkb" ;;
    xcb*) libraries="$libraries -lxcb" ;;
    -*) ;;
    *) echo "the Linux build asks for $word now: build.sh has to name it" >&2; exit 1 ;;
  esac
done
echo $libraries
PKG_CONFIG
}

prepare_windows() {
  if [ ! -d "$sdk" ]; then
    cargo install xwin --locked --version 0.10.0 --root "$tools/xwin" || fail 'cargo could not build xwin'
    # Microsoft's own files, from Microsoft, under the licence of its build tools.
    "$tools/xwin/bin/xwin" --accept-license --arch x86_64 --sdk-version $sdk_version --crt-version $crt_version \
      --cache-dir "$work/xwin" splat --output "$work/sdk" || fail 'the Windows SDK could not be fetched'
    mv "$work/sdk" "$sdk"
    rm -rf -- "$work/xwin"
  fi
  tool clang-cl <<< 'exec clang --driver-mode=cl "$@"'
  tool lld-link <<< "exec '$lld/rust-lld' -flavor link \"\$@\""
  tool llvm-lib <<< "exec '$lld/rust-lld' -flavor link /lib \"\$@\""
  cp "$packaging/cross/llvm-rc" "$bin/"
  # At the same place every time: cargo compiles all of it anew when a flag changes, and keeps what it had.
  printf '1 ICON "%s"\n' "$root/composeApp/icon/circle_app_icon.ico" > "$bin/icon.rc"
  "$bin/llvm-rc" /fo "$bin/icon.res" "$bin/icon.rc"
  # The engine's shaders are compiled by a program of Microsoft's that only runs on Windows, so they are kept.
  local engine
  engine=$(cargo metadata --format-version 1 --locked | python3 -c '
import json, os, sys
print(next(os.path.dirname(p["manifest_path"]) for p in json.load(sys.stdin)["packages"] if p["name"] == "gpui_renderer_d3d11"))')
  [ "$(sum_of "$engine/src/shaders.hlsl")" = "$(cat "$packaging/cross/shaders/shaders.hlsl.sha256")" ] ||
    fail "the engine's shaders have changed: compile them anew into packaging/cross/shaders (README.md)"
}

# The folders of this machine, and what the program calls them instead.
places=("$HOME" "${CARGO_HOME:-$HOME/.cargo}" "$rust" "$CARGO_TARGET_DIR" "$root")
names=(home cargo rust target simpmusic)

# compile TRIPLE FLAGS...: cargo's build of the app, in $binary, and of the program AI apps speak to, in $mcp.
compile() {
  local triple=$1 place file
  shift
  local flags=("$@")
  binary=$CARGO_TARGET_DIR/$triple/release/simpmusic-desktop-rust
  mcp=$CARGO_TARGET_DIR/mcp/$triple/release/simpmusic-mcp
  rustup target list --installed | grep -qx "$triple" || [ -d "$rust/lib/rustlib/$triple" ] ||
    rustup target add "$triple" || fail "Rust cannot build for $triple"
  # No path of this machine goes into the binary. The last one that fits wins, so the home folder comes first.
  for place in "${!places[@]}"; do flags+=("--remap-path-prefix=${places[$place]}=${names[$place]}"); done
  # Separated the one way that leaves spaces in a path alone.
  local separated
  separated=$(IFS=$'\x1f'; printf '%s' "${flags[*]}")
  CARGO_ENCODED_RUSTFLAGS=$separated \
    cargo build --release --locked --target "$triple" --bin simpmusic-desktop-rust || fail "cargo could not build for $triple"
  CARGO_ENCODED_RUSTFLAGS=$separated \
    cargo build --release --locked --target "$triple" --manifest-path mcp/Cargo.toml --target-dir "$CARGO_TARGET_DIR/mcp" ||
    fail "cargo could not build simpmusic-mcp for $triple"
  [ "$triple" != x86_64-pc-windows-msvc ] || binary=$binary.exe mcp=$mcp.exe
  for place in "${places[@]}"; do
    for file in "$binary" "$mcp"; do
      if LC_ALL=C grep -aqF -- "$place" "$file"; then fail "$file names $place"; fi
    done
  done
}

for slice in $slices; do
  step "Building $slice"
  # What conveyor.conf puts into the package as it is. In a Mac app that is the folder Contents.
  stage=$SIMPMUSIC_STAGE/$slice
  binaries=$stage resources=$stage
  case $slice in macos-*) binaries=$stage/MacOS resources=$stage/Resources ;; esac
  companion=$resources/companion
  mkdir -p "$binaries" "$companion/lib" "$resources/licenses"
  case $slice in
    # Conveyor writes the name of a library into the head of the binary, which needs the room.
    macos-*)
      triple=aarch64-apple-darwin
      [ $slice = macos-arm64 ] || triple=x86_64-apple-darwin
      compile $triple -Clink-arg=-Wl,-headerpad,0xFF
      cp "$binary" "$binaries/SimpMusic"
      cp "$mcp" "$binaries/"
      # What reaches Apple's own model, which only Macs with Apple Silicon have.
      [ $slice != macos-arm64 ] || apple-model/build.sh "$binaries/simpmusic-apple-model" ||
        fail 'the program for the model of Apple Intelligence could not be built'
      ;;
    linux-x64)
      prepare_linux
      export CC_x86_64_unknown_linux_gnu=$bin/linux-cc CXX_x86_64_unknown_linux_gnu=$bin/linux-c++ \
        AR_x86_64_unknown_linux_gnu=$bin/linux-ar CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=$bin/linux-cc
      # linux.sh puts what not every distribution has into lib/ beside the binary. DT_RPATH, not RUNPATH: it holds for
      # what those libraries need in turn as well.
      PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG=$bin/linux-pkg-config \
        compile x86_64-unknown-linux-gnu '-Clink-arg=-Wl,-rpath,$ORIGIN/lib' -Clink-arg=-Wl,--disable-new-dtags
      cp "$binary" "$binaries/simpmusic"
      cp "$mcp" "$binaries/"
      ;;
    windows-x64)
      prepare_windows
      headers="/clang:-ffile-prefix-map=$HOME=home /clang:-ffile-prefix-map=${CARGO_HOME:-$HOME/.cargo}=cargo /imsvc $sdk/crt/include"
      for kind in ucrt um shared; do headers="$headers /imsvc $sdk/sdk/include/$kind"; done
      export CC_x86_64_pc_windows_msvc=clang-cl CXX_x86_64_pc_windows_msvc=clang-cl AR_x86_64_pc_windows_msvc=llvm-lib \
        CFLAGS_x86_64_pc_windows_msvc="$headers" CXXFLAGS_x86_64_pc_windows_msvc="$headers" \
        CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER=$lld/rust-lld
      # With the C runtime inside: the app would need the Visual C++ redistributable, which Windows does not come with.
      PATH=$bin:$PATH AWS_LC_SYS_PREBUILT_NASM=1 GPUI_SHADERS_DIR=$packaging/cross/shaders \
        compile x86_64-pc-windows-msvc -Ctarget-feature=+crt-static "-Clink-arg=$bin/icon.res" \
        "-Clink-arg=/libpath:$sdk/crt/lib/x86_64" "-Clink-arg=/libpath:$sdk/sdk/lib/um/x86_64" \
        "-Clink-arg=/libpath:$sdk/sdk/lib/ucrt/x86_64"
      # Of two programs Conveyor takes the one of this name for the app, to the letter.
      cp "$binary" "$binaries/simpmusic.exe"
      cp "$mcp" "$binaries/"
      # The names of the functions a crash report lists are in a file of their own.
      cp "${binary%/*}/simpmusic_desktop_rust.pdb" "$binaries/"
      # It also says how the linker was started. Written over in the same length, since it finds its parts by where they are.
      for place in "${places[@]}"; do
        PLACE=$place perl -0777 -pi -e '
          my $place = join "[/\\\\]", map { quotemeta } split m{/}, $ENV{PLACE};
          s/$place/"-" x length($&)/gie' "$binaries/simpmusic_desktop_rust.pdb"
      done
      ;;
  esac
  cp "$jar" "$companion/lib/"
  cp -RP "$root/mpv-natives/$slice" "$companion/mpv"
  jmods "$slice"
  "$packaging/runtime.sh" "$jdk" "$jmods" "$companion/runtime"
  for module in ${named//,/ }; do
    # A library that starts to need another module would only fail in somebody's hands.
    grep -qE "^MODULES=\"(.* )?$module[ \"]" "$companion/runtime/release" ||
      fail "the server needs the Java module $module now: add it to runtime.sh"
  done
  cp "$root/LICENSE" "$resources/licenses/SimpMusic-GPL-3.0.txt"
  # GPUI's two are those of the revision in Cargo.toml.
  cp "$packaging/licenses/"*.txt "$resources/licenses/"
  python3 "$packaging/mcp-licenses.py" > "$resources/licenses/simpmusic-mcp.txt" || fail 'the licences of simpmusic-mcp could not be read'
  # The other two do not start here.
  case $slice in macos-*) "$packaging/check.sh" "$companion" ;; esac
done

if wanted linux-x64; then
  step 'Making the AppImage'
  fetch https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64 \
    2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d "$tools/appimage-runtime"
  "$packaging/linux.sh" "$SIMPMUSIC_STAGE/linux-x64" "$sysroot" "$tools/appimage-runtime" "$version" "$work/SimpMusic-x86_64.AppImage"
  finished "$work/SimpMusic-x86_64.AppImage"
fi

machines=$(printf '%s\n' $slices | sed -n 's/^windows-x64$/windows.amd64/p; s/^macos-x64$/mac.amd64/p; s/^macos-arm64$/mac.aarch64/p')
if [ -n "$machines" ]; then
  step 'Packing and signing with Conveyor'
  fetch https://downloads.hydraulic.dev/conveyor/conveyor-22.0-mac-aarch64.zip 6985cbc1fc5f69fd4cc3a48816f3812eece1e62a83351595217e9cc7ab71291d "$tools/conveyor-22.0.zip"
  if [ ! -d "$tools/conveyor-22.0" ]; then
    ditto -xk "$tools/conveyor-22.0.zip" "$work/conveyor" || fail 'Conveyor could not be unpacked'
    mv "$work/conveyor" "$tools/conveyor-22.0"
  fi
  # In a home of its own: it leaves nothing in this one and takes no key from it. Free for open source projects.
  conveyor() {
    HOME=$work JAVA_TOOL_OPTIONS="-Duser.home=$work" CONVEYOR_AGREE_TO_LICENSE=1 CONVEYOR_SIGNING_KEY=$signing_key \
      "$tools/conveyor-22.0/Conveyor.app/Contents/MacOS/conveyor" "$@"
  }
  if [ -n "$signing_key" ]; then
    key='app.signing-key = ${env.CONVEYOR_SIGNING_KEY}'
  else
    conveyor keys generate --no-keyring --no-passphrase --output="$work/keys" >/dev/null || fail 'Conveyor made no key'
    key="include required(\"$work/keys/defaults.conf\")"
    echo 'Signed with a key of this build alone: to try, not to release.'
  fi
  printf '%s\n' "include required(\"$packaging/conveyor.conf\")" "$key" "app.machines = [" "$machines" "]" > "$work/build.conf"
  conveyor --cache-dir="$work/cache" -f "$work/build.conf" make --output-dir="$work/site" site ||
    fail 'Conveyor made no packages'
fi

if wanted windows-x64; then
  step 'Making the Windows installer'
  # What users copy into an AI app is the bare name "simpmusic-mcp", which Windows knows only by an alias in the package.
  # conveyor.conf gives it one, and the app must not be taken for a program of the command line.
  python3 - "$work/site/"simpmusic-*.x64.msix <<'PYTHON' || fail 'the .msix does not hold what AI apps need'
import re, struct, sys, zipfile

package = zipfile.ZipFile(sys.argv[1])
manifest = package.read("AppxManifest.xml").decode()


def subsystem(program):
    name = next(name for name in package.namelist() if name.lower().endswith(program))
    data = package.read(name)
    header = struct.unpack_from("<I", data, 0x3C)[0]
    return struct.unpack_from("<H", data, header + 24 + 68)[0]


wrong = []
if subsystem("simpmusic.exe") != 2:
    wrong.append("simpmusic.exe would open a console")
if subsystem("simpmusic-mcp.exe") != 3:
    wrong.append("simpmusic-mcp.exe has no console to speak over")
if not re.search(r'ExecutionAlias[^>]*Alias="simpmusic-mcp\.exe"', manifest, re.I):
    wrong.append("no alias for simpmusic-mcp.exe: conveyor.conf has to give it one (app.windows.manifests.msix.content)")
sys.exit("\n".join(wrong) or 0)
PYTHON
  # install.bat trusts the certificate and puts the .msix on without the network. Conveyor's own installer asks GitHub
  # Releases for the package, where that of a build not released yet is not to be found.
  mkdir "$work/windows"
  cp "$root/scripts/windows/install.bat" "$work/site/simpmusic.crt" "$work/site/"simpmusic-*.x64.msix "$work/windows/"
  (cd "$work/windows" && zip -q -0 "$work/SimpMusic-Windows-installer.zip" ./*)
  finished "$work/SimpMusic-Windows-installer.zip"
fi

if wanted macos-arm64 || wanted macos-x64; then
  step 'Wrapping the Mac apps'
  # The system may still be busy with the disk before.
  again() {
    local turn
    for turn in 1 2 3 4 5; do
      ! "$@" || return 0
      sleep 3
    done
    return 1
  }
  for zip in "$work/site/"simpmusic-*-mac-*.zip; do
    arch=${zip##*-mac-}
    arch=${arch%.zip}
    folder=$work/$arch image=$work/SimpMusic-$version-mac-$arch.dmg
    mkdir -p "$folder/.background" "$disk"
    ditto -xk "$zip" "$folder"
    ln -s /Applications "$folder/Applications"
    # The window scripts/wrap-mac-dmg.sh has Finder lay out, kept from the .dmg of 2.9.0: where nobody is logged in at a
    # screen, Finder does not answer. The file finds the picture by this name.
    cp "$packaging/dmg-window.DS_Store" "$folder/.DS_Store"
    sips -z 800 1400 "$root/composeApp/icon/dmg-background.png" --out "$folder/.background/dmg-bg-1400x800.png" >/dev/null
    cp "$root/composeApp/icon/circle_app_icon.icns" "$folder/.VolumeIcon.icns"
    chflags hidden "$folder/.DS_Store" "$folder/.VolumeIcon.icns"
    again hdiutil create -quiet -ov -volname SimpMusic -srcfolder "$folder" -fs HFS+ -format UDRW "$work/open.dmg" ||
      fail 'hdiutil made no disk'
    # That the disk has an icon of its own can only be said on the disk.
    again hdiutil attach -quiet -nobrowse -noautoopen -mountpoint "$disk" "$work/open.dmg" || fail 'the disk does not open'
    xcrun SetFile -a C "$disk"
    again hdiutil detach -quiet "$disk" || hdiutil detach -quiet -force "$disk" || fail 'the disk does not close'
    again hdiutil convert -quiet -ov "$work/open.dmg" -format UDZO -o "$image" || fail 'hdiutil could not pack the disk'
    rm -rf -- "$folder" "$work/open.dmg"
    finished "$image"
  done
fi

printf '\nMade:\n'
ls -lh "${packages[@]}"
