//! A code editor with a terminal and a preview. Every key types real code, each
//! finished line changes the preview at once, and a finished program runs.

use super::messages::named;
use super::work::{
    BLUE, Brush, Caret, Cut, GREEN, GREY, Hover, MONO, RED, Screen, Stage, WHITE, hover, key_cap,
};
use crate::{
    Scene,
    art::{PALETTE, ease, flat, pick, rnd},
    emoji::{self, Emoji},
    fx::{Kit, PopIn},
    input::{Kind, Smash},
    sound::Play,
};
use bevy::{prelude::*, sprite::Anchor};
use std::f32::consts::TAU;

/// What a finished line of code does in the preview.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Does {
    Nothing,
    Night,
    Day,
    Sunset,
    Sea,
    Show,
    Grow,
    Dance,
    Add(Emoji, usize),
    /// Adds them one by one, counting aloud.
    Count(Emoji, usize),
    /// An animal recording.
    Call(&'static str),
    Beep,
}

/// What happens when the whole program runs.
#[derive(Clone, Copy, PartialEq)]
enum Finale {
    Fly,
    Drive,
    Party,
}

struct Program {
    file: &'static str,
    hero: Emoji,
    /// The clip that says what it is.
    says: &'static str,
    code: &'static [(&'static str, Does)],
    finale: Finale,
    /// What the program prints in the terminal.
    prints: &'static str,
}

const PROGRAMS: [Program; 12] = [
    Program {
        file: "rocket.rs",
        hero: emoji::ROCKET,
        says: "a_rocket",
        code: &[
            ("fn main() {", Does::Nothing),
            ("    let mut sky = Sky::night();", Does::Night),
            ("    let rocket = sky.add(\"rocket\");", Does::Show),
            ("    rocket.grow();", Does::Grow),
            ("    for n in 1..=5 {", Does::Nothing),
            ("        sky.add_star(n);", Does::Count(emoji::STAR, 5)),
            ("    }", Does::Nothing),
            ("    rocket.launch();", Does::Dance),
            ("}", Does::Nothing),
        ],
        finale: Finale::Fly,
        prints: "3... 2... 1... Blast off!",
    },
    Program {
        file: "cat.rs",
        hero: emoji::CAT,
        says: "a_cat",
        code: &[
            ("fn main() {", Does::Nothing),
            ("    let room = Room::sunny();", Does::Day),
            ("    let cat = room.add(\"cat\");", Does::Show),
            ("    if cat.is_hungry() {", Does::Nothing),
            ("        cat.eat(\"fish\");", Does::Grow),
            ("    }", Does::Nothing),
            ("    cat.say(\"Meow!\");", Does::Call("cat")),
            ("}", Does::Nothing),
        ],
        finale: Finale::Party,
        prints: "Meow!",
    },
    Program {
        file: "car.rs",
        hero: emoji::CAR,
        says: "a_car",
        code: &[
            ("fn main() {", Does::Nothing),
            ("    let road = Road::sunset();", Does::Sunset),
            ("    let car = road.add(\"car\");", Does::Show),
            ("    car.size = BIG;", Does::Grow),
            ("    road.plant_trees(4);", Does::Add(emoji::TREE, 4)),
            ("    car.beep();", Does::Beep),
            ("}", Does::Nothing),
        ],
        finale: Finale::Drive,
        prints: "Beep beep!",
    },
    Program {
        file: "cake.rs",
        hero: emoji::CAKE,
        says: "a_cake",
        code: &[
            ("fn main() {", Does::Nothing),
            ("    let party = Party::new();", Does::Sunset),
            ("    let cake = party.bake(\"cake\");", Does::Show),
            ("    cake.grow();", Does::Grow),
            ("    party.balloons(5);", Does::Add(emoji::BALLOON, 5)),
            ("    party.dance();", Does::Dance),
            ("}", Does::Nothing),
        ],
        finale: Finale::Party,
        prints: "Happy birthday!",
    },
    Program {
        file: "fish.rs",
        hero: emoji::FISH,
        says: "a_fish",
        code: &[
            ("fn main() {", Does::Nothing),
            ("    let sea = Sea::deep();", Does::Sea),
            ("    let fish = sea.add(\"fish\");", Does::Show),
            ("    fish.grow();", Does::Grow),
            ("    for n in 1..=3 {", Does::Nothing),
            ("        sea.add_friend(n);", Does::Count(emoji::OCTOPUS, 3)),
            ("    }", Does::Nothing),
            ("    fish.swim();", Does::Dance),
            ("}", Does::Nothing),
        ],
        finale: Finale::Drive,
        prints: "Blub blub blub!",
    },
    Program {
        file: "robot.rs",
        hero: emoji::ROBOT,
        says: "a_robot",
        code: &[
            ("fn main() {", Does::Nothing),
            ("    let lab = Lab::at_night();", Does::Night),
            ("    let robot = lab.build(\"robot\");", Does::Show),
            ("    lab.light_bulbs(4);", Does::Add(emoji::BULB, 4)),
            ("    robot.wake_up();", Does::Dance),
            ("    lab.open_curtains();", Does::Day),
            ("    robot.power = 100;", Does::Grow),
            ("}", Does::Nothing),
        ],
        finale: Finale::Party,
        prints: "Hello, human!",
    },
    Program {
        file: "farm.rs",
        hero: emoji::COW,
        says: "a_cow",
        code: &[
            ("fn main() {", Does::Nothing),
            ("    let farm = Farm::morning();", Does::Day),
            ("    let cow = farm.add(\"cow\");", Does::Show),
            ("    cow.eat(\"grass\");", Does::Grow),
            ("    farm.add_chicks(4);", Does::Add(emoji::CHICK, 4)),
            ("    cow.say(\"Moo!\");", Does::Call("cow")),
            ("}", Does::Nothing),
        ],
        finale: Finale::Party,
        prints: "Moo!",
    },
    Program {
        file: "ufo.rs",
        hero: emoji::UFO,
        says: "a_ufo",
        code: &[
            ("fn main() {", Does::Nothing),
            ("    let space = Space::dark();", Does::Night),
            ("    let ufo = space.add(\"ufo\");", Does::Show),
            ("    ufo.fly_closer();", Does::Grow),
            ("    space.add_moons(3);", Does::Add(emoji::MOON, 3)),
            ("    ufo.wobble();", Does::Dance),
            ("}", Does::Nothing),
        ],
        finale: Finale::Fly,
        prints: "Take me to your sandpit!",
    },
    Program {
        file: "train.rs",
        hero: emoji::TRAIN,
        says: "a_train",
        code: &[
            ("fn main() {", Does::Nothing),
            ("    let land = Land::green();", Does::Day),
            ("    let train = land.add(\"train\");", Does::Show),
            ("    while train.is_small() {", Does::Nothing),
            ("        train.grow();", Does::Grow),
            ("    }", Does::Nothing),
            ("    train.honk();", Does::Beep),
            ("}", Does::Nothing),
        ],
        finale: Finale::Drive,
        prints: "Choo choo!",
    },
    Program {
        file: "garden.rs",
        hero: emoji::BUTTERFLY,
        says: "a_butterfly",
        code: &[
            ("fn main() {", Does::Nothing),
            ("    let garden = Garden::new();", Does::Day),
            ("    for n in 1..=4 {", Does::Nothing),
            ("        garden.plant(n);", Does::Count(emoji::TULIP, 4)),
            ("    }", Does::Nothing),
            ("    let butterfly = garden.call();", Does::Show),
            ("    butterfly.grow();", Does::Grow),
            ("    butterfly.flutter();", Does::Dance),
            ("}", Does::Nothing),
        ],
        finale: Finale::Fly,
        prints: "Flutter, flutter!",
    },
    Program {
        file: "dino.rs",
        hero: emoji::DINOSAUR,
        says: "a_dinosaur",
        code: &[
            ("fn main() {", Does::Nothing),
            ("    let dino = Dino::hatch();", Does::Show),
            ("    dino.eat(\"leaves\");", Does::Grow),
            ("    let swamp = dino.walk_home();", Does::Sunset),
            ("    swamp.grow_trees(3);", Does::Add(emoji::PINE, 3)),
            ("    dino.stomp();", Does::Dance),
            ("}", Does::Nothing),
        ],
        finale: Finale::Drive,
        prints: "Stomp! Stomp! Stomp!",
    },
    Program {
        file: "unicorn.rs",
        hero: emoji::UNICORN,
        says: "a_unicorn",
        code: &[
            ("fn main() {", Does::Nothing),
            ("    let dream = Dream::start();", Does::Night),
            ("    dream.add_rainbows(2);", Does::Add(emoji::RAINBOW, 2)),
            ("    let uni = dream.add(\"unicorn\");", Does::Show),
            ("    if uni.is_magic() {", Does::Nothing),
            ("        uni.grow();", Does::Grow),
            ("    }", Does::Nothing),
            ("    uni.dance();", Does::Dance),
            ("}", Does::Nothing),
        ],
        finale: Finale::Party,
        prints: "Sparkle, sparkle!",
    },
];

