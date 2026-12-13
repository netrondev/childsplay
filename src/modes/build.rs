//! A 3D drawing program. Every key puts the next blocks in place, until a
//! house, a rocket or a robot stands there and starts to turn.

use super::messages::spoken;
use super::work::{
    BLUE, Brush, Cut, GREEN, GREY, Hover, Screen, Stage, WHITE, hover, key_cap, title_case,
};
use crate::{
    Scene,
    art::{ease, pick, rnd},
    emoji::{self, Emoji},
    fx::Kit,
    input::{Kind, Pointer, Smash, Who},
    sound::Play,
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    mesh::PrimitiveTopology,
    prelude::*,
    sprite::Anchor,
    sprite_render::{AlphaMode2d, ColorMaterial, MeshMaterial2d},
};
use std::f32::consts::{FRAC_PI_4, TAU};

/// Block colours. A model names them by their first letter.
const COLORS: [(char, &str, Color); 10] = [
    ('r', "red", Color::srgb(0.93, 0.28, 0.30)),
    ('o', "orange", Color::srgb(0.98, 0.58, 0.20)),
    ('y', "yellow", Color::srgb(0.99, 0.82, 0.26)),
    ('g', "green", Color::srgb(0.32, 0.74, 0.38)),
    ('b', "blue", Color::srgb(0.26, 0.56, 0.96)),
    ('p', "purple", Color::srgb(0.62, 0.42, 0.94)),
    ('k', "pink", Color::srgb(0.98, 0.52, 0.76)),
    ('w', "white", Color::srgb(0.95, 0.96, 0.98)),
    ('s', "grey", Color::srgb(0.58, 0.62, 0.70)),
    ('n', "brown", Color::srgb(0.58, 0.38, 0.24)),
];

struct Plan {
    name: &'static str,
    clip: &'static str,
    icon: Emoji,
    /// From the ground up. Each layer is seen from above, the front row last.
    layers: &'static [&'static str],
}

const PLANS: [Plan; 12] = [
    Plan {
        name: "house",
        clip: "a_house",
        icon: emoji::HOUSE,
        layers: &[
            "yyyyy/y...y/y...y/y...y/yynyy",
            "yybyy/y...y/b...b/y...y/yynyy",
            "yyyyy/y...y/y...y/y...y/yyyyy",
            "rrrrr/rrrrr/rrrrr/rrrrr/rrrrr",
            "...../.rrr./.rrr./.rrr./.....",
            "...../...../..r../...../.....",
        ],
    },
    Plan {
        name: "rocket",
        clip: "a_rocket",
        icon: emoji::ROCKET,
        layers: &[
            "..r../..s../rssss/..s../..r..",
            "..r../.www./rwwwr/.www./..r..",
            "...../.www./.www./.www./.....",
            "...../.www./.www./.wbw./.....",
            "...../.www./.www./.wbw./.....",
            "...../.www./.www./.www./.....",
            "...../..r../.rrr./..r../.....",
            "...../...../..r../...../.....",
        ],
    },
    Plan {
        name: "robot",
        clip: "a_robot",
        icon: emoji::ROBOT,
        layers: &[
            ".s.s./.s.s./.s.s.",
            ".b.b./.b.b./.....",
            ".bbb./sbbbs/.bbb.",
            ".bbb./sbbbs/.byb.",
            ".bbb./sbbbs/.bbb.",
            "...../..s../.....",
            ".sss./.sss./.sss.",
            ".sss./.sss./.gsg.",
            ".sss./.sss./.sss.",
            "...../..r../.....",
        ],
    },
    Plan {
        name: "castle",
        clip: "a_castle",
        icon: emoji::CASTLE,
        layers: &[
            "sssss/s...s/s...s/s...s/ssnss",
            "sssss/s...s/s...s/s...s/ssnss",
            "sssss/s...s/s...s/s...s/sssss",
            "s.s.s/...../s...s/...../s.s.s",
            "r...r/...../...../...../r...r",
        ],
    },
    Plan {
        name: "snowman",
        clip: "a_snowman",
        icon: emoji::SNOWMAN,
        layers: &[
            ".www./wwwww/wwwww/wwwww/.www.",
            ".www./wwwww/wwwww/wwwww/.wsw.",
            "..w../.www./wwwww/.www./..w..",
            "...../.www./nwwwn/.wsw./.....",
            "...../..r../.rrr./..r../..r..",
            "...../.www./.www./.www./..o..",
            "...../.www./.www./.sws./.....",
            "...../.bbb./.bbb./.bbb./.....",
            "...../..b../.bbb./..b../.....",
        ],
    },
    Plan {
        name: "boat",
        clip: "a_boat",
        icon: emoji::BOAT,
        layers: &[
            "......./.rrrrr./.......",
            ".rrrrr./rnnnnnr/.rrrrr.",
            "......./...n.../.......",
            "......./.wwnw../.......",
            "......./.wwnw../.......",
            "......./..wnw../.......",
            "......./..wn.../.......",
            "......./...n.../.......",
            "......./...ny../.......",
        ],
    },
    Plan {
        name: "car",
        clip: "a_car",
        icon: emoji::CAR,
        layers: &[
            ".s...s./......./.s...s.",
            "rrrrrrr/rrrrrrr/yrrrrry",
            "rrrrrrr/rrrrrrr/rrrrrrr",
            "..bbb../.rrrrr./..bbb..",
            "..rrr../..rrr../..rrr..",
        ],
    },
    Plan {
        name: "tree",
        clip: "a_tree",
        icon: emoji::TREE,
        layers: &[
            "...../...../..n../...../.....",
            "...../...../..n../...../.....",
            ".ggg./ggggg/ggngg/ggrgg/.ggg.",
            ".ggg./ggggg/ggggg/ggggg/.grg.",
            ".rgg./ggggg/ggggg/ggggg/.ggg.",
            "...../.ggg./.ggg./.grg./.....",
            "...../...../..g../...../.....",
        ],
    },
    Plan {
        name: "heart",
        clip: "a_heart",
        icon: emoji::HEART,
        layers: &[
            "...r.../...r...",
            "..rrr../..rrr..",
            ".rrrrr./.rrrrr.",
            "rrrrrrr/rrrrrrr",
            "rkrrrrr/rkrrrrr",
            ".rr.rr./.rr.rr.",
        ],
    },
    Plan {
        name: "cake",
        clip: "a_cake",
        icon: emoji::CAKE,
        layers: &[
            ".kkk./kkkkk/kkkkk/kkkkk/.kkk.",
            ".www./wwwww/wwwww/wwwww/.www.",
            ".kkk./kkkkk/kkkkk/kkkkk/.kkk.",
            "...../.b.b./...../.g.g./.....",
            "...../.o.o./...../.o.o./.....",
        ],
    },
    Plan {
        name: "duck",
        clip: "a_duck",
        icon: emoji::DUCK,
        layers: &[
            ".yyy../yyyyy./.yyy..",
            "yyyyy./yyyyy./yyyyy.",
            ".yyy../yyyyy./.yyy..",
            "..yyy./..yyy./..yyy.",
            "..yyy./..yyyo/..yyn.",
            "..yyy./..yyy./..yyy.",
        ],
    },
    Plan {
        name: "fish",
        clip: "a_fish",
        icon: emoji::FISH,
        layers: &[
            "......../...oo.../........",
            "...ow.../..oowo.o/...ow...",
            "..oowo../.ooowooo/..oowo..",
            "..oowo../oooowoo./..nowo..",
            "...ow.../..oowo.o/...ow...",
            "......../...oo.../........",
        ],
    },
];

