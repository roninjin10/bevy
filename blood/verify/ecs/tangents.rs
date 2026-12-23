use bevy_asset::RenderAssetUsages;
use bevy_mesh::{Indices, Mesh, PrimitiveTopology};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..1536u32 {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        let w = i % 5 + 1;
        let h = (i / 5) % 4 + 1;
        let mut p = Vec::<[f32; 3]>::new();
        let mut n = Vec::<[f32; 3]>::new();
        let mut uv = Vec::<[f32; 2]>::new();
        let mut indices = Vec::<u32>::new();
        for y in 0..=h {
            for x in 0..=w {
                let k = x + (w + 1) * y;
                let mut point = [x as f32, y as f32, (i * k % 7) as f32 * 0.125];
                if i % 11 == 0 && k > 0 && k % 3 == 0 {
                    point = p[(k - 1) as usize];
                }
                p.push(point);
                n.push(match i % 4 {
                    0 => [0., 0.6, 0.8],
                    1 => [0.8, 0., 0.6],
                    _ => [0., 0., 1.],
                });
                let a = x as f32;
                let b = y as f32;
                uv.push(match i % 9 {
                    0 => [0., 0.],
                    1 => [-a, b],
                    2 => [(x % 2) as f32, b],
                    3 => [a, (y % 2) as f32],
                    4 => [a + (i * k % 5) as f32 * 0.5, b - (i * k % 3) as f32 * 0.25],
                    5 if k % 3 == 0 => [0., 0.],
                    6 => [b, -a],
                    _ => [a, b],
                });
                if x < w && y < h {
                    indices.extend_from_slice(&[k, k + 1, k + w + 1, k + w + 1, k + 1, k + w + 2]);
                }
            }
        }
        let mode = (i / 9) % 3;
        if mode == 0 {
            p = indices.iter().map(|&j| p[j as usize]).collect();
            n = indices.iter().map(|&j| n[j as usize]).collect();
            uv = indices.iter().map(|&j| uv[j as usize]).collect();
            indices.clear();
        }
        if i % 7 == 0 {
            p.push([0.; 3]);
            n.push([1., 0., 0.]);
            uv.push([0.; 2]);
        }
        out.write_all(&(p.len() as u32).to_le_bytes())?;
        out.write_all(&(indices.len() as u32).to_le_bytes())?;
        out.write_all(bytemuck::cast_slice(&p))?;
        out.write_all(bytemuck::cast_slice(&n))?;
        out.write_all(bytemuck::cast_slice(&uv))?;
        out.write_all(bytemuck::cast_slice(&indices))?;
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, p);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, n);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
        if mode == 1 {
            mesh.insert_indices(Indices::U16(
                indices.into_iter().map(|x| x as u16).collect(),
            ));
        } else if mode == 2 {
            mesh.insert_indices(Indices::U32(indices));
        }
        mesh.generate_tangents().unwrap();
        out.write_all(mesh.attribute(Mesh::ATTRIBUTE_TANGENT).unwrap().get_bytes())?;
    }
    out.flush()
}
