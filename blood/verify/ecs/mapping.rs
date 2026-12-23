use bevy_ecs::{
    entity::{EntityHashMap, EntityMapper, MapEntities, SceneEntityMapper},
    prelude::*,
};

#[derive(MapEntities)]
struct Links {
    #[entities]
    first: Entity,
    #[entities]
    others: Vec<Option<Entity>>,
    external: Entity,
}

fn main() {
    let mut w = World::new();
    let mut table = EntityHashMap::default();
    let known = Entity::from_raw_u32(1000).unwrap();
    let root = w.spawn_empty().id();
    let id = |x| Entity::from_raw_u32(x).unwrap();
    for i in 0..512 {
        let src = id(1001 + i);
        let other = id(1001 + i / 2);
        let mut links = Links {
            first: src,
            others: vec![Some(other), None, Some(known), Some(src)],
            external: known,
        };
        if i % 7 == 0 {
            table.set_mapped(src, root);
        }
        table.set_mapped(known, root);
        SceneEntityMapper::world_scope(&mut table, &mut w, |world, mapper| {
            links.map_entities(mapper);
            if i % 5 == 0 {
                mapper.set_mapped(src, world.spawn_empty().id());
            }
        });
        let probe = w.spawn_empty().id();
        let next = table.get_mapped(src);
        assert_eq!(links.others[3], Some(links.first));
        assert!(links.others[1].is_none());
        println!(
            "{} {} {} {} {} {} {} {} {}",
            links.first.to_bits(),
            links.others[0].unwrap().to_bits(),
            links.others[2].unwrap().to_bits(),
            links.external.to_bits(),
            next.to_bits(),
            w.entities().contains(links.first),
            w.entities().contains(next),
            probe.to_bits(),
            table.len()
        );
        w.despawn(probe);
    }
}
