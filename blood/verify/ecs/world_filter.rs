use bevy_world_serialization::WorldFilter;
use std::any::TypeId;

fn main() {
    let ids = [
        TypeId::of::<u32>(),
        TypeId::of::<Vec<i32>>(),
        TypeId::of::<Vec<u32>>(),
    ];
    for mut f in [
        WorldFilter::default(),
        WorldFilter::allow_all(),
        WorldFilter::deny_all(),
    ] {
        let mut seed = 29_u32;
        for i in 0..1024 {
            if i > 0 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let id = ids[(seed % 3) as usize];
                f = if seed >> 31 == 0 {
                    f.allow_by_id(id)
                } else {
                    f.deny_by_id(id)
                };
            }
            let mut allowed = 0;
            let mut listed = 0;
            for (index, id) in ids.iter().enumerate() {
                if f.is_allowed_by_id(*id) {
                    allowed |= 1 << index;
                }
                if f.iter().any(|key| key == id) {
                    listed |= 1 << index;
                }
            }
            println!("{} {} {}", f.len(), allowed, listed);
        }
    }
}
