//! Fireworks and glowing trails over a night sky. Pure cause and effect.

use crate::{
    MainCamera, Scene,
    art::{ease, pick, rainbow, rnd},
    emoji,
    fx::{Kit, Particle},
    input::{Pointer, Smash},
    sound::Play,
};
use bevy::{camera::Hdr, post_process::bloom::Bloom, prelude::*};
use std::f32::consts::TAU;

#[derive(Component)]
struct Twinkle(f32);

#[derive(Component)]
struct Rocket {
    target: Vec2,
    hue: f32,
}

#[derive(Clone, Copy)]
enum Shape {
    Ball,
    Ring,
    Heart,
    Star,
    Spiral,
}

#[derive(Resource, Default)]
struct Show {
    hue: f32,
    /// Time until the next firework if nobody does anything.
    idle: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Show>()
        .add_systems(OnEnter(Scene::Sparkles), open)
        .add_systems(
            OnExit(Scene::Sparkles),
            |mut commands: Commands, cam: Single<Entity, With<MainCamera>>| {
                commands.entity(*cam).remove::<(Hdr, Bloom)>();
            },
        )
        .add_systems(
            Update,
            (twinkle, launch, trails, fly)
                .chain()
                .run_if(in_state(Scene::Sparkles)),
        );
}

fn open(mut kit: Kit, camera: Single<Entity, With<MainCamera>>) {
    kit.commands.entity(*camera).insert((
        Hdr,
        Bloom {
            intensity: 0.22,
            ..Bloom::NATURAL
        },
    ));
    let scene = || DespawnOnExit(Scene::Sparkles);
    kit.commands.spawn((
        scene(),
        kit.art.backdrop(
            Color::srgb(0.015, 0.02, 0.09),
            Color::srgb(0.13, 0.07, 0.26),
        ),
    ));
    let half = kit.view.half;
    for _ in 0..110 {
        let color = Color::srgb(0.9, 0.92, 1.0);
        kit.commands.spawn((
            scene(),
            Twinkle(rnd(0.0, TAU)),
            kit.art.shape(&kit.art.dot, rnd(8.0, 24.0), color),
            Transform::from_xyz(rnd(-half.x, half.x), rnd(-half.y * 0.6, half.y), -90.0),
        ));
    }
    // A dark line of hills and trees along the bottom.
    let mut x = -half.x - 100.0;
    while x < half.x + 100.0 {
        let mut tree = kit
            .art
            .emoji(pick(&[emoji::PINE, emoji::TREE]), rnd(120.0, 230.0));
        tree.color = Color::srgb(0.10, 0.10, 0.24);
        let size = tree.custom_size.unwrap_or_default().y;
        kit.commands.spawn((
            scene(),
            tree,
            Transform::from_xyz(x, -half.y + size * 0.42, -50.0),
        ));
        x += rnd(70.0, 150.0);
    }
}

fn twinkle(time: Res<Time>, mut stars: Query<(&Twinkle, &mut Sprite)>) {
    for (t, mut sprite) in &mut stars {
        sprite
            .color
            .set_alpha(0.55 + 0.4 * (time.elapsed_secs() * 1.4 + t.0).sin());
    }
}

/// Brighter than white, so that it glows.
fn glow(hue: f32, strength: f32) -> Color {
    let c = rainbow(hue).to_linear();
    LinearRgba::rgb(c.red * strength, c.green * strength, c.blue * strength).into()
}

fn launch(mut kit: Kit, mut show: ResMut<Show>, mut smashes: MessageReader<Smash>) {
    show.hue += 12.0 * kit.dt();
    show.idle -= kit.dt();
    for smash in smashes.read() {
        show.idle = 3.0;
        show.hue += 47.0;
        let hue = show.hue;
        if smash.is_pointing() {
            explode(&mut kit, smash.pos, hue);
        } else {
            // An instant puff at the key's spot, and a rocket on its way.
            kit.burst(smash.pos, 8, 320.0, glow(hue, 1.6));
            rocket(&mut kit, smash.pos.max(Vec2::new(-9e9, -40.0)), hue);
            kit.play(Play::Note(
                (smash.pos.x / kit.view.half.x * 5.0 + 6.0).max(0.0) as usize,
            ));
        }
    }
    if show.idle <= 0.0 {
        show.idle = 1.6;
        show.hue += 70.0;
        let at = kit.spot();
        rocket(&mut kit, Vec2::new(at.x, at.y.abs()), show.hue);
    }
}

