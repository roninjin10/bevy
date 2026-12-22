#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p .blood/reference
rustc --edition=2024 verify/timer.rs -o .blood/reference/timer
.blood/reference/timer > .blood/reference/timer.bin

for suite in world app messages input geometry transform hierarchy state; do
    cargo run --quiet --manifest-path verify/ecs/Cargo.toml --bin "$suite" > ".blood/reference/$suite.bin"
done
blood run parity.main
