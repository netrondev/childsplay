//! A video call with animals. Every key lets somebody talk, and the buttons
//! along the bottom work like the real ones.

use super::work::{
    BLUE, Brush, Cut, DARK, GREEN, Hover, RED, Screen, Stage, WHITE, hover, key_cap, read_aloud,
    title_case,
};
use crate::{
    Scene,
    art::{PALETTE, ease, flat, rnd},
    emoji::{self, Emoji},
    fx::{Kit, Particle},
    input::{Kind, Smash},
    sound::Play,
};
use bevy::{prelude::*, sprite::Anchor};
use std::f32::consts::{PI, TAU};

/// Everybody with a real recording, by its name.
const FRIENDS: [(Emoji, &str); 15] = [
    (emoji::COW, "cow"),
    (emoji::CAT, "cat"),
    (emoji::LION, "lion"),
    (emoji::PIG, "pig"),
    (emoji::OWL, "owl"),
    (emoji::DOG, "dog"),
    (emoji::SHEEP, "sheep"),
    (emoji::ELEPHANT, "elephant"),
    (emoji::FROG, "frog"),
    (emoji::ROOSTER, "rooster"),
    (emoji::HORSE, "horse"),
    (emoji::MONKEY, "monkey"),
    (emoji::DONKEY, "donkey"),
    (emoji::HEN, "hen"),
    (emoji::BEE, "bee"),
];

/// Five friends, and the child in the last tile.
const TILES: usize = 6;
const ME: usize = TILES - 1;
const TALK_SECONDS: f32 = 1.5;
const JOIN_SECONDS: f32 = 0.7;
/// After this many turns somebody new joins the call.
const TURNS_PER_FRIEND: usize = 12;

/// After this many turns without a new slide, sharing stops by itself.
const TURNS_PER_SLIDE: usize = 8;

const REACTIONS: [Emoji; 5] = [
    emoji::THUMBS_UP,
    emoji::HEART,
    emoji::LAUGH,
    emoji::PARTY,
    emoji::CLAP,
];

/// What a shared screen shows: a title, a picture, and how many of them are in
/// each column. Without columns it is one big picture.
const SLIDES: [(&str, Emoji, &[usize]); 9] = [
    ("Cookies we ate this week", emoji::COOKIE, &[1, 2, 3, 4, 5]),
    ("Look, a rainbow!", emoji::RAINBOW, &[]),
    ("Puddles we jumped in", emoji::DUCK, &[2, 5, 3]),
    ("Today's lunch", emoji::PIZZA, &[5, 4, 3, 2, 1]),
    ("My new dinosaur", emoji::DINOSAUR, &[]),
    ("Our plan: go to the moon", emoji::ROCKET, &[1, 3, 5, 3, 1]),
    ("Who wants cake?", emoji::CAKE, &[2, 4]),
    ("The house we built", emoji::HOUSE, &[]),
    ("Balls we lost", emoji::BALL, &[3, 1, 4, 2]),
];

/// The title and the numbers of a slide, read aloud.
fn slide_voice(index: usize) -> Play {
    match read_aloud(SLIDES[index % SLIDES.len()].0) {
        Some(Play::Say(name)) => Play::Tell(name),
        _ => Play::Chime,
    }
}

#[derive(Clone, Copy, Debug)]
enum Button {
    Tile(usize),
    Mic,
    Camera,
    Hand,
    React(usize),
    Share,
    Slide,
    Leave,
    Nothing,
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    /// The phone rings, and friends pick up one by one.
    Ringing(f32),
    Talking,
    Leaving(f32),
}

/// Hanging up works once everybody has had a moment to talk. Before that, the
/// others just wave.
const LEAVE_AFTER: f32 = 8.0;
/// A muted microphone and a closed camera come back by themselves.
const OFF_SECONDS: f32 = 6.0;
/// Keys can switch them off this often. Mashing would keep them off otherwise.
const SWITCH_AGAIN: f32 = 16.0;
const SLIDES_IN_A_ROW: usize = 3;
/// When somebody else shares their screen, if the child doesn't.
const TURNS_UNTIL_SLIDE: usize = 14;

