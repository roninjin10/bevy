use bevy_app::App;
use bevy_asset::{Assets, RenderAssetUsages};
use bevy_camera::{
    visibility::{RenderLayers, ViewVisibility},
    Camera, CameraProjection, OrthographicProjection, Projection, RenderTarget, RenderTargetInfo,
};
use bevy_ecs::prelude::*;
use bevy_image::{Image, TextureAtlasLayout};
use bevy_math::{UVec2, Vec2, Vec3};
use bevy_picking::{
    backend::{HitData, PointerHits},
    hover::{
        generate_hovermap, update_interactions, update_is_directly_hovered, update_is_hovered,
        DirectlyHovered, HoverMap, Hovered, PickingInteraction, PointerCaptureMap,
        PreviousHoverMap,
    },
    pointer::{Location, PointerAction, PointerId, PointerInput},
    pointer::{PointerButton, PointerInteraction},
    Pickable, PickingPlugin, PickingSystems,
};
use bevy_sprite::{
    Sprite, SpritePickingCamera, SpritePickingMode, SpritePickingPlugin, SpritePickingSettings,
};
use bevy_transform::components::{GlobalTransform, Transform};
use bevy_window::PrimaryWindow;
use std::io::{self, Write};
use wgpu_types::{Extent3d, TextureDimension, TextureFormat};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut app = App::new();
    app.init_resource::<Assets<Image>>()
        .init_resource::<Assets<TextureAtlasLayout>>()
        .add_plugins((PickingPlugin, SpritePickingPlugin))
        .init_resource::<HoverMap>()
        .init_resource::<PreviousHoverMap>()
        .init_resource::<PointerCaptureMap>()
        .add_systems(
            bevy_app::PreUpdate,
            (
                generate_hovermap,
                update_interactions,
                (update_is_hovered, update_is_directly_hovered),
            )
                .chain()
                .in_set(PickingSystems::Hover),
        );
    let w = app.world_mut();
    let window = w.spawn(PrimaryWindow).id();
    let pointer = w.spawn(PointerId::Mouse).id();
    let target = RenderTarget::default();
    let normalized = target.normalize(Some(window)).unwrap();
    let mut p = OrthographicProjection {
        near: 0.,
        far: 32.,
        ..OrthographicProjection::default_2d()
    };
    p.update(24., 24.);
    let mut c = Camera {
        order: 5,
        ..Default::default()
    };
    c.computed.target_info = Some(RenderTargetInfo {
        physical_size: UVec2::splat(24),
        scale_factor: 1.,
    });
    c.computed.clip_from_view = p.get_clip_from_view();
    let camera = w
        .spawn((
            c,
            Projection::Orthographic(p),
            target,
            GlobalTransform::from_xyz(0., 0., 12.),
        ))
        .id();
    let bytes = (0..16u8).flat_map(|i| [40, 50, 60, (i % 4) * 80]).collect();
    let img = Image::new(
        Extent3d {
            width: 4,
            height: 4,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    );
    let handle = w.resource_mut::<Assets<Image>>().add(img);
    let mut ids = vec![window];
    for (index, z) in [0., 2., 5., 4., 8., 7., -21., 14.].into_iter().enumerate() {
        let mut sprite = if index == 2 || index == 3 {
            Sprite::from_image(handle.clone())
        } else {
            Sprite::default()
        };
        sprite.custom_size = Some(Vec2::splat([26., 10., 12., 8., 14., 16., 32., 32.][index]));
        sprite.flip_x = index == 2;
        let transform =
            Transform::from_xyz((index % 3) as f32 - 1., 0., z).with_scale(if index == 2 {
                Vec3::new(1.5, 0.5, 2.)
            } else {
                Vec3::ONE
            });
        let mut e = w.spawn((
            sprite,
            GlobalTransform::from(transform),
            if index == 4 {
                ViewVisibility::HIDDEN
            } else {
                ViewVisibility::VISIBLE
            },
            Pickable {
                should_block_lower: index != 2 && index != 5,
                ..Default::default()
            },
        ));
        if index == 3 {
            e.insert(SpritePickingMode::BoundingBox);
        }
        if index == 5 {
            e.insert(RenderLayers::layer(1));
        }
        ids.push(e.id());
    }
    for &id in &ids {
        w.entity_mut(id)
            .insert((Hovered(false), DirectlyHovered(false)));
    }
    w.entity_mut(ids[1]).add_children(&ids[2..]);
    for i in 0..4096u32 {
        let x = (i % 32) as f32 - 3.5;
        let y = (i / 32 % 32) as f32 - 3.5;
        if i % 1024 == 0 {
            let w = app.world_mut();
            let mut settings = w.resource_mut::<SpritePickingSettings>();
            settings.picking_mode = if i == 1024 {
                SpritePickingMode::AlphaThreshold(0.7)
            } else {
                SpritePickingMode::AlphaThreshold(0.1)
            };
            settings.require_markers = i >= 2048;
            if i == 3072 {
                w.entity_mut(camera)
                    .insert((SpritePickingCamera, RenderLayers::from_layers(&[0, 1])));
            }
        }
        let location = Location {
            target: normalized.clone(),
            position: Vec2::new(x, y),
        };
        if i % 256 == 7 {
            app.world_mut().resource_mut::<PointerCaptureMap>().capture(
                PointerId::Mouse,
                ids[5],
                HitData::new(camera, 1., None, None),
            );
        }
        let action = match i % 256 {
            5 => Some(PointerAction::Press(PointerButton::Primary)),
            67 => Some(PointerAction::Release(PointerButton::Primary)),
            133 => Some(PointerAction::Cancel),
            _ => None,
        };
        if let Some(action) = action {
            app.world_mut().write_message(PointerInput::new(
                PointerId::Mouse,
                location.clone(),
                action,
            ));
        }
        app.world_mut().write_message(PointerInput::new(
            PointerId::Mouse,
            location,
            PointerAction::Move { delta: Vec2::ZERO },
        ));
        app.update();
        let mut batches: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<PointerHits>>()
            .drain()
            .collect();
        batches.sort_by(|a, b| a.order.total_cmp(&b.order));
        out.write_all(&[batches.len() as u8])?;
        for batch in batches {
            assert_eq!(batch.pointer, PointerId::Mouse);
            out.write_all(&batch.order.to_le_bytes())?;
            out.write_all(&[batch.picks.len() as u8])?;
            for (id, hit) in batch.picks {
                assert_eq!(hit.camera, camera);
                out.write_all(&[ids.iter().position(|&x| x == id).unwrap() as u8])?;
                out.write_all(&hit.depth.to_le_bytes())?;
                for value in hit.position.unwrap().to_array() {
                    out.write_all(&value.to_le_bytes())?;
                }
                out.write_all(&[hit.normal.is_some() as u8])?;
                if let Some(n) = hit.normal {
                    for value in n.to_array() {
                        out.write_all(&value.to_le_bytes())?;
                    }
                }
            }
        }
        let w = app.world();
        let nearest = w
            .get::<PointerInteraction>(pointer)
            .unwrap()
            .get_nearest_hit();
        out.write_all(&[nearest
            .map(|(id, _)| ids.iter().position(|x| x == id).unwrap() as u8)
            .unwrap_or(255)])?;
        for &id in &ids {
            let mut flags = w
                .get::<PickingInteraction>(id)
                .map(|v| *v as u8)
                .unwrap_or(3);
            if w.get::<Hovered>(id).unwrap().get() {
                flags |= 4;
            }
            if w.get::<DirectlyHovered>(id).unwrap().get() {
                flags |= 8;
            }
            if w.resource::<PreviousHoverMap>()
                .get(&PointerId::Mouse)
                .is_some_and(|map| map.contains_key(&id))
            {
                flags |= 16;
            }
            out.write_all(&[flags])?;
        }
    }
    out.flush()
}
