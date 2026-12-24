use bevy_color::{Color, LinearRgba};
use bevy_gizmos::{config::DefaultGizmoConfigGroup, gizmos::GizmoBuffer};
use bevy_math::{Isometry2d, Isometry3d, Quat, Rot2, UVec2, UVec3, Vec2, Vec3};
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
        let transform = Transform {
            translation: t,
            rotation: r,
            scale: size.extend(1.),
        };
        g.arrow(t, Vec3::ZERO, a).with_double_end();
        g.arrow_2d(Vec2::ZERO, size, b).with_tip_length(0.75);
        g.axes(transform, 2.);
        g.axes_2d(transform, 1.);
        g.cross(iso, size.x, a);
        g.cross_2d(flat, size.y, b);
        let n = i as u32 % 6;
        g.grid_2d(flat, UVec2::new(n, 3), size, a).outer_edges_y();
        g.grid(iso, UVec2::new(n, 2), size, b).skew_x(0.33);
        g.grid_3d(iso, UVec3::new(2, 3, n), size.extend(0.25), b)
            .outer_edges_x()
            .outer_edges_z()
            .skew(Vec3::new(0.1, 0.2, -0.15));
        let angle = (i as f32 - 128.) / 14.;
        g.arc_2d(flat, angle, size.x, a);
        g.arc_3d(angle, size.y, iso, b).resolution(n + 1);
        let start = t + Vec3::X;
        let end = t + size.extend(-0.5);
        g.short_arc_3d_between(t, start, end, a).resolution(4);
        g.long_arc_3d_between(t, start, end, b).resolution(7);
        g.short_arc_2d_between(t.truncate(), start.truncate(), end.truncate(), a);
        g.long_arc_2d_between(t.truncate(), start.truncate(), end.truncate(), b);
        if i % 7 == 0 {
            let radius = match i % 4 {
                0 => 0.,
                1 => -0.375,
                2 => 0.25,
                _ => 2.,
            };
            g.rounded_rect_2d(flat, size, a)
                .corner_radius(radius)
                .arc_resolution(3);
            g.rounded_rect(iso, size, b);
            g.rounded_cuboid(iso, size.extend(1.), b)
                .edge_radius(radius)
                .arc_resolution(3);
        }
        if i % 32 == 0 {
            let size = 10.0 + (i / 32) as f32 * 2.5;
            let anchor = Vec2::new((i / 32) as f32 * 0.125 - 0.5, 0.25);
            g.text_sections_2d(flat, &[("A\t", a), ("π\n8!", b)], size, anchor);
            g.text(iso," !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~",size,anchor,a);
        }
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