#[derive(Resource)]
struct Call {
    phase: Phase,
    /// Which friend is in each tile.
    friends: [usize; ME],
    joined: usize,
    next_friend: usize,
    turns: usize,
    /// Seconds each tile keeps talking.
    talking: [f32; TILES],
    /// Seconds since everybody joined.
    since_start: f32,
    /// Since somebody sent a reaction.
    since_react: f32,
    /// Seconds since the microphone or the camera was touched.
    since_off: f32,
    /// Seconds until a friend answers the child.
    reply: Option<f32>,
    muted: bool,
    camera: bool,
    hand: bool,
    slide: Option<usize>,
    /// Turns since the last slide.
    since_slide: usize,
    next_slide: usize,
    /// How many slides were shown since somebody started sharing.
    shown: usize,
    /// Pictures of the tiles: painted again when something changes.
    screen: Screen<Button>,
    stale: bool,
}

impl Default for Call {
    fn default() -> Self {
        Self {
            phase: Phase::Ringing(0.0),
            friends: [0, 1, 2, 3, 4],
            joined: 0,
            next_friend: ME,
            turns: 0,
            talking: [0.0; TILES],
            since_start: 0.0,
            since_react: 1.0,
            since_off: SWITCH_AGAIN,
            reply: None,
            muted: false,
            camera: true,
            hand: false,
            slide: None,
            since_slide: 0,
            next_slide: 0,
            shown: 0,
            screen: default(),
            stale: true,
        }
    }
}

impl Call {
    /// The time starts when the first one goes off, not with every press.
    fn touch_switch(&mut self) {
        if !self.muted && self.camera {
            self.since_off = 0.0;
        }
    }
}

impl Hover for Call {
    type Button = Button;
    const SCENE: Scene = Scene::Call;
    fn screens(&self) -> Vec<&Screen<Button>> {
        vec![&self.screen]
    }
}

/// Somebody's face, which moves by itself on top of the painted tile.
#[derive(Component)]
struct Face {
    tile: usize,
    hop: f32,
    age: f32,
    shown: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Call>()
        .add_systems(
            OnEnter(Scene::Call),
            |mut kit: Kit, mut call: ResMut<Call>| {
                *call = Call {
                    next_slide: call.next_slide,
                    ..default()
                };
                kit.play(Play::Ring);
            },
        )
        .add_systems(
            Update,
            (press, pass_time, paint, move_faces, hover::<Call>)
                .chain()
                .run_if(in_state(Scene::Call)),
        );
}

/// The tile of one person, in the grid or in the strip beside a shared screen.
fn tile_area(stage: &Stage, tile: usize, sharing: bool) -> Rect {
    let mut room = stage.rect();
    room.cut_top(64.0);
    room.cut_bottom(138.0);
    let room = Rect::from_center_size(room.center(), room.size() - Vec2::splat(20.0));
    let cell = if sharing {
        let mut room = room;
        room.cut_right(540.0).cell(tile, 2, 3)
    } else {
        room.cell(tile, 3, 2)
    };
    Rect::from_center_size(cell.center(), cell.size() - Vec2::splat(16.0))
}

