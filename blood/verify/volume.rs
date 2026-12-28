include!("../.blood/reference/volume.rs");

fn main() -> std::io::Result<()> {
    use std::io::Write;
    use Volume::{Decibels, Linear};

    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let inputs = [
        -100.0,
        -20.0,
        -2.0,
        -0.0,
        0.0,
        0.125,
        0.5,
        1.0,
        1.25,
        10.0,
        20.0,
        99.75,
        150.0,
        f32::NEG_INFINITY,
        f32::INFINITY,
        f32::NAN,
    ];
    let values: Vec<_> = inputs
        .iter()
        .flat_map(|&x| [Linear(x), Decibels(x)])
        .collect();
    for (i, &a) in values.iter().enumerate() {
        for (j, &b) in values.iter().enumerate() {
            let k = inputs[(i * 3 + j) % inputs.len()];
            out.write_all(&[(a == b) as u8, (a.partial_cmp(&b).unwrap() as i8 + 1) as u8])?;
            for v in [
                Linear(a.to_linear()),
                Decibels(a.to_decibels()),
                a * b,
                a / b,
                a.increase_by_percentage(k),
                a.decrease_by_percentage(k),
                a.scale_to_factor(k),
                a.fade_towards(b, k),
            ] {
                let (unit, raw) = match v {
                    Linear(v) => (0, v),
                    Decibels(v) => (1, v),
                };
                out.write_all(&[unit])?;
                out.write_all(&raw.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
