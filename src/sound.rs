//! All sounds. Effects and music are synthesised at startup, so there are no
//! sound files apart from the spoken clips.
//!
//! Every musical sound is in C major pentatonic: any keys mashed together, in
//! any order, sound pleasant.

use crate::{Scene, animal_clips::ANIMAL_CLIPS, art::rnd, voice_clips::CLIPS};
use bevy::{audio::Volume, platform::collections::HashMap, prelude::*};
use std::f32::consts::{PI, TAU};

const RATE: u32 = 44_100;
pub const NOTES: usize = 15;
/// How many sounds play at once. A new one replaces the oldest, so a key never
/// goes silent, and the more there are the quieter each one gets.
const AT_ONCE: usize = 14;
const PER_FRAME: usize = 5;

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub enum Play {
    /// A music-box note, low to high. Wraps around past the top.
    Note(usize),
    Drum(usize),
    Pop,
    Boing,
    Honk,
    Giggle,
    Splash,
    Firework,
    Chime,
    Tada,
    /// A key on a computer keyboard.
    Key,
    /// A mouse button.
    Tick,
    /// Something is sent, or slides away.
    Whoosh,
    /// A message arrives.
    Ding,
    /// A video call rings.
    Ring,
    /// A spoken clip, cutting off whatever was being said.
    Say(&'static str),
    /// An announcement: other words and animals wait until it was heard.
    Tell(&'static str),
    /// A word that is only said when nobody else is speaking.
    Mutter(&'static str),
    /// An animal recording, cutting off the previous animal and any speech.
    Animal(&'static str),
}

#[derive(Resource)]
struct Bank {
    notes: Vec<Handle<AudioSource>>,
    drums: Vec<Handle<AudioSource>>,
    effects: HashMap<&'static str, Handle<AudioSource>>,
    voice: HashMap<&'static str, Handle<AudioSource>>,
    animals: HashMap<&'static str, Handle<AudioSource>>,
    tune: Handle<AudioSource>,
}

/// Whether the quiet background tune plays. Toggled from the menu.
#[derive(Resource)]
pub struct MusicOn(pub bool);

/// Speech, and when it started.
#[derive(Component)]
struct Voice(f32, Speech);

#[derive(Clone, Copy, PartialEq)]
enum Speech {
    Announcement,
    Word,
    Animal,
}

impl Speech {
    /// Nobody is interrupted before this many seconds. Otherwise mashing turns
    /// every word into its first letter.
    fn least(self, next: Speech) -> f32 {
        match (self, next) {
            (Speech::Announcement, _) => 2.0,
            // The animal that was just pressed is heard soon.
            (Speech::Animal, Speech::Animal) => 0.45,
            _ => 1.2,
        }
    }
}

#[derive(Component)]
struct Effect {
    born: f32,
    /// Fanfares are never cut short.
    keep: bool,
}

/// How loud everything is. Changed from the menu.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub enum Loudness {
    Normal,
    Quiet,
    Off,
}

impl Loudness {
    pub fn next(self) -> Self {
        match self {
            Self::Normal => Self::Quiet,
            Self::Quiet => Self::Off,
            Self::Off => Self::Normal,
        }
    }

    fn volume(self) -> Volume {
        Volume::Linear(match self {
            Self::Normal => 1.0,
            Self::Quiet => 0.35,
            Self::Off => 0.0,
        })
    }
}

#[derive(Component)]
struct Tune;

pub fn plugin(app: &mut App) {
    app.add_message::<Play>()
        .insert_resource(MusicOn(true))
        .insert_resource(Loudness::Normal)
        .add_systems(Startup, load)
        // Bevy starts queued sounds in PostUpdate. Stopping one at that same
        // moment would crash the game, so all of this waits until afterwards.
        .add_systems(
            Last,
            (
                // The self test stays silent, whatever is clicked.
                set_loudness.run_if(not(resource_exists::<crate::selftest::FakeMouse>)),
                play,
                play_tune,
            )
                .chain(),
        );
}

/// The frequency of a step on the pentatonic scale, starting at C4.
fn pitch(step: usize) -> f32 {
    let semitones = [0, 2, 4, 7, 9][step % 5] + 12 * (step / 5) as i32;
    261.63 * 2f32.powf(semitones as f32 / 12.0)
}

fn load(mut commands: Commands, mut sounds: ResMut<Assets<AudioSource>>) {
    let mut add = |bytes: Vec<u8>| {
        sounds.add(AudioSource {
            bytes: bytes.into(),
        })
    };
    let notes = (0..NOTES)
        .map(|i| {
            add(wav(1.0, |t| {
                music_box(pitch(i), t) * 0.5 * fade_out(t, 1.0)
            }))
        })
        .collect();
    let drums = vec![
        // Kick, tom, shaker, wood block.
        add(wav(0.35, |t| {
            (TAU * (50.0 * t + 9.0 * (1.0 - (-t * 28.0).exp()))).sin() * (-t * 9.0).exp() * 0.8
        })),
        add(wav(0.4, |t| {
            (TAU * (130.0 * t + 5.0 * (1.0 - (-t * 18.0).exp()))).sin() * (-t * 9.0).exp() * 0.6
        })),
        add(wav(0.15, |t| rnd(-0.3, 0.3) * (-t * 34.0).exp())),
        add(wav(0.15, |t| {
            ((TAU * 880.0 * t).sin() + 0.5 * (TAU * 1320.0 * t).sin()) * (-t * 38.0).exp() * 0.4
        })),
    ];
    let effects = [
        (
            "pop",
            wav(0.12, |t| {
                sweep(420.0, 1500.0, 0.09, t) * (-t * 30.0).exp() * 0.8
            }),
        ),
        (
            "boing",
            wav(0.5, |t| {
                let wobble = (TAU * 15.0 * t).sin() * 1.3 * (-t * 5.0).exp();
                (TAU * 210.0 * t * (1.0 + 0.6 * t) + wobble * 3.0).sin() * (-t * 6.0).exp() * 0.6
            }),
        ),
        (
            "honk",
            wav(0.42, |t| {
                let beep = |t: f32| {
                    if (0.0..0.15).contains(&t) {
                        (t / 0.15 * PI).sin().sqrt()
                    } else {
                        0.0
                    }
                };
                let tone = |f: f32| {
                    (TAU * f * t).sin()
                        + 0.35 * (TAU * f * 2.0 * t).sin()
                        + 0.2 * (TAU * f * 3.0 * t).sin()
                };
                (tone(392.0) + tone(494.0)) * (beep(t) + beep(t - 0.2)) * 0.18
            }),
        ),
        (
            "giggle",
            wav(0.5, |t| {
                let n = (t / 0.11).floor();
                let u = t - n * 0.11;
                let f = 700.0 + 90.0 * (n % 2.0) + 500.0 * u - n * 20.0;
                let voice = (TAU * f * u).sin() + 0.4 * (TAU * 2.0 * f * u).sin();
                if n < 4.0 {
                    voice * (u / 0.11 * PI).sin().max(0.0) * 0.35
                } else {
                    0.0
                }
            }),
        ),
        (
            "splash",
            smooth_noise(0.5, 0.25, |t| (-t * 8.0).exp() * (t * 60.0).min(1.0) * 1.2),
        ),
        (
            "firework",
            smooth_noise(0.9, 0.12, |t| (-t * 5.0).exp() * (t * 90.0).min(1.0) * 1.6),
        ),
        (
            "chime",
            wav(0.9, |t| {
                (0..3)
                    .map(|i| music_box(pitch(7 + i * 2), t - i as f32 * 0.07))
                    .sum::<f32>()
                    * 0.3
            }),
        ),
        (
            "tada",
            wav(1.9, |t| {
                let run = (0..5)
                    .map(|i| music_box(pitch(5 + i), t - i as f32 * 0.09))
                    .sum::<f32>();
                let chord = [5, 7, 8, 10]
                    .iter()
                    .map(|i| music_box(pitch(*i), t - 0.5))
                    .sum::<f32>();
                (run + chord) * 0.26
            }),
        ),
        (
            "key",
            wav(0.12, |t| {
                // The click of the key, then the thud as it lands.
                let click = rnd(-1.0, 1.0) * (-t * 320.0).exp() * 0.5;
                let land = t - 0.012;
                let thud = if land > 0.0 {
                    ((TAU * 210.0 * land).sin() * 0.6 + rnd(-0.25, 0.25)) * (-land * 75.0).exp()
                } else {
                    0.0
                };
                click + thud
            }),
        ),
        (
            "tick",
            wav(0.06, |t| {
                let tick = |t: f32| {
                    if t > 0.0 {
                        ((TAU * 1900.0 * t).sin() * 0.5 + rnd(-0.4, 0.4)) * (-t * 420.0).exp()
                    } else {
                        0.0
                    }
                };
                tick(t) + 0.6 * tick(t - 0.035)
            }),
        ),
        (
            "whoosh",
            smooth_noise(0.4, 0.2, |t| (t / 0.4 * PI).sin().powi(2) * 1.6),
        ),
        (
            "ding",
            wav(0.8, |t| {
                (music_box(pitch(9), t) + music_box(pitch(12), t - 0.12)) * 0.35 * fade_out(t, 0.8)
            }),
        ),
        (
            "ring",
            wav(1.4, |t| {
                [5, 8, 10, 8, 5, 8]
                    .iter()
                    .enumerate()
                    .map(|(i, n)| music_box(pitch(*n), t - i as f32 * 0.16))
                    .sum::<f32>()
                    * 0.3
                    * fade_out(t, 1.4)
            }),
        ),
    ]
    .into_iter()
    .map(|(name, bytes)| (name, add(bytes)))
    .collect();
    let voice = CLIPS
        .iter()
        .map(|(name, bytes)| (*name, add(bytes.to_vec())))
        .collect();
    let animals = ANIMAL_CLIPS
        .iter()
        .map(|(name, bytes)| (*name, add(bytes.to_vec())))
        .collect();
    let tune = add(tune());
    commands.insert_resource(Bank {
        notes,
        drums,
        effects,
        voice,
        animals,
        tune,
    });
}

fn set_loudness(
    mut commands: Commands,
    loudness: Res<Loudness>,
    mut global: ResMut<GlobalVolume>,
    playing: Query<Entity, With<AudioPlayer>>,
) {
    // Sounds keep the volume they started with, so start over. At launch this
    // also applies the remembered level.
    if loudness.is_changed() {
        global.volume = loudness.volume();
        for entity in &playing {
            commands.entity(entity).try_despawn();
        }
    }
}

fn play(
    mut commands: Commands,
    bank: Res<Bank>,
    time: Res<Time<Real>>,
    mut queue: MessageReader<Play>,
    playing: Query<(Entity, &Effect)>,
    speaking: Query<(Entity, &Voice)>,
    mut waiting: Local<Option<(Handle<AudioSource>, Speech)>>,
) {
    let mut old: Vec<_> = playing.iter().collect();
    old.sort_by(|a, b| b.1.born.total_cmp(&a.1.born));
    let mut started: Vec<Play> = Vec::new();
    for sound in queue.read() {
        let effect = |name| bank.effects.get(name);
        let (handle, volume, speed) = match *sound {
            Play::Mutter(name) => {
                if speaking.is_empty() && waiting.is_none() {
                    *waiting = bank.voice.get(name).cloned().map(|v| (v, Speech::Word));
                }
                continue;
            }
            Play::Say(name) | Play::Tell(name) | Play::Animal(name) => {
                let (clips, speech) = match sound {
                    Play::Tell(_) => (&bank.voice, Speech::Announcement),
                    Play::Animal(_) => (&bank.animals, Speech::Animal),
                    _ => (&bank.voice, Speech::Word),
                };
                // The newest goes first, but never before an announcement.
                let told = matches!(*waiting, Some((_, Speech::Announcement)));
                if !told || speech == Speech::Announcement {
                    *waiting = clips.get(name).cloned().map(|v| (v, speech));
                }
                continue;
            }
            Play::Note(i) => (Some(&bank.notes[i % NOTES]), 0.55, 1.0),
            Play::Drum(i) => (Some(&bank.drums[i % bank.drums.len()]), 0.7, 1.0),
            Play::Pop => (effect("pop"), 0.5, rnd(0.8, 1.3)),
            Play::Boing => (effect("boing"), 0.45, rnd(0.9, 1.25)),
            Play::Honk => (effect("honk"), 0.35, rnd(0.85, 1.2)),
            Play::Giggle => (effect("giggle"), 0.4, rnd(0.85, 1.25)),
            Play::Splash => (effect("splash"), 0.4, rnd(0.8, 1.3)),
            Play::Firework => (effect("firework"), 0.4, rnd(0.7, 1.2)),
            Play::Chime => (effect("chime"), 0.45, 1.0),
            Play::Tada => (effect("tada"), 0.5, 1.0),
            Play::Key => (effect("key"), 0.6, rnd(0.8, 1.2)),
            Play::Tick => (effect("tick"), 0.5, 1.0),
            Play::Whoosh => (effect("whoosh"), 0.45, rnd(0.95, 1.1)),
            Play::Ding => (effect("ding"), 0.5, 1.0),
            Play::Ring => (effect("ring"), 0.45, 1.0),
        };
        let keep = matches!(sound, Play::Tada);
        let full = started.len() >= PER_FRAME && !keep;
        let Some(handle) = handle.filter(|_| !full && !started.contains(sound)) else {
            continue;
        };
        started.push(*sound);
        // Make room by stopping the oldest sound, which has mostly faded.
        if old.len() + started.len() > AT_ONCE
            && let Some(i) = old.iter().rposition(|(_, e)| !e.keep)
        {
            commands.entity(old.remove(i).0).try_despawn();
        }
        let crowd = (old.len() + started.len() - 1) as f32;
        commands.spawn((
            Effect {
                born: time.elapsed_secs(),
                keep,
            },
            AudioPlayer(handle.clone()),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(volume / (1.0 + crowd * 0.12)))
                .with_speed(speed),
        ));
    }
    let now = time.elapsed_secs();
    let busy = |next| speaking.iter().any(|(_, v)| now - v.0 < v.1.least(next));
    if let Some((handle, speech)) = waiting.take_if(|next| !busy(next.1)) {
        for (old, _) in &speaking {
            commands.entity(old).try_despawn();
        }
        commands.spawn((
            Voice(now, speech),
            AudioPlayer(handle),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.9)),
        ));
    }
}

