//! A gentle road-crossing game. Any key hops forward, arrows steer. Cars honk
//! and bounce the frog back a step, but nobody is ever hurt and nothing is
//! ever lost. Every controller that joins in gets its own animal.

use super::TREATS;
use crate::{
    Scene,
    art::{WIDE, block, flat, pick, rnd},
    emoji::{self, Emoji},
    fx::{Kit, PopIn},
    input::{Avatar, Kind, Smash, Who},
    sound::Play,
};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

const ROW: f32 = 120.0;
const ROWS: i32 = 9;
const GOAL: i32 = ROWS - 1;
const PRIZES: usize = 5;
const HOPPERS: [Emoji; 6] = [
    emoji::FROG,
    emoji::CHICK,
    emoji::RABBIT,
    emoji::PENGUIN,
    emoji::PANDA,
    emoji::BEAR,
];

#[derive(Clone, Copy, PartialEq)]
enum Lane {
    Grass,
    Road,
    River,
}

fn lane(row: i32) -> Lane {
    match row {
        1..=3 => Lane::Road,
        5..=7 => Lane::River,
        _ => Lane::Grass,
    }
}

fn row_y(row: i32) -> f32 {
    -540.0 + ROW * (row as f32 + 0.5)
}

#[derive(Component)]
struct Hopper {
    who: Who,
    row: i32,
    from: Vec2,
    to: Vec2,
    /// Progress of the current hop; 1 means standing still.
    t: f32,
    tumbling: bool,
    /// Seconds during which cars can't bump it again.
    safe: f32,
}

#[derive(Component)]
struct Traffic {
    row: i32,
    speed: f32,
    /// Distance after which the lane repeats.
    lap: f32,
    /// River animals that were already greeted swim on quietly for a while.
    greeted: f32,
}

#[derive(Component)]
struct Prize;

#[derive(Resource, Default)]
struct Score {
    prizes: usize,
    party: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Score>()
        .add_systems(OnEnter(Scene::Frog), open)
        .add_systems(
            Update,
            (drive, steer, hop, meet, celebrate)
                .chain()
                .run_if(in_state(Scene::Frog)),
        );
}

fn open(mut kit: Kit, mut score: ResMut<Score>) {
    *score = Score::default();
    let scene = || DespawnOnExit(Scene::Frog);
    let half = kit.view.half;
    for row in 0..ROWS {
        let color = match lane(row) {
            Lane::Grass => Color::srgb(0.45, 0.78, 0.36),
            Lane::Road => Color::srgb(0.36, 0.38, 0.46),
            Lane::River => Color::srgb(0.27, 0.66, 0.93),
        };
        let y = row_y(row) - ROW / 2.0;
        kit.commands.spawn((
            scene(),
            block(Vec2::new(WIDE, ROW + 1.0), color),
            Transform::from_xyz(0.0, y, -50.0),
        ));
        let mut x = -half.x;
        while x < half.x + 200.0 {
            match lane(row) {
                // Dashes between the lanes.
                Lane::Road if row < 3 => {
                    kit.commands.spawn((
                        scene(),
                        kit.art
                            .card(Vec2::new(90.0, 12.0), Color::srgba(1.0, 1.0, 1.0, 0.7)),
                        Transform::from_xyz(x, y + ROW, -48.0),
                    ));
                    x += 190.0;
                }
                Lane::Road => x += 1e6,
                Lane::River => {
                    kit.commands.spawn((
                        scene(),
                        kit.art.card(
                            Vec2::new(rnd(70.0, 150.0), 10.0),
                            Color::srgba(1.0, 1.0, 1.0, 0.28),
                        ),
                        Transform::from_xyz(x, y + rnd(20.0, 100.0), -48.0),
                    ));
                    x += rnd(150.0, 300.0);
                }
                Lane::Grass => {
                    let plant = pick(&[
                        emoji::FLOWER,
                        emoji::TULIP,
                        emoji::SUNFLOWER,
                        emoji::MUSHROOM,
                    ]);
                    kit.commands.spawn((
                        scene(),
                        kit.art.emoji(plant, rnd(38.0, 60.0)),
                        Transform::from_xyz(x, y + rnd(25.0, 95.0), -47.0),
                    ));
                    x += rnd(110.0, 260.0);
                }
            }
        }
        // Kerbs and river banks.
        if row > 0 && lane(row) != lane(row - 1) {
            kit.commands.spawn((
                scene(),
                block(Vec2::new(WIDE, 14.0), Color::srgb(0.93, 0.86, 0.66)),
                Transform::from_xyz(0.0, y - 7.0, -47.5),
            ));
        }
    }

    for row in 0..ROWS {
        let (cast, speed, gap): (&[Emoji], f32, f32) = match (lane(row), row) {
            (Lane::Grass, _) => continue,
            (_, 1) => (&[emoji::CAR, emoji::TAXI], -150.0, 620.0),
            (_, 2) => (
                &[emoji::BUS, emoji::FIRE_TRUCK, emoji::POLICE],
                190.0,
                720.0,
            ),
            (_, 3) => (&[emoji::TRACTOR, emoji::TRAIN], -110.0, 680.0),
            (_, 5) => (&[emoji::TURTLE, emoji::DUCK], 80.0, 520.0),
            (_, 6) => (&[emoji::BOAT, emoji::FISH], -110.0, 560.0),
            _ => (&[emoji::WHALE, emoji::DUCK], 95.0, 600.0),
        };
        let count = ((half.x * 2.0 + 400.0) / gap).ceil() as i32;
        for i in 0..count {
            let mut sprite = kit.art.emoji(cast[i as usize % cast.len()], 128.0);
            // All the pictures face left.
            sprite.flip_x = speed > 0.0;
            kit.commands.spawn((
                scene(),
                Traffic {
                    row,
                    speed,
                    lap: count as f32 * gap,
                    greeted: 0.0,
                },
                sprite,
                Transform::from_xyz(
                    -half.x - 200.0 + (i as f32 + rnd(0.0, 0.25)) * gap,
                    row_y(row),
                    5.0 - row as f32 * 0.1,
                ),
            ));
        }
    }
    add_hopper(&mut kit, Who::Keys);
}

