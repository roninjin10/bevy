include!("../.blood/reference/tick_log.rs");

fn main() -> std::io::Result<()> {
    use std::io::Write;
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let mut log = TickLog::default();
    let mut tick = u32::MAX - 5000;
    let mut frames = Vec::new();
    for frame in 0..4096u32 {
        let elapsed = Duration::from_nanos(frame as u64 * 16_666_667);
        log.record(Tick::new(tick), elapsed);
        frames.push((tick, elapsed));
        tick = tick.wrapping_add(1 + frame.wrapping_mul(7919) % 97);
    }
    for i in 0..8192usize {
        let (now, elapsed) = frames[4095 - (i * 17 % 113)];
        let (base, _) = frames[(i * 1787) % 4096];
        let query = base.wrapping_add((i / 4096 * 7) as u32);
        let (kind, value) = match log.age(Tick::new(query), Tick::new(now), elapsed) {
            None => (0u8, 0),
            Some(TickAge::ThisFrame) => (1, 0),
            Some(TickAge::Frames(n)) => (2, n as u64),
            Some(TickAge::Ago(d)) => (3, d.as_nanos() as u64),
            Some(TickAge::Over(d)) => (4, d.as_nanos() as u64),
        };
        out.write_all(&query.to_le_bytes())?;
        out.write_all(&now.to_le_bytes())?;
        out.write_all(&(elapsed.as_nanos() as u64).to_le_bytes())?;
        out.write_all(&[kind])?;
        out.write_all(&value.to_le_bytes())?;
    }
    out.flush()
}
