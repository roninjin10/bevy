use bevy_app::*;
use bevy_ecs::{prelude::*, schedule::ScheduleLabel};
use std::io::{self, Write};

#[derive(AppLabel, Debug, Clone, Eq, PartialEq, Hash)]
struct Child(u8);
#[derive(Component)]
struct X(u32);
#[derive(Resource, Default)]
struct Counts {
    extracted: u32,
    copied: u32,
    updated: u32,
    changed: u32,
    added: u32,
}
fn consume(mut counts: ResMut<Counts>, query: Query<Ref<X>>) {
    let x = query.single().unwrap();
    counts.updated += 1;
    counts.changed += x.is_changed() as u32;
    counts.added += x.is_added() as u32;
}
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut app = App::new();
    let src = app.world_mut().spawn(X(4)).id();
    let mut targets = vec![];
    for i in 0..2 {
        let mut sub = SubApp::new();
        let dst = sub.world_mut().spawn(X(0)).id();
        targets.push(dst);
        sub.init_resource::<Counts>();
        sub.add_systems(Update, consume);
        if i == 0 {
            sub.update_schedule = Some(Update.intern());
        }
        sub.set_extract(move |main, child| {
            child.resource_mut::<Counts>().extracted += 1;
            let value = main.entity(src).get_ref::<X>().unwrap();
            if value.is_changed() {
                child.entity_mut(dst).insert(X(value.0));
                child.resource_mut::<Counts>().copied += 1;
            }
        });
        app.insert_sub_app(Child(i), sub);
    }
    for i in 0..512 {
        if i % 4 == 1 || i % 5 == 3 {
            app.world_mut().entity_mut(src).get_mut::<X>().unwrap().0 += 7;
        }
        match i % 7 {
            1 | 2 => app.update_sub_app_by_label(Child(0)),
            3 => app.update_sub_app_by_label(Child(1)),
            5 => app.update_sub_app_by_label(Child(2)),
            _ => app.update(),
        }
        out.write_all(&[app.world().entity(src).get_ref::<X>().unwrap().is_changed() as u8])?;
        for (slot, id) in targets.iter().copied().enumerate() {
            let w = app.sub_app(Child(slot as u8)).world();
            let c = w.resource::<Counts>();
            let x = w.entity(id).get_ref::<X>().unwrap();
            for value in [c.extracted, c.copied, c.updated, c.changed, c.added, x.0] {
                out.write_all(&value.to_le_bytes())?;
            }
            out.write_all(&[x.is_changed() as u8])?;
        }
    }
    out.flush()
}
