//! Pictures, fonts, colours and the backdrops shared by every screen.

use crate::emoji::{self, Emoji};
use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    sprite::Anchor,
    text::{FontSize, FontSource},
};
use rand::Rng;

/// Bright, friendly colours that stay distinct from one another.
pub const PALETTE: [Color; 8] = [
    Color::srgb(1.00, 0.33, 0.38), // red
    Color::srgb(1.00, 0.60, 0.20), // orange
    Color::srgb(1.00, 0.85, 0.25), // yellow
    Color::srgb(0.38, 0.85, 0.42), // green
    Color::srgb(0.20, 0.82, 0.80), // teal
    Color::srgb(0.30, 0.62, 1.00), // blue
    Color::srgb(0.65, 0.45, 1.00), // purple
    Color::srgb(1.00, 0.48, 0.78), // pink
];

/// The same colours, dark enough to read on white.
pub const INK: [Color; 8] = [
    Color::srgb(0.86, 0.13, 0.22),
    Color::srgb(0.88, 0.38, 0.00),
    Color::srgb(0.70, 0.46, 0.00),
    Color::srgb(0.10, 0.56, 0.20),
    Color::srgb(0.00, 0.50, 0.54),
    Color::srgb(0.10, 0.38, 0.86),
    Color::srgb(0.44, 0.22, 0.84),
    Color::srgb(0.84, 0.16, 0.54),
];

/// Where the tip of the arrow pointer is, with the picture from -1 to 1.
pub const ARROW_TIP: Vec2 = Vec2::new(-0.62, 0.92);

/// Wider than any screen, so scenery always reaches both edges.
pub const WIDE: f32 = 6000.0;

/// A random number. If there is no room between the two, their middle.
pub fn rnd(lo: f32, hi: f32) -> f32 {
    if lo >= hi {
        return (lo + hi) / 2.0;
    }
    rand::rng().random_range(lo..=hi)
}

pub fn pick<T: Copy>(items: &[T]) -> T {
    items[rand::rng().random_range(0..items.len())]
}

/// A pleasant, strongly saturated colour for any hue in degrees.
pub fn rainbow(hue: f32) -> Color {
    Color::hsl(hue.rem_euclid(360.0), 0.95, 0.65)
}

/// A scale for flat things. Depth must stay at 1: Bevy fixes a sprite's drawing
/// order when it first appears, and scaling depth from 0 would leave parents and
/// children at the same depth, drawn in random order. For the same reason, don't
/// change a sprite's z after spawning it.
pub fn flat(scale: f32) -> Vec3 {
    Vec3::new(scale, scale, 1.0)
}

/// Frame-rate independent smoothing factor.
pub fn ease(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}

/// 0 → 1 with a springy overshoot, for things that pop into view.
pub fn pop_in(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * t * t * t + 1.7 * t * t
}

#[derive(Resource)]
pub struct Art {
    atlas: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
    font: Handle<Font>,
    /// A lighter font, for things that should look like real programs.
    plain: Handle<Font>,
    /// Every character is equally wide, as in a code editor.
    mono: Handle<Font>,
    /// A computer's arrow pointer, with its tip at [`ARROW_TIP`].
    pub arrow: Handle<Image>,
    shadow: Handle<Image>,
    pub dot: Handle<Image>,
    pub ring: Handle<Image>,
    pub bubble: Handle<Image>,
    pub disc: Handle<Image>,
    /// A rainbow standing on the bottom edge, filling the lower half.
    pub rainbow: Handle<Image>,
    card: Handle<Image>,
    sky: Handle<Image>,
}

impl Art {
    /// A picture that fits in a `size` × `size` square.
    pub fn emoji(&self, e: Emoji, size: f32) -> Sprite {
        let mut s = Sprite::from_atlas_image(
            self.atlas.clone(),
            TextureAtlas {
                layout: self.layout.clone(),
                index: e.0,
            },
        );
        s.custom_size = Some(Vec2::splat(size));
        s
    }

    pub fn shape(&self, image: &Handle<Image>, size: f32, color: Color) -> Sprite {
        Sprite {
            image: image.clone(),
            color,
            custom_size: Some(Vec2::splat(size)),
            ..default()
        }
    }

    /// A rounded rectangle of any size.
    pub fn card(&self, size: Vec2, color: Color) -> Sprite {
        Sprite {
            image: self.card.clone(),
            color,
            custom_size: Some(size),
            image_mode: SpriteImageMode::Sliced(TextureSlicer {
                border: BorderRect::all(60.0),
                max_corner_scale: (size.min_element() / 160.0).min(1.0),
                ..default()
            }),
            ..default()
        }
    }

