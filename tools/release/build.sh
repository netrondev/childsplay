#!/bin/sh
# Builds one release archive into dist/:
#   tools/release/build.sh linux     childsplay-v<version>-x86_64-linux.tar.gz
#   tools/release/build.sh windows   childsplay-v<version>-x86_64-windows.zip
#
# Meant for a fresh container, because it installs what it needs as root. Linux
# is built on Ubuntu 22.04, so the game runs on glibc 2.35 and newer. Windows is
# built with MinGW on Ubuntu 26.04: programs linked by the older MinGW in 24.04
# may not start on Windows. To build both here:
#   docker run --rm -v "$PWD:/src" -w /src ubuntu:22.04 tools/release/build.sh linux
#   docker run --rm -v "$PWD:/src" -w /src ubuntu:26.04 tools/release/build.sh windows
set -eu

system="$1"
rust=1.99.1
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
name="childsplay-v$version-x86_64-$system"

case "$system" in
    linux)
        target=x86_64-unknown-linux-gnu exe=childsplay
        packages="libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev" ;;
    windows)
        target=x86_64-pc-windows-gnu exe=childsplay.exe
        packages="gcc-mingw-w64-x86-64 g++-mingw-w64-x86-64 zip" ;;
    *) echo "unknown system: $system" >&2; exit 1 ;;
esac

export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
# shellcheck disable=SC2086 # several packages
apt-get install -y -qq --no-install-recommends \
    ca-certificates curl build-essential pkg-config $packages > /dev/null

# Everything is kept in target/release-<system>, so the next build is quicker.
export CARGO_TARGET_DIR="$PWD/target/release-$system"
export CARGO_HOME="$CARGO_TARGET_DIR/cargo-home" RUSTUP_HOME="$CARGO_TARGET_DIR/rustup-home"
export PATH="$CARGO_HOME/bin:$PATH"
if ! command -v rustup > /dev/null; then
    curl -sSf https://sh.rustup.rs | sh -s -- -y --no-modify-path --profile minimal --default-toolchain none
fi
rustup toolchain install "$rust" --profile minimal --target "$target" --no-self-update
cargo "+$rust" build --release --locked --target "$target"

rm -rf "dist/$name"*
mkdir -p "dist/$name/licences"
cp "$CARGO_TARGET_DIR/$target/release/$exe" README.md "dist/$name/"
cp LICENSE-MIT LICENSE-APACHE assets/LICENSE-*.txt "dist/$name/licences/"
cp assets/animals/CREDITS.md "dist/$name/licences/animal-recordings.md"
cd dist
case "$system" in
    linux) tar czf "$name.tar.gz" "$name" ;;
    windows) zip -qr "$name.zip" "$name" ;;
esac
rm -rf "$name"
ls -l "$name".*
