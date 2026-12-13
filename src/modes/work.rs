//! The toolkit behind the grown-ups' programs: windows, buttons and text that
//! look like real software.
//!
//! Each part of the screen is a [`Screen`]. When something in it changes, the
//! whole part is painted again from the game's state with a [`Brush`], which
//! also remembers where the buttons are.

use crate::{
    Scene, View,
    art::{Art, flat},
    emoji::Emoji,
    fx::Kit,
    input::{Kind, Pointer, Smash, Who},
    sound::Play,
    voice_clips::CLIPS,
};
use bevy::{prelude::*, sprite::Anchor, text::FontSize};

/// Programs are laid out at least this wide. On a narrower screen everything
/// gets smaller instead.
const LEAST_WIDTH: f32 = 1600.0;

/// How wide a character of code is, as a part of the text size.
pub const MONO: f32 = 0.6;

pub const WHITE: Color = Color::WHITE;
pub const BLUE: Color = Color::srgb(0.16, 0.47, 0.95);
pub const GREEN: Color = Color::srgb(0.20, 0.70, 0.36);
pub const RED: Color = Color::srgb(0.93, 0.28, 0.28);
pub const DARK: Color = Color::srgb(0.13, 0.15, 0.20);
pub const GREY: Color = Color::srgb(0.45, 0.49, 0.56);

/// The space a program is laid out in, with its middle at zero.
#[derive(Clone, Copy)]
pub struct Stage {
    pub size: Vec2,
    pub scale: f32,
}

impl Stage {
    pub fn new(view: &View) -> Self {
        let scale = (view.half.x * 2.0 / LEAST_WIDTH).min(1.0);
        Self {
            size: view.half * 2.0 / scale,
            scale,
        }
    }

    pub fn rect(&self) -> Rect {
        Rect::from_center_size(Vec2::ZERO, self.size)
    }

    /// From a place in the world to a place in the program.
    pub fn local(&self, pos: Vec2) -> Vec2 {
        pos / self.scale
    }

    pub fn world(&self, pos: Vec2) -> Vec2 {
        pos * self.scale
    }
}

/// Cutting a rectangle into parts, the way a program divides its window.
pub trait Cut {
    fn cut_top(&mut self, height: f32) -> Rect;
    fn cut_bottom(&mut self, height: f32) -> Rect;
    fn cut_left(&mut self, width: f32) -> Rect;
    fn cut_right(&mut self, width: f32) -> Rect;
    /// Cell `i` of a grid of equal cells, left to right and top to bottom.
    fn cell(&self, i: usize, columns: usize, rows: usize) -> Rect;
}

impl Cut for Rect {
    fn cut_top(&mut self, height: f32) -> Rect {
        let part = Rect::new(self.min.x, self.max.y - height, self.max.x, self.max.y);
        self.max.y -= height;
        part
    }

    fn cut_bottom(&mut self, height: f32) -> Rect {
        let part = Rect::new(self.min.x, self.min.y, self.max.x, self.min.y + height);
        self.min.y += height;
        part
    }

    fn cut_left(&mut self, width: f32) -> Rect {
        let part = Rect::new(self.min.x, self.min.y, self.min.x + width, self.max.y);
        self.min.x += width;
        part
    }

    fn cut_right(&mut self, width: f32) -> Rect {
        let part = Rect::new(self.max.x - width, self.min.y, self.max.x, self.max.y);
        self.max.x -= width;
        part
    }

    fn cell(&self, i: usize, columns: usize, rows: usize) -> Rect {
        let size = self.size() / Vec2::new(columns as f32, rows as f32);
        let min = Vec2::new(
            self.min.x + (i % columns) as f32 * size.x,
            self.max.y - (i / columns + 1) as f32 * size.y,
        );
        Rect::from_corners(min, min + size)
    }
}

/// One part of a program, and the buttons in it.
pub struct Screen<A> {
    root: Option<Entity>,
    hits: Vec<(Rect, A)>,
    pub at: Vec2,
}

impl<A> Default for Screen<A> {
    fn default() -> Self {
        Self {
            root: None,
            hits: Vec::new(),
            at: Vec2::ZERO,
        }
    }
}

