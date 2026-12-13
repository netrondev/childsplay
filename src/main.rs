//! Childsplay: a fullscreen, toddler-proof collection of mini games.
//!
//! Every key, click and controller button does something nice, nothing can be
//! lost, and the only way out of a game is holding ESC for five seconds.

// Windows would otherwise open a text console behind the game.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod animal_clips;
mod art;
mod emoji;
mod fx;
mod guard;
mod input;
mod menu;
mod modes;
mod selftest;
mod settings;
mod sound;
mod voice_clips;

use bevy::{
    camera::ScalingMode,
    prelude::*,
    window::{CursorOptions, MonitorSelection, PresentMode, WindowMode},
};

/// Which screen is showing: the menu, or one of the games.
#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Scene {
    /// The first frame, until pictures and sounds are ready.
    #[default]
    Loading,
    Menu,
    Bubbles,
    Sparkles,
    Frog,
    Jump,
    Catch,
    Letters,
    Numbers,
    Music,
    Paint,
    Animals,
    Computer,
    Coding,
    Call,
    Messages,
    Build,
}

impl Scene {
    pub fn in_game(self) -> bool {
        !matches!(self, Scene::Loading | Scene::Menu)
    }

    /// In these games a controller moves its own animal instead of a pointer.
    pub fn walking(self) -> bool {
        matches!(self, Scene::Frog | Scene::Jump)
    }

    /// These look like grown-ups' programs, with an ordinary arrow pointer.
    pub fn working(self) -> bool {
        matches!(
            self,
            Scene::Computer | Scene::Coding | Scene::Call | Scene::Messages | Scene::Build
        )
    }
}

/// Half the size of the visible world. Height is always 1080 units; width
/// follows the shape of the screen.
#[derive(Resource, Clone, Copy)]
pub struct View {
    pub half: Vec2,
}

impl Default for View {
    fn default() -> Self {
        Self {
            half: Vec2::new(960.0, 540.0),
        }
    }
}

#[derive(Component)]
pub struct MainCamera;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut app = App::new();

    let value = |flag: &str| {
        let i = args.iter().position(|a| a == flag)?;
        args.get(i + 1).map(String::as_str)
    };
    let mut first = Scene::Menu;
    let mut only = None;
    if let Some(name) = value("--game") {
        let game = menu::GAMES
            .iter()
            .position(|g| g.name.eq_ignore_ascii_case(name));
        let Some(game) = game else {
            let names: Vec<_> = menu::GAMES.iter().map(|g| g.name).collect();
            eprintln!(
                "No game called {name:?}. Choose one of: {}",
                names.join(", ")
            );
            std::process::exit(2);
        };
        first = menu::GAMES[game].scene;
        only = Some(game);
    }

    if let Some(dir) = value("--selftest") {
        first = Scene::Menu;
        let size = value("--size").and_then(|s| {
            let (w, h) = s.split_once('x')?;
            Some(UVec2::new(w.parse().ok()?, h.parse().ok()?))
        });
        selftest::build(
            &mut app,
            selftest::Options {
                dir: dir.into(),
                size: size.unwrap_or(UVec2::new(1920, 1080)),
                only,
                seconds: value("--seconds").and_then(|s| s.parse().ok()),
                player: value("--player").map(String::from),
            },
        );
    } else {
        let windowed = args.iter().any(|a| a == "--windowed");
        app.add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Childsplay".into(),
                name: Some("childsplay".into()),
                mode: if windowed {
                    WindowMode::Windowed
                } else {
                    WindowMode::BorderlessFullscreen(MonitorSelection::Current)
                },
                present_mode: PresentMode::AutoVsync,
                ..default()
            }),
            // We draw our own big pointer.
            primary_cursor_options: Some(CursorOptions {
                visible: false,
                ..default()
            }),
            // ALT+F4 and friends never close the game, not even in the menu.
            // "Hold to quit" does.
            close_when_requested: false,
            ..default()
        }));
    }

    app.insert_resource(menu::First(first))
        .init_state::<Scene>()
        .init_resource::<View>()
        .insert_resource(ClearColor(Color::BLACK))
        .add_plugins((
            art::plugin,
            input::plugin,
            guard::plugin,
            sound::plugin,
            fx::plugin,
            menu::plugin,
            settings::plugin,
            modes::plugin,
        ))
        .add_systems(Startup, spawn_camera)
        .add_systems(First, measure_view)
        .run();
}

fn spawn_camera(mut commands: Commands, target: Option<Res<selftest::Target>>) {
    let mut camera = commands.spawn((
        MainCamera,
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: 1080.0,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
    if let Some(target) = target {
        camera.insert(target.render_target());
    }
}

fn measure_view(
    mut view: ResMut<View>,
    window: Query<&Window>,
    target: Option<Res<selftest::Target>>,
) {
    let size = target
        .map(|t| t.size.as_vec2())
        .or_else(|| window.single().ok().map(Window::size));
    if let Some(size) = size.filter(|s| s.y > 0.0) {
        let half = Vec2::new(540.0 * size.x / size.y, 540.0);
        // Programs are painted again whenever this changes.
        if view.half != half {
            view.half = half;
        }
    }
}
