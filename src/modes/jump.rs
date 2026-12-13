//! A side-scrolling run. The world rolls by on its own; any button jumps, and
//! jumps again in mid-air. Collect treats, bounce on mushrooms, land on clouds.
//! There are no holes, no baddies and no way to lose.

use super::TREATS;
use crate::{
    Scene,
    art::{WIDE, block, ease, pick, rnd},
    emoji::{self, Emoji},
    fx::{Kit, PopIn},
    input::{Avatar, Lean, Pointer, Smash, Who},
    sound::Play,
};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

const SPEED: f32 = 250.0;
const GROUND: f32 = -330.0;
const GRAVITY: f32 = 2300.0;
const JUMP: f32 = 1020.0;
const AIR_JUMPS: u32 = 3;
const RUNNERS: [Emoji; 6] = [
    emoji::RABBIT,
    emoji::UNICORN,
    emoji::DINOSAUR,
    emoji::FOX,
    emoji::PENGUIN,
    emoji::CHICK,
];
/// Half the height of a runner.
const FEET: f32 = 70.0;
/// The highest anyone's feet can go.
const CEILING: f32 = 375.0;
const PARTY_EVERY: u32 = 15;

#[derive(Component)]
struct Runner {
    who: Who,
    vy: f32,
    jumps: u32,
    grounded: bool,
    spin: f32,
    /// 1 when squashed flat, springing back to 0.
    squash: f32,
}

/// Scenery that slides left; distant things slide slower. Wraps around.
#[derive(Component)]
struct Scenery(f32);

#[derive(Component, Clone, Copy, PartialEq)]
enum Thing {
    Treat,
    Cloud,
    Mushroom,
    Snail,
}

#[derive(Resource, Default)]
struct Course {
    next: f32,
    treats: u32,
}

#[derive(Component)]
struct Counter;

pub fn plugin(app: &mut App) {
    app.init_resource::<Course>()
        .add_systems(OnEnter(Scene::Jump), open)
        .add_systems(
            Update,
            (build, scroll, steer, run, touch)
                .chain()
                .run_if(in_state(Scene::Jump)),
        );
}

fn open(mut kit: Kit, mut course: ResMut<Course>) {
    *course = Course::default();
    let scene = || DespawnOnExit(Scene::Jump);
    let half = kit.view.half;
    kit.commands.spawn((
        scene(),
        kit.art
            .backdrop(Color::srgb(0.36, 0.72, 0.98), Color::srgb(0.88, 0.96, 1.0)),
    ));
    // The picture is one half of a rainbow; mirror it for the other.
    for right in [false, true] {
        let mut arc = kit.art.emoji(emoji::RAINBOW, 560.0);
        arc.flip_x = right;
        let side = if right { 1.0 } else { -1.0 };
        kit.commands.spawn((
            scene(),
            arc,
            Transform::from_xyz(half.x * 0.22 + side * 242.0, -20.0, -95.0),
        ));
    }
    kit.commands.spawn((
        scene(),
        kit.art.emoji(emoji::SUN, 210.0),
        Transform::from_xyz(-half.x + 190.0, half.y - 160.0, -94.0),
    ));
    let span = half.x * 2.0 + 700.0;
    for i in 0..6 {
        let x = -half.x - 350.0 + span * i as f32 / 6.0;
        let hill = kit
            .art
            .shape(&kit.art.disc, 900.0, Color::srgb(0.62, 0.86, 0.58));
        kit.commands.spawn((
            scene(),
            Scenery(0.25),
            hill,
            Transform::from_xyz(x, GROUND - 250.0 + rnd(-60.0, 60.0), -80.0),
        ));
        kit.commands.spawn((
            scene(),
            Scenery(0.12),
            kit.art.emoji(emoji::CLOUD, rnd(160.0, 260.0)),
            Transform::from_xyz(x + rnd(-80.0, 80.0), rnd(260.0, 440.0), -90.0),
        ));
        let size = rnd(230.0, 340.0);
        kit.commands.spawn((
            scene(),
            Scenery(0.55),
            kit.art.emoji(pick(&[emoji::TREE, emoji::PINE]), size),
            Transform::from_xyz(x + rnd(-90.0, 90.0), GROUND + size * 0.45, -70.0),
        ));
    }
    let earth = Vec2::new(WIDE, 540.0 + GROUND);
    kit.commands.spawn((
        scene(),
        block(earth, Color::srgb(0.72, 0.50, 0.30)),
        Transform::from_xyz(0.0, -540.0, -60.0),
    ));
    kit.commands.spawn((
        scene(),
        block(Vec2::new(WIDE, 56.0), Color::srgb(0.42, 0.78, 0.32)),
        Transform::from_xyz(0.0, GROUND - 56.0, -59.0),
    ));
    // Pebbles and flowers make the speed visible.
    for i in 0..22 {
        let x = -half.x - 350.0 + span * i as f32 / 22.0;
        let mut pebble = kit.art.shape(
            &kit.art.disc,
            rnd(24.0, 54.0),
            Color::srgb(0.62, 0.42, 0.24),
        );
        pebble.custom_size = pebble.custom_size.map(|s| s * Vec2::new(1.4, 0.8));
        kit.commands.spawn((
            scene(),
            Scenery(1.0),
            pebble,
            Transform::from_xyz(x, rnd(-510.0, GROUND - 85.0), -58.0),
        ));
        kit.commands.spawn((
            scene(),
            Scenery(1.0),
            kit.art.emoji(
                pick(&[emoji::TULIP, emoji::SUNFLOWER, emoji::FLOWER]),
                rnd(44.0, 70.0),
            ),
            Transform::from_xyz(x + rnd(0.0, 50.0), GROUND + 8.0, -57.0),
        ));
    }
    kit.commands.spawn((
        scene(),
        Transform::from_xyz(0.0, half.y - 80.0, 50.0),
        Visibility::default(),
        children![
            (
                kit.art.emoji(emoji::STAR, 90.0),
                Transform::from_xyz(-60.0, 0.0, 0.0)
            ),
            (
                Counter,
                kit.art.text("0", 80.0, Color::WHITE),
                Transform::from_xyz(50.0, 0.0, 0.0)
            ),
        ],
    ));
    add_runner(&mut kit, Who::Keys);
}