/// Commands that a click in the terminal runs, with what they print.
const COMMANDS: [(&str, &str); 7] = [
    ("ls", "rocket.rs  cat.rs  car.rs  cake.rs"),
    ("git push", "Everything is up to date"),
    ("cargo test", "test result: ok. 10 passed"),
    ("ping moon", "reply from moon: time=1.3 s"),
    ("cowsay moo", "< moo >   ^__^  (oo)"),
    ("whoami", "a very good programmer"),
    ("make coffee", "Done. Careful, it is hot!"),
];

const PLAIN: Color = Color::srgb(0.84, 0.87, 0.92);
const DIM: Color = Color::srgb(0.46, 0.51, 0.60);
const EDITOR: Color = Color::srgb(0.12, 0.13, 0.18);
const SIDE: Color = Color::srgb(0.09, 0.10, 0.14);
const BAR: Color = Color::srgb(0.16, 0.18, 0.24);
/// The longest line of code, in characters.
const LONGEST: f32 = 38.0;
/// Space for the line numbers, and for the tiny copy of the code.
const GUTTER: f32 = 96.0;
const MINIMAP: f32 = 112.0;
const TERMINAL_LINES: usize = 6;

const BUILD_SECONDS: f32 = 2.2;
const RUN_SECONDS: f32 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Typing,
    Building(f32),
    Running(f32),
}

#[derive(Clone, Copy, Debug)]
enum Button {
    Type,
    File(usize),
    Run,
    Next,
    Terminal,
    Preview,
}

#[derive(Resource)]
struct Desk {
    program: usize,
    /// The line being typed, and how many of its characters are there.
    line: usize,
    column: usize,
    phase: Phase,
    log: Vec<(String, Color)>,
    crates: usize,
    /// Types the rest by itself, after a click on "Run".
    hurry: bool,
    hurry_clock: f32,
    command: usize,
    /// The program as it is this time.
    code: Vec<(String, Does)>,
    /// How often each program ran. It is a little different every time.
    laps: [usize; PROGRAMS.len()],
    /// How many programs were opened so far.
    starts: usize,
    /// How many programs ran so far.
    runs: usize,
    /// What is being counted: the picture, how many are there, how many there
    /// will be, and the time until the next one.
    count: Option<(Emoji, usize, usize, f32)>,
    /// What the finished lines did to the hero.
    big: bool,
    dancing: bool,
    /// The line and column each program had got to.
    progress: [(usize, usize); PROGRAMS.len()],
    sky: (Color, Color),
    frame: Screen<Button>,
    editor: Screen<Button>,
    terminal: Screen<Button>,
    preview: Screen<Button>,
    /// Which parts have to be painted again.
    stale: Stale,
}

#[derive(Clone, Copy, Default)]
struct Stale {
    frame: bool,
    editor: bool,
    terminal: bool,
    preview: bool,
}

const ALL: Stale = Stale {
    frame: true,
    editor: true,
    terminal: true,
    preview: true,
};

impl Default for Desk {
    fn default() -> Self {
        Self {
            program: 0,
            line: 0,
            column: 0,
            phase: Phase::Typing,
            log: Vec::new(),
            crates: 0,
            hurry: false,
            hurry_clock: 0.0,
            command: 0,
            sky: EMPTY,
            code: versioned(&PROGRAMS[0], 0),
            laps: [0; PROGRAMS.len()],
            starts: 0,
            runs: 0,
            count: None,
            big: false,
            dancing: false,
            progress: [(0, 0); PROGRAMS.len()],
            frame: default(),
            editor: default(),
            terminal: default(),
            preview: default(),
            stale: ALL,
        }
    }
}

