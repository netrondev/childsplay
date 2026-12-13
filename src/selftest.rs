//! `childsplay --selftest DIR` plays every game by itself, without a window,
//! and checks the rules that matter. Screenshots are written to DIR.

use crate::{
    Scene,
    guard::HOLD_SECONDS,
    input::{Avatar, Pointer, Smash, Who},
    menu::GAMES,
    sound::Play,
};
use bevy::{
    app::{AppExit, ScheduleRunnerPlugin},
    audio::{GlobalVolume, Volume},
    camera::RenderTarget,
    input::{
        ButtonState,
        gamepad::{
            GamepadConnection, GamepadConnectionEvent, RawGamepadAxisChangedEvent,
            RawGamepadButtonChangedEvent, RawGamepadEvent,
        },
        keyboard::{Key, KeyboardInput},
        mouse::{MouseButtonInput, MouseScrollUnit, MouseWheel},
        touch::{TouchInput, TouchPhase},
    },
    prelude::*,
    render::{
        render_resource::TextureFormat,
        view::screenshot::{Screenshot, save_to_disk},
    },
    window::ExitCondition,
    winit::WinitPlugin,
};
use std::{path::PathBuf, time::Duration};

/// The picture the camera draws into instead of a window.
#[derive(Resource)]
pub struct Target {
    image: Handle<Image>,
    pub size: UVec2,
}

impl Target {
    pub fn render_target(&self) -> RenderTarget {
        RenderTarget::Image(self.image.clone().into())
    }
}

/// Stands in for the real mouse position.
#[derive(Resource)]
pub struct FakeMouse(pub Vec2);

#[derive(Resource)]
struct Script {
    dir: PathBuf,
    game: usize,
    last: usize,
    step: Step,
    clock: f32,
    shots: u32,
    next_key: f32,
    keys: usize,
    /// Only play this long, without the checks afterwards.
    seconds: Option<f32>,
    /// Who plays: "keys", "mouse" or "pads". Everybody by default.
    player: Option<String>,
    /// Reactions counted when the current probe was sent.
    seen: Reactions,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Menu,
    Play,
    /// Try every kind of input, one at a time: each must do something.
    Probe,
    /// Let go of ESC just before five seconds: must stay in the game.
    ShortHold,
    LongHold,
    Done,
}

#[derive(Clone, Copy, Debug)]
enum Probe {
    Key(KeyCode),
    HeldKey(KeyCode),
    Mouse(MouseButton),
    Wheel(f32),
    Touch,
    Pad(GamepadButton),
    Stick(GamepadAxis, f32),
}

const PROBE_SECONDS: f32 = 1.0;
const PROBES: [Probe; 28] = [
    Probe::Key(KeyCode::Space),
    Probe::Key(KeyCode::ShiftLeft),
    Probe::Key(KeyCode::ControlRight),
    Probe::Key(KeyCode::AltLeft),
    Probe::Key(KeyCode::SuperLeft),
    Probe::Key(KeyCode::CapsLock),
    Probe::Key(KeyCode::F5),
    Probe::Key(KeyCode::Escape),
    Probe::Key(KeyCode::AudioVolumeUp),
    Probe::Key(KeyCode::ArrowUp),
    Probe::Key(KeyCode::ArrowDown),
    Probe::Key(KeyCode::ArrowLeft),
    Probe::Key(KeyCode::KeyQ),
    Probe::Key(KeyCode::Digit3),
    Probe::HeldKey(KeyCode::KeyJ),
    Probe::HeldKey(KeyCode::ArrowUp),
    Probe::Mouse(MouseButton::Left),
    Probe::Mouse(MouseButton::Right),
    Probe::Mouse(MouseButton::Back),
    Probe::Touch,
    Probe::Wheel(1.0),
    Probe::Wheel(-1.0),
    Probe::Pad(GamepadButton::South),
    Probe::Pad(GamepadButton::LeftTrigger2),
    Probe::Pad(GamepadButton::Start),
    Probe::Pad(GamepadButton::DPadDown),
    Probe::Pad(GamepadButton::DPadLeft),
    Probe::Stick(GamepadAxis::RightStickX, 1.0),
];

/// Frames with input that the game answered in that same frame, and frames with
/// input that it ignored. Games also make sounds by themselves, so a sound some
/// time later proves nothing.
#[derive(Resource, Default, Clone, Copy)]
struct Reactions {
    answered: u32,
    ignored: u32,
}