/// Each player's usual place on the screen.
fn home(kit: &Kit, who: Who) -> f32 {
    [-0.35, -0.05, -0.65, 0.2, 0.45, -0.85][who.index() % 6] * kit.view.half.x
}

fn add_runner(kit: &mut Kit, who: Who) {
    let x = home(kit, who);
    let mut body = kit
        .art
        .emoji(RUNNERS[who.index() % RUNNERS.len()], FEET * 2.0 + 20.0);
    body.flip_x = true;
    kit.commands.spawn((
        DespawnOnExit(Scene::Jump),
        Avatar(who),
        Runner {
            who,
            vy: 0.0,
            jumps: 0,
            grounded: false,
            spin: 0.0,
            squash: 0.0,
        },
        Transform::from_xyz(x, 560.0, 20.0 + who.index() as f32 * 0.1),
        Visibility::default(),
        children![
            (
                kit.art
                    .shape(&kit.art.dot, 240.0, who.color().with_alpha(0.6)),
                Transform::from_xyz(0.0, 0.0, -0.05)
            ),
            (body, PopIn::default()),
        ],
    ));
}

/// Lays out new things just beyond the right edge.
fn build(mut kit: Kit, mut course: ResMut<Course>) {
    course.next -= SPEED * kit.dt();
    if course.next > 0.0 {
        return;
    }
    let x = kit.view.half.x + 250.0;
    let mut put = |thing: Thing, picture: Emoji, size: f32, at: Vec2, z: f32| {
        let sprite = kit.art.emoji(picture, size);
        kit.commands.spawn((
            DespawnOnExit(Scene::Jump),
            thing,
            sprite,
            Transform::from_translation(at.extend(z)),
        ));
    };
    let roll = rnd(0.0, 1.0);
    if roll < 0.30 {
        // An arc of treats, shaped like a jump.
        let treat = pick(&TREATS);
        for i in 0..5 {
            let lift = (i as f32 / 4.0 * PI).sin() * 210.0;
            let at = Vec2::new(x + i as f32 * 115.0, GROUND + 110.0 + lift);
            put(Thing::Treat, treat, 95.0, at, 5.0);
        }
        course.next = 800.0;
    } else if roll < 0.60 {
        // A cloud with something nice on top.
        let y = GROUND + rnd(210.0, 330.0);
        put(Thing::Cloud, emoji::CLOUD, 340.0, Vec2::new(x, y), 3.0);
        let treat = pick(&TREATS);
        for i in [-1.0, 0.0, 1.0] {
            put(
                Thing::Treat,
                treat,
                90.0,
                Vec2::new(x + i * 95.0, y + 150.0),
                5.0,
            );
        }
        course.next = 620.0;
    } else if roll < 0.85 {
        // A mushroom, with treats high above it.
        put(
            Thing::Mushroom,
            emoji::MUSHROOM,
            170.0,
            Vec2::new(x, GROUND + 72.0),
            6.0,
        );
        for i in 0..3 {
            let at = Vec2::new(
                x + 70.0 + i as f32 * 110.0,
                GROUND + 480.0 + i as f32 * 45.0,
            );
            put(Thing::Treat, emoji::GLOW_STAR, 100.0, at, 5.0);
        }
        course.next = 680.0;
    } else {
        put(
            Thing::Snail,
            emoji::SNAIL,
            120.0,
            Vec2::new(x, GROUND + 52.0),
            6.0,
        );
        course.next = 480.0;
    }
}