/// About this many presses finish a model.
const PRESSES: usize = 34;
/// Presses until a colour from the palette runs out.
const CLICKED_PAINT: usize = 8;
const DONE_SECONDS: f32 = 7.0;
/// However much it is played with, the next one comes after this.
const MOST_SECONDS: f32 = 8.0;
/// After this much of a party, the next key goes on building.
const PARTY_SECONDS: f32 = 2.8;
/// The turn that shows the front of a model.
const FRONT: f32 = 0.45;
/// Confetti flies behind the model, so that it can be seen.
const BEHIND: f32 = 2.0;
/// How steeply we look down, in radians.
const PITCH: f32 = 0.50;

struct Block {
    at: Vec3,
    color: usize,
    /// The colour in the plan.
    plan: usize,
    /// How high above its place it still is, once it is there at all.
    drop: Option<f32>,
}

#[derive(Clone, Copy, Debug)]
enum Button {
    Viewport,
    Color(Option<usize>),
    Plan(usize),
    Undo,
    Turn(f32),
}

#[derive(Resource)]
struct Model {
    plan: usize,
    blocks: Vec<Block>,
    placed: usize,
    /// The colour a child picked, or `None` for the colours of the plan.
    color: Option<usize>,
    /// The chosen colour runs out after this many presses, or everything
    /// would end up in one colour.
    paint: usize,
    turn: f32,
    goal: f32,
    zoom: f32,
    done: Option<f32>,
    /// Seconds since it was finished. Playing with it makes it stay longer.
    shown: f32,
    /// This finished model was chosen again, so build it again.
    again: bool,
    /// The other models, as far as they got: nothing a child made is lost.
    shelf: [(Vec<Block>, usize); PLANS.len()],
    /// Which models were ever finished.
    stars: [bool; PLANS.len()],
    /// Finished models that a child painted are kept until they choose to
    /// build them again.
    painted: [bool; PLANS.len()],
    /// The turn in which each was finished.
    built: [usize; PLANS.len()],
    /// How often each was built again. Every time it gets other colours.
    laps: [usize; PLANS.len()],
    jump: f32,
    grab: Option<Who>,
    /// Where each block is on screen, nearest last, for painting them.
    faces: Vec<(usize, [Vec2; 4])>,
    /// The middle of each block on screen.
    middles: Vec<Vec2>,
    /// The viewport behind the model, and the panes in front of it.
    back: Screen<Button>,
    screen: Screen<Button>,
    stale: bool,
}

impl Default for Model {
    fn default() -> Self {
        Self {
            plan: 0,
            blocks: blocks(&PLANS[0], 0),
            placed: 0,
            color: None,
            paint: 0,
            turn: 0.6,
            goal: 0.6,
            zoom: 1.0,
            done: None,
            shown: 0.0,
            again: false,
            shelf: default(),
            stars: [false; PLANS.len()],
            painted: [false; PLANS.len()],
            built: [0; PLANS.len()],
            laps: [0; PLANS.len()],
            jump: 0.0,
            grab: None,
            faces: Vec::new(),
            middles: Vec::new(),
            back: default(),
            screen: default(),
            stale: true,
        }
    }
}