fn count_reactions(
    mut reactions: ResMut<Reactions>,
    mut smashes: MessageReader<Smash>,
    mut sounds: MessageReader<Play>,
    pointers: Query<&Pointer>,
    scene: Res<State<Scene>>,
) {
    let smashed = smashes.read().count() > 0;
    let sounded = sounds.read().count() > 0;
    // A pointer visibly moved by a controller is an answer too.
    let walking = scene.walking();
    let moved = pointers
        .iter()
        .any(|p| !walking && matches!(p.who, Who::Pad(_)) && p.delta.length() > 1.0);
    if smashed && (sounded || moved) {
        reactions.answered += 1;
    } else if smashed {
        reactions.ignored += 1;
    }
}

fn one_animal_each(avatars: Query<&Avatar>) {
    let mut seen = Vec::new();
    for Avatar(who) in &avatars {
        assert!(!seen.contains(who), "{who:?} has two animals");
        seen.push(*who);
    }
}

impl Script {
    fn plays(&self, who: &str) -> bool {
        self.player.as_deref().is_none_or(|p| p == who)
    }
}

const PLAY_SECONDS: f32 = 7.0;
const MASH: [KeyCode; 14] = [
    KeyCode::KeyG,
    KeyCode::Space,
    KeyCode::ArrowUp,
    KeyCode::Digit7,
    KeyCode::SuperLeft,
    KeyCode::KeyM,
    KeyCode::ArrowRight,
    KeyCode::F4,
    KeyCode::KeyZ,
    KeyCode::Tab,
    KeyCode::Enter,
    KeyCode::KeyP,
    KeyCode::AltLeft,
    KeyCode::Escape,
];

const LONG_MASH: [KeyCode; 20] = [
    KeyCode::KeyG,
    KeyCode::KeyM,
    KeyCode::Space,
    KeyCode::KeyK,
    KeyCode::Digit4,
    KeyCode::KeyB,
    KeyCode::KeyA,
    KeyCode::KeyT,
    KeyCode::KeyH,
    KeyCode::KeyE,
    KeyCode::KeyP,
    KeyCode::Digit7,
    KeyCode::KeyL,
    KeyCode::KeyZ,
    KeyCode::KeyC,
    KeyCode::KeyN,
    KeyCode::Enter,
    KeyCode::KeyF,
    KeyCode::KeyO,
    KeyCode::KeyY,
];

/// What the self test can be asked to do.
pub struct Options {
    pub dir: PathBuf,
    pub size: UVec2,
    /// Just this game.
    pub only: Option<usize>,
    pub seconds: Option<f32>,
    pub player: Option<String>,
}

pub fn build(app: &mut App, options: Options) {
    let Options {
        dir,
        size,
        only,
        seconds,
        player,
    } = options;
    std::fs::create_dir_all(&dir).expect("can create the screenshot folder");
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .disable::<WinitPlugin>(),
    )
    .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(
        1.0 / 60.0,
    )))
    .insert_resource(GlobalVolume::new(Volume::SILENT))
    .insert_resource(FakeMouse(Vec2::new(2000.0, 0.0)))
    .insert_resource(Script {
        dir,
        game: only.unwrap_or(0),
        last: only.unwrap_or(GAMES.len() - 1),
        step: Step::Menu,
        clock: 0.0,
        shots: 0,
        next_key: 0.0,
        keys: 0,
        seconds,
        player,
        seen: Reactions::default(),
    })
    .add_systems(
        PreStartup,
        move |mut commands: Commands, mut images: ResMut<Assets<Image>>| {
            let image =
                Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
            commands.insert_resource(Target {
                image: images.add(image),
                size,
            });
        },
    )
    .add_systems(
        Startup,
        |mut commands: Commands, mut pads: MessageWriter<GamepadConnectionEvent>| {
            let players = [0, 1].map(|i| {
                let entity = commands.spawn_empty().id();
                let connection = GamepadConnection::Connected {
                    name: format!("Test pad {i}"),
                    vendor_id: None,
                    product_id: None,
                };
                pads.write(GamepadConnectionEvent::new(entity, connection));
                entity
            });
            commands.insert_resource(TestPads(players));
        },
    )
    .init_resource::<Reactions>()
    .add_systems(First, (act, play_pads).chain())
    .add_systems(Last, (count_reactions, one_animal_each));
}

#[derive(Resource)]
struct TestPads([Entity; 2]);

