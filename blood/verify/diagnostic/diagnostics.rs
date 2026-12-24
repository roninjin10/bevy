use bevy_app::App;
use bevy_diagnostic::{
    Diagnostic, DiagnosticMeasurement, DiagnosticPath, DiagnosticsPlugin, DiagnosticsStore,
    EntityCountDiagnosticsPlugin, FrameCount, FrameCountPlugin, FrameTimeDiagnosticsPlugin,
};
use bevy_time::{Real, Time};
use std::{
    io::{self, Write},
    time::{Duration, Instant},
};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let start = Instant::now();
    for limit in [0, 1, 2, 7, 120, 256] {
        let mut d =
            Diagnostic::new(DiagnosticPath::new("sample/μs")).with_max_history_length(limit);
        let mut ns = 0u64;
        for i in 0..1024u64 {
            if i % 257 == 0 {
                d.clear_history();
            }
            ns += (i * 1717171) % 105000000;
            let value = if i % 71 == 0 {
                f64::NAN
            } else {
                ((i * 701) % 1999) as f64 / 8.0 - 121.0
            };
            d.add_measurement(DiagnosticMeasurement {
                time: start + Duration::from_nanos(ns),
                value,
            });
            out.write_all(&(d.history_len() as u64).to_le_bytes())?;
            out.write_all(
                &(d.duration()
                    .map(|v| v.as_nanos() as u64)
                    .unwrap_or(u64::MAX))
                .to_le_bytes(),
            )?;
            for f in [
                d.average().unwrap(),
                d.smoothed().unwrap(),
                *d.values().next().unwrap(),
                d.value().unwrap(),
            ] {
                out.write_all(&f.to_le_bytes())?;
            }
        }
    }
    let mut app = App::new();
    app.init_resource::<Time<Real>>().add_plugins((
        FrameCountPlugin,
        DiagnosticsPlugin,
        FrameTimeDiagnosticsPlugin::new(7),
        EntityCountDiagnosticsPlugin::new(7),
    ));
    app.world_mut().resource_mut::<FrameCount>().0 = u32::MAX - 5;
    let mut entities = Vec::new();
    for i in 0..1024u64 {
        let delta = if i % 17 == 0 {
            0
        } else {
            (i * 313371) % 40000000
        };
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(Duration::from_nanos(delta));
        if i % 3 == 0 {
            entities.push(app.world_mut().spawn_empty().id());
        }
        if i % 5 == 0
            && let Some(id) = entities.pop()
        {
            app.world_mut().despawn(id);
        }
        app.update();
        let world = app.world();
        let store = world.resource::<DiagnosticsStore>();
        let count = world.archetypes().entity_count();
        assert_eq!(
            store
                .get(&EntityCountDiagnosticsPlugin::ENTITY_COUNT)
                .unwrap()
                .value(),
            Some(count as f64)
        );
        out.write_all(&count.to_le_bytes())?;
        out.write_all(&world.resource::<FrameCount>().0.to_le_bytes())?;
        for name in ["frame_count", "frame_time", "fps", "entity_count"] {
            let d = store.get(&DiagnosticPath::new(name)).unwrap();
            out.write_all(&d.value().unwrap_or(f64::NAN).to_le_bytes())?;
            out.write_all(&d.average().unwrap_or(f64::NAN).to_le_bytes())?;
            out.write_all(&(d.history_len() as u64).to_le_bytes())?;
        }
    }
    out.flush()
}
