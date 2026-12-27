#!/bin/sh
# Builds everything: leegui's native library (in ../leegui), the page runner and build/leebrowser.
set -e
cd "$(dirname "$0")"
sh ../leegui/native/build.sh
cargo build --release --locked --manifest-path native/Cargo.toml
lee build