/// Two more children, waving their sticks and pressing buttons.
fn play_pads(
    script: Res<Script>,
    pads: Res<TestPads>,
    mut waving: Local<bool>,
    mut down: Local<bool>,
    mut next: Local<f32>,
    time: Res<Time<Real>>,
    mut out: MessageWriter<RawGamepadEvent>,
) {
    let now = time.elapsed_secs();
    if script.step != Step::Play || !script.plays("pads") {
        if *waving {
            *waving = false;
            for pad in pads.0 {
                for button in [GamepadButton::South, GamepadButton::East] {
                    out.write(RawGamepadButtonChangedEvent::new(pad, button, 0.0).into());
                }
                for axis in [GamepadAxis::LeftStickX, GamepadAxis::LeftStickY] {
                    out.write(RawGamepadAxisChangedEvent::new(pad, axis, 0.0).into());
                }
            }
        }
        return;
    }
    if !*waving {
        // Stick and button in the very same frame, as little hands do.
        (*waving, *down, *next) = (true, false, 0.0);
    }
    let press = now > *next;
    if press {
        *next = now + 0.2;
        *down = !*down;
    }
    for (i, pad) in pads.0.into_iter().enumerate() {
        let turn = now * 1.3 + i as f32 * 2.0;
        for (axis, value) in [
            (GamepadAxis::LeftStickX, turn.sin()),
            (GamepadAxis::LeftStickY, turn.cos()),
        ] {
            out.write(RawGamepadAxisChangedEvent::new(pad, axis, value).into());
        }
        if press {
            let value = if *down { 1.0 } else { 0.0 };
            let button = [GamepadButton::South, GamepadButton::East][i];
            out.write(RawGamepadButtonChangedEvent::new(pad, button, value).into());
        }
    }
}