fn play_tune(
    mut commands: Commands,
    bank: Res<Bank>,
    on: Res<MusicOn>,
    scene: Res<State<Scene>>,
    playing: Query<Entity, With<Tune>>,
) {
    // In these games the children make the sounds.
    // Grown-ups' programs are quiet, so that the keys can be heard.
    let want = on.0 && !matches!(scene.get(), Scene::Music | Scene::Animals) && !scene.working();
    match (want, playing.iter().next()) {
        (true, None) => {
            commands.spawn((
                Tune,
                AudioPlayer(bank.tune.clone()),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(0.22)),
            ));
        }
        (false, Some(tune)) => commands.entity(tune).try_despawn(),
        _ => {}
    }
}

/// A plucked, bell-like tone. Silent before `t` = 0.
fn music_box(f: f32, t: f32) -> f32 {
    if t < 0.0 {
        return 0.0;
    }
    let part = |n: f32, level: f32, fade: f32| (TAU * f * n * t).sin() * level * (-t * fade).exp();
    (part(1.0, 1.0, 3.6) + part(2.0, 0.3, 6.0) + part(3.0, 0.14, 9.0) + part(5.4, 0.08, 22.0))
        * (t * 350.0).min(1.0)
}

/// Silences the last moment of a sound, so it never ends in a click.
fn fade_out(t: f32, length: f32) -> f32 {
    ((length - t) / 0.15).clamp(0.0, 1.0)
}

