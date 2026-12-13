//! Remembers the sound level and the tune switch between launches.

use crate::{
    selftest,
    sound::{Loudness, MusicOn},
};
use bevy::prelude::*;
use std::{fs, path::PathBuf};

pub fn plugin(app: &mut App) {
    // The self test must neither depend on nor change the family's settings.
    if app.world().contains_resource::<selftest::FakeMouse>() {
        return;
    }
    app.add_systems(PreStartup, load).add_systems(
        Last,
        save.run_if(
            resource_changed::<Loudness>
                .or_else(resource_changed::<MusicOn>)
                .and_then(not(run_once)),
        ),
    );
}

fn file() -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| Some(std::env::home_dir()?.join(".config")))?;
    Some(config.join("childsplay/settings"))
}

fn write(loudness: Loudness, tune: bool) -> String {
    format!("sound={loudness:?}\ntune={tune}\n")
}

/// Anything missing or unreadable keeps its usual value.
fn read(text: &str) -> (Loudness, bool) {
    let (mut loudness, mut tune) = (Loudness::Normal, true);
    for line in text.lines() {
        match line.split_once('=') {
            Some(("sound", "Quiet")) => loudness = Loudness::Quiet,
            Some(("sound", "Off")) => loudness = Loudness::Off,
            Some(("tune", "false")) => tune = false,
            _ => {}
        }
    }
    (loudness, tune)
}

fn load(mut loudness: ResMut<Loudness>, mut tune: ResMut<MusicOn>) {
    if let Some(text) = file().and_then(|f| fs::read_to_string(f).ok()) {
        (*loudness, tune.0) = read(&text);
    }
}

fn save(loudness: Res<Loudness>, tune: Res<MusicOn>) {
    let Some(file) = file() else { return };
    let text = write(*loudness, tune.0);
    let done = file
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&file, text));
    if let Err(e) = done {
        warn!("could not remember the settings: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_a_restart() {
        for loudness in [Loudness::Normal, Loudness::Quiet, Loudness::Off] {
            for tune in [true, false] {
                assert_eq!(read(&write(loudness, tune)), (loudness, tune));
            }
        }
        assert_eq!(read("nonsense\nsound=loudest"), (Loudness::Normal, true));
    }
}
