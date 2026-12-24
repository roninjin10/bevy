use std::io::Write;

extern crate alloc;
include!("../../.blood/reference/diagnostic_list.rs");

fn main() -> std::io::Result<()> {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let thresholds = [0.005f64, 99.95, 999.5, 999999999.5, 1e9, 0.01, 1e-7, 9.995e12];
    let suffixes = ["", "%", "ms", " Hz", "°", "\u{2003}m", "MiB"];
    let mut seed = 20261224u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        f64::from_bits(seed)
    };
    for i in 0..4096 {
        let v = match i {
            0 => f64::NAN,
            1 => f64::INFINITY,
            2 => f64::NEG_INFINITY,
            3 => f64::from_bits(1),
            4 => -0.0,
            5..=1023 => {
                let x = f64::from_bits(thresholds[i % 8].to_bits() + (i / 16) as u64 - 32);
                if i & 8 != 0 { -x } else { x }
            }
            1024..=2047 => (i as f64 - 1536.0) / 8.0,
            _ => next(),
        };
        out.write_all(&v.to_le_bytes())?;
        let suffix = suffixes[i % suffixes.len()];
        for text in [suffix, &format_value(Some(v), suffix)] {
            out.write_all(&[u8::try_from(text.len()).unwrap()])?;
            out.write_all(text.as_bytes())?;
        }
    }
    for i in 0..1024 {
        let len = (i * 73) % 151;
        out.write_all(&[len as u8])?;
        let values: Vec<_> = (0..len).map(|j| match (j + i) % 23 {
            0 => f64::NAN,
            1 => f64::INFINITY,
            _ if i % 3 == 0 => next(),
            _ => ((i * 41 + j * 173) % 241) as f64 - 120.0,
        }).collect();
        for value in &values {
            out.write_all(&value.to_le_bytes())?;
        }
        let means = bucket_means(values.into_iter(), len);
        out.write_all(&[u8::from(means.iter().any(|v| v.is_finite()))])?;
        out.write_all(&graph_heights(&means))?;
    }
    out.flush()
}
