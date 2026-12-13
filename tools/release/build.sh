#!/bin/bash
# Builds one release archive into dist/:
#   tools/release/build.sh linux     childsplay-v<version>-x86_64-linux.tar.gz
#   tools/release/build.sh windows   childsplay-v<version>-x86_64-windows.zip
#
# Needs no root and no Docker, only a recent Ubuntu with curl, cc, pkg-config and
# python3. Everything else is fetched into target/release-<system>, where it
# stays for the next build:
#   Linux is linked with the libraries of Ubuntu 22.04, so the game runs on glibc
#   2.35 and newer, wherever it was built.
#   Windows is built with the MinGW of Ubuntu 26.04: programs linked by the older
#   one in 24.04 may not start on Windows.
set -euo pipefail
cd "$(dirname "$0")/../.."

system="${1:-}"
rust=1.99.1
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
name="childsplay-v$version-x86_64-$system"
work="$PWD/target/release-$system"
root="$work/ubuntu"

# Unpacks packages of an Ubuntu release into $root, without installing them.
fetch() {
    local release="$1"; shift
    local wanted="$release $*"
    [[ "$(cat "$root/fetched" 2>/dev/null)" == "$wanted" ]] && return
    rm -rf "$root" "$work/apt"
    mkdir -p "$root" "$work"/apt/{lists,cache,debs}
    : > "$work/apt/status"
    local key=/usr/share/keyrings/ubuntu-archive-keyring.gpg pocket
    for pocket in "$release" "$release-updates"; do
        echo "deb [arch=amd64 signed-by=$key] http://archive.ubuntu.com/ubuntu $pocket main universe"
    done > "$work/apt/sources.list"
    local apt=(apt-get -qq
        -o "Dir::Etc::SourceList=$work/apt/sources.list" -o Dir::Etc::SourceParts=/dev/null
        -o "Dir::State::Lists=$work/apt/lists" -o "Dir::State::Status=$work/apt/status"
        -o "Dir::Cache=$work/apt/cache")
    "${apt[@]}" update
    (cd "$work/apt/debs" && "${apt[@]}" download "$@")
    for deb in "$work"/apt/debs/*.deb; do dpkg-deb -x "$deb" "$root"; done
    # Links such as /lib64/ld-linux-x86-64.so.2 must lead to these files, not to
    # this computer's own.
    local link
    find "$root" -type l -lname '/*' -print0 | while IFS= read -r -d '' link; do
        ln -sfn "$root$(readlink "$link")" "$link"
    done
    rm -rf "$work/apt"
    echo "$wanted" > "$root/fetched"
}

mkdir -p "$work"
case "$system" in
    linux)
        target=x86_64-unknown-linux-gnu exe=childsplay
        fetch jammy libc6 libc6-dev linux-libc-dev libgcc-s1 libffi8 libffi-dev \
            libasound2 libasound2-dev libudev1 libudev-dev libxkbcommon0 libxkbcommon-dev \
            libwayland-client0 libwayland-cursor0 libwayland-egl1 libwayland-server0 libwayland-dev
        export PKG_CONFIG_SYSROOT_DIR="$root"
        export PKG_CONFIG_LIBDIR="$root/usr/lib/x86_64-linux-gnu/pkgconfig:$root/usr/share/pkgconfig"
        export CFLAGS="--sysroot=$root"
        # Only for the game itself: with --target, build scripts don't get these.
        export RUSTFLAGS="-C link-arg=--sysroot=$root"
        ;;
    windows)
        target=x86_64-pc-windows-gnu exe=childsplay.exe
        fetch resolute gcc-mingw-w64-base gcc-mingw-w64-x86-64-win32 \
            gcc-mingw-w64-x86-64-win32-runtime binutils-mingw-w64-x86-64 \
            mingw-w64-common mingw-w64-x86-64-dev
        ln -sf x86_64-w64-mingw32-gcc-win32 "$root/usr/bin/x86_64-w64-mingw32-gcc"
        export PATH="$root/usr/bin:$PATH"
        ;;
    *) echo "usage: $0 linux|windows" >&2; exit 2 ;;
esac

# Its own Rust, so nobody else's is changed.
export CARGO_TARGET_DIR="$work" CARGO_HOME="$work/cargo-home" RUSTUP_HOME="$work/rustup-home"
export PATH="$CARGO_HOME/bin:$PATH"
if [[ ! -x "$CARGO_HOME/bin/rustup" ]]; then
    curl -sSf https://sh.rustup.rs |
        sh -s -- -y -q --no-modify-path --profile minimal --default-toolchain none
fi
rustup toolchain install "$rust" --profile minimal --target "$target" --no-self-update
cargo "+$rust" build --release --locked --target "$target"

rm -rf "dist/$name"*
mkdir -p "dist/$name/licences"
cp "$work/$target/release/$exe" README.md "dist/$name/"
cp LICENSE-MIT LICENSE-APACHE assets/LICENSE-*.txt "dist/$name/licences/"
cp assets/animals/CREDITS.md "dist/$name/licences/animal-recordings.md"
cd dist
case "$system" in
    linux) tar czf "$name.tar.gz" "$name" ;;
    windows) python3 -m zipfile -c "$name.zip" "$name" ;;
esac
rm -rf "$name"
ls -l "$name".*