/// A blue house the second time, and a green one after that.
fn other_color(color: usize, lap: usize) -> usize {
    const BRIGHT: [usize; 7] = [0, 4, 3, 5, 1, 6, 2];
    const GREY: [usize; 4] = [8, 6, 5, 4];
    match BRIGHT.iter().position(|c| *c == color) {
        Some(i) => BRIGHT[(i + lap) % BRIGHT.len()],
        None if color == GREY[0] => GREY[lap % GREY.len()],
        None => color,
    }
}

/// Reads a plan, centred on the floor, in the order it gets built.
fn blocks(plan: &Plan, lap: usize) -> Vec<Block> {
    let mut all = Vec::new();
    for (y, layer) in plan.layers.iter().enumerate() {
        let rows: Vec<_> = layer.split('/').collect();
        let depth = rows.len() as f32;
        for (z, row) in rows.iter().enumerate() {
            let width = row.len() as f32;
            for (x, sign) in row.chars().enumerate() {
                let Some(color) = COLORS.iter().position(|c| c.0 == sign) else {
                    continue;
                };
                let color = other_color(color, lap);
                let at = Vec3::new(
                    x as f32 - (width - 1.0) / 2.0,
                    y as f32 + 0.5,
                    // The front row is nearest to us.
                    (depth - 1.0) / 2.0 - z as f32,
                );
                all.push(Block {
                    at,
                    color,
                    plan: color,
                    drop: None,
                });
            }
        }
    }
    all
}

impl Model {
    /// Puts this model on the shelf and goes on with another one.
    fn start(&mut self, plan: usize) {
        self.shelf[self.plan] = (std::mem::take(&mut self.blocks), self.placed);
        self.plan = plan % PLANS.len();
        (self.blocks, self.placed) = std::mem::take(&mut self.shelf[self.plan]);
        if self.blocks.is_empty() {
            self.blocks = blocks(&PLANS[self.plan], self.laps[self.plan]);
        }
        for block in &mut self.blocks[..self.placed] {
            block.drop = Some(0.0);
        }
        // For a finished one, past the moment of the fanfare.
        self.done = (self.placed == self.blocks.len()).then_some(1.0);
        self.fresh();
    }

    fn can_restart(&self) -> bool {
        self.done.is_some() && !self.painted[self.plan] && self.shown > 2.0
    }

    /// Builds the same model once more.
    fn restart(&mut self) {
        self.laps[self.plan] += 1;
        self.painted[self.plan] = false;
        self.blocks = blocks(&PLANS[self.plan], self.laps[self.plan]);
        self.placed = 0;
        self.done = None;
        self.fresh();
    }

    fn fresh(&mut self) {
        self.again = self.done.is_some() && !self.painted[self.plan];
        self.zoom = 1.0;
        self.shown = 0.0;
        self.color = None;
        self.stale = true;
        self.faces.clear();
        self.middles.clear();
    }

    /// Goes on building: this one again if it was chosen, or else the next
    /// model that isn't finished yet.
    fn next(&mut self) {
        if self.again {
            self.restart();
            return;
        }
        let others = (1..PLANS.len()).map(|i| (self.plan + i) % PLANS.len());
        let next = others.clone().find(|i| !self.stars[*i]).unwrap_or_else(|| {
            // After the first round, in any order.
            let plain: Vec<_> = others.clone().filter(|i| !self.painted[*i]).collect();
            if !plain.is_empty() {
                return pick(&plain);
            }
            // Everything is painted: take the oldest.
            let oldest = others.min_by_key(|i| self.built[*i]);
            oldest.unwrap_or(0)
        });
        self.start(next);
        if self.done.is_some() {
            self.restart();
        }
    }

    /// How much of a model is there, from 0 to 1.
    fn progress(&self, plan: usize) -> f32 {
        let (blocks, placed) = if plan == self.plan {
            (&self.blocks, self.placed)
        } else {
            (&self.shelf[plan].0, self.shelf[plan].1)
        };
        placed as f32 / blocks.len().max(1) as f32
    }

    /// Somebody is playing with the finished model, so don't take it away yet.
    fn stay(&mut self) {
        if let Some(t) = self.done.as_mut().filter(|t| **t > 1.0) {
            *t = 1.0;
        }
    }

    /// Builds next where somebody pointed.
    fn aim(&mut self, pos: Vec2) {
        let touched = self
            .faces
            .iter()
            .rev()
            .find(|(i, face)| *i >= self.placed && contains(face, pos))
            .map(|(i, _)| *i);
        let nearest = || {
            let far = |i: &usize| self.middles[*i].distance_squared(pos);
            (self.placed..self.middles.len()).min_by(|a, b| far(a).total_cmp(&far(b)))
        };
        let Some(first) = touched.or_else(nearest) else {
            return;
        };
        let at = self.blocks[first].at;
        let far = |b: &Block| b.at.distance_squared(at);
        self.blocks[self.placed..].sort_by(|a, b| far(a).total_cmp(&far(b)));
        // These belong to the old order.
        self.faces.clear();
        self.middles.clear();
    }

    /// Puts the next few blocks in place.
    fn add(&mut self, kit: &mut Kit) {
        let step = self.blocks.len().div_ceil(PRESSES);
        // Colours that a child chose are worth keeping.
        self.painted[self.plan] |= self.color.is_some();
        for i in 0..step {
            let Some(block) = self.blocks.get_mut(self.placed) else {
                break;
            };
            block.color = self.color.unwrap_or(block.color);
            block.drop = Some(4.0 + i as f32 * 1.2);
            self.placed += 1;
        }
        self.paint = self.paint.saturating_sub(1);
        if self.paint == 0 {
            self.color = None;
        }
        self.stale = true;
        kit.play(Play::Note(self.placed * 14 / self.blocks.len()));
        if self.placed == self.blocks.len() {
            self.done = Some(0.0);
            self.stars[self.plan] = true;
            let latest = self.built.iter().max().copied().unwrap_or(0);
            self.built[self.plan] = latest + 1;
            // Show it from the front.
            let off = (FRONT - self.goal).rem_euclid(TAU);
            self.goal += if off > TAU / 2.0 { off - TAU } else { off };
        }
    }