/// A program with another sky and other numbers for every time it ran before.
fn versioned(program: &Program, lap: usize) -> Vec<(String, Does)> {
    const SKIES: [(Does, &str); 3] = [
        (Does::Night, "night"),
        (Does::Day, "sunny"),
        (Does::Sunset, "sunset"),
    ];
    let count = program.code.iter().find_map(|(_, does)| match does {
        Does::Add(_, n) | Does::Count(_, n) => Some(*n),
        _ => None,
    });
    let change = |&(text, does): &(&str, Does)| {
        let mut text = text.to_string();
        let mut does = does;
        if lap == 0 {
            return (text, does);
        }
        if let Some(old) = count {
            let new = (old - 1 + lap) % 5 + 1;
            for sign in ["=", "("] {
                for end in [" {", ")"] {
                    let (from, to) = (format!("{sign}{old}{end}"), format!("{sign}{new}{end}"));
                    text = text.replace(&from, &to);
                }
            }
            does = match does {
                Does::Add(picture, _) => Does::Add(picture, new),
                Does::Count(picture, _) => Does::Count(picture, new),
                other => other,
            };
        }
        let sky = SKIES.iter().position(|s| s.0 == does);
        if let (Some(sky), Some(start), Some(end)) = (sky, text.find("::"), text.rfind('(')) {
            let (other, word) = SKIES[(sky + lap) % SKIES.len()];
            text.replace_range(start + 2..end, word);
            does = other;
        }
        (text, does)
    };
    program.code.iter().map(change).collect()
}

impl Desk {
    fn program(&self) -> &'static Program {
        &PROGRAMS[self.program]
    }

    fn print(&mut self, text: impl Into<String>, color: Color) {
        self.log.push((text.into(), color));
        let extra = self.log.len().saturating_sub(TERMINAL_LINES);
        self.log.drain(..extra);
        self.stale.terminal = true;
    }

    /// Types one more piece of code. Returns the line it finished, if any.
    /// Takes back the last piece of this line. The lines above already did
    /// what they say.
    fn erase_some(&mut self) {
        let Some((line, _)) = self.code.get(self.line) else {
            return;
        };
        self.column = last_stop(line, self.column);
        self.stale.editor = true;
    }

    fn type_some(&mut self) -> Option<usize> {
        let line = &self.code.get(self.line)?.0;
        self.column = next_stop(line, self.column);
        // The start goes faster, so that there is something to see soon.
        if self.line < 3 && self.column < line.len() {
            self.column = next_stop(line, self.column);
        }
        self.stale.editor = true;
        if self.column < line.len() {
            return None;
        }
        self.line += 1;
        self.column = 0;
        Some(self.line - 1)
    }

    fn finished(&self) -> bool {
        self.line >= self.code.len()
    }
}

impl Hover for Desk {
    type Button = Button;
    const SCENE: Scene = Scene::Coding;
    fn screens(&self) -> Vec<&Screen<Button>> {
        vec![&self.frame, &self.editor, &self.terminal, &self.preview]
    }
}

/// The preview before any code is written.
const EMPTY: (Color, Color) = (Color::srgb(0.93, 0.94, 0.96), Color::srgb(0.86, 0.88, 0.92));

/// Where the panes are.
struct Layout {
    title: Rect,
    status: Rect,
    icons: Rect,
    files: Rect,
    preview: Rect,
    tabs: Rect,
    editor: Rect,
    terminal: Rect,
}

fn layout(stage: &Stage) -> Layout {
    let mut rest = stage.rect();
    let title = rest.cut_top(56.0);
    let status = rest.cut_bottom(40.0);
    let icons = rest.cut_left(84.0);
    let files = rest.cut_left(270.0);
    let preview = rest.cut_right((rest.width() * 0.36).clamp(440.0, 680.0));
    let tabs = rest.cut_top(58.0);
    let terminal = rest.cut_bottom(330.0);
    Layout {
        title,
        status,
        icons,
        files,
        preview,
        tabs,
        editor: rest,
        terminal,
    }
}

impl Layout {
    /// As big as fits.
    fn text(&self) -> f32 {
        let wide = self.editor.width() - GUTTER - MINIMAP;
        (wide / LONGEST / MONO).min(42.0)
    }

    fn line_height(&self) -> f32 {
        (self.editor.height() - 60.0) / 9.0
    }

    fn line_y(&self, line: usize) -> f32 {
        self.editor.max.y - 54.0 - line as f32 * self.line_height()
    }
}

/// The picture a program is about.
#[derive(Component, Default)]
struct Hero {
    age: f32,
    /// Seconds since the program started running.
    running: Option<(f32, Finale)>,
    hop: f32,
    scale: f32,
}

/// Which program a picture belongs to.
#[derive(Component)]
struct Made(usize);

/// Two children can finish a line and open another file at the same moment.
/// Then a picture appears after its program was put away.
fn tidy_up(mut commands: Commands, desk: Res<Desk>, made: Query<(Entity, &Made)>) {
    for (entity, made) in &made {
        if made.0 != desk.starts {
            commands.entity(entity).try_despawn();
        }
    }
}

/// Something that a line of code added next to the hero.
#[derive(Component)]
struct Extra {
    home: Vec2,
    phase: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Desk>()
        .add_systems(OnEnter(Scene::Coding), open)
        .add_systems(
            Update,
            (press, pass_time, animate, paint, hover::<Desk>, tidy_up)
                .chain()
                .run_if(in_state(Scene::Coding)),
        );
}

fn open(mut kit: Kit, mut desk: ResMut<Desk>) {
    if desk.log.is_empty() {
        desk.print("Welcome! Press any key to write code.", DIM);
    }
    // The code is still there, only the screen is new.
    let program = desk.program;
    start_program(&mut kit, &mut desk, program, std::iter::empty());
}

