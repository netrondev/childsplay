//! Particles, plus [`Kit`]: the handful of things every game needs.

use crate::{
    Scene, View,
    art::{Art, PALETTE, ease, flat, pick, pop_in, rnd},
    emoji::Emoji,
    sound::Play,
};
use bevy::{ecs::system::SystemParam, prelude::*};
use std::f32::consts::TAU;

/// Enough for a riot of colour without ever slowing down.
const MAX_PARTICLES: usize = 2200;
/// Trails stop here, so that there is always room for what a press sets off.
const MAX_TRAILS: usize = 800;

#[derive(Component)]
pub struct Particle {
    pub vel: Vec2,
    pub gravity: f32,
    /// How quickly it slows down.
    pub drag: f32,
    pub spin: f32,
    pub life: f32,
    pub age: f32,
}

/// Springs into view when it appears.
#[derive(Component, Default)]
pub struct PopIn {
    pub delay: f32,
    age: f32,
}

impl PopIn {
    pub fn after(delay: f32) -> Self {
        Self { delay, age: 0.0 }
    }
}

/// Wobbles when poked: set `kick` to 1.
#[derive(Component, Default)]
pub struct Jelly {
    pub kick: f32,
    age: f32,
}

impl Jelly {
    pub fn poke(&mut self) {
        *self = Self {
            kick: 1.0,
            age: 0.0,
        };
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (move_particles, pop_things_in, wobble, grow_ripples),
    )
    .add_systems(Update, clear.run_if(state_changed::<Scene>));
}

/// Leftovers from one screen must not drift into the next.
fn clear(mut commands: Commands, old: Query<Entity, Or<(With<Particle>, With<Ripple>)>>) {
    for entity in &old {
        commands.entity(entity).try_despawn();
    }
}

fn move_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut particles: Query<(Entity, &mut Particle, &mut Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs();
    for (entity, mut p, mut at, mut sprite) in &mut particles {
        p.age += dt;
        if p.age >= p.life {
            commands.entity(entity).try_despawn();
            continue;
        }
        let slow = 1.0 - ease(p.drag, dt);
        p.vel = p.vel * slow - Vec2::Y * p.gravity * dt;
        at.translation += (p.vel * dt).extend(0.0);
        at.rotate_z(p.spin * dt);
        let left = 1.0 - p.age / p.life;
        at.scale = flat(0.35 + 0.65 * left);
        sprite.color.set_alpha((left * 2.5).min(1.0));
    }
}

fn pop_things_in(
    mut commands: Commands,
    time: Res<Time>,
    mut things: Query<(Entity, &mut PopIn, &mut Transform)>,
) {
    for (entity, mut pop, mut at) in &mut things {
        pop.age += time.delta_secs();
        let t = (pop.age - pop.delay) / 0.3;
        at.scale = flat(if t <= 0.0 { 0.0 } else { pop_in(t).max(0.0) });
        if t >= 1.0 {
            at.scale = Vec3::ONE;
            commands.entity(entity).try_remove::<PopIn>();
        }
    }
}

fn wobble(time: Res<Time>, mut things: Query<(&mut Jelly, &mut Transform), Without<PopIn>>) {
    for (mut jelly, mut at) in &mut things {
        if jelly.kick <= 0.0 {
            continue;
        }
        jelly.age += time.delta_secs();
        let s = jelly.kick * (-jelly.age * 5.0).exp() * (jelly.age * 22.0).sin() * 0.15;
        at.scale = Vec3::new(1.0 + s, 1.0 - s, 1.0);
        if jelly.age > 1.0 {
            jelly.kick = 0.0;
            at.scale = Vec3::ONE;
        }
    }
}

/// Everything a game needs to put things on screen and make noise.
#[derive(SystemParam)]
pub struct Kit<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub art: Res<'w, Art>,
    pub view: Res<'w, View>,
    pub time: Res<'w, Time>,
    sounds: MessageWriter<'w, Play>,
    particles: Query<'w, 's, (), With<Particle>>,
}

impl Kit<'_, '_> {
    pub fn play(&mut self, sound: Play) {
        self.sounds.write(sound);
    }

    pub fn dt(&self) -> f32 {
        self.time.delta_secs()
    }

