use bevy_ecs::{prelude::*, world::CommandQueue};
use std::io::{self, Write};

#[derive(Component)]
struct Coordinates {
    x: i32,
    y: i32,
}

#[derive(Component)]
#[component(storage = "SparseSet")]
struct Motion(i32);

#[derive(Component)]
struct Label(String);

fn snapshot(out: &mut impl Write, w: &World, ids: [Entity; 2]) -> io::Result<()> {
    for id in ids {
        write!(out, "{}", id.to_bits())?;
        if let Ok(row) = w.get_entity(id) {
            let loc = row.location();
            write!(
                out,
                "|{},{},{},{}",
                loc.archetype_id.index(),
                loc.archetype_row.index(),
                loc.table_id.as_u32(),
                loc.table_row.index()
            )?;
            macro_rules! record {
                ($ty:ty, $format:expr) => {
                    if let Some(x) = row.get::<$ty>() {
                        let ticks = row.get_change_ticks::<$ty>().unwrap();
                        write!(
                            out,
                            "|{} {} {}",
                            ($format)(x),
                            ticks.added.get(),
                            ticks.changed.get()
                        )?;
                    } else {
                        write!(out, "|-")?;
                    }
                };
            }
            record!(Coordinates, |p: &Coordinates| format!("{},{}", p.x, p.y));
            record!(Motion, |m: &Motion| m.0);
            record!(Label, |l: &Label| l.0.clone());
        } else {
            write!(out, "|absent")?;
        }
        writeln!(out)?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let mut w = World::new();
    w.register_component::<Coordinates>();
    w.register_component::<Motion>();
    w.register_component::<Label>();
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut queue = CommandQueue::default();
    for i in 0..128i32 {
        w.clear_trackers();
        let a = w
            .spawn((
                Coordinates { x: i, y: -i },
                Motion(2),
                Label(format!("unit{i}")),
            ))
            .id();
        let mut commands = Commands::new(&mut queue, &w);
        let b = commands
            .spawn((Label("other".into()), Coordinates { x: 5, y: i }))
            .id();
        commands
            .entity(a)
            .try_insert_if_new(Label("ignored".into()));
        commands.entity(b).try_insert(Motion(i - 11));
        snapshot(&mut out, &w, [a, b])?;
        queue.apply(&mut w);
        snapshot(&mut out, &w, [a, b])?;
        w.clear_trackers();
        if i % 2 == 0 {
            w.entity_mut(a).remove::<Motion>();
        }
        if i % 3 == 0 {
            w.entity_mut(b)
                .insert((Label(format!("new{i}")), Motion(-3)));
        }
        for (mut point, motion) in w.query::<(&mut Coordinates, &Motion)>().iter_mut(&mut w) {
            point.x += motion.0;
        }
        snapshot(&mut out, &w, [a, b])?;
        let mut commands = Commands::new(&mut queue, &w);
        commands.entity(a).try_despawn();
        commands.entity(a).try_insert(Label("stale".into()));
        commands.entity(b).try_remove::<Coordinates>();
        queue.apply(&mut w);
        snapshot(&mut out, &w, [a, b])?;
        w.despawn(b);
    }
    for i in 0..128i32 {
        w.clear_trackers();
        let a = w
            .spawn((
                Coordinates { x: i, y: -i },
                Label(format!("item{i}")),
                Motion(3),
            ))
            .id();
        let b = w
            .spawn((
                Coordinates { x: -i, y: i },
                Label("peer".into()),
                Motion(-1),
            ))
            .id();
        if i & 1 != 0 {
            w.entity_mut(a).remove::<Motion>();
        }
        assert!(w.entity_mut(a).take::<()>().is_none());
        snapshot(&mut out, &w, [a, b])?;
        w.clear_trackers();
        let taken = w.entity_mut(a).take::<(Label, Motion, Coordinates)>();
        if i & 1 == 0 {
            let (label, speed, pos) = taken.unwrap();
            assert_eq!(
                (label.0, speed.0, pos.x, pos.y),
                (format!("item{i}"), 3, i, -i)
            );
        } else {
            assert!(taken.is_none());
        }
        snapshot(&mut out, &w, [a, b])?;
        w.entity_mut(a).remove::<(Motion, Label)>();
        w.entity_mut(b).remove::<(Label, Coordinates)>();
        snapshot(&mut out, &w, [a, b])?;
        let mut commands = Commands::new(&mut queue, &w);
        commands
            .entity(b)
            .insert(Label("added".into()))
            .try_remove::<(Motion, Label)>();
        queue.apply(&mut w);
        snapshot(&mut out, &w, [a, b])?;
        w.despawn(a);
        w.despawn(b);
    }
    out.flush()
}
