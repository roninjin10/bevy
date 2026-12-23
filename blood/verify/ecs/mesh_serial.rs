use bevy_asset::RenderAssetUsages;
use bevy_mesh::{
    Indices, Mesh, MeshDeserializer, MeshVertexAttribute, PrimitiveTopology, SerializedMesh,
    VertexFormat,
};
use std::io::{self, Write};

mod mesh_column;

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let topologies = [
        PrimitiveTopology::PointList,
        PrimitiveTopology::LineList,
        PrimitiveTopology::LineStrip,
        PrimitiveTopology::TriangleList,
        PrimitiveTopology::TriangleStrip,
    ];
    for i in 0..460usize {
        let mut mesh = Mesh::new(topologies[i % 5], RenderAssetUsages::RENDER_WORLD);
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_POSITION,
            vec![[i as f32, -0.0, 0.75], [-2.0, 1., 4.]],
        );
        let values = mesh_column::column(i, i / 46 % 4);
        let format = VertexFormat::from(&values);
        let attr = MeshVertexAttribute::new("Wind", 91, format);
        mesh.insert_attribute(attr, values);
        match i % 4 {
            0 => {}
            1 => mesh.insert_indices(Indices::U16(vec![])),
            2 => mesh.insert_indices(Indices::U16(vec![1, 0, u16::MAX])),
            _ => mesh.insert_indices(Indices::U32(vec![u32::MAX, 65536, 0])),
        }
        mesh.set_morph_target_names(vec!["smile".into()]);
        let encoded = SerializedMesh::from_mesh(mesh);
        let text = ron::ser::to_string_pretty(&encoded, ron::ser::PrettyConfig::default()).unwrap();
        out.write_all(&(text.len() as u32).to_le_bytes())?;
        out.write_all(text.as_bytes())?;
        let decoded: SerializedMesh = ron::from_str(&text).unwrap();
        let mut reader = MeshDeserializer::new();
        match i / 46 % 5 {
            1 => {
                reader.add_custom_vertex_attribute("Wind", attr);
            }
            2 => {
                reader.add_custom_vertex_attribute(
                    "Wind",
                    MeshVertexAttribute::new("Wind", 92, format),
                );
            }
            3 => {
                reader.add_custom_vertex_attribute("Gust", attr);
            }
            4 => {
                reader.add_custom_vertex_attribute(
                    "Wind",
                    MeshVertexAttribute::new("Gust", 91, format),
                );
            }
            _ => {}
        }
        let restored = reader.deserialize(decoded);
        assert!(restored.morph_target_names().is_none());
        assert_eq!(restored.asset_usage, RenderAssetUsages::default());
        let packed = restored.create_packed_vertex_buffer_data();
        out.write_all(&(packed.len() as u32).to_le_bytes())?;
        out.write_all(&packed)?;
        let indices = restored.get_index_buffer_bytes();
        if let Some(b) = indices {
            out.write_all(&[b.len() as u8])?;
            out.write_all(b)?;
        } else {
            out.write_all(&[255])?;
        }
        out.write_all(&[u8::from(
            restored.attributes().last().unwrap().0.name == "Gust",
        )])?;
    }
    out.flush()
}
