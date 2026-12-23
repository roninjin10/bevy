use bevy_input::gamepad::{AxisSettings, AxisSettingsError, ButtonSettings, ButtonSettingsError};
use std::io::{self, Write};

fn axis_error<T>(result: Result<T, AxisSettingsError>) -> u8 {
    use AxisSettingsError::*;
    match result {
        Ok(_) => 0,
        Err(LiveZoneLowerBoundOutOfRange(_)) => 1,
        Err(DeadZoneLowerBoundOutOfRange(_)) => 2,
        Err(DeadZoneUpperBoundOutOfRange(_)) => 3,
        Err(LiveZoneUpperBoundOutOfRange(_)) => 4,
        Err(LiveZoneLowerBoundGreaterThanDeadZoneLowerBound { .. }) => 5,
        Err(DeadZoneUpperBoundGreaterThanLiveZoneUpperBound { .. }) => 6,
        Err(Threshold(_)) => 7,
    }
}

fn button_error<T>(result: Result<T, ButtonSettingsError>) -> u8 {
    use ButtonSettingsError::*;
    match result {
        Ok(_) => 0,
        Err(ReleaseThresholdOutOfRange(_)) => 8,
        Err(PressThresholdOutOfRange(_)) => 9,
        Err(ReleaseThresholdGreaterThanPressThreshold { .. }) => 10,
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut a = AxisSettings::default();
    let mut b = ButtonSettings::default();
    let mut seed = 7846u32;
    for i in 0..8192 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let v = match seed >> 28 {
            0 => f32::NAN,
            1 => -0.,
            2 => 1.,
            3 => -1.,
            4 => 2.,
            5 => f32::INFINITY,
            6 => f32::NEG_INFINITY,
            _ => ((seed as i16) >> 7) as f32 / 128.,
        };
        let x = (seed >> 8) as i16 as f32 / 30000.;
        let op = i % 7;
        let code = match op {
            0 => axis_error(a.try_set_livezone_lowerbound(v)),
            1 => axis_error(a.try_set_deadzone_lowerbound(v)),
            2 => axis_error(a.try_set_deadzone_upperbound(v)),
            3 => axis_error(a.try_set_livezone_upperbound(v)),
            4 => axis_error(a.try_set_threshold(v)),
            5 => button_error(b.try_set_press_threshold(v)),
            _ => button_error(b.try_set_release_threshold(v)),
        };
        let axis = AxisSettings::new(-v, -x, x, v, x);
        let button = ButtonSettings::new(x, v);
        out.write_all(&v.to_le_bytes())?;
        out.write_all(&x.to_le_bytes())?;
        out.write_all(&[
            code,
            axis_error(axis),
            button_error(button),
            b.is_pressed(x) as u8,
            b.is_released(x) as u8,
        ])?;
        for value in [
            a.livezone_lowerbound(),
            a.deadzone_lowerbound(),
            a.deadzone_upperbound(),
            a.livezone_upperbound(),
            a.threshold(),
            b.press_threshold(),
            b.release_threshold(),
            a.clamp(x),
        ] {
            out.write_all(&value.to_le_bytes())?;
        }
    }
    out.flush()
}