fn press(
    mut kit: Kit,
    mut call: ResMut<Call>,
    mut smashes: MessageReader<Smash>,
    mut faces: Query<&mut Face>,
) {
    let stage = Stage::new(&kit.view);
    let call = &mut *call;
    let mut caps = stage.rect();
    // Over the buttons, where they hide nobody's face.
    caps.min.y -= 90.0;
    for smash in smashes.read() {
        if smash.is_stick() {
            continue;
        }
        let pointing = smash.is_pointing();
        kit.play(if pointing { Play::Tick } else { Play::Key });
        match &mut call.phase {
            // Impatient callers get through sooner.
            Phase::Ringing(t) => {
                *t += JOIN_SECONDS * 0.6;
                kit.ripple(smash.pos, smash.who.color());
                kit.play(Play::Note(call.joined + 4));
                key_cap(&mut kit, smash, caps);
                continue;
            }
            Phase::Leaving(_) => {
                wave(&mut kit, smash.pos, emoji::WAVE, 2);
                kit.play(Play::Note(6));
                continue;
            }
            Phase::Talking => {}
        }

        let sharing = call.slide.is_some();
        let calm = call.since_off >= SWITCH_AGAIN;
        let button = if pointing {
            kit.ripple(smash.pos, smash.who.color());
            call.screen
                .hit(stage.local(smash.pos))
                .unwrap_or(Button::Nothing)
        } else if let Kind::Key { code, .. } = smash.kind {
            key_cap(&mut kit, smash, caps);
            match (code, smash.digit()) {
                (KeyCode::Space, _) => Button::Tile(ME),
                (KeyCode::Enter | KeyCode::NumpadEnter, _) if sharing => Button::Slide,
                (KeyCode::Enter | KeyCode::NumpadEnter, _) => Button::Share,
                (_, Some(d)) => Button::React(d as usize),
                (KeyCode::KeyM, _) if !smash.held && (call.muted || calm) => Button::Mic,
                (KeyCode::KeyC, _) if !smash.held && (!call.camera || calm) => Button::Camera,
                (KeyCode::KeyH, _) if !smash.held => Button::Hand,
                _ => Button::Tile(nearest_tile(smash.pos / kit.view.half, sharing)),
            }
        } else {
            Button::Nothing
        };
        // Holding a mouse button must not switch things on and off.
        let button = match button {
            Button::Tile(_) | Button::React(_) => button,
            _ if smash.held || smash.kind == Kind::Wheel => Button::React(1),
            _ => button,
        };

        match button {
            Button::Tile(ME) => {
                if call.muted {
                    kit.play(Play::Say("muted"));
                    hop(&mut faces, 99);
                } else {
                    kit.play(Play::Giggle);
                    talk(&mut kit, call, &mut faces, &stage, ME);
                    call.reply.get_or_insert(0.8);
                }
            }
            Button::Tile(i) => {
                kit.play(Play::Animal(FRIENDS[call.friends[i]].1));
                talk(&mut kit, call, &mut faces, &stage, i);
                call.turns += 1;
                call.since_slide += 1;
                if sharing && call.since_slide >= TURNS_PER_SLIDE {
                    // Back to everybody's big faces.
                    call.slide = None;
                    call.stale = true;
                    kit.play(Play::Whoosh);
                }
                if !sharing && call.since_slide >= TURNS_UNTIL_SLIDE {
                    kit.play(slide_voice(call.next_slide));
                    call.slide = Some(call.next_slide % SLIDES.len());
                    call.next_slide += 1;
                    call.shown = 1;
                    call.since_slide = 0;
                    call.stale = true;
                    kit.play(Play::Chime);
                }
                if call.turns >= TURNS_PER_FRIEND {
                    call.turns = 0;
                    swap_friend(&mut kit, call, &mut faces, (i + 2) % ME);
                }
            }
            Button::Mic => {
                call.touch_switch();
                call.muted = !call.muted;
                call.stale = true;
                kit.play(if call.muted { Play::Drum(0) } else { Play::Pop });
            }
            Button::Camera => {
                call.touch_switch();
                call.camera = !call.camera;
                call.stale = true;
                kit.play(Play::Pop);
            }
            Button::Hand => {
                call.hand = !call.hand;
                call.stale = true;
                kit.play(Play::Boing);
            }
            Button::React(i) => {
                let picture = REACTIONS[i % REACTIONS.len()];
                kit.play(Play::Pop);
                // With everybody pressing at once, one picture each is plenty.
                let crowded = call.since_react < 0.6;
                let one = rnd(0.0, TILES as f32 - 0.01) as usize;
                if !crowded {
                    call.since_react = 0.0;
                }
                for tile in (0..TILES).filter(|t| !crowded || *t == one) {
                    // Small beside a shared screen, and never over the faces.
                    let k = if sharing { 0.6 } else { 1.0 };
                    let area = tile_area(&stage, tile, sharing);
                    let at = Vec2::new(area.max.x - 80.0 * k, area.center().y);
                    wave_sized(&mut kit, stage.world(at), picture, 1, k * stage.scale);
                }
                hop(&mut faces, 99);
            }
            Button::Share => {
                call.slide = match call.slide {
                    Some(_) => None,
                    None => {
                        kit.play(slide_voice(call.next_slide));
                        call.next_slide += 1;
                        Some((call.next_slide - 1) % SLIDES.len())
                    }
                };
                call.shown = 1;
                call.since_slide = 0;
                call.stale = true;
                kit.play(Play::Whoosh);
            }
            // Then back to everybody's big faces.
            Button::Slide if call.shown >= SLIDES_IN_A_ROW => {
                call.slide = None;
                call.since_slide = 0;
                call.stale = true;
                kit.play(Play::Whoosh);
                hop(&mut faces, 99);
            }
            Button::Slide => {
                call.shown += 1;
                // Somebody reads it out.
                let friend = call.next_slide % ME;
                talk(&mut kit, call, &mut faces, &stage, friend);
                kit.play(slide_voice(call.next_slide));
                call.slide = Some(call.next_slide % SLIDES.len());
                call.next_slide += 1;
                call.since_slide = 0;
                call.stale = true;
                kit.play(Play::Chime);
                hop(&mut faces, 99);
            }
            Button::Leave => {
                kit.play(Play::Say("bye"));
                if call.since_start < LEAVE_AFTER {
                    hop(&mut faces, 99);
                } else {
                    call.phase = Phase::Leaving(0.0);
                    call.slide = None;
                    call.stale = true;
                }
                for tile in 0..TILES {
                    let at = tile_area(&stage, tile, call.slide.is_some()).center();
                    wave(&mut kit, stage.world(at), emoji::WAVE, 1);
                }
            }
            Button::Nothing => {
                let note = (smash.pos.x.abs() / 110.0) as usize;
                kit.play(Play::Note(note));
                kit.burst(smash.pos, 6, 350.0, smash.who.color());
            }
        }
    }
}

