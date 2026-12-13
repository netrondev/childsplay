//! A chat app. What a child types is really sent, and the friend on the other
//! side answers with something that starts with the same letter.

use super::{
    TREATS,
    letters::LETTERS,
    work::{
        BLUE, Brush, Caret, Cut, DARK, GREEN, GREY, Hover, MONO, RED, Screen, Stage, WHITE, hover,
        key_cap, read_aloud,
    },
};
use crate::{
    Scene,
    art::{ease, pick, rnd},
    emoji::{self, Emoji},
    fx::Kit,
    input::{Kind, Smash},
    sound::Play,
};
use bevy::{prelude::*, sprite::Anchor};

struct Friend {
    name: &'static str,
    picture: Emoji,
    /// Their recording, and how it is written.
    voice: &'static str,
    word: &'static str,
    hello: &'static str,
    /// What they write by themselves.
    news: [(&'static str, Emoji); 6],
}

const FRIENDS: [Friend; 6] = [
    Friend {
        name: "Cat",
        picture: emoji::CAT,
        voice: "cat",
        word: "Meow!",
        hello: "Want to play?",
        news: [
            ("I chased a bee", emoji::BEE),
            ("I lost my ball", emoji::BALL),
            ("Fish for lunch!", emoji::FISH),
            ("I sat in a box", emoji::BOX),
            ("The sun is warm", emoji::SUN),
            ("I see a bird", emoji::DUCK),
        ],
    },
    Friend {
        name: "Cow",
        picture: emoji::COW,
        voice: "cow",
        word: "Moo!",
        hello: "The grass is yummy",
        news: [
            ("Flowers for you", emoji::FLOWER),
            ("It is sunny here", emoji::SUN),
            ("I like cocoa", emoji::COFFEE),
            ("A bee said hello", emoji::BEE),
            ("I can dance", emoji::NOTES),
            ("Look, clouds!", emoji::CLOUD),
        ],
    },
    Friend {
        name: "Dog",
        picture: emoji::DOG,
        voice: "dog",
        word: "Woof!",
        hello: "I found a ball!",
        news: [
            ("I ran to the tree", emoji::TREE),
            ("I rode in a car", emoji::CAR),
            ("You are a star!", emoji::STAR),
            ("I got a present", emoji::GIFT),
            ("It is raining!", emoji::UMBRELLA),
            ("I chased a snail", emoji::SNAIL),
        ],
    },
    Friend {
        name: "Lion",
        picture: emoji::LION,
        voice: "lion",
        word: "Roar!",
        hello: "I had a nap",
        news: [
            ("I am the king!", emoji::CROWN),
            ("Pizza time!", emoji::PIZZA),
            ("Let's all sing", emoji::NOTE),
            ("I found a flower", emoji::SUNFLOWER),
            ("Behind the tree!", emoji::TREE),
            ("I play the drum", emoji::DRUM),
        ],
    },
    Friend {
        name: "Owl",
        picture: emoji::OWL,
        voice: "owl",
        word: "Hoo hoo!",
        hello: "Look at the moon",
        news: [
            ("I can see a star", emoji::STAR),
            ("I know my A B C", emoji::ABC),
            ("Good night!", emoji::MOON),
            ("I flew very high", emoji::PLANE),
            ("I sat on a cloud", emoji::CLOUD),
            ("I know a song", emoji::NOTE),
        ],
    },
    Friend {
        name: "Pig",
        picture: emoji::PIG,
        voice: "pig",
        word: "Oink!",
        hello: "Mud is the best",
        news: [
            ("Take an umbrella", emoji::UMBRELLA),
            ("Who ate my cake?", emoji::CAKE),
            ("A cookie for you", emoji::COOKIE),
            ("I am so clean now", emoji::BUBBLES),
            ("Apples for tea", emoji::APPLE),
            ("I won a prize", emoji::TROPHY),
        ],
    },
];

const STICKERS: [Emoji; 8] = [
    emoji::SMILE,
    emoji::LOVE,
    emoji::LAUGH,
    emoji::THUMBS_UP,
    emoji::PARTY,
    emoji::ROCKET,
    emoji::CUPCAKE,
    emoji::RAINBOW,
];

/// What friends say to a sticker, with a picture of their own.
const REPLIES: [(Emoji, &str, Emoji, Play); 9] = [
    (
        emoji::HEART,
        "I love you!",
        emoji::LOVE,
        Play::Say("love_you"),
    ),
    (emoji::SMILE, "Ha ha ha!", emoji::LAUGH, Play::Say("ha_ha")),
    (
        emoji::LOVE,
        "I love you!",
        emoji::HEART,
        Play::Say("love_you"),
    ),
    (emoji::LAUGH, "Hee hee!", emoji::SMILE, Play::Giggle),
    (
        emoji::THUMBS_UP,
        "Well done!",
        emoji::CLAP,
        Play::Say("well_done"),
    ),
    (emoji::PARTY, "Hooray!", emoji::BALLOON, Play::Say("hooray")),
    (emoji::ROCKET, "Whoosh!", emoji::MOON, Play::Say("whoosh")),
    (emoji::CUPCAKE, "Yum yum!", emoji::COOKIE, Play::Say("yum")),
    (
        emoji::RAINBOW,
        "So pretty!",
        emoji::SUN,
        Play::Say("pretty"),
    ),
];

/// A message sends itself when it is this long.
const LONGEST: usize = 5;
/// Somebody looking for the right keys may be writing their name.
const LONGEST_SLOW: usize = 9;
/// Keys faster than this are mashing.
const FAST_SECONDS: f32 = 0.45;
const KEPT: usize = 8;
/// A child who stops typing gets an answer too: the message sends itself.
const QUIET_SECONDS: f32 = 1.2;
const QUIET_SLOW: f32 = 3.2;
/// How long a friend types before answering.
const ANSWER_SECONDS: f32 = 0.9;
/// With more messages waiting, they hurry.
const HURRY_SECONDS: f32 = 0.6;
const MOST_WAITING: usize = 3;
/// When the three dots appear.
const DOTS_SECONDS: f32 = 0.2;
/// Every so many messages, somebody else writes too.
const NEWS_EVERY: usize = 5;
const ROW: f32 = 138.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Glyph {
    Sign(char),
    Picture(Emoji),
}

#[derive(Clone)]
struct Note {
    mine: bool,
    glyphs: Vec<Glyph>,
    /// What it sounds like. A click plays it again.
    sound: Play,
}

impl Note {
    /// Something a friend writes.
    fn from_friend(text: &str, pictures: Vec<Emoji>, sound: Play) -> Self {
        let space = if pictures.is_empty() { "" } else { " " };
        let signs = text.chars().chain(space.chars()).map(Glyph::Sign);
        Self {
            mine: false,
            glyphs: signs
                .chain(pictures.into_iter().map(Glyph::Picture))
                .collect(),
            sound,
        }
    }

    /// What a child wrote. It sounds like its last letter.
    fn mine(glyphs: Vec<Glyph>) -> Self {
        let last = glyphs.iter().rev().find_map(|g| match g {
            Glyph::Sign(c) => spoken(*c),
            Glyph::Picture(_) => None,
        });
        Self {
            mine: true,
            sound: last.unwrap_or(Play::Giggle),
            glyphs,
        }
    }

    fn text(&self) -> String {
        let signs = self.glyphs.iter().filter_map(|g| match g {
            Glyph::Sign(c) => Some(*c),
            Glyph::Picture(_) => None,
        });
        signs.collect::<String>().trim_end().into()
    }

    fn pictures(&self) -> Vec<Emoji> {
        let pictures = self.glyphs.iter().filter_map(|g| match g {
            Glyph::Picture(p) => Some(*p),
            Glyph::Sign(_) => None,
        });
        pictures.collect()
    }
}

#[derive(Clone, Copy, Debug)]
enum Button {
    Friend(usize),
    Sticker(usize),
    Send,
    /// A message: say it again.
    Again(usize),
    Nothing,
}

#[derive(Resource)]
struct Chat {
    friend: usize,
    notes: [Vec<Note>; 6],
    unread: [usize; 6],
    draft: Vec<Glyph>,
    /// Seconds since something was last typed.
    quiet: f32,
    /// Whether the keys come quickly.
    fast: bool,
    /// What each friend is answering, and for how long.
    answers: [Option<(Option<Glyph>, f32)>; 6],
    /// More messages that they haven't read yet.
    queues: [Vec<Option<Glyph>>; 6],
    /// How often each of them wrote by themselves.
    told: [usize; 6],
    sent: usize,
    /// Somebody who wrote, to be opened in so many seconds.
    visit: Option<(usize, f32)>,
    /// Time to go there: after the next answer, however much is typed.
    moving: bool,
    /// Seconds since the open friend last answered.
    answered: f32,
    /// New messages push the old ones up from this far below.
    slide: f32,
    list: Screen<Button>,
    thread: Screen<Button>,
    writing: Screen<Button>,
    stale_list: bool,
    stale_thread: bool,
    stale_writing: bool,
}

impl Default for Chat {
    fn default() -> Self {
        let hello = |i: usize| {
            vec![Note::from_friend(
                FRIENDS[i].hello,
                Vec::new(),
                read_aloud(FRIENDS[i].hello).unwrap_or(Play::Ding),
            )]
        };
        Self {
            friend: 0,
            notes: std::array::from_fn(hello),
            unread: [0, 1, 0, 2, 0, 1],
            draft: Vec::new(),
            quiet: 0.0,
            fast: false,
            answers: [None; 6],
            queues: default(),
            told: [0; 6],
            sent: 0,
            visit: None,
            moving: false,
            answered: 0.0,
            slide: 0.0,
            list: default(),
            thread: default(),
            writing: default(),
            stale_list: true,
            stale_thread: true,
            stale_writing: true,
        }
    }
}

/// One of the three dots that say somebody is typing.
#[derive(Component)]
struct TypingDot {
    home: f32,
    phase: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Chat>()
        .add_systems(OnEnter(Scene::Messages), |mut chat: ResMut<Chat>| {
            // The messages are still there, only the screen is new.
            let friend = chat.friend;
            chat.open(friend);
        })
        .add_systems(
            Update,
            (press, pass_time, paint, move_things, hover::<Chat>)
                .chain()
                .run_if(in_state(Scene::Messages)),
        );
}

impl Hover for Chat {
    type Button = Button;
    const SCENE: Scene = Scene::Messages;
    fn screens(&self) -> Vec<&Screen<Button>> {
        vec![&self.writing, &self.list, &self.thread]
    }
}

impl Chat {
    fn open(&mut self, friend: usize) {
        self.visit = None;
        self.moving = false;
        self.quiet = 0.0;
        self.friend = friend % FRIENDS.len();
        self.unread[self.friend] = 0;
        self.slide = 0.0;
        self.stale_list = true;
        self.stale_thread = true;
        self.stale_writing = true;
    }

    /// Most children can't read yet.
    fn read_last(&self, kit: &mut Kit) {
        let theirs = self.notes[self.friend].iter().rfind(|n| !n.mine);
        kit.play(theirs.map_or(Play::Pop, |note| note.sound));
    }

    fn add(&mut self, friend: usize, note: Note) {
        let notes = &mut self.notes[friend];
        notes.push(note);
        let extra = notes.len().saturating_sub(KEPT);
        notes.drain(..extra);
        self.stale_list = true;
        if friend == self.friend {
            self.stale_thread = true;
            self.slide = ROW;
        } else {
            self.unread[friend] += 1;
        }
    }

    /// A space goes between words, but not at the start.
    fn can_space(&self) -> bool {
        matches!(self.draft.last(), Some(Glyph::Sign(c)) if *c != ' ')
    }

    /// Stickers in quick succession go into one message, with one answer.
    fn join_stickers(&mut self, friend: usize, more: &[Glyph]) -> bool {
        let stickers = |g: &[Glyph]| g.iter().all(|g| matches!(g, Glyph::Picture(_)));
        let (Some(last), Some((to, _))) =
            (self.notes[friend].last_mut(), &mut self.answers[friend])
        else {
            return false;
        };
        let room = last.glyphs.len() + more.len() <= LONGEST;
        if !last.mine || !room || !stickers(&last.glyphs) || !stickers(more) {
            return false;
        }
        last.glyphs.extend_from_slice(more);
        *to = more.last().copied();
        self.stale_thread = true;
        self.stale_list = true;
        true
    }

    /// Gives a friend something to answer.
    fn ask(&mut self, friend: usize, first: Option<Glyph>) {
        if self.answers[friend].is_none() {
            self.answers[friend] = Some((first, 0.0));
        } else {
            let queue = &mut self.queues[friend];
            queue.push(first);
            let extra = queue.len().saturating_sub(MOST_WAITING);
            queue.drain(..extra);
        }
    }

    fn send(&mut self, kit: &mut Kit) {
        let mut draft = std::mem::take(&mut self.draft);
        draft.pop_if(|last| *last == Glyph::Sign(' '));
        self.stale_writing = true;
        // Letters teach more than stickers, so answer those first. The last one
        // is the key that was just pressed.
        let first = draft
            .iter()
            .rfind(|g| matches!(g, Glyph::Sign(c) if *c != ' '))
            .or(draft.last())
            .copied();
        let friend = self.friend;
        if !self.join_stickers(friend, &draft) {
            self.add(friend, Note::mine(draft));
            // Everything gets an answer, unless it is really too much to read.
            self.ask(friend, first);
        }
        self.sent += 1;
        kit.play(Play::Whoosh);
        // Somebody who never stops typing has to go visiting some time.
        self.moving |= self.visit.is_some_and(|(_, left)| left < -5.0);
        if self.sent.is_multiple_of(NEWS_EVERY) {
            let other = (friend + 1 + self.sent / NEWS_EVERY % (FRIENDS.len() - 1)) % FRIENDS.len();
            if other != friend {
                let who = &FRIENDS[other];
                let (text, picture) = who.news[self.told[other] % who.news.len()];
                self.told[other] += 1;
                let note =
                    Note::from_friend(text, vec![picture], read_aloud(text).unwrap_or(Play::Ding));
                self.add(other, note);
                // Then go and see what they wrote.
                self.visit.get_or_insert((other, ANSWER_SECONDS + 2.0));
            }
        }
    }

    fn write(&mut self, kit: &mut Kit, glyph: Glyph) {
        if !self.draft.is_empty() {
            self.fast = self.quiet < FAST_SECONDS;
        }
        self.draft.push(glyph);
        self.quiet = 0.0;
        self.stale_writing = true;
        let longest = if self.fast { LONGEST } else { LONGEST_SLOW };
        if self.draft.len() >= longest {
            if self.moving {
                // Wait for the answer. This is for the next friend.
                self.draft.remove(0);
            } else {
                self.send(kit);
            }
        }
    }
}

/// The clip with just the name of a letter, or a number.
pub(super) fn named(c: char) -> Option<&'static str> {
    const CLIPS: [&str; 26] = [
        "say_a", "say_b", "say_c", "say_d", "say_e", "say_f", "say_g", "say_h", "say_i", "say_j",
        "say_k", "say_l", "say_m", "say_n", "say_o", "say_p", "say_q", "say_r", "say_s", "say_t",
        "say_u", "say_v", "say_w", "say_x", "say_y", "say_z",
    ];
    if let Some(Play::Say(number)) = spoken(c).filter(|_| c.is_ascii_digit()) {
        return Some(number);
    }
    let i = (c as usize).checked_sub('A' as usize)?;
    CLIPS.get(i).copied()
}

/// The clip for a letter or a digit.
pub(super) fn spoken(c: char) -> Option<Play> {
    const CLIPS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
    if let Some(d) = c.to_digit(10) {
        return Some(Play::Say(CLIPS[d as usize]));
    }
    let (_, clip, _, _) = LETTERS.iter().find(|l| l.0 == c)?;
    Some(Play::Say(clip))
}

/// What a friend says back.
fn answer(friend: &Friend, to: Option<Glyph>, turn: usize) -> Note {
    match to {
        Some(Glyph::Sign(c)) if c.is_ascii_uppercase() => {
            let (letter, clip, word, picture) = LETTERS[(c as u8 - b'A') as usize];
            let text = format!("{letter}... {word}!");
            Note::from_friend(&text, vec![picture], Play::Say(clip))
        }
        Some(Glyph::Sign(c)) if c.is_ascii_digit() => {
            let count = c.to_digit(10).unwrap_or(0) as usize;
            let treats = vec![TREATS[(count + turn) % TREATS.len()]; count];
            let sound = spoken(c).unwrap_or(Play::Giggle);
            Note::from_friend(&format!("{count}!"), treats, sound)
        }
        // Children without a keyboard get letters and numbers as well.
        Some(Glyph::Picture(_)) if turn % 6 == 2 => {
            let letter = pick(&LETTERS).0;
            answer(friend, Some(Glyph::Sign(letter)), turn)
        }
        Some(Glyph::Picture(_)) if turn % 6 == 4 => {
            let count = pick(&['1', '2', '3', '4', '5']);
            answer(friend, Some(Glyph::Sign(count)), turn)
        }
        // Now and then just "Moo!", because that is funny too.
        Some(Glyph::Picture(picture)) if !turn.is_multiple_of(6) => {
            let (_, text, back, sound) = REPLIES
                .iter()
                .find(|r| r.0 == picture)
                .unwrap_or(&REPLIES[0]);
            Note::from_friend(text, vec![*back], *sound)
        }
        _ => Note::from_friend(
            friend.word,
            vec![friend.picture],
            Play::Animal(friend.voice),
        ),
    }
}

fn press(mut kit: Kit, mut chat: ResMut<Chat>, mut smashes: MessageReader<Smash>) {
    let stage = Stage::new(&kit.view);
    for smash in smashes.read() {
        if smash.is_stick() {
            continue;
        }
        if let Kind::Key { code, .. } = smash.kind {
            kit.play(Play::Key);
            // Above the newest messages, beside the answers.
            let mut room = layout(&stage).thread;
            room.cut_bottom(room.height() * 0.4);
            room.cut_left(room.width() * 0.45);
            key_cap(&mut kit, smash, room);
            match code {
                KeyCode::ArrowUp | KeyCode::ArrowDown => {
                    let by = if code == KeyCode::ArrowUp {
                        FRIENDS.len() - 1
                    } else {
                        1
                    };
                    let next = chat.friend + by;
                    chat.open(next);
                    let note = chat.friend + 4;
                    kit.play(Play::Note(note));
                }
                KeyCode::Enter | KeyCode::NumpadEnter if !chat.draft.is_empty() => {
                    chat.send(&mut kit);
                }
                KeyCode::Backspace if !chat.draft.is_empty() => {
                    chat.draft.pop();
                    chat.stale_writing = true;
                }
                _ => {
                    let sign = smash
                        .letter()
                        .or_else(|| smash.digit().and_then(|d| char::from_digit(d, 10)));
                    let glyph = match sign {
                        Some(c) => Glyph::Sign(c),
                        None if code == KeyCode::Space && chat.can_space() => Glyph::Sign(' '),
                        None => Glyph::Picture(pick(&STICKERS)),
                    };
                    if let Some(name) = sign.and_then(named) {
                        kit.play(Play::Mutter(name));
                    }
                    let note = chat.draft.len() + 2;
                    kit.play(Play::Note(note));
                    chat.write(&mut kit, glyph);
                }
            }
            continue;
        }

        kit.play(Play::Tick);
        kit.ripple(smash.pos, smash.who.color());
        let at = stage.local(smash.pos);
        let mut button = [&chat.writing, &chat.list, &chat.thread]
            .into_iter()
            .find_map(|s| s.hit(at))
            .unwrap_or(Button::Nothing);
        if smash.kind == Kind::Wheel {
            let by = smash.dir.map_or(1, |d| -d.y);
            let next = (chat.friend as i32 + by).rem_euclid(FRIENDS.len() as i32);
            button = Button::Friend(next as usize);
        } else if smash.held {
            button = Button::Nothing;
        }
        match button {
            Button::Friend(i) => {
                chat.open(i);
                chat.read_last(&mut kit);
            }
            Button::Sticker(i) => {
                kit.play(Play::Pop);
                // A sticker is sent straight away, as in real chat apps.
                let before = chat.sent;
                chat.write(&mut kit, Glyph::Picture(STICKERS[i]));
                if chat.sent == before {
                    chat.send(&mut kit);
                }
            }
            Button::Send => {
                if chat.draft.is_empty() {
                    chat.write(&mut kit, Glyph::Picture(emoji::HEART));
                }
                chat.send(&mut kit);
            }
            Button::Again(i) => {
                let note = chat.notes[chat.friend].get(i);
                if let Some(note) = note {
                    kit.confetti(smash.pos, 6, &note.pictures());
                    kit.play(note.sound);
                }
            }
            // Anywhere else sends a sticker too.
            Button::Nothing if !smash.held => {
                let picture = pick(&STICKERS);
                kit.play(Play::Pop);
                kit.burst(smash.pos, 6, 350.0, smash.who.color());
                chat.write(&mut kit, Glyph::Picture(picture));
                if !chat.draft.is_empty() {
                    chat.send(&mut kit);
                }
            }
            Button::Nothing => {
                let note = rnd(3.0, 10.0) as usize;
                kit.play(Play::Note(note));
                let picture = kit.art.emoji(pick(&STICKERS), 90.0);
                let up = crate::fx::Particle::new(Vec2::new(rnd(-60.0, 60.0), 320.0), 1.2);
                kit.particle_with(smash.pos, 36.0, picture, up);
            }
        }
    }
}

fn pass_time(mut kit: Kit, mut chat: ResMut<Chat>) {
    let dt = kit.dt();
    let chat = &mut *chat;
    chat.quiet += dt;
    chat.answered += dt;
    let patience = if chat.fast { QUIET_SECONDS } else { QUIET_SLOW };
    if !chat.draft.is_empty() && !chat.moving && chat.quiet >= patience {
        chat.send(&mut kit);
    }
    let read = chat.answers[chat.friend].is_none() && chat.answered > 1.5;
    let resting = chat.draft.is_empty() && chat.quiet > 1.0;
    if let Some((friend, left)) = &mut chat.visit {
        *left -= dt;
        let friend = *friend;
        // Never in the middle of a message, or before its answer.
        if (*left <= 0.0 && read && (resting || chat.moving)) || *left < -20.0 {
            chat.open(friend);
            chat.read_last(&mut kit);
        }
    }
    for (friend, who) in FRIENDS.iter().enumerate() {
        let Some((to, age)) = &mut chat.answers[friend] else {
            continue;
        };
        let before = *age;
        *age += dt;
        let (to, now) = (*to, *age);
        if before < DOTS_SECONDS && now >= DOTS_SECONDS && friend == chat.friend {
            // The three dots appear, and push the rest up.
            chat.stale_thread = true;
            chat.slide += ROW;
        }
        let wait = if chat.queues[friend].is_empty() {
            ANSWER_SECONDS
        } else {
            HURRY_SECONDS
        };
        if now >= wait {
            let note = answer(who, to, chat.sent);
            let sound = note.sound;
            chat.answers[friend] = None;
            if !chat.queues[friend].is_empty() {
                let next = chat.queues[friend].remove(0);
                chat.answers[friend] = Some((next, 0.0));
            }
            if friend == chat.friend {
                chat.answered = 0.0;
            }
            // The answer takes the place of the dots, so nothing has to move.
            let slide = chat.slide;
            chat.add(friend, note);
            chat.slide = slide;
            kit.play(Play::Ding);
            kit.play(sound);
        }
    }
}

struct Layout {
    list: Rect,
    head: Rect,
    thread: Rect,
    writing: Rect,
}

fn layout(stage: &Stage) -> Layout {
    let mut rest = stage.rect();
    let list = rest.cut_left(430.0);
    let head = rest.cut_top(112.0);
    let writing = rest.cut_bottom(232.0);
    Layout {
        list,
        head,
        thread: rest,
        writing,
    }
}

const PAPER: Color = Color::srgb(0.91, 0.94, 0.97);

fn paint(mut kit: Kit, mut chat: ResMut<Chat>) {
    let stage = Stage::new(&kit.view);
    let panes = layout(&stage);
    let chat = &mut *chat;
    if kit.view.is_changed() {
        (chat.stale_list, chat.stale_thread, chat.stale_writing) = (true, true, true);
    }
    let kit = &mut kit;
    if std::mem::take(&mut chat.stale_thread) {
        let notes = &chat.notes[chat.friend];
        let friend = &FRIENDS[chat.friend];
        let typing = chat.answers[chat.friend].is_some_and(|(_, age)| age >= DOTS_SECONDS);
        chat.thread.paint(kit, Scene::Messages, 1.0, |b| {
            // Much taller than the screen, because it slides.
            let area = panes.thread;
            let paper = Rect::from_center_size(area.center(), Vec2::new(area.width(), 2400.0));
            b.panel(paper, 0.0, PAPER);
            b.hit(area, Button::Nothing);
            let mut y = area.min.y + ROW / 2.0 + 6.0;
            if typing {
                let bubble = Rect::from_corners(
                    Vec2::new(area.min.x + 130.0, y - 48.0),
                    Vec2::new(area.min.x + 320.0, y + 48.0),
                );
                b.emoji(Vec2::new(area.min.x + 76.0, y), 84.0, friend.picture);
                b.panel(bubble, 40.0, WHITE);
                for i in 0..3 {
                    let at = bubble.center() + Vec2::X * (i as f32 - 1.0) * 44.0;
                    b.disc(at, 26.0, GREY).insert(TypingDot {
                        home: at.y,
                        phase: i as f32,
                    });
                }
                y += ROW;
            }
            for (i, note) in notes.iter().enumerate().rev() {
                if y > area.max.y + ROW {
                    break;
                }
                paint_note(b, area, y, note, friend.picture, i);
                y += ROW;
            }
        });
    }
    if std::mem::take(&mut chat.stale_list) {
        let (friend, unread, notes) = (chat.friend, chat.unread, &chat.notes);
        chat.list.paint(kit, Scene::Messages, 5.0, |b| {
            paint_list(b, &panes, friend, &unread, notes);
        });
    }
    if std::mem::take(&mut chat.stale_writing) {
        let draft = &chat.draft;
        chat.writing.paint(kit, Scene::Messages, 8.0, |b| {
            paint_writing(b, panes.writing, draft);
        });
    }
}

fn paint_note(b: &mut Brush<Button>, area: Rect, y: f32, note: &Note, face: Emoji, index: usize) {
    const TEXT: f32 = 52.0;
    let most = area.width() - 300.0;
    let count = note.pictures().len();
    let letters = (note.glyphs.len() - count) as f32 * TEXT * MONO;
    let count = count as f32;
    // Nine ice creams in a row need to be smaller than one.
    let size = ((most - 64.0 - letters) / count.max(1.0)).min(84.0);
    let wide = letters + count * size + 64.0;
    let (left, color, ink) = if note.mine {
        (area.max.x - 50.0 - wide, BLUE, WHITE)
    } else {
        (area.min.x + 130.0, WHITE, DARK)
    };
    let bubble = Rect::from_corners(Vec2::new(left, y - 54.0), Vec2::new(left + wide, y + 54.0));
    if !note.mine {
        b.emoji(Vec2::new(area.min.x + 76.0, y), 84.0, face);
    }
    b.panel(bubble, 40.0, color);
    b.hit(bubble, Button::Again(index));
    // In the order it was typed.
    let mut x = left + 32.0;
    for part in note
        .glyphs
        .chunk_by(|a, b| matches!((a, b), (Glyph::Sign(_), Glyph::Sign(_))))
    {
        if let Glyph::Picture(picture) = part[0] {
            b.emoji(Vec2::new(x + size / 2.0, y), size * 0.94, picture);
            x += size;
            continue;
        }
        let signs = part.iter().filter_map(|g| match g {
            Glyph::Sign(c) => Some(*c),
            Glyph::Picture(_) => None,
        });
        b.code(Vec2::new(x, y), TEXT, &[(signs.collect(), ink)]);
        x += part.len() as f32 * TEXT * MONO;
    }
}

fn paint_list(
    b: &mut Brush<Button>,
    panes: &Layout,
    chosen: usize,
    unread: &[usize; 6],
    notes: &[Vec<Note>; 6],
) {
    let mut list = panes.list;
    b.panel(list, 0.0, Color::srgb(0.16, 0.19, 0.28));
    b.hit(list, Button::Nothing);
    let head = list.cut_top(112.0);
    b.lights(Rect::new(
        head.min.x,
        head.max.y - 46.0,
        head.max.x,
        head.max.y,
    ));
    b.text(
        Vec2::new(head.min.x + 28.0, head.min.y + 34.0),
        Anchor::CENTER_LEFT,
        40.0,
        WHITE,
        "Messages",
    );
    for (i, friend) in FRIENDS.iter().enumerate() {
        let row = list.cut_top(150.0);
        let tile = Rect::from_center_size(row.center(), row.size() - Vec2::new(20.0, 10.0));
        if i == chosen {
            b.panel(tile, 20.0, BLUE);
        }
        let face = Vec2::new(tile.min.x + 66.0, tile.center().y);
        b.disc(face, 112.0, Color::srgba(1.0, 1.0, 1.0, 0.14));
        b.emoji(face, 92.0, friend.picture);
        // Everybody is online.
        b.disc(face + Vec2::new(42.0, -38.0), 28.0, GREEN);
        let x = tile.min.x + 138.0;
        b.text(
            Vec2::new(x, row.center().y + 22.0),
            Anchor::CENTER_LEFT,
            36.0,
            WHITE,
            friend.name,
        );
        let last = notes[i].last().map_or(String::new(), |n| {
            if n.text().is_empty() {
                "sent a picture".into()
            } else {
                n.text()
            }
        });
        b.text(
            Vec2::new(x, row.center().y - 24.0),
            Anchor::CENTER_LEFT,
            25.0,
            Color::srgb(0.76, 0.81, 0.92),
            last,
        );
        if unread[i] > 0 {
            let at = Vec2::new(tile.max.x - 44.0, row.center().y + 18.0);
            b.disc(at, 52.0, RED);
            b.text(
                at,
                Anchor::CENTER,
                30.0,
                WHITE,
                unread[i].min(9).to_string(),
            );
        }
        b.hit(row, Button::Friend(i));
    }

    let head = panes.head;
    let friend = &FRIENDS[chosen];
    b.panel(head, 0.0, WHITE);
    b.hit(head, Button::Friend(chosen));
    b.emoji(
        Vec2::new(head.min.x + 76.0, head.center().y),
        88.0,
        friend.picture,
    );
    b.text(
        Vec2::new(head.min.x + 138.0, head.center().y + 18.0),
        Anchor::CENTER_LEFT,
        40.0,
        DARK,
        friend.name,
    );
    b.disc(
        Vec2::new(head.min.x + 148.0, head.center().y - 26.0),
        18.0,
        GREEN,
    );
    b.text(
        Vec2::new(head.min.x + 166.0, head.center().y - 26.0),
        Anchor::CENTER_LEFT,
        24.0,
        GREY,
        "online",
    );
}

fn paint_writing(b: &mut Brush<Button>, mut area: Rect, draft: &[Glyph]) {
    b.panel(area, 0.0, Color::srgb(0.98, 0.98, 1.0));
    b.hit(area, Button::Nothing);
    let mut stickers = area.cut_top(104.0);
    stickers.cut_left(24.0);
    stickers.cut_right(24.0);
    for (i, picture) in STICKERS.into_iter().enumerate() {
        let cell = stickers.cell(i, STICKERS.len(), 1);
        b.disc(cell.center(), 92.0, Color::srgb(0.90, 0.93, 0.98));
        b.emoji(cell.center(), 72.0, picture);
        b.hit(cell, Button::Sticker(i));
    }
    let send = area.cut_right(250.0);
    let send = Rect::from_center_size(send.center(), Vec2::new(210.0, 88.0));
    b.button(
        send,
        if draft.is_empty() { GREY } else { GREEN },
        "Send",
        40.0,
        Button::Send,
    );
    let edge = Rect::from_corners(
        Vec2::new(area.min.x + 30.0, area.center().y - 46.0),
        Vec2::new(area.max.x, area.center().y + 46.0),
    );
    b.panel(edge, 40.0, Color::srgb(0.76, 0.81, 0.89));
    let field = Rect::from_center_size(edge.center(), edge.size() - 6.0);
    b.panel(field, 38.0, WHITE);
    let mut x = field.min.x + 36.0;
    if draft.is_empty() {
        b.text(
            Vec2::new(x + 12.0, field.center().y),
            Anchor::CENTER_LEFT,
            34.0,
            Color::srgb(0.70, 0.73, 0.79),
            "Write a message...",
        );
    }
    for glyph in draft {
        match glyph {
            Glyph::Sign(c) => {
                b.code(
                    Vec2::new(x, field.center().y),
                    60.0,
                    &[(c.to_string(), DARK)],
                );
                x += 40.0;
            }
            Glyph::Picture(picture) => {
                b.emoji(Vec2::new(x + 32.0, field.center().y), 62.0, *picture);
                x += 68.0;
            }
        }
    }
    b.put(
        Vec2::new(x + 4.0, field.center().y),
        Sprite::from_color(BLUE, Vec2::new(5.0, 62.0)),
    )
    .insert(Caret);
}

fn move_things(
    kit: Kit,
    mut chat: ResMut<Chat>,
    mut dots: Query<(&TypingDot, &mut Transform)>,
    mut roots: Query<&mut Transform, Without<TypingDot>>,
) {
    let now = kit.time.elapsed_secs();
    for (dot, mut at) in &mut dots {
        at.translation.y = dot.home + (now * 7.0 - dot.phase * 0.9).sin().max(0.0) * 16.0;
    }
    chat.slide *= 1.0 - ease(12.0, kit.dt());
    let y = -stage_y(&kit, chat.slide);
    if let Some(mut at) = chat.thread.root().and_then(|root| roots.get_mut(root).ok()) {
        at.translation.y = y;
    }
}

fn stage_y(kit: &Kit, y: f32) -> f32 {
    Stage::new(&kit.view).world(Vec2::Y * y).y
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn friends_answer_with_the_same_letter() {
        for c in 'A'..='Z' {
            let note = answer(&FRIENDS[0], Some(Glyph::Sign(c)), 1);
            assert!(note.text().starts_with(c));
            assert_eq!(note.pictures().len(), 1);
            assert!(matches!(note.sound, Play::Say(clip) if clip == c.to_string()));
        }
    }

    #[test]
    fn every_letter_and_digit_has_a_name() {
        for c in ('A'..='Z').chain('0'..='9') {
            let name = named(c).unwrap();
            let mut clips = crate::voice_clips::CLIPS.iter();
            assert!(clips.any(|clip| clip.0 == name), "{name}");
        }
        assert_eq!(named(' '), None);
    }

    #[test]
    fn quick_messages_all_wait_for_their_answer() {
        let mut chat = Chat::default();
        for c in ['A', 'B', 'C'] {
            chat.ask(1, Some(Glyph::Sign(c)));
        }
        assert!(chat.answers[1].is_some());
        assert_eq!(chat.queues[1].len(), 2);
    }

    #[test]
    fn everything_friends_write_can_be_heard() {
        for friend in &FRIENDS {
            for text in friend.news.iter().map(|n| n.0).chain([friend.hello]) {
                assert!(read_aloud(text).is_some(), "{text}");
            }
        }
    }

    #[test]
    fn quick_stickers_share_a_message() {
        let mut chat = Chat::default();
        let sticker = Glyph::Picture(STICKERS[0]);
        assert!(!chat.join_stickers(0, &[sticker]));
        chat.add(0, Note::mine(vec![sticker]));
        chat.ask(0, Some(sticker));
        for _ in 1..LONGEST {
            assert!(chat.join_stickers(0, &[sticker]));
        }
        // Full, and letters never join.
        assert!(!chat.join_stickers(0, &[sticker]));
        assert!(!chat.join_stickers(0, &[Glyph::Sign('A')]));
    }

    #[test]
    fn every_sticker_gets_its_own_answer() {
        for sticker in STICKERS {
            assert!(REPLIES.iter().any(|r| r.0 == sticker));
            let note = answer(&FRIENDS[1], Some(Glyph::Picture(sticker)), 1);
            assert_ne!(note.text(), FRIENDS[1].word);
        }
        for (_, _, _, sound) in REPLIES {
            if let Play::Say(clip) = sound {
                assert!(
                    crate::voice_clips::CLIPS.iter().any(|c| c.0 == clip),
                    "{clip}"
                );
            }
        }
    }

    #[test]
    fn friends_count_along() {
        for n in 0..10 {
            let c = char::from_digit(n, 10).unwrap();
            let note = answer(&FRIENDS[0], Some(Glyph::Sign(c)), 1);
            assert_eq!(note.pictures().len(), n as usize);
        }
    }
}
