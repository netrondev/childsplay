//! Press a number and that many animals hop in, counted one by one. Any other
//! key, click or button counts one higher.

use super::{ANIMALS, TREATS};
use crate::{
    Scene,
    art::{INK, PALETTE, flat, pick, rnd},
    emoji::{self, Emoji},
    fx::{Jelly, Kit, Particle, PopIn},
    input::Smash,
    sound::Play,
};
use bevy::prelude::*;

const SPOKEN: [&str; 11] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"];
const FIRST: f32 = 0.9;
/// Long enough to say "seven" in full.
const BEAT: f32 = 0.85;

#[derive(Resource)]
struct Count {
    number: usize,
    /// How many have arrived so far.
    shown: usize,
    age: f32,
    picture: Emoji,
    /// The last number pressed while this one was still being counted.
    wanted: Option<usize>,
}

#[derive(Component)]
struct Page;

#[derive(Component)]
struct Counted;

#[derive(Component)]
struct Numeral;

pub fn plugin(app: &mut App) {
    app.insert_resource(Count {
        number: 0,
        shown: 0,
        age: 0.0,
        picture: emoji::CHICK,
        wanted: None,
    })
    .add_systems(OnEnter(Scene::Numbers), open)
    .add_systems(
        Update,
        (press, arrive).chain().run_if(in_state(Scene::Numbers)),
    );
}

fn open(mut kit: Kit, mut count: ResMut<Count>) {
    let scene = || DespawnOnExit(Scene::Numbers);
    kit.commands.spawn((
        scene(),
        kit.art
            .backdrop(Color::srgb(0.13, 0.50, 0.52), Color::srgb(0.40, 0.76, 0.62)),
    ));
    for _ in 0..26 {
        let at = kit.spot() * 1.2;
        kit.commands.spawn((
            scene(),
            kit.art.shape(
                &kit.art.disc,
                rnd(60.0, 240.0),
                Color::srgba(1.0, 1.0, 1.0, 0.05),
            ),
            Transform::from_translation(at.extend(-90.0)),
        ));
    }
    turn_to(&mut kit, &mut count, 1);
    // Let the voice finish "Let's count!" first.
    count.age = -0.35;
}

/// The middle of the numeral, left of the animals.
fn numeral_x(kit: &Kit) -> f32 {
    -kit.view.half.x * 0.60
}

fn turn_to(kit: &mut Kit, count: &mut Count, number: usize) {
    let color = PALETTE[number % PALETTE.len()];
    let ink = INK[number % INK.len()];
    let picture = if number.is_multiple_of(2) {
        pick(&ANIMALS).0
    } else {
        pick(&TREATS)
    };
    *count = Count {
        number,
        shown: 0,
        age: 0.0,
        picture,
        wanted: None,
    };
    let size = (kit.view.half.x * 0.55).min(520.0);
    let width = kit.view.half.x * 0.62;
    let card = Vec2::new(width, (width * 1.55).min(760.0));
    let at = Vec3::new(numeral_x(kit), 40.0, 5.0);
    kit.commands.spawn((
        Page,
        Numeral,
        DespawnOnExit(Scene::Numbers),
        PopIn::default(),
        Jelly::default(),
        kit.art.card(card, Color::srgba(1.0, 1.0, 1.0, 0.95)),
        Transform::from_translation(at).with_scale(flat(0.0)),
        children![(
            kit.art.text(
                number.to_string(),
                if number > 9 { size * 0.8 } else { size },
                ink
            ),
            Transform::from_xyz(0.0, 10.0, 0.1)
        )],
    ));
    // One dot per animal still to come, so the amount is visible at a glance.
    for i in 0..number {
        kit.commands.spawn((
            Page,
            DespawnOnExit(Scene::Numbers),
            kit.art.shape(
                &kit.art.disc,
                spacing(kit) * 0.82,
                Color::srgba(0.0, 0.0, 0.0, 0.12),
            ),
            Transform::from_translation(place(kit, i, number).extend(4.0)),
        ));
    }
    kit.burst(at.truncate(), 16, 700.0, color);
    kit.play(Play::Chime);
    // With one animal the numeral and the count would say the same thing twice.
    if number != 1 {
        kit.play(Play::Say(SPOKEN[number]));
    }
}