fn sweep(from: f32, to: f32, over: f32, t: f32) -> f32 {
    let u = t.min(over);
    (TAU * (from * t + (to - from) * u * u / (2.0 * over) + (to - from) * (t - u))).sin()
}

/// A gentle, seamless 19-second lullaby loop.
fn tune() -> Vec<u8> {
    const BEAT: f32 = 0.6;
    const MELODY: [i32; 32] = [
        7, -1, 5, -1, 8, 7, 5, -1, 6, -1, 4, -1, 5, -1, -1, -1, 7, -1, 8, -1, 10, 8, 7, -1, 6, 5,
        3, 4, 5, -1, -1, -1,
    ];
    const BASS: [f32; 8] = [130.8, 110.0, 87.3, 98.0, 130.8, 110.0, 87.3, 130.8];
    let length = MELODY.len() as f32 * BEAT;
    wav(length, |t| {
        // Notes ringing past the end carry over into the start of the loop.
        let ring = |f: f32, start: f32| music_box(f, (t - start).rem_euclid(length));
        let beat = (t / BEAT) as usize;
        let melody: f32 = (0..5)
            .map(|back| (beat + MELODY.len() - back) % MELODY.len())
            .filter(|i| MELODY[*i] >= 0)
            .map(|i| ring(pitch(MELODY[i] as usize), i as f32 * BEAT))
            .sum();
        let bass: f32 = (0..2)
            .map(|back| (beat / 4 + BASS.len() - back) % BASS.len())
            .map(|i| {
                ring(BASS[i], (i * 4) as f32 * BEAT)
                    + 0.5 * ring(BASS[i] * 1.5, (i * 4 + 2) as f32 * BEAT)
            })
            .sum();
        melody * 0.35 + bass * 0.4
    })
}

