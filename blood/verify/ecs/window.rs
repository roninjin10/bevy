use bevy_color::RgbPrimaries;
use bevy_math::{DVec2, Vec2};
use bevy_window::{DisplayTarget, SurfaceColorSpace::*, Window, WindowResolution};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let spaces = [Srgb, ScRgbLinear, Pq, ExtendedSrgb, ExtendedDisplayP3];
    let gamuts = [
        RgbPrimaries::BT709,
        RgbPrimaries::BT2020,
        RgbPrimaries::DISPLAY_P3,
        RgbPrimaries::ACES_CG,
    ];
    let luminance = [
        None,
        Some(-1.),
        Some(0.),
        Some(0.001),
        Some(105.),
        Some(210.),
        Some(15000.),
        Some(f32::NAN),
        Some(f32::INFINITY),
    ];
    for i in 0..4096usize {
        let mut w = Window {
            resolution: WindowResolution::new(801, 603),
            ..Default::default()
        };
        w.resolution
            .set_scale_factor(0.75 + (i % 13) as f32 * 0.125);
        if i & 1 != 0 {
            w.resolution.set_scale_factor_override(Some(1.375));
        }
        if i & 2 != 0 {
            w.resolution
                .set(354.75 + (i % 931) as f32, 211.125 + (i % 751) as f32);
        }
        if i & 4 != 0 {
            w.resolution
                .set_scale_factor_and_apply_to_physical_size(1.125);
        }
        if i & 8 != 0 {
            w.resolution.set_scale_factor_override(None);
        }
        let p = Vec2::new((i * 43 % 1103) as f32 + 0.125, (i * 19 % 701) as f32 + 0.25);
        match (i / 16) % 5 {
            0 => w.set_cursor_position(Some(p)),
            1 => w.set_physical_cursor_position(Some(DVec2::new(
                w.physical_width() as f64 - 0.000001,
                0.,
            ))),
            2 => w.set_physical_cursor_position(Some(DVec2::new(0., w.physical_height() as f64))),
            3 => w.set_physical_cursor_position(Some(p.as_dvec2())),
            _ => w.set_cursor_position(None),
        }
        let req = w
            .internal
            .take_cursor_position_request()
            .unwrap_or(DVec2::NEG_ONE);
        let t = DisplayTarget {
            paper_white_nits: luminance[i % 9],
            peak_luminance_nits: luminance[i / 9 % 9],
            min_luminance_nits: luminance[i / 81 % 9],
            ..Default::default()
        }
        .resolve(spaces[i / 729 % 5]);
        let m = gamuts[i % 4].matrix_to(gamuts[i / 4 % 4]);
        for x in [
            w.physical_width() as f32,
            w.physical_height() as f32,
            w.scale_factor(),
            w.resolution.base_scale_factor(),
        ]
        .into_iter()
        .chain(w.size().to_array())
        .chain(w.cursor_position().unwrap_or(Vec2::NEG_ONE).to_array())
        .chain(
            w.physical_cursor_position()
                .unwrap_or(Vec2::NEG_ONE)
                .to_array(),
        )
        .chain(req.as_vec2().to_array())
        .chain([
            t.paper_white_nits,
            t.peak_luminance_nits,
            t.min_luminance_nits,
        ])
        .chain(m.to_cols_array())
        {
            out.write_all(&x.to_le_bytes())?;
        }
    }
    out.flush()
}
