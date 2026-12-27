#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
clean_target=${BEVY_REFERENCE_CLEAN_TARGET:-0}
case "$clean_target" in
    0|1) ;;
    *) echo "Invalid BEVY_REFERENCE_CLEAN_TARGET" >&2; exit 2 ;;
esac

# A complete set of reference executables can take several GiB. Keep Cargo's
# dependency cache and release just the fixture package between bounded batches.
batch_size=${BEVY_REFERENCE_BATCH_SIZE:-0}
case "$batch_size" in
    *[!0-9]*) echo "Invalid BEVY_REFERENCE_BATCH_SIZE" >&2; exit 2 ;;
esac

mkdir -p .blood/reference
# Run Bevy's parser verbatim with a table of component paths in place of the ECS registry.
query=../crates/bevy_inspector/src/entity_query.rs
{
    printf '%s\n' '#[derive(Default)]'
    sed -n '/^pub(crate) struct QueryComponents {$/,/^    pub(crate) fn build(/p' "$query" | sed '$d'
    printf '%s\n' '}'
    sed -n '/^fn words(/,/^    fn read(world:/p' "$query" | sed '$d'
    cat <<'RS'
    fn read(world: &World) -> Self {
        Self(world.iter().enumerate().map(|(id, path)| NamedComponent {
            id, path: path.to_string(), name: TypeName::parse(path).unwrap()
        }).collect())
    }
RS
    sed -n '/^    fn find(&self, name:/,/^fn display_names(/p' "$query"
    sed -n '/^fn display_names(/,/^}$/p' "$query" | sed '1d'
} > .blood/reference/entity_query.rs
cargo run --quiet --locked --manifest-path verify/inspector/Cargo.toml --bin entity_query > .blood/reference/entity_query.bin
# Compile Bevy's numeric formatting and history reduction functions verbatim.
diagnostic=../crates/bevy_inspector/src/diagnostic_list.rs
{
    sed -n '/^const GRAPH_BARS:/p' "$diagnostic"
    sed -n '/^fn bucket_means(/,/^fn write_rows(/p' "$diagnostic" | sed '$d'
} > .blood/reference/diagnostic_list.rs
cargo run --quiet --locked --manifest-path verify/inspector/Cargo.toml --bin diagnostic_list > .blood/reference/diagnostic_list.bin
# Compile the pinned developer-tools matcher, substituting only the two input types.
sed -n '/^pub fn fuzzy_match_entity_label(/,/^}$/p' ../crates/bevy_dev_tools/src/inspection/fuzzy_name_matching.rs > .blood/reference/inspection_names.rs
cargo run --quiet --locked --manifest-path verify/inspector/Cargo.toml --bin inspection_names > .blood/reference/inspection_names.bin
# Exercise the pinned US layout with the declared input variants as local fixture types.
layout=../crates/bevy_dev_tools/src/synthetic_input/us_layout.rs
{
    printf '%s\n' '#[derive(Clone, Copy, Debug, PartialEq)] enum KeyCode { Unmapped,'
    grep -Eo 'KeyCode::[A-Za-z0-9_]+' "$layout" | LC_ALL=C sort -u | sed 's/^KeyCode:://;s/$/,/'
    printf '%s\n' '}' '#[derive(Debug)] enum Key { Character(String),'
    grep -Eo 'Key::[A-Za-z0-9_]+' "$layout" | LC_ALL=C sort -u | grep -v '^Key::Character$' | sed 's/^Key:://;s/$/,/'
    printf '%s\n' '}' 'const CODES: &[KeyCode] = &['
    grep -Eo 'KeyCode::[A-Za-z0-9_]+' "$layout" | LC_ALL=C sort -u | sed 's/$/,/'
    printf '%s\n' '];' 'mod layout { use super::{Key,KeyCode};'
    sed -n '/^const PRINTABLE:/,$p' "$layout"
    printf '%s\n' '}'
} > .blood/reference/us_layout.rs
cargo run --quiet --locked --manifest-path verify/inspector/Cargo.toml --bin us_layout > .blood/reference/us_layout.bin
cargo run --quiet --locked --manifest-path verify/bsn/Cargo.toml --bin bsn > .blood/reference/bsn.bin
cargo run --quiet --locked --manifest-path verify/scene/Cargo.toml --bin scene > .blood/reference/scene.bin
cargo run --quiet --locked --manifest-path verify/tasks/Cargo.toml --bin slices > .blood/reference/task_slices.bin
find ../crates ../assets/shaders -type f -name '*.wesl' | LC_ALL=C sort > .blood/reference/shaders.list
cargo run --quiet --locked --manifest-path verify/shaders/Cargo.toml --bin shaders < .blood/reference/shaders.list > .blood/reference/shaders.bin
cargo run --quiet --locked --manifest-path verify/tasks/Cargo.toml --bin batches > .blood/reference/batches.bin
# Keep the pinned volume implementation and the std math backend it calls.
{
    echo 'mod ops {'
    sed -n '1,200 { /^    pub fn powf(/,/^    }/p; /^    pub fn log10(/,/^    }/p; }' ../crates/bevy_math/src/ops.rs
    echo '}'
    echo '#[derive(Clone, Copy, Debug)]'
    sed -n '/^pub enum Volume {$/,/^#\[cfg(test)\]$/p' ../crates/bevy_audio/src/volume.rs | sed '$d'
} > .blood/reference/volume.rs
rustc --edition 2024 verify/volume.rs -o .blood/reference/volume
.blood/reference/volume > .blood/reference/volume.bin
cargo run --quiet --locked --manifest-path verify/audio/Cargo.toml --bin spatial > .blood/reference/audio_spatial.bin
if [ "$clean_target" = 1 ]; then
    cargo clean --quiet --manifest-path verify/audio/Cargo.toml
fi
# Exercise Bevy's real debug stepping resource with all four-frame action sequences.
cargo run --quiet --locked --manifest-path verify/stepping/Cargo.toml --bin stepping > .blood/reference/stepping.bin
if [ "$clean_target" = 1 ]; then
    cargo clean --quiet --manifest-path verify/stepping/Cargo.toml
