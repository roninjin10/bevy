use bevy_tasks::{ParallelIterator, TaskPoolBuilder};
use std::io::{self, Write};

#[derive(Clone)]
struct Rows(std::vec::IntoIter<Vec<u64>>);
impl ParallelIterator<std::vec::IntoIter<u64>> for Rows {
    fn next_batch(&mut self) -> Option<std::vec::IntoIter<u64>> {
        self.0.next().map(Vec::into_iter)
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let pool = TaskPoolBuilder::new().num_threads(4).build();
    for i in 0..128u64 {
        let batches = (0..i % 9)
            .map(|b| {
                (0..(i + b * 3) % 6)
                    .map(|j| (i + b + j) % 10)
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let split = batches.len() / 2;
        let rows = || {
            Rows(batches[..split].to_vec().into_iter())
                .chain(Rows(batches[split..].to_vec().into_iter()))
        };
        let n = rows().count(&pool);
        out.write_all(&(n as u64).to_le_bytes())?;
        for item in [rows().last(&pool), rows().nth(&pool, (i % 13) as usize)] {
            out.write_all(&item.unwrap_or(u64::MAX).to_le_bytes())?;
        }
        let folded = rows().fold::<_, _, ()>(&pool, 1u64, |v, d| v * 10 + d);
        for values in [rows().collect::<Vec<_>>(&pool), folded] {
            out.write_all(&(values.len() as u64).to_le_bytes())?;
            for value in values {
                out.write_all(&value.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