/// The tile at the key's place on the keyboard (-1 to 1 both ways).
fn nearest_tile(spot: Vec2, sharing: bool) -> usize {
    let (columns, rows) = if sharing { (2, 3) } else { (3, 2) };
    let part = |x: f32, n: usize| ((x * 0.5 + 0.5) * n as f32).clamp(0.0, n as f32 - 1.0) as usize;
    part(-spot.y, rows) * columns + part(spot.x, columns)
}

fn talk(kit: &mut Kit, call: &mut Call, faces: &mut Query<&mut Face>, stage: &Stage, tile: usize) {
    // One at a time, so that it is clear who is making the sound.
    for left in &mut call.talking {
        *left = left.min(0.2);
    }
    call.talking[tile] = TALK_SECONDS;
    call.stale = true;
    hop(faces, tile);
    let area = tile_area(stage, tile, call.slide.is_some());
    let at = stage.world(Vec2::new(area.max.x - 80.0, area.center().y));
    let k = if call.slide.is_some() { 0.6 } else { 1.0 };
    wave_sized(kit, at, emoji::NOTE, 1, k);
}

/// Makes one face jump, or everybody's for a number past the last tile.
fn hop(faces: &mut Query<&mut Face>, tile: usize) {
    for mut face in faces {
        if face.tile == tile || tile >= TILES {
            face.hop = 1.0;
        }
    }
}

/// Pictures floating up.
fn wave(kit: &mut Kit, at: Vec2, picture: Emoji, count: usize) {
    wave_sized(kit, at, picture, count, 1.0);
}

fn wave_sized(kit: &mut Kit, at: Vec2, picture: Emoji, count: usize, k: f32) {
    for _ in 0..count {
        let sprite = kit.art.emoji(picture, rnd(80.0, 120.0) * k);
        let drift = Particle {
            spin: rnd(-0.6, 0.6),
            ..Particle::new(Vec2::new(rnd(-20.0, 20.0), rnd(170.0, 300.0)), 1.3)
        };
        kit.particle_with(at + Vec2::X * rnd(-25.0, 25.0) * k, 36.0, sprite, drift);
    }
}

/// Somebody new joins in the place of somebody else.
fn swap_friend(kit: &mut Kit, call: &mut Call, faces: &mut Query<&mut Face>, tile: usize) {
    // Nobody can be in the call twice.
    while call.friends.contains(&(call.next_friend % FRIENDS.len())) {
        call.next_friend += 1;
    }
    call.friends[tile] = call.next_friend % FRIENDS.len();
    call.next_friend += 1;
    call.talking[tile] = TALK_SECONDS;
    call.stale = true;
    // The face is replaced when the tile is painted.
    for mut face in faces {
        if face.tile == tile {
            face.tile = TILES;
        }
    }
    kit.play(Play::Ding);
}

