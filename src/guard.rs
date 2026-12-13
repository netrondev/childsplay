//! Keeps toddlers in and parents in charge.
//!
//! * Holding ESC for five seconds is the only way back to the menu.
//! * During a game the mouse is confined to the window, and on Wayland the
//!   compositor is asked to hand us its own shortcuts (SUPER+…, ALT+TAB, …).

use crate::{
    Scene, View,
    art::{Art, PALETTE},
};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::{
        CursorGrabMode, CursorIcon, CursorOptions, CustomCursor, CustomCursorImage, PrimaryWindow,
    },
};

pub const HOLD_SECONDS: f32 = 5.0;
/// Quick taps show nothing, so ESC is not an interesting button.
const SHOW_AFTER: f32 = 0.7;
const DOTS: usize = 5;

/// How long ESC has been held without a break.
#[derive(Resource, Default)]
pub struct EscHold {
    held: f32,
    /// Set once it fired, until the key is let go.
    done: bool,
}

impl EscHold {
    /// Returns true once, at the moment the hold is long enough.
    fn tick(&mut self, pressed: bool, dt: f32) -> bool {
        if !pressed {
            *self = Self::default();
            return false;
        }
        self.held += dt;
        let fire = !self.done && self.held >= HOLD_SECONDS;
        self.done |= fire;
        fire
    }
}

/// Whether the desktop really hands over its shortcuts during a game.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))] // only Wayland has this lock
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub enum ShortcutLock {
    /// No game was played yet.
    #[default]
    Untried,
    Works,
    Fails,
}

#[derive(Component)]
struct HoldPanel;

#[derive(Component)]
struct HoldDot(usize);

pub fn plugin(app: &mut App) {
    app.init_resource::<EscHold>()
        .init_resource::<ShortcutLock>()
        .add_systems(Startup, spawn_panel)
        .add_systems(Update, (watch_esc, draw_panel).chain())
        .add_systems(Update, hold_mouse.run_if(state_changed::<Scene>));
    if BLANK_CURSOR {
        app.add_systems(Startup, blank_cursor);
    }
    #[cfg(target_os = "linux")]
    app.add_plugins(wayland::plugin);
}

fn watch_esc(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    scene: Res<State<Scene>>,
    mut hold: ResMut<EscHold>,
    mut next: ResMut<NextState<Scene>>,
) {
    let in_game = scene.in_game();
    // A single long frame (say, after a hiccup) must not count as a long hold.
    let dt = time.delta_secs().min(0.1);
    if hold.tick(keys.pressed(KeyCode::Escape), dt) && in_game {
        next.set(Scene::Menu);
    }
}

fn spawn_panel(mut commands: Commands, art: Res<Art>) {
    commands
        .spawn((
            HoldPanel,
            art.card(Vec2::new(420.0, 110.0), Color::srgba(0.05, 0.05, 0.12, 0.8)),
            Transform::from_xyz(0.0, 0.0, 95.0),
            Visibility::Hidden,
        ))
        .with_children(|panel| {
            for i in 0..DOTS {
                panel.spawn((
                    HoldDot(i),
                    art.shape(&art.disc, 46.0, Color::WHITE),
                    Transform::from_xyz((i as f32 - 2.0) * 72.0, 0.0, 0.1),
                ));
            }
        });
}

