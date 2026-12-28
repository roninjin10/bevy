use bevy_tasks::{ParallelSlice, ParallelSliceMut, TaskPoolBuilder};
use std::io::{self, Write};

fn sum(i: usize, values: &[u64]) -> u64 {
    100 * i as u64 + values.iter().sum::<u64>()
}

fn change(i: usize, values: &mut [u64]) -> u64 {
    for value in values.iter_mut() {
        *value += i as u64 + 1;
    }
    sum(i, values)
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for workers in [1, 2, 3, 8] {
        let pool = TaskPoolBuilder::new().num_threads(workers).build();
        for len in [0, 1, 2, 7, 16, 31, 64, 127] {
            for case in 0..8 {
                let mut input: Vec<u64> = (1..=len).collect();
                let (a, b) = if case < 4 {
                    let size = [1, 3, 8, 129][case];
                    (
                        input.par_chunk_map(&pool, size, sum),
                        input.par_chunk_map_mut(&pool, size, change),
                    )
                } else {
                    let limit = [None, Some(0), Some(2), Some(5)][case - 4];
                    (
                        input.par_splat_map(&pool, limit, sum),
                        input.par_splat_map_mut(&pool, limit, change),
                    )
                };
                for row in [a, b, input] {
                    out.write_all(&[row.len() as u8])?;
                    for value in row {
                        out.write_all(&value.to_le_bytes())?;
                    }
                }
            }
        }
    }
    out.flush()
}
