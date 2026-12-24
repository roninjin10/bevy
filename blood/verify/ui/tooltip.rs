//! Run the upstream tooltip state machine with deterministic hover, focus and click frames.
use std::io::{self, Write};
use std::time::Duration;
type Entity = u8;
struct Frame {
    hover_owner: Option<Entity>,
    focus_owner: Option<Entity>,
    moved: bool,
    dismiss: bool,
    pressed: bool,
}
struct HideTooltip {
    entity: Entity,
}
#[derive(Default)]
struct Commands {
    show: Entity,
    hide: Entity,
}
impl Commands {
    fn trigger(&mut self, hide: HideTooltip) {
        self.hide = hide.entity;
    }
}
struct Tooltip {
    warmup: Option<Duration>,
}
struct Delays {
    hover_warmup: Duration,
    focus_warmup: Duration,
    cooldown: Duration,
}
struct Owners {
    tooltips: Tooltips,
}
struct Tooltips {
    disabled: bool,
    removed: bool,
}
impl Tooltips {
    fn get(&self, id: Entity) -> Result<(Tooltip, bool), ()> {
        if id == 1 && self.removed {
            return Err(());
        }
        let warmup = (id == 2).then(|| Duration::from_millis(110));
        Ok((Tooltip { warmup }, id == 1 && self.disabled))
    }
}
include!("../../.blood/reference/tooltip.rs");
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut state = TooltipState::default();
    let delays = Delays {
        hover_warmup: Duration::from_millis(150),
        focus_warmup: Duration::from_millis(200),
        cooldown: Duration::from_millis(90),
    };
    for i in 0..8192u32 {
        let owners = Owners {
            tooltips: Tooltips {
                disabled: (i / 11) % 2 == 1,
                removed: i % 31 == 0,
            },
        };
        let pick = |n| {
            if n == 0 || (n == 1 && owners.tooltips.removed) {
                None
            } else {
                Some(n)
            }
        };
        let frame = Frame {
            hover_owner: pick((i / 9 % 3) as u8),
            focus_owner: pick((i / 13 % 3) as u8),
            moved: i % 7 == 0,
            dismiss: i % 19 == 0,
            pressed: i % 53 < 4,
        };
        let mut commands = Commands::default();
        step(
            &mut state,
            Duration::from_millis(i as u64 * 35),
            &owners,
            frame,
            &mut commands,
            &delays,
        );
        out.write_all(&[
            commands.hide,
            commands.show,
            state.shown().unwrap_or_default(),
        ])?;
    }
    out.flush()
}