/// Noise softened by a low-pass filter, for splashes and distant booms.
fn smooth_noise(seconds: f32, cutoff: f32, level: impl Fn(f32) -> f32) -> Vec<u8> {
    let mut last = 0.0;
    wav(seconds, |t| {
        last += (rnd(-1.0, 1.0) - last) * cutoff;
        last * level(t)
    })
}

/// Samples a function of time into a 16-bit mono WAV file.
fn wav(seconds: f32, mut f: impl FnMut(f32) -> f32) -> Vec<u8> {
    let samples = (seconds * RATE as f32) as u32;
    let size = samples * 2;
    let mut out = Vec::with_capacity(44 + size as usize);
    out.extend(b"RIFF");
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes()); // PCM
    out.extend(1u16.to_le_bytes()); // mono
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 2).to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    for i in 0..samples {
        // tanh rounds off peaks instead of crackling.
        let s = f(i as f32 / RATE as f32).tanh();
        out.extend(((s * 32_000.0) as i16).to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_remembered_level_is_heard_at_launch() {
        for level in [Loudness::Off, Loudness::Quiet, Loudness::Normal] {
            let mut app = App::new();
            app.init_resource::<GlobalVolume>()
                .insert_resource(Loudness::Normal)
                .add_systems(PreStartup, move |mut l: ResMut<Loudness>| *l = level)
                .add_systems(PostUpdate, set_loudness);
            app.update();
            assert_eq!(
                app.world().resource::<GlobalVolume>().volume,
                level.volume()
            );
        }
    }

    #[test]
    fn wav_header_matches_the_data() {
        let bytes = wav(0.5, |_| 0.0);
        assert_eq!(bytes.len(), 44 + RATE as usize);
        assert_eq!(u32::from_le_bytes(bytes[40..44].try_into().unwrap()), RATE);
    }

    #[test]
    fn every_letter_and_number_is_spoken() {
        let has = |name: &str| CLIPS.iter().any(|(n, _)| *n == name);
        assert!(('A'..='Z').all(|c| has(&c.to_string())));
        assert!((0..=10).all(|n| has(&n.to_string())));
    }
}