fn scroll(
    mut kit: Kit,
    mut scenery: Query<(&Scenery, &mut Transform), Without<Thing>>,
    mut things: Query<(Entity, &Thing, &mut Transform)>,
) {
    let step = SPEED * kit.dt();
    let now = kit.time.elapsed_secs();
    let edge = kit.view.half.x + 350.0;
    for (depth, mut at) in &mut scenery {
        at.translation.x -= step * depth.0;
        if at.translation.x < -edge {
            at.translation.x += 2.0 * edge;
        }
    }
    for (entity, thing, mut at) in &mut things {
        at.translation.x -= step * if *thing == Thing::Snail { 1.15 } else { 1.0 };
        if *thing == Thing::Treat {
            at.rotation = Quat::from_rotation_z((now * 3.0 + at.translation.x * 0.01).sin() * 0.2);
        }
        if at.translation.x < -edge {
            kit.commands.entity(entity).try_despawn();
        }
    }
}

fn steer(
    mut kit: Kit,
    mut smashes: MessageReader<Smash>,
    mut runners: Query<(&mut Runner, &Transform)>,
) {
    // Two presses in one frame must not bring two animals.
    let mut joined = Vec::new();
    for smash in smashes.read() {
        let Some((mut r, at)) = runners.iter_mut().find(|(r, _)| r.who == smash.who) else {
            if !joined.contains(&smash.who) {
                joined.push(smash.who);
                add_runner(&mut kit, smash.who);
            }
            kit.play(Play::Chime);
            continue;
        };
        let feet = at.translation.truncate() - Vec2::Y * FEET;
        match smash.dir {
            // Sideways steers (see `run`), with a puff of dust.
            Some(IVec2::X | IVec2::NEG_X) => {
                kit.burst(feet, 4, 180.0, Color::WHITE);
                kit.play(Play::Drum(3));
                continue;
            }
            // Down is a big squash, or a belly flop from the air.
            Some(IVec2::NEG_Y) => {
                if !r.grounded {
                    r.vy = -1900.0;
                }
                r.squash = 1.0;
                kit.burst(feet, 8, 300.0, smash.who.color());
                kit.play(Play::Boing);
                continue;
            }
            _ => {}
        }
        if r.grounded || r.jumps < AIR_JUMPS {
            r.jumps += 1;
            r.vy = JUMP * if r.grounded { 1.0 } else { 0.8 };
            if !r.grounded {
                r.spin = 1.0;
            }
            r.grounded = false;
            kit.play(Play::Note(4 + r.jumps as usize * 2));
            kit.burst(feet, 6, 220.0, Color::WHITE);
        } else {
            // Out of jumps: still sparkle, so every press does something.
            kit.burst(at.translation.truncate(), 6, 420.0, smash.who.color());
            kit.play(Play::Drum(2));
        }
    }
}

