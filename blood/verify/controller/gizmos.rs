use bevy_color::{Color, LinearRgba};
use bevy_gizmos::{config::DefaultGizmoConfigGroup, gizmos::GizmoBuffer};
use bevy_math::{Isometry2d, Isometry3d, Quat, Rot2, Vec2, Vec3};
use bevy_transform::prelude::Transform;
use std::io::{self, Write};

fn main() {
    let mut out = Vec::new();
    let mut g = GizmoBuffer::<DefaultGizmoConfigGroup, ()>::new();
    for i in 0..256 {
        g.clear();
        let t = Vec3::new((i % 19) as f32 - 5., 2., (i % 7) as f32 / 4.);
        let r = if i % 2 == 0 {
            Quat::IDENTITY
        } else {
            Quat::from_xyzw(0.5, 0.5, 0.5, 0.5)
        };
        let iso = Isometry3d::new(t, r);
        let flat = Isometry2d::new(t.truncate(), Rot2::FRAC_PI_2);
        let size = Vec2::new((i % 23) as f32 * 0.5, 2.);
        let a = Color::srgba_u8(i as u8, 71, 201, 188);
        let b = Color::LinearRgba(LinearRgba::new(0.2, 2., 0., 0.75));
        g.line_gradient(t, Vec3::ZERO, a, b);
        g.ray_2d(size, Vec2::Y, b);
        g.lineloop([Vec3::X, t, Vec3::Z], a);
        g.rect_2d(flat, size, b);
        g.rect(iso, size, a);
        g.cube(
            Transform {
                translation: t,
                rotation: r,
                scale: size.extend(1.),
            },
            b,
        );
        g.circle(iso, size.x, b);
        g.ellipse_2d(flat, size, a).resolution(12);
        for (positions, colors) in [
            (&g.list_positions, &g.list_colors),
            (&g.strip_positions, &g.strip_colors),
        ] {
            assert_eq!(positions.len(), colors.len());
            out.extend((positions.len() as u32).to_le_bytes());
            for (p, c) in positions.iter().zip(colors) {
                for f in [p.x, p.y, p.z, c.red, c.green, c.blue, c.alpha] {
                    out.extend(f.to_le_bytes());
                }
            }
        }
    }
    io::stdout().write_all(&out).unwrap();
}
