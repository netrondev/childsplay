//! A rainbow xylophone. Keys play the bar above them, sweeping the pointer
//! across plays each bar in turn, and the band dances along.

use crate::{
    Scene,
    art::{ease, flat, rainbow, rnd},
    emoji::{self, Emoji},
    fx::{Kit, Particle},
    input::{Kind, Pointer, Smash, Who},
    sound::Play,
};
use bevy::prelude::*;

const BARS: usize = 12;
const BAND: [Emoji; 5] = [
    emoji::MONKEY,
    emoji::BEAR,
    emoji::CAT,
    emoji::FOX,
    emoji::PANDA,
];

#[derive(Component)]
struct Bar {
    index: usize,
    /// 1 when struck, fading to 0.
    ring: f32,
}

#[derive(Component)]
struct Dancer {
    place: f32,
    hop: f32,
}

#[derive(Component)]
struct Drum;

#[derive(Resource, Default)]
struct Touching(Vec<(Who, usize)>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Touching>()
        .add_systems(OnEnter(Scene::Music), open)
        .add_systems(
            Update,
            (strike, draw).chain().run_if(in_state(Scene::Music)),
        );
}

fn bar_color(index: usize) -> Color {
    rainbow(index as f32 * 360.0 / BARS as f32)
}

fn bar_width(kit: &Kit) -> f32 {
    kit.view.half.x * 2.0 / BARS as f32
}

fn bar_x(kit: &Kit, index: usize) -> f32 {
    (index as f32 - (BARS as f32 - 1.0) / 2.0) * bar_width(kit)
}

fn bar_height(index: usize) -> f32 {
    640.0 - index as f32 * 22.0
}

fn open(mut kit: Kit, mut touching: ResMut<Touching>) {
    touching.0.clear();
    let scene = || DespawnOnExit(Scene::Music);
    kit.commands.spawn((
        scene(),
        kit.art
            .backdrop(Color::srgb(0.20, 0.12, 0.36), Color::srgb(0.42, 0.22, 0.52)),
    ));
    let width = bar_width(&kit) - 18.0;
    for index in 0..BARS {
        let height = bar_height(index);
        let white = Color::srgba(1.0, 1.0, 1.0, 0.75);
        kit.commands.spawn((
            scene(),
            Bar { index, ring: 0.0 },
            kit.art.card(Vec2::new(width, height), bar_color(index)),
            Transform::from_xyz(bar_x(&kit, index), -190.0, 1.0),
            // The two pegs of a xylophone bar.
            children![
                (
                    kit.art.shape(&kit.art.disc, 30.0, white),
                    Transform::from_xyz(0.0, height / 2.0 - 46.0, 0.1)
                ),
                (
                    kit.art.shape(&kit.art.disc, 30.0, white),
                    Transform::from_xyz(0.0, 46.0 - height / 2.0, 0.1)
                ),
            ],
        ));
    }
    for (i, animal) in BAND.iter().enumerate() {
        let place = i as f32 - 2.0;
        kit.commands.spawn((
            scene(),
            Dancer { place, hop: 0.0 },
            kit.art.emoji(*animal, 190.0),
            Transform::from_xyz(0.0, 0.0, 3.0),
        ));
    }
    for side in [-1.0, 1.0] {
        kit.commands.spawn((
            scene(),
            Drum,
            kit.art.emoji(emoji::DRUM, 200.0),
            Transform::from_xyz(side * kit.view.half.x * 0.84, 350.0, 3.0),
        ));
    }
}

fn bar_at(kit: &Kit, pos: Vec2) -> Option<usize> {
    let index = ((pos.x + kit.view.half.x) / bar_width(kit)).floor();
    let index = (index.max(0.0) as usize).min(BARS - 1);
    (pos.y < -190.0 + bar_height(index) / 2.0).then_some(index)
}

