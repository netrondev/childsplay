//! Real animal sounds. Every key belongs to the animal at its place on the
//! keyboard; pointing at an animal and clicking works too. When things are
//! quiet, a voice says who that was.

use crate::{
    Scene,
    art::{Art, PALETTE, WIDE, block, ease, rnd},
    emoji::{self, Emoji},
    fx::{Jelly, Kit, PopIn},
    input::{Pointer, Smash},
    sound::Play,
};
use bevy::prelude::*;
use std::f32::consts::PI;

struct Animal {
    /// Names both the recording and the spoken clip ("is_cow").
    sound: &'static str,
    says: &'static str,
    name: &'static str,
    picture: Emoji,
}

const COLUMNS: usize = 5;
const ROWS: usize = 3;
#[rustfmt::skip]
const FARM: [Animal; COLUMNS * ROWS] = [
    Animal { sound: "owl", says: "is_owl", name: "Owl", picture: emoji::OWL },
    Animal { sound: "rooster", says: "is_rooster", name: "Rooster", picture: emoji::ROOSTER },
    Animal { sound: "bee", says: "is_bee", name: "Bee", picture: emoji::BEE },
    Animal { sound: "monkey", says: "is_monkey", name: "Monkey", picture: emoji::MONKEY },
    Animal { sound: "lion", says: "is_lion", name: "Lion", picture: emoji::LION },
    Animal { sound: "cow", says: "is_cow", name: "Cow", picture: emoji::COW },
    Animal { sound: "horse", says: "is_horse", name: "Horse", picture: emoji::HORSE },
    Animal { sound: "donkey", says: "is_donkey", name: "Donkey", picture: emoji::DONKEY },
    Animal { sound: "sheep", says: "is_sheep", name: "Sheep", picture: emoji::SHEEP },
    Animal { sound: "elephant", says: "is_elephant", name: "Elephant", picture: emoji::ELEPHANT },
    Animal { sound: "cat", says: "is_cat", name: "Cat", picture: emoji::CAT },
    Animal { sound: "dog", says: "is_dog", name: "Dog", picture: emoji::DOG },
    Animal { sound: "pig", says: "is_pig", name: "Pig", picture: emoji::PIG },
    Animal { sound: "hen", says: "is_hen", name: "Hen", picture: emoji::HEN },
    Animal { sound: "frog", says: "is_frog", name: "Frog", picture: emoji::FROG },
];

/// An animal gets to finish its first second before another one interrupts.
const MIN_CALL: f32 = 0.9;
/// Quiet time before the voice explains who that was.
/// The longest recording takes 2.8 seconds.
const EXPLAIN_AFTER: f32 = 3.0;

#[derive(Component)]
struct Resident {
    index: usize,
    /// 1 right after its turn, fading to 0.
    excited: f32,
}

#[derive(Component)]
struct NameTag;

#[derive(Resource, Default)]
struct Barn {
    /// Who called last, and how long ago.
    last: Option<(usize, f32)>,
    explained: bool,
    /// Who was asked for while another animal was still calling.
    next: Option<usize>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Barn>()
        .add_systems(OnEnter(Scene::Animals), open)
        .add_systems(
            Update,
            (call, explain, move_about)
                .chain()
                .run_if(in_state(Scene::Animals)),
        );
}

/// On tall screens the grid is turned on its side.
fn grid(kit: &Kit) -> (usize, usize) {
    if kit.view.half.x < 480.0 {
        (ROWS, COLUMNS)
    } else {
        (COLUMNS, ROWS)
    }
}

fn place(kit: &Kit, index: usize) -> Vec2 {
    let (columns, rows) = grid(kit);
    let (col, row) = (index % columns, index / columns);
    let cell = Vec2::new(kit.view.half.x * 1.86 / columns as f32, 930.0 / rows as f32);
    Vec2::new(
        (col as f32 - (columns as f32 - 1.0) / 2.0) * cell.x,
        -50.0 - (row as f32 - (rows as f32 - 1.0) / 2.0) * cell.y,
    )
}

fn size(kit: &Kit) -> f32 {
    let (columns, rows) = grid(kit);
    (kit.view.half.x * 1.86 / columns as f32 * 0.75)
        .min(930.0 / rows as f32 * 0.72)
        .min(220.0)
}

fn open(mut kit: Kit, mut barn: ResMut<Barn>) {
    *barn = Barn::default();
    let scene = || DespawnOnExit(Scene::Animals);
    kit.commands.spawn((
        scene(),
        kit.art
            .backdrop(Color::srgb(0.46, 0.78, 0.98), Color::srgb(0.80, 0.94, 1.0)),
    ));
    // Meadows, lighter towards the horizon.
    let meadows = [
        (830.0, Color::srgb(0.66, 0.87, 0.48)),
        (510.0, Color::srgb(0.55, 0.80, 0.40)),
        (215.0, Color::srgb(0.46, 0.73, 0.34)),
    ];
    for (i, (height, color)) in meadows.into_iter().enumerate() {
        kit.commands.spawn((
            scene(),
            block(Vec2::new(WIDE, height), color),
            Transform::from_xyz(0.0, -kit.view.half.y, -90.0 + i as f32),
        ));
    }
    for _ in 0..26 {
        let at = kit.spot() * 1.15 - Vec2::Y * 120.0;
        let flower = [emoji::FLOWER, emoji::TULIP, emoji::SUNFLOWER][rnd(0.0, 2.9) as usize];
        kit.commands.spawn((
            scene(),
            kit.art.emoji(flower, rnd(30.0, 50.0)),
            Transform::from_translation(at.extend(-80.0)),
        ));
    }
    let size = size(&kit);
    for (index, animal) in FARM.iter().enumerate() {
        let at = place(&kit, index);
        let color = PALETTE[index % PALETTE.len()].with_alpha(0.0);
        let shadow = shadow(&kit.art, size);
        kit.commands.spawn((
            scene(),
            shadow,
            Transform::from_translation((at - Vec2::Y * size * 0.46).extend(-1.0)),
        ));
        kit.commands.spawn((
            scene(),
            Resident {
                index,
                excited: 0.0,
            },
            PopIn::after(index as f32 * 0.03),
            Jelly::default(),
            kit.art.emoji(animal.picture, size),
            Transform::from_translation(at.extend(index as f32 * 0.1))
                .with_scale(Vec3::new(0.0, 0.0, 1.0)),
            children![(
                kit.art.shape(&kit.art.dot, size * 2.0, color),
                Transform::from_xyz(0.0, 0.0, -0.05)
            )],
        ));
    }
}

