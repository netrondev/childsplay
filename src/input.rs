//! Turns every kind of mashing into one simple stream of [`Smash`]es.
//!
//! The keyboard, the mouse and every controller are separate players, so two
//! children sharing one computer don't have to share one frog.

use crate::{
    MainCamera, Scene, View,
    art::{ARROW_TIP, Art, PALETTE, ease, flat, rnd},
    emoji,
    fx::Kit,
    selftest,
    sound::Play,
};
use bevy::{
    input::{
        ButtonState, InputSystems,
        keyboard::{Key, KeyboardInput},
        mouse::MouseWheel,
    },
    prelude::*,
};

/// Who did it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Who {
    Keys,
    Mouse,
    Pad(usize),
}

impl Who {
    pub fn index(self) -> usize {
        match self {
            Who::Keys => 0,
            Who::Mouse => 1,
            Who::Pad(i) => i + 2,
        }
    }

    pub fn color(self) -> Color {
        PALETTE[[2, 5, 7, 3, 1, 6, 4, 0][self.index() % 8]]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Key {
        code: KeyCode,
        ch: Option<char>,
    },
    Click,
    /// A controller button.
    Button,
    /// The mouse wheel.
    Wheel,
    /// A controller stick or d-pad pushed over.
    Stick,
}

/// Something was pressed.
#[derive(Message, Clone, Copy, Debug)]
pub struct Smash {
    pub who: Who,
    pub kind: Kind,
    /// Where on screen this should have its effect: under the pointer, or at
    /// the spot matching the key's place on the keyboard.
    pub pos: Vec2,
    /// Set for arrows, WASD, the wheel, d-pads and sticks.
    pub dir: Option<IVec2>,
    /// True when this is a gentle repeat of something still held down.
    pub held: bool,
}

impl Smash {
    pub fn letter(&self) -> Option<char> {
        self.ch().filter(char::is_ascii_uppercase)
    }

    pub fn digit(&self) -> Option<u32> {
        self.ch().and_then(|c| c.to_digit(10))
    }

    fn ch(&self) -> Option<char> {
        match self.kind {
            Kind::Key { ch, .. } => ch,
            _ => None,
        }
    }

    pub fn is_pointing(&self) -> bool {
        matches!(self.kind, Kind::Click | Kind::Button | Kind::Wheel)
    }

    pub fn is_stick(&self) -> bool {
        self.kind == Kind::Stick
    }
}

/// Marks a player's animal in the walking games. Everyone has just one.
#[derive(Component)]
pub struct Avatar(pub Who);

/// A player's on-screen pointer.
#[derive(Component)]
pub struct Pointer {
    pub who: Who,
    pub pos: Vec2,
    /// Distance moved this frame.
    pub delta: Vec2,
    /// A button is held down, for dragging.
    pub down: bool,
    /// It was last moved by a finger.
    finger: bool,
    squash: f32,
    /// Seconds since it was last used.
    idle: f32,
}

impl Pointer {
    pub fn is_active(&self) -> bool {
        self.idle < 4.0
    }