fn act(
    mut commands: Commands,
    mut script: ResMut<Script>,
    target: Res<Target>,
    time: Res<Time<Real>>,
    scene: Res<State<Scene>>,
    mut next: ResMut<NextState<Scene>>,
    mut mouse: ResMut<FakeMouse>,
    mut keys: MessageWriter<KeyboardInput>,
    mut clicks: MessageWriter<MouseButtonInput>,
    (mut wheel, mut touch): (MessageWriter<MouseWheel>, MessageWriter<TouchInput>),
    mut pad: MessageWriter<RawGamepadEvent>,
    (test_pads, reactions): (Res<TestPads>, Res<Reactions>),
    mut exit: MessageWriter<AppExit>,
) {
    let mut key = |code: KeyCode, state: ButtonState| {
        keys.write(KeyboardInput {
            key_code: code,
            logical_key: logical(code),
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    };
    let before = script.clock;
    script.clock += time.delta_secs().min(0.1);
    let now = script.clock;
    let passed = |t: f32| before < t && now >= t;
    let mut shoot = |script: &mut Script, name: &str| {
        let path = script.dir.join(format!("{:02}-{name}.png", script.shots));
        script.shots += 1;
        commands
            .spawn(Screenshot::image(target.image.clone()))
            .observe(save_to_disk(path));
    };
    let go = |script: &mut Script, step: Step| {
        script.step = step;
        script.clock = 0.0;
        script.next_key = 1.2;
    };

    let game = &GAMES[script.game.min(GAMES.len() - 1)];
    match script.step {
        Step::Menu => {
            if passed(1.5) && script.game == 0 {
                assert_eq!(*scene.get(), Scene::Menu, "starts in the menu");
                shoot(&mut script, "menu");
            }
            if now > 2.0 {
                next.set(game.scene);
                go(&mut script, Step::Play);
            }
        }
        Step::Play => {
            // Sweep the mouse around and mash the keyboard.
            if script.plays("mouse") {
                mouse.0 = Vec2::new((now * 0.9).sin() * 800.0, (now * 1.7).cos() * 380.0);
            }
            if now > script.next_key {
                script.next_key += 0.23;
                let code = if script.seconds.is_some() {
                    // Mostly letters, like a child who is left alone.
                    LONG_MASH[script.keys * 7 % LONG_MASH.len()]
                } else {
                    MASH[script.keys % MASH.len()]
                };
                script.keys += 1;
                if script.plays("keys") {
                    key(code, ButtonState::Pressed);
                    key(code, ButtonState::Released);
                }
                // A child alone with the mouse also holds the button and drags.
                if script.plays("mouse") && script.seconds.is_some() {
                    let state = match script.keys % 5 {
                        0 => Some(ButtonState::Pressed),
                        3 => Some(ButtonState::Released),
                        _ => None,
                    };
                    if let Some(state) = state {
                        clicks.write(MouseButtonInput {
                            button: MouseButton::Left,
                            state,
                            window: Entity::PLACEHOLDER,
                        });
                    }
                } else if script.plays("mouse") && script.keys.is_multiple_of(5) {
                    for state in [ButtonState::Pressed, ButtonState::Released] {
                        clicks.write(MouseButtonInput {
                            button: MouseButton::Left,
                            state,
                            window: Entity::PLACEHOLDER,
                        });
                    }
                }
            }
            let length = script.seconds.unwrap_or(PLAY_SECONDS);
            let shots = if script.seconds.is_some() { 12 } else { 3 };
            for i in 1..=shots {
                if passed(length * i as f32 / shots as f32 - 0.5) {
                    assert_eq!(*scene.get(), game.scene, "mashing must not leave the game");
                    shoot(&mut script, game.name);
                }
            }
            if now > length && script.seconds.is_some() {
                script.game += 1;
                let more = script.game <= script.last;
                go(&mut script, if more { Step::Menu } else { Step::Done });
            } else if now > length {
                go(&mut script, Step::Probe);
            }
        }
        Step::Probe => {
            let slot = (now / PROBE_SECONDS) as usize;
            let start = slot as f32 * PROBE_SECONDS;
            let Some(probe) = PROBES.get(slot) else {
                key(KeyCode::Escape, ButtonState::Pressed);
                go(&mut script, Step::ShortHold);
                return;
            };
            let mut send = |down: bool| {
                let state = if down {
                    ButtonState::Pressed
                } else {
                    ButtonState::Released
                };
                let value = if down { 1.0 } else { 0.0 };
                let window = Entity::PLACEHOLDER;
                match *probe {
                    Probe::Key(code) | Probe::HeldKey(code) => key(code, state),
                    Probe::Mouse(button) => {
                        clicks.write(MouseButtonInput {
                            button,
                            state,
                            window,
                        });
                    }
                    Probe::Wheel(y) if down => {
                        wheel.write(MouseWheel {
                            unit: MouseScrollUnit::Line,
                            x: 0.0,
                            y,
                            window,
                            phase: TouchPhase::Moved,
                        });
                    }
                    Probe::Wheel(_) => {}
                    Probe::Touch => {
                        touch.write(TouchInput {
                            phase: if down {
                                TouchPhase::Started
                            } else {
                                TouchPhase::Ended
                            },
                            position: target.size.as_vec2() * 0.4,
                            window,
                            force: None,
                            id: 7,
                        });
                    }
                    Probe::Pad(button) => {
                        pad.write(
                            RawGamepadButtonChangedEvent::new(test_pads.0[0], button, value).into(),
                        );
                    }
                    Probe::Stick(axis, push) => {
                        pad.write(
                            RawGamepadAxisChangedEvent::new(test_pads.0[0], axis, value * push)
                                .into(),
                        );
                    }
                }
            };
            if passed(start + 0.1) {
                script.seen = *reactions;
                send(true);
            }
            let held = matches!(probe, Probe::HeldKey(_));
            // For something held down, only count what happens later on.
            if held && passed(start + 0.35) {
                script.seen = *reactions;
            }
            if passed(start + if held { 0.95 } else { 0.4 }) {
                let reacted = reactions.answered > script.seen.answered
                    && reactions.ignored == script.seen.ignored;
                assert!(reacted, "{} does not react to {probe:?}", game.name);
                send(false);
            }
        }
        Step::ShortHold => {
            if passed(3.5) && script.game == 0 {
                shoot(&mut script, "holding-esc");
            }
            if now > HOLD_SECONDS - 0.4 {
                key(KeyCode::Escape, ButtonState::Released);
                assert_eq!(
                    *scene.get(),
                    game.scene,
                    "a short hold must not leave the game"
                );
                go(&mut script, Step::LongHold);
            }
        }
        Step::LongHold => {
            if passed(0.5) {
                assert_eq!(
                    *scene.get(),
                    game.scene,
                    "a short hold must not leave the game"
                );
                key(KeyCode::Escape, ButtonState::Pressed);
            }
            if now > HOLD_SECONDS + 0.8 {
                assert_eq!(
                    *scene.get(),
                    Scene::Menu,
                    "a five second hold opens the menu"
                );
                key(KeyCode::Escape, ButtonState::Released);
                info!("{} passed", game.name);
                script.game += 1;
                let step = if script.game > script.last {
                    Step::Done
                } else {
                    Step::Menu
                };
                go(&mut script, step);
            }
        }
        Step::Done => {
            if passed(1.0) {
                info!("self test passed");
                exit.write(AppExit::Success);
            }
        }
    }
}

fn logical(code: KeyCode) -> Key {
    let name = format!("{code:?}");
    match name
        .strip_prefix("Key")
        .or_else(|| name.strip_prefix("Digit"))
    {
        Some(c) => Key::Character(c.to_lowercase().into()),
        None => Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
    }
}