fn add_hopper(kit: &mut Kit, who: Who) {
    let x = [0.0, -0.25, 0.25, -0.5, 0.5, -0.75][who.index() % 6] * kit.view.half.x;
    let at = Vec2::new(x, row_y(0));
    kit.commands.spawn((
        DespawnOnExit(Scene::Frog),
        Avatar(who),
        Hopper {
            who,
            row: 0,
            from: at,
            to: at,
            t: 1.0,
            tumbling: false,
            safe: 0.0,
        },
        Transform::from_translation(at.extend(20.0 + who.index() as f32 * 0.5)),
        Visibility::default(),
        children![
            (
                kit.art
                    .shape(&kit.art.dot, 190.0, who.color().with_alpha(0.65)),
                Transform::from_xyz(0.0, 0.0, -0.1)
            ),
            (
                kit.art.emoji(HOPPERS[who.index() % HOPPERS.len()], 112.0),
                PopIn::default()
            ),
        ],
    ));
}

fn drive(kit: Kit, mut traffic: Query<(&mut Traffic, &mut Transform)>) {
    let edge = kit.view.half.x + 200.0;
    let now = kit.time.elapsed_secs();
    for (mut t, mut at) in &mut traffic {
        t.greeted -= kit.dt();
        at.translation.x += t.speed * kit.dt();
        if at.translation.x * t.speed.signum() > edge {
            at.translation.x -= t.lap * t.speed.signum();
        }
        let phase = now * 3.0 + at.translation.x * 0.01;
        let bob = if lane(t.row) == Lane::River {
            phase.sin() * 7.0
        } else {
            (phase * 4.0).sin() * 1.5
        };
        at.translation.y = row_y(t.row) + bob;
    }
}

fn steer(
    mut kit: Kit,
    mut smashes: MessageReader<Smash>,
    mut hoppers: Query<(&mut Hopper, &Transform)>,
) {
    // Two presses in one frame must not bring two animals.
    let mut joined = Vec::new();
    for smash in smashes.read() {
        let Some((mut h, at)) = hoppers.iter_mut().find(|(h, _)| h.who == smash.who) else {
            // Someone new wants to play.
            if !joined.contains(&smash.who) {
                joined.push(smash.who);
                add_hopper(&mut kit, smash.who);
            }
            kit.play(Play::Chime);
            continue;
        };
        // Mashing in mid-air doesn't hop, but it does sparkle.
        if h.t < 0.8 || h.tumbling || h.row == GOAL {
            kit.burst(at.translation.truncate(), 4, 300.0, smash.who.color());
            kit.play(Play::Drum(2));
            continue;
        }
        let edge = (kit.view.half.x - 70.0).max(0.0);
        let from = at.translation.truncate();
        // Clicks hop towards the pointer; any other button hops forward.
        let dir = smash
            .dir
            .unwrap_or_else(|| match (smash.kind, smash.pos - from) {
                (Kind::Click, to) if to.x.abs() > to.y.abs() && to.x.abs() > 70.0 => {
                    IVec2::new(to.x.signum() as i32, 0)
                }
                (Kind::Click, to) if to.y < -70.0 => IVec2::NEG_Y,
                _ => IVec2::Y,
            });
        h.row = (h.row + dir.y).clamp(0, GOAL);
        h.from = from;
        h.to = Vec2::new(
            (from.x + dir.x as f32 * 140.0).clamp(-edge, edge),
            row_y(h.row),
        );
        h.t = 0.0;
        kit.play(Play::Note(h.row as usize + 3));
    }
}