fn rocket(kit: &mut Kit, target: Vec2, hue: f32) {
    let from = Vec2::new(target.x * 0.8, -kit.view.half.y);
    kit.commands.spawn((
        DespawnOnExit(Scene::Sparkles),
        Rocket { target, hue },
        kit.art.shape(&kit.art.dot, 60.0, glow(hue, 4.0)),
        Transform::from_translation(from.extend(30.0)),
    ));
}

fn fly(mut kit: Kit, mut rockets: Query<(Entity, &Rocket, &mut Transform)>) {
    let dt = kit.dt();
    for (entity, rocket, mut at) in &mut rockets {
        let pos = at.translation.truncate();
        let pos = pos + (rocket.target - pos) * ease(5.5, dt);
        at.translation = pos.extend(30.0);
        let spark = kit
            .art
            .shape(&kit.art.dot, rnd(14.0, 34.0), glow(40.0, 1.5));
        kit.trail(
            pos,
            29.0,
            spark,
            Vec2::new(rnd(-40.0, 40.0), rnd(-120.0, -20.0)),
            0.5,
        );
        if pos.distance(rocket.target) < 30.0 {
            kit.commands.entity(entity).try_despawn();
            explode(&mut kit, pos, rocket.hue);
        }
    }
}

fn explode(kit: &mut Kit, pos: Vec2, hue: f32) {
    kit.play(Play::Firework);
    if rnd(0.0, 1.0) < 0.3 {
        kit.play(Play::Chime);
    }
    // Seen even if the sky is completely full.
    kit.ripple(pos, rainbow(hue));
    let shape = pick(&[
        Shape::Ball,
        Shape::Ball,
        Shape::Ring,
        Shape::Heart,
        Shape::Star,
        Shape::Spiral,
    ]);
    let n = 54;
    let size = rnd(480.0, 760.0);
    for i in 0..n {
        let t = i as f32 / n as f32 * TAU;
        let dir = match shape {
            Shape::Ball => Vec2::from_angle(t) * rnd(0.2, 1.0),
            Shape::Ring => Vec2::from_angle(t) * if i % 2 == 0 { 1.0 } else { 0.55 },
            Shape::Heart => {
                let y = 13.0 * t.cos()
                    - 5.0 * (2.0 * t).cos()
                    - 2.0 * (3.0 * t).cos()
                    - (4.0 * t).cos();
                Vec2::new(16.0 * t.sin().powi(3), y) / 15.0
            }
            Shape::Star => Vec2::from_angle(t + 0.31) * (0.62 + 0.38 * (t * 5.0).sin()),
            Shape::Spiral => Vec2::from_angle(t * 3.0) * (0.15 + 0.85 * i as f32 / n as f32),
        };
        let color = glow(hue + if i % 3 == 0 { 45.0 } else { 0.0 }, 2.4);
        let sprite = kit.art.shape(&kit.art.dot, rnd(26.0, 48.0), color);
        let particle = Particle {
            gravity: 130.0,
            drag: 2.2,
            ..Particle::new(dir * size, rnd(1.3, 1.9))
        };
        kit.particle_with(pos, 35.0, sprite, particle);
    }
}

fn trails(mut kit: Kit, show: Res<Show>, pointers: Query<&Pointer>) {
    for p in pointers.iter().filter(|p| p.delta.length() > 1.0) {
        let steps = (p.delta.length() / 14.0).ceil().min(14.0) as usize;
        for i in 0..steps {
            let at = p.pos - p.delta * (i as f32 / steps as f32);
            let hue = show.hue * 3.0 + p.who.index() as f32 * 90.0 + rnd(-25.0, 25.0);
            let sprite = kit.art.shape(&kit.art.dot, rnd(24.0, 70.0), glow(hue, 1.5));
            let drift = Vec2::new(rnd(-50.0, 50.0), rnd(-60.0, 30.0));
            kit.trail(at, 28.0, sprite, drift, rnd(0.7, 1.5));
        }
    }
}
