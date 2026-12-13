//! Press a letter: see it big, hear its name, and meet something that starts
//! with it. Anything that isn't a letter moves on through the alphabet.

use crate::{
    Scene,
    art::{Art, INK, PALETTE, ease, flat, pick, rnd},
    emoji::{self, Emoji},
    fx::{Jelly, Kit, Particle, PopIn},
    input::Smash,
    sound::Play,
};
use bevy::prelude::*;

/// Letter, voice clip, word and picture.
pub(super) const LETTERS: [(char, &str, &str, Emoji); 26] = [
    ('A', "A", "Apple", emoji::APPLE),
    ('B', "B", "Ball", emoji::BALL),
    ('C', "C", "Cat", emoji::CAT),
    ('D', "D", "Dog", emoji::DOG),
    ('E', "E", "Elephant", emoji::ELEPHANT),
    ('F', "F", "Fish", emoji::FISH),
    ('G', "G", "Giraffe", emoji::GIRAFFE),
    ('H', "H", "Horse", emoji::HORSE),
    ('I', "I", "Ice cream", emoji::ICE_CREAM),
    ('J', "J", "Juice", emoji::JUICE),
    ('K', "K", "Kangaroo", emoji::KANGAROO),
    ('L', "L", "Lion", emoji::LION),
    ('M', "M", "Monkey", emoji::MONKEY),
    ('N', "N", "Nose", emoji::NOSE),
    ('O', "O", "Octopus", emoji::OCTOPUS),
    ('P', "P", "Pig", emoji::PIG),
    ('Q', "Q", "Queen", emoji::QUEEN),
    ('R', "R", "Rabbit", emoji::RABBIT),
    ('S', "S", "Sun", emoji::SUN),
    ('T', "T", "Tiger", emoji::TIGER),
    ('U', "U", "Umbrella", emoji::UMBRELLA),
    ('V', "V", "Violin", emoji::VIOLIN),
    ('W', "W", "Whale", emoji::WHALE),
    ('X', "X", "Box", emoji::BOX),
    ('Y', "Y", "Yo-yo", emoji::YOYO),
    ('Z', "Z", "Zebra", emoji::ZEBRA),
];

/// A letter stays at least this long. The longest clip takes 1.7 seconds, and
/// cutting it off would cut off the lesson.
const MIN_SHOW: f32 = 1.9;

#[derive(Resource, Default)]
struct Page {
    index: usize,
    age: f32,
    /// Pages turned so far. Each page lies on top of the one before.
    turned: u32,
    /// The last letter pressed while this page was still speaking.
    wanted: Option<usize>,
}

#[derive(Component)]
struct Shown;

/// An old page on its way out, so the screen is never empty.
#[derive(Component)]
struct Leaving(f32);

#[derive(Component)]
struct Strip(usize);

pub fn plugin(app: &mut App) {
    app.init_resource::<Page>()
        .add_systems(OnEnter(Scene::Letters), open)
        .add_systems(
            Update,
            (press, leave, strip)
                .chain()
                .run_if(in_state(Scene::Letters)),
        );
}

fn color_of(index: usize) -> Color {
    PALETTE[index % PALETTE.len()]
}

fn open(mut kit: Kit, mut page: ResMut<Page>) {
    let scene = || DespawnOnExit(Scene::Letters);
    kit.commands.spawn((
        scene(),
        kit.art
            .backdrop(Color::srgb(0.16, 0.20, 0.45), Color::srgb(0.24, 0.42, 0.68)),
    ));
    for (i, (c, ..)) in LETTERS.iter().enumerate() {
        kit.commands.spawn((
            scene(),
            Strip(i),
            kit.art.text(*c, 58.0, color_of(i)),
            Transform::from_xyz(0.0, -kit.view.half.y + 70.0, 1.0),
        ));
    }
    *page = Page::default();
    show(&mut kit, 0, 0);
}

fn show(kit: &mut Kit, index: usize, turned: u32) {
    let z = 10.0 + (turned % 100) as f32 * 0.2;
    let (letter, _, word, picture) = LETTERS[index];
    let big = format!("{letter}{}", letter.to_ascii_lowercase());
    // Fits side by side on any screen shape.
    let side = (kit.view.half.x * 0.46).min(440.0);
    let mut spawn = |at: Vec3, delay: f32| {
        kit.commands
            .spawn((
                Shown,
                DespawnOnExit(Scene::Letters),
                PopIn::after(delay),
                Jelly::default(),
                Transform::from_translation(at).with_scale(flat(0.0)),
                Visibility::default(),
            ))
            .id()
    };
    let left = spawn(Vec3::new(-side, 90.0, z), 0.0);
    let right = spawn(Vec3::new(side, 90.0, z), 0.06);
    let below = spawn(Vec3::new(0.0, -315.0, z), 0.12);

    let art = &kit.art;
    let card = Vec2::new((side * 1.8).min(740.0), 560.0);
    let panel = |art: &Art| {
        (
            art.card(card, Color::srgba(1.0, 1.0, 1.0, 0.95)),
            Transform::from_xyz(0.0, 0.0, -0.1),
        )
    };
    // "Mm" and "Ww" are wide, so leave them some room.
    let size = (side * 0.85).min(360.0);
    let (letter_card, letter_text) = (panel(art), art.text(big, size, INK[index % INK.len()]));
    let (picture_card, picture) = (panel(art), art.emoji(picture, (side * 1.1).min(440.0)));
    let word = art.text(word, 120.0, Color::WHITE);
    kit.commands.entity(left).with_children(|p| {
        p.spawn(letter_card);
        p.spawn((letter_text, Transform::from_xyz(0.0, 15.0, 0.0)));
    });
    kit.commands.entity(right).with_children(|p| {
        p.spawn(picture_card);
        p.spawn((picture, Transform::default()));
    });
    kit.commands
        .entity(below)
        .with_child((word, Transform::default()));
}