fn pass_time(mut kit: Kit, mut call: ResMut<Call>, mut faces: Query<&mut Face>) {
    let dt = kit.dt();
    let call = &mut *call;
    for left in &mut call.talking {
        if *left > 0.0 {
            *left -= dt;
            // The green frame goes out again.
            call.stale |= *left <= 0.0;
        }
    }
    match &mut call.phase {
        Phase::Ringing(t) => {
            *t += dt;
            if *t >= JOIN_SECONDS * (call.joined + 2) as f32 {
                call.joined += 1;
                call.stale = true;
                kit.play(Play::Ding);
                if call.joined >= TILES {
                    call.phase = Phase::Talking;
                }
            }
        }
        Phase::Leaving(t) => {
            *t += dt;
            if *t >= 1.8 {
                let first = call.next_friend;
                *call = Call {
                    // This time most of them are already there.
                    phase: Phase::Ringing(JOIN_SECONDS * 3.0),
                    friends: std::array::from_fn(|i| (first + i) % FRIENDS.len()),
                    next_friend: first + ME,
                    next_slide: call.next_slide,
                    screen: std::mem::take(&mut call.screen),
                    ..default()
                };
                kit.play(Play::Ring);
            }
        }
        Phase::Talking => {
            if let Some(left) = &mut call.reply {
                *left -= dt;
                if *left <= 0.0 {
                    call.reply = None;
                    let friend = rnd(0.0, ME as f32 - 0.01) as usize;
                    let stage = Stage::new(&kit.view);
                    kit.play(Play::Animal(FRIENDS[call.friends[friend]].1));
                    talk(&mut kit, call, &mut faces, &stage, friend);
                }
            }
            call.since_start += dt;
            call.since_react += dt;
            call.since_off += dt;
            if (call.muted || !call.camera) && call.since_off > OFF_SECONDS {
                (call.muted, call.camera, call.stale) = (false, true, true);
                kit.play(Play::Pop);
            }
        }
    }
}

fn paint(mut kit: Kit, mut call: ResMut<Call>, faces: Query<(Entity, &Face)>) {
    if !std::mem::take(&mut call.stale) && !kit.view.is_changed() {
        return;
    }
    let stage = Stage::new(&kit.view);
    let call = &mut *call;
    let here = |tile: usize| {
        let there = if tile == ME { 0 } else { tile + 1 };
        there < call.joined && !matches!(call.phase, Phase::Leaving(_))
    };
    let seen = |tile: usize| here(tile) && (tile != ME || call.camera);

    // Faces come and go with their owners.
    for (entity, face) in &faces {
        if !seen(face.tile) {
            kit.commands.entity(entity).try_despawn();
        }
    }
    for tile in 0..TILES {
        if !seen(tile) || faces.iter().any(|(_, f)| f.tile == tile) {
            continue;
        }
        let picture = match call.friends.get(tile) {
            Some(friend) => FRIENDS[*friend].0,
            None => emoji::CHILD,
        };
        let sprite = kit.art.emoji(picture, 290.0);
        kit.commands.spawn((
            Face {
                tile,
                hop: 1.0,
                age: tile as f32,
                shown: 0.0,
            },
            DespawnOnExit(Scene::Call),
            sprite,
            Transform::from_xyz(0.0, 0.0, 10.0 + tile as f32 * 0.1).with_scale(flat(0.0)),
        ));
    }

    let here: [bool; TILES] = std::array::from_fn(here);
    let (phase, friends, talking) = (call.phase, call.friends, call.talking);
    let (muted, camera, hand, slide) = (call.muted, call.camera, call.hand, call.slide);
    call.screen.paint(&mut kit, Scene::Call, 1.0, |b| {
        b.put(
            Vec2::ZERO,
            Sprite::from_color(Color::srgb(0.10, 0.11, 0.15), stage.size),
        );
        b.hit(stage.rect(), Button::Nothing);
        paint_head(b, &stage, phase);
        if let Some(i) = slide {
            paint_slide(b, &stage, i);
        }
        for tile in 0..TILES {
            let area = tile_area(&stage, tile, slide.is_some());
            let name = match friends.get(tile) {
                Some(friend) => title_case(FRIENDS[*friend].1),
                None => "Me".into(),
            };
            let picture = friends.get(tile).map_or(emoji::CHILD, |f| FRIENDS[*f].0);
            if talking[tile] > 0.0 && here[tile] {
                let edge = Rect::from_center_size(area.center(), area.size() + 14.0);
                b.panel(edge, 32.0, PALETTE[3]);
            }
            paint_room(b, area, tile, here[tile]);
            b.hit(area, Button::Tile(tile));
            if !here[tile] {
                let wait = match phase {
                    Phase::Leaving(_) => "Bye bye!",
                    _ => "Calling...",
                };
                // Grey until they pick up.
                b.emoji(area.center() + Vec2::Y * 24.0, 150.0, picture)
                    .entry::<Sprite>()
                    .and_modify(|mut s| s.color = Color::srgba(0.5, 0.5, 0.6, 0.45));
                b.text(
                    area.center() - Vec2::Y * 92.0,
                    Anchor::CENTER,
                    32.0,
                    Color::srgb(0.72, 0.75, 0.84),
                    wait,
                );
            } else if tile == ME && !camera {
                b.disc(area.center(), 190.0, PALETTE[6]);
                b.text(area.center(), Anchor::CENTER, 84.0, WHITE, "Me");
            }
            // The name in the corner, with a microphone.
            let quiet = tile == ME && muted;
            let label = Rect::from_corners(
                area.min + Vec2::splat(14.0),
                area.min + Vec2::new(74.0 + name.len() as f32 * 17.0, 62.0),
            );
            b.panel(label, 12.0, Color::srgba(0.0, 0.0, 0.0, 0.6));
            paint_mic(
                b,
                Vec2::new(label.min.x + 25.0, label.center().y),
                0.75,
                quiet,
            );
            b.text(
                Vec2::new(label.min.x + 46.0, label.center().y),
                Anchor::CENTER_LEFT,
                28.0,
                WHITE,
                name,
            );
            if tile == ME && hand && here[tile] {
                b.emoji(area.max - Vec2::splat(74.0), 110.0, emoji::HAND);
            }
        }
        paint_buttons(b, &stage, muted, camera, hand, slide.is_some());
    });
}