fn start_program(kit: &mut Kit, desk: &mut Desk, index: usize, old: impl Iterator<Item = Entity>) {
    for entity in old {
        kit.commands.entity(entity).try_despawn();
    }
    // Half-written programs wait until somebody comes back.
    desk.progress[desk.program] = match desk.phase {
        Phase::Typing => (desk.line, desk.column),
        _ => (0, 0),
    };
    desk.program = index % PROGRAMS.len();
    (desk.line, desk.column) = desk.progress[desk.program];
    (desk.big, desk.dancing, desk.crates) = (false, false, 0);
    desk.phase = Phase::Typing;
    desk.starts += 1;
    desk.code = versioned(desk.program(), desk.laps[desk.program]);
    desk.hurry = false;
    desk.count = None;
    desk.sky = EMPTY;
    desk.stale = ALL;
    let file = desk.program().file;
    desk.print(format!("$ code {file}"), PLAIN);
    for line in 0..desk.line {
        show_line(kit, desk, line);
    }
}

fn press(
    mut kit: Kit,
    mut desk: ResMut<Desk>,
    mut smashes: MessageReader<Smash>,
    mut heroes: Query<&mut Hero>,
    things: Query<Entity, Or<(With<Hero>, With<Extra>)>>,
) {
    let stage = Stage::new(&kit.view);
    let panes = layout(&stage);
    for smash in smashes.read() {
        let mut button = Button::Type;
        if smash.is_pointing() {
            let at = stage.local(smash.pos);
            button = [&desk.frame, &desk.editor, &desk.terminal, &desk.preview]
                .into_iter()
                .find_map(|s| s.hit(at))
                .unwrap_or(Button::Type);
            kit.ripple(smash.pos, smash.who.color());
            kit.play(Play::Tick);
            // Leaning on the mouse must not keep opening files.
            if smash.held || smash.kind == Kind::Wheel {
                button = Button::Type;
            }
        } else if smash.is_stick() {
            // A stick moves its pointer; that is enough.
            continue;
        } else {
            kit.play(Play::Key);
            // Over the terminal, because the code is worth seeing.
            key_cap(&mut kit, smash, panes.terminal);
            let sign = smash
                .letter()
                .or_else(|| smash.digit().and_then(|d| char::from_digit(d, 10)));
            if let Some(name) = sign.and_then(named) {
                kit.play(Play::Mutter(name));
            }
            let Kind::Key { code, .. } = smash.kind else {
                continue;
            };
            let typing = desk.phase == Phase::Typing;
            match code {
                KeyCode::Backspace | KeyCode::Delete if typing && desk.count.is_none() => {
                    desk.erase_some();
                    kit.play(Play::Drum(2));
                    continue;
                }
                // The arrows make it jump.
                KeyCode::ArrowUp
                | KeyCode::ArrowDown
                | KeyCode::ArrowLeft
                | KeyCode::ArrowRight
                    if typing =>
                {
                    for mut hero in &mut heroes {
                        hero.hop = 1.0;
                    }
                    let high = matches!(code, KeyCode::ArrowUp | KeyCode::ArrowRight);
                    kit.play(Play::Note(if high { 9 } else { 5 }));
                    let spot = stage.world(panes.preview.center());
                    kit.burst(spot, 8, 450.0, pick(&PALETTE));
                    continue;
                }
                _ => {}
            }
        }

        match button {
            Button::File(_) | Button::Next => {
                let wanted = match button {
                    Button::File(i) => i,
                    _ => desk.program + 1,
                };
                // Clicking the open file again must not throw the work away.
                if wanted != desk.program || matches!(desk.phase, Phase::Running(_)) {
                    start_program(&mut kit, &mut desk, wanted, things.iter());
                }
                // With a mouse there is nothing to type, so it types itself.
                desk.hurry = true;
                kit.play(Play::Chime);
                return;
            }
            Button::Terminal if matches!(desk.phase, Phase::Building(_)) => {}
            Button::Terminal => {
                let (command, answer) = COMMANDS[desk.command % COMMANDS.len()];
                desk.command += 1;
                desk.print(format!("$ {command}"), PLAIN);
                desk.print(answer, PALETTE[4]);
                kit.play(Play::Note(desk.command + 4));
                // Every other click there writes code as well.
                if desk.phase != Phase::Typing || desk.command % 2 == 1 {
                    continue;
                }
            }
            Button::Preview => {
                for mut hero in &mut heroes {
                    hero.hop = 1.0;
                }
                let note = rnd(3.0, 9.0) as usize;
                kit.play(Play::Note(note));
                kit.burst(smash.pos, 10, 500.0, smash.who.color());
                // The picture only fills up when there is more code.
                if desk.phase != Phase::Typing {
                    continue;
                }
            }
            Button::Run => {
                desk.hurry = true;
                kit.play(Play::Chime);
                if desk.phase == Phase::Typing {
                    continue;
                }
            }
            Button::Type => {}
        }

        let wait = desk.finished() || desk.count.is_some();
        match &mut desk.phase {
            // One, two, three... Nobody talks in between.
            Phase::Typing if wait => {
                for mut hero in &mut heroes {
                    hero.hop = 1.0;
                }
                kit.play(Play::Note(rnd(4.0, 9.0) as usize));
            }
            Phase::Typing => {
                // Something happens in the picture with every key.
                let spot = panes.preview.center() + Vec2::new(rnd(-120.0, 120.0), -30.0);
                kit.burst(stage.world(spot), 4, 260.0, pick(&PALETTE));
                // Enter finishes the whole line, and so does a click.
                let enter = matches!(
                    smash.kind,
                    Kind::Click
                        | Kind::Button
                        | Kind::Key {
                            code: KeyCode::Enter | KeyCode::NumpadEnter,
                            ..
                        }
                );
                let done = loop {
                    let done = desk.type_some();
                    if done.is_some() || !enter || desk.finished() {
                        break done;
                    }
                };
                if let Some(line) = done {
                    finish_line(&mut kit, &mut desk, &mut heroes, line);
                }
            }
            // Typing while it builds helps it along.
            Phase::Building(t) => *t += 0.25,
            Phase::Running(_) => {
                for mut hero in &mut heroes {
                    hero.hop = 1.0;
                }
                let spot =
                    panes.preview.center() + Vec2::new(rnd(-160.0, 160.0), rnd(-260.0, 260.0));
                let color = pick(&PALETTE);
                kit.burst(stage.world(spot), 8, 500.0, color);
                let note = rnd(3.0, 10.0) as usize;
                kit.play(Play::Note(note));
            }
        }
    }
}

