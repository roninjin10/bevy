use disqualified::ShortName;
use std::{collections::HashSet, io::Write};

type ComponentId = usize;
type World = [&'static str];

include!("../../.blood/reference/entity_query.rs");

fn main() -> std::io::Result<()> {
    let world = [
        "scene::Health", "scene::other::Health", "game::HPBar", "game::HpBar",
        "game::Wrap<probe::Inner>", "game::Wrap<u8>", "game::Tagged<u8, u32>",
        "game::Armor", "game::Bag<game::Wrap<probe::Inner>, (u8, u16)>",
        "item::速度", "quest::Slot<[u8; 8]>", "probe::Inner",
    ];
    let words = [
        "", "Health", "scene::Health", "other::health", "HPBar", "HpBar", "hpbar",
        "Wrap< Inner >", "Wrap", "Wrap<u8>", "Tagged", "game::Tagged<u8, u32>",
        "Bag<Wrap<Inner>, (u8, u16)>", "速度", "Slot<[u8;8]>", "Inner", "!", "Armor",
        "scene::other::HEALTH", "Tagged<U8,U32>", "NotAName", "game::Bag", "slot", "Wrap<>",
        "WRAP<probe::INNER>", "game::Wrap<u8>", "game::", "Bag<Wrap<>", "Tag<u8>>",
        "item::速度", "Tagged<u8, u32>", "ARMOR",
    ];
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    writeln!(out, "{}", world.join("\t"))?;
    for a in words {
        for b in words {
            for (left, right) in [("", ""), ("!", ""), ("", "!"), ("!", "!")] {
                let text = format!("{left}{a}\u{2003}{right}{b} {left}{a}");
                let result = match QueryComponents::parse(&world, &text) {
                    Ok(q) => format!("{:?}/{:?}", q.with, q.without),
                    Err(errors) => errors.join("|"),
                };
                writeln!(out, "{text}\t{result}")?;
            }
        }
    }
    out.flush()
}