    /// A random spot that is comfortably on screen.
    pub fn spot(&self) -> Vec2 {
        let h = self.view.half - Vec2::new(160.0, 150.0);
        Vec2::new(rnd(-h.x, h.x), rnd(-h.y, h.y))
    }

    fn has_room(&self, n: usize) -> bool {
        self.particles.iter().count() + n <= MAX_PARTICLES
    }

    /// One dot of a trail: pretty, but the first to go when it gets busy.
    pub fn trail(&mut self, pos: Vec2, z: f32, sprite: Sprite, vel: Vec2, life: f32) {
        if self.particles.iter().count() < MAX_TRAILS {
            self.particle_with(pos, z, sprite, Particle::new(vel, life));
        }
    }

    pub fn particle_with(&mut self, pos: Vec2, z: f32, sprite: Sprite, particle: Particle) {
        if self.has_room(1) {
            let angle = if particle.spin == 0.0 {
                0.0
            } else {
                // Roughly upright, so that animals are easy to recognise.
                rnd(-0.35, 0.35)
            };
            self.commands.spawn((
                particle,
                sprite,
                Transform::from_translation(pos.extend(z))
                    .with_rotation(Quat::from_rotation_z(angle)),
            ));
        }
    }

    /// Glowing dots flying outwards.
    pub fn burst(&mut self, pos: Vec2, n: usize, speed: f32, color: Color) {
        if !self.has_room(n) {
            return;
        }
        for _ in 0..n {
            let dir = Vec2::from_angle(rnd(0.0, TAU)) * speed * rnd(0.25, 1.0);
            let sprite = self.art.shape(&self.art.dot, rnd(30.0, 80.0), color);
            let particle = Particle {
                gravity: 350.0,
                drag: 2.0,
                ..Particle::new(dir, rnd(0.5, 1.1))
            };
            self.particle_with(pos, 40.0, sprite, particle);
        }
    }

    /// A shower of paper confetti and pictures.
    pub fn confetti(&mut self, pos: Vec2, n: usize, pictures: &[Emoji]) {
        self.confetti_at(pos.extend(41.0), n, pictures);
    }

    /// Confetti at a depth, to keep it behind something.
    pub fn confetti_at(&mut self, pos: Vec3, n: usize, pictures: &[Emoji]) {
        for i in 0..n {
            let vel = Vec2::new(rnd(-650.0, 650.0), rnd(150.0, 1150.0));
            let (sprite, spin) = if i % 4 == 0 && !pictures.is_empty() {
                (
                    self.art.emoji(pick(pictures), rnd(50.0, 90.0)),
                    rnd(-4.0, 4.0),
                )
            } else {
                let mut paper = self
                    .art
                    .card(Vec2::new(rnd(14.0, 26.0), rnd(20.0, 36.0)), pick(&PALETTE));
                paper.image_mode = SpriteImageMode::Auto;
                (paper, rnd(-12.0, 12.0))
            };
            let particle = Particle {
                gravity: 1100.0,
                drag: 0.8,
                spin,
                ..Particle::new(vel, rnd(1.2, 2.2))
            };
            self.particle_with(pos.truncate(), pos.z, sprite, particle);
        }
    }

    /// A ring that grows and fades: "you touched here".
    pub fn ripple(&mut self, pos: Vec2, color: Color) {
        self.commands.spawn((
            Ripple(0.0),
            self.art.shape(&self.art.ring, 260.0, color),
            Transform::from_translation(pos.extend(39.0)).with_scale(flat(0.0)),
        ));
    }
}

impl Particle {
    pub fn new(vel: Vec2, life: f32) -> Self {
        Self {
            vel,
            life,
            gravity: 0.0,
            drag: 0.0,
            spin: 0.0,
            age: 0.0,
        }
    }
}

#[derive(Component)]
pub struct Ripple(f32);

fn grow_ripples(
    mut commands: Commands,
    time: Res<Time>,
    mut ripples: Query<(Entity, &mut Ripple, &mut Transform, &mut Sprite)>,
) {
    for (entity, mut r, mut at, mut sprite) in &mut ripples {
        r.0 += time.delta_secs() * 2.2;
        if r.0 >= 1.0 {
            commands.entity(entity).try_despawn();
            continue;
        }
        at.scale = flat(1.0 - (1.0 - r.0).powi(3));
        sprite.color.set_alpha(1.0 - r.0);
    }
}