    fn undo(&mut self, kit: &mut Kit) {
        if self.placed == 0 {
            kit.play(Play::Drum(3));
            return;
        }
        // Back to work on a finished one.
        self.done = None;
        self.shown = 0.0;
        let step = self.blocks.len().div_ceil(PRESSES);
        for _ in 0..step.min(self.placed) {
            self.placed -= 1;
            let block = &mut self.blocks[self.placed];
            // It comes back in the colour that the child gave it.
            block.drop = None;
        }
        self.stale = true;
        kit.play(Play::Whoosh);
    }
}

impl Hover for Model {
    type Button = Button;
    const SCENE: Scene = Scene::Build;
    fn screens(&self) -> Vec<&Screen<Button>> {
        vec![&self.screen]
    }
}

#[derive(Component)]
struct View3d(Handle<Mesh>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Model>()
        .add_systems(OnEnter(Scene::Build), open)
        .add_systems(
            Update,
            (press, turn, draw_model, paint, hover::<Model>)
                .chain()
                .run_if(in_state(Scene::Build)),
        );
}

fn open(
    mut commands: Commands,
    mut model: ResMut<Model>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // The models are still there, only the screen is new.
    model.back = default();
    model.grab = None;
    model.stale = true;
    let mesh = meshes.add(Canvas::default().into_mesh());
    commands.spawn((
        DespawnOnExit(Scene::Build),
        View3d(mesh.clone()),
        Mesh2d(mesh),
        MeshMaterial2d(materials.add(ColorMaterial {
            alpha_mode: AlphaMode2d::Blend,
            ..default()
        })),
        // Its size changes all the time.
        NoFrustumCulling,
        Transform::from_xyz(0.0, 0.0, 3.0),
    ));
}

struct Layout {
    bar: Rect,
    tree: Rect,
    colors: Rect,
    status: Rect,
    view: Rect,
}

fn layout(stage: &Stage) -> Layout {
    let mut rest = stage.rect();
    let bar = rest.cut_top(124.0);
    let status = rest.cut_bottom(58.0);
    let tree = rest.cut_left(330.0);
    let colors = rest.cut_right(200.0);
    Layout {
        bar,
        tree,
        colors,
        status,
        view: rest,
    }
}

fn press(mut kit: Kit, mut model: ResMut<Model>, mut smashes: MessageReader<Smash>) {
    let stage = Stage::new(&kit.view);
    let model = &mut *model;
    for smash in smashes.read() {
        if smash.is_stick() {
            continue;
        }
        let pointing = smash.is_pointing();
        kit.play(if pointing { Play::Tick } else { Play::Key });
        let mut button = Button::Viewport;
        if smash.kind == Kind::Wheel {
            let up = smash.dir.is_some_and(|d| d.y > 0);
            model.zoom = (model.zoom * if up { 1.12 } else { 0.9 }).clamp(0.6, 1.5);
            kit.play(Play::Note(if up { 9 } else { 4 }));
            continue;
        } else if pointing {
            kit.ripple(smash.pos, smash.who.color());
            button = model
                .screen
                .hit(stage.local(smash.pos))
                .unwrap_or(Button::Viewport);
        } else if let Kind::Key { code, .. } = smash.kind {
            key_cap(&mut kit, smash, layout(&stage).view);
            button = match code {
                KeyCode::ArrowLeft => Button::Turn(-1.0),
                KeyCode::ArrowRight => Button::Turn(1.0),
                KeyCode::Backspace | KeyCode::Delete => Button::Undo,
                // Number keys choose a colour, and 0 the plan's own colours.
                _ => match smash.digit() {
                    Some(d) if !smash.held && model.done.is_none() => {
                        Button::Color((d as usize).checked_sub(1))
                    }
                    _ => Button::Viewport,
                },
            };
        }
        match button {
            Button::Turn(by) => {
                model.goal += by * FRAC_PI_4;
                model.stay();
                kit.play(Play::Whoosh);
            }
            Button::Undo => model.undo(&mut kit),
            Button::Color(color) => {
                model.color = color;
                if color.is_none() {
                    // The plan's own colours, also for blocks taken back.
                    let placed = model.placed;
                    for block in &mut model.blocks[placed..] {
                        block.color = block.plan;
                    }
                }
                model.paint = if pointing { CLICKED_PAINT } else { 1 };
                model.stale = true;
                kit.play(Play::Pop);
                // A number key says its number, a paint pot its colour.
                match smash.digit().and_then(|d| char::from_digit(d, 10)) {
                    Some(digit) => kit.play(spoken(digit).unwrap_or(Play::Pop)),
                    None => {
                        if let Some(i) = color {
                            kit.play(Play::Say(COLORS[i].1));
                        }
                    }
                }
                if !pointing && model.done.is_none() {
                    model.add(&mut kit);
                }
            }
            // Choosing the same model again must not throw the work away, and
            // neither must a second click, or anything that a child painted.
            Button::Plan(i) if i == model.plan && !model.can_restart() => {
                if model.done.is_some() {
                    model.stay();
                    model.jump = 1.0;
                    kit.play(Play::Say(PLANS[i].clip));
                } else if !smash.held {
                    model.add(&mut kit);
                }
            }
            Button::Plan(i) => {
                if !smash.held {
                    // The others come back as they were.
                    if i == model.plan {
                        model.restart();
                    } else {
                        model.start(i);
                    }
                    kit.play(Play::Chime);
                }
            }
            Button::Viewport => {
                if pointing {
                    model.grab = Some(smash.who);
                }
                // Clicking a block paints it in the chosen colour.
                let touched = model
                    .faces
                    .iter()
                    .rev()
                    .find(|(i, face)| pointing && *i < model.placed && contains(face, smash.pos))
                    .map(|(block, _)| *block);
                if let (Some(i), Some(color)) = (touched, model.color)
                    && model.blocks[i].color != color
                {
                    model.blocks[i].color = color;
                    model.stale = true;
                    model.painted[model.plan] = true;
                    if model.done.is_some() {
                        // Painting takes time.
                        model.stay();
                        model.shown = (model.shown - 3.0).max(0.0);
                    }
                    kit.burst(smash.pos, 8, 400.0, COLORS[color].2);
                    kit.play(Play::Splash);
                    continue;
                }
                if !pointing && !smash.held && model.done.is_some() && model.shown > PARTY_SECONDS {
                    model.next();
                    kit.play(Play::Whoosh);
                }
                if model.done.is_some() {
                    if pointing {
                        model.stay();
                    }
                    model.jump = 1.0;
                    let spot = layout(&stage).view.center() + Vec2::X * rnd(-260.0, 260.0);
                    let spot = stage.world(spot).extend(BEHIND);
                    kit.confetti_at(spot, 5, &[PLANS[model.plan].icon]);
                    let note = rnd(4.0, 12.0) as usize;
                    kit.play(Play::Note(note));
                    continue;
                }
                if pointing && !smash.held {
                    model.aim(smash.pos);
                }
                if !smash.held || !pointing {
                    model.add(&mut kit);
                }
            }
        }
    }
}

