use rodio::{buffer::SamplesBuffer, source::Spatial};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..256 {
        let x = (i % 17) as f32 * 0.25 - 2.0;
        let y = (i % 7) as f32 * 0.5 - 1.5;
        let z = (i % 5) as f32;
        let gap = (i % 9 + 1) as f32 * 0.5;
        let (channels, values) = if i % 2 == 0 {
            (1u16, vec![0.5, -1.0])
        } else {
            (2u16, vec![0.5, 0.25, -0.75, 0.5])
        };
        let input = SamplesBuffer::new(
            channels.try_into().unwrap(),
            8000u32.try_into().unwrap(),
            values,
        );
        let samples = Spatial::new(
            input,
            [x, y, z],
            [-gap / 2.0, 0.0, 0.0],
            [gap / 2.0, 0.0, 0.0],
        );
        let mut count = 0;
        for sample in samples {
            out.write_all(&sample.to_le_bytes())?;
            count += 1;
        }
        assert_eq!(count, 4);
    }
    out.flush()
}