fi
# Extract the pinned Tick and TickLog algorithms without the surrounding ECS systems.
change=../crates/bevy_ecs/src/change_detection
{
    printf '%s\n' 'use core::{fmt,time::Duration};'
    sed -n '/^pub const CHECK_TICK_THRESHOLD:/p; /^pub const MAX_CHANGE_AGE:/p' "$change/mod.rs"
    printf '%s\n' '#[derive(Copy, Clone, Default, Debug, Eq, Hash, PartialEq)]'
    sed -n '/^pub struct Tick {$/,/^    pub(crate) fn relative_to(/p' "$change/tick.rs"
    sed -n '/^    pub(crate) fn relative_to(/,/^    }$/p' "$change/tick.rs" | sed '1d'
    printf '%s\n' '}'
    sed -n '/^pub(crate) const LEVEL_LEN:/,/^fn interpolate(/p' ../crates/bevy_inspector/src/details_panel/tick_log.rs |
        sed 's/derive(Resource, Debug, Default)/derive(Debug, Default)/'
    sed -n '/^fn interpolate(/,/^}$/p' ../crates/bevy_inspector/src/details_panel/tick_log.rs | sed '1d'
} > .blood/reference/tick_log.rs
rustc --edition 2024 verify/tick_log.rs -o .blood/reference/tick_log
.blood/reference/tick_log > .blood/reference/tick_log.bin
# Exercise upstream number conversion without building the inspector's UI dependencies.
writer=../crates/bevy_inspector/src/details_panel/edit.rs
{
    printf '%s\n' '#[derive(Clone, Copy)]'
    sed -n '/^pub enum NumericValue {$/,/^}$/p' ../crates/bevy_ui_widgets/src/numeric.rs
    sed -n '/^enum FieldWrite {$/,/^}$/p; /^fn assign</,/^}$/p; /^fn write_number_field(/,/^}$/p; /^fn assign_bits</,/^}$/p' "$writer" |
        sed 's/dyn PartialReflect/dyn Any/g; s/try_downcast_mut/downcast_mut/g'
} > .blood/reference/inspector_writer.rs
rustc --edition 2024 verify/inspector_writer.rs -o .blood/reference/inspector_writer
.blood/reference/inspector_writer > .blood/reference/inspector_writer.bin
cargo run --quiet --locked --manifest-path verify/controller/Cargo.toml --target-dir verify/controller/target --bin controllers > .blood/reference/controllers.bin
cargo run --quiet --locked --manifest-path verify/controller/Cargo.toml --target-dir verify/controller/target --bin orbit > .blood/reference/orbit.bin
cargo run --quiet --locked --manifest-path verify/controller/Cargo.toml --target-dir verify/controller/target --bin transitions > .blood/reference/transitions.bin
cargo run --quiet --locked --manifest-path verify/controller/Cargo.toml --target-dir verify/controller/target --bin gizmos > .blood/reference/gizmos.bin
cargo run --quiet --locked --manifest-path verify/controller/Cargo.toml --target-dir verify/controller/target --bin geometry > .blood/reference/gizmo_geometry.bin
cargo run --quiet --locked --manifest-path verify/controller/Cargo.toml --target-dir verify/controller/target --bin handles > .blood/reference/handles.bin
if [ "$clean_target" = 1 ]; then
    cargo clean --quiet --manifest-path verify/controller/Cargo.toml --target-dir verify/controller/target
fi
cargo run --quiet --locked --manifest-path verify/diagnostic/Cargo.toml --target-dir verify/diagnostic/target --bin diagnostics > .blood/reference/diagnostics.bin
if [ "$clean_target" = 1 ]; then
    cargo clean --quiet --manifest-path verify/diagnostic/Cargo.toml --target-dir verify/diagnostic/target
fi
cargo run --quiet --locked --manifest-path verify/fonts/Cargo.toml --target-dir verify/fonts/target --bin glyphs > .blood/reference/glyphs.bin
cargo run --quiet --locked --manifest-path verify/fonts/Cargo.toml --target-dir verify/fonts/target --bin layout > .blood/reference/text_layout.bin
cargo run --quiet --locked --manifest-path verify/fonts/Cargo.toml --target-dir verify/fonts/target --bin pairs > .blood/reference/pairs.bin
cargo run --quiet --locked --manifest-path verify/fonts/Cargo.toml --target-dir verify/fonts/target --bin cursor > .blood/reference/cursor.bin
cargo run --quiet --locked --manifest-path verify/fonts/Cargo.toml --target-dir verify/fonts/target --bin editor > .blood/reference/editor.bin
if [ "$clean_target" = 1 ]; then
    cargo clean --quiet --manifest-path verify/fonts/Cargo.toml --target-dir verify/fonts/target
fi

