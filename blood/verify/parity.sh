#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p .blood/reference
rustc --edition=2024 verify/timer.rs -o .blood/reference/timer
.blood/reference/timer > .blood/reference/timer.bin

cargo build --quiet --jobs "${CARGO_BUILD_JOBS:-2}" --manifest-path verify/ecs/Cargo.toml --bins --target-dir verify/ecs/target
for suite in world app messages input geometry transform hierarchy state dependent color spaces models curves easing splines nurbs storage queries schedule access commands executor ticks running sub_apps registry runner paths assets loaders dependencies readers memory metadata meta_loads meta_write labels path_policy reload folders folder_waits pending settings watch watch_folders watch_labels inputs guards type_paths untyped reflection type_info reflect_paths path_access convert compare reconstruct apply collections typed reflect_components patch_components typed_resources reflect_bundles reflect_executor reflect_app mapping mapped_components world_filter dynamic_world world_builder world_ron world_reader world_loader world_asset instances spawner world_plugin observers lifecycle observer_conditions mapped_lifecycle world_roots spatial propagation frustum culling projection viewport window window_app pointer keyboard; do
    "verify/ecs/target/debug/$suite" > ".blood/reference/$suite.bin"
done
blood run parity.main