fn spacing(kit: &Kit) -> f32 {
    (kit.view.half.x * 1.15 / 4.0).min(250.0)
}

/// Neat rows of up to four, centred in the right-hand part of the screen.
fn place(kit: &Kit, i: usize, total: usize) -> Vec2 {
    let columns = match total {
        0..=3 => total.max(1),
        4 => 2,
        5..=6 => 3,
        _ => 4,
    };
    let rows = total.div_ceil(columns);
    let (col, row) = (i % columns, i / columns);
    let in_row = if row + 1 == rows {
        total - row * columns
    } else {
        columns
    };
    let gap = spacing(kit);
    Vec2::new(
        kit.view.half.x * 0.34 + (col as f32 - (in_row as f32 - 1.0) / 2.0) * gap,
        40.0 - (row as f32 - (rows as f32 - 1.0) / 2.0) * gap,
    )
}

fn arrive(mut kit: Kit, mut count: ResMut<Count>, mut numeral: Query<&mut Jelly, With<Numeral>>) {
    count.age += kit.dt();
    if count.shown >= count.number || count.age < FIRST + BEAT * count.shown as f32 {
        return;
    }
    let at = place(&kit, count.shown, count.number);
    count.shown += 1;
    kit.commands.spawn((
        Page,
        Counted,
        DespawnOnExit(Scene::Numbers),
        PopIn::default(),
        Jelly::default(),
        kit.art.emoji(count.picture, spacing(&kit) * 0.88),
        Transform::from_translation(at.extend(10.0)).with_scale(flat(0.0)),
    ));
    kit.ripple(at, Color::WHITE);
    kit.play(Play::Note(count.shown + 2));
    kit.play(Play::Say(SPOKEN[count.shown]));
    if count.shown == count.number {
        for mut jelly in &mut numeral {
            jelly.poke();
        }
        if count.number >= 5 {
            let x = kit.view.half.x * 0.34;
            kit.confetti(Vec2::new(x, -200.0), 36, &[emoji::STAR, count.picture]);
            kit.play(Play::Tada);
        }
    }
}

fn press(
    mut kit: Kit,
    mut count: ResMut<Count>,
    mut smashes: MessageReader<Smash>,
    pages: Query<Entity, With<Page>>,
    mut counted: Query<&mut Jelly, With<Counted>>,
) {
    // A count always runs to the end, or a child hammering the number row would
    // only ever hear "seven, one, two, seven". The last number pressed is next.
    let ready = count.age > FIRST + BEAT * count.number as f32 + 0.5;
    let mut turn = count.wanted.filter(|_| ready);
    for smash in smashes.read() {
        let digit = smash.digit().map(|d| d as usize);
        if ready && turn.is_none() && !smash.held {
            turn = Some(digit.unwrap_or(count.number % 10 + 1));
            continue;
        }
        if !smash.held {
            count.wanted = digit.or(count.wanted);
        }
        let toss = Particle {
            gravity: 1000.0,
            spin: rnd(-4.0, 4.0),
            ..Particle::new(Vec2::new(rnd(-200.0, 200.0), rnd(500.0, 900.0)), 1.4)
        };
        let star = kit.art.emoji(emoji::STAR, 90.0);
        kit.particle_with(smash.pos, 45.0, star, toss);
        kit.play(Play::Drum(smash.pos.x.abs() as usize % 4));
        for mut jelly in &mut counted {
            jelly.poke();
        }
    }
    if let Some(number) = turn {
        for page in &pages {
            kit.commands.entity(page).try_despawn();
        }
        turn_to(&mut kit, &mut count, number);
    }
}