/// A finished line does what it says, straight away.
fn finish_line(kit: &mut Kit, desk: &mut Desk, heroes: &mut Query<&mut Hero>, line: usize) {
    kit.play(Play::Note(line + 3));
    let does = desk.code[line].1;
    if let Does::Count(picture, all) = does {
        desk.count = Some((picture, 0, all, 0.0));
        return;
    }
    show_line(kit, desk, line);
    let sound = match does {
        Does::Show => {
            let stage = Stage::new(&kit.view);
            let spot = stage.world(hero_place(&stage));
            kit.burst(spot, 12, 600.0, PALETTE[2]);
            kit.play(Play::Say(desk.program().says));
            Play::Pop
        }
        Does::Add(..) => Play::Pop,
        Does::Grow => Play::Boing,
        Does::Dance => Play::Giggle,
        Does::Call(animal) => Play::Animal(animal),
        Does::Beep => Play::Honk,
        _ => return,
    };
    if matches!(sound, Play::Animal(_) | Play::Honk) {
        for mut hero in heroes {
            hero.hop = 1.0;
        }
    }
    kit.play(sound);
}

fn hero_place(stage: &Stage) -> Vec2 {
    layout(stage).preview.center() - Vec2::Y * 30.0
}

/// What a line changes in the picture.
fn show_line(kit: &mut Kit, desk: &mut Desk, line: usize) {
    let stage = Stage::new(&kit.view);
    let center = hero_place(&stage);
    let program = desk.program();
    let mut sky = |top, bottom| {
        desk.sky = (top, bottom);
        desk.stale.preview = true;
    };
    match desk.code[line].1 {
        Does::Night => sky(Color::srgb(0.07, 0.07, 0.24), Color::srgb(0.30, 0.20, 0.50)),
        Does::Day => sky(Color::srgb(0.40, 0.75, 0.98), Color::srgb(0.55, 0.85, 0.50)),
        Does::Sunset => sky(Color::srgb(0.98, 0.60, 0.50), Color::srgb(0.98, 0.82, 0.55)),
        Does::Sea => sky(Color::srgb(0.20, 0.66, 0.86), Color::srgb(0.06, 0.24, 0.50)),
        Does::Show => {
            // The hint makes room.
            desk.stale.preview = true;
            let sprite = kit.art.emoji(program.hero, 300.0 * stage.scale);
            kit.commands.spawn((
                Hero::default(),
                Made(desk.starts),
                DespawnOnExit(Scene::Coding),
                sprite,
                Transform::from_translation(stage.world(center).extend(3.5)).with_scale(flat(0.0)),
            ));
        }
        Does::Grow => desk.big = true,
        Does::Dance => desk.dancing = true,
        Does::Add(picture, count) | Does::Count(picture, count) => {
            for i in 0..count {
                add_extra(kit, desk.starts, picture, i, count, i as f32 * 0.12);
            }
        }
        Does::Nothing | Does::Call(_) | Does::Beep => {}
    }
}

/// Puts number `i` of `count` pictures in the ring around the hero.
fn add_extra(kit: &mut Kit, start: usize, picture: Emoji, i: usize, count: usize, wait: f32) {
    let stage = Stage::new(&kit.view);
    let turn = (i as f32 + 0.5) / count as f32 * TAU;
    let far = layout(&stage).preview.size() * 0.36;
    let home = stage.world(hero_place(&stage) + Vec2::from_angle(turn) * far);
    let sprite = kit.art.emoji(picture, 110.0 * stage.scale);
    kit.commands.spawn((
        Extra { home, phase: turn },
        Made(start),
        DespawnOnExit(Scene::Coding),
        PopIn::after(wait),
        sprite,
        Transform::from_translation(home.extend(3.0 + i as f32 * 0.01)).with_scale(flat(0.0)),
    ));
}

/// Builds, runs, and goes on to the next program.
fn pass_time(
    mut kit: Kit,
    mut desk: ResMut<Desk>,
    mut heroes: Query<&mut Hero>,
    things: Query<Entity, Or<(With<Hero>, With<Extra>)>>,
) {
    let dt = kit.dt();
    let program = desk.program();
    let name = program.file.trim_end_matches(".rs");
    if let Some((picture, there, all, clock)) = desk.count {
        desk.count = if clock > dt {
            Some((picture, there, all, clock - dt))
        } else {
            const CLIPS: [&str; 5] = ["1", "2", "3", "4", "5"];
            add_extra(&mut kit, desk.starts, picture, there, all, 0.0);
            kit.play(Play::Say(CLIPS[there % CLIPS.len()]));
            kit.play(Play::Note(there + 5));
            (there + 1 < all).then_some((picture, there + 1, all, 0.68))
        };
    }
    match desk.phase {
        Phase::Typing => {
            desk.hurry_clock += dt;
            let waiting = desk.finished() || desk.count.is_some();
            if desk.hurry && !waiting && desk.hurry_clock > 0.09 {
                desk.hurry_clock = 0.0;
                kit.play(Play::Key);
                if let Some(line) = desk.type_some() {
                    finish_line(&mut kit, &mut desk, &mut heroes, line);
                }
            }
            if desk.finished() && desk.count.is_none() {
                desk.hurry = false;
                desk.phase = Phase::Building(0.0);
                desk.stale.frame = true;
                desk.print("$ cargo run", PLAIN);
            }
        }
        Phase::Building(t) => {
            let t = t + dt;
            desk.phase = Phase::Building(t);
            // A line for every part that gets built.
            const PARTS: [&str; 4] = ["colors", "sounds", "magic", ""];
            let due = (t / BUILD_SECONDS * PARTS.len() as f32) as usize;
            if desk.crates < due.min(PARTS.len()) {
                let part = PARTS[desk.crates];
                let part = if part.is_empty() { name } else { part };
                desk.print(format!("   Compiling {part} v1.0.0"), PALETTE[3]);
                desk.crates += 1;
                let step = desk.crates;
                kit.play(Play::Note(step + 2));
            }
            if t >= BUILD_SECONDS {
                desk.print("    Finished. It works!", PALETTE[3]);
                desk.print(program.prints, PALETTE[2]);
                desk.phase = Phase::Running(0.0);
                desk.stale.frame = true;
                // Next time it is a little different.
                let ran = desk.program;
                desk.laps[ran] += 1;
                desk.stale.frame = true;
                for mut hero in &mut heroes {
                    hero.running = Some((0.0, program.finale));
                }
                let stage = Stage::new(&kit.view);
                let spot = layout(&stage).preview.center();
                // Behind the code.
                kit.confetti_at(
                    stage.world(spot).extend(3.2),
                    40,
                    &[program.hero, emoji::STAR],
                );
                kit.play(Play::Tada);
                let clip = if program.file == "rocket.rs" {
                    "blast_off"
                } else {
                    "it_works"
                };
                kit.play(Play::Say(clip));
            }
        }
        Phase::Running(t) => {
            desk.phase = Phase::Running(t + dt);
            if t + dt >= RUN_SECONDS {
                desk.runs += 1;
                // After the first round, in any order.
                let next = if desk.runs < PROGRAMS.len() {
                    desk.program + 1
                } else {
                    desk.program + rnd(1.0, PROGRAMS.len() as f32 - 0.01) as usize
                };
                start_program(&mut kit, &mut desk, next, things.iter());
                kit.play(Play::Whoosh);
            }
        }
    }
}