impl<A: Copy> Screen<A> {
    /// Paints this part again. `depth` says what lies on top of what.
    pub fn paint(
        &mut self,
        kit: &mut Kit,
        scene: Scene,
        depth: f32,
        draw: impl FnOnce(&mut Brush<A>),
    ) {
        self.close(kit);
        let scale = Stage::new(&kit.view).scale;
        let mut hits = Vec::new();
        let art = &kit.art;
        let root = kit
            .commands
            .spawn((
                DespawnOnExit(scene),
                Transform::from_translation((self.at * scale).extend(depth))
                    .with_scale(flat(scale)),
                Visibility::default(),
            ))
            .with_children(|parent| {
                draw(&mut Brush {
                    parent,
                    art,
                    z: 0.0,
                    hits: &mut hits,
                });
            })
            .id();
        self.root = Some(root);
        self.hits = hits;
    }

    pub fn close(&mut self, kit: &mut Kit) {
        if let Some(old) = self.root.take() {
            kit.commands.entity(old).try_despawn();
        }
        self.hits.clear();
    }

    pub fn root(&self) -> Option<Entity> {
        self.root
    }

    /// The space of the topmost button at a place in the program.
    fn area(&self, pos: Vec2) -> Option<Rect> {
        let at = self.at;
        let mut hits = self.hits.iter().rev();
        hits.find(|(area, _)| area.contains(pos - at))
            .map(|(area, _)| Rect::from_corners(area.min + at, area.max + at))
    }

    /// The topmost button at a place in the program.
    pub fn hit(&self, pos: Vec2) -> Option<A> {
        let pos = pos - self.at;
        self.hits
            .iter()
            .rev()
            .find(|(area, _)| area.contains(pos))
            .map(|(_, action)| *action)
    }
}

/// The clip that reads a text aloud, if tools/make_voice.py made one.
pub fn read_aloud(text: &str) -> Option<Play> {
    let words: Vec<String> = text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    let name = format!("text_{}", words.join("_"));
    let clip = CLIPS.iter().find(|c| c.0 == name)?;
    Some(Play::Say(clip.0))
}

/// Larger than this, it is a pane and not a button.
const LARGEST_BUTTON: Vec2 = Vec2::new(640.0, 450.0);

/// A program whose buttons light up under a pointer, so that moving the mouse
/// does something too.
pub trait Hover: Resource {
    type Button: Copy;
    const SCENE: Scene;
    /// The parts of the program, the topmost first.
    fn screens(&self) -> Vec<&Screen<Self::Button>>;
}

/// The light on the button under somebody's pointer.
#[derive(Component)]
pub struct Glow(Who, Rect);

pub fn hover<P: Hover>(
    mut kit: Kit,
    program: Res<P>,
    pointers: Query<&Pointer>,
    glows: Query<(Entity, &Glow)>,
) {
    let stage = Stage::new(&kit.view);
    let screens = program.screens();
    let mut wanted: Vec<(Who, Rect)> = pointers
        .iter()
        .filter(|p| p.is_hovering())
        .filter_map(|p| {
            let pos = stage.local(p.pos);
            let area = screens.iter().find_map(|s| s.area(pos))?;
            let small = area.size().cmple(LARGEST_BUTTON).all();
            small.then_some((p.who, area))
        })
        .collect();
    for (entity, glow) in &glows {
        match wanted.iter().position(|w| *w == (glow.0, glow.1)) {
            Some(i) => {
                wanted.swap_remove(i);
            }
            None => kit.commands.entity(entity).try_despawn(),
        }
    }
    for (who, area) in wanted {
        // Only an edge, so that it hides nothing.
        const WIDE: f32 = 7.0;
        let half = area.size() / 2.0 - WIDE / 2.0 - 1.0;
        let light = Color::srgb(0.35, 0.72, 1.0);
        let across = Vec2::new(area.width() - 2.0, WIDE);
        let along = Vec2::new(WIDE, area.height() - 2.0);
        let side = |x: f32, y: f32, size: Vec2| {
            (
                kit.art.panel(size, WIDE / 2.0, light),
                Transform::from_xyz(x, y, 0.0),
            )
        };
        let edge = children![
            side(0.0, half.y, across),
            side(0.0, -half.y, across),
            side(half.x, 0.0, along),
            side(-half.x, 0.0, along),
        ];
        kit.commands.spawn((
            Glow(who, area),
            DespawnOnExit(P::SCENE),
            Transform::from_translation(stage.world(area.center()).extend(34.0))
                .with_scale(flat(stage.scale)),
            Visibility::default(),
            edge,
        ));
    }
}