/// Whether a point is inside a four-sided shape.
fn contains(face: &[Vec2; 4], p: Vec2) -> bool {
    let side = |i: usize| (face[(i + 1) % 4] - face[i]).perp_dot(p - face[i]);
    (0..4).all(|i| side(i) >= 0.0) || (0..4).all(|i| side(i) <= 0.0)
}

fn turn(mut kit: Kit, mut model: ResMut<Model>, pointers: Query<&Pointer>) {
    let dt = kit.dt();
    let model = &mut *model;
    // Dragging turns the model.
    if let Some(who) = model.grab {
        match pointers.iter().find(|p| p.who == who && p.down) {
            Some(p) => {
                model.goal += p.delta.x * 0.006;
                model.stay();
            }
            None => model.grab = None,
        }
    }
    model.goal += dt * if model.done.is_some() { 0.5 } else { 0.16 };
    model.turn += (model.goal - model.turn) * ease(7.0, dt);
    model.jump = (model.jump - dt * 1.6).max(0.0);

    let mut landed = false;
    for drop in model.blocks.iter_mut().filter_map(|b| b.drop.as_mut()) {
        if *drop > 0.0 {
            *drop -= 15.0 * dt;
            if *drop <= 0.0 {
                *drop = 0.0;
                landed = true;
            }
        }
    }
    if landed {
        kit.play(Play::Drum(3));
    }

    if let Some(t) = model.done {
        model.done = Some(t + dt);
        model.shown += dt;
        let plan = &PLANS[model.plan];
        if t < 0.6 && t + dt >= 0.6 {
            let stage = Stage::new(&kit.view);
            let spot = layout(&stage).view.center();
            kit.confetti_at(
                stage.world(spot).extend(BEHIND),
                46,
                &[plan.icon, emoji::STAR],
            );
            kit.play(Play::Tada);
            kit.play(Play::Say(plan.clip));
            model.jump = 1.0;
        }
        if t >= DONE_SECONDS || (model.shown > MOST_SECONDS && model.grab.is_none()) {
            model.next();
            kit.play(Play::Whoosh);
        }
    }
}

/// Collects coloured shapes, drawn in the order they are added.
#[derive(Default)]
struct Canvas {
    points: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
}

impl Canvas {
    fn quad(&mut self, corners: [Vec2; 4], color: Color) {
        let color = color.to_linear().to_f32_array();
        for i in [0, 1, 2, 0, 2, 3] {
            self.points.push(corners[i].extend(0.0).to_array());
            self.colors.push(color);
        }
    }

    fn line(&mut self, a: Vec2, b: Vec2, wide: f32, color: Color) {
        let side = (b - a).normalize_or_zero().perp() * wide / 2.0;
        self.quad([a + side, b + side, b - side, a - side], color);
    }

    fn into_mesh(mut self) -> Mesh {
        // A mesh without any points can't be drawn.
        if self.points.is_empty() {
            self.quad([Vec2::ZERO; 4], Color::NONE);
        }
        let flat = vec![[0.0, 0.0]; self.points.len()];
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, flat)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
    }
}

/// Looks at the model from the front and a little from above.
struct Eye {
    turn: f32,
    center: Vec2,
    unit: f32,
}

impl Eye {
    /// Turned around the middle of the floor.
    fn turned(&self, p: Vec3) -> Vec3 {
        let (s, c) = self.turn.sin_cos();
        Vec3::new(p.x * c - p.z * s, p.y, p.x * s + p.z * c)
    }