# Compile the pinned UI axis resolver and text field measure with their
# original Taffy dimensions. These methods never access the layout buffer.
measure=../crates/bevy_ui/src/measurement.rs
{
    sed -n '/^pub struct MeasureArgs/,/^}/p' "$measure" | sed '/pub buffer:/d'
    sed -n '/^pub struct ResolvedAxis/,/^}/p; /^fn resolve_axis(/,/^}/p; /^pub trait Measure:/,/^}/p' "$measure"
    echo "impl MeasureArgs<'_> {"
    sed -n '/^    pub fn resolve_width(/,/^}/p' "$measure"
    sed -n '/^struct TextInputMeasure {/,/^}/p; /^impl crate::Measure for TextInputMeasure {/,/^}/p' ../crates/bevy_ui/src/widget/text_input_layout.rs
} > .blood/reference/measure.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin measure > .blood/reference/measure.bin
{
    echo '{'
    sed -n '/let logical_line_height = match/,/visible_lines \* logical_line_height \* target.scale_factor()/p' ../crates/bevy_ui/src/widget/text_input_layout.rs
    echo '}'
} > .blood/reference/visible_lines.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin visible_lines > .blood/reference/visible_lines.bin
# Reuse the pinned implementations without Bevy's reflection derives.
val=../crates/bevy_ui/src/val.rs
geometry=../crates/bevy_ui/src/geometry.rs
{
    sed -n '/^pub struct ValContext {/,/^}/p' "$val"
    echo '#[derive(Copy, Clone, Debug, PartialEq, Eq)]'
    sed -n '/^pub enum ValUnit {/,/^}/p; /^impl ValUnit {/,/^}/p; /^impl core::str::FromStr for ValUnit {/,/^}/p' "$val"
    echo '#[derive(Copy, Clone, Debug)]'
    sed -n '/^pub enum Val {/,/^}/p; /^pub enum ValParseError {/,/^}/p; /^impl core::str::FromStr for Val {/,/^}/p; /^impl PartialEq for Val {/,/^}/p' "$val"
    sed -n '/^pub enum ValArithmeticError {/,/^}/p' "$val" | sed '/#\[error/d'
    sed -n '/^impl Val {/,/^}/p' "$val" | sed '/^    \/\/\//d; /^    pub fn calc(/,/^    }/d'
    sed -n '/^pub fn resolve_calc(/,/^}/p; /^pub struct CalcContext/,/^}/p; /^impl CalcContext/,/^}/p' "$val"
    for name in UiRect UiPosition CornerRadius; do
        echo '#[derive(Copy, Clone)]'
        sed -n "/^pub struct $name {/,/^}/p; /^impl $name {/,/^}/p" "$geometry"
    done
} > .blood/reference/lengths.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin lengths > .blood/reference/lengths.bin
transform=../crates/bevy_ui/src/ui_transform.rs
layout=../crates/bevy_ui/src/layout/mod.rs
rotation=../crates/bevy_math/src/rotation2d.rs
{
    echo '#[derive(Clone, Copy)]'
    sed -n '/^pub struct Rot2 {/,/^}/p; /^impl From<Rot2> for Mat2 {/,/^}/p' "$rotation"
    echo 'impl Rot2 {'
    sed -n '/pub const IDENTITY:/p' "$rotation"
    echo '}'
    sed -n '/^pub struct Val2 {/,/^}/p; /^impl Val2 {/,/^}/p; /^pub struct UiTransform {/,/^}/p; /^impl UiTransform {/,/^}/p' "$transform" | sed '/^    \/\/\//d; /^    pub fn .*ValNum/,/^    }/d'
} > .blood/reference/ui_transform.rs
{
    echo '{'
    sed -n '/let layout_size = Vec2::new(layout.size.width/,/0.5 \* (layout_size - parent_size);/p; /let mut local_transform = transform.compute_affine/,/inherited_transform \*= local_transform;/p; /let scroll_position: Vec2 = maybe_scroll_position/,/let physical_scroll_position = clamped_scroll_position.floor();/p' "$layout"
    echo '(inherited_transform, physical_scroll_position) }'
} > .blood/reference/ui_place.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin placement > .blood/reference/placement.bin
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin flex > .blood/reference/flex.bin
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin wrap > .blood/reference/wrap.bin
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin flex_tree > .blood/reference/flex_tree.bin
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin grid > .blood/reference/grid.bin
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin tracks > .blood/reference/tracks.bin
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin grid_tree > .blood/reference/grid_tree.bin
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin block > .blood/reference/block.bin
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin position > .blood/reference/position.bin
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin ui_clip > .blood/reference/ui_clip.bin
{
    echo '{'
    sed -n '/let resolve_val = |val: Val/,/let transform = geometry.transform \*/p' ../crates/bevy_ui_render/src/box_shadow.rs | sed 's/continue;/return None;/'
    echo 'Some((transform, shadow_size, bounds, radius, blur_radius))'
    echo '}'
} > .blood/reference/box_shadow.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin box_shadow > .blood/reference/box_shadow.bin
{
    echo '#[derive(Default, Copy, Clone)]'
    sed -n '/^pub enum RadialGradientShape {/,/^}/p; /^const fn .*_side/,/^}/p; /^impl RadialGradientShape {/,/^}/p' ../crates/bevy_ui/src/gradients.rs
    sed -n '/^pub fn compute_gradient_line_length(/,/^}/p; /^fn interpolate_color_stops(/,/^}/p; /^fn compute_color_stops(/,/^}/p' ../crates/bevy_ui_render/src/gradient.rs
} > .blood/reference/gradient.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin gradient > .blood/reference/gradient.bin
{
    sed -n '/^pub struct BorderRect {/,/^}/p' ../crates/bevy_sprite/src/texture_slice/border_rect.rs
    echo '#[derive(Default)]'
    sed -n '/^pub enum SliceScaleMode {/,/^}/p' ../crates/bevy_sprite/src/texture_slice/slicer.rs
    sed -n '/^pub struct TextureSlicer {/,/^}/p' ../crates/bevy_sprite/src/texture_slice/slicer.rs
    echo '#[derive(Default)]'
    sed -n '/^pub enum SpriteImageMode {/,/^}/p' ../crates/bevy_sprite/src/sprite.rs
    sed -n '/^fn compute_texture_slices(/,/^}/p; /^fn compute_tiled_axis(/,/^}/p; /^fn compute_tiled_subaxis(/,/^}/p' ../crates/bevy_ui_render/src/ui_texture_slice_pipeline.rs
} > .blood/reference/slices.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin slices > .blood/reference/slices.bin
{
    sed -n '/^const BOKEH_/p' ../crates/bevy_ui_render/src/blur.rs
    echo '#[derive(Debug, Clone, Copy, PartialEq)]'
    sed -n '/^pub enum BlurSetting {/,/^}/p; /^impl BlurSetting {/,/^}/p; /^fn bokeh_normalization(/,/^}/p; /^struct ComputedBlurRegion {/,/^}/p; /^impl ComputedBlurRegion {/,/^}/p; /^pub struct BlurRegionCamera</,/^}/p; /^impl<const N: usize> BlurRegionCamera<N> {/,/^}/p' ../crates/bevy_ui_render/src/blur.rs
} > .blood/reference/blur.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin blur > .blood/reference/blur.bin
slider=../crates/bevy_ui_widgets/src/slider.rs
{
    echo '#[derive(Clone, Copy, Default)]'
    sed -n '/^pub enum SliderOrientation {/,/^}/p; /^impl SliderOrientation {/,/^}/p' "$slider"
    echo '#[derive(Clone, Copy, Default)]'
    sed -n '/^pub enum TrackClick {/,/^}/p; /^pub struct Slider {/,/^}/p; /^pub struct SliderRange {/,/^}/p; /^impl SliderRange {/,/^}/p; /^pub struct SliderPrecision(/p; /^impl SliderPrecision {/,/^}/p; /^pub struct SliderDragState {/,/^}/p' "$slider"
    echo 'impl UiGlobalTransform {'
    sed -n '/^    pub fn try_inverse(/,/^    }/p' ../crates/bevy_ui/src/ui_transform.rs
    echo '} impl ComputedNode {'
    sed -n '/^    pub fn normalize_point(/,/^    }/p' ../crates/bevy_ui/src/ui_node.rs
    echo '} macro_rules! press_value { ($slider:ident,$node:ident,$transform:ident,$press:ident,$node_target:ident,$ui_scale:ident,$range:ident,$precision:ident,$thumb_size:ident,$value:ident,$step:ident,$out:ident) => {{'
    echo 'let (slider,node,transform,press,node_target,ui_scale,range,precision,thumb_size,value,step) = ($slider,$node,$transform,$press,$node_target,$ui_scale,$range,$precision,$thumb_size,$value,$step);'
    sed -n '/^        let is_vertical = slider.orientation/p; /^        let Some(normalized_pos)/,/^        });/p' "$slider"
    echo '*$out = new_value; }}; }'
    echo 'macro_rules! drag_value { ($slider:ident,$node:ident,$transform:ident,$ui_scale:ident,$range:ident,$precision:ident,$thumb_size:ident,$drag:ident,$distance:ident) => {{'
    echo 'let (slider,node,transform,ui_scale,range,precision,thumb_size,drag,distance) = ($slider,$node,$transform,$ui_scale,$range,$precision,$thumb_size,$drag,$distance);'
    sed -n '/^    let is_vertical = slider.orientation/,/^    let distance = transform.transform_vector2/p; /^    let slider_size = if is_vertical/,/^    );/p' "$slider"
    echo 'rounded_value }}; }'
} > .blood/reference/slider.rs
widget_dir=../crates/bevy_ui_widgets/src
{
    echo 'fn radio(key: &Key, radio_buttons: &[(u8,bool)], selected: &mut u8) { let event = key;'
    sed -n '/^fn radio_group_on_key_input(/,/^}/p' "$widget_dir/radio.rs" |
        sed -n '/^        if event.state/,/^            let key_code =/p; /^            if radio_buttons.is_empty()/,/^            let (next_id, _) =/p'
    echo '*selected = next_id; } }'
    echo 'fn button(input_event: &Key, disabled: bool) -> u8 { if !disabled {'
    sed -n '/^fn button_on_key_event(/,/^}/p' "$widget_dir/button.rs" | sed -n '/^        if !input_event.repeat/,/^        {$/p'
    echo 'return 1; } } 0 }'
    echo 'fn checkbox(event: &Key, is_checked: bool) -> u8 {'
    sed -n '/^fn checkbox_on_key_input(/,/^}/p' "$widget_dir/checkbox.rs" | sed -n '/^        if event.state/,/^        {$/p; s/^                value: \(.*\),$/return (\1) as u8;/p'
    echo '} 255 }'
} > .blood/reference/control_keys.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin slider > .blood/reference/slider.bin
{
    echo 'fn caption(value: (f32,), precision: i32) -> String {'
    sed -n '/^                let label = format!("{}", value.0);/,/^                };/p' ../crates/bevy_feathers/src/controls/slider.rs | sed 's/text\.0 = if/return if/'
    echo '}'
} > .blood/reference/feathers.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin feathers > .blood/reference/feathers.bin
sed -e '/^use bevy_/d' -e '/^#\[component/d' -e 's/Component, //g' -e 's/, Reflect//g' -e 's/(range, value) => {/(_, _) => {/' -e '/warn_once!/d' ../crates/bevy_ui_widgets/src/numeric.rs > .blood/reference/numeric.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin numeric > .blood/reference/numeric.bin
number=../crates/bevy_feathers/src/controls/number_input.rs
{
    sed -n '/^const BASE_DRAG_SPEED:/p; /^pub struct SoftLimit(/p; /^pub struct HardLimit(/p' "$number"
    echo '#[derive(Clone, Copy)]'
    sed -n '/^pub struct NumberInputPrecision(/p; /^impl NumberInputPrecision {/,/^}/p' "$number"
    echo '#[derive(Clone, Copy)]'
    sed -n '/^pub struct NumberInputStep(/p; /^impl NumberInputStep {/,/^}/p; /^impl Default for NumberInputStep {/,/^}/p' "$number"
    echo '#[derive(Default)]'
    sed -n '/^pub enum NumberInputWrap {/,/^}/p; /^struct DragState {/,/^}/p; /^fn drag_speed_and_precision(/,/^}/p; /^fn precision_for_drag_speed(/,/^}/p; /^fn drag_value_with_limits(/,/^}/p; /^fn dragged_value(/,/^}/p; /^fn chevron_value(/,/^}/p; /^fn effective_precision(/,/^}/p; /^fn apply_hard_limit(/,/^}/p' "$number"
} > .blood/reference/number_types.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin number > .blood/reference/number.bin
{
    sed -n '/^pub trait UnitsFormat:/,/^}/p; /^pub fn format_display_value(/,/^}/p; /^pub fn format_number(/,/^}/p; /^fn format_value(/,/^}/p; /^fn fit_number_text(/,/^}/p; /^fn split_leading_number(/,/^}/p; /^fn trim_fraction_zeros(/,/^}/p; /^fn rounded_numbers(/,/^}/p; /^fn parse_value(/,/^}/p; /^fn parse_number(/,/^}/p; /^pub struct Dimensionless;/,/^impl StandardUnitKind for RatioPercent {/p' "$number"
    sed -n '/^impl StandardUnitKind for RatioPercent {/,/^}/p' "$number" | sed '1d'
} > .blood/reference/units_types.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin units > .blood/reference/units.bin
split_src=../crates/bevy_ui_widgets/src/split_pane.rs
{
    sed -n '/^pub struct SplitPaneDragState {/,/^}/p' "$split_src"
    echo 'impl SplitPaneDragState {'
    sed -n '/^    fn proposed_sizes(/,/^}/p' "$split_src"
} > .blood/reference/split.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin split > .blood/reference/split.bin
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin pane_layout > .blood/reference/pane_layout.bin
cursor_src=../crates/bevy_winit/src/cursor/custom_cursor.rs
sed -n '/^pub(crate) fn calculate_effective_rect(/,/^}/p; /^pub(crate) fn extract_rgba_pixels(/,/^}/p; /^pub(crate) fn extract_and_transform_rgba_pixels(/,/^}/p; /^pub(crate) fn transform_hotspot(/,/^}/p' "$cursor_src" | sed 's/bytemuck::cast_ref::<\[u8; 4\], f32>(chunk)/f32::from_ne_bytes(*chunk)/;s/ops::round/f32::round/' > .blood/reference/cursor_image.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin cursor_image > .blood/reference/cursor_image.bin
scrollbar_src=../crates/bevy_ui_widgets/src/scrollbar.rs
sed -n '/^        fn size_and_pos(/,/^        }$/p; /^        fn adjust_scroll_pos(/,/^        }$/p' "$scrollbar_src" > .blood/reference/scrollbar.rs
sed -n '/^fn nearest_delta(/,/^}/p' ../crates/bevy_ui/src/scroll_into_view.rs >> .blood/reference/scrollbar.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin scrollbar > .blood/reference/scrollbar.bin
{
    echo 'fn navigate(event: &Key, list_items: &[(Entity,bool,bool)], active_descendant: ActiveDescendant, focus_visible: &mut Visible, commands: &mut Changes) { let listbox = 9;'
    sed -n '/^fn listbox_on_key_input(/,/^}/p' ../crates/bevy_ui_widgets/src/list.rs |
        sed -n '/^        if event.state/,/^            let key_code/p; /^            if list_items.is_empty()/,/^        }$/p'
    echo '}'
} > .blood/reference/listbox.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin listbox > .blood/reference/listbox.bin
{
    echo 'fn navigate(mut input: Input, tablist: TabList, selection: Selected, tabs: Tabs, focus: &mut Focus, focus_visible: &mut Visible, commands: &mut Changes) { let children = [0,1,2,3]; let parent = Parent;'
    sed -n '/^fn tab_on_key_input(/,/^}/p' ../crates/bevy_ui_widgets/src/tabs.rs | sed -n '/^    let event = /,$p'
} > .blood/reference/tab_keys.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin tab_keys > .blood/reference/tab_keys.bin
{
    echo 'impl Global {'
    sed -n '/^    pub fn try_inverse(&self)/,/^    }$/p' ../crates/bevy_ui/src/ui_transform.rs
    echo '}'
    echo 'fn sync(accessible: &mut Record, node: Node, ui_transform: Global, maybe_parent_transform: Option<Global>) {'
    sed -n '/^fn sync_bounds_and_transforms(/,/^}/p' ../crates/bevy_ui/src/accessibility.rs | sed -n '/^        accessible.set_bounds(/,/^            accessible.clear_transform();/p'
    echo '}}'
} > .blood/reference/accessibility.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin accessibility > .blood/reference/accessibility.bin
sed -n '/^fn visible_rows(/,/^}/p; /^fn child_containers</,/^}/p; /^fn collect_levels(/,/^}/p' ../crates/bevy_ui_widgets/src/tree.rs | sed 's/Query<\&Children>/ChildrenQuery/g;s/Query<\&mut TreeItem>/RowQuery/g;s/Query<(), With<TreeItemChildren>>/ContainerQuery/g' > .blood/reference/tree_rows.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin tree_rows > .blood/reference/tree_rows.bin
sed -n '/^const SCREEN_EDGE_MARGIN:/p; /^fn clamped_pointer_offset(/,/^}/p; /^fn length_bounds(/,/^}/p; /^fn resized(/,/^}/p' ../crates/bevy_ui_widgets/src/dialog.rs > .blood/reference/dialog.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin dialog > .blood/reference/dialog.bin
{
    printf '%s\n' '{'
    sed -n '/^        let scale = ui_scale\.0\.max(f32::EPSILON);/p; s/^                (transform.translation.*$/        let overlay_origin = &;/p; /^        let position =$/,+1p' ../crates/bevy_ui_widgets/src/drag_proxy.rs
    printf '%s\n' 'position' '}'
} > .blood/reference/drag_proxy.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin drag_proxy > .blood/reference/drag_proxy.bin
popover_src=../crates/bevy_ui_widgets/src/popover.rs
{
    printf '%s\n' '#[derive(Clone, Copy, Default)]'
    sed -n '/^pub struct Rect {/,/^}/p' ../crates/bevy_math/src/rects/rect.rs
    printf '%s\n' 'impl Rect {'
    sed -n '/^    pub const fn width(/,/^    }/p; /^    pub const fn height(/,/^    }/p; /^    pub const fn area(/,/^    }/p; /^    pub fn intersect(/,/^    }/p; /^    pub const fn inflate(/,/^    }/p' ../crates/bevy_math/src/rects/rect.rs
    printf '%s\n' '}' '#[derive(Clone, Copy, Default)]'
    sed -n '/^pub enum PopoverSide {/,/^}/p; /^impl PopoverSide {/,/^}/p' "$popover_src"
    printf '%s\n' '#[derive(Clone, Copy, Default)]'
    sed -n '/^pub enum PopoverAlign {/,/^}/p; /^pub struct PopoverPlacement {/,/^}/p; /^pub struct PopoverArrowPosition {/,/^}/p; /^const ARROW_TOLERANCE:/p; /^impl PopoverArrowPosition {/,/^    fn rotation(/p' "$popover_src" | sed '/^    fn rotation(/d'
    printf '%s\n' '}' 'fn place(popover: Popover, anchor_rect: Rect, computed_node: ComputedNode, computed_target: Target) -> (Rect, PopoverSide) {'
    sed -n '/^        let window_rect = Rect {/,/^        .inflate(-popover.window_margin);/p; /^        let mut best_occluded =/,/^        \/\/ Update node properties/p' "$popover_src"
    printf '%s\n' '(best_rect, best_side)' '}'
} > .blood/reference/popover.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin popover > .blood/reference/popover.bin
tooltip_src=../crates/bevy_ui_widgets/src/tooltip.rs
{
    printf '%s\n' '#[derive(Clone, Copy)]'
    sed -n '/^struct ShownTooltip {/,/^}/p' "$tooltip_src"
    printf '%s\n' '#[derive(Default)]'
    sed -n '/^pub struct TooltipState {/,/^}/p; /^impl TooltipState {/,/^}/p' "$tooltip_src"
    printf '%s\n' 'fn step(state: &mut TooltipState, now: Duration, owners: &Owners, input: Frame, mut commands: &mut Commands, delays: &Delays) {' 'let Frame { hover_owner, focus_owner, moved, dismiss, pressed } = input;'
    sed -n '/^    let from_hover = hover_owner.is_some();/,/^    let (anchor, camera) =/p' "$tooltip_src" | sed '/^    let (anchor, camera) =/d; s/pointer_space.mouse_pressed()/pressed/'
    sed -n '/^    state.shown = Some(ShownTooltip { owner, disabled });/p' "$tooltip_src"
    printf '%s\n' 'commands.show = owner;' '}'
} > .blood/reference/tooltip.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin tooltip > .blood/reference/tooltip.bin
menu_src=../crates/bevy_ui_widgets/src/menu.rs
{
    printf '%s\n' '#[derive(Clone, Copy, Default, PartialEq)]'
    sed -n '/^pub enum MenuLayout {/,/^}/p; /^fn open_key(/,/^}/p; /^fn close_key(/,/^}/p; /^fn navigates(/,/^}/p' "$menu_src"
    printf '%s\n' 'fn popup_key(menu: MenuPopup, submenu: Option<MenuLayout>, key: KeyCode) -> u8 {'
    sed -n '/^        let closes_submenu = submenu.is_some_and/,/^        });/p' "$menu_src" | sed 's/holder_layout(item, \&q_parent, \&q_popup)/item/'
    awk '
        /let closes_submenu = submenu.is_some_and/ { active=1 }
        active && /^        match key {/ { print; next }
        active && /^            (_ if closes_submenu|KeyCode::.*) => {/ { sub(/ {$/,""); print; next }
        active && /action: MenuAction::CloseSubmenu/ { print "1," }
        active && /action: MenuAction::CloseAll/ { print "2," }
        active && /tab_navigation.navigate/ { sub(/^.*NavAction::/,""); sub(/\).*/,""); print "NavAction::" $0 " as u8," }
        active && /^            _ =>/ { print "_ => 0, } }"; exit }
    ' "$menu_src"
} > .blood/reference/menu_keys.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin menu_keys > .blood/reference/menu_keys.bin
dock_src=../crates/bevy_ui_widgets/src/dock
{
    # Retain the tree operations and drop geometry without ECS or serde derives.
    sed -n '/^#\[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Reflect)/,/^#\[cfg(test)\]/p' "$dock_src/tree.rs" |
        sed '/^#\[cfg_attr(/,/^)]/d; /^#\[reflect/d; /^#\[cfg(test)/d; /^[[:space:]]*#\[error/d; s/, Reflect)/)/; s/derive(Component, /derive(/; s/derive(Error, /derive(/'
    printf '%s\n' '#[derive(Clone, Copy)]'
    sed -n '/^pub enum DockDropZone {/,/^}/p; /^impl DockDropZone {/,/^}/p' "$dock_src/drop.rs"
} > .blood/reference/dock.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin dock > .blood/reference/dock.bin
feathers=../crates/bevy_feathers/src
{
    printf '%s\n' '#[allow(dead_code)] mod palette { use crate::Color;'
    sed -n '/^pub const /p' "$feathers/palette.rs"
    printf '%s\n' '}' 'mod tokens {'
    sed '/^\/\/!/d;s/use crate::theme::/use crate::/g' "$feathers/tokens.rs"
    printf '%s\n' '}' 'use tokens::semantic;' '#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Hash)]'
    sed -n '/^pub enum SurfaceLevel {/,/^}/p; /^pub struct ThemeProps {/,/^}/p' "$feathers/theme.rs"
    printf '%s\n' 'impl ThemeProps {'
    sed -n '/^    pub fn context_color(/,/^    }/p; /^impl ThemeProps/,$ { /^impl UiTheme/q; }' "$feathers/theme.rs" |
        sed '/warn_once!/d;s/return palettes::/palettes::/;s/palettes::basic::FUCHSIA.into()/panic!("unassigned token")/g'
    printf '%s\n' '}' 'impl Color {'
    sed -n '/^    fn lighter(/,/^    }/p' ../crates/bevy_color/src/oklcha.rs
    printf '%s\n' '}'
    sed -n '/^pub fn create_dark_theme()/,$p' "$feathers/dark_theme.rs"
} > .blood/reference/theme.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin theme > .blood/reference/theme.bin
feathers=../crates/bevy_feathers/src
controls=$feathers/controls
{
    printf '%s\n' '#[allow(dead_code)] mod tokens {'
    sed '/^pub mod semantic {/,$d; /^\/\/!/d; s/use crate::theme::/use crate::/g' "$feathers/tokens.rs" |
        sed '/^\/\/\//d; /^#\[/d'
    printf '%s\n' '}' '#[derive(Clone, Copy)]'
    sed -n '/^pub enum ButtonVariant {/,/^}/p' "$controls/button.rs" | sed '/#\[default\]/d'
    printf '%s\n' 'fn button(variant:ButtonVariant,disabled:bool,pressed:bool,hovered:bool)->[ThemeToken;2]{'
    sed -n '/^    let bg_token = match/,/^    let cursor_shape = match/{ /let cursor_shape/!p; }' "$controls/button.rs"
    printf '%s\n' '[bg_token,font_color_token]}'
    for kind in checkbox radio; do
        printf 'fn %s(disabled:bool,checked:bool,pressed:bool,hovered:bool,activate_on_press:bool)->[ThemeToken;4]{\n' "$kind"
        sed -n '/^    let outline_.*_token = if checked/,/^    let cursor_shape = match/{ /let cursor_shape/!p; }' "$controls/$kind.rs"
        printf '%s\n' '[outline_bg_token,outline_border_token,mark_token,font_color_token]}'
    done
    printf '%s\n' 'fn switch(disabled:bool,checked:bool,pressed:bool,hovered:bool,activate_on_press:bool)->[ThemeToken;4]{'
    sed -n '/^    let outline_border_token = if checked/,/^    let slide_pos = match/{ /let slide_pos/!p; }' "$controls/toggle_switch.rs"
    printf '%s\n' '[outline_bg_token,outline_border_token,slide_bg_token,slide_border_token]}'
    printf '%s\n' 'fn slider(disabled:bool,pressed:bool,hovered:bool)->[ThemeToken;3]{'
    sed -n '/^    let bar_color = theme.context_color(/,/^    let cursor_shape = match/{ /let cursor_shape/!p; }' "$controls/slider.rs" |
        sed 's/= theme.context_color(/=/; s/\&if /if /; /^        context,$/d; /^    );/d; s/^        },$/        };/'
    printf '%s\n' '[bar_color,bg_color,text_token]}'
} > .blood/reference/controls.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin controls > .blood/reference/controls.bin
svg=../crates/bevy_image/src/svg.rs
{
    sed -n '/^const MAX_DIMENSION:/p; /^pub struct Svg {/,/^}/p' "$svg"
    printf '%s\n' 'impl Svg {'
    sed -n '/^    pub fn size(&self)/,/^}/p' "$svg"
    printf '%s\n' '#[derive(Clone,Copy,Debug,Default)]'
    sed -n '/^pub enum SvgRasterSize {/,/^}/p; /^impl SvgRasterSize {/,/^}/p; /^pub enum SvgSelector {/,/^}/p' "$svg" |
        sed '/^pub enum SvgSelector/i\
#[derive(Clone,Debug,Default,PartialEq)]
'
    sed -n '/^pub struct SvgRasterLayout {/,/^}/p; /^impl SvgRasterLayout {/,/^}/p; /^pub struct SvgRaster {/,/^}/p;
        /^fn tiny_skia_to_affine2(/,/^}/p; /^fn affine2_to_tiny_skia(/,/^}/p;
        /^fn to_pixels(/,/^}/p; /^fn bleed_edges</,/^}/p; /^fn find_node</,/^}/p' "$svg"
} > .blood/reference/svg.rs
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin svg > .blood/reference/svg.bin
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin aspect > .blood/reference/aspect.bin
if [ "$clean_target" = 1 ]; then
    cargo clean --quiet --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target