fn shadow(art: &Art, size: f32) -> Sprite {
    let mut shadow = art.shape(&art.disc, size, Color::srgba(0.0, 0.15, 0.0, 0.18));
    shadow.custom_size = Some(Vec2::new(size * 0.85, size * 0.2));
    shadow
}

fn nearest(kit: &Kit, pos: Vec2) -> usize {
    let distance = |i: &usize| place(kit, *i).distance_squared(pos);
    (0..FARM.len())
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))
        .unwrap_or(0)
}

fn call(
    mut kit: Kit,
    mut barn: ResMut<Barn>,
    mut smashes: MessageReader<Smash>,
    mut residents: Query<(&mut Resident, &mut Jelly)>,
    tags: Query<Entity, With<NameTag>>,
) {
    if let Some((_, ago)) = &mut barn.last {
        *ago += kit.dt();
    }
    for smash in smashes.read() {
        let index = nearest(&kit, smash.pos);
        kit.ripple(smash.pos, smash.who.color());
        if let Some((_, mut jelly)) = residents.iter_mut().find(|(r, _)| r.index == index) {
            jelly.poke();
        }
        kit.play(Play::Drum(3));
        if smash.held {
            continue;
        }
        barn.next = Some(index);
    }
    if barn.last.is_some_and(|(_, ago)| ago < MIN_CALL) {
        return;
    }
    let Some(index) = barn.next.take() else {
        return;
    };
    let animal = &FARM[index];
    barn.last = Some((index, 0.0));
    barn.explained = false;
    kit.play(Play::Animal(animal.sound));
    if let Some((mut r, _)) = residents.iter_mut().find(|(r, _)| r.index == index) {
        r.excited = 1.0;
    }
    let at = place(&kit, index);
    kit.burst(at, 12, 520.0, PALETTE[index % PALETTE.len()]);

    for tag in &tags {
        kit.commands.entity(tag).try_despawn();
    }
    let tag = Vec2::new(60.0 + animal.name.len() as f32 * 32.0, 78.0);
    let edge = (kit.view.half.x - tag.x / 2.0 - 10.0).max(0.0);
    let at = Vec2::new(at.x.clamp(-edge, edge), at.y - size(&kit) * 0.52);
    kit.commands.spawn((
        DespawnOnExit(Scene::Animals),
        NameTag,
        PopIn::default(),
        kit.art.card(tag, Color::WHITE),
        Transform::from_translation(at.extend(30.0)).with_scale(Vec3::new(0.0, 0.0, 1.0)),
        children![(
            kit.art.text(animal.name, 54.0, Color::srgb(0.2, 0.2, 0.35)),
            Transform::from_xyz(0.0, 0.0, 0.1)
        )],
    ));
}

fn explain(mut kit: Kit, mut barn: ResMut<Barn>) {
    if let Some((index, ago)) = barn.last
        && !barn.explained
        && ago > EXPLAIN_AFTER
    {
        barn.explained = true;
        kit.play(Play::Say(FARM[index].says));
    }
}

/// Everyone sways a little. Whoever is calling jumps for joy, and animals near
/// a pointer look up, to show that they can be touched.
fn move_about(
    kit: Kit,
    pointers: Query<&Pointer>,
    mut residents: Query<(&mut Resident, &mut Transform, &Children)>,
    mut halos: Query<&mut Sprite, Without<Resident>>,
) {
    let now = kit.time.elapsed_secs();
    let size = size(&kit);
    for (mut r, mut at, children) in &mut residents {
        let home = place(&kit, r.index);
        r.excited = (r.excited - kit.dt() / 1.6).max(0.0);
        let near = pointers
            .iter()
            .any(|p| p.is_active() && p.pos.distance(home) < size * 0.6);
        let hop = (r.excited * PI * 3.0).sin().abs() * 70.0 * r.excited;
        let lift = if near { 14.0 } else { 0.0 };
        let goal = home.y + hop + lift;
        at.translation.x = home.x;
        at.translation.y += (goal - at.translation.y) * ease(25.0, kit.dt());
        let sway = (now * 1.8 + r.index as f32 * 1.3).sin() * (0.04 + 0.12 * r.excited);
        at.rotation = Quat::from_rotation_z(sway);
        for child in children.iter() {
            if let Ok(mut halo) = halos.get_mut(child) {
                let glow: f32 = if near { 0.5 } else { 0.0 };
                halo.color.set_alpha(glow.max(r.excited * 0.9));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{animal_clips::ANIMAL_CLIPS, voice_clips::CLIPS};

    #[test]
    fn every_animal_has_a_call_and_a_name() {
        for animal in &FARM {
            assert!(
                ANIMAL_CLIPS.iter().any(|(n, _)| *n == animal.sound),
                "{}",
                animal.name
            );
            assert!(
                CLIPS.iter().any(|(n, _)| *n == animal.says),
                "{}",
                animal.name
            );
        }
    }
}
