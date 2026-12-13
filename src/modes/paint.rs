//! Finger painting. Moving a pointer paints (no button needed), clicks splat,
//! and keys stamp pictures. Old paint slowly makes room for new.

use super::{ANIMALS, TREATS};
use crate::{
    Scene,
    art::{INK, block, flat, pick, rainbow, rnd},
    emoji::{self, Emoji},
    fx::{Jelly, Kit, PopIn},
    input::{Kind, Pointer, Smash, Who},
    sound::Play,
};
use bevy::prelude::*;
use std::collections::VecDeque;
use std::f32::consts::TAU;

/// Dabs on the canvas before the oldest start to go.
const MOST_DABS: usize = 2600;
const MOST_STAMPS: usize = 60;
/// Each new dab goes a hair above the last. After this many, everything moves
/// back down to make room.
const LAYERS: u32 = 40_000;
const STAMP_LAYERS: u32 = 10_000;
const STAMPS_Z: f32 = 45.0;
const LAYER: f32 = 0.001;
const STAMPS: [Emoji; 7] = [
    emoji::FLOWER,
    emoji::STAR,
    emoji::HEART,
    emoji::BUTTERFLY,
    emoji::SUNFLOWER,
    emoji::LADYBUG,
    emoji::BALLOON,
];

#[derive(Resource, Default)]
struct Canvas {
    dabs: VecDeque<Entity>,
    stamps: VecDeque<Entity>,
    /// Newer paint goes on top.
    layer: u32,
    stamp_layer: u32,
    /// How thick each player's brush is, and how far they have painted.
    brushes: Vec<(Who, f32, f32)>,
}

/// Old paint, shrinking away.
#[derive(Component)]
struct Drying(f32);

pub fn plugin(app: &mut App) {
    app.init_resource::<Canvas>()
        .add_systems(OnEnter(Scene::Paint), open)
        .add_systems(
            Update,
            (brush, stamp, tidy, restack, dry)
                .chain()
                .run_if(in_state(Scene::Paint)),
        );
}

fn open(mut kit: Kit, mut canvas: ResMut<Canvas>) {
    *canvas = Canvas::default();
    let scene = || DespawnOnExit(Scene::Paint);
    let half = kit.view.half;
    kit.commands.spawn((
        scene(),
        kit.art
            .backdrop(Color::srgb(0.99, 0.97, 0.92), Color::srgb(0.96, 0.93, 0.86)),
    ));
    // Crayons along the bottom, like a paint box.
    let size = Vec2::new(half.x * 2.0 / INK.len() as f32 - 14.0, 34.0);
    for (i, color) in INK.into_iter().enumerate() {
        let x = (i as f32 - (INK.len() as f32 - 1.0) / 2.0) * (size.x + 14.0);
        kit.commands.spawn((
            scene(),
            block(size, color),
            Transform::from_xyz(x, -half.y, 60.0),
        ));
    }
    // A rainbow to start with, so the idea is clear at once.
    for i in 0..90 {
        let t = i as f32 / 89.0;
        let at = Vec2::new((t * 2.0 - 1.0) * half.x * 0.7, (t * TAU).sin() * 150.0);
        dab(&mut kit, &mut canvas, at, 60.0, rainbow(t * 330.0));
    }
}

fn dab(kit: &mut Kit, canvas: &mut Canvas, at: Vec2, size: f32, color: Color) {
    canvas.layer += 1;
    let z = canvas.layer as f32 * LAYER;
    let id = kit
        .commands
        .spawn((
            DespawnOnExit(Scene::Paint),
            kit.art.shape(&kit.art.disc, size, color),
            Transform::from_translation(at.extend(z)),
        ))
        .id();
    canvas.dabs.push_back(id);
}

/// A player's current colour: their own starting point on the rainbow, moving
/// on as they paint.
fn paint_color(who: Who, painted: f32) -> Color {
    let Hsla { hue, .. } = Hsla::from(who.color());
    Color::hsl((hue + painted * 0.06).rem_euclid(360.0), 0.85, 0.56)
}

fn brush(mut kit: Kit, mut canvas: ResMut<Canvas>, pointers: Query<&Pointer>) {
    for p in pointers.iter().filter(|p| p.delta.length() > 0.5) {
        let i = canvas
            .brushes
            .iter()
            .position(|b| b.0 == p.who)
            .unwrap_or_else(|| {
                canvas.brushes.push((p.who, 62.0, 0.0));
                canvas.brushes.len() - 1
            });
        let length = p.delta.length();
        let (_, size, before) = canvas.brushes[i];
        canvas.brushes[i].2 += length;
        // Evenly spaced dabs read as one smooth stroke.
        let gap = size * 0.22;
        let first = (before / gap).floor() as i32 + 1;
        let last = ((before + length) / gap).floor() as i32;
        for n in first..=last.min(first + 40) {
            let along = (n as f32 * gap - before) / length;
            let at = p.pos - p.delta * (1.0 - along);
            dab(
                &mut kit,
                &mut canvas,
                at,
                size,
                paint_color(p.who, n as f32 * gap),
            );
            // A little music now and then.
            if n % 24 == 0 {
                let height = (at.y / kit.view.half.y + 1.0) * 6.0;
                kit.play(Play::Note(height as usize));
            }
        }
    }
}