fi

rustc --edition=2024 --crate-name bevy_fuzzy --crate-type rlib ../crates/bevy_fuzzy/src/lib.rs -o .blood/reference/libbevy_fuzzy.rlib
rustc --edition=2024 verify/fuzzy.rs --extern bevy_fuzzy=.blood/reference/libbevy_fuzzy.rlib -o .blood/reference/fuzzy
.blood/reference/fuzzy > .blood/reference/fuzzy.bin
rustc --edition=2024 verify/timer.rs -o .blood/reference/timer
.blood/reference/timer > .blood/reference/timer.bin

# Reuse Bevy's device-independent readback layout and screenshot conversion.
{
    echo 'struct RenderDevice; impl RenderDevice {'
    sed -n '/^    pub const fn align_copy_bytes_per_row(/,/^    }/p' ../crates/bevy_render/src/renderer/render_device.rs
    echo '}'
    sed -n -e '/^pub(crate) const fn align_byte_size(/,/^}/p' \
        -e '/^pub(crate) const fn get_aligned_size(/,/^}/p' \
        -e '/^pub(crate) fn layout_data(/,/^}/p' ../crates/bevy_render/src/gpu_readback.rs
    echo 'fn encode(dyn_img: DynamicImage) -> DynamicImage {'
    echo 'if matches!(dyn_img, DynamicImage::ImageRgb32F(_) | DynamicImage::ImageRgba32F(_)) {'
    sed -n -e '/^                                let rgb = dyn_img.into_rgb32f();/,/^                                DynamicImage::ImageRgb8(encoded)$/p' \
        -e '/^                    } else {$/,/^                        DynamicImage::ImageRgb8(dyn_img.to_rgb8())$/p' \
        ../crates/bevy_render/src/view/window/screenshot.rs
    echo '} }'
} > .blood/reference/readback.rs

