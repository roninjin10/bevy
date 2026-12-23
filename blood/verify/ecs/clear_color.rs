//! The extracted render code uses this local destination to capture the
//! four channels normally widened into wgpu::Color.
use bevy_camera::{Camera, ClearColor, ClearColorConfig, CompositingSpace, MsaaWriteback};
use bevy_color::{Color, ColorToComponents, LinearRgba, Oklaba, Srgba};
use std::io::{self, Write};

struct WgpuColor([f32; 4]);
impl<T: ColorToComponents> From<T> for WgpuColor {
    fn from(value: T) -> Self {
        Self(value.to_f32_array())
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..1152u32 {
        let mut camera = Camera::default();
        let mut clear_color_global = ClearColor::default();
        let color = Color::srgba_u8((i * 23) as u8, (i * 5) as u8, (i * 13) as u8, (i * 3) as u8);
        match i % 4 {
            0 => (),
            1 => camera.clear_color = ClearColorConfig::None,
            2 => camera.clear_color = ClearColorConfig::Custom(color),
            _ => clear_color_global.0 = color,
        }
        camera.msaa_writeback = [
            MsaaWriteback::Auto,
            MsaaWriteback::Always,
            MsaaWriteback::Off,
        ][(i / 4 % 3) as usize];
        let samples = 1u32 << (i / 12 % 4);
        let resolved_space = [
            None,
            Some(CompositingSpace::Linear),
            Some(CompositingSpace::Srgb),
            Some(CompositingSpace::Oklab),
        ][(i / 48 % 4) as usize];
        let (result, writeback) = include!("../../.blood/reference/clear_decision.rs");
        out.write_all(&[result.is_some() as u8, writeback as u8])?;
        for channel in result.unwrap_or(WgpuColor([0.; 4])).0 {
            out.write_all(&channel.to_le_bytes())?;
        }
    }
    out.flush()
}
