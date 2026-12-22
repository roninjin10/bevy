#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p .blood/reference
rustc --edition=2024 verify/timer.rs -o .blood/reference/timer
.blood/reference/timer > .blood/reference/timer.bin

cargo run --quiet --manifest-path verify/ecs/Cargo.toml --bin ecs > .blood/reference/world.bin
cargo run --quiet --manifest-path verify/ecs/Cargo.toml --bin app > .blood/reference/app.bin
cargo run --quiet --manifest-path verify/ecs/Cargo.toml --bin messages > .blood/reference/messages.bin
cargo run --quiet --manifest-path verify/ecs/Cargo.toml --bin input > .blood/reference/input.bin
blood run parity.main