# Use the camera's exact D65 conversion and uniform declaration with encase.
view=../crates/bevy_render/src/view/mod.rs
{
    sed -n -e '/^static RGB_TO_LMS:/,/^);/p' -e '/^static LMS_TO_RGB:/,/^);/p' \
        -e '/^static D65_XY:/p' -e '/^static D65_LMS:/p' "$view"
    echo '#[derive(Default)]'
    sed -n '/^pub struct ColorGrading {/,/^}/p' "$view"
    sed -n '/^pub struct ColorGradingGlobal {/,/^}/p' "$view"
    echo '#[derive(Copy, Clone)]'
    sed -n '/^pub struct ColorGradingSection {/,/^}/p' "$view"
    echo '#[derive(ShaderType)]'
    sed -n '/^pub struct ColorGradingUniform {/,/^}/p' "$view"
    sed -n -e '/^impl Default for ColorGradingGlobal {/,/^}/p' -e '/^impl Default for ColorGradingSection {/,/^}/p' \
        -e '/^impl From<ColorGrading> for ColorGradingUniform {/,/^}/p' "$view"
    echo '#[derive(ShaderType)]'
    sed -n '/^pub struct ViewUniform {/,/^}/p' "$view"
    sed -n -e '/^pub struct TemporalJitter {/,/^}/p' -e '/^impl TemporalJitter {/,/^}/p' ../crates/bevy_render/src/camera.rs
} > .blood/reference/grading_types.rs