/// Pictures that look to the left, and turn around to drive back.
fn faces_left(hero: Emoji) -> bool {
    [emoji::CAR, emoji::TRAIN, emoji::DINOSAUR, emoji::FISH].contains(&hero)
}

fn animate(
    kit: Kit,
    desk: Res<Desk>,
    mut heroes: Query<(&mut Hero, &mut Transform, &mut Sprite)>,
    mut extras: Query<(&Extra, &mut Transform), (Without<Hero>, Without<PopIn>)>,
) {
    let stage = Stage::new(&kit.view);
    let pane = layout(&stage).preview;
    let center = pane.center() - Vec2::Y * 30.0;
    let dt = kit.dt();
    let picture = desk.program().hero;
    for (mut hero, mut at, mut sprite) in &mut heroes {
        hero.age += dt;
        hero.hop = (hero.hop - dt * 2.2).max(0.0);
        let goal = if desk.big { 1.0 } else { 0.55 };
        hero.scale += (goal - hero.scale) * ease(7.0, dt);
        let (mut off, mut tilt) = (Vec2::ZERO, 0.0);
        if desk.dancing || hero.running.is_some() {
            tilt = (hero.age * 7.0).sin() * 0.16;
            off.y = (hero.age * 7.0).sin().abs() * 24.0;
        }
        off.y += (hero.hop * TAU / 2.0).sin() * 80.0;
        if let Some((t, finale)) = &mut hero.running {
            *t += dt;
            // Away past the edge, and back in from the other side.
            let trip = (*t * 0.45).fract();
            let trip = if trip < 0.5 { trip } else { trip - 1.0 };
            match finale {
                Finale::Fly => {
                    off.y += trip * (pane.height() + 300.0);
                    tilt *= 0.4;
                    // The rocket in the picture points to the right corner.
                    if picture == emoji::ROCKET {
                        tilt += TAU / 8.0;
                    }
                }
                Finale::Drive => {
                    // Cars and fish in these pictures face left.
                    off.x -= (*t * 2.6).sin() * (pane.width() * 0.5 - 130.0);
                    sprite.flip_x = faces_left(picture) && (*t * 2.6).cos() < 0.0;
                    tilt *= 0.4;
                }
                Finale::Party => tilt *= 2.2,
            }
        }
        let spot = stage.world(center + off);
        at.translation.x = spot.x;
        at.translation.y = spot.y;
        at.rotation = Quat::from_rotation_z(tilt);
        at.scale = flat(hero.scale.max(0.001));
    }
    let now = kit.time.elapsed_secs();
    for (extra, mut at) in &mut extras {
        let bob = (now * 2.4 + extra.phase * 2.0).sin() * 12.0 * stage.scale;
        at.translation.y = extra.home.y + bob;
    }
}

fn paint(mut kit: Kit, mut desk: ResMut<Desk>) {
    let mut stale = std::mem::take(&mut desk.stale);
    if kit.view.is_changed() {
        stale = ALL;
    }
    let desk = &mut *desk;
    let stage = Stage::new(&kit.view);
    let panes = layout(&stage);
    let kit = &mut kit;

    if stale.preview {
        let (top, bottom) = desk.sky;
        let empty = desk.sky == EMPTY && desk.line < 2;
        desk.preview.paint(kit, Scene::Coding, 1.0, |b| {
            let area = panes.preview;
            b.put(area.center(), Sprite::from_color(bottom, area.size()));
            let fade = b.art.fade(area.size(), top);
            b.put(area.center(), fade);
            b.hit(area, Button::Preview);
            if empty {
                b.text(
                    area.center(),
                    Anchor::CENTER,
                    34.0,
                    Color::srgb(0.66, 0.70, 0.76),
                    "Your program appears here",
                );
            }
        });
    }
    if stale.frame {
        let building = matches!(desk.phase, Phase::Building(_));
        let (program_index, running) = (desk.program, desk.phase != Phase::Typing);
        desk.frame.paint(kit, Scene::Coding, 8.0, |b| {
            paint_frame(b, &panes, program_index, running, building);
        });
    }
    if stale.editor {
        let (code, line, column) = (&desk.code, desk.line, desk.column);
        desk.editor.paint(kit, Scene::Coding, 6.0, |b| {
            paint_code(b, &panes, code, line, column);
        });
    }
    if stale.terminal {
        let log = &desk.log;
        // No prompt until the program is built.
        let busy = matches!(desk.phase, Phase::Building(_));
        desk.terminal.paint(kit, Scene::Coding, 6.0, |b| {
            let mut area = panes.terminal;
            b.panel(area, 0.0, SIDE);
            b.hit(area, Button::Terminal);
            let mut head = area.cut_top(46.0);
            b.panel(head.cut_top(2.0), 0.0, BAR);
            b.text(
                Vec2::new(head.min.x + 28.0, head.center().y),
                Anchor::CENTER_LEFT,
                22.0,
                DIM,
                "TERMINAL",
            );
            for i in 0..=log.len() {
                let at = Vec2::new(area.min.x + 28.0, area.max.y - 22.0 - i as f32 * 40.0);
                match log.get(i) {
                    Some((text, color)) => b.code(at, 26.0, &[(text.clone(), *color)]),
                    None if busy => {}
                    None => {
                        b.code(at, 26.0, &[("$".into(), PALETTE[4])]);
                        let caret = Vec2::new(at.x + 40.0, at.y);
                        b.put(caret, Sprite::from_color(PLAIN, Vec2::new(15.0, 30.0)))
                            .insert(Caret);
                    }
                }
            }
        });
    }
}