    fn see(&self, p: Vec3) -> Vec2 {
        let p = self.turned(p);
        let (s, c) = PITCH.sin_cos();
        self.center + Vec2::new(p.x, p.y * c + p.z * s) * self.unit
    }

    /// Larger is farther away.
    fn depth(&self, p: Vec3) -> f32 {
        let p = self.turned(p);
        let (s, c) = PITCH.sin_cos();
        p.z * c - p.y * s
    }
}

const SIDES: [Vec3; 5] = [Vec3::Y, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z];

fn draw_model(
    kit: Kit,
    mut model: ResMut<Model>,
    view: Query<&View3d>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Ok(View3d(handle)) = view.single() else {
        return;
    };
    let stage = Stage::new(&kit.view);
    let area = layout(&stage).view;
    let model = &mut *model;
    let tall = PLANS[model.plan].layers.len() as f32;
    // Everything fits: the model, and the floor when it turns.
    let unit = (area.height() / (tall * 0.88 + 6.2)).min(area.width() / 11.5) * model.zoom;
    let eye = Eye {
        turn: model.turn,
        center: stage.world(area.center() - Vec2::Y * tall * 0.40 * unit),
        unit: unit * stage.scale,
    };
    let mut canvas = Canvas::default();
    let px = stage.scale;

    // The floor, with a red and a blue axis.
    let half = 5;
    for i in -half..=half {
        let (i, h) = (i as f32, half as f32);
        let line = Color::srgba(0.66, 0.74, 0.90, 0.30);
        let along_x = [Vec3::new(-h, 0.0, i), Vec3::new(h, 0.0, i)];
        let along_z = [Vec3::new(i, 0.0, -h), Vec3::new(i, 0.0, h)];
        for ([a, b], axis) in [(along_x, COLORS[0].2), (along_z, COLORS[4].2)] {
            let (wide, color) = if i == 0.0 { (5.0, axis) } else { (2.5, line) };
            canvas.line(eye.see(a), eye.see(b), wide * px, color);
        }
    }

    let solid = |at: Vec3, only_placed: bool| {
        model
            .blocks
            .iter()
            .any(|b| b.at.distance_squared(at) < 0.01 && (!only_placed || b.drop == Some(0.0)))
    };
    let hopping = model.jump > 0.0;
    let placed_at = |b: &Block| {
        let hop = if hopping {
            // In one piece, or there would be gaps between the blocks.
            let t = model.jump.clamp(0.0, 1.0);
            (t * TAU / 2.0).sin() * 0.8
        } else {
            0.0
        };
        b.at + Vec3::Y * (b.drop.unwrap_or(0.0) + hop)
    };
    let mut order: Vec<usize> = (0..model.blocks.len()).collect();
    order.sort_by(|a, b| {
        let depth = |i: usize| eye.depth(placed_at(&model.blocks[i]));
        depth(*b).total_cmp(&depth(*a))
    });

    let pulse = 0.5 + 0.5 * (kit.time.elapsed_secs() * 5.0).sin();
    let step = model.blocks.len().div_ceil(PRESSES);
    let mut faces = Vec::new();
    for i in order {
        let block = &model.blocks[i];
        let ghost = block.drop.is_none();
        let at = placed_at(block);
        for side in SIDES {
            // Only sides that face us, and aren't against another block.
            if side != Vec3::Y && eye.turned(side).z > -0.01 {
                continue;
            }
            let settled = block.drop == Some(0.0) || ghost;
            if settled && solid(block.at + side, !ghost) {
                continue;
            }
            let (u, v) = if side == Vec3::Y {
                (Vec3::X, Vec3::Z)
            } else {
                (side.cross(Vec3::Y), Vec3::Y)
            };
            let face = |size: f32| {
                let half = 0.5 * size;
                [(-half, -half), (half, -half), (half, half), (-half, half)]
                    .map(|(a, b)| eye.see(at + side * 0.5 + u * a + v * b))
            };
            if ghost {
                // Where the next blocks go glows, the rest is only a hint.
                let next = i < model.placed + step;
                let alpha = if next { 0.22 + 0.25 * pulse } else { 0.07 };
                let outline = face(1.0);
                canvas.quad(face(0.94), Color::srgba(0.70, 0.85, 1.0, alpha));
                for k in 0..4 {
                    canvas.line(
                        outline[k],
                        outline[(k + 1) % 4],
                        2.0 * px,
                        Color::srgba(0.75, 0.88, 1.0, alpha + 0.10),
                    );
                }
                faces.push((i, outline));
                continue;
            }
            let light = if side == Vec3::Y {
                1.0
            } else {
                // The light comes from the left.
                0.74 - eye.turned(side).x * 0.14
            };
            let base = COLORS[block.color].2.to_srgba();
            let shade = |k: f32| Color::srgb(base.red * k, base.green * k, base.blue * k);
            canvas.quad(face(1.0), shade(light * 0.68));
            canvas.quad(face(0.91), shade(light));
            faces.push((i, face(1.0)));
        }
    }
    model.middles = model.blocks.iter().map(|b| eye.see(b.at)).collect();
    model.faces = faces;
    let _ = meshes.insert(handle, canvas.into_mesh());
}