fn paint_head(b: &mut Brush<Button>, stage: &Stage, phase: Phase) {
    let mut all = stage.rect();
    let head = all.cut_top(64.0);
    b.lights(head);
    let title = match phase {
        Phase::Ringing(_) => "Calling your friends...",
        Phase::Talking => "Meeting with friends",
        Phase::Leaving(_) => "Goodbye!",
    };
    b.text(head.center(), Anchor::CENTER, 30.0, WHITE, title);
    if phase != Phase::Talking {
        return;
    }
    b.disc(
        Vec2::new(head.max.x - 150.0, head.center().y),
        18.0,
        PALETTE[3],
    );
    b.text(
        Vec2::new(head.max.x - 130.0, head.center().y),
        Anchor::CENTER_LEFT,
        26.0,
        WHITE,
        "LIVE",
    );
}

/// Everybody sits in their own room.
fn paint_room(b: &mut Brush<Button>, area: Rect, tile: usize, here: bool) {
    if !here {
        b.panel(area, 24.0, Color::srgb(0.17, 0.19, 0.26));
        return;
    }
    const WALLS: [usize; TILES] = [4, 1, 3, 7, 5, 6];
    let wall = PALETTE[WALLS[tile]];
    b.panel(area, 24.0, wall.mix(&WHITE, 0.45));
    // A picture on the wall and a lamp or a plant.
    let size = area.size();
    let frame = Rect::from_center_size(
        area.center() + size * Vec2::new(-0.33, 0.24),
        Vec2::new(size.x * 0.19, size.y * 0.24),
    );
    b.panel(frame, 6.0, Color::srgb(0.56, 0.38, 0.26));
    let inside = Rect::from_center_size(frame.center(), frame.size() - 14.0);
    b.panel(inside, 0.0, Color::srgb(0.95, 0.97, 1.0));
    let art = [
        emoji::HOUSE,
        emoji::SUNFLOWER,
        emoji::TREE,
        emoji::BOAT,
        emoji::STAR,
        emoji::RAINBOW,
    ][tile];
    b.emoji(inside.center(), inside.size().min_element() * 0.8, art);
    let desk = Rect::from_corners(area.min, Vec2::new(area.max.x, area.min.y + size.y * 0.15));
    b.panel(desk, 24.0, wall.darker(0.12));
    if size.x < 320.0 {
        // No space beside the name.
        return;
    }
    let thing = [
        emoji::COFFEE,
        emoji::BULB,
        emoji::TULIP,
        emoji::COOKIE,
        emoji::GLOBE,
        emoji::YOYO,
    ][tile];
    let k = (size.y / 420.0).min(size.x / 480.0).min(1.0);
    b.emoji(
        Vec2::new(
            area.max.x - 72.0 * k - 10.0,
            area.min.y + size.y * 0.15 + 22.0 * k,
        ),
        88.0 * k,
        thing,
    );
}