/// Paints a part of a program. Whatever is painted later goes on top.
pub struct Brush<'a, 'w, A> {
    parent: &'a mut ChildSpawnerCommands<'w>,
    pub art: &'a Art,
    z: f32,
    hits: &'a mut Vec<(Rect, A)>,
}

impl<A> Brush<'_, '_, A> {
    pub fn put(&mut self, at: Vec2, what: impl Bundle) -> EntityCommands<'_> {
        self.z += 0.005;
        self.parent
            .spawn((what, Transform::from_translation(at.extend(self.z))))
    }

    /// Makes an area do something when it is clicked.
    pub fn hit(&mut self, area: Rect, action: A) {
        self.hits.push((area, action));
    }

    pub fn panel(&mut self, area: Rect, radius: f32, color: Color) -> EntityCommands<'_> {
        let sprite = self.art.panel(area.size(), radius, color);
        self.put(area.center(), sprite)
    }

    pub fn shadow(&mut self, area: Rect) {
        let sprite = self.art.shadow(area.size());
        self.put(area.center() - Vec2::Y * 12.0, sprite);
    }

    pub fn disc(&mut self, at: Vec2, size: f32, color: Color) -> EntityCommands<'_> {
        let sprite = self.art.shape(&self.art.disc, size, color);
        self.put(at, sprite)
    }

    pub fn emoji(&mut self, at: Vec2, size: f32, picture: Emoji) -> EntityCommands<'_> {
        let sprite = self.art.emoji(picture, size);
        self.put(at, sprite)
    }

    /// Ordinary text. `anchor` is the part of the text that sits on `at`.
    pub fn text(
        &mut self,
        at: Vec2,
        anchor: Anchor,
        size: f32,
        color: Color,
        text: impl Into<String>,
    ) -> EntityCommands<'_> {
        let font = self.art.plain_font();
        self.put(
            at,
            (
                Text2d::new(text),
                TextFont {
                    font,
                    font_size: FontSize::Px(size),
                    ..default()
                },
                TextColor(color),
                anchor,
            ),
        )
    }

    /// Code, starting at the left, in as many colours as needed.
    pub fn code(&mut self, at: Vec2, size: f32, parts: &[(String, Color)]) {
        let font = TextFont {
            font: self.art.mono_font(),
            font_size: FontSize::Px(size),
            ..default()
        };
        self.put(at, (Text2d::default(), font.clone(), Anchor::CENTER_LEFT))
            .with_children(|line| {
                for (text, color) in parts {
                    line.spawn((TextSpan::new(text.clone()), font.clone(), TextColor(*color)));
                }
            });
    }

    /// A button with a word on it.
    pub fn button(&mut self, area: Rect, color: Color, text: &str, size: f32, action: A) {
        self.panel(area, 12.0, color);
        self.text(area.center(), Anchor::CENTER, size, WHITE, text);
        self.hit(area, action);
    }

    /// The three dots in the corner of a window.
    pub fn lights(&mut self, bar: Rect) {
        for (i, color) in [RED, Color::srgb(0.98, 0.74, 0.18), GREEN]
            .into_iter()
            .enumerate()
        {
            let at = Vec2::new(bar.min.x + 34.0 + i as f32 * 34.0, bar.center().y);
            self.disc(at, 22.0, color);
        }
    }
}

/// "cow" becomes "Cow".
pub fn title_case(name: &str) -> String {
    let mut letters = name.chars();
    letters
        .next()
        .map(|c| c.to_ascii_uppercase().to_string() + letters.as_str())
        .unwrap_or_default()
}

/// A blinking text cursor.
#[derive(Component)]
pub struct Caret;

/// The key that was just pressed, floating up and fading away.
#[derive(Component)]
struct KeyCap(f32);

