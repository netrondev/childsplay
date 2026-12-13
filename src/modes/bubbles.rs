//! Bubble popping. Touching a bubble with the pointer pops it; no click
//! needed. Keys pop the bubble nearest to their place on the keyboard, or blow
//! a new one if that part of the screen is empty.

use super::ANIMALS;
use crate::{
    Scene,
    art::{PALETTE, flat, pick, rnd},
    emoji,
    fx::{Kit, Particle, PopIn},
    input::{Pointer, Smash},
    sound::Play,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

const PARTY_EVERY: u32 = 20;

#[derive(Component)]
struct Bubble {
    radius: f32,
    rise: f32,
    phase: f32,
    color: Color,
    inside: Option<(emoji::Emoji, &'static str)>,
}

#[derive(Component)]
struct Drift(f32);

#[derive(Resource, Default)]
struct Popped {
    count: u32,
    next: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Popped>()
        .add_systems(OnEnter(Scene::Bubbles), open)
        .add_systems(
            Update,
            (blow, float, drift_clouds, pop)
                .chain()
                .run_if(in_state(Scene::Bubbles)),
        );
}

fn open(mut kit: Kit, mut popped: ResMut<Popped>) {
    *popped = Popped::default();
    let scene = DespawnOnExit(Scene::Bubbles);
    let half = kit.view.half;
    kit.commands.spawn((
        scene,
        kit.art
            .backdrop(Color::srgb(0.22, 0.58, 0.95), Color::srgb(0.75, 0.93, 1.0)),
    ));
    let scene = DespawnOnExit(Scene::Bubbles);
    kit.commands.spawn((
        scene,
        kit.art.emoji(emoji::SUN, 230.0),
        Transform::from_xyz(half.x - 190.0, half.y - 170.0, -90.0),
    ));
    for i in 0..7 {
        let size = rnd(240.0, 420.0);
        kit.commands.spawn((
            DespawnOnExit(Scene::Bubbles),
            Drift(rnd(12.0, 30.0)),
            kit.art.emoji(emoji::CLOUD, size),
            Transform::from_xyz(
                (i as f32 / 6.0 * 2.0 - 1.0) * half.x,
                rnd(-half.y * 0.2, half.y * 0.85),
                -80.0 + i as f32,
            ),
        ));
    }
    // Start with plenty to pop.
    for _ in 0..12 {
        let at = kit.spot();
        spawn(&mut kit, at);
    }
}

fn spawn(kit: &mut Kit, at: Vec2) {
    let radius = rnd(65.0, 135.0);
    let color = pick(&PALETTE);
    let inside = (rnd(0.0, 1.0) < 0.55).then(|| pick(&ANIMALS));
    let mut bubble = kit.commands.spawn((
        DespawnOnExit(Scene::Bubbles),
        Bubble {
            radius,
            rise: rnd(60.0, 130.0),
            phase: rnd(0.0, TAU),
            color,
            inside,
        },
        PopIn::default(),
        kit.art.shape(
            &kit.art.bubble,
            radius * 2.0,
            color.mix(&Color::WHITE, 0.25),
        ),
        Transform::from_translation(at.extend(rnd(0.0, 9.0))).with_scale(flat(0.0)),
    ));
    if let Some((picture, _)) = inside {
        let picture = kit.art.emoji(picture, radius * 1.1);
        bubble.with_child((picture, Transform::from_xyz(0.0, 0.0, -0.005)));
    }
}

fn blow(mut kit: Kit, mut popped: ResMut<Popped>, bubbles: Query<(), With<Bubble>>) {
    popped.next -= kit.dt();
    if popped.next <= 0.0 && bubbles.iter().count() < 24 {
        popped.next = 0.4;
        let half = kit.view.half;
        let at = Vec2::new(rnd(-half.x + 120.0, half.x - 120.0), -half.y - 150.0);
        spawn(&mut kit, at);
    }
}

fn float(kit: Kit, mut bubbles: Query<(&mut Bubble, &mut Transform)>) {
    let (dt, half) = (kit.dt(), kit.view.half);
    for (mut b, mut at) in &mut bubbles {
        b.phase += dt;
        at.translation.y += b.rise * dt;
        at.translation.x += (b.phase * 1.7).sin() * 45.0 * dt;
        at.rotation = Quat::from_rotation_z((b.phase * 1.3).sin() * 0.12);
        if at.translation.y > half.y + b.radius + 20.0 {
            at.translation.y = -half.y - b.radius - 20.0;
        }
    }
}

fn drift_clouds(kit: Kit, mut clouds: Query<(&Drift, &mut Transform)>) {
    let edge = kit.view.half.x + 250.0;
    for (speed, mut at) in &mut clouds {
        at.translation.x += speed.0 * kit.dt();
        if at.translation.x > edge {
            at.translation.x = -edge;
        }
    }
}

fn pop(
    mut kit: Kit,
    mut smashes: MessageReader<Smash>,
    pointers: Query<&Pointer>,
    mut popped: ResMut<Popped>,
    bubbles: Query<(Entity, &Bubble, &Transform)>,
) {
    let mut gone: Vec<Entity> = Vec::new();
    for p in pointers.iter().filter(|p| p.is_active()) {
        let touched = bubbles
            .iter()
            .filter(|(_, b, at)| at.translation.truncate().distance(p.pos) < b.radius)
            .map(|(e, ..)| e);
        gone.extend(touched);
    }
    for smash in smashes.read().filter(|s| !s.is_stick()) {
        let near = bubbles
            .iter()
            .filter(|(e, ..)| !gone.contains(e))
            .map(|(e, b, at)| (e, at.translation.truncate().distance(smash.pos) - b.radius))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .filter(|(_, distance)| *distance < 130.0);
        match near {
            Some((e, _)) => gone.push(e),
            None => {
                spawn(&mut kit, smash.pos);
                kit.ripple(smash.pos, Color::WHITE);
                kit.play(Play::Note(popped.count as usize % 10 + 2));
            }
        }
    }
    gone.sort();
    gone.dedup();

    for (entity, bubble, at) in gone.iter().filter_map(|e| bubbles.get(*e).ok()) {
        let pos = at.translation.truncate();
        kit.commands.entity(entity).try_despawn();
        kit.burst(
            pos,
            12,
            bubble.radius * 5.0,
            bubble.color.mix(&Color::WHITE, 0.4),
        );
        kit.ripple(pos, Color::WHITE);
        kit.play(Play::Pop);
        kit.play(Play::Note(popped.count as usize % 10 + 2));
        if let Some((picture, hello)) = bubble.inside {
            let sprite = kit.art.emoji(picture, bubble.radius * 1.3);
            let hop = Particle {
                gravity: 900.0,
                spin: rnd(-0.45, 0.45),
                ..Particle::new(Vec2::new(rnd(-160.0, 160.0), 520.0), 2.2)
            };
            kit.particle_with(pos, 42.0, sprite, hop);
            if popped.count.is_multiple_of(3) {
                kit.play(Play::Say(hello));
            }
        }
        popped.count += 1;
        if popped.count.is_multiple_of(PARTY_EVERY) {
            let x = kit.view.half.x * 0.5;
            for x in [-x, 0.0, x] {
                kit.confetti(Vec2::new(x, -150.0), 30, &[emoji::STAR, emoji::HEART]);
            }
            kit.play(Play::Tada);
            kit.play(Play::Say("hooray"));
        }
    }
}