# Enable all PBR texture fields. The uniform only needs the texture format,
# so use real image assets to supply descriptors in this CPU-only fixture.
material=../crates/bevy_pbr/src/pbr_material.rs
{
    sed -n '/^pub const DEFAULT_PBR_DEFERRED_LIGHTING_PASS_ID:/p' ../crates/bevy_pbr/src/deferred/mod.rs
    echo '#[derive(Default)]'
    sed -n '/^pub enum ParallaxMappingMethod {/,/^}/p; /^impl ParallaxMappingMethod {/,/^}/p' ../crates/bevy_pbr/src/parallax.rs
    sed -n '/^pub struct StandardMaterial {/,/^}/p' "$material" | sed '/^    #/d'
    sed -n -e '/^impl StandardMaterial {/,/^}/p' -e '/^impl Default for StandardMaterial {/,/^}/p' \
        -e '/^impl From<Color> for StandardMaterial {/,/^}/p' -e '/^bitflags::bitflags! {/,/^}/p' \
        -e '/^impl StandardMaterialFlags {/,/^}/p' "$material"
    echo '#[derive(ShaderType)]'
    sed -n '/^pub struct StandardMaterialUniform {/,/^}/p' "$material"
    sed -n '/^impl AsBindGroupShaderType<StandardMaterialUniform> for StandardMaterial {/,/^}/p' "$material" |
        sed -e '1s/.*/impl StandardMaterial {/' -e 's/RenderAssets<GpuImage>/Assets<Image>/g'
    sed -n -e '/^bitflags! {/,/^}/p' -e '/^const STANDARD_MATERIAL_KEY_DEPTH_BIAS_SHIFT:/p' \
        -e '/^impl From<\&StandardMaterial> for StandardMaterialKey {/,/^}/p' "$material"
} | sed '/#\[cfg(feature = "pbr_/d' > .blood/reference/standard_types.rs

# Compile the frame limiter directly without a graphics device.
sed -n -e '/^pub struct RenderAssetBytesPerFrameLimiter {/,/^}/p' \
    -e '/^impl RenderAssetBytesPerFrameLimiter {/,/^}/p' \
    ../crates/bevy_render/src/render_asset.rs > .blood/reference/limiter.rs
rustc --edition=2024 verify/upload_budget.rs -o .blood/reference/upload_budget
.blood/reference/upload_budget > .blood/reference/upload_budget.bin

# Compile Bevy's private, device-independent uniform packing function as-is.
sed -n -e '/^const CLUSTER_.*: u32 =/p' -e '/^fn pack_offset_and_counts(/,/^}/p' \
    ../crates/bevy_pbr/src/cluster/mod.rs > .blood/reference/pack.rs
rustc --edition=2024 verify/cluster_headers.rs -o .blood/reference/cluster_headers
.blood/reference/cluster_headers > .blood/reference/cluster_headers.bin