fn run(
    kit: Kit,
    lean: Res<Lean>,
    pointers: Query<&Pointer>,
    mut runners: Query<(&mut Runner, &mut Transform), Without<Thing>>,
    clouds: Query<(&Thing, &Transform)>,
) {
    let dt = kit.dt();
    let now = kit.time.elapsed_secs();
    for (mut r, mut at) in &mut runners {
        let push = match r.who {
            // The mouse player's animal runs after the pointer.
            Who::Mouse => pointers
                .iter()
                .find(|p| p.who == Who::Mouse && p.is_active())
                .map_or(0.0, |p| {
                    ((p.pos.x - at.translation.x) / 150.0).clamp(-1.0, 1.0)
                }),
            who => lean.of(who),
        };
        let edge = kit.view.half.x - 90.0;
        let x = at.translation.x + push * 620.0 * dt;
        // Left alone, everyone drifts back to their place.
        let drift = if push == 0.0 {
            (home(&kit, r.who) - x) * ease(0.6, dt)
        } else {
            0.0
        };
        at.translation.x = (x + drift).clamp(-edge, edge);

        let feet = at.translation.y - FEET;
        r.vy -= GRAVITY * dt;
        let next = feet + r.vy * dt;
        // Clouds only catch you on the way down.
        let floor = clouds
            .iter()
            .filter(|(t, c)| {
                **t == Thing::Cloud && (c.translation.x - at.translation.x).abs() < 170.0
            })
            .map(|(_, c)| c.translation.y + 62.0)
            .filter(|top| r.vy <= 0.0 && feet >= top - 6.0)
            .fold(GROUND, f32::max);
        r.grounded = next <= floor;
        let feet = if r.grounded {
            (r.vy, r.jumps, r.spin) = (0.0, 0, 0.0);
            floor
        } else {
            // Nobody jumps out of sight.
            if next > CEILING {
                r.vy = r.vy.min(0.0);
            }
            next.min(CEILING)
        };
        at.translation.y = feet + FEET;

        // A bouncy trot on the ground, a somersault for mid-air jumps.
        let trot = (now * 11.0 + r.who.index() as f32).sin();
        if r.grounded {
            at.rotation = Quat::from_rotation_z(trot * 0.09);
            at.scale = Vec3::new(1.0 + trot * 0.04, 1.0 - trot * 0.04, 1.0);
        } else {
            r.spin = (r.spin - dt * 2.0).max(0.0);
            at.rotation = Quat::from_rotation_z(-r.spin * TAU + 0.12);
            let stretch = (r.vy / 5000.0).clamp(-0.15, 0.2);
            at.scale = Vec3::new(1.0 - stretch, 1.0 + stretch, 1.0);
        }
        r.squash *= 1.0 - ease(6.0, dt);
        at.scale *= Vec3::new(1.0 + 0.5 * r.squash, 1.0 - 0.45 * r.squash, 1.0);
    }
}

fn touch(
    mut kit: Kit,
    mut course: ResMut<Course>,
    mut runners: Query<(&mut Runner, &Transform)>,
    things: Query<(Entity, &Thing, &Transform, &Sprite)>,
    mut counter: Query<&mut Text2d, With<Counter>>,
) {
    let mut taken = Vec::new();
    for (mut r, at) in &mut runners {
        let pos = at.translation.truncate();
        for (entity, thing, other, sprite) in &things {
            let there = other.translation.truncate();
            let near = |reach: f32| pos.distance(there) < reach;
            match thing {
                Thing::Treat if near(125.0) && !taken.contains(&entity) => {
                    taken.push(entity);
                    kit.commands.entity(entity).try_despawn();
                    kit.burst(there, 10, 380.0, Color::srgb(1.0, 0.92, 0.45));
                    kit.play(Play::Note(5 + course.treats as usize % 8));
                    course.treats += 1;
                    if course.treats.is_multiple_of(PARTY_EVERY) {
                        kit.confetti(Vec2::new(0.0, 50.0), 60, &TREATS);
                        kit.play(Play::Tada);
                        kit.play(Play::Say("hooray"));
                    }
                }
                Thing::Mushroom if near(140.0) && r.vy <= 0.0 => {
                    r.vy = 1480.0;
                    (r.jumps, r.grounded, r.spin) = (0, false, 1.0);
                    kit.burst(there, 12, 420.0, Color::srgb(1.0, 0.5, 0.45));
                    kit.play(Play::Boing);
                }
                Thing::Snail if near(115.0) && !taken.contains(&entity) => {
                    // The snail is delighted to be a trampoline.
                    taken.push(entity);
                    kit.commands.entity(entity).try_despawn();
                    let fly = crate::fx::Particle {
                        gravity: 1400.0,
                        spin: 8.0,
                        ..crate::fx::Particle::new(Vec2::new(420.0, 900.0), 1.6)
                    };
                    kit.particle_with(there, 30.0, sprite.clone(), fly);
                    (r.vy, r.jumps, r.grounded) = (760.0, 0, false);
                    kit.play(Play::Giggle);
                    kit.play(Play::Boing);
                }
                _ => {}
            }
        }
    }
    if !taken.is_empty() {
        for mut text in &mut counter {
            text.0 = course.treats.to_string();
        }
    }
}