fn draw_panel(
    hold: Res<EscHold>,
    scene: Res<State<Scene>>,
    view: Res<View>,
    mut panel: Query<(&mut Visibility, &mut Transform), With<HoldPanel>>,
    mut dots: Query<(&HoldDot, &mut Sprite)>,
) {
    let Ok((mut visible, mut at)) = panel.single_mut() else {
        return;
    };
    let show = hold.held > SHOW_AFTER && !hold.done && scene.in_game();
    visible.set_if_neq(if show {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
    at.translation.y = view.half.y - 90.0;
    for (dot, mut sprite) in &mut dots {
        let lit = hold.held >= (dot.0 + 1) as f32 * HOLD_SECONDS / DOTS as f32;
        sprite.color = if lit {
            PALETTE[3]
        } else {
            Color::srgba(1.0, 1.0, 1.0, 0.25)
        };
    }
}

/// On Windows, winit pins a hidden mouse to the middle of the window as soon as
/// it is confined, so it can't move at all. There the system's cursor is shown
/// during a game, but with nothing on it.
const BLANK_CURSOR: bool = cfg!(windows);

fn blank_cursor(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    window: Single<Entity, With<PrimaryWindow>>,
) {
    let size = Extent3d {
        width: 32,
        height: 32,
        depth_or_array_layers: 1,
    };
    let handle = images.add(Image::new_fill(
        size,
        TextureDimension::D2,
        &[0; 4],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD,
    ));
    commands
        .entity(*window)
        .insert(CursorIcon::Custom(CustomCursor::Image(CustomCursorImage {
            handle,
            ..default()
        })));
}

fn hold_mouse(
    scene: Res<State<Scene>>,
    mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if let Ok(mut cursor) = cursor.single_mut() {
        let playing = scene.in_game();
        cursor.visible = playing && BLANK_CURSOR;
        cursor.grab_mode = if playing {
            CursorGrabMode::Confined
        } else {
            CursorGrabMode::None
        };
    }
}

/// Asks the compositor to stop acting on its own shortcuts while we play.
///
/// Uses the standard `keyboard-shortcuts-inhibit` protocol. It ends by itself
/// if the game goes away, so a crash can never leave the desktop locked.
#[cfg(target_os = "linux")]
mod wayland {
    use super::*;
    use bevy::window::RawHandleWrapper;
    use raw_window_handle::{RawDisplayHandle, RawWindowHandle};
    use wayland_client::{
        Connection, Dispatch, EventQueue, Proxy, QueueHandle,
        backend::{Backend, ObjectId},
        delegate_noop,
        globals::{GlobalListContents, registry_queue_init},
        protocol::{wl_registry, wl_seat::WlSeat, wl_surface::WlSurface},
    };
    use wayland_protocols::wp::idle_inhibit::zv1::client::{
        zwp_idle_inhibit_manager_v1::ZwpIdleInhibitManagerV1 as IdleManager,
        zwp_idle_inhibitor_v1::ZwpIdleInhibitorV1,
    };
    use wayland_protocols::wp::keyboard_shortcuts_inhibit::zv1::client::{
        zwp_keyboard_shortcuts_inhibit_manager_v1::ZwpKeyboardShortcutsInhibitManagerV1 as Manager,
        zwp_keyboard_shortcuts_inhibitor_v1::{self as inhibitor, ZwpKeyboardShortcutsInhibitorV1},
    };

    /// Collects the compositor's answer.
    #[derive(Default)]
    struct Events {
        active: Option<bool>,
    }

    impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Events {
        fn event(
            _: &mut Self,
            _: &wl_registry::WlRegistry,
            _: wl_registry::Event,
            _: &GlobalListContents,
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    impl Dispatch<ZwpKeyboardShortcutsInhibitorV1, ()> for Events {
        fn event(
            events: &mut Self,
            _: &ZwpKeyboardShortcutsInhibitorV1,
            event: inhibitor::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            match event {
                inhibitor::Event::Active => {
                    events.active = Some(true);
                    info!("desktop shortcuts are blocked");
                }
                inhibitor::Event::Inactive => {
                    events.active = Some(false);
                    warn!("desktop shortcuts are NOT blocked");
                }
                _ => {}
            }
        }
    }

    delegate_noop!(Events: ignore WlSeat);
    delegate_noop!(Events: Manager);
    delegate_noop!(Events: IdleManager);
    delegate_noop!(Events: ZwpIdleInhibitorV1);

    struct Lock {
        connection: Connection,
        queue: EventQueue<Events>,
        seat: WlSeat,
        manager: Manager,
        surface: WlSurface,
        active: Option<ZwpKeyboardShortcutsInhibitorV1>,
        /// Controllers don't count as activity, so the screen would go dark.
        idle: Option<IdleManager>,
        awake: Option<ZwpIdleInhibitorV1>,
    }

    impl Lock {
        fn connect(handle: &RawHandleWrapper) -> Result<Self, String> {
            let (RawDisplayHandle::Wayland(display), RawWindowHandle::Wayland(window)) =
                (handle.get_display_handle(), handle.get_window_handle())
            else {
                return Err("not running on Wayland".into());
            };
            // SAFETY: both pointers come from the live winit window. We run on
            // the main thread, and the lock is dropped when the window closes.
            let (connection, surface_id) = unsafe {
                let backend = Backend::from_foreign_display(display.display.as_ptr().cast());
                let id = ObjectId::from_ptr(WlSurface::interface(), window.surface.as_ptr().cast());
                (
                    Connection::from_backend(backend),
                    id.map_err(|e| e.to_string())?,
                )
            };
            let surface = WlSurface::from_id(&connection, surface_id).map_err(|e| e.to_string())?;
            let (globals, queue) =
                registry_queue_init::<Events>(&connection).map_err(|e| e.to_string())?;
            let qh = queue.handle();
            let seat = globals.bind(&qh, 1..=1, ()).map_err(|e| e.to_string())?;
            let manager = globals.bind(&qh, 1..=1, ()).map_err(|e| e.to_string())?;
            let idle = globals.bind(&qh, 1..=1, ()).ok();
            Ok(Self {
                connection,
                queue,
                seat,
                manager,
                surface,
                active: None,
                idle,
                awake: None,
            })
        }

        fn set(&mut self, on: bool) {
            if on == self.active.is_some() {
                return;
            }
            if on {
                let qh = self.queue.handle();
                self.active =
                    Some(
                        self.manager
                            .inhibit_shortcuts(&self.surface, &self.seat, &qh, ()),
                    );
                self.awake = self
                    .idle
                    .as_ref()
                    .map(|m| m.create_inhibitor(&self.surface, &qh, ()));
            } else {
                if let Some(active) = self.active.take() {
                    active.destroy();
                }
                if let Some(awake) = self.awake.take() {
                    awake.destroy();
                }
            }
            if let Err(e) = self.connection.flush() {
                warn!("could not change the shortcut lock: {e}");
            }
        }
    }

    #[derive(Default)]
    enum Status {
        #[default]
        Untried,
        Ready(Box<Lock>),
        Unavailable,
    }

    pub fn plugin(app: &mut App) {
        app.insert_non_send(Status::default())
            .add_systems(Update, update);
    }

    fn update(
        mut state: NonSendMut<Status>,
        scene: Res<State<Scene>>,
        window: Query<&RawHandleWrapper, With<PrimaryWindow>>,
        mut report: ResMut<ShortcutLock>,
        (mut playing, mut active): (Local<f32>, Local<bool>),
        time: Res<Time<Real>>,
    ) {
        let mut events = Events::default();
        let Ok(handle) = window.single() else {
            *state = Status::Untried;
            return;
        };
        if matches!(*state, Status::Untried) {
            *state = match Lock::connect(handle) {
                Ok(lock) => Status::Ready(Box::new(lock)),
                Err(e) => {
                    warn!("desktop shortcuts cannot be blocked: {e}");
                    Status::Unavailable
                }
            };
        }
        if let Status::Ready(lock) = &mut *state {
            lock.set(scene.in_game());
            if let Err(e) = lock.queue.dispatch_pending(&mut events) {
                warn!("the shortcut lock stopped working: {e}");
                *state = Status::Unavailable;
            }
        }

        // Every game asks anew, so every game needs a fresh yes.
        if scene.in_game() {
            *playing += time.delta_secs();
            *active = events.active.unwrap_or(*active);
        } else {
            (*playing, *active) = (0.0, false);
        }
        let broken = matches!(*state, Status::Unavailable);
        if let Some(verdict) = judge(*playing, *active, broken) {
            report.set_if_neq(verdict);
        }
    }
}

/// What to tell the parents, once it is clear. The desktop gets two seconds to
/// answer, and it may change its mind during a game.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))] // only Wayland has this lock
fn judge(playing: f32, active: bool, broken: bool) -> Option<ShortcutLock> {
    if broken || (playing > 2.0 && !active) {
        Some(ShortcutLock::Fails)
    } else if active {
        Some(ShortcutLock::Works)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_unbroken_five_second_hold_exits() {
        let mut hold = EscHold::default();
        for _ in 0..49 {
            assert!(!hold.tick(true, 0.1));
        }
        hold.tick(false, 0.1);
        for _ in 0..49 {
            assert!(!hold.tick(true, 0.1));
        }
        assert!((0..3).any(|_| hold.tick(true, 0.1)));
    }

    #[test]
    fn parents_hear_about_a_lost_lock() {
        assert_eq!(judge(0.0, false, false), None);
        assert_eq!(judge(1.0, false, false), None);
        assert_eq!(judge(1.0, true, false), Some(ShortcutLock::Works));
        // Withdrawn or never granted.
        assert_eq!(judge(9.0, false, false), Some(ShortcutLock::Fails));
        assert_eq!(judge(9.0, true, true), Some(ShortcutLock::Fails));
    }

    #[test]
    fn keeping_esc_down_fires_only_once() {
        let mut hold = EscHold::default();
        let fired = (0..300).filter(|_| hold.tick(true, 0.1)).count();
        assert_eq!(fired, 1);
    }
}