# Compile the CPU parts of extract_lights and prepare_lights without a device.
light=../crates/bevy_pbr/src/render/light.rs
{
    sed -n -e '/^pub struct ExtractedPointLight {/,/^}/p' \
        -e '/^pub struct ExtractedRectLight {/,/^}/p' \
        -e '/^    struct PointLightFlags:/,/^}/p' "$light" |
        sed '/^    struct PointLightFlags:/i\
bitflags::bitflags! {
'
    echo '#[derive(Clone, Copy, bytemuck::Zeroable, bytemuck::Pod)]'
    sed -n '/^#\[repr(C)\]$/,/^}/p' ../crates/bevy_pbr/src/cluster/mod.rs | sed -n '1,/^}/p'
    echo 'fn extract_point(point_light: &PointLight, transform: &GlobalTransform, volumetric_light: Option<()>, point_light_shadow_map: PointLightShadowMap) -> ExtractedPointLight {'
    sed -n -e '/^    let point_light_texel_size =/p' -e '/^        let extracted_point_light =/,/^        };/p' "$light"
    echo 'extracted_point_light }'
    echo 'fn extract_spot(spot_light: &SpotLight, transform: &GlobalTransform, volumetric_light: Option<()>, directional_light_shadow_map: DirectionalLightShadowMap) -> ExtractedPointLight {'
    sed -n '/^        let (inner_angle, outer_angle) = {/,/^        let extracted_spot_light =/p' "$light" |
        sed '/let mut entity_commands/d'
    sed -n '/^        let extracted_spot_light =/,/^        };/p' "$light" | sed '1d'
    echo 'extracted_spot_light }'
    echo 'fn extract_rect(rect_light: &RectLight, transform: &GlobalTransform) -> ExtractedRectLight {'
    sed -n -e '/^        let affine = transform.affine();/,/^        let effective_height =/p' \
        -e '/^            ExtractedRectLight {/,/^            },/p' "$light" | sed 's/^            },$/            }/'
    echo '}'
} > .blood/reference/light_types.rs
{
    echo '{'
    sed -n -e '/^        let mut flags = PointLightFlags::NONE;/,/^        global_clusterable_object_meta$/p' "$light" | sed '$d'
    sed -n '/^            \.add(GpuClusteredLight {/,/^            });/p' "$light" |
        sed -e 's/\.add(GpuClusteredLight {/GpuClusteredLight {/' -e 's/^            });$/            }/'
    echo '}'
} > .blood/reference/light_record.rs
sed -n '/^                \.add(GpuClusteredLight {/,/^                });/p' "$light" |
    sed -e 's/\.add(GpuClusteredLight {/GpuClusteredLight {/' -e 's/^                });$/                }/' \
    > .blood/reference/rect_record.rs

# Use encase's ShaderType derive on Bevy's fixed-size shader records.
for record in GpuDirectionalCascade GpuRectLight; do
    echo '#[derive(ShaderType)]'
    sed -n "/^pub struct $record {/,/^}/p" "$light"
done > .blood/reference/shader_types.rs

# GpuLights changes array lengths between the native and WebGL paths.
for record in GpuDirectionalCascade GpuDirectionalLight GpuRectLight GpuLights; do
    echo '#[derive(Clone, Copy, Default, ShaderType)]'
    sed -n "/^pub struct $record {/,/^}/p" "$light"
done > .blood/reference/view_types.rs

# Keep Bevy's mip/layer traversal and offsets. Record each write before it
# reaches the device so compressed formats can be checked on every host.
{
    echo '{'
    sed -n '/^    let desc = &image.texture_descriptor;/,/^            let end_offset =/p' \
        ../crates/bevy_render/src/texture/gpu_image.rs
    echo 'for word in [layer, mip, physical_size.width, physical_size.height,
        physical_size.depth_or_array_layers, bytes_per_row, rows_per_image, offset as u32, data_size] {
        out.write_all(&word.to_le_bytes())?;
    }
    offset = end_offset;
    } } }'
} > .blood/reference/texture_writes.rs

# Read the real metadata layout and compression bounds from the mesh allocator.
{
    echo '#[derive(Default, ShaderType)]'
    sed -n '/^pub struct MeshMetadata {/,/^}/p' ../crates/bevy_render/src/mesh/mod.rs
    echo 'fn metadata(mesh: &Mesh) -> Option<MeshMetadata> {'
    sed -n '/^        const UV_RANGES_NONE:/,/^        };/p' ../crates/bevy_render/src/mesh/allocator.rs |
        sed 's/=> return,/=> return None,/'
    echo 'Some(metadata) }'
} > .blood/reference/mesh_metadata.rs

# Compile ColorMaterial's own flag calculation and encase record without
# instantiating a renderer. Remove only derive helper attributes.
color_source=../crates/bevy_sprite_render/src/mesh2d/color_material.rs
{
    echo '#[derive(Clone, Copy, Default)]'
    sed -n '/^pub enum AlphaMode2d {/,/^}/p' ../crates/bevy_sprite_render/src/mesh2d/material.rs
    sed -n '/^pub struct ColorMaterial {/,/^}/p' "$color_source" | sed '/^    #/d'
    sed -n '/^impl Default for ColorMaterial {/,/^}/p; /^impl From<Color> for ColorMaterial {/,/^}/p; /^bitflags::bitflags! {/,/^}/p; /^impl ColorMaterialFlags {/,/^}/p' "$color_source"
    echo '#[derive(ShaderType)]'
    sed -n '/^pub struct ColorMaterialUniform {/,/^}/p' "$color_source"
    echo 'impl ColorMaterial { fn uniform(&self) -> ColorMaterialUniform {'
    sed -n '/^        let mut flags = ColorMaterialFlags::NONE;/,/^    }$/p' "$color_source"
    echo '}'
} > .blood/reference/color_material_types.rs

# Bevy sprite sizing and UV transforms, with the resolved image extent as input.
sprite_source=../crates/bevy_sprite_render/src/sprite_mesh/sprite_mesh_material.rs
{
    echo '#[derive(Clone, Copy, Default)]'
    sed -n '/^pub enum AlphaMode2d {/,/^}/p' ../crates/bevy_sprite_render/src/mesh2d/material.rs
    sed -n '/^pub struct SpriteMeshMaterial {/,/^}/p' "$sprite_source" | sed '/^    #/d'
    sed -n '/^bitflags::bitflags! {/,/^}/p; /^impl SpriteMeshMaterialFlags {/,/^}/p' "$sprite_source"
    echo '#[derive(ShaderType, Default)]'
    sed -n '/^pub struct SpriteMeshMaterialUniform {/,/^}/p' "$sprite_source"
    echo 'impl SpriteMeshMaterial { fn uniform(&self, mut image_size: Vec2) -> SpriteMeshMaterialUniform {'
    sed -n '/^        let mut flags = SpriteMeshMaterialFlags::NONE;/,/^    }$/p' "$sprite_source" |
        sed '/let mut image_size = image.size_2d()/d'
    echo '}'
} > .blood/reference/sprite_material_types.rs

# Reuse the clear-color and MSAA decisions from the two render systems.
{
    echo '{'
    sed -n -e '/^        let clear_color = match camera.clear_color {/,/^        };/p' \
        -e '/^        let converted_clear_color: Option<WgpuColor> =/,/^            });/p' \
        ../crates/bevy_render/src/view/mod.rs
    sed -n '/^        let should_writeback = match camera.msaa_writeback {/,/^        } && matches!/p' \
        ../crates/bevy_post_process/src/msaa_writeback.rs
    echo '(converted_clear_color, samples > 1 && should_writeback) }'
} > .blood/reference/clear_decision.rs

