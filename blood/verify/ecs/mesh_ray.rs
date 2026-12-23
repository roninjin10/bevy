use bevy_math::{Affine3A, Dir3, Vec3};
use bevy_picking::mesh_picking::ray_cast::{
    ray_aabb_intersection_3d, ray_mesh_intersection, Backfaces,
};
use bevy_shape::{Aabb3d, Ray3d};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let positions = [
        [0., 0., 0.],
        [1., 0., 0.],
        [0., 1., 0.],
        [0., 0., 1.],
        [1., 0., 1.],
        [0., 1., 1.],
    ];
    let normals = [
        [1., 0., 0.],
        [0., 1., 0.],
        [0., 0., 1.],
        [1., 0., 0.],
        [0., 1., 0.],
        [0., 0., -1.],
    ];
    let uvs = [[0., 0.], [1., 0.], [0., 1.], [1., 1.], [1., 0.], [0., 1.]];
    let bounds = Aabb3d::new(Vec3::splat(0.5), Vec3::splat(0.5));
    for i in 0..4096usize {
        let x = ((i % 13) as f32 - 2.) * 0.125;
        let y = ((i / 13 % 13) as f32 - 2.) * 0.125;
        let z = [2., -1., 0.5, 1., 0.][i / 169 % 5];
        let scale = Vec3::new(
            if i & 1 == 0 { 2. } else { -1. },
            0.5,
            if i & 2 == 0 { 1. } else { 4. },
        );
        let t = Affine3A::from_translation(Vec3::new(3., -2., 0.)) * Affine3A::from_scale(scale);
        let ray = Ray3d::new(
            t.transform_point3(Vec3::new(x, y, z)),
            if i & 4 == 0 { Dir3::NEG_Z } else { Dir3::Z },
        );
        let back = if i & 8 == 0 {
            Backfaces::Cull
        } else {
            Backfaces::Include
        };
        let ids: Option<&[u32]> = match i / 16 % 5 {
            0 => None,
            1 => Some(&[0, 1, 2, 3, 4, 5]),
            2 => Some(&[0, 1, 8, 3, 5, 4]),
            3 => Some(&[0, 1, 2, 3]),
            _ => Some(&[0, 1, 2, 0, 1, 2]),
        };
        let n = match i / 80 % 3 {
            0 => None,
            1 => Some(&normals[..]),
            _ => Some(&normals[..3]),
        };
        let uv = (i & 256 != 0).then_some(&uvs[..]);
        let aabb = ray_aabb_intersection_3d(ray, &bounds, &t);
        let hit = ray_mesh_intersection(ray, &t, &positions, n, ids, uv, back);
        out.write_all(&[u8::from(aabb.is_some()), u8::from(hit.is_some())])?;
        if let Some(d) = aabb {
            out.write_all(&d.to_le_bytes())?;
        }
        if let Some(h) = hit {
            out.write_all(&[h.triangle_index.unwrap() as u8])?;
            out.write_all(&h.distance.to_le_bytes())?;
            for v in [h.point, h.normal, h.barycentric_coords]
                .into_iter()
                .chain(h.triangle.unwrap())
            {
                for f in v.to_array() {
                    out.write_all(&f.to_le_bytes())?;
                }
            }
            if let Some(v) = h.uv {
                for f in v.to_array() {
                    out.write_all(&f.to_le_bytes())?;
                }
            }
        }
    }
    let model = Affine3A::from_translation(Vec3::X) * Affine3A::from_scale(Vec3::new(2., 2., 3.));
    let ray = Ray3d::new(Vec3::new(1.5, 0.5, 5.), Dir3::NEG_Z);
    let h =
        ray_mesh_intersection::<u32>(ray, &model, &positions, None, None, None, Backfaces::Cull)
            .unwrap();
    out.write_all(&h.distance.to_le_bytes())?;
    out.flush()
}
