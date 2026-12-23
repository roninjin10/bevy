use bevy_ecs::{prelude::*, world::CommandQueue};
use std::io::{self, Write};

#[derive(Component)]
struct X(u32);
#[derive(Component)]
#[component(storage = "SparseSet")]
struct Y(u32);
#[derive(Resource)]
struct Score(u32);

fn sample(out: &mut impl Write, w: &World, ids: [Entity; 4]) -> io::Result<()> {
    out.write_all(&w.get_resource::<Score>().map_or(0, |r| r.0).to_le_bytes())?;
    for id in ids {
        out.write_all(&id.to_bits().to_le_bytes())?;
        let Ok(row) = w.get_entity(id) else {
            out.write_all(&[0; 25])?;
            continue;
        };
        out.write_all(&[1])?;
        macro_rules! cell {
            ($ty:ty) => {
                if let Some(v) = row.get::<$ty>() {
                    let ticks = row.get_change_ticks::<$ty>().unwrap();
                    out.write_all(&v.0.to_le_bytes())?;
                    out.write_all(&ticks.added.get().to_le_bytes())?;
                    out.write_all(&ticks.changed.get().to_le_bytes())?;
                } else {
                    out.write_all(&[0; 12])?;
                }
            };
        }
        cell!(X);
        cell!(Y);
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut w = World::new();
    let mut old = [w.spawn_empty().id(), w.spawn_empty().id()];
    let (mut q, mut p) = (CommandQueue::default(), CommandQueue::default());
    for i in 1..=1024u32 {
        w.clear_trackers();
        let mut left = Commands::new(&mut q, &w);
        let a = left
            .spawn_empty()
            .try_insert(X(i))
            .try_insert_if_new(X(i + 1))
            .id();
        left.entity(old[0]).try_despawn();
        left.entity(old[0]).try_insert(X(32));
        left.entity(old[1]).try_insert_if_new(Y(i));
        left.insert_resource(Score(i));
        let mut right = Commands::new(&mut p, &w);
        let b = right.spawn_empty().try_insert(Y(i + 2)).id();
        right.entity(a).try_insert(Y(i + 3));
        right.entity(old[1]).try_despawn();
        right.entity(old[0]).try_remove::<X>();
        if i % 3 == 0 {
            right.remove_resource::<Score>();
        }
        let ids = [old[0], old[1], a, b];
        sample(&mut out, &w, ids)?;
        if i % 4 == 0 {
            q.append(&mut p);
        }
        if i % 2 == 0 {
            q.apply(&mut w);
        } else {
            p.apply(&mut w);
        }
        sample(&mut out, &w, ids)?;
        w.clear_trackers();
        if i % 2 == 0 {
            p.apply(&mut w);
        } else {
            q.apply(&mut w);
        }
        sample(&mut out, &w, ids)?;
        old = [a, b];
    }
    out.flush()
}
