use bevy_window::{
    DisplayTarget, PresentMode, SurfaceColorSpace, SurfaceColorSpaces, Window as ExtractedWindow,
};
use std::io::{self, Write};
use wgpu_types::{self as wgpu, TextureFormat};

macro_rules! info {
    ($($arg:tt)*) => {};
}
macro_rules! info_once {
    ($($arg:tt)*) => {};
}
macro_rules! warn_once {
    ($($arg:tt)*) => {};
}
include!("../../.blood/reference/surface_types.rs");

fn main() -> io::Result<()> {
    use SurfaceColorSpace::*;
    use TextureFormat::*;
    use wgpu::PresentMode as Mode;
    let mut out = io::BufWriter::new(io::stdout().lock());
    let spaces = [Srgb, ScRgbLinear, Pq, ExtendedSrgb, ExtendedDisplayP3];
    let formats = [
        Bgra8Unorm,
        Rgba8UnormSrgb,
        Rgba8Unorm,
        Rgba16Float,
        Rgb10a2Unorm,
    ];
    let modes = [
        Mode::Fifo,
        Mode::FifoRelaxed,
        Mode::Immediate,
        Mode::Mailbox,
    ];
    let requests = [
        PresentMode::AutoVsync,
        PresentMode::AutoNoVsync,
        PresentMode::Fifo,
        PresentMode::FifoRelaxed,
        PresentMode::Immediate,
        PresentMode::Mailbox,
    ];
    let idx = |format| formats.iter().position(|&f| f == format).unwrap() as u8;
    let mut win = ExtractedWindow::default();
    for i in 0..32768u32 {
        let bits = i.wrapping_mul(2654435769);
        let mut caps = wgpu::SurfaceCapabilities::default();
        for (j, &format) in formats.iter().enumerate() {
            if bits & (1 << (20 + j)) != 0 {
                caps.formats.push(format);
            }
            let mut flags = wgpu::SurfaceColorSpaces::empty();
            for (k, &space) in spaces[1..].iter().enumerate() {
                if bits & (1 << (4 * j + k)) != 0 {
                    flags |= hdr_color_space(space).unwrap().1;
                }
            }
            caps.format_capabilities
                .push(wgpu::SurfaceFormatCapabilities {
                    format,
                    color_spaces: flags,
                });
        }
        for (k, &mode) in modes.iter().enumerate() {
            if k == 0 || bits & (1 << (24 + k)) != 0 {
                caps.present_modes.push(mode);
            }
        }
        win.present_mode = requests[(i % 6) as usize];
        let display = DisplayTarget {
            hdr: bits & (1 << 28) != 0,
            color_space_override: spaces.get(((i / 6) % 6) as usize).copied(),
            ..Default::default()
        };
        let supported = supported_color_spaces(&caps);
        let mut mask = 0u8;
        for (k, &s) in spaces.iter().enumerate() {
            if supported.contains(s) {
                mask |= 1 << k;
            }
        }
        let mode = present_mode(&win, &caps);
        let mut record = [
            mask,
            modes.iter().position(|&m| m == mode).unwrap() as u8,
            255,
            255,
            255,
        ];
        // The engine returns None where upstream would panic on a missing format.
        let hdr = display.hdr || display.color_space_override.is_some_and(|s| s.is_hdr());
        if !caps.formats.is_empty() || (hdr && mask != 0) {
            let choice = negotiate_surface_format(&caps, &display);
            let expected_space = hdr_color_space(choice.resolved)
                .map(|(space, _)| space)
                .unwrap_or(wgpu::SurfaceColorSpace::Auto);
            assert_eq!(choice.color_space, expected_space);
            record[2] = idx(choice.format);
            record[3] = spaces.iter().position(|&s| s == choice.resolved).unwrap() as u8;
            record[4] = match choice.texture_view_format() {
                Some(Bgra8UnormSrgb) => 1,
                Some(Rgba8UnormSrgb) => 2,
                None => 0,
                _ => unreachable!(),
            };
        }
        out.write_all(&record)?;
    }
    out.flush()
}