fn paint_slide(b: &mut Brush<Button>, stage: &Stage, index: usize) {
    let (title, picture, counts) = SLIDES[index % SLIDES.len()];
    let mut room = stage.rect();
    room.cut_top(64.0);
    room.cut_bottom(138.0);
    room.cut_right(560.0);
    let area = Rect::from_center_size(room.center(), room.size() - Vec2::splat(40.0));
    b.panel(area, 12.0, WHITE);
    b.hit(area, Button::Slide);
    // Dark enough for white letters.
    let color = PALETTE[(index * 3 + 5) % PALETTE.len()].darker(0.18);
    let mut page = area;
    let head = page.cut_top(130.0);
    b.panel(head, 0.0, color);
    b.text(
        head.center(),
        Anchor::CENTER,
        (area.width() / 17.0).min(58.0),
        if color.luminance() > 0.45 {
            DARK
        } else {
            WHITE
        },
        title,
    );
    if counts.is_empty() {
        let size = page.size().min_element() * 0.86;
        b.emoji(page.center(), size, picture);
        return;
    }
    // A chart made of pictures.
    for (i, count) in counts.iter().enumerate() {
        let cell = page.cell(i, counts.len(), 1);
        let unit = ((page.height() - 110.0) / 5.0).min(cell.width() * 0.8);
        for n in 0..*count {
            b.emoji(
                Vec2::new(cell.center().x, page.min.y + 90.0 + (n as f32 + 0.5) * unit),
                unit * 0.92,
                picture,
            );
        }
        b.text(
            Vec2::new(cell.center().x, page.min.y + 46.0),
            Anchor::CENTER,
            48.0,
            Color::srgb(0.20, 0.22, 0.30),
            count.to_string(),
        );
    }
}

/// A little drawn microphone, crossed out when it is off.
fn paint_mic(b: &mut Brush<Button>, at: Vec2, k: f32, off: bool) {
    let color = if off { PALETTE[0] } else { WHITE };
    let bar = |b: &mut Brush<Button>, y: f32, w: f32, h: f32| {
        let area = Rect::from_center_size(at + Vec2::Y * y * k, Vec2::new(w, h) * k);
        b.panel(area, w.min(h) * k / 2.0, color);
    };
    bar(b, 7.0, 16.0, 28.0);
    bar(b, -13.0, 4.0, 10.0);
    bar(b, -19.0, 20.0, 5.0);
    if off {
        let line = Sprite::from_color(color, Vec2::new(5.0, 48.0) * k);
        b.put(at, line)
            .entry::<Transform>()
            .and_modify(|mut t| t.rotation = Quat::from_rotation_z(0.7));
    }
}

