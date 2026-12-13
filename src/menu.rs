//! The grown-ups' menu: pick a game, toggle the tune, or hold to quit.

use crate::{
    Scene,
    art::{PALETTE, ease, flat},
    emoji::{self, Emoji},
    fx::{Kit, PopIn},
    guard::ShortcutLock,
    input::{Kind, Pointer, Smash, Who},
    sound::{Loudness, MusicOn, Play},
};
use bevy::{app::AppExit, prelude::*, sprite::Text2dShadow};

pub struct Game {
    pub scene: Scene,
    pub name: &'static str,
    icon: Emoji,
    /// Spoken when the game starts.
    pub hello: &'static str,
}

pub const GAMES: [Game; 15] = [
    Game {
        scene: Scene::Bubbles,
        name: "Bubbles",
        icon: emoji::BUBBLES,
        hello: "bubbles",
    },
    Game {
        scene: Scene::Sparkles,
        name: "Fireworks",
        icon: emoji::FIREWORKS,
        hello: "sparkles",
    },
    Game {
        scene: Scene::Paint,
        name: "Painting",
        icon: emoji::PALETTE,
        hello: "paint",
    },
    Game {
        scene: Scene::Frog,
        name: "Froggy Hop",
        icon: emoji::FROG,
        hello: "hop",
    },
    Game {
        scene: Scene::Jump,
        name: "Rabbit Run",
        icon: emoji::RABBIT,
        hello: "jump",
    },
    Game {
        scene: Scene::Catch,
        name: "Catch Me",
        icon: emoji::TARGET,
        hello: "catch",
    },
    Game {
        scene: Scene::Animals,
        name: "Animals",
        icon: emoji::COW,
        hello: "animals",
    },
    Game {
        scene: Scene::Letters,
        name: "Letters",
        icon: emoji::ABC,
        hello: "letters",
    },
    Game {
        scene: Scene::Numbers,
        name: "Counting",
        icon: emoji::NUMBERS,
        hello: "numbers",
    },
    Game {
        scene: Scene::Music,
        name: "Music",
        icon: emoji::PIANO,
        hello: "music",
    },
    Game {
        scene: Scene::Computer,
        name: "Computer",
        icon: emoji::COMPUTER,
        hello: "computer",
    },
    Game {
        scene: Scene::Coding,
        name: "Coding",
        icon: emoji::LAPTOP,
        hello: "coding",
    },
    Game {
        scene: Scene::Call,
        name: "Video Call",
        icon: emoji::VIDEO,
        hello: "call",
    },
    Game {
        scene: Scene::Messages,
        name: "Messages",
        icon: emoji::CHAT,
        hello: "messages",
    },
    Game {
        scene: Scene::Build,
        name: "Build 3D",
        icon: emoji::CRANE,
        hello: "build",
    },
];

const TILE: Vec2 = Vec2::new(328.0, 206.0);
const GAP: f32 = 24.0;
const COLUMNS: usize = 5;
/// The small buttons under the games.
const EXTRAS: [Action; 3] = [Action::Sound, Action::Music, Action::Quit];
const SMALL: Vec2 = Vec2::new(380.0, 88.0);
const QUIT_SECONDS: f32 = 1.5;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Start(usize),
    Sound,
    Music,
    Quit,
}

#[derive(Component)]
struct Button {
    /// Games first, then the small buttons.
    index: usize,
    action: Action,
    at: Vec2,
    size: Vec2,
}

#[derive(Component)]
struct MenuRoot;

#[derive(Component)]
struct Label(Action);

#[derive(Component)]
struct QuitFill;

/// The screen to open at startup.
#[derive(Resource)]
pub struct First(pub Scene);

/// The highlighted button, and how long "quit" has been held.
#[derive(Resource, Default)]
struct Picked {
    index: usize,
    quit: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Picked>()
        .add_systems(
            Update,
            (|first: Res<First>, mut next: ResMut<NextState<Scene>>| next.set(first.0))
                .run_if(in_state(Scene::Loading)),
        )
        .add_systems(OnEnter(Scene::Menu), open)
        .add_systems(
            Update,
            (choose, quit, draw).chain().run_if(in_state(Scene::Menu)),
        );
}