fn paint_frame(
    b: &mut Brush<Button>,
    panes: &Layout,
    program: usize,
    running: bool,
    building: bool,
) {
    let open = &PROGRAMS[program];
    b.panel(panes.title, 0.0, BAR);
    b.hit(panes.title, Button::Type);
    b.lights(panes.title);
    b.text(
        panes.title.center(),
        Anchor::CENTER,
        26.0,
        PLAIN,
        format!("{} - Code Editor", open.file),
    );

    // The run button, green and easy to find.
    let mut title = panes.title;
    let run = title.cut_right(190.0);
    let run = Rect::from_center_size(run.center(), Vec2::new(166.0, 44.0));
    b.panel(run, 10.0, if running { GREY } else { GREEN });
    b.code(
        Vec2::new(run.min.x + 26.0, run.center().y),
        26.0,
        &[(if running { "▶ ..." } else { "▶ Run" }.into(), WHITE)],
    );
    b.hit(run, Button::Run);

    b.panel(panes.icons, 0.0, Color::srgb(0.07, 0.08, 0.11));
    b.hit(panes.icons, Button::Type);
    let tools = [
        (emoji::FOLDER, Button::Next),
        (emoji::ROCKET, Button::Run),
        (emoji::BULB, Button::Type),
        (emoji::GEAR, Button::Terminal),
    ];
    for (i, (picture, action)) in tools.into_iter().enumerate() {
        let at = Vec2::new(
            panes.icons.center().x,
            panes.icons.max.y - 52.0 - i as f32 * 88.0,
        );
        b.emoji(at, 50.0, picture);
        b.hit(Rect::from_center_size(at, Vec2::splat(84.0)), action);
    }

    b.panel(panes.files, 0.0, SIDE);
    b.hit(panes.files, Button::Type);
    let mut files = panes.files;
    let head = files.cut_top(58.0);
    b.text(
        Vec2::new(head.min.x + 24.0, head.center().y),
        Anchor::CENTER_LEFT,
        22.0,
        DIM,
        "MY PROGRAMS",
    );
    for (i, p) in PROGRAMS.iter().enumerate() {
        let row = files.cut_top(66.0);
        if i == program {
            b.panel(row, 0.0, Color::srgb(0.20, 0.24, 0.36));
        }
        b.emoji(Vec2::new(row.min.x + 48.0, row.center().y), 42.0, p.hero);
        let color = if i == program { WHITE } else { PLAIN };
        b.code(
            Vec2::new(row.min.x + 84.0, row.center().y),
            25.0,
            &[(p.file.into(), color)],
        );
        b.hit(row, Button::File(i));
    }

    b.panel(panes.tabs, 0.0, SIDE);
    b.hit(panes.tabs, Button::Type);
    let mut tabs = panes.tabs;
    let tab = tabs.cut_left(260.0);
    b.panel(tab, 0.0, EDITOR);
    b.panel(
        Rect::new(tab.min.x, tab.max.y - 4.0, tab.max.x, tab.max.y),
        0.0,
        BLUE,
    );
    b.emoji(Vec2::new(tab.min.x + 38.0, tab.center().y), 34.0, open.hero);
    b.code(
        Vec2::new(tab.min.x + 66.0, tab.center().y),
        24.0,
        &[(open.file.into(), WHITE)],
    );

    // The bar above the preview, which the preview slides under.
    let mut preview = panes.preview;
    let head = preview.cut_top(58.0);
    b.panel(head, 0.0, BAR);
    b.hit(head, Button::Preview);
    b.disc(
        Vec2::new(head.min.x + 34.0, head.center().y),
        18.0,
        match (building, running) {
            (true, _) => PALETTE[2],
            (_, true) => GREEN,
            _ => RED,
        },
    );
    b.text(
        Vec2::new(head.min.x + 56.0, head.center().y),
        Anchor::CENTER_LEFT,
        24.0,
        PLAIN,
        match (building, running) {
            (true, _) => "Building...",
            (_, true) => "Running!",
            _ => "Preview",
        },
    );
    b.panel(
        Rect::new(
            head.min.x - 2.0,
            preview.min.y,
            head.min.x + 2.0,
            head.max.y,
        ),
        0.0,
        BAR,
    );

    let status = panes.status;
    let color = if running && !building { GREEN } else { BLUE };
    b.panel(status, 0.0, color);
    b.hit(status, Button::Type);
    b.text(
        Vec2::new(status.min.x + 24.0, status.center().y),
        Anchor::CENTER_LEFT,
        22.0,
        WHITE,
        if building {
            "Building"
        } else if running {
            "main     Running"
        } else {
            "main     No problems"
        },
    );
    b.text(
        Vec2::new(status.max.x - 24.0, status.center().y),
        Anchor::CENTER_RIGHT,
        22.0,
        WHITE,
        "Rust     UTF-8     Spaces: 4",
    );
}