fn stamp(mut kit: Kit, mut canvas: ResMut<Canvas>, mut smashes: MessageReader<Smash>) {
    for smash in smashes.read() {
        match smash.kind {
            // The pointer is already painting.
            Kind::Stick if smash.held => {}
            Kind::Key { .. } => {
                let size = rnd(130.0, 200.0);
                let picture = match rnd(0.0, 3.0) as u32 {
                    0 => pick(&ANIMALS).0,
                    1 => pick(&TREATS),
                    _ => pick(&STAMPS),
                };
                let sprite = if rnd(0.0, 1.0) < 0.06 {
                    kit.art.shape(&kit.art.rainbow, size * 1.6, Color::WHITE)
                } else {
                    kit.art.emoji(picture, size)
                };
                canvas.stamp_layer += 1;
                let z = STAMPS_Z + canvas.stamp_layer as f32 * LAYER;
                let at = smash.pos + Vec2::new(rnd(-50.0, 50.0), rnd(-50.0, 50.0));
                let id = kit
                    .commands
                    .spawn((
                        DespawnOnExit(Scene::Paint),
                        PopIn::default(),
                        Jelly::default(),
                        sprite,
                        Transform::from_translation(at.extend(z)).with_scale(flat(0.0)),
                    ))
                    .id();
                canvas.stamps.push_back(id);
                kit.play(Play::Pop);
                kit.play(Play::Note(
                    (smash.pos.x / kit.view.half.x * 5.0 + 6.0).max(0.0) as usize,
                ));
            }
            Kind::Click | Kind::Button | Kind::Wheel | Kind::Stick => {
                if smash.kind == Kind::Wheel
                    && let Some(b) = canvas.brushes.iter_mut().find(|b| b.0 == smash.who)
                {
                    let up = smash.dir.is_some_and(|d| d.y > 0);
                    b.1 = (b.1 * if up { 1.25 } else { 0.8 }).clamp(30.0, 150.0);
                }
                let color = rainbow(rnd(0.0, 360.0));
                splat(&mut kit, &mut canvas, smash.pos, color);
                kit.play(Play::Splash);
            }
        }
    }
}

/// A blob with droplets flung outwards.
fn splat(kit: &mut Kit, canvas: &mut Canvas, at: Vec2, color: Color) {
    for _ in 0..5 {
        let off = Vec2::new(rnd(-32.0, 32.0), rnd(-32.0, 32.0));
        dab(kit, canvas, at + off, rnd(90.0, 150.0), color);
    }
    for i in 0..14 {
        let dir = Vec2::from_angle(i as f32 / 14.0 * TAU + rnd(-0.2, 0.2));
        let far = rnd(80.0, 190.0);
        dab(
            kit,
            canvas,
            at + dir * far,
            rnd(58.0, 70.0) * (1.0 - far / 260.0),
            color,
        );
    }
    kit.burst(at, 8, 500.0, color);
}

/// Keeps the canvas fast, and never completely full.
fn tidy(mut kit: Kit, mut canvas: ResMut<Canvas>) {
    while canvas.dabs.len() > MOST_DABS {
        if let Some(old) = canvas.dabs.pop_front() {
            kit.commands.entity(old).insert(Drying(1.0));
        }
    }
    while canvas.stamps.len() > MOST_STAMPS {
        if let Some(old) = canvas.stamps.pop_front() {
            kit.commands
                .entity(old)
                .remove::<(PopIn, Jelly)>()
                .insert(Drying(1.0));
        }
    }
}

/// Puts everything back at the bottom of the pile, in the same order. The
/// renderer sorts a picture once, when it first appears, so this takes copies.
fn restack(
    mut commands: Commands,
    mut canvas: ResMut<Canvas>,
    pictures: Query<(&Sprite, &Transform)>,
) {
    let canvas = &mut *canvas;
    for (pile, layer, most, bottom) in [
        (&mut canvas.dabs, &mut canvas.layer, LAYERS, 0.0),
        (
            &mut canvas.stamps,
            &mut canvas.stamp_layer,
            STAMP_LAYERS,
            STAMPS_Z,
        ),
    ] {
        // Something spawned in this very frame can't be copied yet.
        if *layer < most || pile.iter().any(|e| !pictures.contains(*e)) {
            continue;
        }
        *layer = 0;
        for id in pile.iter_mut() {
            let Ok((sprite, at)) = pictures.get(*id) else {
                continue;
            };
            *layer += 1;
            let mut at = *at;
            at.translation.z = bottom + *layer as f32 * LAYER;
            at.scale = Vec3::ONE;
            let copy = (DespawnOnExit(Scene::Paint), sprite.clone(), at);
            commands.entity(*id).try_despawn();
            *id = commands.spawn(copy).id();
        }
    }
}

fn dry(mut kit: Kit, mut old: Query<(Entity, &mut Drying, &mut Transform)>) {
    for (entity, mut d, mut at) in &mut old {
        d.0 -= kit.dt() * 2.0;
        at.scale = flat(d.0.max(0.0));
        if d.0 <= 0.0 {
            kit.commands.entity(entity).try_despawn();
        }
    }
}