    /// Whether it points at something. A finger only does while it touches.
    pub fn is_hovering(&self) -> bool {
        self.is_active() && (self.down || !self.finger)
    }
}

/// Controllers in the order they first joined, so players keep their colour.
#[derive(Resource, Default)]
struct PadSlots(Vec<Entity>);

/// How far each player is pushing left or right, from -1 to 1.
#[derive(Resource, Default)]
pub struct Lean(Vec<(Who, f32)>);

impl Lean {
    pub fn of(&self, who: Who) -> f32 {
        self.0
            .iter()
            .find(|(w, _)| *w == who)
            .map_or(0.0, |(_, x)| *x)
    }
}

pub fn plugin(app: &mut App) {
    app.add_message::<Smash>()
        .init_resource::<PadSlots>()
        .init_resource::<Lean>()
        .add_systems(Startup, |mut commands: Commands, art: Res<Art>| {
            spawn_pointer(&mut commands, &art, Who::Mouse, Vec2::ZERO);
        })
        .add_systems(
            PreUpdate,
            (move_mouse, move_pads, read_keys, read_mouse, read_pads)
                .chain()
                .after(InputSystems),
        )
        .add_systems(Update, (draw_pointers, dress_pointers, bump).chain());
}

/// A little bigger than a real one, for little eyes.
const ARROW: f32 = 92.0;

/// The parts of a pointer: a hand, or an arrow in the grown-ups' programs.
#[derive(Component)]
struct Look {
    working: bool,
}

fn dress_pointers(scene: Res<State<Scene>>, mut looks: Query<(&Look, &mut Visibility)>) {
    for (look, mut visible) in &mut looks {
        visible.set_if_neq(if look.working == scene.working() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

fn spawn_pointer(commands: &mut Commands, art: &Art, who: Who, pos: Vec2) {
    let tint = who.color();
    commands.spawn((
        Pointer {
            who,
            pos,
            delta: Vec2::ZERO,
            down: false,
            finger: false,
            squash: 0.0,
            idle: if who == Who::Mouse { 99.0 } else { 0.0 },
        },
        Transform::from_translation(pos.extend(90.0)),
        Visibility::Inherited,
        children![
            (
                Look { working: false },
                Visibility::Inherited,
                art.shape(&art.dot, 190.0, tint.with_alpha(0.55)),
                Transform::from_xyz(0.0, 0.0, 0.0)
            ),
            // The fingertip sits on the pointer position.
            (
                Look { working: false },
                Visibility::Inherited,
                art.emoji(emoji::POINTER, 110.0),
                Transform::from_xyz(12.0, -50.0, 0.1)
            ),
            (
                Look { working: true },
                Visibility::Hidden,
                art.shape(
                    &art.arrow,
                    ARROW,
                    if who == Who::Mouse {
                        Color::WHITE
                    } else {
                        tint
                    }
                ),
                Transform::from_translation((-ARROW_TIP * ARROW / 2.0).extend(0.1))
            ),
        ],
    ));
}

type Cameras<'w, 's> = Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<MainCamera>>;

fn to_world(camera: &Cameras, pos: Vec2) -> Option<Vec2> {
    let (camera, at) = camera.single().ok()?;
    camera.viewport_to_world_2d(at, pos).ok()
}

/// The mouse and a finger on a touchscreen move the same pointer.
fn move_mouse(
    window: Query<&Window>,
    camera: Cameras,
    touches: Res<Touches>,
    buttons: Res<ButtonInput<MouseButton>>,
    fake: Option<Res<selftest::FakeMouse>>,
    mut last: Local<Option<Vec2>>,
    mut finger: Local<Option<u64>>,
    mut pointers: Query<&mut Pointer>,
) {
    let real = || to_world(&camera, window.single().ok()?.cursor_position()?);
    let mouse = fake.map(|f| f.0).or_else(real);
    // A mouse lying still must not pull the pointer away from a finger.
    let moved = mouse.filter(|_| mouse != *last);
    *last = mouse.or(*last);

    let touch = touches
        .iter()
        .find(|t| Some(t.id()) == *finger)
        .or_else(|| touches.iter().next());
    let landed = touch.is_some_and(|t| Some(t.id()) != *finger);
    *finger = touch.map(|t| t.id());
    let touched = touch.and_then(|t| to_world(&camera, t.position()));

    for mut p in pointers.iter_mut().filter(|p| p.who == Who::Mouse) {
        let new = touched.or(moved).unwrap_or(p.pos);
        // A finger landing elsewhere is a jump, not a stroke.
        p.delta = if landed { Vec2::ZERO } else { new - p.pos };
        p.pos = new;
        if touch.is_some() || moved.is_some() {
            p.finger = touch.is_some();
        }
        p.down = touch.is_some() || buttons.get_pressed().next().is_some();
    }
}

fn move_pads(
    mut commands: Commands,
    art: Res<Art>,
    view: Res<View>,
    time: Res<Time>,
    mut slots: ResMut<PadSlots>,
    mut lean: ResMut<Lean>,
    mut rested: Local<Vec<Entity>>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<(Entity, &Gamepad)>,
    mut pointers: Query<&mut Pointer>,
) {
    lean.0.clear();
    let held = |a, b| keys.any_pressed([a, b]) as i32 as f32;
    let x = held(KeyCode::ArrowRight, KeyCode::KeyD) - held(KeyCode::ArrowLeft, KeyCode::KeyA);
    lean.0.push((Who::Keys, x));

    for (entity, pad) in &pads {
        let push = (pad.left_stick() + pad.right_stick() + pad.dpad()).clamp_length_max(1.0);
        if push.length() < 0.2 && !rested.contains(&entity) {
            rested.push(entity);
        }
        // A controller joins when a button is pressed or a stick is pushed.
        // Some keyboards claim to be controllers too, with a "stick" stuck in
        // one place; those never come to rest, so they never join.
        let slot = slots.0.iter().position(|e| *e == entity).or_else(|| {
            let waved = push.length() > 0.6 && rested.contains(&entity);
            if !waved && pad.get_just_pressed().next().is_none() {
                return None;
            }
            slots.0.push(entity);
            Some(slots.0.len() - 1)
        });
        let Some(slot) = slot else { continue };
        let who = Who::Pad(slot);
        lean.0.push((who, push.x));

        if let Some(mut p) = pointers.iter_mut().find(|p| p.who == who) {
            let edge = (view.half - Vec2::splat(30.0)).max(Vec2::ZERO);
            let new = (p.pos + push * 1100.0 * time.delta_secs()).clamp(-edge, edge);
            p.delta = new - p.pos;
            p.pos = new;
            p.down = pad.any_pressed([
                GamepadButton::South,
                GamepadButton::East,
                GamepadButton::North,
                GamepadButton::West,
            ]);
        } else {
            let pos =
                Vec2::new(rnd(-400.0, 400.0), rnd(-200.0, 200.0)).clamp(-view.half, view.half);
            spawn_pointer(&mut commands, &art, who, pos);
        }
    }
}

/// How often something held down counts again. Directions are quicker, so that
/// holding a stick keeps the frog hopping.
const REPEAT: f32 = 0.5;
const REPEAT_DIR: f32 = 0.35;
/// A freely spinning wheel must not flood the game.
const WHEEL_GAP: f32 = 0.12;

/// Ticks while something is held, and says when to repeat it.
#[derive(Default)]
struct Repeat(f32);

impl Repeat {
    fn tick(&mut self, held: bool, every: f32, dt: f32) -> bool {
        self.0 = if held { self.0 + dt } else { 0.0 };
        let fire = self.0 >= every;
        if fire {
            self.0 = 0.0;
        }
        fire
    }
}

fn key_smash(code: KeyCode, ch: Option<char>, held: bool, view: &View) -> Smash {
    let spot = key_spot(code).map_or_else(
        || Vec2::new(rnd(-0.8, 0.8), rnd(-0.6, 0.6)),
        |p| p * Vec2::new(0.88, 0.7),
    );
    Smash {
        who: Who::Keys,
        kind: Kind::Key { code, ch },
        pos: spot * view.half,
        dir: key_dir(code),
        held,
    }
}

fn read_keys(
    mut events: MessageReader<KeyboardInput>,
    pressed: Res<ButtonInput<KeyCode>>,
    view: Res<View>,
    time: Res<Time>,
    mut down: Local<Vec<(KeyCode, Option<char>)>>,
    mut turn: Local<usize>,
    mut repeat: Local<(Repeat, Repeat)>,
    mut out: MessageWriter<Smash>,
) {
    for key in events
        .read()
        .filter(|k| k.state == ButtonState::Pressed && !k.repeat)
    {
        let ch = typed_char(&key.logical_key, key.key_code);
        out.write(key_smash(key.key_code, ch, false, &view));
        down.retain(|(code, _)| *code != key.key_code);
        down.push((key.key_code, ch));
    }
    // A grown-up holding ESC wants out, not more bubbles.
    down.retain(|(code, _)| pressed.pressed(*code) && *code != KeyCode::Escape);

    // A child leaning on the keyboard gets one key at a time, in turn.
    let dt = time.delta_secs();
    let (arrows, others): (Vec<_>, Vec<_>) = down
        .iter()
        .copied()
        .partition(|(code, _)| key_dir(*code).is_some());
    let (arrow_repeat, other_repeat) = &mut *repeat;
    for (keys, timer, every) in [
        (arrows, arrow_repeat, REPEAT_DIR),
        (others, other_repeat, REPEAT),
    ] {
        if timer.tick(!keys.is_empty(), every, dt) {
            *turn = turn.wrapping_add(1);
            let (code, ch) = keys[*turn % keys.len()];
            out.write(key_smash(code, ch, true, &view));
        }
    }
}

fn read_mouse(
    buttons: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    camera: Cameras,
    mut wheel: MessageReader<MouseWheel>,
    time: Res<Time>,
    pointers: Query<&Pointer>,
    mut since_wheel: Local<f32>,
    mut repeat: Local<Repeat>,
    mut out: MessageWriter<Smash>,
) {
    let pos = pointers
        .iter()
        .find(|p| p.who == Who::Mouse)
        .map_or(Vec2::ZERO, |p| p.pos);
    // Every finger counts, each at its own place.
    for touch in touches.iter_just_pressed() {
        out.write(Smash {
            who: Who::Mouse,
            kind: Kind::Click,
            pos: to_world(&camera, touch.position()).unwrap_or(pos),
            dir: None,
            held: false,
        });
    }
    let mut smash = |kind, dir, held| {
        out.write(Smash {
            who: Who::Mouse,
            kind,
            pos,
            dir,
            held,
        });
    };
    for _ in buttons.get_just_pressed() {
        smash(Kind::Click, None, false);
    }
    let down = buttons.get_pressed().next().is_some() || touches.iter().next().is_some();
    if repeat.tick(down, REPEAT, time.delta_secs()) {
        smash(Kind::Click, None, true);
    }

    *since_wheel += time.delta_secs();
    let turned: f32 = wheel.read().map(|w| w.y + w.x).sum();
    if turned != 0.0 && *since_wheel >= WHEEL_GAP {
        *since_wheel = 0.0;
        smash(
            Kind::Wheel,
            Some(IVec2::new(0, turned.signum() as i32)),
            false,
        );
    }
}

#[derive(Default)]
struct PadState {
    pushed: bool,
    direction: Repeat,
    button: Repeat,
}

fn read_pads(
    pads: Query<(Entity, &Gamepad)>,
    slots: Res<PadSlots>,
    time: Res<Time>,
    pointers: Query<&Pointer>,
    mut states: Local<Vec<PadState>>,
    mut out: MessageWriter<Smash>,
) {
    let dt = time.delta_secs();
    for (entity, pad) in &pads {
        let Some(slot) = slots.0.iter().position(|e| *e == entity) else {
            continue;
        };
        if states.len() <= slot {
            states.resize_with(slot + 1, PadState::default);
        }
        let state = &mut states[slot];
        let who = Who::Pad(slot);
        let pos = pointers
            .iter()
            .find(|p| p.who == who)
            .map_or(Vec2::ZERO, |p| p.pos);
        let mut smash = |kind, dir, held| {
            out.write(Smash {
                who,
                kind,
                pos,
                dir,
                held,
            });
        };

        let is_dpad = |b: &GamepadButton| {
            use GamepadButton::*;
            matches!(b, DPadUp | DPadDown | DPadLeft | DPadRight)
        };
        for _ in pad.get_just_pressed().filter(|b| !is_dpad(b)) {
            smash(Kind::Button, None, false);
        }
        let held = pad.get_pressed().any(|b| !is_dpad(b));
        if state.button.tick(held, REPEAT, dt) {
            smash(Kind::Button, None, true);
        }

        // Two thresholds, so that a wobbly stick counts once.
        let push = pad.left_stick() + pad.right_stick() + pad.dpad();
        let pushed = push.length() > if state.pushed { 0.35 } else { 0.6 };
        let dir = if push.x.abs() > push.y.abs() {
            IVec2::new(push.x.signum() as i32, 0)
        } else {
            IVec2::new(0, push.y.signum() as i32)
        };
        if pushed && !state.pushed {
            smash(Kind::Stick, Some(dir), false);
        }
        state.pushed = pushed;
        if state.direction.tick(pushed, REPEAT_DIR, dt) {
            smash(Kind::Stick, Some(dir), true);
        }
    }
}

fn draw_pointers(
    time: Res<Time>,
    scene: Res<State<Scene>>,
    mut smashes: MessageReader<Smash>,
    mut pointers: Query<(&mut Pointer, &mut Transform, &mut Visibility)>,
) {
    let clicked: Vec<Who> = smashes
        .read()
        .filter(|s| s.is_pointing())
        .map(|s| s.who)
        .collect();
    let dt = time.delta_secs();
    // In the walking games a controller moves its animal, not a pointer.
    let walking = scene.walking();
    for (mut p, mut at, mut visible) in &mut pointers {
        let click = clicked.contains(&p.who);
        p.idle = if click || p.delta.length() > 0.5 {
            0.0
        } else {
            p.idle + dt
        };
        p.squash = if click {
            1.0
        } else {
            p.squash * (1.0 - ease(9.0, dt))
        };
        at.translation = p.pos.extend(90.0);
        at.scale = flat(1.0 - 0.3 * p.squash);
        let hide = (walking && p.who != Who::Mouse) || !p.is_active();
        visible.set_if_neq(if hide {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

/// A pointer pushed against the edge of the screen can't move, so it bumps.
fn bump(
    mut kit: Kit,
    scene: Res<State<Scene>>,
    mut smashes: MessageReader<Smash>,
    pointers: Query<&Pointer>,
) {
    if scene.walking() {
        // Controllers move an animal there, and their pointers are hidden.
        smashes.clear();
        return;
    }
    let edge = kit.view.half - Vec2::splat(32.0);
    for smash in smashes.read().filter(|s| s.is_stick()) {
        let stuck = pointers
            .iter()
            .any(|p| p.who == smash.who && p.pos.abs().cmpge(edge).any() && p.is_active());
        if stuck {
            kit.ripple(smash.pos, smash.who.color());
            kit.play(Play::Drum(0));
        }
    }
}

/// The letter or digit on a key, whatever the layout, shift or num lock say.
fn typed_char(logical: &Key, code: KeyCode) -> Option<char> {
    if let Key::Character(text) = logical
        && let Some(c) = text.chars().next().filter(char::is_ascii_alphanumeric)
    {
        return Some(c.to_ascii_uppercase());
    }
    // Other alphabets, and letters typed with ALT GR, count as the key they're on.
    let foreign = match logical {
        Key::Character(text) => !text.is_ascii(),
        Key::Dead(_) | Key::Unidentified(_) => true,
        _ => false,
    };
    if foreign && let Some(c) = key_letter(code) {
        return Some(c);
    }
    let digit = |keys: [KeyCode; 10]| keys.iter().position(|k| *k == code);
    use KeyCode::*;
    digit([
        Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
    ])
    .or_else(|| {
        digit([
            Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7, Numpad8,
            Numpad9,
        ])
    })
    .and_then(|d| char::from_digit(d as u32, 10))
}

fn key_letter(code: KeyCode) -> Option<char> {
    // The names are KeyA to KeyZ.
    format!("{code:?}").strip_prefix("Key")?.chars().next()
}

fn key_dir(code: KeyCode) -> Option<IVec2> {
    match code {
        KeyCode::ArrowUp | KeyCode::KeyW => Some(IVec2::Y),
        KeyCode::ArrowDown | KeyCode::KeyS => Some(IVec2::NEG_Y),
        KeyCode::ArrowLeft | KeyCode::KeyA => Some(IVec2::NEG_X),
        KeyCode::ArrowRight | KeyCode::KeyD => Some(IVec2::X),
        _ => None,
    }
}

/// Where a key sits on the keyboard, as -1..1 in both directions.
fn key_spot(code: KeyCode) -> Option<Vec2> {
    use KeyCode::*;
    let rows: [&[KeyCode]; 6] = [
        &[
            Escape, F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, Delete,
        ],
        &[
            Backquote, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
            Digit0, Minus, Equal, Backspace,
        ],
        &[
            Tab,
            KeyQ,
            KeyW,
            KeyE,
            KeyR,
            KeyT,
            KeyY,
            KeyU,
            KeyI,
            KeyO,
            KeyP,
            BracketLeft,
            BracketRight,
            Backslash,
        ],
        &[
            CapsLock, KeyA, KeyS, KeyD, KeyF, KeyG, KeyH, KeyJ, KeyK, KeyL, Semicolon, Quote, Enter,
        ],
        &[
            ShiftLeft, KeyZ, KeyX, KeyC, KeyV, KeyB, KeyN, KeyM, Comma, Period, Slash, ShiftRight,
            ArrowUp,
        ],
        &[
            ControlLeft,
            SuperLeft,
            AltLeft,
            Space,
            AltRight,
            ControlRight,
            ArrowLeft,
            ArrowDown,
            ArrowRight,
        ],
    ];
    rows.iter().enumerate().find_map(|(y, row)| {
        let x = row.iter().position(|k| *k == code)?;
        Some(Vec2::new(
            x as f32 / (row.len() - 1) as f32 * 2.0 - 1.0,
            1.0 - y as f32 / 5.0 * 2.0,
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_survive_shift_and_num_lock() {
        assert_eq!(
            typed_char(&Key::Character("!".into()), KeyCode::Digit1),
            Some('1')
        );
        assert_eq!(typed_char(&Key::End, KeyCode::Numpad1), Some('1'));
    }

    #[test]
    fn letters_follow_the_layout_not_the_key_position() {
        // The key right of Tab types "a" on a French keyboard.
        assert_eq!(
            typed_char(&Key::Character("a".into()), KeyCode::KeyQ),
            Some('A')
        );
    }

    #[test]
    fn letters_typed_with_alt_gr_still_count() {
        assert_eq!(
            typed_char(&Key::Character("ß".into()), KeyCode::KeyS),
            Some('S')
        );
        assert_eq!(
            typed_char(&Key::Character(",".into()), KeyCode::Comma),
            None
        );
    }

    #[test]
    fn holding_repeats_gently() {
        let mut repeat = Repeat::default();
        let count = |repeat: &mut Repeat| (0..100).filter(|_| repeat.tick(true, 0.5, 0.02)).count();
        assert!((3..=4).contains(&count(&mut repeat)));
        assert!(!repeat.tick(false, 0.5, 0.02));
    }

    #[test]
    fn keys_map_to_their_side_of_the_screen() {
        assert!(key_spot(KeyCode::KeyQ).unwrap().x < key_spot(KeyCode::KeyP).unwrap().x);
        assert!(key_spot(KeyCode::Digit5).unwrap().y > key_spot(KeyCode::Space).unwrap().y);
        assert_eq!(key_spot(KeyCode::MediaPlayPause), None);
    }
}
