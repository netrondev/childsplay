//! Pointing practice. Animals wander about; reach one with the pointer and it
//! giggles, says hello and joins the row of friends at the bottom.

use super::ANIMALS;
use crate::{
    Scene, View,
    art::{PALETTE, block, ease, flat, pick, rnd},
    emoji::{self, Emoji},
    fx::{Jelly, Kit, PopIn},
    input::{Kind, Pointer, Smash},
    sound::Play,
};
use bevy::prelude::*;
use std::f32::consts::PI;

const AT_ONCE: usize = 3;
const FRIENDS: usize = 8;

#[derive(Component)]
struct Runner {
    kind: (Emoji, &'static str),
    goal: Vec2,
    /// Which part of the meadow it roams, so animals never pile up.
    part: usize,
    /// Can't be caught until it has fully appeared.
    age: f32,
    /// Seconds left of running to somebody who called.
    called: f32,
}

#[derive(Component)]
struct Halo;

#[derive(Component)]
struct Friend {
    kind: Emoji,
    place: usize,
    from: Vec2,
    t: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Scene::Catch), open).add_systems(
        Update,
        (refill, wander, catch, gather)
            .chain()
            .run_if(in_state(Scene::Catch)),
    );
}

fn open(mut kit: Kit) {
    let scene = || DespawnOnExit(Scene::Catch);
    let half = kit.view.half;
    kit.commands.spawn((
        scene(),
        kit.art
            .backdrop(Color::srgb(0.98, 0.72, 0.46), Color::srgb(1.0, 0.92, 0.70)),
    ));
    // Rolling hills.
    for (x, y, size, color) in [
        (-0.6, -260.0, 1500.0, Color::srgb(0.66, 0.84, 0.42)),
        (0.7, -300.0, 1700.0, Color::srgb(0.58, 0.79, 0.38)),
        (0.0, -420.0, 2300.0, Color::srgb(0.48, 0.72, 0.34)),
    ] {
        let mut hill = kit.art.shape(&kit.art.disc, size, color);
        hill.custom_size = Some(Vec2::new(size, size * 0.5));
        kit.commands.spawn((
            scene(),
            hill,
            Transform::from_xyz(x * half.x, y, -70.0 - y * 0.01),
        ));
    }
    let grass = Vec2::new(crate::art::WIDE, 190.0);
    kit.commands.spawn((
        scene(),
        block(grass, Color::srgb(0.36, 0.62, 0.30)),
        Transform::from_xyz(0.0, -half.y, -60.0),
    ));
    for i in 0..FRIENDS {
        kit.commands.spawn((
            scene(),
            kit.art.shape(
                &kit.art.disc,
                (seat_gap(&kit) * 0.92).min(120.0),
                Color::srgba(0.0, 0.0, 0.0, 0.13),
            ),
            Transform::from_translation(seat(&kit, i).extend(-55.0)),
        ));
    }
    for (x, size) in [(-0.92, 300.0), (0.9, 340.0), (0.62, 220.0), (-0.66, 200.0)] {
        kit.commands.spawn((
            scene(),
            kit.art.emoji(emoji::TREE, size),
            Transform::from_xyz(x * half.x, -half.y + 180.0 + size * 0.42, -62.0),
        ));
    }
}

/// How big the animals are: smaller on narrow screens.
fn runner_size(view: &View) -> f32 {
    (view.half.x * 0.4).min(230.0)
}

fn seat_gap(kit: &Kit) -> f32 {
    (kit.view.half.x * 2.0 / (FRIENDS as f32 + 0.5)).min(190.0)
}

/// Where the n-th caught friend sits.
fn seat(kit: &Kit, place: usize) -> Vec2 {
    Vec2::new(
        (place as f32 - (FRIENDS as f32 - 1.0) / 2.0) * seat_gap(kit),
        -kit.view.half.y + 90.0,
    )
}

/// A place for a runner: in its own part of the meadow, clear of the friends.
fn meadow(kit: &Kit, part: usize) -> Vec2 {
    let half = kit.view.half;
    let width = 2.0 * half.x / AT_ONCE as f32;
    let left = -half.x + width * part as f32;
    let margin = runner_size(&kit.view) * 0.6;
    Vec2::new(
        rnd(left + margin, left + width - margin),
        rnd(-half.y + 360.0, half.y - 170.0),
    )
}

fn refill(mut kit: Kit, runners: Query<&Runner>, friends: Query<&Friend>) {
    let Some(part) = (0..AT_ONCE).find(|part| runners.iter().all(|r| r.part != *part)) else {
        return;
    };
    // Somebody new each time, if there is anybody left.
    let seen =
        |e: Emoji| runners.iter().any(|r| r.kind.0 == e) || friends.iter().any(|f| f.kind == e);
    let new: Vec<_> = ANIMALS.into_iter().filter(|(e, _)| !seen(*e)).collect();
    let kind = pick(&new);
    let at = meadow(&kit, part);
    let color = pick(&PALETTE).with_alpha(0.5);
    kit.commands.spawn((
        DespawnOnExit(Scene::Catch),
        Runner {
            kind,
            goal: meadow(&kit, part),
            part,
            age: 0.0,
            called: 0.0,
        },
        PopIn::default(),
        Jelly::default(),
        kit.art.emoji(kind.0, runner_size(&kit.view)),
        Transform::from_translation(at.extend(10.0 + rnd(0.0, 5.0))).with_scale(flat(0.0)),
        children![(
            Halo,
            kit.art
                .shape(&kit.art.dot, runner_size(&kit.view) * 2.1, color),
            Transform::from_xyz(0.0, 0.0, -0.01)
        )],
    ));
}

