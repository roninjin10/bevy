use bevy_camera::{Exposure, PhysicalCameraParameters};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let defaults = PhysicalCameraParameters::default();
    let mut emit = |camera: PhysicalCameraParameters, e: Exposure| -> io::Result<()> {
        for v in [
            camera.aperture_f_stops,
            camera.shutter_speed_s,
            camera.sensitivity_iso,
            camera.sensor_height,
            e.ev100,
            e.exposure(),
        ] {
            out.write_all(&v.to_le_bytes())?;
        }
        Ok(())
    };
    for preset in [
        Exposure::default(),
        Exposure::SUNLIGHT,
        Exposure::OVERCAST,
        Exposure::INDOOR,
        Exposure::BLENDER,
    ] {
        emit(defaults, preset)?;
    }
    for i in 0..4096u32 {
        let camera = PhysicalCameraParameters {
            aperture_f_stops: 0.5 + (i * 37 % 255) as f32 / 8.0,
            shutter_speed_s: 1.0 / (1 + i * 73 % 8000) as f32,
            sensitivity_iso: 50.0 * (1 + i * 31 % 256) as f32,
            sensor_height: 0.01 + (i % 40) as f32 / 1000.0,
        };
        emit(camera, Exposure::from_physical_camera(camera))?;
    }
    out.flush()
}