fn press(
    mut kit: Kit,
    mut page: ResMut<Page>,
    mut smashes: MessageReader<Smash>,
    mut shown: Query<(Entity, &mut Jelly), With<Shown>>,
) {
    page.age += kit.dt();
    let ready = page.age >= MIN_SHOW;
    let mut turn = page.wanted.filter(|_| ready);
    for smash in smashes.read() {
        let letter = smash.letter().map(|c| (c as u8 - b'A') as usize);
        // Something held down wiggles the page but doesn't turn it.
        if ready && turn.is_none() && !smash.held {
            turn = Some(letter.unwrap_or((page.index + 1) % LETTERS.len()));
            continue;
        }
        // Too soon for a new page: toss a picture in the air, and remember
        // which letter was asked for.
        if !smash.held {
            page.wanted = letter.or(page.wanted);
        }
        let toss = Particle {
            gravity: 1000.0,
            spin: rnd(-3.0, 3.0),
            ..Particle::new(Vec2::new(rnd(-200.0, 200.0), rnd(500.0, 900.0)), 1.5)
        };
        let sprite = match letter {
            Some(i) => kit.art.emoji(LETTERS[i].3, 120.0),
            None => kit.art.emoji(pick(&[emoji::STAR, emoji::HEART]), 100.0),
        };
        kit.particle_with(smash.pos, 45.0, sprite, toss);
        kit.play(Play::Note((smash.pos.x.abs() / 120.0) as usize + 3));
        for (_, mut jelly) in &mut shown {
            jelly.poke();
        }
    }
    if let Some(index) = turn {
        *page = Page {
            index,
            age: 0.0,
            turned: page.turned + 1,
            wanted: None,
        };
        for (entity, _) in &shown {
            kit.commands
                .entity(entity)
                .remove::<(Shown, PopIn, Jelly)>()
                .insert(Leaving(0.0));
        }
        show(&mut kit, index, page.turned);
        let side = (kit.view.half.x * 0.46).min(440.0);
        kit.burst(Vec2::new(-side, 90.0), 18, 800.0, color_of(index));
        kit.play(Play::Chime);
        kit.play(Play::Say(LETTERS[index].1));
    }
}

/// Old pages drop away behind the new one.
fn leave(mut kit: Kit, mut old: Query<(Entity, &mut Leaving, &mut Transform)>) {
    for (entity, mut l, mut at) in &mut old {
        l.0 += kit.dt() * 3.0;
        at.translation.y -= l.0 * 2600.0 * kit.dt();
        at.scale = flat((1.0 - l.0 * 0.5).max(0.0));
        if l.0 >= 1.0 {
            kit.commands.entity(entity).try_despawn();
        }
    }
}

/// The alphabet along the bottom, with the current letter standing tall.
fn strip(kit: Kit, page: Res<Page>, mut letters: Query<(&Strip, &mut Transform, &mut TextColor)>) {
    let gap = (kit.view.half.x * 2.0 - 80.0) / 26.0;
    for (s, mut at, mut color) in &mut letters {
        let current = s.0 == page.index;
        let small = (gap / 68.0).min(1.0);
        let goal = if current { small * 1.6 } else { small };
        let size = at.scale.x + (goal - at.scale.x) * ease(12.0, kit.dt());
        at.scale = flat(size);
        at.translation.x = (s.0 as f32 - 12.5) * gap;
        // The current letter hops up, clear of its neighbours.
        at.translation.y = -kit.view.half.y + 58.0 + (size - small) * 95.0;
        at.translation.z = if current { 3.0 } else { 1.0 };
        color.0 = color_of(s.0).with_alpha(if current { 1.0 } else { 0.55 });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_alphabet_is_in_order() {
        for (i, (c, clip, word, _)) in LETTERS.iter().enumerate() {
            assert_eq!(*c as usize, 'A' as usize + i);
            assert_eq!(*clip, c.to_string());
            assert!(word.to_uppercase().contains(*c));
        }
    }
}