fn paint(mut kit: Kit, mut model: ResMut<Model>) {
    let resized = kit.view.is_changed();
    if !std::mem::take(&mut model.stale) && !resized {
        return;
    }
    let stage = Stage::new(&kit.view);
    let panes = layout(&stage);
    let model = &mut *model;
    let (plan, color, placed) = (model.plan, model.color, model.placed);
    let blocks = &model.blocks;
    let done = model.done.is_some();
    let stars = model.stars;
    let progress: [f32; PLANS.len()] = std::array::from_fn(|i| model.progress(i));
    if resized || model.back.root().is_none() {
        model.back.paint(&mut kit, Scene::Build, 0.0, |b| {
            b.put(
                panes.view.center(),
                Sprite::from_color(Color::srgb(0.15, 0.20, 0.32), panes.view.size()),
            );
            let fade = b.art.fade(panes.view.size(), Color::srgb(0.34, 0.44, 0.62));
            b.put(panes.view.center(), fade);
        });
    }
    // In front, so that falling blocks come from behind the toolbar.
    model.screen.paint(&mut kit, Scene::Build, 5.0, |b| {
        let side = Color::srgb(0.16, 0.18, 0.24);

        // Plans to choose from.
        b.panel(panes.bar, 0.0, Color::srgb(0.11, 0.12, 0.17));
        b.hit(panes.bar, Button::Viewport);
        let mut bar = panes.bar;
        bar.cut_left(150.0);
        bar.cut_right(20.0);
        b.lights(Rect::new(
            panes.bar.min.x,
            panes.bar.min.y,
            panes.bar.min.x + 150.0,
            panes.bar.max.y,
        ));
        for (i, p) in PLANS.iter().enumerate() {
            let cell = bar.cell(i, PLANS.len(), 1);
            let tile = Rect::from_center_size(cell.center(), cell.size() - Vec2::splat(14.0));
            b.panel(tile, 16.0, if i == plan { BLUE } else { side });
            b.emoji(tile.center() + Vec2::Y * 13.0, 68.0, p.icon);
            b.text(
                Vec2::new(tile.center().x, tile.min.y + 18.0),
                Anchor::CENTER,
                22.0,
                WHITE,
                title_case(p.name),
            );
            // Half-built ones show how far they are.
            if progress[i] > 0.0 && progress[i] < 1.0 {
                let mut line = Rect::from_center_size(
                    Vec2::new(tile.center().x, tile.max.y - 7.0),
                    Vec2::new(tile.width() - 40.0, 8.0),
                );
                b.panel(line, 4.0, Color::srgba(1.0, 1.0, 1.0, 0.2));
                let wide = (line.width() * progress[i]).max(8.0);
                b.panel(line.cut_left(wide), 4.0, WHITE);
            }
            if stars[i] {
                b.emoji(tile.max - Vec2::splat(22.0), 40.0, emoji::STAR);
            }
            b.hit(cell, Button::Plan(i));
        }

        paint_parts(b, panes.tree, side, plan, blocks, placed);

        // Colours, with the plan's own colours on top.
        b.panel(panes.colors, 0.0, side);
        b.hit(panes.colors, Button::Viewport);
        let mut colors = panes.colors;
        let undo = colors.cut_bottom(96.0);
        let undo = Rect::from_center_size(undo.center(), Vec2::new(164.0, 66.0));
        b.button(undo, GREY, "Undo", 30.0, Button::Undo);
        let own = colors.cut_top(110.0);
        if color.is_none() {
            b.disc(own.center(), 98.0, WHITE);
        }
        b.emoji(own.center(), 78.0, emoji::PALETTE);
        b.hit(own, Button::Color(None));
        for (i, (_, _, paint)) in COLORS.iter().enumerate() {
            let cell = colors.cell(i, 2, 5);
            if color == Some(i) {
                b.disc(cell.center(), 92.0, WHITE);
            }
            b.disc(cell.center(), 76.0, *paint);
            b.hit(cell, Button::Color(Some(i)));
        }

        let status = panes.status;
        b.panel(status, 0.0, if done { GREEN } else { BLUE });
        b.hit(status, Button::Viewport);
        let last = placed.checked_sub(1).map(|i| blocks[i].at);
        let text = match last {
            _ if done => "Finished!".into(),
            Some(p) => format!("X {:+.1}    Y {:+.1}    Z {:+.1}", p.x, p.y, p.z),
            None => "Press any key to build".into(),
        };
        b.text(
            Vec2::new(status.min.x + 28.0, status.center().y),
            Anchor::CENTER_LEFT,
            28.0,
            WHITE,
            text,
        );
        b.text(
            Vec2::new(status.max.x - 28.0, status.center().y),
            Anchor::CENTER_RIGHT,
            28.0,
            WHITE,
            format!("{placed} / {} blocks", blocks.len()),
        );
        // How far along it is.
        let track = Rect::from_center_size(status.center(), Vec2::new(420.0, 18.0));
        b.panel(track, 9.0, Color::srgba(0.0, 0.0, 0.0, 0.3));
        let part = placed as f32 / blocks.len() as f32;
        if part > 0.04 {
            let full = Rect::new(
                track.min.x,
                track.min.y,
                track.min.x + track.width() * part,
                track.max.y,
            );
            b.panel(full, 9.0, WHITE);
        }
    });
}

