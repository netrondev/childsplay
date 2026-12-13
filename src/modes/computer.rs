//! A computer desktop: log in, open programs, drag their windows around. Every
//! program really does something, and every key does something in it.

use super::{
    ANIMALS, TREATS,
    letters::LETTERS,
    work::{
        BLUE, Brush, Caret, Cut, DARK, GREEN, GREY, Hover, MONO, RED, Screen, Stage, WHITE, hover,
        key_cap, title_case,
    },
};
use crate::{
    Scene,
    art::{INK, PALETTE, ease, pick, rnd},
    emoji::{self, Emoji},
    fx::Kit,
    input::{Kind, Pointer, Smash, Who},
    sound::Play,
};
use bevy::{prelude::*, sprite::Anchor};
use chrono::{Datelike, Local as Clock, Timelike};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum App {
    Photos,
    Music,
    Notes,
    Calculator,
    Files,
    Chart,
    Terminal,
    Settings,
}

const APPS: [App; 8] = [
    App::Photos,
    App::Music,
    App::Notes,
    App::Calculator,
    App::Files,
    App::Chart,
    App::Terminal,
    App::Settings,
];

impl App {
    fn index(self) -> usize {
        self as usize
    }

    fn name(self) -> &'static str {
        match self {
            App::Photos => "Photos",
            App::Music => "Music",
            App::Notes => "Notes",
            App::Calculator => "Calculator",
            App::Files => "Files",
            App::Chart => "Chart",
            App::Terminal => "Terminal",
            App::Settings => "Settings",
        }
    }

    fn icon(self) -> Emoji {
        match self {
            App::Photos => emoji::PICTURE,
            App::Music => emoji::HEADPHONES,
            App::Notes => emoji::MEMO,
            App::Calculator => emoji::CALCULATOR,
            App::Files => emoji::FOLDER,
            App::Chart => emoji::CHART,
            App::Terminal => emoji::LAPTOP,
            App::Settings => emoji::GEAR,
        }
    }

    fn voice(self) -> &'static str {
        match self {
            App::Photos => "app_photos",
            App::Music => "music",
            App::Notes => "app_notes",
            App::Calculator => "app_calculator",
            App::Files => "app_files",
            App::Chart => "app_chart",
            App::Terminal => "app_terminal",
            App::Settings => "app_settings",
        }
    }

    fn size(self) -> Vec2 {
        match self {
            App::Photos => Vec2::new(880.0, 680.0),
            App::Music => Vec2::new(760.0, 600.0),
            App::Notes => Vec2::new(860.0, 620.0),
            App::Calculator => Vec2::new(540.0, 760.0),
            App::Files => Vec2::new(860.0, 600.0),
            App::Chart => Vec2::new(920.0, 660.0),
            App::Terminal => Vec2::new(920.0, 600.0),
            App::Settings => Vec2::new(800.0, 600.0),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Button {
    Open(App),
    Start,
    LogOut,
    Desktop,
    Focus,
    Close,
    Shrink,
    // Inside the programs.
    Photo(usize),
    NextPhoto(i32),
    Tone(usize),
    PlaySong,
    Sticker,
    Calc(char),
    File(usize),
    Column(usize),
    Command,
    Wallpaper(usize),
}

/// The most windows at once. Opening another closes the oldest.
const MOST_WINDOWS: usize = 4;
const PASSWORD: usize = 5;
/// After this much non-stop mashing in one program, the next one opens by
/// itself, so that a child with only a keyboard sees them all. A child who stops
/// to look at what happens is left alone.
const KEYS_PER_APP: usize = 32;
/// Writing takes longer.
const KEYS_IN_NOTES: usize = 70;
/// A pause this long is not mashing.
const PAUSE: f32 = 0.5;
/// Slow typists see the other programs too, after so many seconds of typing.
const SECONDS_PER_APP: f32 = 75.0;
const SECONDS_IN_NOTES: f32 = 150.0;
/// After a pause this long, a child has started anew.
const LONG_PAUSE: f32 = 12.0;
/// Clicking on and on in one window, or on the empty desktop, opens the next
/// program too. Clicks come slower than keys.
const CLICKS_PER_APP: usize = 42;
/// A click on nothing in particular counts for more than one on a button:
/// whoever presses buttons is busy.
const LOST_CLICK: usize = 5;
const CLICKS_ON_DESKTOP: usize = 3;
const CLICK_PAUSE: f32 = 3.0;
/// The top of a window, to drag it by.
const HEAD: f32 = 64.0;
const BAR: f32 = 92.0;

#[derive(Clone, Copy, PartialEq)]
enum Glyph {
    Sign(char),
    Picture(Emoji),
    Gap,
}
const NOTE_COLUMNS: usize = 11;
const NOTE_ROWS: usize = 5;

/// Songs: the title, the cover, and steps on the scale of five
/// notes (do, re, mi, sol, la, and up again), with rests.
const SONGS: [(&str, Emoji, [i32; 32]); 3] = [
    (
        "Mary had a little lamb",
        emoji::SHEEP,
        [
            2, 1, 0, 1, 2, 2, 2, -1, 1, 1, 1, -1, 2, 3, 3, -1, 2, 1, 0, 1, 2, 2, 2, 2, 1, 1, 2, 1,
            0, -1, -1, -1,
        ],
    ),
    (
        "Old MacDonald",
        emoji::COW,
        [
            5, 5, 5, 3, 4, 4, 3, -1, 7, 7, 6, 6, 5, -1, -1, 3, 5, 5, 5, 3, 4, 4, 3, -1, 7, 7, 6, 6,
            5, -1, -1, -1,
        ],
    ),
    (
        "Ring a ring o' roses",
        emoji::TULIP,
        [
            3, 3, 2, 4, 3, 2, -1, 2, 3, 3, 2, 4, 3, 2, -1, -1, 3, 2, 3, 2, 3, 2, -1, -1, 3, 3, 0,
            0, -1, -1, -1, -1,
        ],
    ),
];
const TONES: usize = 10;

/// What the terminal can do, with the answer it prints.
const COMMANDS: [(&str, &[&str]); 8] = [
    ("say hello", &["Hello, hello, hello!"]),
    ("draw cat", &[r"  /\_/\ ", r" ( o.o )", r"  > ^ < "]),
    ("count", &["1 2 3 4 5 6 7 8 9 10"]),
    ("draw fish", &[r"  ><(((o>   ><(((o>", r"       ><(((o>"]),
    ("weather", &["Sunny, with a chance of puddles"]),
    (
        "draw cow",
        &[
            r"  ^__^",
            r"  (oo)\_______",
            r"  (__)\       )~",
            r"      ||    ||",
        ],
    ),
    ("joke", &["What do cows read? The moos-paper!"]),
    (
        "draw train",
        &[
            r"  ___ _______ _______",
            r" |o o|_______|_______|",
            r"  O-O  O   O   O   O",
        ],
    ),
];
/// What each of those commands sounds like.
const COMMAND_SOUNDS: [Play; COMMANDS.len()] = [
    Play::Say("run_hello"),
    Play::Animal("cat"),
    Play::Say("run_count"),
    Play::Say("a_fish"),
    Play::Say("run_weather"),
    Play::Animal("cow"),
    Play::Say("run_joke"),
    Play::Say("a_train"),
];
const TERMINAL_LINES: usize = 11;

/// Sky, hills, and what hangs in the sky.
const WALLPAPERS: [([Color; 4], Emoji); 4] = [
    (
        [
            Color::srgb(0.22, 0.55, 0.92),
            Color::srgb(0.75, 0.90, 0.98),
            Color::srgb(0.36, 0.72, 0.46),
            Color::srgb(0.22, 0.58, 0.40),
        ],
        emoji::SUN,
    ),
    (
        [
            Color::srgb(0.38, 0.22, 0.52),
            Color::srgb(0.98, 0.62, 0.46),
            Color::srgb(0.52, 0.28, 0.50),
            Color::srgb(0.34, 0.18, 0.40),
        ],
        emoji::BALLOON,
    ),
    (
        [
            Color::srgb(0.04, 0.06, 0.20),
            Color::srgb(0.20, 0.24, 0.50),
            Color::srgb(0.14, 0.22, 0.40),
            Color::srgb(0.09, 0.14, 0.28),
        ],
        emoji::MOON,
    ),
    (
        [
            Color::srgb(0.16, 0.66, 0.78),
            Color::srgb(0.80, 0.96, 0.94),
            Color::srgb(0.96, 0.86, 0.60),
            Color::srgb(0.90, 0.74, 0.46),
        ],
        emoji::BOAT,
    ),
];

struct Calc {
    first: Option<f64>,
    sign: char,
    now: String,
    /// The whole sum, once there is an answer.
    sum: Option<String>,
}

impl Default for Calc {
    fn default() -> Self {
        Self {
            first: None,
            sign: '+',
            now: "0".into(),
            sum: None,
        }
    }
}

impl Calc {
    fn value(&self) -> f64 {
        self.now.parse().unwrap_or(0.0)
    }

    fn work_out(&mut self) {
        let Some(first) = self.first.take() else {
            return;
        };
        let second = self.value();
        let answer = match self.sign {
            '+' => first + second,
            '-' => first - second,
            '×' => first * second,
            _ => first / second,
        };
        let (a, b) = (show(first), show(second));
        self.sum = Some(format!("{a} {} {b} =", self.sign));
        self.now = show(answer);
    }

    fn press(&mut self, key: char) {
        match key {
            '0'..='9' => {
                if self.sum.take().is_some() || self.now == "0" {
                    self.now.clear();
                }
                // Mashing starts over instead of making an endless number.
                if self.now.len() >= 3 {
                    self.now.clear();
                }
                self.now.push(key);
            }
            '=' => self.work_out(),
            'C' => *self = Self::default(),
            sign => {
                self.work_out();
                self.sum = None;
                self.first = Some(self.value());
                self.sign = sign;
                self.now = "0".into();
            }
        }
    }

    fn top_line(&self) -> String {
        match (&self.sum, self.first) {
            (Some(sum), _) => sum.clone(),
            (None, Some(first)) => format!("{} {}", show(first), self.sign),
            _ => String::new(),
        }
    }
}

/// A number as a small calculator shows it.
fn show(number: f64) -> String {
    if !number.is_finite() {
        return "Oops!".into();
    }
    if number.abs() > 999_999.0 {
        return "Lots!".into();
    }
    // Two decimals at most, and none behind big numbers.
    let places = if number.abs() < 1000.0 { 100.0 } else { 1.0 };
    let number = (number * places).round() / places;
    // Never "-0".
    (number + 0.0).to_string()
}

const CALC_KEYS: [char; 16] = [
    '7', '8', '9', '÷', '4', '5', '6', '×', '1', '2', '3', '-', 'C', '0', '=', '+',
];

#[derive(Resource)]
struct Desk {
    /// Characters of the password typed so far. `None` once logged in.
    locked: Option<usize>,
    /// Open windows, the top one last.
    windows: Vec<App>,
    places: [Vec2; 8],
    menu: bool,
    keys_in_app: usize,
    seconds_in_app: f32,
    /// The next program hops in the taskbar before it opens by itself.
    invite: bool,
    /// Windows that were made small keep their mark in the taskbar.
    tucked: [bool; 8],
    last_key: f32,
    clicks_in_app: usize,
    clicks_on_desktop: usize,
    last_click: f32,
    /// When each program was last opened, to take turns.
    opened: [usize; 8],
    grab: Option<(Who, App)>,
    minute: u32,

    photo: usize,
    notes: Vec<Glyph>,
    calc: Calc,
    chart: [u32; 8],
    /// How far each bar has grown.
    grown: [f32; 8],
    column: usize,
    file: usize,
    song: Option<(usize, f32)>,
    tune: usize,
    tones: [f32; TONES],
    log: Vec<(String, Color)>,
    command: usize,
    typed: usize,
    wallpaper: usize,

    back: Screen<Button>,
    front: Screen<Button>,
    screens: [Screen<Button>; 8],
    /// What has to be painted again.
    stale_back: bool,
    stale_front: bool,
    stale: [bool; 8],
}

impl Default for Desk {
    fn default() -> Self {
        Self {
            locked: Some(0),
            windows: Vec::new(),
            places: [Vec2::ZERO; 8],
            menu: false,
            keys_in_app: 0,
            seconds_in_app: 0.0,
            invite: false,
            tucked: [false; 8],
            last_key: 0.0,
            clicks_in_app: 0,
            clicks_on_desktop: 0,
            last_click: 0.0,
            opened: [0; 8],
            grab: None,
            minute: 99,
            photo: 0,
            notes: Vec::new(),
            calc: Calc::default(),
            chart: [3, 5, 2, 7, 4, 6, 1, 8],
            grown: [0.0; 8],
            column: 0,
            file: 0,
            song: None,
            tune: 0,
            tones: [0.2; TONES],
            log: vec![("Type to run a command!".into(), GREY)],
            command: 0,
            typed: 0,
            wallpaper: 0,
            back: default(),
            front: default(),
            screens: default(),
            stale_back: true,
            stale_front: true,
            stale: [false; 8],
        }
    }
}

/// One of the jumping bars in the music player.
#[derive(Component)]
struct ToneBar(usize);

/// A program in the taskbar, and how high it belongs.
#[derive(Component)]
struct DockIcon(App, f32);

/// The program that wants to be opened next hops.
fn hop_icons(kit: Kit, desk: Res<Desk>, mut icons: Query<(&DockIcon, &mut Transform)>) {
    let next = desk.invite.then(|| desk.longest_ago());
    let hop = (kit.time.elapsed_secs() * 6.0).sin().abs() * 22.0;
    for (icon, mut at) in &mut icons {
        at.translation.y = icon.1 + if next == Some(icon.0) { hop } else { 0.0 };
    }
}

impl Hover for Desk {
    type Button = Button;
    const SCENE: Scene = Scene::Computer;
    fn screens(&self) -> Vec<&Screen<Button>> {
        if self.locked.is_some() {
            return vec![&self.front];
        }
        let windows = self.windows.iter().rev();
        let windows = windows.map(|a| &self.screens[a.index()]);
        std::iter::once(&self.front)
            .chain(windows)
            .chain([&self.back])
            .collect()
    }
}

/// One of the bars in the chart, growing to its number.
#[derive(Component)]
struct ChartBar {
    column: usize,
    /// How high one is.
    unit: f32,
}

pub fn plugin(app: &mut bevy::app::App) {
    app.init_resource::<Desk>()
        .add_systems(OnEnter(Scene::Computer), |mut desk: ResMut<Desk>| {
            // Notes and settings are still there after logging in again.
            let desk = &mut *desk;
            desk.locked = Some(0);
            desk.windows.clear();
            desk.tucked = [false; 8];
            desk.song = None;
            (desk.grab, desk.menu) = (None, false);
            (desk.stale_back, desk.stale_front) = (true, true);
        })
        .add_systems(
            Update,
            (
                press,
                drag,
                pass_time,
                paint,
                grow_bars,
                hop_icons,
                hover::<Desk>,
            )
                .chain()
                .run_if(in_state(Scene::Computer)),
        );
}

/// The part of the screen where windows live.
fn room(stage: &Stage) -> Rect {
    let mut room = stage.rect();
    room.cut_bottom(BAR);
    room.cut_left(340.0);
    room
}

impl Desk {
    fn focus(&self) -> Option<App> {
        self.windows.last().copied()
    }

    /// The program that has waited longest.
    fn longest_ago(&self) -> App {
        let first = APPS.into_iter().min_by_key(|a| self.opened[a.index()]);
        first.unwrap_or(App::Photos)
    }

    fn touch(&mut self, app: App) {
        self.stale[app.index()] = true;
    }

    /// Opens a program, or brings its window to the front.
    fn open(&mut self, kit: &mut Kit, app: App) {
        let stage = Stage::new(&kit.view);
        self.menu = false;
        self.stale_front = true;
        let open = self.windows.iter().position(|a| *a == app);
        if let Some(i) = open {
            self.windows.remove(i);
        } else {
            let room = room(&stage);
            let spare = ((room.size() - app.size()) / 2.0 - 12.0).max(Vec2::ZERO);
            // Each program has its own place, so that they don't all pile up.
            let turn = app.index() as f32 / APPS.len() as f32 * TAU;
            self.places[app.index()] =
                room.center() + Vec2::new(turn.cos(), turn.sin()) * spare * 0.85;
            kit.play(Play::Tell(app.voice()));
        }
        self.windows.push(app);
        if self.windows.len() > MOST_WINDOWS {
            let oldest = self.windows.remove(0);
            self.screens[oldest.index()].close(kit);
            if oldest == App::Music {
                self.song = None;
            }
        }
        self.keys_in_app = 0;
        self.seconds_in_app = 0.0;
        self.invite = false;
        self.tucked[app.index()] = false;
        self.clicks_in_app = 0;
        self.clicks_on_desktop = 0;
        let latest = self.opened.iter().max().copied().unwrap_or(0);
        self.opened[app.index()] = latest + 1;
        self.stack();
        if app == App::Music && open.is_none() {
            self.song = Some((0, 0.0));
        }
        // It shows straight away what it is for.
        if app == App::Terminal && open.is_none() {
            self.act(kit, Button::Command);
        }
        kit.play(Play::Pop);
    }

    /// Windows keep their depth once painted, so a new order means new paint.
    fn stack(&mut self) {
        for app in &self.windows {
            self.stale[app.index()] = true;
        }
    }

    fn close(&mut self, kit: &mut Kit, app: App) {
        self.windows.retain(|a| *a != app);
        self.screens[app.index()].close(kit);
        self.stale[app.index()] = false;
        self.stale_front = true;
        self.stack();
        if app == App::Music {
            self.song = None;
        }
        kit.play(Play::Whoosh);
    }

    fn write(&mut self, glyph: Glyph) {
        self.notes.push(glyph);
        if self.notes.len() >= NOTE_COLUMNS * NOTE_ROWS {
            self.notes.drain(..NOTE_COLUMNS);
        }
        self.touch(App::Notes);
    }

    fn run_command(&mut self) {
        let (command, answer) = COMMANDS[self.command % COMMANDS.len()];
        self.log.push((format!("$ {command}"), WHITE));
        let color = PALETTE[self.command % PALETTE.len()];
        self.log
            .extend(answer.iter().map(|line| (line.to_string(), color)));
        let extra = self.log.len().saturating_sub(TERMINAL_LINES);
        self.log.drain(..extra);
        self.command += 1;
        self.typed = 0;
        self.touch(App::Terminal);
    }

    /// Something was chosen inside a window.
    fn act(&mut self, kit: &mut Kit, button: Button) {
        match button {
            Button::Photo(i) => {
                self.photo = i % ANIMALS.len();
                self.touch(App::Photos);
                kit.play(Play::Say(ANIMALS[self.photo].1));
            }
            Button::NextPhoto(by) => {
                let count = ANIMALS.len() as i32;
                let next = (self.photo as i32 + by).rem_euclid(count);
                self.act(kit, Button::Photo(next as usize));
            }
            Button::Tone(i) => {
                self.tones[i % TONES] = 1.0;
                kit.play(Play::Note(i % TONES));
            }
            Button::PlaySong => {
                // Stopping one brings the next.
                self.tune += self.song.is_some() as usize;
                self.song = match self.song {
                    Some(_) => None,
                    None => Some((0, 0.0)),
                };
                self.touch(App::Music);
            }
            Button::Sticker => {
                let picture = if rnd(0.0, 1.0) < 0.5 {
                    pick(&TREATS)
                } else {
                    pick(&ANIMALS).0
                };
                self.write(Glyph::Picture(picture));
                kit.play(Play::Pop);
            }
            Button::Calc(key) => {
                self.calc.press(key);
                self.touch(App::Calculator);
                let value = self.calc.value();
                if key == '=' {
                    kit.play(Play::Chime);
                } else {
                    kit.play(Play::Note(value.abs() as usize % 10));
                }
                let says = key == '=' || key.is_ascii_digit();
                if says && let Some(word) = NUMBERS.iter().find(|n| **n == self.calc.now) {
                    kit.play(Play::Say(word));
                }
            }
            Button::File(i) => {
                self.file = i;
                self.touch(App::Files);
                self.photo = file_photo(i);
                self.open(kit, App::Photos);
                kit.play(Play::Say(ANIMALS[self.photo].1));
            }
            Button::Column(i) => {
                self.column = i;
                let next = self.chart[i] % 10 + 1;
                self.fill(kit, next);
            }
            Button::Command => {
                self.run_command();
                let note = self.command + 3;
                kit.play(Play::Note(note));
                kit.play(COMMAND_SOUNDS[(self.command - 1) % COMMAND_SOUNDS.len()]);
            }
            Button::Open(app) => self.open(kit, app),
            Button::Wallpaper(i) => {
                self.wallpaper = i % WALLPAPERS.len();
                self.stale_back = true;
                self.touch(App::Settings);
                kit.play(Play::Chime);
            }
            _ => {}
        }
    }

    /// Puts a number in the chart and moves on to the next column.
    fn fill(&mut self, kit: &mut Kit, number: u32) {
        self.chart[self.column] = number.min(10);
        self.column = (self.column + 1) % self.chart.len();
        self.touch(App::Chart);
        kit.play(Play::Note(number as usize));
        if let Some(word) = NUMBERS.get(number as usize) {
            kit.play(Play::Say(word));
        }
    }

    /// A key goes to the window in front.
    fn type_in(&mut self, kit: &mut Kit, app: App, smash: &Smash, code: KeyCode) {
        let letter = smash.letter().map(|c| c as usize - 'A' as usize);
        let spin = letter.unwrap_or((smash.pos.x - smash.pos.y).abs() as usize / 10);
        let enter = matches!(code, KeyCode::Enter | KeyCode::NumpadEnter);
        match app {
            App::Photos => {
                // K for kangaroo, and then for koala.
                let count = ANIMALS.len();
                let same = smash.letter().and_then(|c| {
                    (1..=count)
                        .map(|i| (self.photo + i) % count)
                        .find(|i| ANIMALS[*i].1.starts_with(c.to_ascii_lowercase()))
                });
                self.act(kit, Button::Photo(same.unwrap_or(self.photo + 1)));
            }
            App::Music => {
                if enter || code == KeyCode::Space {
                    self.act(kit, Button::PlaySong);
                } else {
                    // Left to right on the keyboard is low to high.
                    let across = smash.pos.x / kit.view.half.x * 0.5 + 0.5;
                    let tone = (across * TONES as f32).clamp(0.0, TONES as f32 - 1.0);
                    self.act(kit, Button::Tone(tone as usize));
                }
            }
            App::Notes => {
                if code == KeyCode::Backspace {
                    while self.notes.pop() == Some(Glyph::Gap) {}
                    self.touch(app);
                } else if enter {
                    loop {
                        self.write(Glyph::Gap);
                        if self.notes.len().is_multiple_of(NOTE_COLUMNS) {
                            break;
                        }
                    }
                } else if code == KeyCode::Space {
                    self.write(Glyph::Sign(' '));
                } else if let Some(c) = smash
                    .letter()
                    .or_else(|| smash.digit().and_then(|d| char::from_digit(d, 10)))
                {
                    self.write(Glyph::Sign(c));
                    kit.play(Play::Note(spin % 12));
                    // "K is for kangaroo."
                    let says = match c.to_digit(10) {
                        Some(d) => NUMBERS[d as usize],
                        None => LETTERS[spin % LETTERS.len()].1,
                    };
                    kit.play(Play::Say(says));
                } else {
                    self.act(kit, Button::Sticker);
                }
            }
            App::Calculator => {
                let key = match (smash.digit(), code) {
                    (Some(d), _) => char::from_digit(d, 10).unwrap_or('0'),
                    _ if enter => '=',
                    (_, KeyCode::Backspace | KeyCode::Delete) => 'C',
                    (_, KeyCode::NumpadAdd) => '+',
                    (_, KeyCode::Minus | KeyCode::NumpadSubtract) => '-',
                    (_, KeyCode::NumpadMultiply) => '×',
                    (_, KeyCode::NumpadDivide | KeyCode::Slash) => '÷',
                    // Mashing makes one small sum after the other.
                    _ => match (self.calc.sum.is_some(), self.calc.first) {
                        (false, Some(_)) if self.calc.now != "0" => '=',
                        (false, None) if self.calc.now != "0" => '+',
                        _ => char::from_digit(spin as u32 % 5 + 1, 10).unwrap_or('1'),
                    },
                };
                self.act(kit, Button::Calc(key));
            }
            App::Files => {
                if enter || code == KeyCode::Space {
                    self.act(kit, Button::File(self.file));
                } else {
                    self.file = (self.file + 1) % FILES;
                    self.touch(app);
                    let note = self.file + 3;
                    kit.play(Play::Note(note));
                }
            }
            App::Chart => {
                let number = match smash.digit() {
                    Some(0) => 10,
                    Some(d) => d,
                    None => (spin % 10) as u32 + 1,
                };
                self.fill(kit, number);
            }
            App::Terminal => {
                self.typed += 2;
                self.touch(app);
                if enter || self.typed > COMMANDS[self.command % COMMANDS.len()].0.len() {
                    self.act(kit, Button::Command);
                }
            }
            App::Settings => self.act(kit, Button::Wallpaper(self.wallpaper + 1)),
        }
    }
}

const NUMBERS: [&str; 11] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"];

const FILES: usize = 10;

fn file_photo(file: usize) -> usize {
    (file * 5 + 1) % ANIMALS.len()
}

/// The program that a key opens from the empty desktop.
fn app_for_key(smash: &Smash) -> Option<App> {
    let by_letter = smash
        .letter()
        .and_then(|c| APPS.into_iter().find(|a| a.name().starts_with(c)));
    let by_digit = smash
        .digit()
        .filter(|d| (1..=8).contains(d))
        .map(|d| APPS[d as usize - 1]);
    by_letter.or(by_digit)
}

fn function_key(code: KeyCode) -> Option<App> {
    use KeyCode::*;
    [F1, F2, F3, F4, F5, F6, F7, F8]
        .iter()
        .position(|k| *k == code)
        .map(|i| APPS[i])
}

fn press(mut kit: Kit, mut desk: ResMut<Desk>, mut smashes: MessageReader<Smash>) {
    let stage = Stage::new(&kit.view);
    let desk = &mut *desk;
    for smash in smashes.read() {
        if smash.is_stick() {
            continue;
        }
        let pointing = smash.is_pointing();
        kit.play(if pointing { Play::Tick } else { Play::Key });
        if pointing {
            kit.ripple(smash.pos, smash.who.color());
        }

        if let Some(dots) = &mut desk.locked {
            if smash.held {
                continue;
            }
            *dots += 1;
            desk.stale_front = true;
            if *dots >= PASSWORD {
                desk.locked = None;
                desk.stale_back = true;
                kit.play(Play::Chime);
                kit.play(Play::Say("welcome"));
                let colors = [emoji::STAR, emoji::HEART];
                kit.confetti(Vec2::new(0.0, -100.0), 24, &colors);
            } else {
                let note = *dots + 3;
                kit.play(Play::Note(note));
            }
            continue;
        }

        if let Kind::Key { code, .. } = smash.kind {
            key_cap(&mut kit, smash, room(&stage));
            match code {
                KeyCode::SuperLeft | KeyCode::SuperRight if !smash.held => {
                    desk.menu = !desk.menu;
                    desk.stale_front = true;
                    kit.play(Play::Pop);
                    continue;
                }
                KeyCode::Tab if !smash.held && desk.windows.len() > 1 => {
                    let back = desk.windows[0];
                    desk.open(&mut kit, back);
                    continue;
                }
                // Holding it goes to the menu, and leaves the rest open.
                KeyCode::Escape if smash.held => continue,
                KeyCode::Escape if !desk.windows.is_empty() => {
                    let top = desk.windows[desk.windows.len() - 1];
                    desk.close(&mut kit, top);
                    continue;
                }
                _ => {}
            }
            if let Some(app) = function_key(code).filter(|_| !smash.held) {
                desk.open(&mut kit, app);
                continue;
            }
            let Some(app) = desk.focus().filter(|_| !desk.menu) else {
                if !smash.held {
                    let app = app_for_key(smash).unwrap_or(desk.longest_ago());
                    desk.open(&mut kit, app);
                }
                continue;
            };
            let arrow = matches!(
                code,
                KeyCode::ArrowUp | KeyCode::ArrowDown | KeyCode::ArrowLeft | KeyCode::ArrowRight
            );
            if let Some(dir) = smash.dir.filter(|_| arrow) {
                if app == App::Photos {
                    let by = if dir.x + dir.y > 0 { 1 } else { -1 };
                    desk.act(&mut kit, Button::NextPhoto(by));
                } else {
                    slide(desk, &stage, app, dir.as_vec2() * 70.0);
                    desk.touch(app);
                    kit.play(Play::Drum(3));
                }
            } else {
                desk.type_in(&mut kit, app, smash, code);
            }
            let now = kit.time.elapsed_secs();
            let pause = now - desk.last_key;
            if pause > PAUSE {
                desk.keys_in_app = 0;
            }
            if pause > LONG_PAUSE {
                desk.seconds_in_app = 0.0;
            } else {
                desk.seconds_in_app += pause;
            }
            // A key that is held down counts as time, not as more keys.
            desk.last_key = now;
            if !smash.held {
                desk.keys_in_app += 1;
            }
            let (keys, seconds) = if app == App::Notes {
                (KEYS_IN_NOTES, SECONDS_IN_NOTES)
            } else {
                (KEYS_PER_APP, SECONDS_PER_APP)
            };
            desk.invite = desk.keys_in_app * 2 >= keys || desk.seconds_in_app * 1.5 >= seconds;
            if !smash.held && (desk.keys_in_app >= keys || desk.seconds_in_app >= seconds) {
                let next = desk.longest_ago();
                desk.open(&mut kit, next);
            }
            continue;
        }

        // Clicks, controller buttons and the wheel.
        desk.keys_in_app = 0;
        let at = stage.local(smash.pos);
        if smash.kind == Kind::Wheel {
            // Scrolls through whatever is in the window.
            let by = smash.dir.map_or(1, |d| d.y);
            match desk.focus() {
                Some(App::Photos) => desk.act(&mut kit, Button::NextPhoto(by)),
                Some(App::Music) => {
                    let tone = rnd(0.0, TONES as f32 - 1.0) as usize;
                    desk.act(&mut kit, Button::Tone(tone));
                }
                _ => {
                    let next = (desk.wallpaper as i32 + by).rem_euclid(WALLPAPERS.len() as i32);
                    desk.act(&mut kit, Button::Wallpaper(next as usize));
                }
            }
            continue;
        }
        if smash.held {
            // Still holding: this is a drag, not another click.
            kit.play(Play::Drum(3));
            continue;
        }
        if let Some(button) = desk.front.hit(at) {
            match button {
                Button::Start => {
                    desk.menu = !desk.menu;
                    desk.stale_front = true;
                    kit.play(Play::Pop);
                }
                Button::LogOut => {
                    for app in desk.windows.clone() {
                        desk.close(&mut kit, app);
                    }
                    desk.locked = Some(0);
                    desk.tucked = [false; 8];
                    desk.menu = false;
                    desk.stale_front = true;
                    kit.play(Play::Say("bye"));
                }
                // The button of the window in front puts it away.
                Button::Open(app) if !desk.menu && desk.focus() == Some(app) => {
                    desk.close(&mut kit, app);
                    desk.tucked[app.index()] = true;
                }
                Button::Open(app) => desk.open(&mut kit, app),
                _ => kit.play(Play::Note(5)),
            }
            continue;
        }
        if desk.menu {
            desk.menu = false;
            desk.stale_front = true;
        }
        let now = kit.time.elapsed_secs();
        if now - desk.last_click > CLICK_PAUSE {
            (desk.clicks_in_app, desk.clicks_on_desktop) = (0, 0);
        }
        desk.last_click = now;
        let window = desk
            .windows
            .iter()
            .rev()
            .find_map(|a| Some((*a, desk.screens[a.index()].hit(at)?)));
        if let Some((app, button)) = window {
            if desk.focus() != Some(app) {
                desk.open(&mut kit, app);
            }
            let top = desk.places[app.index()].y + app.size().y / 2.0;
            if at.y > top - HEAD {
                desk.grab = Some((smash.who, app));
            }
            match button {
                Button::Shrink => {
                    desk.close(&mut kit, app);
                    desk.tucked[app.index()] = true;
                }
                Button::Close => desk.close(&mut kit, app),
                button => {
                    desk.act(&mut kit, button);
                    let lost = matches!(button, Button::Focus);
                    // Moving windows around is a game of its own.
                    desk.clicks_in_app += match (desk.grab.is_some(), lost) {
                        (true, _) => 0,
                        (_, true) => LOST_CLICK,
                        _ => 1,
                    };
                    desk.invite = desk.clicks_in_app * 2 >= CLICKS_PER_APP;
                    if desk.clicks_in_app >= CLICKS_PER_APP {
                        let next = desk.longest_ago();
                        desk.open(&mut kit, next);
                    }
                }
            }
        } else if let Some(Button::Open(app)) = desk.back.hit(at) {
            desk.open(&mut kit, app);
        } else {
            let note = ((at.x / stage.size.x + 0.5) * 12.0) as usize;
            kit.play(Play::Note(note));
            kit.burst(smash.pos, 6, 350.0, smash.who.color());
            desk.clicks_on_desktop += 1;
            if desk.clicks_on_desktop >= CLICKS_ON_DESKTOP {
                let next = desk.longest_ago();
                desk.open(&mut kit, next);
            }
        }
    }
}

/// Moves a window, but never off the screen.
fn slide(desk: &mut Desk, stage: &Stage, app: App, by: Vec2) {
    let mut area = stage.rect();
    area.cut_bottom(BAR);
    let spare = ((area.size() - app.size()) / 2.0).max(Vec2::ZERO);
    let place = &mut desk.places[app.index()];
    *place = (*place + by).clamp(area.center() - spare, area.center() + spare);
}

/// A held button drags the window along.
fn drag(
    kit: Kit,
    mut desk: ResMut<Desk>,
    pointers: Query<&Pointer>,
    mut places: Query<&mut Transform>,
) {
    let Some((who, app)) = desk.grab else { return };
    let stage = Stage::new(&kit.view);
    let Some(pointer) = pointers.iter().find(|p| p.who == who && p.down) else {
        desk.grab = None;
        return;
    };
    if pointer.delta == Vec2::ZERO || !desk.windows.contains(&app) {
        return;
    }
    slide(&mut desk, &stage, app, stage.local(pointer.delta));
    let place = desk.places[app.index()];
    let screen = &mut desk.screens[app.index()];
    screen.at = place;
    if let Some(mut at) = screen.root().and_then(|root| places.get_mut(root).ok()) {
        let depth = at.translation.z;
        at.translation = stage.world(place).extend(depth);
    }
}

fn pass_time(mut kit: Kit, mut desk: ResMut<Desk>) {
    let dt = kit.dt();
    let minute = Clock::now().minute();
    if desk.minute != minute {
        desk.minute = minute;
        desk.stale_front = true;
    }
    let mut play = None;
    let mut ended = false;
    let (_, _, song) = &SONGS[desk.tune % SONGS.len()];
    if let Some((step, clock)) = &mut desk.song {
        *clock -= dt;
        if *clock <= 0.0 {
            *clock += 0.42;
            play = usize::try_from(song[*step % song.len()]).ok();
            *step += 1;
            ended = *step >= song.len() * 2;
        }
    }
    if ended {
        desk.song = None;
        desk.tune += 1;
        desk.touch(App::Music);
    }
    if let Some(note) = play {
        kit.play(Play::Note(note + 5));
        let middle = note as f32 * (TONES - 1) as f32 / 7.0;
        // The bars around the note jump along.
        for (i, tone) in desk.tones.iter_mut().enumerate() {
            let far = (i as f32 - middle).abs();
            *tone = tone.max(1.0 - far * 0.22);
        }
    }
    for tone in &mut desk.tones {
        *tone += (0.12 - *tone) * ease(3.0, dt);
    }
}

fn grow_bars(
    kit: Kit,
    mut desk: ResMut<Desk>,
    mut tones: Query<(&ToneBar, &mut Sprite), Without<ChartBar>>,
    mut columns: Query<(&ChartBar, &mut Sprite)>,
) {
    for (bar, mut sprite) in &mut tones {
        if let Some(size) = &mut sprite.custom_size {
            size.y = 24.0 + desk.tones[bar.0] * 190.0;
        }
    }
    let desk = &mut *desk;
    for (grown, goal) in desk.grown.iter_mut().zip(desk.chart) {
        *grown += (goal as f32 - *grown) * ease(9.0, kit.dt());
    }
    for (bar, mut sprite) in &mut columns {
        if let Some(size) = &mut sprite.custom_size {
            size.y = desk.grown[bar.column] * bar.unit;
        }
    }
}

fn paint(mut kit: Kit, mut desk: ResMut<Desk>) {
    let stage = Stage::new(&kit.view);
    let desk = &mut *desk;
    if kit.view.is_changed() {
        (desk.stale_back, desk.stale_front) = (true, true);
        desk.stack();
        // A smaller screen must not leave windows outside.
        for app in desk.windows.clone() {
            slide(desk, &stage, app, Vec2::ZERO);
        }
    }
    let kit = &mut kit;

    if std::mem::take(&mut desk.stale_back) {
        let paper = desk.wallpaper;
        desk.back.paint(kit, Scene::Computer, 0.0, |b| {
            paint_wallpaper(b, stage.rect(), paper);
            let mut icons = stage.rect();
            icons.cut_bottom(BAR);
            let icons = icons.cut_left(340.0);
            for (i, app) in APPS.into_iter().enumerate() {
                let cell = icons.cell(i, 2, 4);
                let at = cell.center();
                b.emoji(at + Vec2::Y * 22.0, 112.0, app.icon());
                let label = at - Vec2::Y * 66.0;
                let shade = Rect::from_center_size(label, Vec2::new(148.0, 38.0));
                b.panel(shade, 12.0, Color::srgba(0.0, 0.0, 0.0, 0.38));
                b.text(label, Anchor::CENTER, 25.0, WHITE, app.name());
                b.hit(cell, Button::Open(app));
            }
        });
    }

    for (order, app) in desk.windows.clone().into_iter().enumerate() {
        if !std::mem::take(&mut desk.stale[app.index()]) {
            continue;
        }
        let mut screen = std::mem::take(&mut desk.screens[app.index()]);
        screen.at = desk.places[app.index()];
        let front = order + 1 == desk.windows.len();
        screen.paint(kit, Scene::Computer, 4.0 + order as f32 * 3.0, |b| {
            let area = paint_window(b, app, front);
            paint_app(b, desk, app, area);
        });
        desk.screens[app.index()] = screen;
    }

    if std::mem::take(&mut desk.stale_front) {
        let (locked, menu, paper) = (desk.locked, desk.menu, desk.wallpaper);
        let (windows, tucked) = (desk.windows.clone(), desk.tucked);
        desk.front
            .paint(kit, Scene::Computer, 22.0, |b| match locked {
                Some(dots) => paint_lock(b, &stage, dots, paper),
                None => paint_bar(b, &stage, &windows, tucked, menu),
            });
    }
}

fn paint_wallpaper(b: &mut Brush<Button>, area: Rect, index: usize) {
    let ([top, bottom, hill, near], picture) = WALLPAPERS[index % WALLPAPERS.len()];
    let (size, middle) = (area.size(), area.center());
    b.put(middle, Sprite::from_color(bottom, size));
    let fade = b.art.fade(size, top);
    b.put(middle, fade);
    // Small copies in "Settings" show the same scene without its hills
    // sticking out of the picture.
    let small = size.y < 500.0;
    let k = size.y / 1080.0;
    b.emoji(
        middle + Vec2::new(size.x * 0.30, size.y * 0.27),
        190.0 * k,
        picture,
    );
    if small {
        let mut ground = area;
        b.panel(ground.cut_bottom(size.y * 0.34), 0.0, hill);
        let mut ground = area;
        b.panel(ground.cut_bottom(size.y * 0.16), 0.0, near);
        return;
    }
    for (x, y, wide, color) in [
        (0.28, -1.19, 2300.0, hill),
        (-0.40, -1.32, 2400.0, near),
        (0.62, -1.46, 2500.0, near),
    ] {
        b.disc(Vec2::new(x * size.x, y * 1080.0), wide, color);
    }
}

/// The frame of a window. Returns the space inside. The window's middle is 0.
fn paint_window(b: &mut Brush<Button>, app: App, front: bool) -> Rect {
    let mut area = Rect::from_center_size(Vec2::ZERO, app.size());
    b.shadow(area);
    let bar = if front {
        Color::srgb(0.90, 0.92, 0.95)
    } else {
        Color::srgb(0.78, 0.80, 0.84)
    };
    b.panel(area, 20.0, bar);
    b.hit(area, Button::Focus);
    let head = area.cut_top(HEAD);
    b.emoji(
        Vec2::new(head.min.x + 42.0, head.center().y),
        42.0,
        app.icon(),
    );
    b.text(
        Vec2::new(head.min.x + 74.0, head.center().y),
        Anchor::CENTER_LEFT,
        30.0,
        DARK,
        app.name(),
    );
    let close = Vec2::new(head.max.x - 42.0, head.center().y);
    let shrink = close - Vec2::X * 62.0;
    for (at, color, sign, action) in [
        (close, RED, "✕", Button::Close),
        (shrink, GREY, "−", Button::Shrink),
    ] {
        b.disc(at, 46.0, color);
        b.code(at - Vec2::X * 9.0, 30.0, &[(sign.into(), WHITE)]);
        b.hit(Rect::from_center_size(at, Vec2::splat(60.0)), action);
    }
    Rect::from_corners(
        area.min + Vec2::splat(10.0),
        area.max - Vec2::new(10.0, 0.0),
    )
}

fn paint_app(b: &mut Brush<Button>, desk: &Desk, app: App, mut area: Rect) {
    let page = Color::srgb(0.99, 0.99, 1.0);
    match app {
        App::Photos => {
            let strip = area.cut_bottom(118.0);
            let sky = PALETTE[desk.photo % PALETTE.len()];
            b.panel(area, 0.0, sky.lighter(0.2));
            let mut ground = area;
            b.panel(
                ground.cut_bottom(area.height() * 0.3),
                0.0,
                Color::srgb(0.46, 0.78, 0.44),
            );
            b.hit(area, Button::NextPhoto(1));
            let (picture, name) = ANIMALS[desk.photo];
            b.emoji(area.center() + Vec2::Y * 24.0, 350.0, picture);
            b.text(
                Vec2::new(area.center().x, area.min.y + 40.0),
                Anchor::CENTER,
                46.0,
                WHITE,
                title_case(name),
            );
            for (x, sign, by) in [(-1.0, "<", -1), (1.0, ">", 1)] {
                let at = area.center() + Vec2::X * x * (area.width() / 2.0 - 56.0);
                b.disc(at, 76.0, Color::srgba(0.0, 0.0, 0.0, 0.35));
                b.code(at - Vec2::X * 14.0, 46.0, &[(sign.into(), WHITE)]);
                b.hit(
                    Rect::from_center_size(at, Vec2::splat(110.0)),
                    Button::NextPhoto(by),
                );
            }
            b.panel(strip, 0.0, DARK);
            for i in 0..7 {
                let index = (desk.photo + ANIMALS.len() + i - 3) % ANIMALS.len();
                let cell = strip.cell(i, 7, 1);
                let tile = Rect::from_center_size(cell.center(), Vec2::splat(98.0));
                let color = if i == 3 { WHITE } else { GREY };
                b.panel(tile, 12.0, color);
                b.emoji(tile.center(), 76.0, ANIMALS[index].0);
                b.hit(cell, Button::Photo(index));
            }
        }
        App::Music => {
            b.panel(area, 0.0, Color::srgb(0.16, 0.12, 0.28));
            let mut top = area.cut_top(150.0);
            let cover = top.cut_left(150.0);
            let cover = Rect::from_center_size(cover.center(), Vec2::splat(120.0));
            b.panel(cover, 18.0, PALETTE[7]);
            let (title, picture, _) = SONGS[desk.tune % SONGS.len()];
            b.emoji(cover.center(), 92.0, picture);
            let x = top.min.x + 6.0;
            b.text(
                Vec2::new(x, top.center().y + 22.0),
                Anchor::CENTER_LEFT,
                34.0,
                WHITE,
                title,
            );
            b.text(
                Vec2::new(x, top.center().y - 22.0),
                Anchor::CENTER_LEFT,
                26.0,
                Color::srgb(0.72, 0.68, 0.86),
                "The Farm Band",
            );
            let play = Vec2::new(top.max.x - 70.0, top.center().y);
            b.disc(play, 96.0, GREEN);
            if desk.song.is_some() {
                for side in [-1.0, 1.0] {
                    b.put(
                        play + Vec2::X * side * 13.0,
                        Sprite::from_color(WHITE, Vec2::new(13.0, 42.0)),
                    );
                }
            } else {
                b.code(play - Vec2::X * 12.0, 46.0, &[("▶".into(), WHITE)]);
            }
            b.hit(
                Rect::from_center_size(play, Vec2::splat(120.0)),
                Button::PlaySong,
            );
            for i in 0..TONES {
                let cell = area.cell(i, TONES, 1);
                let color = PALETTE[i % PALETTE.len()];
                let foot = Vec2::new(cell.center().x, cell.min.y + 96.0);
                b.put(
                    foot,
                    (
                        ToneBar(i),
                        Sprite::from_color(color, Vec2::new(48.0, 24.0)),
                        Anchor::BOTTOM_CENTER,
                    ),
                );
                let key = Rect::from_center_size(
                    Vec2::new(cell.center().x, cell.min.y + 48.0),
                    Vec2::new(58.0, 70.0),
                );
                b.panel(key, 12.0, color);
                b.hit(cell, Button::Tone(i));
            }
        }
        App::Notes => {
            b.panel(area, 0.0, Color::srgb(1.0, 0.98, 0.88));
            b.hit(area, Button::Sticker);
            let row = area.height() / NOTE_ROWS as f32;
            for i in 1..NOTE_ROWS {
                let y = area.max.y - i as f32 * row;
                b.put(
                    Vec2::new(area.center().x, y),
                    Sprite::from_color(Color::srgb(0.86, 0.88, 0.94), Vec2::new(area.width(), 3.0)),
                );
            }
            for (i, glyph) in desk.notes.iter().enumerate() {
                let at = area.cell(i, NOTE_COLUMNS, NOTE_ROWS).center();
                match glyph {
                    Glyph::Sign(c) => {
                        b.code(
                            at - Vec2::X * 27.0,
                            90.0,
                            &[(c.to_string(), INK[i % INK.len()])],
                        );
                    }
                    Glyph::Picture(picture) => {
                        b.emoji(at, 70.0, *picture);
                    }
                    Glyph::Gap => {}
                }
            }
            let at = area.cell(desk.notes.len(), NOTE_COLUMNS, NOTE_ROWS);
            b.put(
                Vec2::new(at.min.x + 10.0, at.center().y),
                Sprite::from_color(DARK, Vec2::new(6.0, 80.0)),
            )
            .insert(Caret);
            if desk.notes.is_empty() {
                b.text(
                    Vec2::new(at.min.x + 30.0, at.center().y),
                    Anchor::CENTER_LEFT,
                    40.0,
                    Color::srgb(0.72, 0.72, 0.72),
                    "Write something...",
                );
            }
        }
        App::Calculator => {
            b.panel(area, 0.0, DARK);
            let screen = area.cut_top(216.0);
            let screen = Rect::from_center_size(screen.center(), screen.size() - Vec2::splat(24.0));
            b.panel(screen, 14.0, Color::srgb(0.84, 0.94, 0.86));
            let right = screen.max.x - 22.0;
            b.text(
                Vec2::new(right, screen.max.y - 30.0),
                Anchor::CENTER_RIGHT,
                32.0,
                GREY,
                desk.calc.top_line(),
            );
            b.text(
                Vec2::new(right, screen.max.y - 88.0),
                Anchor::CENTER_RIGHT,
                84.0,
                DARK,
                desk.calc.now.clone(),
            );
            // As many apples as the number says.
            let count: u32 = desk.calc.now.parse().unwrap_or(0);
            if count <= 10 {
                for i in 0..count {
                    let at = Vec2::new(screen.min.x + 34.0 + i as f32 * 44.0, screen.min.y + 30.0);
                    b.emoji(at, 42.0, emoji::APPLE);
                }
            }
            for (i, key) in CALC_KEYS.into_iter().enumerate() {
                let cell = area.cell(i, 4, 4);
                let tile = Rect::from_center_size(cell.center(), cell.size() - Vec2::splat(12.0));
                let color = match key {
                    '0'..='9' => Color::srgb(0.32, 0.36, 0.46),
                    '=' => GREEN,
                    'C' => RED,
                    _ => PALETTE[1],
                };
                b.panel(tile, 18.0, color);
                let name = if key == '-' { '−' } else { key };
                b.code(
                    tile.center() - Vec2::X * 54.0 * MONO / 2.0,
                    54.0,
                    &[(name.to_string(), WHITE)],
                );
                b.hit(cell, Button::Calc(key));
            }
        }
        App::Files => {
            let side = area.cut_left(190.0);
            b.panel(side, 0.0, Color::srgb(0.93, 0.94, 0.97));
            for (i, app) in [App::Notes, App::Photos, App::Music, App::Chart]
                .into_iter()
                .enumerate()
            {
                let y = side.max.y - 44.0 - i as f32 * 66.0;
                if i == 1 {
                    let row = Vec2::new(174.0, 56.0);
                    b.panel(
                        Rect::from_center_size(Vec2::new(side.center().x, y), row),
                        12.0,
                        Color::srgb(0.80, 0.87, 0.99),
                    );
                }
                b.emoji(Vec2::new(side.min.x + 36.0, y), 38.0, app.icon());
                b.text(
                    Vec2::new(side.min.x + 66.0, y),
                    Anchor::CENTER_LEFT,
                    25.0,
                    DARK,
                    app.name(),
                );
                let row =
                    Rect::from_center_size(Vec2::new(side.center().x, y), Vec2::new(190.0, 66.0));
                b.hit(row, Button::Open(app));
            }
            b.panel(area, 0.0, page);
            for i in 0..FILES {
                let cell = area.cell(i, 5, 2);
                let tile = Rect::from_center_size(cell.center(), cell.size() - Vec2::splat(12.0));
                if i == desk.file {
                    b.panel(tile, 14.0, Color::srgb(0.80, 0.87, 0.99));
                }
                let (picture, name) = ANIMALS[file_photo(i)];
                b.emoji(tile.center() + Vec2::Y * 22.0, 96.0, picture);
                b.text(
                    tile.center() - Vec2::Y * 62.0,
                    Anchor::CENTER,
                    19.0,
                    DARK,
                    format!("{name}.png"),
                );
                b.hit(cell, Button::File(i));
            }
        }
        App::Chart => {
            b.panel(area, 0.0, page);
            let line = Color::srgb(0.82, 0.85, 0.90);
            let letters = area.cut_top(46.0);
            let numbers = area.cut_top(64.0);
            let pictures = area.cut_bottom(84.0);
            b.panel(letters, 0.0, Color::srgb(0.90, 0.94, 0.91));
            for i in 1..=5 {
                let y = area.min.y + area.height() * i as f32 / 5.5;
                b.put(
                    Vec2::new(area.center().x, y),
                    Sprite::from_color(line, Vec2::new(area.width(), 2.0)),
                );
            }
            for i in 0..desk.chart.len() {
                let color = PALETTE[i % PALETTE.len()];
                let cell = numbers.cell(i, 8, 1);
                let tall = Rect::new(cell.min.x, pictures.min.y, cell.max.x, letters.max.y);
                b.hit(tall, Button::Column(i));
                b.put(
                    Vec2::new(cell.max.x, letters.max.y - 55.0),
                    Sprite::from_color(line, Vec2::new(2.0, 110.0)),
                );
                let letter = char::from(b'A' + i as u8).to_string();
                let x = cell.center().x;
                b.text(
                    Vec2::new(x, letters.center().y),
                    Anchor::CENTER,
                    24.0,
                    GREY,
                    letter,
                );
                if i == desk.column {
                    b.panel(cell, 0.0, GREEN);
                    let inside = Rect::from_center_size(cell.center(), cell.size() - 8.0);
                    b.panel(inside, 0.0, WHITE);
                }
                b.text(
                    cell.center(),
                    Anchor::CENTER,
                    40.0,
                    DARK,
                    desk.chart[i].to_string(),
                );
                let unit = area.height() / 11.0;
                let height = desk.grown[i] * unit;
                b.put(
                    Vec2::new(x, area.min.y),
                    (
                        ChartBar { column: i, unit },
                        Sprite::from_color(color, Vec2::new(cell.width() * 0.66, height)),
                        Anchor::BOTTOM_CENTER,
                    ),
                );
                b.emoji(
                    Vec2::new(x, pictures.center().y),
                    62.0,
                    TREATS[i % TREATS.len()],
                );
            }
            b.put(
                Vec2::new(area.center().x, area.min.y),
                Sprite::from_color(GREY, Vec2::new(area.width(), 4.0)),
            );
        }
        App::Terminal => {
            b.panel(area, 0.0, Color::srgb(0.07, 0.08, 0.11));
            b.hit(area, Button::Command);
            let spot = |i: usize| Vec2::new(area.min.x + 26.0, area.max.y - 32.0 - i as f32 * 42.0);
            for (i, (text, color)) in desk.log.iter().enumerate() {
                b.code(spot(i), 29.0, &[(text.clone(), *color)]);
            }
            let command = COMMANDS[desk.command % COMMANDS.len()].0;
            let typed = &command[..desk.typed.min(command.len())];
            let at = spot(desk.log.len());
            b.code(
                at,
                29.0,
                &[("$ ".into(), PALETTE[3]), (typed.into(), WHITE)],
            );
            let x = at.x + (2 + typed.len()) as f32 * 29.0 * MONO + 10.0;
            b.put(
                Vec2::new(x, at.y),
                Sprite::from_color(WHITE, Vec2::new(16.0, 34.0)),
            )
            .insert(Caret);
        }
        App::Settings => {
            b.panel(area, 0.0, page);
            let head = area.cut_top(70.0);
            b.text(
                Vec2::new(head.min.x + 28.0, head.center().y),
                Anchor::CENTER_LEFT,
                32.0,
                DARK,
                "Choose a background",
            );
            for i in 0..WALLPAPERS.len() {
                let cell = area.cell(i, 2, 2);
                let frame = Rect::from_center_size(cell.center(), cell.size() - Vec2::splat(22.0));
                let chosen = i == desk.wallpaper;
                b.panel(frame, 0.0, if chosen { BLUE } else { GREY });
                let edge = if chosen { 14.0 } else { 4.0 };
                let picture =
                    Rect::from_center_size(frame.center(), frame.size() - Vec2::splat(edge));
                paint_wallpaper(b, picture, i);
                b.hit(cell, Button::Wallpaper(i));
            }
        }
    }
}

fn paint_bar(b: &mut Brush<Button>, stage: &Stage, windows: &[App], tucked: [bool; 8], menu: bool) {
    let mut all = stage.rect();
    let bar = all.cut_bottom(BAR);
    b.panel(bar, 0.0, Color::srgba(0.08, 0.10, 0.16, 0.94));
    b.hit(bar, Button::Desktop);

    // Our own start button: four coloured tiles.
    let mut rest = bar;
    let start = rest.cut_left(130.0);
    if menu {
        let spot = Rect::from_center_size(start.center(), Vec2::new(104.0, 78.0));
        b.panel(spot, 16.0, Color::srgba(1.0, 1.0, 1.0, 0.2));
    }
    for (i, color) in [0, 2, 5, 3].into_iter().enumerate() {
        let off = Vec2::new((i % 2) as f32 - 0.5, 0.5 - (i / 2) as f32) * 30.0;
        let tile = Rect::from_center_size(start.center() + off, Vec2::splat(26.0));
        b.panel(tile, 7.0, PALETTE[color]);
    }
    b.hit(start, Button::Start);

    let wide = 96.0;
    for (i, app) in APPS.into_iter().enumerate() {
        let x = (i as f32 - (APPS.len() as f32 - 1.0) / 2.0) * wide;
        let at = Vec2::new(x, bar.center().y);
        let spot = Rect::from_center_size(at, Vec2::new(wide, BAR));
        if windows.last() == Some(&app) {
            let light = Rect::from_center_size(at, Vec2::splat(82.0));
            b.panel(light, 16.0, Color::srgba(1.0, 1.0, 1.0, 0.18));
        }
        let home = at + Vec2::Y * 3.0;
        b.emoji(home, 62.0, app.icon())
            .insert(DockIcon(app, home.y));
        if windows.contains(&app) {
            let dot = Rect::from_center_size(at - Vec2::Y * 38.0, Vec2::new(30.0, 6.0));
            b.panel(dot, 3.0, PALETTE[5]);
        } else if tucked[i] {
            let dot = Rect::from_center_size(at - Vec2::Y * 38.0, Vec2::new(12.0, 6.0));
            b.panel(dot, 3.0, GREY);
        }
        b.hit(spot, Button::Open(app));
    }

    let now = Clock::now();
    let right = bar.max.x - 30.0;
    b.text(
        Vec2::new(right, bar.center().y + 16.0),
        Anchor::CENTER_RIGHT,
        32.0,
        WHITE,
        now.format("%H:%M").to_string(),
    );
    b.text(
        Vec2::new(right, bar.center().y - 20.0),
        Anchor::CENTER_RIGHT,
        21.0,
        Color::srgb(0.76, 0.80, 0.88),
        format!("{} {}", now.day(), now.format("%B")),
    );

    if menu {
        let size = Vec2::new(620.0, 620.0);
        let min = Vec2::new(bar.min.x + 20.0, bar.max.y + 18.0);
        let mut area = Rect::from_corners(min, min + size);
        b.shadow(area);
        b.panel(area, 26.0, Color::srgb(0.14, 0.16, 0.24));
        b.hit(area, Button::Desktop);
        let foot = area.cut_bottom(92.0);
        b.emoji(
            Vec2::new(foot.min.x + 60.0, foot.center().y),
            62.0,
            emoji::CHILD,
        );
        b.text(
            Vec2::new(foot.min.x + 106.0, foot.center().y),
            Anchor::CENTER_LEFT,
            30.0,
            WHITE,
            "Me",
        );
        let off = Rect::from_center_size(
            Vec2::new(foot.max.x - 116.0, foot.center().y),
            Vec2::new(180.0, 60.0),
        );
        b.button(off, RED, "Log out", 28.0, Button::LogOut);
        for (i, app) in APPS.into_iter().enumerate() {
            let cell = area.cell(i, 3, 3);
            b.emoji(cell.center() + Vec2::Y * 18.0, 92.0, app.icon());
            b.text(
                cell.center() - Vec2::Y * 52.0,
                Anchor::CENTER,
                26.0,
                WHITE,
                app.name(),
            );
            b.hit(cell, Button::Open(app));
        }
    }
}

fn paint_lock(b: &mut Brush<Button>, stage: &Stage, dots: usize, paper: usize) {
    paint_wallpaper(b, stage.rect(), paper);
    b.put(
        Vec2::ZERO,
        Sprite::from_color(Color::srgba(0.02, 0.04, 0.12, 0.42), stage.size),
    );
    let now = Clock::now();
    b.text(
        Vec2::new(0.0, 350.0),
        Anchor::CENTER,
        170.0,
        WHITE,
        now.format("%H:%M").to_string(),
    );
    b.text(
        Vec2::new(0.0, 236.0),
        Anchor::CENTER,
        42.0,
        WHITE,
        format!("{} {} {}", now.format("%A"), now.day(), now.format("%B")),
    );
    b.disc(Vec2::new(0.0, 40.0), 230.0, Color::srgb(0.90, 0.94, 1.0));
    b.emoji(Vec2::new(0.0, 40.0), 190.0, emoji::CHILD);
    let field = Rect::from_center_size(Vec2::new(0.0, -170.0), Vec2::new(520.0, 92.0));
    b.panel(field, 24.0, WHITE);
    b.emoji(
        Vec2::new(field.min.x + 52.0, field.center().y),
        52.0,
        emoji::LOCK,
    );
    for i in 0..PASSWORD {
        let at = Vec2::new(-130.0 + i as f32 * 74.0, field.center().y);
        let (size, color) = if i < dots {
            (42.0, DARK)
        } else {
            (16.0, Color::srgb(0.78, 0.80, 0.86))
        };
        b.disc(at, size, color);
    }
    b.text(
        Vec2::new(0.0, -262.0),
        Anchor::CENTER,
        34.0,
        WHITE,
        "Type your password: any keys will do!",
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn work_out(keys: &str) -> String {
        let mut calc = Calc::default();
        keys.chars().for_each(|key| calc.press(key));
        calc.now
    }

    #[test]
    fn the_calculator_can_count() {
        assert_eq!(work_out("2+3="), "5");
        assert_eq!(work_out("12-4="), "8");
        assert_eq!(work_out("6×7="), "42");
        assert_eq!(work_out("2+3+4="), "9");
        assert_eq!(work_out("9÷0="), "Oops!");
        assert_eq!(work_out("2+3=7"), "7");
        assert_eq!(work_out("5C"), "0");
        assert_eq!(work_out("7÷2="), "3.5");
        assert_eq!(work_out("1÷3="), "0.33");
        assert_eq!(work_out("3-3="), "0");
        assert_eq!(work_out("999×999×999="), "Lots!");
        assert_eq!(work_out("9÷0=5+1="), "6");
    }

    #[test]
    fn long_mashing_never_breaks_the_calculator() {
        let mut calc = Calc::default();
        for i in 0..2000 {
            calc.press(CALC_KEYS[i * 7 % 16]);
            calc.press(CALC_KEYS[i * 5 % 16]);
            assert!(calc.now.len() <= 7);
        }
    }

    #[test]
    fn every_program_can_be_opened_with_its_number() {
        for (i, app) in APPS.into_iter().enumerate() {
            assert_eq!(app.index(), i);
        }
    }
}