fn paint_code(
    b: &mut Brush<Button>,
    panes: &Layout,
    code: &[(String, Does)],
    current: usize,
    column: usize,
) {
    let area = panes.editor;
    b.panel(area, 0.0, EDITOR);
    b.hit(area, Button::Type);
    let left = area.min.x + GUTTER;
    let size = panes.text();
    for (i, (code, _)) in code.iter().enumerate() {
        let y = panes.line_y(i);
        if i > current {
            break;
        }
        if i == current {
            b.panel(
                Rect::from_center_size(
                    Vec2::new(area.center().x, y),
                    Vec2::new(area.width(), panes.line_height() - 4.0),
                ),
                0.0,
                Color::srgb(0.16, 0.18, 0.25),
            );
        }
        let number = if i == current { PLAIN } else { DIM };
        b.code(
            Vec2::new(area.min.x + 34.0, y),
            size * 0.8,
            &[((i + 1).to_string(), number)],
        );
        let typed = if i < current { code.len() } else { column };
        let mut parts = colored(code, typed);
        // The rest of the line in grey, the way editors suggest code.
        parts.push((code[typed..].into(), Color::srgb(0.34, 0.38, 0.47)));
        b.code(Vec2::new(left, y), size, &parts);
        if i == current {
            let x = left + column as f32 * size * MONO;
            b.put(
                Vec2::new(x, y),
                Sprite::from_color(WHITE, Vec2::new(4.0, size * 1.25)),
            )
            .insert(Caret);
        }
    }

    // A tiny picture of the whole file, as in many editors.
    for (i, (code, _)) in code.iter().enumerate() {
        if i > current {
            break;
        }
        let typed = if i < current { code.len() } else { column };
        let mut x = area.max.x - 96.0;
        for (text, color) in colored(code, typed) {
            let wide = text.len() as f32 * 2.2;
            if !text.trim().is_empty() {
                let at = Vec2::new(x + wide / 2.0, area.max.y - 30.0 - i as f32 * 9.0);
                b.put(
                    at,
                    Sprite::from_color(color.with_alpha(0.7), Vec2::new(wide, 4.0)),
                );
            }
            x += wide;
        }
    }
}

/// Where the piece before this place starts.
fn last_stop(line: &str, from: usize) -> usize {
    let mut at = 0;
    loop {
        let next = next_stop(line, at);
        if next >= from || next == at {
            return at;
        }
        at = next;
    }
}

/// One key press types up to the end of a word, or a few signs.
fn next_stop(line: &str, from: usize) -> usize {
    let bytes = line.as_bytes();
    let mut to = from;
    while to < bytes.len() && bytes[to] == b' ' {
        to += 1;
    }
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let start = to;
    while to < bytes.len() && to - start < 6 {
        to += 1;
        if to < bytes.len() && word(bytes[to]) != word(bytes[to - 1]) {
            break;
        }
    }
    to
}

/// Splits the first `typed` characters into coloured pieces.
fn colored(line: &str, typed: usize) -> Vec<(String, Color)> {
    let bytes = line.as_bytes();
    let mut parts = Vec::new();
    let mut i = 0;
    while i < line.len() {
        let start = i;
        let c = bytes[i];
        let color = if c == b'"' {
            i += 1;
            while i < line.len() && bytes[i] != b'"' {
                i += 1;
            }
            i += 1;
            Color::srgb(0.62, 0.83, 0.45)
        } else if c.is_ascii_alphanumeric() || c == b'_' {
            while i < line.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &line[start..i];
            match word {
                "fn" | "let" | "mut" | "for" | "in" | "if" | "while" => {
                    Color::srgb(0.78, 0.52, 0.95)
                }
                _ if c.is_ascii_digit() => Color::srgb(0.95, 0.62, 0.38),
                _ if c.is_ascii_uppercase() => Color::srgb(0.95, 0.80, 0.45),
                _ if bytes.get(i) == Some(&b'(') => Color::srgb(0.40, 0.70, 1.00),
                _ => PLAIN,
            }
        } else {
            i += 1;
            if c == b' ' { PLAIN } else { DIM.lighter(0.15) }
        };
        if start >= typed {
            break;
        }
        parts.push((line[start..i.min(typed)].to_string(), color));
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_always_moves_on_and_ends_at_the_end() {
        for &(line, _) in PROGRAMS.iter().flat_map(|p| p.code) {
            let mut at = 0;
            let mut presses = 0;
            while at < line.len() {
                let next = next_stop(line, at);
                assert!(next > at, "stuck in {line:?}");
                at = next;
                presses += 1;
            }
            assert_eq!(at, line.len());
            assert!(presses <= 12, "{line:?} takes {presses} presses");
        }
    }

    #[test]
    fn every_hero_has_a_name() {
        for program in &PROGRAMS {
            let mut clips = crate::voice_clips::CLIPS.iter();
            assert!(clips.any(|c| c.0 == program.says), "{}", program.says);
        }
    }

    #[test]
    fn programs_change_every_time() {
        let code = versioned(&PROGRAMS[0], 1);
        assert_eq!(
            code[1],
            ("    let mut sky = Sky::sunny();".into(), Does::Day)
        );
        assert_eq!(code[4].0, "    for n in 1..=1 {");
        assert_eq!(code[5].1, Does::Count(emoji::STAR, 1));
        // A robot keeps its 100 of power.
        let robot = versioned(&PROGRAMS[5], 2);
        assert!(robot.iter().any(|l| l.0.contains("= 100;")));
    }

    #[test]
    fn erasing_takes_back_one_piece() {
        let line = "    rocket.grow();";
        let mut stops = vec![0];
        while stops[stops.len() - 1] < line.len() {
            stops.push(next_stop(line, stops[stops.len() - 1]));
        }
        for pair in stops.windows(2) {
            assert_eq!(last_stop(line, pair[1]), pair[0]);
        }
        assert_eq!(last_stop(line, 0), 0);
    }

    #[test]
    fn every_line_fits() {
        let all = PROGRAMS
            .iter()
            .flat_map(|p| (0..15).map(move |lap| versioned(p, lap)));
        for (line, _) in all.flatten() {
            assert!(line.len() as f32 <= LONGEST, "{line:?}");
        }
    }

    #[test]
    fn colouring_keeps_every_character() {
        for &(line, _) in PROGRAMS.iter().flat_map(|p| p.code) {
            for typed in 0..=line.len() {
                let text: String = colored(line, typed).into_iter().map(|p| p.0).collect();
                assert_eq!(text, line[..typed]);
            }
        }
    }

    #[test]
    fn programs_show_their_hero_before_changing_it() {
        for program in &PROGRAMS {
            let find = |does| program.code.iter().position(|(_, d)| *d == does);
            assert!(find(Does::Show).unwrap() < find(Does::Grow).unwrap());
            assert!(program.code.len() <= 9, "{} is too long", program.file);
        }
    }
}
