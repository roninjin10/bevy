use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{AssetPlugin, Assets, Handle};
use bevy_camera::{
    primitives::Aabb,
    visibility::{NoAutoAabb, NoFrustumCulling},
};
use bevy_ecs::prelude::*;
use std::collections::HashMap;

#[derive(Resource, Default)]
struct Observed(HashMap<Entity, u8>);

fn observe(mut flags: ResMut<Observed>, bounds: Query<(Entity, Ref<Aabb>)>) {
    flags.0.clear();
    for (id, aabb) in &bounds {
        flags.0.insert(
            id,
            (aabb.is_added() as u8) | ((aabb.is_changed() as u8) << 1),
        );
    }
}
use bevy_image::{Image, TextureAtlas, TextureAtlasLayout};
use bevy_math::{Rect, UVec2, Vec2};
use bevy_sprite::{Anchor, Sprite, SpritePlugin};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        AssetPlugin::default(),
        bevy_mesh::MeshPlugin,
        SpritePlugin,
    ));
    app.init_resource::<bevy_picking::backend::ray::RayMap>()
        .add_message::<bevy_picking::backend::PointerHits>();
    let mut images = Assets::<Image>::default();
    let mut image = Image::default_uninit();
    image.texture_descriptor.size.width = 96;
    image.texture_descriptor.size.height = 64;
    let handle = images.add(image);
    let sheet = app
        .world_mut()
        .resource_mut::<Assets<TextureAtlasLayout>>()
        .add(TextureAtlasLayout::from_grid(
            UVec2::new(12, 8),
            5,
            6,
            Some(UVec2::new(1, 3)),
            Some(UVec2::new(2, 1)),
        ));
    app.insert_resource(images);
    let mut ids = Vec::new();
    for i in 0..4096u32 {
        let image = if i & 1 == 0 {
            handle.clone()
        } else {
            Handle::default()
        };
        let mut sprite = if i & 2 == 0 {
            Sprite::from_image(image)
        } else {
            Sprite::from_atlas_image(
                image,
                TextureAtlas {
                    layout: sheet.clone(),
                    index: (i % 37) as usize,
                },
            )
        };
        if i & 4 != 0 {
            sprite.rect = Some(Rect::new(1., 2., 9., 7.));
        }
        if i & 8 != 0 {
            sprite.custom_size = Some(Vec2::new((i % 29) as f32, (i % 17) as f32));
        }
        sprite.flip_x = i & 16 != 0;
        sprite.flip_y = i & 32 != 0;
        let anchor = Anchor(Vec2::new(
            ((i / 64) % 5) as f32 * 0.25 - 0.5,
            ((i / 320) % 5) as f32 * 0.25 - 0.5,
        ));
        let point = Vec2::new((i % 19) as f32 - 9., (i % 13) as f32 - 6.);
        let result = sprite.compute_pixel_space_point(
            point,
            anchor,
            app.world().resource(),
            app.world().resource(),
        );
        out.write_all(&[result.is_ok() as u8])?;
        let p = result.unwrap_or_else(|p| p);
        for n in [p.x, p.y] {
            out.write_all(&n.to_le_bytes())?;
        }
        ids.push(app.world_mut().spawn((sprite, anchor)).id());
    }
    app.init_resource::<Observed>()
        .add_systems(bevy_app::Last, observe);
    for frame in 0..4 {
        if frame == 1 {
            app.world_mut()
                .resource_mut::<Assets<Image>>()
                .get_mut(&handle)
                .unwrap()
                .texture_descriptor
                .size
                .width = 48;
            for (i, &id) in ids.iter().enumerate() {
                let mut e = app.world_mut().entity_mut(id);
                match (i / 64) % 8 {
                    1 => {
                        e.insert(Anchor::TOP_RIGHT);
                    }
                    2 => {
                        e.get_mut::<Sprite>().unwrap().flip_x = true;
                    }
                    3 => {
                        e.remove::<Aabb>();
                    }
                    4..=7 => {
                        match (i / 64) % 8 {
                            4 => {
                                e.insert(NoAutoAabb);
                            }
                            5 => {
                                e.insert(NoFrustumCulling);
                            }
                            6 => {
                                e.remove::<Anchor>();
                            }
                            _ => {}
                        }
                        e.get_mut::<Sprite>().unwrap().custom_size = Some(Vec2::new(5., 11.));
                    }
                    _ => {}
                }
            }
        } else if frame == 2 {
            for (i, &id) in ids.iter().enumerate() {
                let mut e = app.world_mut().entity_mut(id);
                match (i / 64) % 8 {
                    4 => {
                        e.remove::<NoAutoAabb>();
                    }
                    5 => {
                        e.remove::<NoFrustumCulling>();
                    }
                    6 => {
                        e.insert(Anchor::CENTER);
                    }
                    _ => {}
                }
            }
        }
        app.update();
        let flags = app.world().resource::<Observed>();
        for &id in &ids {
            out.write_all(&[flags.0.get(&id).copied().unwrap_or_default()])?;
            if let Some(bounds) = app.world().get::<Aabb>(id) {
                out.write_all(&[1])?;
                for v in [
                    bounds.center.x,
                    bounds.center.y,
                    bounds.half_extents.x,
                    bounds.half_extents.y,
                ] {
                    out.write_all(&v.to_le_bytes())?;
                }
            } else {
                out.write_all(&[0])?;
            }
        }
    }
    out.flush()
}