fn wander(
    kit: Kit,
    mut runners: Query<(&mut Runner, &mut Transform), Without<Halo>>,
    mut halos: Query<&mut Transform, With<Halo>>,
) {
    let (dt, now) = (kit.dt(), kit.time.elapsed_secs());
    for (mut r, mut at) in &mut runners {
        r.age += dt;
        let pos = at.translation.truncate();
        if pos.distance(r.goal) < 20.0 {
            r.goal = meadow(&kit, r.part);
        }
        r.called = (r.called - dt).max(0.0);
        let speed = if r.called > 0.0 { 420.0 } else { 70.0 };
        let pos = pos.move_towards(r.goal, speed * dt);
        at.translation.x = pos.x;
        at.translation.y = pos.y;
        at.rotation = Quat::from_rotation_z((now * 4.0 + r.goal.x).sin() * 0.08);
    }
    for mut halo in &mut halos {
        halo.scale = flat(1.0 + 0.08 * (now * 3.0).sin());
    }
}

fn catch(
    mut kit: Kit,
    mut smashes: MessageReader<Smash>,
    pointers: Query<&Pointer>,
    mut runners: Query<(Entity, &mut Runner, &mut Jelly, &Transform)>,
    friends: Query<&Friend>,
) {
    let mut places = friends.iter().count();
    // A key calls the nearest animal to its place on the keyboard, and catches
    // one that is already there. So keys alone can fill the row as well.
    let smashes: Vec<Smash> = smashes.read().copied().collect();
    let mut keys = Vec::new();
    for smash in smashes
        .iter()
        .filter(|s| matches!(s.kind, Kind::Key { .. }))
    {
        keys.push(smash.pos);
        let nearest = runners.iter_mut().min_by(|a, b| {
            let far = |at: &Transform| at.translation.truncate().distance(smash.pos);
            far(a.3).total_cmp(&far(b.3))
        });
        if let Some((_, mut runner, _, _)) = nearest {
            let half = kit.view.half;
            runner.goal = Vec2::new(
                smash.pos.x,
                smash.pos.y.clamp(-half.y + 360.0, half.y - 170.0),
            );
            runner.called = 1.2;
        }
    }
    for (entity, runner, _, at) in &runners {
        let pos = at.translation.truncate();
        // Generous reach: small hands, big targets.
        let hit = pointers
            .iter()
            .any(|p| p.is_active() && p.pos.distance(pos) < runner_size(&kit.view) * 0.55);
        let reach = runner_size(&kit.view) * 0.75;
        let hit = hit || (runner.age > 2.5 && keys.iter().any(|k| k.distance(pos) < reach));
        if !hit || runner.age < 0.5 || places >= FRIENDS {
            continue;
        }
        kit.commands.entity(entity).try_despawn();
        kit.commands.spawn((
            DespawnOnExit(Scene::Catch),
            Friend {
                kind: runner.kind.0,
                place: places,
                from: pos,
                t: 0.0,
            },
            kit.art.emoji(runner.kind.0, runner_size(&kit.view)),
            Transform::from_translation(pos.extend(20.0)),
        ));
        places += 1;
        kit.confetti(pos, 14, &[emoji::STAR, emoji::HEART]);
        kit.ripple(pos, Color::WHITE);
        kit.play(Play::Giggle);
        kit.play(Play::Note(places + 4));
        kit.play(Play::Say(runner.kind.1));
    }
    // Buttons and keys make the animals jump for joy, as a hint where to go.
    for smash in smashes.iter().filter(|s| !s.is_stick()) {
        kit.ripple(smash.pos, smash.who.color());
        kit.play(Play::Boing);
        for (_, _, mut jelly, _) in &mut runners {
            jelly.poke();
        }
    }
}

/// Caught friends fly to their seat. A full row means party time.
fn gather(
    mut kit: Kit,
    mut friends: Query<(Entity, &mut Friend, &mut Transform)>,
    mut party: Local<f32>,
) {
    let mut seated = 0;
    let now = kit.time.elapsed_secs();
    let small = (seat_gap(&kit) * 0.98).min(133.0) / runner_size(&kit.view);
    for (_, mut f, mut at) in &mut friends {
        f.t = (f.t + kit.dt() * 1.4).min(1.0);
        let k = ease(5.0, f.t) / ease(5.0, 1.0);
        let pos = f.from.lerp(seat(&kit, f.place), k) + Vec2::Y * (k * PI).sin() * 160.0;
        let hop = if f.t >= 1.0 {
            (now * 5.0 + f.place as f32).sin().abs() * 14.0
        } else {
            0.0
        };
        at.translation = (pos + Vec2::Y * hop).extend(20.0 + f.place as f32 * 0.1);
        at.scale = flat(1.0 + (small - 1.0) * k);
        seated += (f.t >= 1.0) as usize;
    }
    if seated < FRIENDS {
        *party = 0.0;
        return;
    }
    if *party == 0.0 {
        kit.play(Play::Tada);
        kit.play(Play::Say("well_done"));
        let x = kit.view.half.x * 0.6;
        for x in [-x, 0.0, x] {
            kit.confetti(
                Vec2::new(x, -300.0),
                34,
                &[emoji::STAR, emoji::HEART, emoji::BALLOON],
            );
        }
    }
    *party += kit.dt();
    if *party > 2.5 {
        for (entity, _, at) in &friends {
            kit.burst(at.translation.truncate(), 8, 400.0, pick(&PALETTE));
            kit.commands.entity(entity).try_despawn();
        }
    }
}