fn open(mut kit: Kit, music: Res<MusicOn>, loudness: Res<Loudness>, lock: Res<ShortcutLock>) {
    let art = &kit.art;
    kit.commands.spawn((
        DespawnOnExit(Scene::Menu),
        art.backdrop(Color::srgb(0.20, 0.18, 0.46), Color::srgb(0.46, 0.28, 0.62)),
    ));
    kit.commands
        .spawn((
            MenuRoot,
            DespawnOnExit(Scene::Menu),
            Transform::default(),
            Visibility::default(),
        ))
        .with_children(|root| {
            // The title, one colour per letter.
            let title = "Childsplay";
            let widths = [66.0, 64.0, 34.0, 34.0, 64.0, 54.0, 64.0, 34.0, 60.0, 58.0];
            let mut x = -widths.iter().sum::<f32>() / 2.0;
            for (i, c) in title.chars().enumerate() {
                root.spawn((
                    art.text(c, 120.0, PALETTE[i % PALETTE.len()]),
                    Transform::from_xyz(x + widths[i] / 2.0, 440.0, 1.0),
                    PopIn::after(i as f32 * 0.04),
                ));
                x += widths[i];
            }

            for (i, game) in GAMES.iter().enumerate() {
                let col = (i % COLUMNS) as f32 - (COLUMNS as f32 - 1.0) / 2.0;
                let row = (i / COLUMNS) as f32;
                let at = Vec2::new(col * (TILE.x + GAP), 240.0 - row * (TILE.y + GAP));
                root.spawn((
                    Button {
                        index: i,
                        action: Action::Start(i),
                        at,
                        size: TILE,
                    },
                    art.card(TILE, tile_color(i)),
                    Transform::from_translation(at.extend(1.0)),
                    children![
                        (
                            art.emoji(game.icon, 122.0),
                            Transform::from_xyz(0.0, 26.0, 0.1)
                        ),
                        (
                            art.text(game.name, 42.0, Color::WHITE),
                            Text2dShadow {
                                offset: Vec2::new(0.0, -4.0),
                                color: Color::srgba(0.0, 0.0, 0.0, 0.4)
                            },
                            Transform::from_xyz(0.0, -68.0, 0.1)
                        ),
                    ],
                ));
            }

            let dark = Color::srgba(0.0, 0.0, 0.0, 0.35);
            for (i, action) in EXTRAS.into_iter().enumerate() {
                let at = Vec2::new((i as f32 - 1.0) * (SMALL.x + GAP), -400.0);
                let mut button = root.spawn((
                    Button {
                        index: GAMES.len() + i,
                        action,
                        at,
                        size: SMALL,
                    },
                    art.card(SMALL, dark),
                    Transform::from_translation(at.extend(1.0)),
                ));
                button.with_child((
                    Label(action),
                    art.text(label(action, music.0, *loudness), 36.0, Color::WHITE),
                    Transform::from_xyz(0.0, 0.0, 0.2),
                ));
                if action == Action::Quit {
                    button.with_child((
                        QuitFill,
                        art.card(SMALL, PALETTE[0]),
                        Transform::from_xyz(0.0, 0.0, 0.1),
                    ));
                }
            }
            if *lock == ShortcutLock::Fails {
                root.spawn((
                    art.text(
                        "Careful: shortcuts like ALT+TAB are not blocked on this desktop",
                        30.0,
                        PALETTE[2],
                    ),
                    Transform::from_xyz(0.0, 360.0, 1.0),
                ));
            }
            for (text, size, y) in [
                (
                    "Grown-ups: in a game, hold ESC for 5 seconds to come back here",
                    32.0,
                    -478.0,
                ),
                ("Fireworks has bright, flashing lights", 25.0, -516.0),
            ] {
                root.spawn((
                    art.text(text, size, Color::srgba(1.0, 1.0, 1.0, 0.8)),
                    Transform::from_xyz(0.0, y, 1.0),
                ));
            }
        });
}

/// Rainbow colours for playing, dark screens for the grown-ups' programs.
fn tile_color(game: usize) -> Color {
    if GAMES[game].scene.working() {
        Color::srgb(0.11, 0.13, 0.22)
    } else {
        PALETTE[[0, 1, 2, 3, 4, 5, 6, 7, 0, 5][game % 10]]
    }
}

fn label(action: Action, music: bool, loudness: Loudness) -> String {
    match action {
        Action::Sound => format!("Sound: {}", format!("{loudness:?}").to_lowercase()),
        Action::Music => format!("Tune: {}", if music { "on" } else { "off" }),
        Action::Quit => "Hold to quit".into(),
        Action::Start(i) => GAMES[i].name.into(),
    }
}

fn choose(
    mut kit: Kit,
    mut smashes: MessageReader<Smash>,
    pointers: Query<&Pointer>,
    buttons: Query<&Button>,
    root: Query<&Transform, With<MenuRoot>>,
    mut picked: ResMut<Picked>,
    mut music: ResMut<MusicOn>,
    mut loudness: ResMut<Loudness>,
    mut labels: Query<(&Label, &mut Text2d)>,
    mut next: ResMut<NextState<Scene>>,
) {
    let Ok(root) = root.single() else { return };
    let under = |pos: Vec2| {
        let pos = pos / root.scale.x;
        buttons
            .iter()
            .find(|b| Rect::from_center_size(b.at, b.size).contains(pos))
            .map(|b| b.index)
    };
    for pointer in pointers.iter().filter(|p| p.delta != Vec2::ZERO) {
        if let Some(i) = under(pointer.pos) {
            picked.index = i;
        }
    }

    for smash in smashes.read() {
        // Holding something down must not press a button over and over.
        if smash.held {
            continue;
        }
        let press = match smash.kind {
            Kind::Click | Kind::Button => {
                let hit = under(smash.pos);
                picked.index = hit.unwrap_or(picked.index);
                hit.is_some()
            }
            Kind::Key { code, .. } => {
                matches!(code, KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space)
            }
            Kind::Stick | Kind::Wheel => false,
        };
        if let Some(dir) = smash.dir.filter(|_| !smash.is_stick()) {
            picked.index = step(picked.index, dir);
            kit.play(Play::Drum(3));
        }
        match buttons
            .iter()
            .find(|b| b.index == picked.index)
            .map(|b| b.action)
            .filter(|_| press)
        {
            Some(Action::Start(i)) => {
                next.set(GAMES[i].scene);
                kit.play(Play::Chime);
                kit.play(Play::Say(GAMES[i].hello));
                return;
            }
            Some(action @ (Action::Music | Action::Sound)) => {
                if action == Action::Music {
                    music.0 = !music.0;
                } else {
                    *loudness = loudness.next();
                }
                for (which, mut text) in &mut labels {
                    text.0 = label(which.0, music.0, *loudness);
                }
                kit.play(Play::Chime);
            }
            // Quitting takes a hold; see `quit`.
            Some(Action::Quit) | None => {}
        }
    }
}

