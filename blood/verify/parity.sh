#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p .blood/reference
rustc --edition=2024 verify/timer.rs -o .blood/reference/timer
.blood/reference/timer > .blood/reference/timer.bin
blood run bevy.verify.main
