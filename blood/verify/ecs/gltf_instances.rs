extern crate alloc;

#[allow(dead_code)]
mod loader {
    pub const EXT_MESH_GPU_INSTANCING: &str = "EXT_mesh_gpu_instancing";
    #[derive(Debug)]
    pub enum GltfError {
        InvalidMeshGpuInstancing { node: usize, message: String },
    }
}

#[path = "../../../crates/bevy_gltf/src/loader/extensions/ext_mesh_gpu_instancing.rs"]
mod instancing;
use serde_json::json;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    const COUNT: usize = 1024;
    for kind in [5126, 5120, 5122] {
        let doc = json!({
            "asset": {"version": "2.0"},
            "meshes": [{"primitives": []}],
            "nodes": [{"mesh":0, "extensions":{"EXT_mesh_gpu_instancing":{
                "attributes":{"TRANSLATION":0,"ROTATION":1,"SCALE":2}}}}],
            "buffers":[{"byteLength":40*COUNT}],
            "bufferViews":[{"buffer":0,"byteLength":40*COUNT,"byteStride":40}],
            "accessors":[
                {"bufferView":0,"type":"VEC3","componentType":5126,"count":COUNT},
                {"bufferView":0,"byteOffset":12,"type":"VEC4","componentType":kind,"normalized":kind!=5126,"count":COUNT},
                {"bufferView":0,"byteOffset":28,"type":"VEC3","componentType":5126,"count":COUNT}
            ]
        }).to_string();
        let file = gltf::Gltf::from_slice_without_validation(doc.as_bytes()).unwrap();
        let mut data = vec![0; 40 * COUNT];
        let mut seed = 11u32;
        for (i, row) in data.chunks_exact_mut(40).enumerate() {
            for word in row.chunks_exact_mut(4) {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                word.copy_from_slice(&((seed as i32) as f32 / 1073741824.0).to_le_bytes());
            }
            if kind != 5126 {
                for byte in &mut row[12..28] {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    *byte = (seed >> 24) as u8;
                }
            }
            if i == 0 {
                row[12..28].fill(0);
            }
        }
        out.write_all(&(doc.len() as u16).to_le_bytes())?;
        out.write_all(doc.as_bytes())?;
        out.write_all(&data)?;
        let transforms =
            instancing::instance_transforms(&file, &file.nodes().next().unwrap(), &[data]).unwrap();
        assert_eq!(transforms.len(), COUNT);
        for t in transforms {
            for v in t
                .translation
                .to_array()
                .into_iter()
                .chain(t.rotation.to_array())
                .chain(t.scale.to_array())
            {
                out.write_all(&v.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