fn paint_buttons(
    b: &mut Brush<Button>,
    stage: &Stage,
    muted: bool,
    camera: bool,
    hand: bool,
    sharing: bool,
) {
    let mut all = stage.rect();
    let bar = all.cut_bottom(138.0);
    b.panel(bar, 0.0, Color::srgb(0.07, 0.08, 0.11));
    let grey = Color::srgb(0.24, 0.27, 0.35);
    let off = Color::srgb(0.45, 0.16, 0.18);
    let mut buttons = vec![
        (Button::Mic, "Mic", None, if muted { off } else { grey }),
        (
            Button::Camera,
            "Camera",
            Some(emoji::VIDEO),
            if camera { grey } else { off },
        ),
        (
            Button::Hand,
            "Hand",
            Some(emoji::HAND),
            if hand { BLUE } else { grey },
        ),
        (
            Button::Share,
            "Share",
            Some(emoji::CHART),
            if sharing { GREEN } else { grey },
        ),
    ];
    for (i, picture) in REACTIONS.into_iter().enumerate() {
        buttons.push((Button::React(i), "", Some(picture), bar_color()));
    }
    buttons.push((Button::Leave, "Leave", Some(emoji::PHONE), RED));

    let wide = 142.0;
    // "Leave" stands apart, so that it isn't pressed by accident.
    let gap = 110.0;
    let last = buttons.len() - 1;
    let left = -(last as f32 * wide + gap) / 2.0;
    for (i, (action, name, picture, color)) in buttons.into_iter().enumerate() {
        let apart = if i == last { gap } else { 0.0 };
        let at = Vec2::new(left + i as f32 * wide + apart, bar.center().y);
        let spot = Rect::from_center_size(at, Vec2::new(126.0, 112.0));
        b.panel(spot, 22.0, color);
        let up = if name.is_empty() { 0.0 } else { 16.0 };
        match picture {
            Some(picture) => {
                let size = if name.is_empty() { 80.0 } else { 62.0 };
                b.emoji(at + Vec2::Y * up, size, picture);
            }
            None => paint_mic(b, at + Vec2::Y * up, 1.25, muted),
        }
        if !name.is_empty() {
            b.text(at - Vec2::Y * 36.0, Anchor::CENTER, 24.0, WHITE, name);
        }
        b.hit(Rect::from_center_size(at, Vec2::new(wide, 138.0)), action);
    }
}

fn bar_color() -> Color {
    Color::srgb(0.12, 0.14, 0.19)
}

fn move_faces(kit: Kit, call: Res<Call>, mut faces: Query<(&mut Face, &mut Transform)>) {
    let stage = Stage::new(&kit.view);
    let dt = kit.dt();
    for (mut face, mut at) in &mut faces {
        if face.tile >= TILES {
            continue;
        }
        face.age += dt;
        face.hop = (face.hop - dt * 2.6).max(0.0);
        face.shown += (1.0 - face.shown) * ease(9.0, dt);
        let area = tile_area(&stage, face.tile, call.slide.is_some());
        let size = (area.size() * Vec2::new(0.62, 0.70)).min_element() / 290.0;
        // Talking heads nod, the others just breathe.
        let talks = call.talking[face.tile] > 0.0;
        let (nod, tilt) = if talks {
            ((face.age * 16.0).sin() * 9.0, (face.age * 8.0).sin() * 0.07)
        } else {
            (
                (face.age * 2.0).sin() * 4.0,
                (face.age * 0.9 + PI).sin() * 0.03,
            )
        };
        let up = nod + (face.hop * TAU / 2.0).sin() * 34.0;
        let spot = stage.world(area.center() + Vec2::new(0.0, up + 4.0));
        at.translation.x = spot.x;
        at.translation.y = spot.y;
        at.rotation = Quat::from_rotation_z(tilt);
        at.scale = flat(size * face.shown * stage.scale);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animal_clips::ANIMAL_CLIPS;

    #[test]
    fn every_slide_is_read_aloud() {
        for (title, ..) in SLIDES {
            assert!(read_aloud(title).is_some(), "{title}");
        }
    }

    #[test]
    fn everybody_in_the_call_has_a_voice() {
        for (_, name) in FRIENDS {
            assert!(ANIMAL_CLIPS.iter().any(|(clip, _)| *clip == name), "{name}");
        }
    }

    #[test]
    fn keys_reach_every_tile() {
        let spots = [
            (-0.8, 0.5),
            (0.0, 0.5),
            (0.8, 0.5),
            (-0.8, -0.5),
            (0.0, -0.5),
            (0.8, -0.5),
        ];
        for (tile, (x, y)) in spots.into_iter().enumerate() {
            assert_eq!(nearest_tile(Vec2::new(x, y), false), tile);
        }
        assert_eq!(nearest_tile(Vec2::splat(9.0), false), 2);
        // Beside a shared screen there are two columns of three.
        assert_eq!(nearest_tile(Vec2::new(-0.8, 0.0), true), 2);
        assert_eq!(nearest_tile(Vec2::new(0.8, -0.8), true), 5);
    }
}
