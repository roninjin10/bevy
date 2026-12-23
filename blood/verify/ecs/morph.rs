use bevy_asset::{Handle, RenderAssetUsages};
use bevy_math::Vec3;
use bevy_mesh::{
    morph::{MorphAttributes, MorphBuildError, MorphWeights, MAX_MORPH_WEIGHTS, MAX_TEXTURE_WIDTH},
    Mesh, MeshAccessError, PrimitiveTopology,
};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    out.write_all(&MAX_TEXTURE_WIDTH.to_le_bytes())?;
    out.write_all(&(MAX_MORPH_WEIGHTS as u32).to_le_bytes())?;
    out.write_all(&(MorphAttributes::COMPONENT_COUNT as u32).to_le_bytes())?;
    for i in 0..1024usize {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        if i % 3 != 0 {
            let mut targets = Vec::new();
            for j in 0..(i % 13) {
                let mut a = MorphAttributes::new(
                    Vec3::new(i as f32, j as f32, -0.),
                    Vec3::NEG_Y,
                    Vec3::new(-2., (i * j) as f32 / 16., 0.25),
                );
                if j % 3 == 2 {
                    a.pad_b = -3.5;
                }
                targets.push(a);
            }
            mesh.set_morph_targets(targets);
        }
        if i % 4 != 0 {
            mesh.set_morph_target_names(
                ["raise", "", "目", "raise"][..i % 5]
                    .iter()
                    .map(|s| s.to_string())
                    .collect(),
            );
        }
        let gpu = mesh.take_gpu_data().unwrap();
        assert!(matches!(
            mesh.try_set_morph_targets(vec![]),
            Err(MeshAccessError::ExtractedToRenderWorld)
        ));
        assert!(matches!(
            mesh.try_morph_target_names(),
            Err(MeshAccessError::ExtractedToRenderWorld)
        ));
        out.write_all(&[gpu.has_morph_targets() as u8])?;
        if let Some(targets) = gpu.get_morph_targets() {
            out.write_all(&[targets.len() as u8])?;
            out.write_all(bytemuck::cast_slice(targets))?;
        }
        if let Some(names) = gpu.morph_target_names() {
            out.write_all(&[names.len() as u8])?;
            for name in names {
                out.write_all(&[name.len() as u8])?;
                out.write_all(name.as_bytes())?;
            }
        } else {
            out.write_all(&[255])?;
        }
        let w = (0..(i % 270)).map(|j| j as f32 / 32. - 2.).collect();
        match MorphWeights::new(w, (i % 2 == 0).then(Handle::default)) {
            Ok(mut weights) => {
                out.write_all(&[weights.first_mesh().is_some() as u8])?;
                if let Some(last) = weights.weights_mut().last_mut() {
                    *last = -0.;
                }
                out.write_all(bytemuck::cast_slice(weights.weights()))?;
            }
            Err(MorphBuildError::TooManyTargets { target_count }) => {
                out.write_all(&[2])?;
                out.write_all(&(target_count as u32).to_le_bytes())?;
            }
            Err(e) => panic!("{e}"),
        }
    }
    mesh_weights(&mut out)?;
    out.flush()
}

fn mesh_weights(out: &mut impl Write) -> io::Result<()> {
    use bevy_camera::visibility::ViewVisibility;
    use bevy_ecs::{entity_disabling::Disabled, prelude::*};
    use bevy_mesh::morph::MeshMorphWeights;
    let mut world = World::new();
    let actor = world.spawn_empty().id();
    let primitive = world.spawn_empty().id();
    let mut sources = world.query::<&MorphWeights>();
    let mut meshes = world.query::<(&ViewVisibility, &MeshMorphWeights)>();
    for i in 0..512usize {
        let mut source = world.entity_mut(actor);
        if i & 1 == 0 {
            source.insert(MorphWeights::new(vec![i as f32, -1.], None).unwrap());
        } else {
            source.remove::<MorphWeights>();
        }
        if i & 2 == 0 {
            source.insert(Disabled);
        } else {
            source.remove::<Disabled>();
        }
        let mut mesh = world.entity_mut(primitive);
        if i & 4 == 0 {
            mesh.insert(Disabled);
        } else {
            mesh.remove::<Disabled>();
        }
        mesh.insert(if i & 8 == 0 {
            ViewVisibility::HIDDEN
        } else {
            ViewVisibility::VISIBLE
        });
        if i & 16 == 0 {
            mesh.insert(MeshMorphWeights::Reference(actor));
        } else {
            mesh.insert(MeshMorphWeights::Value {
                weights: vec![0.25; i % 301],
            });
        }
        let found = meshes
            .get(&world, primitive)
            .ok()
            .filter(|(v, _)| v.get())
            .and_then(|(_, w)| match w {
                MeshMorphWeights::Value { weights } => Some(weights.as_slice()),
                MeshMorphWeights::Reference(e) => {
                    sources.get(&world, *e).ok().map(MorphWeights::weights)
                }
            });
        if let Some(values) = found {
            out.write_all(&(values.len() as u32).to_le_bytes())?;
            out.write_all(bytemuck::cast_slice(values))?;
        } else {
            out.write_all(&u32::MAX.to_le_bytes())?;
        }
    }
    Ok(())
}