    /// A card with corners of exactly this radius.
    pub fn panel(&self, size: Vec2, radius: f32, color: Color) -> Sprite {
        if radius <= 0.0 {
            return Sprite::from_color(color, size);
        }
        let mut card = self.card(size, color);
        if let SpriteImageMode::Sliced(slicer) = &mut card.image_mode {
            let most = size.min_element() / 120.0;
            slicer.max_corner_scale = (radius / 56.0).min(most);
        }
        card
    }

    /// A soft shadow to put behind a window of this size.
    pub fn shadow(&self, size: Vec2) -> Sprite {
        Sprite {
            image: self.shadow.clone(),
            color: Color::srgba(0.0, 0.0, 0.0, 0.55),
            custom_size: Some(size + Vec2::splat(90.0)),
            image_mode: SpriteImageMode::Sliced(TextureSlicer {
                border: BorderRect::all(60.0),
                max_corner_scale: 1.5,
                ..default()
            }),
            ..default()
        }
    }

    pub fn plain_font(&self) -> FontSource {
        FontSource::Handle(self.plain.clone())
    }

    pub fn mono_font(&self) -> FontSource {
        FontSource::Handle(self.mono.clone())
    }

    pub fn text(&self, text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
        (
            Text2d::new(text),
            TextFont {
                font: FontSource::Handle(self.font.clone()),
                font_size: FontSize::Px(size),
                ..default()
            },
            TextColor(color),
            TextLayout::justify(Justify::Center),
        )
    }

    /// A colour that fades away towards the bottom.
    pub fn fade(&self, size: Vec2, color: Color) -> Sprite {
        Sprite {
            image: self.sky.clone(),
            color,
            custom_size: Some(size),
            ..default()
        }
    }

    /// A plain backdrop fading from `top` to `bottom`.
    pub fn backdrop(&self, top: Color, bottom: Color) -> impl Bundle {
        let size = Vec2::new(WIDE, 1100.0);
        (
            Sprite {
                color: bottom,
                custom_size: Some(size),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, -100.0),
            children![(
                Sprite {
                    image: self.sky.clone(),
                    color: top,
                    custom_size: Some(size),
                    ..default()
                },
                Transform::from_xyz(0.0, 0.0, 0.1),
            )],
        )
    }
}

/// A coloured block anchored at its bottom centre, for ground and roads.
pub fn block(size: Vec2, color: Color) -> impl Bundle {
    (
        Sprite {
            color,
            custom_size: Some(size),
            ..default()
        },
        Anchor::BOTTOM_CENTER,
    )
}

pub fn plugin(app: &mut App) {
    app.add_systems(PreStartup, load);
}

fn load(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut fonts: ResMut<Assets<Font>>,
) {
    let atlas = Image::from_buffer(
        include_bytes!("../assets/atlas.png"),
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        RenderAssetUsages::RENDER_WORLD,
    )
    .expect("the built-in atlas is a valid PNG");
    let cell = emoji::CELL;
    let pad = emoji::PADDING;
    let layout = TextureAtlasLayout::from_grid(
        UVec2::splat(cell),
        emoji::COLUMNS,
        emoji::ROWS,
        Some(UVec2::splat(pad * 2)),
        Some(UVec2::splat(pad)),
    );

    commands.insert_resource(Art {
        atlas: images.add(with_mipmaps(atlas)),
        layout: layouts.add(layout),
        font: fonts.add(Font::from_bytes(
            include_bytes!("../assets/Lato-Black.ttf").to_vec(),
        )),
        plain: fonts.add(Font::from_bytes(
            include_bytes!("../assets/Lato-Bold.ttf").to_vec(),
        )),
        mono: fonts.add(Font::from_bytes(
            include_bytes!("../assets/JetBrainsMono-SemiBold.ttf").to_vec(),
        )),
        arrow: images.add(paint(256, arrow_pixel)),
        shadow: images.add(paint(128, |p| {
            let q = (p.abs() - Vec2::splat(0.1)).max(Vec2::ZERO).length();
            [1.0, 1.0, 1.0, smooth(0.9, 0.1, q).powf(1.5)]
        })),
        // Soft glow used for particles.
        dot: images.add(paint(128, |p| {
            [1.0, 1.0, 1.0, (1.0 - p.length()).max(0.0).powf(1.6)]
        })),
        ring: images.add(paint(256, |p| {
            [1.0, 1.0, 1.0, smooth(0.10, 0.06, (p.length() - 0.86).abs())]
        })),
        disc: images.add(paint(256, |p| {
            [1.0, 1.0, 1.0, smooth(0.99, 0.96, p.length())]
        })),
        rainbow: images.add(paint(1024, rainbow_pixel)),
        bubble: images.add(paint(512, bubble_pixel)),
        card: images.add(paint(256, |p| {
            let q = (p.abs() - Vec2::splat(0.54)).max(Vec2::ZERO).length() - 0.44;
            [1.0, 1.0, 1.0, smooth(0.01, -0.01, q)]
        })),
        // Opaque at the top, clear at the bottom.
        sky: images.add(paint(64, |p| {
            [1.0, 1.0, 1.0, (p.y * 0.5 + 0.5).clamp(0.0, 1.0)]
        })),
    });
}

