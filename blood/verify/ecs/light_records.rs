//! Device-independent excerpts of Bevy's extraction and preparation systems.
//! parity.sh retains the original expressions, flags and repr(C) field order.
#![allow(unexpected_cfgs)]
use bevy_color::{Color, ColorToComponents, LinearRgba};
use bevy_light::{
    DirectionalLightShadowMap, PointLight, PointLightShadowMap, RectLight, SpotLight,
};
use bevy_math::{ops, proj, Quat, Vec3, Vec3Swizzles, Vec4, Vec4Swizzles};
use bevy_transform::components::{GlobalTransform, Transform};
use std::io::{self, Write};

macro_rules! warn_once {
    ($($t:tt)*) => {};
}
include!("../../.blood/reference/light_types.rs");

struct Decals(std::collections::HashMap<usize, usize>);
impl Decals {
    fn get(&self, entity: usize) -> Option<usize> {
        self.0.get(&entity).copied()
    }
}

fn record(light: &ExtractedPointLight, i: u32) -> GpuClusteredLight {
    let index = 0usize;
    let entity = &0usize;
    let point_light_count = 0;
    let point_light_shadow_maps_count = usize::from(i & 8 == 0);
    let spot_light_shadow_maps_count = point_light_shadow_maps_count;
    let point_light_volumetric_enabled_count = usize::from(i & 16 == 0);
    let spot_light_volumetric_enabled_count = point_light_volumetric_enabled_count;
    let decals =
        (i % 3 == 1).then(|| Decals(std::collections::HashMap::from([(0usize, i as usize)])));
    include!("../../.blood/reference/light_record.rs")
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..512u32 {
        let x = i as f32;
        let transform = GlobalTransform::from(Transform {
            translation: Vec3::new(x * 0.125, 5.0, -2.0),
            rotation: Quat::from_rotation_x((x - 256.0) / 128.0),
            scale: Vec3::new(1.0 + x / 64.0, 2.0, 3.0),
        });
        for f in transform.to_matrix().to_cols_array() {
            out.write_all(&f.to_le_bytes())?;
        }
        let volume = (i & 2 != 0).then_some(());
        let color = Color::linear_rgba(1.0, x / 512.0, 0.25, 0.5);
        let point = PointLight {
            color,
            intensity: x * 32.0,
            radius: x / 256.0,
            range: x + 1.0,
            shadow_maps_enabled: i & 1 != 0,
            contact_shadows_enabled: i & 4 != 0,
            affects_lightmapped_mesh_diffuse: i & 32 == 0,
            ..Default::default()
        };
        let spot = SpotLight {
            color,
            intensity: point.intensity,
            radius: point.radius,
            range: point.range,
            shadow_maps_enabled: point.shadow_maps_enabled,
            contact_shadows_enabled: point.contact_shadows_enabled,
            affects_lightmapped_mesh_diffuse: point.affects_lightmapped_mesh_diffuse,
            inner_angle: (i % 81) as f32 / 128.0,
            outer_angle: x / 256.0,
            ..Default::default()
        };
        let rect = RectLight {
            color,
            width: 2.0,
            height: 3.0,
            intensity: point.intensity,
            ..Default::default()
        };
        let p = extract_point(&point, &transform, volume, PointLightShadowMap::default());
        let s = extract_spot(
            &spot,
            &transform,
            volume,
            DirectionalLightShadowMap::default(),
        );
        let light = &extract_rect(&rect, &transform);
        let r = include!("../../.blood/reference/rect_record.rs");
        for item in [record(&p, i), record(&s, i), r] {
            out.write_all(bytemuck::bytes_of(&item))?;
        }
    }
    out.flush()
}
