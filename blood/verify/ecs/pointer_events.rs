use bevy_app::App;
use bevy_camera::RenderTarget;
use bevy_ecs::prelude::*;
use bevy_input::{mouse::MouseScrollUnit, touch::TouchPhase};
use bevy_math::{UVec2, Vec2};
use bevy_picking::{
    backend::{HitData, PointerHits},
    events::*,
    pointer::{Location, PointerAction, PointerButton, PointerId, PointerInput},
    InteractionPlugin, PickingPlugin, PickingSettings,
};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut app = App::new();
    app.add_plugins((PickingPlugin, InteractionPlugin));
    let w = app.world_mut();
    w.resource_mut::<PickingSettings>().multi_click_interval =
        std::time::Duration::from_secs(86400);
    w.spawn(PointerId::Mouse);
    let ids = [
        w.spawn_empty().id(),
        w.spawn_empty().id(),
        w.spawn_empty().id(),
        w.spawn_empty().id(),
    ];
    w.entity_mut(ids[0]).add_children(&ids[1..3]);
    let index = |id| ids.iter().position(|&x| x == id).unwrap() as u32;
    let target = RenderTarget::None {
        size: UVec2::splat(64),
    }
    .normalize(None)
    .unwrap();
    for i in 0..1024u32 {
        let w = app.world_mut();
        let step = i % 16;
        let pos = Vec2::new((i % 37) as f32, (i % 13) as f32);
        let loc = Location {
            target: target.clone(),
            position: pos,
        };
        let action = match step {
            1 | 7 | 10 | 13 => PointerAction::Press(PointerButton::Primary),
            6 | 8 | 12 | 15 => PointerAction::Release(PointerButton::Primary),
            9 => PointerAction::Scroll {
                unit: MouseScrollUnit::Line,
                x: 2.,
                y: -4.,
                phase: TouchPhase::Moved,
            },
            14 => PointerAction::Cancel,
            _ => PointerAction::Move { delta: Vec2::ONE },
        };
        w.write_message(PointerInput::new(
            PointerId::Mouse,
            loc.clone(),
            PointerAction::Move { delta: Vec2::ZERO },
        ));
        w.write_message(PointerInput::new(PointerId::Mouse, loc, action));
        let id = match step {
            0..=2 | 7..=11 | 13 => 1,
            3..=4 | 12 => 2,
            5..=6 => 3,
            _ => 0,
        };
        if id != 0 {
            w.write_message(PointerHits::new(
                PointerId::Mouse,
                vec![(ids[id], HitData::new(ids[0], id as f32, None, None))],
                1.,
            ));
        }
        app.update();
        let w = app.world_mut();
        let mut records = Vec::new();
        // Separate Bevy message channels have no shared iteration order.
        macro_rules! read {
            ($ty:ty,$tag:expr,$e:ident,$extra:expr,$v:expr,$d:expr) => {
                for $e in w.resource_mut::<Messages<$ty>>().drain() {
                    assert_eq!($e.pointer.id, PointerId::Mouse);
                    let v: Vec2 = $v;
                    let d: Vec2 = $d;
                    records.push([
                        $tag,
                        index($e.entity),
                        $extra,
                        $e.pointer.position.x.to_bits(),
                        $e.pointer.position.y.to_bits(),
                        v.x.to_bits(),
                        v.y.to_bits(),
                        d.x.to_bits(),
                        d.y.to_bits(),
                    ]);
                }
            };
        }
        read!(PointerOver, 0, e, 0, Vec2::ZERO, Vec2::ZERO);
        read!(PointerOut, 1, e, 0, Vec2::ZERO, Vec2::ZERO);
        read!(
            PointerEnter,
            2,
            e,
            e.is_in_bounds as u32,
            Vec2::ZERO,
            Vec2::ZERO
        );
        read!(
            PointerLeave,
            3,
            e,
            e.was_in_bounds as u32,
            Vec2::ZERO,
            Vec2::ZERO
        );
        read!(PointerPress, 4, e, e.count as u32, Vec2::ZERO, Vec2::ZERO);
        read!(PointerRelease, 5, e, 0, Vec2::ZERO, Vec2::ZERO);
        read!(PointerClick, 6, e, e.count as u32, Vec2::ZERO, Vec2::ZERO);
        read!(PointerMove, 7, e, 0, e.delta, Vec2::ZERO);
        read!(PointerDragStart, 8, e, 0, Vec2::ZERO, Vec2::ZERO);
        read!(PointerDrag, 9, e, 0, e.distance, e.delta);
        read!(PointerDragEnd, 10, e, 0, e.distance, Vec2::ZERO);
        read!(
            PointerDragEnter,
            11,
            e,
            index(e.dragged),
            Vec2::ZERO,
            Vec2::ZERO
        );
        read!(
            PointerDragOver,
            12,
            e,
            index(e.dragged),
            Vec2::ZERO,
            Vec2::ZERO
        );
        read!(
            PointerDragLeave,
            13,
            e,
            index(e.dragged),
            Vec2::ZERO,
            Vec2::ZERO
        );
        read!(
            PointerDragDrop,
            14,
            e,
            index(e.dropped),
            Vec2::ZERO,
            Vec2::ZERO
        );
        read!(PointerScroll, 15, e, 0, Vec2::new(e.x, e.y), Vec2::ZERO);
        read!(PointerCancel, 16, e, 0, Vec2::ZERO, Vec2::ZERO);
        records.sort();
        out.write_all(&[records.len() as u8])?;
        for row in records {
            for word in row {
                out.write_all(&word.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