/// Shows which letter or number was pressed, like the cap of the key. It rises
/// from the bottom of `area`, left to right as on the keyboard.
pub fn key_cap(kit: &mut Kit, smash: &Smash, area: Rect) {
    let Kind::Key { code, .. } = smash.kind else {
        return;
    };
    let name = smash
        .letter()
        .map(String::from)
        .or_else(|| smash.digit().map(|d| d.to_string()))
        .or_else(|| key_name(code).map(String::from));
    let Some(name) = name.filter(|_| !smash.held) else {
        return;
    };
    let stage = Stage::new(&kit.view);
    let wide = if name.chars().count() > 1 {
        170.0
    } else {
        100.0
    };
    let size = if wide > 100.0 { 34.0 } else { 62.0 };
    let across = smash.pos.x / kit.view.half.x * 0.5 + 0.5;
    let spare = (area.width() - wide).max(0.0);
    // Rows of keys are a little apart, so that A doesn't hide Z.
    let row = smash.pos.y / kit.view.half.y;
    let at = Vec2::new(
        area.min.x + wide / 2.0 + (across * spare - row * 130.0).clamp(0.0, spare),
        area.min.y + 130.0 + row * 110.0,
    );
    let at = stage.world(at);
    let (edge, face) = (
        kit.art
            .panel(Vec2::new(wide, 100.0), 18.0, Color::srgb(0.62, 0.66, 0.74)),
        kit.art.panel(
            Vec2::new(wide - 14.0, 82.0),
            14.0,
            Color::srgb(0.97, 0.98, 1.0),
        ),
    );
    let text = kit.art.text(name, size, DARK);
    kit.commands.spawn((
        KeyCap(0.0),
        Transform::from_translation(at.extend(38.0)).with_scale(flat(stage.scale)),
        Visibility::default(),
        children![
            edge,
            (face, Transform::from_xyz(0.0, 5.0, 0.1)),
            (text, Transform::from_xyz(0.0, 6.0, 0.2)),
        ],
    ));
}

fn key_name(code: KeyCode) -> Option<&'static str> {
    use KeyCode::*;
    Some(match code {
        Space => "space",
        Enter | NumpadEnter => "enter",
        Backspace => "delete",
        Tab => "tab",
        ShiftLeft | ShiftRight => "shift",
        ControlLeft | ControlRight => "ctrl",
        AltLeft | AltRight => "alt",
        ArrowUp => "up",
        ArrowDown => "down",
        ArrowLeft => "left",
        ArrowRight => "right",
        _ => return None,
    })
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (blink, float_caps)).add_systems(
        Update,
        (|mut commands: Commands, caps: Query<Entity, With<KeyCap>>| {
            for cap in &caps {
                commands.entity(cap).try_despawn();
            }
        })
        .run_if(state_changed::<Scene>),
    );
}

fn blink(time: Res<Time>, mut carets: Query<&mut Visibility, With<Caret>>) {
    let on = time.elapsed_secs() % 1.0 < 0.6;
    for mut visible in &mut carets {
        visible.set_if_neq(if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

fn float_caps(
    kit: Kit,
    mut commands: Commands,
    mut caps: Query<(Entity, &mut KeyCap, &mut Transform)>,
) {
    let scale = Stage::new(&kit.view).scale;
    for (entity, mut cap, mut at) in &mut caps {
        cap.0 += kit.dt() * 1.7;
        if cap.0 >= 1.0 {
            commands.entity(entity).try_despawn();
            continue;
        }
        at.translation.y += 170.0 * scale * kit.dt();
        let grow = (cap.0 * 10.0).min(1.0) * ((1.0 - cap.0) * 4.0).min(1.0);
        at.scale = flat(scale * 0.8 * grow.max(0.01));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cutting_leaves_the_rest() {
        let mut area = Rect::new(0.0, 0.0, 100.0, 50.0);
        assert_eq!(area.cut_top(10.0), Rect::new(0.0, 40.0, 100.0, 50.0));
        assert_eq!(area.cut_left(30.0), Rect::new(0.0, 0.0, 30.0, 40.0));
        assert_eq!(area, Rect::new(30.0, 0.0, 100.0, 40.0));
        // The first cell is at the top left.
        assert_eq!(area.cell(0, 2, 2), Rect::new(30.0, 20.0, 65.0, 40.0));
    }
}
