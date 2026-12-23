//! Compare the actual WorldAsset produced by the pinned glTF plugin.
use base64::Engine;
use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{
    io::{
        memory::{Dir, MemoryAssetReader},
        AssetSourceBuilder, AssetSourceId,
    },
    AssetApp, AssetPlugin, AssetServer, Assets, LoadState,
};
use bevy_camera::{Camera, Projection, ScalingMode};
use bevy_ecs::prelude::*;
use bevy_gltf::{
    Gltf, GltfExtras, GltfMaterialExtras, GltfMeshExtras, GltfPlugin, GltfSceneExtras,
};
use bevy_light::{DirectionalLight, PointLight, SpotLight};
use bevy_mesh::{Mesh3d, MeshPlugin};
use bevy_transform::components::Transform;
use bevy_world_serialization::{WorldAsset, WorldSerializationPlugin};
use serde_json::json;
use std::{
    io::{self, Write},
    path::Path,
};

fn input() -> String {
    let mut lights = Vec::new();
    let mut nodes = Vec::new();
    let mut cameras = Vec::new();
    for i in 0..48 {
        let mut light = json!({
            "type":(["directional","point","spot"][i%3]),
            "color":[0.125,0.875,i as f32/64.0],
            "intensity": i as f32*6.3125,
            "extras":{"index":i}
        });
        if i % 2 == 1 {
            light["name"] = json!(format!("Light{i}"));
        }
        if i % 3 == 2 {
            light["spot"] = if i % 2 == 0 {
                json!({})
            } else {
                json!({"innerConeAngle":0.125,"outerConeAngle":0.6875})
            };
        }
        if i % 3 != 0 && i % 2 == 1 {
            light["range"] = json!(i as f32 * 3.25);
        }
        lights.push(light);
        cameras.push(match i%3 {
            0 => json!({"type":"orthographic","orthographic":{"xmag":i+1,"ymag":i+5,"znear":0.25,"zfar":i+30}}),
            1 => json!({"type":"perspective","perspective":{"yfov":0.75,"znear":0.125}}),
            _ => json!({"type":"perspective","perspective":{"yfov":1.1875,"znear":0.375,"zfar":i+13,"aspectRatio":1.25}})
        });
        let mut node = json!({"camera":i, "translation":[i,1,0], "extras":[i,2], "extensions":{"KHR_lights_punctual":{"light":i}}});
        if i % 4 == 0 {
            node["children"] = json!([i + 1, i + 2, i + 3]);
            node["mesh"] = json!(0);
            node["name"] = json!(format!("Branch{i}"));
            node["extensions"]["EXT_mesh_gpu_instancing"] = json!({"attributes":{"TRANSLATION":0}});
        }
        nodes.push(node);
    }
    let bytes: Vec<_> = [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect();
    let uri = format!(
        "data:application/octet-stream;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    );
    json!({
        "asset":{"version":"2.0"},
        "extensionsUsed":["KHR_lights_punctual","EXT_mesh_gpu_instancing"],
        "extensions":{"KHR_lights_punctual":{"lights":lights}},
        "buffers":[{"byteLength":36,"uri":uri}],
        "bufferViews":[{"buffer":0,"byteLength":36}],
        "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}],
        "meshes":[{"name":"Panel","extras":true,"primitives":[{"attributes":{"POSITION":0},"material":0,"extras":42}]}],
        "materials":[{"name":"Paint","extras":{"layer":3}}],
        "scene":0, "scenes":[{"name":"Gallery","extras":{"gallery":1},"nodes":(0..48).step_by(4).collect::<Vec<_>>()}],
        "cameras":cameras,"nodes":nodes
    }).to_string()
}

fn load(input: &str) -> World {
    let mut app = App::new();
    let dir = Dir::default();
    dir.insert_asset(Path::new("gallery.gltf"), input.as_bytes().to_vec());
    let reader = MemoryAssetReader { root: dir };
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(move || Box::new(reader.clone())),
    )
    .add_plugins((
        TaskPoolPlugin::default(),
        AssetPlugin::default(),
        WorldSerializationPlugin,
        MeshPlugin,
        GltfPlugin::default(),
    ));
    app.finish();
    app.cleanup();
    app.update();
    let server = app.world().resource::<AssetServer>().clone();
    let handle = server.load::<Gltf>("gallery.gltf");
    for _ in 0..10000 {
        app.update();
        match server.load_state(handle.id()) {
            LoadState::Loaded => {
                let scene = app
                    .world()
                    .resource::<Assets<Gltf>>()
                    .get(&handle)
                    .unwrap()
                    .scenes[0]
                    .clone();
                return std::mem::take(
                    &mut app
                        .world_mut()
                        .resource_mut::<Assets<WorldAsset>>()
                        .get_mut(&scene)
                        .unwrap()
                        .world,
                );
            }
            LoadState::Failed(e) => panic!("gallery.gltf: {e}"),
            _ => std::thread::yield_now(),
        }
    }
    panic!("gallery.gltf did not finish loading")
}

fn main() -> io::Result<()> {
    let input = input();
    let mut world = load(&input);
    let root = world
        .query_filtered::<Entity, (With<Transform>, Without<ChildOf>)>()
        .single(&world)
        .unwrap();
    let mut out = io::BufWriter::new(io::stdout().lock());
    out.write_all(&(input.len() as u32).to_le_bytes())?;
    out.write_all(input.as_bytes())?;
    let mut stack = vec![root];
    let mut count = 0;
    while let Some(id) = stack.pop() {
        count += 1;
        let e = world.entity(id);
        let children = e.get::<Children>().map_or(&[][..], |c| &c[..]);
        stack.extend(children.iter().rev().copied());
        out.write_all(&[children.len() as u8, e.contains::<Mesh3d>() as u8])?;
        for name in [
            e.get::<Name>().map(Name::as_str),
            e.get::<GltfExtras>().map(|v| v.value.as_str()),
            e.get::<GltfSceneExtras>().map(|v| v.value.as_str()),
            e.get::<GltfMeshExtras>().map(|v| v.value.as_str()),
            e.get::<GltfMaterialExtras>().map(|v| v.value.as_str()),
        ] {
            let bytes = name.unwrap_or("").as_bytes();
            out.write_all(&[bytes.len() as u8])?;
            out.write_all(bytes)?;
        }
        let t = e.get::<Transform>().unwrap();
        let mut values = t.translation.to_array().to_vec();
        if let Some(c) = e.get::<Camera>() {
            values.push(c.is_active as u8 as f32);
            match e.get::<Projection>().unwrap() {
                Projection::Perspective(p) => {
                    values.extend([1.0, p.near, p.far, p.fov, p.aspect_ratio])
                }
                Projection::Orthographic(p) => {
                    let ScalingMode::FixedHorizontal { viewport_width } = p.scaling_mode else {
                        panic!()
                    };
                    values.extend([2.0, p.near, p.far, viewport_width]);
                }
                _ => panic!(),
            }
        }
        let color = if let Some(l) = e.get::<DirectionalLight>() {
            values.extend([3.0, l.illuminance]);
            Some(l.color)
        } else if let Some(l) = e.get::<PointLight>() {
            values.extend([4.0, l.intensity, l.range, l.radius]);
            Some(l.color)
        } else if let Some(l) = e.get::<SpotLight>() {
            values.extend([
                5.0,
                l.intensity,
                l.range,
                l.radius,
                l.inner_angle,
                l.outer_angle,
            ]);
            Some(l.color)
        } else {
            None
        };
        if let Some(c) = color {
            let rgb = c.to_srgba();
            values.extend([rgb.red, rgb.green, rgb.blue]);
        }
        out.write_all(&[values.len() as u8])?;
        for x in values {
            out.write_all(&x.to_le_bytes())?;
        }
    }
    assert_eq!(count, 169);
    out.flush()
}