/// The list of parts on the left, the newest on top.
fn paint_parts(
    b: &mut Brush<Button>,
    mut tree: Rect,
    side: Color,
    plan: usize,
    blocks: &[Block],
    placed: usize,
) {
    b.panel(tree, 0.0, side);
    b.hit(tree, Button::Viewport);
    let buttons = tree.cut_bottom(112.0);
    for (i, (sign, by)) in [("<", -1.0), (">", 1.0)].into_iter().enumerate() {
        let cell = buttons.cell(i, 2, 1);
        let tile = Rect::from_center_size(cell.center(), cell.size() - Vec2::splat(22.0));
        b.panel(tile, 16.0, Color::srgb(0.28, 0.32, 0.42));
        b.code(
            tile.center() - Vec2::X * 15.0,
            50.0,
            &[(sign.into(), WHITE)],
        );
        b.hit(cell, Button::Turn(by));
    }
    let head = tree.cut_top(84.0);
    b.emoji(
        Vec2::new(head.min.x + 48.0, head.center().y),
        56.0,
        PLANS[plan].icon,
    );
    b.text(
        Vec2::new(head.min.x + 88.0, head.center().y),
        Anchor::CENTER_LEFT,
        34.0,
        WHITE,
        title_case(PLANS[plan].name),
    );
    let rows = ((tree.height() - 10.0) / 52.0) as usize;
    for (row, i) in (0..placed).rev().take(rows).enumerate() {
        let (_, name, color) = COLORS[blocks[i].color];
        let line = tree.cut_top(52.0);
        if row == 0 {
            b.panel(line, 0.0, Color::srgb(0.24, 0.30, 0.44));
        }
        let at = Vec2::new(line.min.x + 58.0, line.center().y);
        b.panel(Rect::from_center_size(at, Vec2::splat(30.0)), 6.0, color);
        b.text(
            at + Vec2::X * 30.0,
            Anchor::CENTER_LEFT,
            25.0,
            Color::srgb(0.84, 0.87, 0.94),
            format!("Block {}  {name}", i + 1),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_only_use_known_colours() {
        for plan in &PLANS {
            for sign in plan.layers.iter().flat_map(|l| l.chars()) {
                let known = COLORS.iter().any(|c| c.0 == sign);
                assert!(
                    known || sign == '.' || sign == '/',
                    "{} has {sign:?}",
                    plan.name
                );
            }
        }
    }

    #[test]
    fn plans_and_colours_have_a_voice() {
        let names = COLORS.iter().map(|c| c.1);
        for name in names.chain(PLANS.iter().map(|p| p.clip)) {
            let mut clips = crate::voice_clips::CLIPS.iter();
            assert!(clips.any(|c| c.0 == name), "{name}");
        }
    }

    #[test]
    fn layers_of_a_plan_line_up() {
        for plan in &PLANS {
            let shape = |layer: &str| layer.split('/').map(str::len).collect::<Vec<_>>();
            for layer in plan.layers {
                assert_eq!(shape(layer), shape(plan.layers[0]), "{}", plan.name);
            }
        }
    }

    #[test]
    fn building_starts_where_somebody_points() {
        let mut model = Model::default();
        model.middles = model
            .blocks
            .iter()
            .map(|b| Vec2::new(b.at.x * 10.0 + b.at.z, b.at.y * 100.0))
            .collect();
        let last = model.blocks.len() - 1;
        let (wanted, pos) = (model.blocks[last].at, model.middles[last]);
        model.aim(pos);
        assert_eq!(model.blocks[0].at, wanted);
        assert_eq!(model.blocks.len(), last + 1);
    }

    #[test]
    fn models_come_back_as_they_were() {
        let look = |m: &Model| m.blocks.iter().map(|b| (b.at, b.color)).collect::<Vec<_>>();
        for placed in [5, blocks(&PLANS[0], 0).len()] {
            let mut model = Model::default();
            model.blocks.reverse();
            model.blocks[3].color = 6;
            model.placed = placed;
            let before = look(&model);
            model.start(1);
            assert_eq!(model.placed, 0);
            model.start(0);
            assert_eq!(look(&model), before);
            assert_eq!(model.placed, placed);
            assert!(model.blocks[..placed].iter().all(|b| b.drop == Some(0.0)));
            assert_eq!(model.done.is_some(), placed == before.len());
        }
    }

    #[test]
    fn unfinished_models_are_next() {
        let mut model = Model {
            stars: [true; PLANS.len()],
            ..default()
        };
        model.stars[6] = false;
        model.next();
        assert_eq!(model.plan, 6);
        model.stars[6] = true;
        model.painted = [true; PLANS.len()];
        model.painted[7] = false;
        model.next();
        assert_eq!((model.plan, model.placed), (7, 0));
        // Somebody chose a finished one: that one is built again.
        model.placed = model.blocks.len();
        model.start(2);
        model.start(7);
        assert!(model.done.is_some());
        model.next();
        assert_eq!((model.plan, model.placed), (7, 0));
        // But never one that a child painted.
        model.placed = model.blocks.len();
        model.painted[7] = true;
        model.start(2);
        model.start(7);
        model.next();
        assert_ne!(model.plan, 7);
    }

    #[test]
    fn a_painted_model_is_never_thrown_away() {
        let mut model = Model {
            done: Some(1.0),
            ..default()
        };
        // A double click on a model that just opened.
        assert!(!model.can_restart());
        model.shown = 3.0;
        assert!(model.can_restart());
        model.painted[model.plan] = true;
        assert!(!model.can_restart());
    }

    #[test]
    fn a_point_is_inside_its_face() {
        let face = [(0.0, 0.0), (4.0, 1.0), (5.0, 4.0), (1.0, 3.0)].map(|(x, y)| Vec2::new(x, y));
        assert!(contains(&face, Vec2::new(2.5, 2.0)));
        assert!(!contains(&face, Vec2::new(4.5, 0.5)));
    }
}