fn strike(
    mut kit: Kit,
    mut smashes: MessageReader<Smash>,
    pointers: Query<&Pointer>,
    mut touching: ResMut<Touching>,
    mut bars: Query<&mut Bar>,
    mut dancers: Query<&mut Dancer>,
    mut drums: Query<&mut Transform, With<Drum>>,
) {
    let mut struck: Vec<usize> = Vec::new();
    let mut drum = None;
    for smash in smashes.read().filter(|s| !s.is_stick()) {
        match smash.kind {
            // The big keys around the edge are the drums.
            Kind::Key { ch: None, .. } => drum = Some(smash.pos.x.abs() as usize),
            Kind::Key { .. } => struck.extend(bar_at(&kit, smash.pos.with_y(-500.0))),
            _ => match bar_at(&kit, smash.pos) {
                Some(bar) => struck.push(bar),
                None => drum = Some(smash.pos.x.abs() as usize),
            },
        }
    }
    // Sliding onto a bar plays it, like running a stick along a fence.
    for p in pointers.iter().filter(|p| p.delta.length() > 1.0) {
        let now = bar_at(&kit, p.pos);
        let before = touching.0.iter().position(|(who, _)| *who == p.who);
        let was = before.map(|i| touching.0.swap_remove(i).1);
        if let Some(bar) = now {
            touching.0.push((p.who, bar));
            if was != now {
                struck.push(bar);
            }
        }
    }
    struck.sort();
    struck.dedup();

    if let Some(which) = drum {
        kit.play(Play::Drum(which));
        for mut at in &mut drums {
            at.scale = flat(1.3);
            let pos = at.translation.truncate();
            kit.burst(pos, 6, 350.0, Color::srgb(1.0, 0.85, 0.5));
        }
        for mut d in &mut dancers {
            d.hop = d.hop.max(0.6);
        }
    }
    for index in struck {
        kit.play(Play::Note(index));
        if let Some(mut bar) = bars.iter_mut().find(|b| b.index == index) {
            bar.ring = 1.0;
        }
        let top = Vec2::new(bar_x(&kit, index), -190.0 + bar_height(index) / 2.0);
        let mut note = kit.art.emoji(
            if index % 2 == 0 {
                emoji::NOTE
            } else {
                emoji::NOTES
            },
            100.0,
        );
        note.color = Color::srgb(1.6, 1.7, 1.8);
        let float = Particle {
            spin: 0.0,
            drag: 0.6,
            ..Particle::new(Vec2::new(rnd(-70.0, 70.0), 380.0), 1.6)
        };
        kit.particle_with(top, 40.0, note, float);
        kit.burst(top, 8, 420.0, bar_color(index));
        let place = (index as f32 / (BARS as f32 - 1.0) * 4.0).round() - 2.0;
        for mut d in &mut dancers {
            // The nearest dancer jumps highest.
            let hop = if d.place == place { 1.0 } else { 0.35 };
            d.hop = d.hop.max(hop);
        }
    }
}

fn draw(
    kit: Kit,
    mut bars: Query<(&mut Bar, &mut Transform, &mut Sprite), (Without<Dancer>, Without<Drum>)>,
    mut dancers: Query<(&mut Dancer, &mut Transform), Without<Drum>>,
    mut drums: Query<&mut Transform, With<Drum>>,
) {
    let dt = kit.dt();
    let now = kit.time.elapsed_secs();
    for (mut bar, mut at, mut sprite) in &mut bars {
        bar.ring *= 1.0 - ease(4.0, dt);
        at.translation.x = bar_x(&kit, bar.index) + (now * 60.0).sin() * 5.0 * bar.ring;
        at.scale = Vec3::new(1.0 + 0.10 * bar.ring, 1.0 + 0.04 * bar.ring, 1.0);
        sprite.color = bar_color(bar.index).mix(&Color::WHITE, 0.6 * bar.ring);
    }
    for (mut d, mut at) in &mut dancers {
        d.hop *= 1.0 - ease(3.5, dt);
        let sway = (now * 2.5 + d.place).sin();
        at.translation.x = d.place * kit.view.half.x * 0.29;
        at.translation.y = 330.0 + d.hop * (now * 12.0).sin().abs() * 110.0;
        at.rotation = Quat::from_rotation_z(sway * (0.06 + 0.2 * d.hop));
    }
    for mut at in &mut drums {
        at.scale = at.scale.lerp(Vec3::ONE, ease(8.0, dt));
    }
}