/// Moves the highlight around the grid, with the small buttons below it.
fn step(index: usize, dir: IVec2) -> usize {
    let grid = GAMES.len();
    let across = |i: usize, n: usize| match dir {
        IVec2::X => (i + 1) % n,
        IVec2::NEG_X => (i + n - 1) % n,
        _ => i,
    };
    if index >= grid {
        let i = index - grid;
        return if dir == IVec2::Y {
            grid - COLUMNS + 1 + i
        } else {
            grid + across(i, EXTRAS.len())
        };
    }
    let (col, row) = (index % COLUMNS, index / COLUMNS);
    match dir {
        IVec2::Y if row > 0 => index - COLUMNS,
        IVec2::NEG_Y if index + COLUMNS < grid => index + COLUMNS,
        IVec2::NEG_Y => grid + col.saturating_sub(1).min(EXTRAS.len() - 1),
        _ => row * COLUMNS + across(col, COLUMNS),
    }
}

fn quit(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    touches: Res<Touches>,
    pads: Query<&Gamepad>,
    pointers: Query<&Pointer>,
    buttons: Query<&Button>,
    root: Query<&Transform, With<MenuRoot>>,
    mut picked: ResMut<Picked>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(root) = root.single() else { return };
    let Some(button) = buttons.iter().find(|b| b.action == Action::Quit) else {
        return;
    };
    let chosen = button.index == picked.index;
    let area = Rect::from_center_size(button.at, button.size);
    let over = |pad: bool| {
        pointers
            .iter()
            .any(|p| matches!(p.who, Who::Pad(_)) == pad && area.contains(p.pos / root.scale.x))
    };
    let finger = mouse.pressed(MouseButton::Left) || touches.iter().next().is_some();
    let pad = pads.iter().any(|p| p.pressed(GamepadButton::South));
    let held = (over(false) && finger)
        || (over(true) && pad)
        || (chosen && keys.any_pressed([KeyCode::Enter, KeyCode::NumpadEnter]));
    picked.quit = if held {
        picked.quit + time.delta_secs()
    } else {
        0.0
    };
    if picked.quit >= QUIT_SECONDS {
        exit.write(AppExit::Success);
    }
}

fn draw(
    kit: Kit,
    picked: Res<Picked>,
    mut root: Query<&mut Transform, (With<MenuRoot>, Without<Button>)>,
    mut buttons: Query<(&Button, &mut Transform), Without<MenuRoot>>,
    mut fill: Query<
        (&mut Sprite, &mut Transform),
        (With<QuitFill>, Without<Button>, Without<MenuRoot>),
    >,
) {
    let width = COLUMNS as f32 * (TILE.x + GAP) + GAP;
    for mut root in &mut root {
        root.scale = flat((kit.view.half.x * 2.0 / width).min(1.0));
    }
    for (button, mut at) in &mut buttons {
        let goal = if button.index == picked.index {
            1.08
        } else {
            1.0
        };
        let s = at.scale.x + (goal - at.scale.x) * ease(14.0, kit.dt());
        at.scale = flat(s);
    }
    for (mut sprite, mut at) in &mut fill {
        let width = SMALL.x * (picked.quit / QUIT_SECONDS).min(1.0);
        sprite.custom_size = Some(Vec2::new(width.max(1.0), SMALL.y));
        sprite
            .color
            .set_alpha(if picked.quit > 0.0 { 1.0 } else { 0.0 });
        at.translation.x = (width - SMALL.x) / 2.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_reach_every_button() {
        let dirs = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y];
        let mut seen = vec![0];
        let mut i = 0;
        while i < seen.len() {
            for dir in dirs {
                let to = step(seen[i], dir);
                assert!(to < GAMES.len() + EXTRAS.len());
                if !seen.contains(&to) {
                    seen.push(to);
                }
            }
            i += 1;
        }
        assert_eq!(seen.len(), GAMES.len() + EXTRAS.len());
    }
}