fn smooth(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn rainbow_pixel(p: Vec2) -> [f32; 4] {
    const BANDS: [Color; 6] = [
        Color::srgb(0.96, 0.26, 0.29),
        Color::srgb(1.0, 0.58, 0.18),
        Color::srgb(1.0, 0.85, 0.25),
        Color::srgb(0.40, 0.82, 0.36),
        Color::srgb(0.27, 0.62, 0.98),
        Color::srgb(0.60, 0.40, 0.92),
    ];
    let r = (p + Vec2::Y).length();
    let across = (0.985 - r) / 0.075;
    let i = (across.max(0.0) as usize).min(BANDS.len() - 1);
    // Each band is a little rounded, like the other pictures.
    let round = 1.0 - 0.10 * (2.0 * (across - i as f32) - 1.0).powi(4);
    let c = BANDS[i].to_srgba();
    let alpha = smooth(0.985, 0.978, r) * smooth(0.528, 0.535, r);
    [c.red * round, c.green * round, c.blue * round, alpha]
}

fn bubble_pixel(p: Vec2) -> [f32; 4] {
    let r = p.length();
    let inside = smooth(0.98, 0.95, r);
    let rim = r.powf(5.0) * 0.85 + 0.12;
    let shine = smooth(
        0.24,
        0.10,
        ((p - Vec2::new(-0.42, 0.46)) * Vec2::new(1.0, 1.35)).length(),
    );
    let glint = smooth(0.10, 0.04, (p - Vec2::new(0.46, -0.50)).length()) * 0.7;
    let light = shine.max(glint);
    let c = 0.82 + 0.18 * light;
    [c, c, c, inside * (rim + light).min(1.0)]
}

/// White inside with a dark edge, so that a tint colours only the inside.
fn arrow_pixel(p: Vec2) -> [f32; 4] {
    let corners = [
        ARROW_TIP,
        Vec2::new(-0.62, -0.62),
        Vec2::new(-0.27, -0.31),
        Vec2::new(-0.03, -0.88),
        Vec2::new(0.24, -0.77),
        Vec2::new(0.01, -0.21),
        Vec2::new(0.48, -0.21),
    ];
    let mut away = f32::MAX;
    let mut inside = false;
    for (i, a) in corners.iter().enumerate() {
        let b = corners[(i + 1) % corners.len()];
        let along = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
        away = away.min(p.distance(a + (b - a) * along));
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
    }
    let depth = if inside { away } else { -away };
    let white = smooth(0.0, 0.02, depth);
    let c = 0.08 + 0.92 * white;
    [c, c, c, smooth(-0.075, -0.055, depth)]
}

/// Paints a square texture from a function of position (-1..1, y up).
fn paint(size: u32, f: impl Fn(Vec2) -> [f32; 4]) -> Image {
    let half = size as f32 / 2.0;
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let p = Vec2::new((x as f32 + 0.5) / half - 1.0, 1.0 - (y as f32 + 0.5) / half);
            data.extend(f(p).map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8));
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    with_mipmaps(image)
}

/// Adds smaller copies of the image so it stays smooth when drawn small.
fn with_mipmaps(mut image: Image) -> Image {
    let size = image.texture_descriptor.size;
    let (mut w, mut h) = (size.width as usize, size.height as usize);
    let Some(mut all) = image.data.take() else {
        return image;
    };
    let mut level = all.clone();
    let mut levels = 1;
    // The atlas padding only protects neighbours for the first few levels.
    while levels < 5 && w > 1 && h > 1 {
        let (nw, nh) = (w / 2, h / 2);
        let mut next = vec![0u8; nw * nh * 4];
        for y in 0..nh {
            for x in 0..nw {
                let px = [(0, 0), (1, 0), (0, 1), (1, 1)]
                    .map(|(dx, dy)| ((y * 2 + dy) * w + x * 2 + dx) * 4)
                    .map(|i| &level[i..i + 4]);
                let alpha: u32 = px.iter().map(|p| p[3] as u32).sum();
                let out = &mut next[(y * nw + x) * 4..][..4];
                for c in 0..3 {
                    // Weight by alpha so clear pixels don't darken the edges.
                    let sum: u32 = px.iter().map(|p| p[c] as u32 * p[3] as u32).sum();
                    out[c] = sum.checked_div(alpha).unwrap_or(px[0][c] as u32) as u8;
                }
                out[3] = (alpha / 4) as u8;
            }
        }
        all.extend_from_slice(&next);
        (level, w, h) = (next, nw, nh);
        levels += 1;
    }
    image.data = Some(all);
    image.texture_descriptor.mip_level_count = levels;
    image
}