fn hop(mut kit: Kit, mut score: ResMut<Score>, mut hoppers: Query<(&mut Hopper, &mut Transform)>) {
    let dt = kit.dt();
    let edge = (kit.view.half.x - 70.0).max(0.0);
    for (mut h, mut at) in &mut hoppers {
        h.safe -= dt;
        if h.t >= 1.0 {
            continue;
        }
        let pace = if h.tumbling { 1.5 } else { 5.5 };
        h.t = (h.t + dt * pace).min(1.0);
        let lift = (h.t * PI).sin();
        let pos = h.from.lerp(h.to, h.t) + Vec2::Y * lift * if h.tumbling { 170.0 } else { 45.0 };
        at.translation.x = pos.x.clamp(-edge, edge);
        at.translation.y = pos.y;
        at.scale = Vec3::new(1.0 - 0.12 * lift, 1.0 + 0.2 * lift, 1.0);
        at.rotation = if h.tumbling {
            Quat::from_rotation_z(h.t * TAU)
        } else {
            Quat::IDENTITY
        };
        if h.t < 1.0 {
            continue;
        }
        at.scale = Vec3::ONE;
        at.rotation = Quat::IDENTITY;
        h.tumbling = false;
        if lane(h.row) == Lane::River {
            kit.burst(h.to, 8, 260.0, Color::srgb(0.85, 0.96, 1.0));
            kit.play(Play::Splash);
        }
        if h.row == GOAL {
            let prize = pick(&TREATS);
            kit.confetti(h.to, 40, &[prize, emoji::STAR]);
            kit.play(Play::Tada);
            if score.prizes < PRIZES {
                let x = (score.prizes as f32 - (PRIZES as f32 - 1.0) / 2.0) * 150.0;
                kit.commands.spawn((
                    DespawnOnExit(Scene::Frog),
                    Prize,
                    PopIn::default(),
                    kit.art.emoji(prize, 105.0),
                    Transform::from_xyz(x, row_y(GOAL), 8.0).with_scale(flat(0.0)),
                ));
                score.prizes += 1;
                let say = if score.prizes == PRIZES {
                    "hooray"
                } else {
                    "well_done"
                };
                kit.play(Play::Say(say));
            }
            // Back to the start with a big happy somersault.
            let home = Vec2::new(h.to.x * 0.5, row_y(0));
            (h.row, h.from, h.to, h.t) = (0, h.to, home, 0.0);
            (h.tumbling, h.safe) = (true, 1.2);
        }
    }
}

fn meet(
    mut kit: Kit,
    mut hoppers: Query<(&mut Hopper, &mut Transform)>,
    mut traffic: Query<(&mut Traffic, &Transform), Without<Hopper>>,
) {
    let dt = kit.dt();
    let edge = (kit.view.half.x - 70.0).max(0.0);
    for (mut h, mut at) in &mut hoppers {
        if h.tumbling {
            continue;
        }
        let pos = at.translation.truncate();
        for (mut t, other) in &mut traffic {
            if t.row != h.row {
                continue;
            }
            let gap = other.translation.x - pos.x;
            if lane(t.row) == Lane::River {
                // The stream carries swimmers along, and friends say hello.
                if h.t >= 1.0 && gap.abs() < 110.0 && t.greeted <= 0.0 {
                    t.greeted = 3.0;
                    kit.confetti(pos, 8, &[emoji::HEART]);
                    kit.play(Play::Giggle);
                }
            } else if gap.abs() < 95.0 && h.safe <= 0.0 {
                kit.burst(pos, 12, 380.0, Color::srgb(1.0, 0.9, 0.4));
                kit.play(Play::Honk);
                kit.play(Play::Boing);
                h.row = (h.row - 1).max(0);
                h.from = pos;
                h.to = Vec2::new(pos.x, row_y(h.row));
                (h.t, h.tumbling, h.safe) = (0.0, true, 1.6);
                break;
            }
        }
        if h.t >= 1.0 && lane(h.row) == Lane::River {
            let flow = traffic
                .iter()
                .find(|(t, _)| t.row == h.row)
                .map_or(0.0, |(t, _)| t.speed);
            at.translation.x = (at.translation.x + flow * 0.5 * dt).clamp(-edge, edge);
        }
    }
}

/// A full shelf of prizes ends in fireworks, then the shelf is cleared.
fn celebrate(
    mut kit: Kit,
    mut score: ResMut<Score>,
    prizes: Query<(Entity, &Transform), With<Prize>>,
) {
    if score.prizes < PRIZES {
        return;
    }
    let before = score.party;
    score.party += kit.dt();
    // One shower every half second.
    if (before * 2.0).floor() != (score.party * 2.0).floor() || before == 0.0 {
        let at = kit.spot();
        kit.confetti(at, 26, &TREATS);
        kit.play(Play::Chime);
    }
    if score.party > 3.0 {
        for (entity, at) in &prizes {
            kit.burst(at.translation.truncate(), 10, 350.0, Color::WHITE);
            kit.commands.entity(entity).try_despawn();
        }
        *score = Score::default();
    }
}
