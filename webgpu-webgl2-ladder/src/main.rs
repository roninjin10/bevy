//! Synthetic Bevy scene used to compare the WebGL 2 and WebGPU renderers.
//! The two builds differ only in the `webgl2` / `webgpu` cargo feature.

mod layout;

use bevy::{
    core_pipeline::tonemapping::Tonemapping,
    light::cluster::GlobalClusterSettings,
    prelude::*,
    render::{
        RenderPlugin,
        settings::{RenderCreation, WgpuFeatures, WgpuSettings},
    },
    window::{PresentMode, WindowResolution},
    winit::WinitSettings,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// Numeric URL parameter supplied by the host page.
    #[wasm_bindgen(js_name = __ladderParam)]
    fn param(name: &str, default: f64) -> f64;
    /// Tells the host page that a frame has started.
    #[wasm_bindgen(js_name = __ladderFrame)]
    fn frame_started(frame: u32);
}

const MATERIALS: usize = 8;

#[derive(Resource)]
struct Load {
    cubes: u32,
    lights: u32,
    /// Negative: animate. Otherwise hold this frame's pose, for parity captures.
    freeze: f64,
    frame: u32,
}

impl Load {
    fn pose(&self) -> u32 {
        if self.freeze < 0.0 {
            self.frame
        } else {
            self.freeze as u32
        }
    }
}

#[derive(Component)]
struct Cube(u32);

#[derive(Component)]
struct Lamp(u32);

fn main() {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    canvas: Some("#ladder".into()),
                    fit_canvas_to_parent: false,
                    resolution: WindowResolution::new(
                        param("width", 640.0) as u32,
                        param("height", 360.0) as u32,
                    )
                    .with_scale_factor_override(1.0),
                    present_mode: PresentMode::AutoNoVsync,
                    ..default()
                }),
                ..default()
            })
            .set(RenderPlugin {
                render_creation: RenderCreation::Automatic(Box::new(WgpuSettings {
                    // Bevy's default forces TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES, which
                    // wgpu refuses on browser WebGPU, so the default settings panic at startup
                    // there. Everything the adapter does offer is still enabled, on both.
                    features: WgpuFeatures::empty(),
                    ..default()
                })),
                ..default()
            }),
    )
    .insert_resource(WinitSettings::continuous())
    .insert_resource(ClearColor(Color::BLACK))
    .insert_resource(Load {
        cubes: param("cubes", 400.0) as u32,
        lights: param("lights", 0.0) as u32,
        freeze: param("freeze", -1.0),
        frame: 0,
    })
    .add_systems(Startup, setup)
    .add_systems(Update, (tick, (spin_cubes, move_lamps)).chain());
    // WebGL 2 always clusters on the CPU, so this only changes the WebGPU build.
    if param("cpuclusters", 0.0) != 0.0 {
        app.add_plugins(CpuClustering);
    }
    app.run();
}

/// Turns GPU light clustering off, for the `cpuclusters` variant. Runs in `finish`, because that is
/// where `PbrPlugin` decides whether the device supports it.
struct CpuClustering;

impl Plugin for CpuClustering {
    fn build(&self, _: &mut App) {}

    fn finish(&self, app: &mut App) {
        app.world_mut()
            .resource_mut::<GlobalClusterSettings>()
            .gpu_clustering = None;
    }
}

fn setup(
    mut commands: Commands,
    load: Res<Load>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let shapes = [
        Vec3::new(0.60, 0.60, 0.60),
        Vec3::new(0.75, 0.45, 0.50),
        Vec3::new(0.45, 0.75, 0.50),
        Vec3::new(0.70, 0.60, 0.35),
    ]
    .map(|size| meshes.add(Cuboid::from_size(size)));
    let paints: Vec<_> = (0..MATERIALS)
        .map(|i| {
            materials.add(StandardMaterial {
                base_color: Color::hsl(i as f32 * 360.0 / MATERIALS as f32, 0.6, 0.6),
                perceptual_roughness: 0.7,
                ..default()
            })
        })
        .collect();

    for i in 0..load.cubes {
        let ([x, y], size) = layout::cube_cell(i, load.cubes);
        commands.spawn((
            Mesh3d(shapes[i as usize % shapes.len()].clone()),
            MeshMaterial3d(paints[(i as usize / shapes.len()) % paints.len()].clone()),
            Transform::from_xyz(x, y, 0.0).with_scale(Vec3::splat(size)),
            Cube(i),
        ));
    }

    // Backdrop, so that every pixel is lit on the light axis.
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(80.0, 50.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.5, 0.5, 0.5),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, -1.0),
    ));

    for i in 0..load.lights {
        commands.spawn((
            PointLight {
                color: Color::hsl(layout::light_hue(i), 1.0, 0.5),
                intensity: 100_000.0,
                range: 2.5,
                ..default()
            },
            Transform::default(),
            Lamp(i),
        ));
    }
    commands.spawn((
        DirectionalLight {
            illuminance: 1_500.0,
            ..default()
        },
        Transform::from_xyz(4.0, 6.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Distance at which the default 45 degree vertical field of view spans HALF_H.
    let distance = layout::HALF_H / (std::f32::consts::FRAC_PI_8).tan();
    commands.spawn((
        Camera3d::default(),
        // Same settings on both: no MSAA and a tonemapper that needs no lookup texture.
        Msaa::Off,
        Tonemapping::AcesFitted,
        Transform::from_xyz(0.0, 0.0, distance).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn tick(mut load: ResMut<Load>) {
    load.frame += 1;
    frame_started(load.frame);
}

fn spin_cubes(load: Res<Load>, mut cubes: Query<(&Cube, &mut Transform)>) {
    let pose = load.pose();
    for (cube, mut transform) in &mut cubes {
        let [x, y] = layout::cube_angles(cube.0, pose);
        transform.rotation = Quat::from_euler(EulerRot::XYZ, x, y, 0.0);
    }
}

fn move_lamps(load: Res<Load>, mut lamps: Query<(&Lamp, &mut Transform)>) {
    let pose = load.pose();
    for (lamp, mut transform) in &mut lamps {
        let [x, y] = layout::light_xy(lamp.0, pose);
        transform.translation = Vec3::new(x, y, 0.9);
    }
}