# Use Bevy's negotiation and fallback rules on real wgpu capability records.
surface_source=../crates/bevy_render/src/view/window/mod.rs
{
    sed -n '/^struct NegotiatedSurface {/,/^}/p; /^impl NegotiatedSurface {/,/^}/p; /^const HDR_PREFERENCE:/,/^];/p; /^fn hdr_color_space(/,/^}/p; /^fn first_format_in(/,/^}/p; /^fn negotiate_color_space(/,/^}/p; /^fn supported_color_spaces(/,/^}/p; /^fn resolve_color_space(/,/^}/p; /^fn negotiate_surface_format(/,/^}/p; /^fn present_mode(/,/^}/p' "$surface_source"
} > .blood/reference/surface_types.rs

# Exercise the original font metrics without linking Parley's shaping engine.
text_source=../crates/bevy_text/src/text.rs
{
    echo '#[derive(Copy, Clone)]'
    sed -n '/^pub struct FontSizeCtx {/,/^}/p; /^impl FontSizeCtx {/,/^}/p; /^pub struct FontSizeCalc(/p; /^pub enum FontSize {/,/^}/p; /^impl FontSize {/,/^}/p; /^impl core::ops::Mul<f32> for FontSize {/,/^}/p; /^impl Default for FontSize {/,/^}/p' "$text_source"
    sed -n '/^pub const DEFAULT_REM_SIZE_PX:/p; /^pub struct RemSize(/p; /^impl Default for RemSize {/,/^}/p; /^pub struct EmSize(/p; /^impl EmSize {/,/^}/p; /^pub struct FontWeight(/p; /^impl FontWeight {/,/^}/p; /^pub enum LetterSpacing {/,/^}/p; /^impl LetterSpacing {/,/^}/p' "$text_source"
    echo '#[derive(Copy, Clone, Eq, PartialEq, Default)]'
    sed -n '/^pub enum FontSmoothing {/,/^}/p' "$text_source"
    echo '#[derive(Copy, Clone)]'
    sed -n '/^pub struct GlyphCacheKey {/,/^}/p; /^impl GlyphCacheKey {/,/^}/p' ../crates/bevy_text/src/font_atlas.rs
    sed -n '/^const SUBPIXEL_BINS:/p' ../crates/bevy_text/src/font_atlas.rs
} > .blood/reference/text_types.rs

# Keep the scroll and reveal algorithms intact. Only the Parley line adapter
# is replaced by constructing the same visual line bounds in the fixture.
{
    echo '#[derive(Copy, Clone, Eq, PartialEq, Default)]'
    sed -n '/^pub enum LineBreak {/,/^}/p' "$text_source"
    sed -n '/^pub struct TextViewport {/,/^}/p; /^impl TextViewport {/,/^}/p' ../crates/bevy_text/src/scroll.rs
    echo '#[derive(Copy, Clone)]'
    sed -n '/^pub struct TextLineYBounds {/,/^}/p; /^pub fn scrollable_text_layout_width(/,/^}/p; /^fn scroll_to_axis(/,/^}/p; /^fn min_scroll_axis(/,/^}/p' ../crates/bevy_text/src/scroll.rs
} > .blood/reference/text_scroll_types.rs

slider=../crates/bevy_feathers/src/controls/color_slider.rs
{
    printf '%s\n' '#[derive(Copy,Clone,Default)]'
    sed -n '/^pub enum ColorChannel {/,/^}/p; /^impl ColorChannel {/,/^}/p' "$slider"
    printf '%s\n' 'fn interpolation(channel: ColorChannel, base_color: Color) -> InterpolationColorSpace {'
    sed -n '/^            let color_space = match slider.channel {/,/^            };/p' "$slider" |
        sed 's/let color_space = match slider.channel/match channel/; /warn_once!/d; s/^            };/            }/'
    printf '%s\n' '}'
} > .blood/reference/channel_types.rs

input=../crates/bevy_feathers/src/controls/color_input.rs
{
    printf '%s\n' '#[derive(Copy,Clone,Default)] #[allow(dead_code)]'
    sed -n '/^pub enum ColorChannel {/,/^}/p' "$slider"
    printf '%s\n' '#[derive(Copy,Clone,Default,PartialEq)]'
    sed -n '/^enum SourceColorSpace {/,/^}/p; /^struct ColorInputState {/,/^}/p; /^impl ColorInputState {/,/^}/p; /^fn display_scale(/,/^}/p' "$input"
    printf '%s\n' 'fn display(channel: ColorChannel, native: f32) -> f32 {'
    sed -n '/^    fn scaled_number_input_value(/,/^    }$/p' "$input" | sed '1d; $d; s/NumericValue::F32(\(.*\))/\1/'
    printf '%s\n' '}'
} > .blood/reference/picker_types.rs

run_reference_batch() {
    [ "$#" -gt 0 ] || return 0
    cargo build --quiet --jobs "${CARGO_BUILD_JOBS:-2}" --manifest-path verify/ecs/Cargo.toml \
        --target-dir verify/ecs/target "$@"
    while [ "$#" -gt 0 ]; do
        "verify/ecs/target/debug/$2" > ".blood/reference/$2.bin"
        shift 2
    done
    if [ "$batch_size" -gt 0 ]; then
        cargo clean --quiet --manifest-path verify/ecs/Cargo.toml --target-dir verify/ecs/target \
            --package bevy-blood-reference
    fi
}

# The image decoder trace is larger than all other traces combined. In
# clean mode release the previous generated output and regenerate it last.
if [ "$clean_target" = 1 ]; then
    : > .blood/reference/image_loader.bin
fi

set --
for suite in \
    world app messages input geometry transform hierarchy state dependent color spaces models channels picker \
    curves easing splines nurbs storage queries schedule access commands executor ticks \
    running sub_apps registry runner paths assets loaders dependencies readers memory metadata \
    meta_loads meta_write labels path_policy reload folders folder_waits pending settings \
    watch watch_folders watch_labels inputs guards type_paths untyped reflection type_info \
    reflect_paths path_access convert compare reconstruct apply collections typed \
    reflect_components patch_components typed_resources reflect_bundles reflect_executor \
    reflect_app mapping mapped_components world_filter dynamic_world world_builder world_ron \
    world_reader world_loader world_asset instances spawner world_plugin observers lifecycle \
    observer_conditions mapped_lifecycle world_roots spatial propagation frustum culling \
    projection viewport window window_app pointer keyboard calibration gamepad conditions images targets atlas dynamic_atlas image_convert static_atlas sprite picking devices pointer_events mesh_indices mesh_vertices mesh_geometry mesh_transform mesh_merge mesh_bounds skinning skinned_bounds mesh_compression mesh_ray mesh_cast primitives radial polygon solids capsule icosphere extrusion morph tangents mesh_edits mesh_serial animation animation_events blend_graph keyframes animation_weights animation_cache animation_plugin graph_serial animation_ids animation_properties animation_poses gltf_labels gltf_fox gltf_morph gltf_texture gltf_instances gltf_scene shadows casters clusters assignment probes atmosphere light_records shader_layouts view_lights clear_color texture_upload mesh_metadata color_material sprite_material readback standard exposure grading view_uniforms surface text_metrics text_scroll clipboard focus tabs stack image_loader; do
    set -- "$@" --bin "$suite"
    if [ "$batch_size" -gt 0 ] && [ "$(($# / 2))" -ge "$batch_size" ]; then
        run_reference_batch "$@"
        set --
    fi
done
run_reference_batch "$@"
# Only the captured bytes are needed by the Blood compiler and comparator.
if [ "$clean_target" = 1 ]; then
    cargo clean --manifest-path verify/ecs/Cargo.toml --target-dir verify/ecs/target
    blood run parity_core.main
    blood run parity_graphics.main
    blood run parity_interface_checks.main
else
    blood run parity.main
fi
