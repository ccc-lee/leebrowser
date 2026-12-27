#!/bin/sh
# Builds everything: leegui's native library (in ../leegui), the page runner and build/leebrowser.
set -e
cd "$(dirname "$0")"
sh ../leegui/native/build.sh
cargo build --release --locked --manifest-path native/Cargo.toml
# The first `lee build` after installing lee also builds its back end, which fails in a project with
# leegui (https://github.com/ccc-lee/lee/pull/2), so an empty program outside this one goes first.
tmp=$(mktemp -d)
echo 'def main : IO Unit := pure ()' > "$tmp/first.lee"
(cd "$tmp" && lee build -o first first.lee)
rm -r "$tmp"
lee build
