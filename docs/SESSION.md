# How this game was made: the session

The conversation with Claude Code (Claude Opus 5.5) on 13 December 2026 that made this game.
The prompts alone are in [PROMPTS.md](PROMPTS.md).

Left out: Claude's private reasoning, system messages and the output of commands. Personal
paths and email addresses are replaced: `$SCRATCH` is a temporary folder outside the project.
Open a "Command" line to see exactly what ran.

## You

> we have two toddlers that want to smash keyboard and play with the mouse and game controllers, the problem is they keep pressing key combinations that get out of games, or they press keys that dont do anything. So I want you to build a rust bevy game that is fullscreen and we have to hold ESC for 5 seconds to get to the menu out of the actual gameplay. Then in the menu there should be a few different gameplay modes. Can you come up with 5 game play modes, ranging from bubble popping, something like frogger, mario, or just visual stimulus like colours and particles. Also some learning modes like the letters, numbers, sounds. And pointing games with the mouse.

## Claude

I'll check the toolchain and desktop environment first. Which compositor you run decides how well we can block system shortcuts.

<details><summary>Command: </summary>

```sh
cd ~/childsplay; ls -la; cargo --version; rustc --version; echo "$XDG_SESSION_TYPE $XDG_CURRENT_DESKTOP $DISPLAY $WAYLAND_DISPLAY"; cargo search bevy --limit 3; ls ~/.cargo/registry/src/*/ 2>/dev/null | grep -E '^(bevy|winit|gilrs|bevy_audio|rodio)-?[0-9.]*' | head -20; pkg-config --modversion alsa libudev wayland-client xkbcommon; which mold lld clang espeak-ng espeak piper grim gnome-screenshot spectacle import xdotool ydotool Xvfb Xephyr; nproc; free -g | head -2; df -h . | tail -1; lspci | grep -iE 'vga|3d'; xrandr 2>/dev/null | grep '*'
```

</details>

<details><summary>Command: </summary>

```sh
hyprctl version | head -5; hyprctl monitors | grep -E '^Monitor|@|scale|focused'; hyprctl activeworkspace | head -3; ls ~/.config/hypr; grep -rnE '^\s*bind' ~/.config/hypr | wc -l; grep -rnE '^\s*bind' ~/.config/hypr | head -60; ls /dev/input/js* 2>&1; R=$(ls -d ~/.cargo/registry/src/*/bevy-0.20.1); echo $R; ls $R; ls $R/examples 2>/dev/null; ls -d $(dirname $R)/{winit,wayland-client,wayland-protocols,wayland-backend,x11rb,gilrs,rodio,cpal,raw-window-handle}-[0-9]*; cat ~/.cargo/config.toml
```

</details>

*(The user declined that command. It did not run.)*

## You

> I want us to build it with rust and bevy

## Claude

Understood: Rust and Bevy. I'll leave your Hyprland config alone and get on with the build, starting with the project and its Bevy 0.20 dependency.

<details><summary>Command: Create the Rust project and fetch Bevy</summary>

```sh
cargo init --name childsplay --vcs none 2>&1 && cat >> Cargo.toml <<'EOF'
bevy = { version = "0.20.1", features = ["wav"] }
rand = "0.9"

# Fast iteration: light optimisation for our code, full for dependencies.
[profile.dev]
opt-level = 1

[profile.dev.package."*"]
opt-level = 3
EOF
cat Cargo.toml; cargo fetch 2>&1 | tail -5; cargo tree --depth 1 2>&1 | head; cargo info bevy@0.20.1 2>/dev/null | head -80
```

</details>

## Claude

Dependencies resolve. I'll compile them in the background while I check the 0.20 APIs I plan to use.

<details><summary>Command: Compile dependencies</summary>

```sh
cargo build 2>&1 | tail -15
```

</details>

<details><summary>Command: Inspect the Bevy window, text and audio APIs</summary>

```sh
cd ~/childsplay
D=$(cargo metadata --format-version 1 2>/dev/null | python3 -I -c "
import json,sys
for p in json.load(sys.stdin)['packages']:
    if p['name'] in ('bevy','bevy_window','bevy_winit','bevy_audio','bevy_text','bevy_input','bevy_sprite','bevy_sprite_render','bevy_gilrs','winit','wayland-client','wayland-protocols','wayland-backend','rodio','raw-window-handle','bevy_internal','x11rb','bevy_state'): print(p['name'],p['version'],p['manifest_path'])")
echo "$D"
p(){ echo "$D" | awk -v n=$1 '$1==n{print $3}' | head -1 | xargs dirname; }
ls $(p bevy) $(p bevy)/examples 2>/dev/null | head -60
echo ---WINDOW; grep -nE 'pub (struct|enum|fn|[a-z_]+:)' $(p bevy_window)/src/window.rs | head -120
echo ---TEXT; grep -rnE 'pub (struct|enum) ' $(p bevy_text)/src/text.rs; grep -nA25 'pub struct TextFont' $(p bevy_text)/src/text.rs
echo ---T2D; grep -nB12 -A3 'pub struct Text2d' $(p bevy_sprite)/src/text2d.rs
echo ---AUDIO; grep -nE 'pub (struct|enum|fn|trait|const|[a-z_]+:)' $(p bevy_audio)/src/{audio,audio_source,pitch,volume}.rs
```

</details>

<details><summary>Command: Check Bevy examples, emoji font and nested compositors</summary>

```sh
cd ~/.cargo/registry/src/index.crates.io-*/
echo ---FEAT; sed -n '/^default = /,/^]/p;/^2d = /,/^]/p;/^default_app = /,/^]/p;/^default_platform = /,/^]/p;/^audio = /,/^]/p' bevy-0.20.1/Cargo.toml; grep -nE 'system_font|^wav|^x11|^wayland' bevy-0.20.1/Cargo.toml
echo ---HEADLESS; cat bevy-0.20.1/examples/app/headless_renderer.rs | sed -n '1,130p'
echo ---SHOT; cat bevy-0.20.1/examples/window/screenshot.rs | head -60
echo ---PAD; cat bevy-0.20.1/examples/input/gamepad_input.rs
echo ---KEYS; sed -n '/pub struct KeyboardInput/,/^}/p' bevy_input-0.20.1/src/keyboard.rs
echo ---RT; grep -rn 'enum RenderTarget' -B12 -A22 bevy_camera-0.20.1/src/camera.rs
echo ---BLOOM; sed -n 1,60p bevy-0.20.1/examples/2d/bloom_2d.rs
echo ---; which weston sway cage labwc kwin_wayland mutter Hyprland; fc-list | grep -iE 'emoji|fredoka|nunito|ubuntu-?b|comic|baloo' | head; python3 -c 'import PIL; print(PIL.__version__)'
```

</details>

<details><summary>Command: Check raw window handle, text, image and Wayland protocol APIs</summary>

```sh
cd ~/.cargo/registry/src/index.crates.io-*/
cat bevy-0.20.1/examples/audio/pitch.rs 2>/dev/null | head -40
echo ---RAW; cat bevy_window-0.20.1/src/raw_handle.rs | grep -nE 'pub|unsafe' ; grep -rn 'RawHandleWrapper' bevy_winit-0.20.1/src | head
echo ---FONTSRC; sed -n 275,330p bevy_text-0.20.1/src/text.rs; sed -n 775,830p bevy_text-0.20.1/src/text.rs; sed -n 125,192p bevy_text-0.20.1/src/text.rs
echo ---SPRITE; grep -nA45 'pub struct Sprite ' bevy_sprite-0.20.1/src/sprite.rs
echo ---IMG; grep -nE 'pub fn (new|from_buffer|new_target_texture)' -A12 bevy_image-0.20.1/src/image.rs
echo ---WINIT; ls bevy_winit-0.20.1/src; grep -nE 'pub (struct|static|fn)|thread_local' -A3 bevy_winit-0.20.1/src/{lib,system,winit_windows}.rs | head -60
echo ---PROTO; ls wayland-protocols-0.32.13/protocols/unstable | grep inhibit; grep -n inhibit -A12 wayland-protocols-0.32.13/src/wp.rs; grep -nE '^[a-z_-]+ = |^\[features' wayland-backend-0.3.17/Cargo.toml wayland-protocols-0.32.13/Cargo.toml; grep -n 'from_foreign_display' -r wayland-backend-0.3.17/src | head -4; grep -nE 'from_ptr' -r wayland-backend-0.3.17/src/sys/mod.rs wayland-backend-0.3.17/src/sys/client.rs
```

</details>

<details><summary>Command: Look up the exact API signatures I need</summary>

```sh
cd ~/.cargo/registry/src/index.crates.io-*/
grep -nB3 -A10 -i 'inhibit' wayland-protocols-0.32.13/src/wp.rs | head -40
sed -n 775,800p bevy_text-0.20.1/src/text.rs; sed -n 130,150p bevy_text-0.20.1/src/text.rs; sed -n 230,250p bevy_text-0.20.1/src/text.rs
grep -nA40 'pub struct Sprite ' bevy_sprite-0.20.1/src/sprite.rs | grep pub
grep -nE 'pub fn (new|from_buffer|new_target_texture)\(' -A12 bevy_image-0.20.1/src/image.rs
grep -n 'PlaybackSettings\|impl.*AudioSource' bevy_audio-0.20.1/src/audio_source.rs | head
sed -n '/despawn/p' bevy_state-0.20.1/src/state_scoped.rs | head -5; grep -n 'pub struct' bevy_state-0.20.1/src/state_scoped.rs
sed -n 1070,1100p bevy_window-0.20.1/src/window.rs; sed -n 1330,1380p bevy_window-0.20.1/src/window.rs | grep -v '///'
grep -nE 'pub (fn|struct)' bevy_input-0.20.1/src/gamepad.rs | sed -n 1,80p
ls ~/Documents >/dev/null; convert -list font 2>/dev/null | grep -i 'Font:' | head -0; fc-list : family | sort -u | head -60
```

</details>

## You

> Goal set: continue building out the childsplay game with different game modes. Continue until an agent rates it 10 out of 10. 
> You can use blender to develop assets. Download assets as you need them, you have no limits.

<details><summary>Command: Generate the sprite atlas and copy the font</summary>

```sh
cd ~/childsplay; mkdir -p tools assets src/modes
cat > tools/make_atlas.py <<'EOF'
#!/usr/bin/env python3
"""Renders the emoji used by the game into assets/atlas.png and src/emoji.rs.

Only needed when adding pictures. Requires Pillow and the Noto Color Emoji font.
"""
import pathlib, sys
from PIL import Image, ImageDraw, ImageFont

FONT = "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf"
ROOT = pathlib.Path(__file__).resolve().parent.parent
EMOJI = """
APPLE 🍎|BALL ⚽|CAT 🐱|DOG 🐶|ELEPHANT 🐘|FISH 🐟|GIRAFFE 🦒|HORSE 🐴|ICE_CREAM 🍦|JUICE 🧃|KANGAROO 🦘
LION 🦁|MONKEY 🐵|NOSE 👃|OCTOPUS 🐙|PIG 🐷|QUEEN 👸|RABBIT 🐰|SUN 🌞|TIGER 🐯|UMBRELLA ☔|VIOLIN 🎻
WHALE 🐳|BOX 📦|YOYO 🪀|ZEBRA 🦓|FROG 🐸|CHICK 🐤|PANDA 🐼|BEAR 🐻|UNICORN 🦄|PENGUIN 🐧|KOALA 🐨
CAR 🚗|TAXI 🚕|BUS 🚌|FIRE_TRUCK 🚒|TRACTOR 🚜|POLICE 🚓|DUCK 🦆|TURTLE 🐢|STAR ⭐|GLOW_STAR 🌟|HEART 💖
MUSHROOM 🍄|SNAIL 🐌|TREE 🌳|PINE 🌲|FLOWER 🌸|SUNFLOWER 🌻|TULIP 🌷|CLOUD ☁️|BUTTERFLY 🦋|BEE 🐝|LADYBUG 🐞
BANANA 🍌|STRAWBERRY 🍓|WATERMELON 🍉|CUPCAKE 🧁|BALLOON 🎈|TROPHY 🏆|NOTE 🎵|NOTES 🎶|DRUM 🥁|PIANO 🎹|TARGET 🎯
FIREWORKS 🎆|ROCKET 🚀|POINTER 👆|RAINBOW 🌈|ABC 🔤|NUMBERS 🔢|BUBBLES 🫧
"""
COLS, W, H = 10, 136, 128
items = [p.split() for line in EMOJI.strip().splitlines() for p in line.split("|")]
font = ImageFont.truetype(FONT, 109)
rows = -(-len(items) // COLS)
# One transparent pixel of padding stops neighbours bleeding in when scaled.
sheet = Image.new("RGBA", (COLS * (W + 2), rows * (H + 2)))
out = ["//! Generated by tools/make_atlas.py. Do not edit.\n",
       "/// A picture in the sprite atlas.",
       "#[derive(Clone, Copy, Debug, PartialEq, Eq)]",
       "pub struct Emoji(pub usize);\n",
       f"pub const COLUMNS: u32 = {COLS};", f"pub const ROWS: u32 = {rows};",
       f"pub const CELL: (u32, u32) = ({W}, {H});\n"]
for i, (name, ch) in enumerate(items):
    big = Image.new("RGBA", (300, 300))
    ImageDraw.Draw(big).text((40, 40), ch, font=font, embedded_color=True)
    box = big.getbbox()
    if box is None:
        sys.exit(f"font has no picture for {name}")
    pic = big.crop(box)
    pic.thumbnail((W, H))
    sheet.paste(pic, ((i % COLS) * (W + 2) + 1 + (W - pic.width) // 2,
                      (i // COLS) * (H + 2) + 1 + (H - pic.height) // 2))
    out.append(f"pub const {name}: Emoji = Emoji({i});")
sheet.save(ROOT / "assets/atlas.png")
(ROOT / "src/emoji.rs").write_text("\n".join(out) + "\n")
print(len(items), "pictures", sheet.size)
EOF
python3 tools/make_atlas.py
cp "$(fc-list 'Lato:style=Black' file | head -1 | sed 's/: *$//')" assets/Lato-Black.ttf; ls -la assets; ls /usr/share/doc/fonts-lato/copyright /usr/share/doc/fonts-noto-color-emoji/copyright
```

</details>

<details><summary>Command: Check for Blender, high-res emoji art and an offline voice generator</summary>

```sh
cd $SCRATCH; which blender ffmpeg sox uv pip3; blender --version 2>/dev/null | head -1
mkdir -p emoji dl; curl -sSfL -o emoji/LICENSE https://raw.githubusercontent.com/googlefonts/noto-emoji/main/LICENSE && head -3 emoji/LICENSE; curl -sSfL -o emoji/t.png https://raw.githubusercontent.com/googlefonts/noto-emoji/main/png/512/emoji_u1f34e.png && file emoji/t.png
python3 -m venv tts && tts/bin/pip -q install piper-tts 2>&1 | tail -2; tts/bin/piper --help | head -20
curl -sSfL https://huggingface.co/rhasspy/piper-voices/resolve/main/en/en_US/amy/medium/MODEL_CARD; curl -sSfL https://huggingface.co/rhasspy/piper-voices/resolve/main/en/en_US/ljspeech/high/MODEL_CARD
curl -sSfL https://huggingface.co/api/models/rhasspy/piper-voices/tree/main/en | head -c 900
```

</details>

## Claude

LJSpeech is public domain, so it's a clean choice for the voice. I'll install Piper inside the scratchpad only, and find where the emoji PNGs live now.

<details><summary>Command: Install the voice generator in scratch and locate emoji sources</summary>

```sh
cd $SCRATCH; rm -rf tts
pip3 install -q --target "$PWD/pylib" piper-tts 2>&1 | tail -3; PYTHONPATH=$PWD/pylib python3 -m piper --help 2>&1 | head -30
B=https://huggingface.co/rhasspy/piper-voices/resolve/main/en/en_US/ljspeech/high/en_US-ljspeech-high.onnx
mkdir -p voice; curl -sSfL -o voice/lj.onnx $B; curl -sSfL -o voice/lj.onnx.json $B.json; ls -la voice
curl -sSfL https://api.github.com/repos/googlefonts/noto-emoji/contents/ | python3 -I -c "import json,sys;print([x['name'] for x in json.load(sys.stdin)])"
curl -sSfL https://api.github.com/repos/googlefonts/noto-emoji/contents/png | python3 -I -c "import json,sys;print([x['name'] for x in json.load(sys.stdin)])"
curl -sSIL https://github.com/googlefonts/noto-emoji/raw/refs/heads/main/svg/emoji_u1f34e.svg | grep -i ^http
```

</details>

## You

> what is using 99% cpu?

<details><summary>Command: Show which processes are using the CPU</summary>

```sh
uptime; top -b -n 2 -d 1 -w 160 | awk '/^top/{n++} n==2' | head -25; ps -eo pid,ppid,etime,pcpu,args --sort=-pcpu | cut -c1-170 | head -15
```

</details>

<details><summary>Command: Lower the priority of my own build</summary>

```sh
renice -n 15 -p 3034353 $(pgrep -P 3034353) 2>&1 | tail -2; ps -o pid,ni,args -p 3034353 | cut -c1-80
```

</details>

## You

> okay thats fine

## Claude

Now the core of the game: art, input, the parent lock, sound and effects.

<details><summary>Command: Write the main, art, input and guard modules</summary>

```sh
cd ~/childsplay
cat > src/main.rs <<'EOF'
//! Childsplay: a fullscreen, toddler-proof collection of mini games.
//!
//! Every key, click and controller button does something nice, nothing can be
//! lost, and the only way out of a game is holding ESC for five seconds.

mod art;
mod emoji;
mod fx;
mod guard;
mod input;
mod menu;
mod modes;
mod selftest;
mod sound;

use bevy::{
    camera::ScalingMode,
    prelude::*,
    window::{CursorOptions, MonitorSelection, PresentMode, WindowMode},
};

/// Which screen is showing: the menu, or one of the games.
#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Scene {
    #[default]
    Menu,
    Bubbles,
    Sparkles,
    Frog,
    Jump,
    Catch,
    Letters,
    Numbers,
    Music,
}

/// Half the size of the visible world. Height is always 1080 units; width
/// follows the shape of the screen.
#[derive(Resource, Clone, Copy)]
pub struct View {
    pub half: Vec2,
}

impl Default for View {
    fn default() -> Self {
        Self { half: Vec2::new(960.0, 540.0) }
    }
}

#[derive(Component)]
pub struct MainCamera;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut app = App::new();

    if let Some(i) = args.iter().position(|a| a == "--selftest") {
        let dir = args.get(i + 1).cloned().unwrap_or_else(|| "selftest".into());
        selftest::build(&mut app, dir.into());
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
            primary_cursor_options: Some(CursorOptions { visible: false, ..default() }),
            // ALT+F4 and friends must not end the fun. Quit from the menu.
            close_when_requested: false,
            ..default()
        }));
    }

    app.init_state::<Scene>()
        .init_resource::<View>()
        .insert_resource(ClearColor(Color::BLACK))
        .add_plugins((
            art::plugin,
            input::plugin,
            guard::plugin,
            sound::plugin,
            fx::plugin,
            menu::plugin,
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
            scaling_mode: ScalingMode::FixedVertical { viewport_height: 1080.0 },
            ..OrthographicProjection::default_2d()
        }),
    ));
    if let Some(target) = target {
        camera.insert(target.render_target());
    }
}

fn measure_view(mut view: ResMut<View>, window: Query<&Window>) {
    if let Ok(w) = window.single()
        && w.height() > 0.0
    {
        view.half = Vec2::new(540.0 * w.width() / w.height(), 540.0);
    }
}
EOF
cat > src/art.rs <<'EOF'
//! Pictures, fonts, colours and the backdrops shared by every screen.

use crate::{
    View,
    emoji::{self, Emoji},
};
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

pub fn rnd(lo: f32, hi: f32) -> f32 {
    rand::rng().random_range(lo..=hi)
}

pub fn pick<T: Copy>(items: &[T]) -> T {
    items[rand::rng().random_range(0..items.len())]
}

/// A pleasant, strongly saturated colour for any hue in degrees.
pub fn rainbow(hue: f32) -> Color {
    Color::hsl(hue.rem_euclid(360.0), 0.95, 0.65)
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
    pub dot: Handle<Image>,
    pub ring: Handle<Image>,
    pub bubble: Handle<Image>,
    pub disc: Handle<Image>,
    card: Handle<Image>,
    sky: Handle<Image>,
}

impl Art {
    /// A picture that fits in a `size` × `size` square.
    pub fn emoji(&self, e: Emoji, size: f32) -> Sprite {
        let mut s = Sprite::from_atlas_image(
            self.atlas.clone(),
            TextureAtlas { layout: self.layout.clone(), index: e.0 },
        );
        s.custom_size = Some(Vec2::new(size, size * emoji::CELL.1 as f32 / emoji::CELL.0 as f32));
        s
    }

    pub fn shape(&self, image: &Handle<Image>, size: f32, color: Color) -> Sprite {
        Sprite { image: image.clone(), color, custom_size: Some(Vec2::splat(size)), ..default() }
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

    /// A plain backdrop fading from `top` to `bottom`.
    pub fn backdrop(&self, view: &View, top: Color, bottom: Color) -> impl Bundle {
        let size = view.half * 2.0 + Vec2::splat(40.0);
        (
            Sprite { color: bottom, custom_size: Some(size), ..default() },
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
    (Sprite { color, custom_size: Some(size), ..default() }, Anchor::BOTTOM_CENTER)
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
    let (w, h) = emoji::CELL;
    let pad = emoji::PADDING;
    let layout = TextureAtlasLayout::from_grid(
        UVec2::new(w, h),
        emoji::COLUMNS,
        emoji::ROWS,
        Some(UVec2::splat(pad * 2)),
        Some(UVec2::splat(pad)),
    );

    commands.insert_resource(Art {
        atlas: images.add(with_mipmaps(atlas)),
        layout: layouts.add(layout),
        font: fonts.add(Font::from_bytes(include_bytes!("../assets/Lato-Black.ttf").to_vec())),
        // Soft glow used for particles.
        dot: images.add(paint(128, |p| [1.0, 1.0, 1.0, (1.0 - p.length()).max(0.0).powf(1.6)])),
        ring: images.add(paint(256, |p| {
            [1.0, 1.0, 1.0, smooth(0.10, 0.06, (p.length() - 0.86).abs())]
        })),
        disc: images.add(paint(256, |p| [1.0, 1.0, 1.0, smooth(0.99, 0.96, p.length())])),
        bubble: images.add(paint(512, bubble_pixel)),
        card: images.add(paint(256, |p| {
            let q = (p.abs() - Vec2::splat(0.54)).max(Vec2::ZERO).length() - 0.44;
            [1.0, 1.0, 1.0, smooth(0.01, -0.01, q)]
        })),
        // Opaque at the top, clear at the bottom.
        sky: images.add(paint(64, |p| [1.0, 1.0, 1.0, (p.y * 0.5 + 0.5).clamp(0.0, 1.0)])),
    });
}

fn smooth(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn bubble_pixel(p: Vec2) -> [f32; 4] {
    let r = p.length();
    let inside = smooth(0.98, 0.95, r);
    let rim = r.powf(5.0) * 0.85 + 0.12;
    let shine = smooth(0.24, 0.10, ((p - Vec2::new(-0.42, 0.46)) * Vec2::new(1.0, 1.35)).length());
    let glint = smooth(0.10, 0.04, (p - Vec2::new(0.46, -0.50)).length()) * 0.7;
    let light = shine.max(glint);
    let c = 0.82 + 0.18 * light;
    [c, c, c, inside * (rim + light).min(1.0)]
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
        Extent3d { width: size, height: size, depth_or_array_layers: 1 },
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
    let Some(mut all) = image.data.take() else { return image };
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
EOF
cat > src/input.rs <<'EOF'
//! Turns every kind of mashing into one simple stream of [`Smash`]es.
//!
//! The keyboard and mouse together are one player; each controller is another.

use crate::{
    MainCamera, Scene, View,
    art::{Art, PALETTE, ease, rnd},
    emoji, selftest,
};
use bevy::{
    input::{
        ButtonState, InputSystems,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
};

/// Who did it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Who {
    Desk,
    Pad(usize),
}

impl Who {
    pub fn index(self) -> usize {
        match self {
            Who::Desk => 0,
            Who::Pad(i) => i + 1,
        }
    }

    pub fn color(self) -> Color {
        [PALETTE[2], PALETTE[5], PALETTE[7], PALETTE[3], PALETTE[1]][self.index() % 5]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Key { code: KeyCode, ch: Option<char> },
    Click,
    /// A controller button.
    Button,
    /// A controller stick pushed over, which only matters for walking games.
    Stick,
}

/// Something was pressed.
#[derive(Message, Clone, Copy, Debug)]
pub struct Smash {
    pub who: Who,
    pub kind: Kind,
    /// Where on screen this should have its effect: under the pointer, or at
    /// the spot matching the key's place on the keyboard.
    pub pos: Vec2,
    /// Set for arrows, WASD, d-pads and sticks.
    pub dir: Option<IVec2>,
}

impl Smash {
    pub fn letter(&self) -> Option<char> {
        self.ch().filter(char::is_ascii_uppercase)
    }

    pub fn digit(&self) -> Option<u32> {
        self.ch().and_then(|c| c.to_digit(10))
    }

    fn ch(&self) -> Option<char> {
        match self.kind {
            Kind::Key { ch, .. } => ch,
            _ => None,
        }
    }

    pub fn is_pointing(&self) -> bool {
        matches!(self.kind, Kind::Click | Kind::Button)
    }

    pub fn is_stick(&self) -> bool {
        self.kind == Kind::Stick
    }
}

/// A player's on-screen pointer.
#[derive(Component)]
pub struct Pointer {
    pub who: Who,
    pub pos: Vec2,
    /// Distance moved this frame.
    pub delta: Vec2,
    squash: f32,
    /// Seconds since it was last used.
    idle: f32,
}

impl Pointer {
    pub fn is_active(&self) -> bool {
        self.idle < 4.0
    }
}

/// Controllers in the order they first joined, so players keep their colour.
#[derive(Resource, Default)]
struct PadSlots(Vec<Entity>);

/// How far each player is pushing left or right, from -1 to 1.
#[derive(Resource, Default)]
pub struct Lean(Vec<(Who, f32)>);

impl Lean {
    pub fn of(&self, who: Who) -> f32 {
        self.0.iter().find(|(w, _)| *w == who).map_or(0.0, |(_, x)| *x)
    }
}

pub fn plugin(app: &mut App) {
    app.add_message::<Smash>()
        .init_resource::<PadSlots>()
        .init_resource::<Lean>()
        .add_systems(Startup, |mut commands: Commands, art: Res<Art>| {
            spawn_pointer(&mut commands, &art, Who::Desk, Vec2::ZERO);
        })
        .add_systems(
            PreUpdate,
            (move_mouse, move_pads, read_desk, read_pads).chain().after(InputSystems),
        )
        .add_systems(Update, draw_pointers);
}

fn spawn_pointer(commands: &mut Commands, art: &Art, who: Who, pos: Vec2) {
    let tint = who.color();
    commands.spawn((
        Pointer { who, pos, delta: Vec2::ZERO, squash: 0.0, idle: if who == Who::Desk { 99.0 } else { 0.0 } },
        Transform::from_translation(pos.extend(90.0)),
        Visibility::Inherited,
        children![
            (art.shape(&art.dot, 190.0, tint.with_alpha(0.55)), Transform::from_xyz(0.0, 0.0, 0.0)),
            // The fingertip sits on the pointer position.
            (art.emoji(emoji::POINTER, 110.0), Transform::from_xyz(12.0, -50.0, 0.1)),
        ],
    ));
}

fn move_mouse(
    window: Query<&Window>,
    camera: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    fake: Option<Res<selftest::FakeMouse>>,
    mut pointers: Query<&mut Pointer>,
) {
    let real = || {
        let (camera, at) = camera.single().ok()?;
        camera.viewport_to_world_2d(at, window.single().ok()?.cursor_position()?).ok()
    };
    let pos = fake.map(|f| f.0).or_else(real);
    for mut p in pointers.iter_mut().filter(|p| p.who == Who::Desk) {
        let new = pos.unwrap_or(p.pos);
        p.delta = new - p.pos;
        p.pos = new;
    }
}

fn move_pads(
    mut commands: Commands,
    art: Res<Art>,
    view: Res<View>,
    time: Res<Time>,
    mut slots: ResMut<PadSlots>,
    mut lean: ResMut<Lean>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<(Entity, &Gamepad)>,
    mut pointers: Query<&mut Pointer>,
) {
    lean.0.clear();
    let held = |a, b| keys.any_pressed([a, b]) as i32 as f32;
    let x = held(KeyCode::ArrowRight, KeyCode::KeyD) - held(KeyCode::ArrowLeft, KeyCode::KeyA);
    lean.0.push((Who::Desk, x));

    for (entity, pad) in &pads {
        let slot = slots.0.iter().position(|e| *e == entity).unwrap_or_else(|| {
            slots.0.push(entity);
            slots.0.len() - 1
        });
        let who = Who::Pad(slot);
        let push = (pad.left_stick() + pad.right_stick() + pad.dpad()).clamp_length_max(1.0);
        lean.0.push((who, push.x));

        if let Some(mut p) = pointers.iter_mut().find(|p| p.who == who) {
            let edge = view.half - Vec2::splat(30.0);
            let new = (p.pos + push * 1100.0 * time.delta_secs()).clamp(-edge, edge);
            p.delta = new - p.pos;
            p.pos = new;
        } else {
            let pos = Vec2::new(rnd(-400.0, 400.0), rnd(-200.0, 200.0));
            spawn_pointer(&mut commands, &art, who, pos);
        }
    }
}

fn read_desk(
    mut keys: MessageReader<KeyboardInput>,
    mouse: Res<ButtonInput<MouseButton>>,
    view: Res<View>,
    pointers: Query<&Pointer>,
    mut out: MessageWriter<Smash>,
) {
    for key in keys.read().filter(|k| k.state == ButtonState::Pressed && !k.repeat) {
        out.write(Smash {
            who: Who::Desk,
            kind: Kind::Key { code: key.key_code, ch: typed_char(&key.logical_key, key.key_code) },
            pos: key_spot(key.key_code).map_or_else(
                || Vec2::new(rnd(-0.8, 0.8), rnd(-0.6, 0.6)),
                |p| p * Vec2::new(0.88, 0.7),
            ) * view.half,
            dir: key_dir(key.key_code),
        });
    }
    let at = pointers.iter().find(|p| p.who == Who::Desk).map_or(Vec2::ZERO, |p| p.pos);
    for _ in mouse.get_just_pressed() {
        out.write(Smash { who: Who::Desk, kind: Kind::Click, pos: at, dir: None });
    }
}

fn read_pads(
    pads: Query<(Entity, &Gamepad)>,
    slots: Res<PadSlots>,
    pointers: Query<&Pointer>,
    mut was_pushed: Local<Vec<bool>>,
    mut out: MessageWriter<Smash>,
) {
    for (entity, pad) in &pads {
        let Some(slot) = slots.0.iter().position(|e| *e == entity) else { continue };
        let who = Who::Pad(slot);
        let pos = pointers.iter().find(|p| p.who == who).map_or(Vec2::ZERO, |p| p.pos);
        for button in pad.get_just_pressed() {
            let dir = match button {
                GamepadButton::DPadUp => Some(IVec2::Y),
                GamepadButton::DPadDown => Some(IVec2::NEG_Y),
                GamepadButton::DPadLeft => Some(IVec2::NEG_X),
                GamepadButton::DPadRight => Some(IVec2::X),
                _ => None,
            };
            let kind = if dir.is_some() { Kind::Stick } else { Kind::Button };
            out.write(Smash { who, kind, pos, dir });
        }

        if was_pushed.len() <= slot {
            was_pushed.resize(slot + 1, false);
        }
        let push = pad.left_stick() + pad.right_stick();
        // Two thresholds so a wobbly stick counts once.
        if !was_pushed[slot] && push.length() > 0.6 {
            was_pushed[slot] = true;
            let dir = if push.x.abs() > push.y.abs() {
                IVec2::new(push.x.signum() as i32, 0)
            } else {
                IVec2::new(0, push.y.signum() as i32)
            };
            out.write(Smash { who, kind: Kind::Stick, pos, dir: Some(dir) });
        } else if push.length() < 0.35 {
            was_pushed[slot] = false;
        }
    }
}

fn draw_pointers(
    time: Res<Time>,
    scene: Res<State<Scene>>,
    mut smashes: MessageReader<Smash>,
    mut pointers: Query<(&mut Pointer, &mut Transform, &mut Visibility)>,
) {
    let clicked: Vec<Who> = smashes.read().filter(|s| s.is_pointing()).map(|s| s.who).collect();
    let dt = time.delta_secs();
    // In the walking games a controller moves its animal, not a pointer.
    let walking = matches!(scene.get(), Scene::Frog | Scene::Jump);
    for (mut p, mut at, mut visible) in &mut pointers {
        let click = clicked.contains(&p.who);
        p.idle = if click || p.delta.length() > 0.5 { 0.0 } else { p.idle + dt };
        p.squash = if click { 1.0 } else { p.squash * (1.0 - ease(9.0, dt)) };
        at.translation = p.pos.extend(90.0);
        at.scale = Vec3::splat(1.0 - 0.3 * p.squash);
        let hide = (walking && p.who != Who::Desk) || !p.is_active();
        visible.set_if_neq(if hide { Visibility::Hidden } else { Visibility::Inherited });
    }
}

/// The letter or digit on a key, whatever the layout, shift or num lock say.
fn typed_char(logical: &Key, code: KeyCode) -> Option<char> {
    if let Key::Character(text) = logical
        && let Some(c) = text.chars().next().filter(char::is_ascii_alphanumeric)
    {
        return Some(c.to_ascii_uppercase());
    }
    let digit = |keys: [KeyCode; 10]| keys.iter().position(|k| *k == code);
    use KeyCode::*;
    digit([
        Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
    ])
    .or_else(|| {
        digit([
            Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7, Numpad8,
            Numpad9,
        ])
    })
    .and_then(|d| char::from_digit(d as u32, 10))
}

fn key_dir(code: KeyCode) -> Option<IVec2> {
    match code {
        KeyCode::ArrowUp | KeyCode::KeyW => Some(IVec2::Y),
        KeyCode::ArrowDown | KeyCode::KeyS => Some(IVec2::NEG_Y),
        KeyCode::ArrowLeft | KeyCode::KeyA => Some(IVec2::NEG_X),
        KeyCode::ArrowRight | KeyCode::KeyD => Some(IVec2::X),
        _ => None,
    }
}

/// Where a key sits on the keyboard, as -1..1 in both directions.
fn key_spot(code: KeyCode) -> Option<Vec2> {
    use KeyCode::*;
    let rows: [&[KeyCode]; 6] = [
        &[Escape, F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, Delete],
        &[
            Backquote, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
            Digit0, Minus, Equal, Backspace,
        ],
        &[
            Tab, KeyQ, KeyW, KeyE, KeyR, KeyT, KeyY, KeyU, KeyI, KeyO, KeyP, BracketLeft,
            BracketRight, Backslash,
        ],
        &[
            CapsLock, KeyA, KeyS, KeyD, KeyF, KeyG, KeyH, KeyJ, KeyK, KeyL, Semicolon, Quote, Enter,
        ],
        &[
            ShiftLeft, KeyZ, KeyX, KeyC, KeyV, KeyB, KeyN, KeyM, Comma, Period, Slash, ShiftRight,
            ArrowUp,
        ],
        &[
            ControlLeft, SuperLeft, AltLeft, Space, AltRight, ControlRight, ArrowLeft, ArrowDown,
            ArrowRight,
        ],
    ];
    rows.iter().enumerate().find_map(|(y, row)| {
        let x = row.iter().position(|k| *k == code)?;
        Some(Vec2::new(
            x as f32 / (row.len() - 1) as f32 * 2.0 - 1.0,
            1.0 - y as f32 / 5.0 * 2.0,
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_survive_shift_and_num_lock() {
        assert_eq!(typed_char(&Key::Character("!".into()), KeyCode::Digit1), Some('1'));
        assert_eq!(typed_char(&Key::End, KeyCode::Numpad1), Some('1'));
    }

    #[test]
    fn letters_follow_the_layout_not_the_key_position() {
        // The key right of Tab types "a" on a French keyboard.
        assert_eq!(typed_char(&Key::Character("a".into()), KeyCode::KeyQ), Some('A'));
    }

    #[test]
    fn keys_map_to_their_side_of_the_screen() {
        assert!(key_spot(KeyCode::KeyQ).unwrap().x < key_spot(KeyCode::KeyP).unwrap().x);
        assert!(key_spot(KeyCode::Digit5).unwrap().y > key_spot(KeyCode::Space).unwrap().y);
        assert_eq!(key_spot(KeyCode::MediaPlayPause), None);
    }
}
EOF
cat > src/guard.rs <<'EOF'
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
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow, RawHandleWrapper},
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

#[derive(Component)]
struct HoldPanel;

#[derive(Component)]
struct HoldDot(usize);

pub fn plugin(app: &mut App) {
    app.init_resource::<EscHold>()
        .add_systems(Startup, spawn_panel)
        .add_systems(Update, (watch_esc, draw_panel).chain())
        .add_systems(Update, hold_mouse.run_if(state_changed::<Scene>));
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
    let in_game = *scene.get() != Scene::Menu;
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
    let Ok((mut visible, mut at)) = panel.single_mut() else { return };
    let show = hold.held > SHOW_AFTER && !hold.done && *scene.get() != Scene::Menu;
    visible.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    at.translation.y = view.half.y - 90.0;
    for (dot, mut sprite) in &mut dots {
        let lit = hold.held >= (dot.0 + 1) as f32 * HOLD_SECONDS / DOTS as f32;
        sprite.color = if lit { PALETTE[3] } else { Color::srgba(1.0, 1.0, 1.0, 0.25) };
    }
}

fn hold_mouse(scene: Res<State<Scene>>, mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>) {
    if let Ok(mut cursor) = cursor.single_mut() {
        cursor.grab_mode = match scene.get() {
            Scene::Menu => CursorGrabMode::None,
            _ => CursorGrabMode::Confined,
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
    use bevy::window::WindowCloseRequested;
    use raw_window_handle::{RawDisplayHandle, RawWindowHandle};
    use wayland_client::{
        Connection, Dispatch, EventQueue, Proxy, QueueHandle,
        backend::{Backend, ObjectId},
        delegate_noop,
        globals::{GlobalListContents, registry_queue_init},
        protocol::{wl_registry, wl_seat::WlSeat, wl_surface::WlSurface},
    };
    use wayland_protocols::wp::keyboard_shortcuts_inhibit::zv1::client::{
        zwp_keyboard_shortcuts_inhibit_manager_v1::ZwpKeyboardShortcutsInhibitManagerV1 as Manager,
        zwp_keyboard_shortcuts_inhibitor_v1::{self as inhibitor, ZwpKeyboardShortcutsInhibitorV1},
    };

    struct Events;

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
            _: &mut Self,
            _: &ZwpKeyboardShortcutsInhibitorV1,
            event: inhibitor::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            match event {
                inhibitor::Event::Active => info!("desktop shortcuts are blocked"),
                inhibitor::Event::Inactive => warn!("desktop shortcuts are NOT blocked"),
                _ => {}
            }
        }
    }

    delegate_noop!(Events: ignore WlSeat);
    delegate_noop!(Events: Manager);

    struct Lock {
        connection: Connection,
        queue: EventQueue<Events>,
        seat: WlSeat,
        manager: Manager,
        surface: WlSurface,
        active: Option<ZwpKeyboardShortcutsInhibitorV1>,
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
                (Connection::from_backend(backend), id.map_err(|e| e.to_string())?)
            };
            let surface =
                WlSurface::from_id(&connection, surface_id).map_err(|e| e.to_string())?;
            let (globals, queue) =
                registry_queue_init::<Events>(&connection).map_err(|e| e.to_string())?;
            let qh = queue.handle();
            let seat = globals.bind(&qh, 1..=1, ()).map_err(|e| e.to_string())?;
            let manager = globals.bind(&qh, 1..=1, ()).map_err(|e| e.to_string())?;
            Ok(Self { connection, queue, seat, manager, surface, active: None })
        }

        fn set(&mut self, on: bool) {
            match (on, self.active.take()) {
                (true, None) => {
                    let qh = self.queue.handle();
                    self.active =
                        Some(self.manager.inhibit_shortcuts(&self.surface, &self.seat, &qh, ()));
                }
                (true, active) => self.active = active,
                (false, Some(active)) => active.destroy(),
                (false, None) => {}
            }
            if let Err(e) = self.connection.flush() {
                warn!("could not change the shortcut lock: {e}");
            }
        }
    }

    #[derive(Default)]
    enum State_ {
        #[default]
        Untried,
        Ready(Lock),
        Unavailable,
    }

    pub fn plugin(app: &mut App) {
        app.insert_non_send(State_::default()).add_systems(Update, update);
    }

    fn update(
        mut state: NonSendMut<State_>,
        scene: Res<State<Scene>>,
        window: Query<&RawHandleWrapper, With<PrimaryWindow>>,
        mut close: MessageReader<WindowCloseRequested>,
    ) {
        if close.read().count() > 0 {
            info!("ignored a request to close the window; quit from the menu");
        }
        let Ok(handle) = window.single() else {
            *state = State_::Untried;
            return;
        };
        if matches!(*state, State_::Untried) {
            *state = match Lock::connect(handle) {
                Ok(lock) => State_::Ready(lock),
                Err(e) => {
                    warn!("desktop shortcuts cannot be blocked: {e}");
                    State_::Unavailable
                }
            };
        }
        if let State_::Ready(lock) = &mut *state {
            lock.set(*scene.get() != Scene::Menu);
            if let Err(e) = lock.queue.dispatch_pending(&mut Events) {
                warn!("the shortcut lock stopped working: {e}");
                *state = State_::Unavailable;
            }
        }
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
    fn keeping_esc_down_fires_only_once() {
        let mut hold = EscHold::default();
        let fired = (0..300).filter(|_| hold.tick(true, 0.1)).count();
        assert_eq!(fired, 1);
    }
}
EOF
cat $SESSION_TMP tail -3 $SESSION_TMP
```

</details>

## Claude

The voice model works. The emoji repo has been reorganised into `2D`/`3D` folders, so I'll look in there.

<details><summary>Command: Find the high-resolution emoji files in the repo</summary>

```sh
cd $SCRATCH
L(){ curl -sSfL "https://api.github.com/repos/googlefonts/noto-emoji/contents/$1" | python3 -I -c "import json,sys;d=json.load(sys.stdin);print(len(d),[(x['name'],x['type'],x['size']) for x in d[:8]])"; }
L 2D; L 3D
curl -sSfL "https://api.github.com/repos/googlefonts/noto-emoji/git/trees/main?recursive=1" | python3 -I -c "
import json,sys
d=json.load(sys.stdin);print(d.get('truncated'))
for x in d['tree']:
    if '1f34e' in x['path']: print(x['path'],x.get('size'))"
tail -2 $SESSION_TMP
```

</details>

## Claude

The repo has 3D-rendered versions at 512px, which will look much better. I'll rebuild the atlas from those and generate the spoken clips in parallel.

<details><summary>Command: Rebuild the sprite atlas from 3D emoji art</summary>

```sh
cd ~/childsplay
python3 - <<'EOF'
import re
p='tools/make_atlas.py'; s=open(p).read()
s=s[s.index('EMOJI = """'):s.index('COLS, W, H')]
s=s.replace('RAINBOW 🌈|ABC 🔤|NUMBERS 🔢|BUBBLES 🫧','RAINBOW 🌈|ABC 🔤|NUMBERS 🔢|BUBBLES 🫧\nFOX 🦊|OWL 🦉|DINOSAUR 🦕|HEDGEHOG 🦔|CROCODILE 🐊|TRAIN 🚂|BOAT ⛵|CROWN 👑|GIFT 🎁')
head='''#!/usr/bin/env python3
"""Builds assets/atlas.png and src/emoji.rs from Google's Noto 3D emoji.

Only needed when adding pictures. Requires Pillow. Downloads are kept in the
folder given as the first argument. The art is licensed under the SIL Open Font
License 1.1 (see assets/LICENSE-noto-emoji.txt).
"""
import io, pathlib, sys, urllib.request
from PIL import Image

URL = "https://raw.githubusercontent.com/googlefonts/noto-emoji/main/3D/png/512/emoji_u{}.png"
ROOT = pathlib.Path(__file__).resolve().parent.parent
CACHE = pathlib.Path(sys.argv[1]); CACHE.mkdir(parents=True, exist_ok=True)
'''
tail='''COLS, CELL, PAD = 10, 320, 16  # padding keeps neighbours apart when scaled down
items = [p.split() for line in EMOJI.strip().splitlines() for p in line.split("|")]
rows = -(-len(items) // COLS)
step = CELL + 2 * PAD
sheet = Image.new("RGBA", (COLS * step, rows * step))
out = ["//! Generated by tools/make_atlas.py. Do not edit.\\n",
       "/// A picture in the sprite atlas.",
       "#[derive(Clone, Copy, Debug, PartialEq, Eq)]",
       "pub struct Emoji(pub usize);\\n",
       f"pub const COLUMNS: u32 = {COLS};", f"pub const ROWS: u32 = {rows};",
       f"pub const CELL: u32 = {CELL};", f"pub const PADDING: u32 = {PAD};\\n"]
for i, (name, ch) in enumerate(items):
    code = "_".join(f"{ord(c):04x}" for c in ch if ord(c) != 0xFE0F)
    file = CACHE / f"{code}.png"
    if not file.exists():
        file.write_bytes(urllib.request.urlopen(URL.format(code)).read())
    pic = Image.open(io.BytesIO(file.read_bytes())).convert("RGBA")
    pic = pic.crop(pic.getbbox())
    scale = CELL / max(pic.size)
    pic = pic.resize([max(1, round(d * scale)) for d in pic.size], Image.LANCZOS)
    sheet.paste(pic, ((i % COLS) * step + PAD + (CELL - pic.width) // 2,
                      (i // COLS) * step + PAD + (CELL - pic.height) // 2))
    out.append(f"pub const {name}: Emoji = Emoji({i});")
sheet.save(ROOT / "assets/atlas.png", optimize=True)
(ROOT / "src/emoji.rs").write_text("\\n".join(out) + "\\n")
print(len(items), "pictures", sheet.size)
'''
open(p,'w').write(head+s+tail)
EOF
S=$SCRATCH
python3 tools/make_atlas.py $S/emoji3d && cp $S/emoji/LICENSE assets/LICENSE-noto-emoji.txt; ls -la assets; python3 -c "
from PIL import Image; i=Image.open('assets/atlas.png'); b=Image.new('RGBA',i.size,(90,150,200,255)); b.alpha_composite(i); b.resize((i.width//3,i.height//3)).save('$S/atlas.png')"
```

</details>

<details><summary>Command: Generate spoken clips and check them with speech recognition</summary>

```sh
cd ~/childsplay; S=$SCRATCH
cat > tools/make_voice.py <<'EOF'
#!/usr/bin/env python3
"""Generates the spoken clips in assets/voice and src/voice_clips.rs.

Only needed when changing what is said. Requires piper-tts and ffmpeg.
Usage: make_voice.py path/to/en_US-ljspeech-high.onnx
The voice was trained on the public-domain LJ Speech recordings.
"""
import pathlib, subprocess, sys, tempfile, wave
from piper import PiperVoice, SynthesisConfig

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "assets/voice"
OUT.mkdir(parents=True, exist_ok=True)
NAMES = dict(zip("ABCDEFGHIJKLMNOPQRSTUVWXYZ",
    "eɪ biː siː diː iː ɛf dʒiː eɪtʃ aɪ dʒeɪ keɪ ɛl ɛm ɛn oʊ piː kjuː ɑːɹ ɛs tiː juː viː dʌbəljuː ɛks waɪ ziː".split()))
WORDS = {"A": "Apple", "B": "Ball", "C": "Cat", "D": "Dog", "E": "Elephant", "F": "Fish", "G": "Giraffe",
    "H": "Horse", "I": "Ice cream", "J": "Juice", "K": "Kangaroo", "L": "Lion", "M": "Monkey", "N": "Nose",
    "O": "Octopus", "P": "Pig", "Q": "Queen", "R": "Rabbit", "S": "Sun", "T": "Tiger", "U": "Umbrella",
    "V": "Violin", "W": "Whale", "X": "Box", "Y": "Yo-yo", "Z": "Zebra"}
say = {c: f"[[ˈ{NAMES[c]}]]! {w}!" for c, w in WORDS.items()}
say |= {str(i): w + "!" for i, w in enumerate(
    "Zero One Two Three Four Five Six Seven Eight Nine Ten".split())}
for w in ("Cat Dog Elephant Giraffe Horse Kangaroo Lion Monkey Octopus Pig Rabbit Tiger Whale Zebra Frog Panda Bear "
          "Unicorn Penguin Koala Duck Turtle Snail Butterfly Fox Owl Dinosaur Hedgehog Crocodile Bee Ladybug").split():
    say[w.lower()] = f"{w}!"
say |= {"chick": "Little chick!", "hooray": "Hooray!", "well_done": "Well done!", "wow": "Wow!",
        "bubbles": "Bubbles!", "sparkles": "Fireworks!", "hop": "Hop, hop, hop!", "jump": "Let's jump!",
        "catch": "Catch the animals!", "letters": "Letters!", "numbers": "Let's count!", "music": "Let's play music!"}

voice = PiperVoice.load(sys.argv[1])
lines = ["//! Generated by tools/make_voice.py. Do not edit.\n",
         "/// Every spoken clip, by name.", "pub const CLIPS: &[(&str, &[u8])] = &["]
for name, text in say.items():
    with tempfile.NamedTemporaryFile(suffix=".wav") as tmp:
        with wave.open(tmp.name, "wb") as w:
            voice.synthesize_wav(text, w, SynthesisConfig(length_scale=1.15, noise_scale=0.5))
        # Trim silence, lift the pitch slightly for a friendlier voice, even out loudness.
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", tmp.name, "-af",
            "silenceremove=start_periods=1:start_threshold=-45dB,asetrate=22050*1.08,aresample=44100,"
            "loudnorm=I=-17:TP=-2,aresample=44100,apad=pad_dur=0.05",
            "-ac", "1", "-c:a", "libvorbis", "-q:a", "4", OUT / f"{name}.ogg"], check=True)
    lines.append(f'    ("{name}", include_bytes!("../assets/voice/{name}.ogg")),')
(ROOT / "src/voice_clips.rs").write_text("\n".join(lines + ["];"]) + "\n")
print(len(say), "clips")
EOF
PYTHONPATH=$S/pylib nice python3 tools/make_voice.py $S/voice/lj.onnx 2>&1 | tail -5; du -sh assets/voice
pip3 install -q --target $S/whisper faster-whisper 2>&1 | tail -2
cat > $S/check.py <<'EOF'
import sys,glob,os
from faster_whisper import WhisperModel
m=WhisperModel("small.en",compute_type="int8",cpu_threads=4)
for f in sorted(glob.glob(sys.argv[1]+"/*.ogg")):
    s,_=m.transcribe(f,beam_size=5); print(os.path.basename(f)[:-4],'=>',"".join(x.text for x in s).strip())
EOF
PYTHONPATH=$S/whisper HF_HOME=$S/hf nice python3 $S/check.py assets/voice 2>&1 | tail -90
```

</details>

## Claude

The 3D art looks great, and Bevy has finished compiling. The speech check failed on a library mismatch, so I'll decode the audio with ffmpeg instead.

<details><summary>Command: Transcribe the clips to check pronunciation</summary>

```sh
cd ~/childsplay; S=$SCRATCH
sed -i 's/^import sys,glob,os/import sys,glob,os,subprocess,numpy as np\ndef load(f): return np.frombuffer(subprocess.run(["ffmpeg","-v","error","-i",f,"-f","f32le","-ac","1","-ar","16000","-"],capture_output=True,check=True).stdout,np.float32)/; s/transcribe(f,/transcribe(load(f),language="en",/' $S/check.py
PYTHONPATH=$S/whisper HF_HOME=$S/hf nice python3 $S/check.py assets/voice 2>&1 | tail -90 | paste -sd'|' | sed 's/|/ | /g'
```

</details>

## Claude

The check paid off: the voice was literally saying "A *exclamation* apple". It also clips soft first sounds, so "fox" was heard as "box". I'll fix both.

<details><summary>Command: Fix and re-check the spoken clips</summary>

```sh
cd ~/childsplay; S=$SCRATCH
python3 - <<'EOF'
p='tools/make_voice.py'; s=open(p).read()
s=s.replace('''f"[[ˈ{NAMES[c]}]]! {w}!" for''','''(f"[[ˈ{NAMES[c]}]]", f"{w}!") for''')
a=s.index('for name, text in say.items():'); b=s.index('    lines.append(')
s=s[:a]+'''def speak(text):
    """Speaks one phrase, as raw 16-bit samples with a little silence around it."""
    with tempfile.NamedTemporaryFile(suffix=".wav") as tmp:
        with wave.open(tmp.name, "wb") as w:
            voice.synthesize_wav(text, w, SynthesisConfig(length_scale=1.2, noise_scale=0.5))
        with wave.open(tmp.name) as w:
            return w.readframes(w.getnframes())


for name, text in say.items():
    # Letter names are phonemes, spoken apart from the word that follows.
    parts = [text] if isinstance(text, str) else text
    pause = bytes(2 * int(22050 * 0.12))
    # Trim silence gently (soft first sounds matter), lift the pitch slightly
    # for a friendlier voice, and even out the loudness.
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "s16le", "-ar", "22050", "-ac", "1", "-i", "-", "-af",
        "silenceremove=start_periods=1:start_threshold=-62dB:start_silence=0.04,asetrate=22050*1.06,"
        "aresample=44100,loudnorm=I=-17:TP=-2,aresample=44100,apad=pad_dur=0.05",
        "-ac", "1", "-c:a", "libvorbis", "-q:a", "4", OUT / f"{name}.ogg"],
        input=pause.join(map(speak, parts)), check=True)
'''+s[b:]
open(p,'w').write(s)
EOF
PYTHONPATH=$S/pylib nice python3 tools/make_voice.py $S/voice/lj.onnx 2>&1 | tail -1
PYTHONPATH=$S/whisper HF_HOME=$S/hf nice python3 $S/check.py assets/voice 2>&1 | tail -90 | paste -sd'|' | sed 's/|/ | /g'
```

</details>

## Claude

Isolated words are weak for this voice, but short sentences should come out clearly. I'll switch to "A is for apple" and "Hello, fox!", which suits toddlers better anyway.

<details><summary>Command: Regenerate clips as short sentences and re-check</summary>

```sh
cd ~/childsplay; S=$SCRATCH
python3 - <<'EOF'
p='tools/make_voice.py'; s=open(p).read()
s=s.replace('''(f"[[ˈ{NAMES[c]}]]", f"{w}!") for''','''f"[[ˈ{NAMES[c]}]] is for {w.lower()}." for''').replace('"X": "Box"','"X": "Box"')
s=s.replace('''say[w.lower()] = f"{w}!"''','''say[w.lower()] = f"Hello, {w.lower()}!"''')
s=s.replace('"Little chick!", "hooray": "Hooray!"','"Hello, little chick!", "hooray": "Hip hip, hooray!"').replace('"wow": "Wow!"','"wow": "Oh wow, look at that!"')
s=s.replace('''    # Letter names are phonemes, spoken apart from the word that follows.
    parts = [text] if isinstance(text, str) else text
    pause = bytes(2 * int(22050 * 0.12))
''','').replace('input=pause.join(map(speak, parts))','input=speak(text)')
s=s.replace('say = {c:','# "X is for box" is silly, so X gets its own line.\nsay = {c:').replace('say |= {str(i)','say["X"] = "[[ˈɛks]] is in box."\nsay |= {str(i)',1)
open(p,'w').write(s)
EOF
PYTHONPATH=$S/pylib nice python3 tools/make_voice.py $S/voice/lj.onnx 2>&1 | tail -1
PYTHONPATH=$S/whisper HF_HOME=$S/hf nice python3 $S/check.py assets/voice 2>&1 | tail -90 | paste -sd'|' | sed 's/|/ | /g'; du -sh assets/voice
```

</details>

## Claude

Nearly all clear now. A few letter names start a bit mushy (B, D, G, V, Z), so I'll compare alternative phrasings for just those.

<details><summary>Command: Compare phrasings for hard letter names</summary>

```sh
cd $SCRATCH; mkdir -p t; cat > t.py <<'EOF'
import sys,wave,re
sys.path.insert(0,'pylib')
from piper import PiperVoice, SynthesisConfig
v=PiperVoice.load('voice/lj.onnx')
W=dict(B="ball",C="cat",D="dog",G="giraffe",J="juice",O="octopus",P="pig",V="violin",Z="zebra",N="nose",L="lion",I="ice cream")
for c,w in W.items():
    for k,t in dict(plain=f"{c} is for {w}.",letter=f"Letter {c}, for {w}.",the=f"The letter {c}! {c} is for {w}.").items():
        with wave.open(f't/{c}_{k}.wav','wb') as o: v.synthesize_wav(t,o,SynthesisConfig(length_scale=1.2,noise_scale=0.4))
EOF
python3 t.py 2>/dev/null; sed 's/\*.ogg/*.wav/' check.py > check2.py; PYTHONPATH=whisper HF_HOME=hf python3 check2.py t 2>/dev/null | paste -sd'|' | sed 's/|/ | /g'
```

</details>

## Claude

Plain spelling wins clearly, because the phoneme markup was causing the mush. Locking that in, then writing sound, effects and the menu.

<details><summary>Command: Write the sound and effects modules</summary>

```sh
cd ~/childsplay; S=$SCRATCH
python3 - <<'EOF'
import re
p='tools/make_voice.py'; s=open(p).read()
s=re.sub(r'NAMES = dict\(.*?split\(\)\)\)\n','',s,flags=re.S)
s=s.replace('f"[[ˈ{NAMES[c]}]] is for {w.lower()}."','f"{c} is for {w.lower()}."')
s=s.replace('say["X"] = "[[ˈɛks]] is in box."','say["X"] = "X is in box."\n# Spell out the sound, or it is read like the article in "a ball".\nsay["A"] = "[[ˈeɪ]] is for apple."').replace('gets its own line.','gets its own line.')
open(p,'w').write(s)
EOF
PYTHONPATH=$S/pylib nice python3 tools/make_voice.py $S/voice/lj.onnx 2>&1 | tail -1
cat > src/sound.rs <<'EOF'
//! All sounds. Effects and music are synthesised at startup, so there are no
//! sound files apart from the spoken clips.
//!
//! Every musical sound is in C major pentatonic: any keys mashed together, in
//! any order, sound pleasant.

use crate::{Scene, art::rnd, voice_clips::CLIPS};
use bevy::{audio::Volume, platform::collections::HashMap, prelude::*};
use std::f32::consts::TAU;

const RATE: u32 = 44_100;
pub const NOTES: usize = 15;
/// Loudness limits, for small ears: sounds started per frame and at once.
const PER_FRAME: usize = 3;
const AT_ONCE: usize = 14;

#[derive(Message, Clone, Copy, Debug)]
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
    /// A spoken clip, cutting off whatever was being said.
    Say(&'static str),
}

#[derive(Resource)]
struct Bank {
    notes: Vec<Handle<AudioSource>>,
    drums: Vec<Handle<AudioSource>>,
    effects: HashMap<&'static str, Handle<AudioSource>>,
    voice: HashMap<&'static str, Handle<AudioSource>>,
    tune: Handle<AudioSource>,
}

/// Whether the quiet background tune plays. Toggled from the menu.
#[derive(Resource)]
pub struct MusicOn(pub bool);

#[derive(Component)]
struct Voice;

#[derive(Component)]
struct Effect;

#[derive(Component)]
struct Tune;

pub fn plugin(app: &mut App) {
    app.add_message::<Play>()
        .insert_resource(MusicOn(true))
        .add_systems(Startup, load)
        .add_systems(PostUpdate, (play, play_tune));
}

/// The frequency of a step on the pentatonic scale, starting at C4.
fn pitch(step: usize) -> f32 {
    let semitones = [0, 2, 4, 7, 9][step % 5] + 12 * (step / 5) as i32;
    261.63 * 2f32.powf(semitones as f32 / 12.0)
}

fn load(mut commands: Commands, mut sounds: ResMut<Assets<AudioSource>>) {
    let mut add = |bytes: Vec<u8>| sounds.add(AudioSource { bytes: bytes.into() });
    let notes = (0..NOTES).map(|i| add(wav(1.3, |t| music_box(pitch(i), t) * 0.5))).collect();
    let drums = vec![
        // Kick, tom, shaker, wood block.
        add(wav(0.35, |t| (TAU * (50.0 * t + 9.0 * (1.0 - (-t * 28.0).exp()))).sin() * (-t * 9.0).exp() * 0.8)),
        add(wav(0.4, |t| (TAU * (130.0 * t + 5.0 * (1.0 - (-t * 18.0).exp()))).sin() * (-t * 9.0).exp() * 0.6)),
        add(wav(0.15, |t| rnd(-0.3, 0.3) * (-t * 34.0).exp())),
        add(wav(0.15, |t| ((TAU * 880.0 * t).sin() + 0.5 * (TAU * 1320.0 * t).sin()) * (-t * 38.0).exp() * 0.4)),
    ];
    let effects = [
        ("pop", wav(0.12, |t| sweep(420.0, 1500.0, 0.09, t) * (-t * 30.0).exp() * 0.8)),
        ("boing", wav(0.5, |t| {
            let wobble = (TAU * 15.0 * t).sin() * 1.3 * (-t * 5.0).exp();
            (TAU * 210.0 * t * (1.0 + 0.6 * t) + wobble * 3.0).sin() * (-t * 6.0).exp() * 0.6
        })),
        ("honk", wav(0.42, |t| {
            let beep = |t: f32| if (0.0..0.15).contains(&t) { (t / 0.15 * 3.14).sin().sqrt() } else { 0.0 };
            let tone = |f: f32| (TAU * f * t).sin() + 0.35 * (TAU * f * 2.0 * t).sin() + 0.2 * (TAU * f * 3.0 * t).sin();
            (tone(392.0) + tone(494.0)) * (beep(t) + beep(t - 0.2)) * 0.18
        })),
        ("giggle", wav(0.5, |t| {
            let n = (t / 0.11).floor();
            let u = t - n * 0.11;
            let f = 700.0 + 90.0 * (n % 2.0) + 500.0 * u - n * 20.0;
            let voice = (TAU * f * u).sin() + 0.4 * (TAU * 2.0 * f * u).sin();
            if n < 4.0 { voice * (u / 0.11 * 3.14).sin().max(0.0) * 0.35 } else { 0.0 }
        })),
        ("splash", smooth_noise(0.5, 0.25, |t| (-t * 8.0).exp() * (t * 60.0).min(1.0) * 1.2)),
        ("firework", smooth_noise(0.9, 0.12, |t| (-t * 5.0).exp() * (t * 90.0).min(1.0) * 1.6)),
        ("chime", wav(0.9, |t| {
            (0..3).map(|i| music_box(pitch(7 + i * 2), t - i as f32 * 0.07)).sum::<f32>() * 0.3
        })),
        ("tada", wav(1.9, |t| {
            let run = (0..5).map(|i| music_box(pitch(5 + i), t - i as f32 * 0.09)).sum::<f32>();
            let chord = [5, 7, 8, 10].iter().map(|i| music_box(pitch(*i), t - 0.5)).sum::<f32>();
            (run + chord) * 0.26
        })),
    ]
    .into_iter()
    .map(|(name, bytes)| (name, add(bytes)))
    .collect();
    let voice = CLIPS.iter().map(|(name, bytes)| (*name, add(bytes.to_vec()))).collect();
    let tune = add(tune());
    commands.insert_resource(Bank { notes, drums, effects, voice, tune });
}

fn play(
    mut commands: Commands,
    bank: Res<Bank>,
    mut queue: MessageReader<Play>,
    playing: Query<(), With<Effect>>,
    speaking: Query<Entity, With<Voice>>,
) {
    let mut room = AT_ONCE.saturating_sub(playing.iter().count()).min(PER_FRAME);
    let mut say = None;
    for sound in queue.read() {
        let (handle, volume, speed) = match *sound {
            Play::Say(name) => {
                say = Some(name);
                continue;
            }
            Play::Note(i) => (Some(&bank.notes[i % NOTES]), 0.55, 1.0),
            Play::Drum(i) => (Some(&bank.drums[i % bank.drums.len()]), 0.7, 1.0),
            Play::Pop => (bank.effects.get("pop"), 0.5, rnd(0.8, 1.3)),
            Play::Boing => (bank.effects.get("boing"), 0.5, rnd(0.9, 1.25)),
            Play::Honk => (bank.effects.get("honk"), 0.4, rnd(0.85, 1.2)),
            Play::Giggle => (bank.effects.get("giggle"), 0.4, rnd(0.85, 1.25)),
            Play::Splash => (bank.effects.get("splash"), 0.4, rnd(0.8, 1.3)),
            Play::Firework => (bank.effects.get("firework"), 0.4, rnd(0.7, 1.2)),
            Play::Chime => (bank.effects.get("chime"), 0.5, 1.0),
            Play::Tada => (bank.effects.get("tada"), 0.6, 1.0),
        };
        let Some(handle) = handle.filter(|_| room > 0) else { continue };
        room -= 1;
        commands.spawn((
            Effect,
            AudioPlayer(handle.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume)).with_speed(speed),
        ));
    }
    if let Some(handle) = say.and_then(|name| bank.voice.get(name)) {
        for old in &speaking {
            commands.entity(old).despawn();
        }
        commands.spawn((
            Voice,
            AudioPlayer(handle.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(1.0)),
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
    // In the music room the children make the music.
    let want = on.0 && *scene.get() != Scene::Music;
    match (want, playing.iter().next()) {
        (true, None) => {
            commands.spawn((
                Tune,
                AudioPlayer(bank.tune.clone()),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(0.22)),
            ));
        }
        (false, Some(tune)) => commands.entity(tune).despawn(),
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
            .map(|i| ring(BASS[i], (i * 4) as f32 * BEAT) + 0.5 * ring(BASS[i] * 1.5, (i * 4 + 2) as f32 * BEAT))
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
EOF
cat > src/fx.rs <<'EOF'
//! Particles, plus [`Kit`]: the handful of things every game needs.

use crate::{
    View,
    art::{Art, PALETTE, ease, pick, pop_in, rnd},
    emoji::Emoji,
    sound::Play,
};
use bevy::{ecs::system::SystemParam, prelude::*};

/// Enough for a riot of colour without ever slowing down.
const MAX_PARTICLES: usize = 1400;

#[derive(Component)]
pub struct Particle {
    pub vel: Vec2,
    pub gravity: f32,
    /// How quickly it slows down.
    pub drag: f32,
    pub spin: f32,
    pub life: f32,
    age: f32,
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
        *self = Self { kick: 1.0, age: 0.0 };
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (move_particles, pop_things_in, wobble));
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
            commands.entity(entity).despawn();
            continue;
        }
        let slow = 1.0 - ease(p.drag, dt);
        p.vel = p.vel * slow - Vec2::Y * p.gravity * dt;
        at.translation += (p.vel * dt).extend(0.0);
        at.rotate_z(p.spin * dt);
        let left = 1.0 - p.age / p.life;
        at.scale = Vec3::splat(0.35 + 0.65 * left);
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
        let t = (pop.age - pop.delay) / 0.35;
        at.scale = Vec3::splat(if t <= 0.0 { 0.0 } else { pop_in(t).max(0.0) });
        if t >= 1.0 {
            at.scale = Vec3::ONE;
            commands.entity(entity).remove::<PopIn>();
        }
    }
}

fn wobble(time: Res<Time>, mut things: Query<(&mut Jelly, &mut Transform), Without<PopIn>>) {
    for (mut jelly, mut at) in &mut things {
        if jelly.kick <= 0.0 {
            continue;
        }
        jelly.age += time.delta_secs();
        let s = jelly.kick * (-jelly.age * 5.0).exp() * (jelly.age * 22.0).sin() * 0.25;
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

    pub fn particle(&mut self, pos: Vec2, z: f32, sprite: Sprite, vel: Vec2, life: f32) {
        self.particle_with(pos, z, sprite, Particle::new(vel, life));
    }

    pub fn particle_with(&mut self, pos: Vec2, z: f32, sprite: Sprite, particle: Particle) {
        if self.has_room(1) {
            let angle = if particle.spin == 0.0 { 0.0 } else { rnd(0.0, 6.28) };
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
            let dir = Vec2::from_angle(rnd(0.0, 6.28)) * speed * rnd(0.25, 1.0);
            let sprite = self.art.shape(&self.art.dot, rnd(30.0, 80.0), color);
            let particle = Particle { gravity: 350.0, drag: 2.0, ..Particle::new(dir, rnd(0.5, 1.1)) };
            self.particle_with(pos, 40.0, sprite, particle);
        }
    }

    /// A shower of paper confetti and pictures.
    pub fn confetti(&mut self, pos: Vec2, n: usize, pictures: &[Emoji]) {
        for i in 0..n {
            let vel = Vec2::new(rnd(-650.0, 650.0), rnd(150.0, 1150.0));
            let (sprite, spin) = if i % 4 == 0 && !pictures.is_empty() {
                (self.art.emoji(pick(pictures), rnd(50.0, 90.0)), rnd(-4.0, 4.0))
            } else {
                let mut paper = self.art.card(Vec2::new(rnd(14.0, 26.0), rnd(20.0, 36.0)), pick(&PALETTE));
                paper.image_mode = SpriteImageMode::Auto;
                (paper, rnd(-12.0, 12.0))
            };
            let particle =
                Particle { gravity: 1100.0, drag: 0.8, spin, ..Particle::new(vel, rnd(1.2, 2.2)) };
            self.particle_with(pos, 41.0, sprite, particle);
        }
    }

    /// A ring that grows and fades: "you touched here".
    pub fn ripple(&mut self, pos: Vec2, color: Color) {
        self.commands.spawn((
            Ripple(0.0),
            self.art.shape(&self.art.ring, 260.0, color),
            Transform::from_translation(pos.extend(39.0)).with_scale(Vec3::ZERO),
        ));
    }
}

impl Particle {
    pub fn new(vel: Vec2, life: f32) -> Self {
        Self { vel, life, gravity: 0.0, drag: 0.0, spin: 0.0, age: 0.0 }
    }
}

#[derive(Component)]
pub struct Ripple(f32);

pub fn grow_ripples(
    mut commands: Commands,
    time: Res<Time>,
    mut ripples: Query<(Entity, &mut Ripple, &mut Transform, &mut Sprite)>,
) {
    for (entity, mut r, mut at, mut sprite) in &mut ripples {
        r.0 += time.delta_secs() * 2.2;
        if r.0 >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        at.scale = Vec3::splat(1.0 - (1.0 - r.0).powi(3));
        sprite.color.set_alpha(1.0 - r.0);
    }
}
EOF
sed -i 's/(move_particles, pop_things_in, wobble)/(move_particles, pop_things_in, wobble, grow_ripples)/; s/^pub fn grow_ripples/fn grow_ripples/' src/fx.rs
sed -i 's/^mod sound;/mod sound;\nmod voice_clips;/' src/main.rs
sed -i 's/emoji::CELL.1 as f32 \/ emoji::CELL.0 as f32/1.0/; s/let (w, h) = emoji::CELL;/let cell = emoji::CELL;/; s/UVec2::new(w, h),$/UVec2::splat(cell),/' src/art.rs
sed -i 's/Some(Vec2::new(size, size \* 1.0))/Some(Vec2::splat(size))/' src/art.rs; grep -n 'emoji::' src/art.rs
```

</details>

## Claude

Now the menu and all eight games.

<details><summary>Command: Write the menu and the bubbles, fireworks and catch games</summary>

```sh
cd ~/childsplay
python3 - <<'EOF'
p='src/main.rs'; s=open(p).read()
s=s.replace('''    #[default]
    Menu,''','''    /// The first frame, until pictures and sounds are ready.
    #[default]
    Loading,
    Menu,''')
open(p,'w').write(s)
p='src/guard.rs'; s=open(p).read()
s=s.replace('let in_game = *scene.get() != Scene::Menu;','let in_game = scene.in_game();').replace('&& *scene.get() != Scene::Menu;','&& scene.in_game();').replace('lock.set(*scene.get() != Scene::Menu);','lock.set(scene.in_game());').replace('''match scene.get() {
            Scene::Menu => CursorGrabMode::None,
            _ => CursorGrabMode::Confined,
        };''','''if scene.in_game() {
            CursorGrabMode::Confined
        } else {
            CursorGrabMode::None
        };''')
open(p,'w').write(s)
p='src/main.rs'; s=open(p).read()
s=s.replace('''/// Half the size of the visible''','''impl Scene {
    pub fn in_game(self) -> bool {
        !matches!(self, Scene::Loading | Scene::Menu)
    }
}

/// Half the size of the visible''')
open(p,'w').write(s)
p='src/art.rs'; s=open(p).read()
s=s.replace('''    pub fn backdrop(&self, view: &View, top: Color, bottom: Color) -> impl Bundle {
        let size = view.half * 2.0 + Vec2::splat(40.0);
''','''    pub fn backdrop(&self, top: Color, bottom: Color) -> impl Bundle {
        let size = Vec2::new(WIDE, 1100.0);
''').replace('''use crate::{
    View,
    emoji::{self, Emoji},
};''','use crate::emoji::{self, Emoji};').replace('pub fn rnd(','/// Wider than any screen, so scenery always reaches both edges.\npub const WIDE: f32 = 6000.0;\n\npub fn rnd(',1)
open(p,'w').write(s)
p='src/fx.rs'; s=open(p).read()
s=s.replace('''grow_ripples));
}''','''grow_ripples))
        .add_systems(Update, clear.run_if(state_changed::<Scene>));
}

/// Leftovers from one screen must not drift into the next.
fn clear(mut commands: Commands, old: Query<Entity, Or<(With<Particle>, With<Ripple>)>>) {
    for entity in &old {
        commands.entity(entity).despawn();
    }
}''',1).replace('use crate::{\n    View,','use crate::{\n    Scene, View,')
open(p,'w').write(s)
EOF
cat > src/menu.rs <<'EOF'
//! The grown-ups' menu: pick a game, toggle the tune, or hold to quit.

use crate::{
    Scene,
    art::{PALETTE, ease},
    emoji::{self, Emoji},
    fx::{Kit, PopIn},
    input::{Kind, Pointer, Smash},
    sound::{MusicOn, Play},
};
use bevy::{app::AppExit, prelude::*};

pub struct Game {
    pub scene: Scene,
    pub name: &'static str,
    icon: Emoji,
    /// Spoken when the game starts.
    pub hello: &'static str,
}

pub const GAMES: [Game; 8] = [
    Game { scene: Scene::Bubbles, name: "Bubbles", icon: emoji::BUBBLES, hello: "bubbles" },
    Game { scene: Scene::Sparkles, name: "Fireworks", icon: emoji::FIREWORKS, hello: "sparkles" },
    Game { scene: Scene::Frog, name: "Froggy Hop", icon: emoji::FROG, hello: "hop" },
    Game { scene: Scene::Jump, name: "Rabbit Run", icon: emoji::RABBIT, hello: "jump" },
    Game { scene: Scene::Catch, name: "Catch Me", icon: emoji::TARGET, hello: "catch" },
    Game { scene: Scene::Letters, name: "Letters", icon: emoji::ABC, hello: "letters" },
    Game { scene: Scene::Numbers, name: "Counting", icon: emoji::NUMBERS, hello: "numbers" },
    Game { scene: Scene::Music, name: "Music", icon: emoji::PIANO, hello: "music" },
];

const TILE: Vec2 = Vec2::new(380.0, 320.0);
const GAP: f32 = 36.0;
const COLUMNS: usize = 4;
const SMALL: Vec2 = Vec2::new(380.0, 92.0);
const QUIT_SECONDS: f32 = 1.5;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Start(usize),
    Music,
    Quit,
}

#[derive(Component)]
struct Button {
    action: Action,
    at: Vec2,
    size: Vec2,
}

#[derive(Component)]
struct MenuRoot;

#[derive(Component)]
struct MusicLabel;

#[derive(Component)]
struct QuitFill;

/// The highlighted button, and how long "quit" has been held.
#[derive(Resource, Default)]
struct Picked {
    index: usize,
    quit: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Picked>()
        .add_systems(Update, (|mut next: ResMut<NextState<Scene>>| next.set(Scene::Menu))
            .run_if(in_state(Scene::Loading)))
        .add_systems(OnEnter(Scene::Menu), open)
        .add_systems(Update, (choose, quit, draw).chain().run_if(in_state(Scene::Menu)));
}

fn open(mut kit: Kit, music: Res<MusicOn>) {
    let art = &kit.art;
    kit.commands.spawn((
        DespawnOnExit(Scene::Menu),
        art.backdrop(Color::srgb(0.20, 0.18, 0.46), Color::srgb(0.46, 0.28, 0.62)),
    ));
    kit.commands
        .spawn((MenuRoot, DespawnOnExit(Scene::Menu), Transform::default(), Visibility::default()))
        .with_children(|root| {
            // The title, one colour per letter.
            let title = "Childsplay";
            let widths = [66.0, 64.0, 34.0, 34.0, 64.0, 54.0, 64.0, 34.0, 60.0, 58.0];
            let mut x = -widths.iter().sum::<f32>() / 2.0;
            for (i, c) in title.chars().enumerate() {
                root.spawn((
                    art.text(c, 120.0, PALETTE[i % PALETTE.len()]),
                    Transform::from_xyz(x + widths[i] / 2.0, 440.0, 1.0),
                    PopIn::after(i as f32 * 0.04),
                ));
                x += widths[i];
            }

            for (i, game) in GAMES.iter().enumerate() {
                let col = (i % COLUMNS) as f32 - (COLUMNS as f32 - 1.0) / 2.0;
                let row = (i / COLUMNS) as f32;
                let at = Vec2::new(col * (TILE.x + GAP), 185.0 - row * (TILE.y + GAP));
                root.spawn((
                    Button { action: Action::Start(i), at, size: TILE },
                    art.card(TILE, PALETTE[i]),
                    Transform::from_translation(at.extend(1.0)),
                    children![
                        (art.emoji(game.icon, 180.0), Transform::from_xyz(0.0, 38.0, 0.1)),
                        (
                            art.text(game.name, 50.0, Color::WHITE),
                            Transform::from_xyz(0.0, -104.0, 0.1)
                        ),
                    ],
                ));
            }

            let y = -410.0;
            let dark = Color::srgba(0.0, 0.0, 0.0, 0.35);
            let left = Vec2::new(-(TILE.x + GAP) / 2.0, y);
            root.spawn((
                Button { action: Action::Music, at: left, size: SMALL },
                art.card(SMALL, dark),
                Transform::from_translation(left.extend(1.0)),
                children![(
                    MusicLabel,
                    art.text(music_label(music.0), 36.0, Color::WHITE),
                    Transform::from_xyz(0.0, 0.0, 0.2)
                )],
            ));
            let right = Vec2::new(-left.x, y);
            root.spawn((
                Button { action: Action::Quit, at: right, size: SMALL },
                art.card(SMALL, dark),
                Transform::from_translation(right.extend(1.0)),
                children![
                    (QuitFill, art.card(SMALL, PALETTE[0]), Transform::from_xyz(0.0, 0.0, 0.1)),
                    (
                        art.text("Hold to quit", 36.0, Color::WHITE),
                        Transform::from_xyz(0.0, 0.0, 0.2)
                    ),
                ],
            ));
            root.spawn((
                art.text(
                    "Grown-ups: in a game, hold ESC for 5 seconds to come back here",
                    32.0,
                    Color::srgba(1.0, 1.0, 1.0, 0.8),
                ),
                Transform::from_xyz(0.0, -500.0, 1.0),
            ));
        });
}

fn music_label(on: bool) -> &'static str {
    if on { "Tune: on" } else { "Tune: off" }
}

fn choose(
    mut kit: Kit,
    mut smashes: MessageReader<Smash>,
    pointers: Query<&Pointer>,
    buttons: Query<&Button>,
    root: Query<&Transform, With<MenuRoot>>,
    mut picked: ResMut<Picked>,
    mut music: ResMut<MusicOn>,
    mut labels: Query<&mut Text2d, With<MusicLabel>>,
    mut next: ResMut<NextState<Scene>>,
) {
    let Ok(root) = root.single() else { return };
    let under = |pos: Vec2| {
        let pos = pos / root.scale.x;
        buttons.iter().position(|b| Rect::from_center_size(b.at, b.size).contains(pos))
    };
    for pointer in pointers.iter().filter(|p| p.delta != Vec2::ZERO) {
        if let Some(i) = under(pointer.pos) {
            picked.index = i;
        }
    }

    for smash in smashes.read() {
        let press = match smash.kind {
            Kind::Click | Kind::Button => {
                let hit = under(smash.pos);
                picked.index = hit.unwrap_or(picked.index);
                hit.is_some()
            }
            Kind::Key { code, .. } => {
                matches!(code, KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space)
            }
            Kind::Stick => false,
        };
        if let Some(dir) = smash.dir.filter(|_| !smash.is_stick()) {
            picked.index = step(picked.index, dir);
            kit.play(Play::Drum(3));
        }
        match buttons.iter().nth(picked.index).map(|b| b.action).filter(|_| press) {
            Some(Action::Start(i)) => {
                next.set(GAMES[i].scene);
                kit.play(Play::Chime);
                kit.play(Play::Say(GAMES[i].hello));
                return;
            }
            Some(Action::Music) => {
                music.0 = !music.0;
                for mut label in &mut labels {
                    label.0 = music_label(music.0).into();
                }
            }
            // Quitting takes a hold; see `quit`.
            Some(Action::Quit) | None => {}
        }
    }
}

/// Moves the highlight around the grid, with the two small buttons below it.
fn step(index: usize, dir: IVec2) -> usize {
    let grid = GAMES.len();
    if index >= grid {
        return match dir {
            IVec2::Y => grid - COLUMNS + 1 + (index - grid),
            IVec2::X => grid + 1,
            IVec2::NEG_X => grid,
            _ => index,
        };
    }
    let (col, row) = (index % COLUMNS, index / COLUMNS);
    match dir {
        IVec2::X => row * COLUMNS + (col + 1) % COLUMNS,
        IVec2::NEG_X => row * COLUMNS + (col + COLUMNS - 1) % COLUMNS,
        IVec2::Y if row > 0 => index - COLUMNS,
        IVec2::NEG_Y if index + COLUMNS < grid => index + COLUMNS,
        IVec2::NEG_Y => grid + col / 2,
        _ => index,
    }
}

fn quit(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    pointers: Query<&Pointer>,
    buttons: Query<&Button>,
    root: Query<&Transform, With<MenuRoot>>,
    mut picked: ResMut<Picked>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(root) = root.single() else { return };
    let Some(button) = buttons.iter().find(|b| b.action == Action::Quit) else { return };
    let chosen = buttons.iter().nth(picked.index).is_some_and(|b| b.action == Action::Quit);
    let area = Rect::from_center_size(button.at, button.size);
    let over = pointers.iter().any(|p| area.contains(p.pos / root.scale.x));
    let held = (over && mouse.pressed(MouseButton::Left))
        || (chosen && keys.any_pressed([KeyCode::Enter, KeyCode::NumpadEnter]));
    picked.quit = if held { picked.quit + time.delta_secs() } else { 0.0 };
    if picked.quit >= QUIT_SECONDS {
        exit.write(AppExit::Success);
    }
}

fn draw(
    kit: Kit,
    picked: Res<Picked>,
    mut root: Query<&mut Transform, (With<MenuRoot>, Without<Button>)>,
    mut buttons: Query<(&Button, &mut Transform), Without<MenuRoot>>,
    mut fill: Query<(&mut Sprite, &mut Transform), (With<QuitFill>, Without<Button>, Without<MenuRoot>)>,
) {
    let width = COLUMNS as f32 * (TILE.x + GAP) + GAP;
    for mut root in &mut root {
        root.scale = Vec3::splat((kit.view.half.x * 2.0 / width).min(1.0));
    }
    let chosen = buttons.iter().nth(picked.index).map(|(b, _)| b.action);
    for (button, mut at) in &mut buttons {
        let goal = if Some(button.action) == chosen { 1.08 } else { 1.0 };
        let s = at.scale.x + (goal - at.scale.x) * ease(14.0, kit.dt());
        at.scale = Vec3::splat(s);
    }
    for (mut sprite, mut at) in &mut fill {
        let width = SMALL.x * (picked.quit / QUIT_SECONDS).min(1.0);
        sprite.custom_size = Some(Vec2::new(width.max(1.0), SMALL.y));
        sprite.color.set_alpha(if picked.quit > 0.0 { 1.0 } else { 0.0 });
        at.translation.x = (width - SMALL.x) / 2.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_reach_every_button() {
        let dirs = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y];
        let mut seen = vec![0];
        let mut i = 0;
        while i < seen.len() {
            for dir in dirs {
                let to = step(seen[i], dir);
                assert!(to < GAMES.len() + 2);
                if !seen.contains(&to) {
                    seen.push(to);
                }
            }
            i += 1;
        }
        assert_eq!(seen.len(), GAMES.len() + 2);
    }
}
EOF
cat > src/modes/mod.rs <<'EOF'
//! The games. Each one is a plugin that owns a [`Scene`](crate::Scene).

mod bubbles;
mod catch;
mod frog;
mod jump;
mod letters;
mod music;
mod numbers;
mod sparkles;

use crate::emoji::{self, Emoji};
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_plugins((
        bubbles::plugin,
        catch::plugin,
        frog::plugin,
        jump::plugin,
        letters::plugin,
        music::plugin,
        numbers::plugin,
        sparkles::plugin,
    ));
}

/// Animals that can introduce themselves, with the clip that says hello.
const ANIMALS: [(Emoji, &str); 24] = [
    (emoji::CAT, "cat"),
    (emoji::DOG, "dog"),
    (emoji::ELEPHANT, "elephant"),
    (emoji::GIRAFFE, "giraffe"),
    (emoji::HORSE, "horse"),
    (emoji::KANGAROO, "kangaroo"),
    (emoji::LION, "lion"),
    (emoji::MONKEY, "monkey"),
    (emoji::OCTOPUS, "octopus"),
    (emoji::PIG, "pig"),
    (emoji::RABBIT, "rabbit"),
    (emoji::TIGER, "tiger"),
    (emoji::ZEBRA, "zebra"),
    (emoji::FROG, "frog"),
    (emoji::PANDA, "panda"),
    (emoji::BEAR, "bear"),
    (emoji::UNICORN, "unicorn"),
    (emoji::PENGUIN, "penguin"),
    (emoji::KOALA, "koala"),
    (emoji::FOX, "fox"),
    (emoji::OWL, "owl"),
    (emoji::DINOSAUR, "dinosaur"),
    (emoji::HEDGEHOG, "hedgehog"),
    (emoji::CHICK, "chick"),
];

const TREATS: [Emoji; 8] = [
    emoji::STAR,
    emoji::STRAWBERRY,
    emoji::BANANA,
    emoji::APPLE,
    emoji::WATERMELON,
    emoji::CUPCAKE,
    emoji::HEART,
    emoji::ICE_CREAM,
];
EOF
cat > src/modes/bubbles.rs <<'EOF'
//! Bubble popping. Touching a bubble with the pointer pops it; no click
//! needed. Keys pop the bubble nearest to their place on the keyboard, or blow
//! a new one if that part of the screen is empty.

use super::ANIMALS;
use crate::{
    Scene,
    art::{PALETTE, pick, rnd},
    emoji,
    fx::{Kit, Particle, PopIn},
    input::{Pointer, Smash},
    sound::Play,
};
use bevy::prelude::*;

const PARTY_EVERY: u32 = 20;

#[derive(Component)]
struct Bubble {
    radius: f32,
    rise: f32,
    phase: f32,
    color: Color,
    inside: Option<(emoji::Emoji, &'static str)>,
}

#[derive(Component)]
struct Drift(f32);

#[derive(Resource, Default)]
struct Popped {
    count: u32,
    next: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Popped>()
        .add_systems(OnEnter(Scene::Bubbles), open)
        .add_systems(Update, (blow, float, drift_clouds, pop).chain().run_if(in_state(Scene::Bubbles)));
}

fn open(mut kit: Kit, mut popped: ResMut<Popped>) {
    *popped = Popped::default();
    let scene = DespawnOnExit(Scene::Bubbles);
    let half = kit.view.half;
    kit.commands.spawn((
        scene,
        kit.art.backdrop(Color::srgb(0.22, 0.58, 0.95), Color::srgb(0.75, 0.93, 1.0)),
    ));
    let scene = DespawnOnExit(Scene::Bubbles);
    kit.commands.spawn((
        scene,
        kit.art.emoji(emoji::SUN, 230.0),
        Transform::from_xyz(half.x - 190.0, half.y - 170.0, -90.0),
    ));
    for i in 0..7 {
        let size = rnd(240.0, 420.0);
        kit.commands.spawn((
            DespawnOnExit(Scene::Bubbles),
            Drift(rnd(12.0, 30.0)),
            kit.art.emoji(emoji::CLOUD, size),
            Transform::from_xyz(
                (i as f32 / 6.0 * 2.0 - 1.0) * half.x,
                rnd(-half.y * 0.2, half.y * 0.85),
                -80.0 + i as f32,
            ),
        ));
    }
    // Start with plenty to pop.
    for _ in 0..12 {
        let at = kit.spot();
        spawn(&mut kit, at);
    }
}

fn spawn(kit: &mut Kit, at: Vec2) {
    let radius = rnd(65.0, 135.0);
    let color = pick(&PALETTE);
    let inside = (rnd(0.0, 1.0) < 0.55).then(|| pick(&ANIMALS));
    let mut bubble = kit.commands.spawn((
        DespawnOnExit(Scene::Bubbles),
        Bubble { radius, rise: rnd(60.0, 130.0), phase: rnd(0.0, 6.28), color, inside },
        PopIn::default(),
        kit.art.shape(&kit.art.bubble, radius * 2.0, color.mix(&Color::WHITE, 0.25)),
        Transform::from_translation(at.extend(rnd(0.0, 9.0))).with_scale(Vec3::ZERO),
    ));
    if let Some((picture, _)) = inside {
        let picture = kit.art.emoji(picture, radius * 1.1);
        bubble.with_child((picture, Transform::from_xyz(0.0, 0.0, -0.005)));
    }
}

fn blow(mut kit: Kit, mut popped: ResMut<Popped>, bubbles: Query<(), With<Bubble>>) {
    popped.next -= kit.dt();
    if popped.next <= 0.0 && bubbles.iter().count() < 24 {
        popped.next = 0.4;
        let half = kit.view.half;
        let at = Vec2::new(rnd(-half.x + 120.0, half.x - 120.0), -half.y - 150.0);
        spawn(&mut kit, at);
    }
}

fn float(kit: Kit, mut bubbles: Query<(&mut Bubble, &mut Transform)>) {
    let (dt, half) = (kit.dt(), kit.view.half);
    for (mut b, mut at) in &mut bubbles {
        b.phase += dt;
        at.translation.y += b.rise * dt;
        at.translation.x += (b.phase * 1.7).sin() * 45.0 * dt;
        at.rotation = Quat::from_rotation_z((b.phase * 1.3).sin() * 0.12);
        if at.translation.y > half.y + b.radius + 20.0 {
            at.translation.y = -half.y - b.radius - 20.0;
        }
    }
}

fn drift_clouds(kit: Kit, mut clouds: Query<(&Drift, &mut Transform)>) {
    let edge = kit.view.half.x + 250.0;
    for (speed, mut at) in &mut clouds {
        at.translation.x += speed.0 * kit.dt();
        if at.translation.x > edge {
            at.translation.x = -edge;
        }
    }
}

fn pop(
    mut kit: Kit,
    mut smashes: MessageReader<Smash>,
    pointers: Query<&Pointer>,
    mut popped: ResMut<Popped>,
    bubbles: Query<(Entity, &Bubble, &Transform)>,
) {
    let mut gone: Vec<Entity> = Vec::new();
    for p in pointers.iter().filter(|p| p.is_active()) {
        let touched = bubbles
            .iter()
            .filter(|(_, b, at)| at.translation.truncate().distance(p.pos) < b.radius)
            .map(|(e, ..)| e);
        gone.extend(touched);
    }
    for smash in smashes.read().filter(|s| !s.is_stick()) {
        let near = bubbles
            .iter()
            .filter(|(e, ..)| !gone.contains(e))
            .map(|(e, b, at)| (e, at.translation.truncate().distance(smash.pos) - b.radius))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .filter(|(_, distance)| *distance < 130.0);
        match near {
            Some((e, _)) => gone.push(e),
            None => {
                spawn(&mut kit, smash.pos);
                kit.ripple(smash.pos, Color::WHITE);
                kit.play(Play::Note(popped.count as usize % 10 + 2));
            }
        }
    }
    gone.sort();
    gone.dedup();

    for (entity, bubble, at) in gone.iter().filter_map(|e| bubbles.get(*e).ok()) {
        let pos = at.translation.truncate();
        kit.commands.entity(entity).despawn();
        kit.burst(pos, 12, bubble.radius * 5.0, bubble.color.mix(&Color::WHITE, 0.4));
        kit.ripple(pos, Color::WHITE);
        kit.play(Play::Pop);
        kit.play(Play::Note(popped.count as usize % 10 + 2));
        if let Some((picture, hello)) = bubble.inside {
            let sprite = kit.art.emoji(picture, bubble.radius * 1.3);
            let hop = Particle {
                gravity: 900.0,
                spin: rnd(-1.5, 1.5),
                ..Particle::new(Vec2::new(rnd(-160.0, 160.0), 520.0), 2.2)
            };
            kit.particle_with(pos, 42.0, sprite, hop);
            if popped.count % 3 == 0 {
                kit.play(Play::Say(hello));
            }
        }
        popped.count += 1;
        if popped.count % PARTY_EVERY == 0 {
            let x = kit.view.half.x * 0.5;
            for x in [-x, 0.0, x] {
                kit.confetti(Vec2::new(x, -150.0), 30, &[emoji::STAR, emoji::HEART]);
            }
            kit.play(Play::Tada);
            kit.play(Play::Say("hooray"));
        }
    }
}
EOF
cat > src/modes/sparkles.rs <<'EOF'
//! Fireworks and glowing trails over a night sky. Pure cause and effect.

use crate::{
    Scene, MainCamera,
    art::{ease, pick, rainbow, rnd},
    emoji,
    fx::{Kit, Particle},
    input::{Pointer, Smash},
    sound::Play,
};
use bevy::{post_process::bloom::Bloom, prelude::*, render::view::Hdr};

#[derive(Component)]
struct Twinkle(f32);

#[derive(Component)]
struct Rocket {
    target: Vec2,
    hue: f32,
}

#[derive(Clone, Copy)]
enum Shape {
    Ball,
    Ring,
    Heart,
    Star,
    Spiral,
}

#[derive(Resource, Default)]
struct Show {
    hue: f32,
    /// Time until the next firework if nobody does anything.
    idle: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Show>()
        .add_systems(OnEnter(Scene::Sparkles), open)
        .add_systems(OnExit(Scene::Sparkles), |mut commands: Commands, cam: Single<Entity, With<MainCamera>>| {
            commands.entity(*cam).remove::<(Hdr, Bloom)>();
        })
        .add_systems(Update, (twinkle, launch, trails, fly).chain().run_if(in_state(Scene::Sparkles)));
}

fn open(mut kit: Kit, camera: Single<Entity, With<MainCamera>>) {
    kit.commands.entity(*camera).insert((Hdr, Bloom { intensity: 0.22, ..Bloom::NATURAL }));
    let scene = || DespawnOnExit(Scene::Sparkles);
    kit.commands.spawn((
        scene(),
        kit.art.backdrop(Color::srgb(0.015, 0.02, 0.09), Color::srgb(0.13, 0.07, 0.26)),
    ));
    let half = kit.view.half;
    for _ in 0..110 {
        let color = Color::srgb(0.9, 0.92, 1.0);
        kit.commands.spawn((
            scene(),
            Twinkle(rnd(0.0, 6.28)),
            kit.art.shape(&kit.art.dot, rnd(8.0, 24.0), color),
            Transform::from_xyz(rnd(-half.x, half.x), rnd(-half.y * 0.6, half.y), -90.0),
        ));
    }
    // A dark line of hills and trees along the bottom.
    let mut x = -half.x - 100.0;
    while x < half.x + 100.0 {
        let mut tree = kit.art.emoji(pick(&[emoji::PINE, emoji::TREE]), rnd(120.0, 230.0));
        tree.color = Color::srgb(0.10, 0.10, 0.24);
        let size = tree.custom_size.unwrap_or_default().y;
        kit.commands.spawn((
            scene(),
            tree,
            Transform::from_xyz(x, -half.y + size * 0.42, -50.0),
        ));
        x += rnd(70.0, 150.0);
    }
}

fn twinkle(time: Res<Time>, mut stars: Query<(&Twinkle, &mut Sprite)>) {
    for (t, mut sprite) in &mut stars {
        sprite.color.set_alpha(0.55 + 0.4 * (time.elapsed_secs() * 1.4 + t.0).sin());
    }
}

/// Brighter than white, so that it glows.
fn glow(hue: f32, strength: f32) -> Color {
    let c = rainbow(hue).to_linear();
    LinearRgba::rgb(c.red * strength, c.green * strength, c.blue * strength).into()
}

fn launch(mut kit: Kit, mut show: ResMut<Show>, mut smashes: MessageReader<Smash>) {
    show.hue += 12.0 * kit.dt();
    show.idle -= kit.dt();
    for smash in smashes.read() {
        show.idle = 3.0;
        show.hue += 47.0;
        let hue = show.hue;
        if smash.is_pointing() {
            explode(&mut kit, smash.pos, hue);
        } else {
            // An instant puff at the key's spot, and a rocket on its way.
            kit.burst(smash.pos, 8, 320.0, glow(hue, 1.6));
            rocket(&mut kit, smash.pos.max(Vec2::new(-9e9, -40.0)), hue);
            kit.play(Play::Note((smash.pos.x / kit.view.half.x * 5.0 + 6.0).max(0.0) as usize));
        }
    }
    if show.idle <= 0.0 {
        show.idle = 1.6;
        show.hue += 70.0;
        let at = kit.spot();
        rocket(&mut kit, Vec2::new(at.x, at.y.abs()), show.hue);
    }
}

fn rocket(kit: &mut Kit, target: Vec2, hue: f32) {
    let from = Vec2::new(target.x * 0.8, -kit.view.half.y);
    kit.commands.spawn((
        DespawnOnExit(Scene::Sparkles),
        Rocket { target, hue },
        kit.art.shape(&kit.art.dot, 60.0, glow(hue, 4.0)),
        Transform::from_translation(from.extend(30.0)),
    ));
}

fn fly(mut kit: Kit, mut rockets: Query<(Entity, &Rocket, &mut Transform)>) {
    let dt = kit.dt();
    for (entity, rocket, mut at) in &mut rockets {
        let pos = at.translation.truncate();
        let pos = pos + (rocket.target - pos) * ease(5.5, dt);
        at.translation = pos.extend(30.0);
        let spark = kit.art.shape(&kit.art.dot, rnd(14.0, 34.0), glow(40.0, 1.5));
        kit.particle(pos, 29.0, spark, Vec2::new(rnd(-40.0, 40.0), rnd(-120.0, -20.0)), 0.5);
        if pos.distance(rocket.target) < 30.0 {
            kit.commands.entity(entity).despawn();
            explode(&mut kit, pos, rocket.hue);
        }
    }
}

fn explode(kit: &mut Kit, pos: Vec2, hue: f32) {
    kit.play(Play::Firework);
    if rnd(0.0, 1.0) < 0.3 {
        kit.play(Play::Chime);
    }
    let shape = pick(&[Shape::Ball, Shape::Ball, Shape::Ring, Shape::Heart, Shape::Star, Shape::Spiral]);
    let n = 54;
    let size = rnd(480.0, 760.0);
    for i in 0..n {
        let t = i as f32 / n as f32 * std::f32::consts::TAU;
        let dir = match shape {
            Shape::Ball => Vec2::from_angle(t) * rnd(0.2, 1.0),
            Shape::Ring => Vec2::from_angle(t) * if i % 2 == 0 { 1.0 } else { 0.55 },
            Shape::Heart => {
                let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
                Vec2::new(16.0 * t.sin().powi(3), y) / 15.0
            }
            Shape::Star => Vec2::from_angle(t + 0.31) * (0.62 + 0.38 * (t * 5.0).sin()),
            Shape::Spiral => Vec2::from_angle(t * 3.0) * (0.15 + 0.85 * i as f32 / n as f32),
        };
        let color = glow(hue + if i % 3 == 0 { 45.0 } else { 0.0 }, 2.4);
        let sprite = kit.art.shape(&kit.art.dot, rnd(26.0, 48.0), color);
        let particle =
            Particle { gravity: 130.0, drag: 2.2, ..Particle::new(dir * size, rnd(1.3, 1.9)) };
        kit.particle_with(pos, 35.0, sprite, particle);
    }
}

fn trails(mut kit: Kit, show: Res<Show>, pointers: Query<&Pointer>) {
    for p in pointers.iter().filter(|p| p.delta.length() > 1.0) {
        let steps = (p.delta.length() / 14.0).ceil().min(14.0) as usize;
        for i in 0..steps {
            let at = p.pos - p.delta * (i as f32 / steps as f32);
            let hue = show.hue * 3.0 + p.who.index() as f32 * 90.0 + rnd(-25.0, 25.0);
            let sprite = kit.art.shape(&kit.art.dot, rnd(24.0, 70.0), glow(hue, 1.5));
            let drift = Vec2::new(rnd(-50.0, 50.0), rnd(-60.0, 30.0));
            kit.particle(at, 28.0, sprite, drift, rnd(0.7, 1.5));
        }
    }
}
EOF
cat > src/modes/catch.rs <<'EOF'
//! Pointing practice. Animals wander about; reach one with the pointer and it
//! giggles, says hello and joins the row of friends at the bottom.

use super::ANIMALS;
use crate::{
    Scene,
    art::{PALETTE, block, ease, pick, rnd},
    emoji::{self, Emoji},
    fx::{Jelly, Kit, PopIn},
    input::{Pointer, Smash},
    sound::Play,
};
use bevy::prelude::*;

const AT_ONCE: usize = 3;
const FRIENDS: usize = 8;
const SIZE: f32 = 230.0;

#[derive(Component)]
struct Runner {
    kind: (Emoji, &'static str),
    goal: Vec2,
    /// Can't be caught until it has fully appeared.
    age: f32,
}

#[derive(Component)]
struct Halo;

#[derive(Component)]
struct Friend {
    place: usize,
    from: Vec2,
    t: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Scene::Catch), open).add_systems(
        Update,
        (refill, wander, catch, gather).chain().run_if(in_state(Scene::Catch)),
    );
}

fn open(mut kit: Kit) {
    let scene = || DespawnOnExit(Scene::Catch);
    let half = kit.view.half;
    kit.commands.spawn((
        scene(),
        kit.art.backdrop(Color::srgb(0.98, 0.72, 0.46), Color::srgb(1.0, 0.92, 0.70)),
    ));
    // Rolling hills.
    for (x, y, size, color) in [
        (-0.6, -260.0, 1500.0, Color::srgb(0.66, 0.84, 0.42)),
        (0.7, -300.0, 1700.0, Color::srgb(0.58, 0.79, 0.38)),
        (0.0, -420.0, 2300.0, Color::srgb(0.48, 0.72, 0.34)),
    ] {
        let mut hill = kit.art.shape(&kit.art.disc, size, color);
        hill.custom_size = Some(Vec2::new(size, size * 0.5));
        kit.commands.spawn((scene(), hill, Transform::from_xyz(x * half.x, y, -70.0 - y * 0.01)));
    }
    let grass = Vec2::new(crate::art::WIDE, 190.0);
    kit.commands.spawn((
        scene(),
        block(grass, Color::srgb(0.36, 0.62, 0.30)),
        Transform::from_xyz(0.0, -half.y, -60.0),
    ));
    for i in 0..FRIENDS {
        kit.commands.spawn((
            scene(),
            kit.art.shape(&kit.art.disc, 120.0, Color::srgba(0.0, 0.0, 0.0, 0.13)),
            Transform::from_translation(seat(&kit, i).extend(-55.0)),
        ));
    }
    for (x, size) in [(-0.92, 300.0), (0.9, 340.0), (0.62, 220.0), (-0.66, 200.0)] {
        kit.commands.spawn((
            scene(),
            kit.art.emoji(emoji::TREE, size),
            Transform::from_xyz(x * half.x, -half.y + 180.0 + size * 0.42, -62.0),
        ));
    }
}

/// Where the n-th caught friend sits.
fn seat(kit: &Kit, place: usize) -> Vec2 {
    let gap = (kit.view.half.x * 2.0 / (FRIENDS as f32 + 1.0)).min(190.0);
    Vec2::new((place as f32 - (FRIENDS as f32 - 1.0) / 2.0) * gap, -kit.view.half.y + 90.0)
}

/// A place for runners: clear of the row of friends.
fn meadow(kit: &Kit) -> Vec2 {
    let at = kit.spot();
    Vec2::new(at.x, rnd(-kit.view.half.y + 360.0, kit.view.half.y - 170.0))
}

fn refill(mut kit: Kit, runners: Query<&Runner>, friends: Query<&Friend>) {
    if runners.iter().count() >= AT_ONCE {
        return;
    }
    let busy = |e: Emoji| {
        runners.iter().any(|r| r.kind.0 == e)
            || friends.iter().count() > 99
    };
    let kind = std::iter::repeat_with(|| pick(&ANIMALS)).find(|k| !busy(k.0)).unwrap_or(ANIMALS[0]);
    let at = meadow(&kit);
    let color = pick(&PALETTE).with_alpha(0.5);
    kit.commands.spawn((
        DespawnOnExit(Scene::Catch),
        Runner { kind, goal: meadow(&kit), age: 0.0 },
        PopIn::default(),
        Jelly::default(),
        kit.art.emoji(kind.0, SIZE),
        Transform::from_translation(at.extend(10.0 + rnd(0.0, 5.0))).with_scale(Vec3::ZERO),
        children![(
            Halo,
            kit.art.shape(&kit.art.dot, SIZE * 2.1, color),
            Transform::from_xyz(0.0, 0.0, -0.01)
        )],
    ));
}

fn wander(
    kit: Kit,
    mut runners: Query<(&mut Runner, &mut Transform), Without<Halo>>,
    mut halos: Query<&mut Transform, With<Halo>>,
) {
    let (dt, now) = (kit.dt(), kit.time.elapsed_secs());
    for (mut r, mut at) in &mut runners {
        r.age += dt;
        let pos = at.translation.truncate();
        if pos.distance(r.goal) < 20.0 {
            r.goal = meadow(&kit);
        }
        let pos = pos.move_towards(r.goal, 70.0 * dt);
        at.translation.x = pos.x;
        at.translation.y = pos.y;
        at.rotation = Quat::from_rotation_z((now * 4.0 + r.goal.x).sin() * 0.08);
    }
    for mut halo in &mut halos {
        halo.scale = Vec3::splat(1.0 + 0.08 * (now * 3.0).sin());
    }
}

fn catch(
    mut kit: Kit,
    mut smashes: MessageReader<Smash>,
    pointers: Query<&Pointer>,
    mut runners: Query<(Entity, &mut Runner, &mut Jelly, &Transform)>,
    friends: Query<&Friend>,
) {
    let mut places = friends.iter().count();
    for (entity, runner, _, at) in &runners {
        let pos = at.translation.truncate();
        // Generous reach: small hands, big targets.
        let hit = pointers.iter().any(|p| p.is_active() && p.pos.distance(pos) < SIZE * 0.55);
        if !hit || runner.age < 0.5 || places >= FRIENDS {
            continue;
        }
        kit.commands.entity(entity).despawn();
        kit.commands.spawn((
            DespawnOnExit(Scene::Catch),
            Friend { place: places, from: pos, t: 0.0 },
            kit.art.emoji(runner.kind.0, SIZE),
            Transform::from_translation(pos.extend(20.0)),
        ));
        places += 1;
        kit.confetti(pos, 14, &[emoji::STAR, emoji::HEART]);
        kit.ripple(pos, Color::WHITE);
        kit.play(Play::Giggle);
        kit.play(Play::Note(places + 4));
        kit.play(Play::Say(runner.kind.1));
    }
    // Buttons and keys make the animals jump for joy, as a hint where to go.
    for smash in smashes.read().filter(|s| !s.is_stick()) {
        kit.ripple(smash.pos, smash.who.color());
        kit.play(Play::Boing);
        for (_, _, mut jelly, _) in &mut runners {
            jelly.poke();
        }
    }
}

/// Caught friends fly to their seat. A full row means party time.
fn gather(mut kit: Kit, mut friends: Query<(Entity, &mut Friend, &mut Transform)>, mut party: Local<f32>) {
    let mut seated = 0;
    let now = kit.time.elapsed_secs();
    for (_, mut f, mut at) in &mut friends {
        f.t = (f.t + kit.dt() * 1.4).min(1.0);
        let k = ease(5.0, f.t) / ease(5.0, 1.0);
        let pos = f.from.lerp(seat(&kit, f.place), k) + Vec2::Y * (k * 3.14).sin() * 160.0;
        let hop = if f.t >= 1.0 { (now * 5.0 + f.place as f32).sin().abs() * 14.0 } else { 0.0 };
        at.translation = (pos + Vec2::Y * hop).extend(20.0 + f.place as f32 * 0.1);
        at.scale = Vec3::splat(1.0 + (0.58 - 1.0) * k);
        seated += (f.t >= 1.0) as usize;
    }
    if seated < FRIENDS {
        *party = 0.0;
        return;
    }
    if *party == 0.0 {
        kit.play(Play::Tada);
        kit.play(Play::Say("well_done"));
        let x = kit.view.half.x * 0.6;
        for x in [-x, 0.0, x] {
            kit.confetti(Vec2::new(x, -300.0), 34, &[emoji::STAR, emoji::HEART, emoji::BALLOON]);
        }
    }
    *party += kit.dt();
    if *party > 2.5 {
        for (entity, _, at) in &friends {
            kit.burst(at.translation.truncate(), 8, 400.0, pick(&PALETTE));
            kit.commands.entity(entity).despawn();
        }
    }
}
EOF
```

</details>

<details><summary>Command: Write the remaining games and self test, then build</summary>

```sh
cd ~/childsplay
cat > src/modes/frog.rs <<'EOF'
//! A gentle road-crossing game. Any key hops forward, arrows steer. Cars honk
//! and bounce the frog back a step, but nobody is ever hurt and nothing is
//! ever lost. Every controller that joins in gets its own animal.

use super::TREATS;
use crate::{
    Scene,
    art::{WIDE, block, pick, rnd},
    emoji::{self, Emoji},
    fx::{Kit, PopIn},
    input::{Smash, Who},
    sound::Play,
};
use bevy::prelude::*;

const ROW: f32 = 120.0;
const ROWS: i32 = 9;
const GOAL: i32 = ROWS - 1;
const PRIZES: usize = 5;
const HOPPERS: [Emoji; 5] = [emoji::FROG, emoji::CHICK, emoji::RABBIT, emoji::PENGUIN, emoji::PANDA];

#[derive(Clone, Copy, PartialEq)]
enum Lane {
    Grass,
    Road,
    River,
}

fn lane(row: i32) -> Lane {
    match row {
        1..=3 => Lane::Road,
        5..=7 => Lane::River,
        _ => Lane::Grass,
    }
}

fn row_y(row: i32) -> f32 {
    -540.0 + ROW * (row as f32 + 0.5)
}

#[derive(Component)]
struct Hopper {
    who: Who,
    row: i32,
    from: Vec2,
    to: Vec2,
    /// Progress of the current hop; 1 means standing still.
    t: f32,
    tumbling: bool,
    /// Seconds during which cars can't bump it again.
    safe: f32,
}

#[derive(Component)]
struct Traffic {
    row: i32,
    speed: f32,
    /// River animals that were already greeted swim on quietly for a while.
    greeted: f32,
}

#[derive(Component)]
struct Prize;

#[derive(Resource, Default)]
struct Score {
    prizes: usize,
    party: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Score>()
        .add_systems(OnEnter(Scene::Frog), open)
        .add_systems(Update, (drive, steer, hop, meet, celebrate).chain().run_if(in_state(Scene::Frog)));
}

fn open(mut kit: Kit, mut score: ResMut<Score>) {
    *score = Score::default();
    let scene = || DespawnOnExit(Scene::Frog);
    let half = kit.view.half;
    for row in 0..ROWS {
        let color = match lane(row) {
            Lane::Grass => Color::srgb(0.45, 0.78, 0.36),
            Lane::Road => Color::srgb(0.36, 0.38, 0.46),
            Lane::River => Color::srgb(0.27, 0.66, 0.93),
        };
        let y = row_y(row) - ROW / 2.0;
        kit.commands.spawn((
            scene(),
            block(Vec2::new(WIDE, ROW + 1.0), color),
            Transform::from_xyz(0.0, y, -50.0),
        ));
        let mut x = -half.x;
        while x < half.x + 200.0 {
            match lane(row) {
                // Dashes between the lanes.
                Lane::Road if row < 3 => {
                    kit.commands.spawn((
                        scene(),
                        kit.art.card(Vec2::new(90.0, 12.0), Color::srgba(1.0, 1.0, 1.0, 0.7)),
                        Transform::from_xyz(x, y + ROW, -48.0),
                    ));
                    x += 190.0;
                }
                Lane::Road => x += 1e6,
                Lane::River => {
                    kit.commands.spawn((
                        scene(),
                        kit.art.card(
                            Vec2::new(rnd(70.0, 150.0), 10.0),
                            Color::srgba(1.0, 1.0, 1.0, 0.28),
                        ),
                        Transform::from_xyz(x, y + rnd(20.0, 100.0), -48.0),
                    ));
                    x += rnd(150.0, 300.0);
                }
                Lane::Grass => {
                    let plant = pick(&[emoji::FLOWER, emoji::TULIP, emoji::SUNFLOWER, emoji::MUSHROOM]);
                    kit.commands.spawn((
                        scene(),
                        kit.art.emoji(plant, rnd(38.0, 60.0)),
                        Transform::from_xyz(x, y + rnd(25.0, 95.0), -47.0),
                    ));
                    x += rnd(110.0, 260.0);
                }
            }
        }
        // Kerbs and river banks.
        if row > 0 && lane(row) != lane(row - 1) {
            kit.commands.spawn((
                scene(),
                block(Vec2::new(WIDE, 14.0), Color::srgb(0.93, 0.86, 0.66)),
                Transform::from_xyz(0.0, y - 7.0, -47.5),
            ));
        }
    }

    for row in 0..ROWS {
        let (cast, speed, gap): (&[Emoji], f32, f32) = match (lane(row), row) {
            (Lane::Grass, _) => continue,
            (_, 1) => (&[emoji::CAR, emoji::TAXI], -150.0, 620.0),
            (_, 2) => (&[emoji::BUS, emoji::FIRE_TRUCK, emoji::POLICE], 190.0, 720.0),
            (_, 3) => (&[emoji::TRACTOR, emoji::TRAIN], -110.0, 680.0),
            (_, 5) => (&[emoji::TURTLE, emoji::DUCK], 80.0, 520.0),
            (_, 6) => (&[emoji::BOAT, emoji::FISH], -110.0, 560.0),
            _ => (&[emoji::WHALE, emoji::DUCK], 95.0, 600.0),
        };
        let count = ((half.x * 2.0 + 400.0) / gap).ceil() as i32;
        for i in 0..count {
            let mut sprite = kit.art.emoji(cast[i as usize % cast.len()], 128.0);
            // All the pictures face left.
            sprite.flip_x = speed > 0.0;
            kit.commands.spawn((
                scene(),
                Traffic { row, speed, greeted: 0.0 },
                sprite,
                Transform::from_xyz(
                    -half.x - 200.0 + (i as f32 + rnd(0.0, 0.25)) * gap,
                    row_y(row),
                    5.0 - row as f32 * 0.1,
                ),
            ));
        }
    }
    add_hopper(&mut kit, Who::Desk);
}

fn add_hopper(kit: &mut Kit, who: Who) {
    let x = [0.0, -240.0, 240.0, -480.0, 480.0][who.index() % 5];
    let at = Vec2::new(x, row_y(0));
    kit.commands.spawn((
        DespawnOnExit(Scene::Frog),
        Hopper { who, row: 0, from: at, to: at, t: 1.0, tumbling: false, safe: 0.0 },
        Transform::from_translation(at.extend(20.0)),
        Visibility::default(),
        children![
            (
                kit.art.shape(&kit.art.dot, 190.0, who.color().with_alpha(0.65)),
                Transform::from_xyz(0.0, 0.0, -0.1)
            ),
            (kit.art.emoji(HOPPERS[who.index() % HOPPERS.len()], 112.0), PopIn::default()),
        ],
    ));
}

fn drive(kit: Kit, mut traffic: Query<(&mut Traffic, &mut Transform)>) {
    let edge = kit.view.half.x + 200.0;
    let now = kit.time.elapsed_secs();
    for (mut t, mut at) in &mut traffic {
        t.greeted -= kit.dt();
        at.translation.x += t.speed * kit.dt();
        if at.translation.x * t.speed.signum() > edge {
            at.translation.x -= 2.0 * edge * t.speed.signum();
        }
        let phase = now * 3.0 + at.translation.x * 0.01;
        let bob = if lane(t.row) == Lane::River { phase.sin() * 7.0 } else { (phase * 4.0).sin() * 1.5 };
        at.translation.y = row_y(t.row) + bob;
    }
}

fn steer(mut kit: Kit, mut smashes: MessageReader<Smash>, mut hoppers: Query<(&mut Hopper, &Transform)>) {
    for smash in smashes.read() {
        let Some((mut h, at)) = hoppers.iter_mut().find(|(h, _)| h.who == smash.who) else {
            // Someone new wants to play.
            if matches!(smash.who, Who::Pad(_)) {
                add_hopper(&mut kit, smash.who);
                kit.play(Play::Chime);
            }
            continue;
        };
        // Mashing mid-hop is fine, it just doesn't count.
        if h.t < 0.8 || h.tumbling || h.row == GOAL {
            continue;
        }
        let dir = smash.dir.unwrap_or(IVec2::Y);
        let edge = kit.view.half.x - 70.0;
        let from = at.translation.truncate();
        h.row = (h.row + dir.y).clamp(0, GOAL);
        h.from = from;
        h.to = Vec2::new((from.x + dir.x as f32 * 140.0).clamp(-edge, edge), row_y(h.row));
        h.t = 0.0;
        kit.play(Play::Note(h.row as usize + 3));
    }
}

fn hop(mut kit: Kit, mut score: ResMut<Score>, mut hoppers: Query<(&mut Hopper, &mut Transform)>) {
    let dt = kit.dt();
    let edge = kit.view.half.x - 70.0;
    for (mut h, mut at) in &mut hoppers {
        h.safe -= dt;
        if h.t >= 1.0 {
            continue;
        }
        let pace = if h.tumbling { 1.5 } else { 5.5 };
        h.t = (h.t + dt * pace).min(1.0);
        let lift = (h.t * std::f32::consts::PI).sin();
        let pos = h.from.lerp(h.to, h.t) + Vec2::Y * lift * if h.tumbling { 170.0 } else { 45.0 };
        at.translation.x = pos.x.clamp(-edge, edge);
        at.translation.y = pos.y;
        at.scale = Vec3::new(1.0 - 0.12 * lift, 1.0 + 0.2 * lift, 1.0);
        at.rotation = if h.tumbling { Quat::from_rotation_z(h.t * std::f32::consts::TAU) } else { Quat::IDENTITY };
        if h.t < 1.0 {
            continue;
        }
        at.scale = Vec3::ONE;
        at.rotation = Quat::IDENTITY;
        h.tumbling = false;
        if lane(h.row) == Lane::River {
            kit.burst(h.to, 8, 260.0, Color::srgb(0.85, 0.96, 1.0));
            kit.play(Play::Splash);
        }
        if h.row == GOAL {
            let prize = pick(&TREATS);
            kit.confetti(h.to, 40, &[prize, emoji::STAR]);
            kit.play(Play::Tada);
            if score.prizes < PRIZES {
                let x = (score.prizes as f32 - (PRIZES as f32 - 1.0) / 2.0) * 150.0;
                kit.commands.spawn((
                    DespawnOnExit(Scene::Frog),
                    Prize,
                    PopIn::default(),
                    kit.art.emoji(prize, 105.0),
                    Transform::from_xyz(x, row_y(GOAL), 8.0).with_scale(Vec3::ZERO),
                ));
                score.prizes += 1;
                let say = if score.prizes == PRIZES { "hooray" } else { "well_done" };
                kit.play(Play::Say(say));
            }
            // Back to the start with a big happy somersault.
            let home = Vec2::new(h.to.x * 0.5, row_y(0));
            (h.row, h.from, h.to, h.t) = (0, h.to, home, 0.0);
            (h.tumbling, h.safe) = (true, 1.2);
        }
    }
}

fn meet(
    mut kit: Kit,
    mut hoppers: Query<(&mut Hopper, &mut Transform)>,
    mut traffic: Query<(&mut Traffic, &Transform), Without<Hopper>>,
) {
    let dt = kit.dt();
    let edge = kit.view.half.x - 70.0;
    for (mut h, mut at) in &mut hoppers {
        if h.tumbling {
            continue;
        }
        let pos = at.translation.truncate();
        for (mut t, other) in &mut traffic {
            if t.row != h.row {
                continue;
            }
            let gap = other.translation.x - pos.x;
            if lane(t.row) == Lane::River {
                // The stream carries swimmers along, and friends say hello.
                if h.t >= 1.0 && gap.abs() < 110.0 && t.greeted <= 0.0 {
                    t.greeted = 3.0;
                    kit.confetti(pos, 8, &[emoji::HEART]);
                    kit.play(Play::Giggle);
                }
            } else if gap.abs() < 95.0 && h.safe <= 0.0 {
                kit.burst(pos, 12, 380.0, Color::srgb(1.0, 0.9, 0.4));
                kit.play(Play::Honk);
                kit.play(Play::Boing);
                h.row = (h.row - 1).max(0);
                h.from = pos;
                h.to = Vec2::new(pos.x, row_y(h.row));
                (h.t, h.tumbling, h.safe) = (0.0, true, 1.6);
                break;
            }
        }
        if h.t >= 1.0 && lane(h.row) == Lane::River {
            let flow = traffic.iter().find(|(t, _)| t.row == h.row).map_or(0.0, |(t, _)| t.speed);
            at.translation.x = (at.translation.x + flow * 0.5 * dt).clamp(-edge, edge);
        }
    }
}

/// A full shelf of prizes ends in fireworks, then the shelf is cleared.
fn celebrate(mut kit: Kit, mut score: ResMut<Score>, prizes: Query<(Entity, &Transform), With<Prize>>) {
    if score.prizes < PRIZES {
        return;
    }
    let before = score.party;
    score.party += kit.dt();
    // One shower every half second.
    if (before * 2.0).floor() != (score.party * 2.0).floor() || before == 0.0 {
        let at = kit.spot();
        kit.confetti(at, 26, &TREATS);
        kit.play(Play::Chime);
    }
    if score.party > 3.0 {
        for (entity, at) in &prizes {
            kit.burst(at.translation.truncate(), 10, 350.0, Color::WHITE);
            kit.commands.entity(entity).despawn();
        }
        *score = Score::default();
    }
}
EOF
cat > src/modes/jump.rs <<'EOF'
//! A side-scrolling run. The world rolls by on its own; any button jumps, and
//! jumps again in mid-air. Collect treats, bounce on mushrooms, land on clouds.
//! There are no holes, no baddies and no way to lose.

use super::TREATS;
use crate::{
    Scene,
    art::{WIDE, block, ease, pick, rnd},
    emoji::{self, Emoji},
    fx::{Kit, PopIn},
    input::{Lean, Smash, Who},
    sound::Play,
};
use bevy::prelude::*;

const SPEED: f32 = 250.0;
const GROUND: f32 = -330.0;
const GRAVITY: f32 = 2300.0;
const JUMP: f32 = 1020.0;
const AIR_JUMPS: u32 = 3;
const RUNNERS: [Emoji; 5] =
    [emoji::RABBIT, emoji::UNICORN, emoji::DINOSAUR, emoji::FOX, emoji::PENGUIN];
/// Half the height of a runner.
const FEET: f32 = 70.0;
const PARTY_EVERY: u32 = 15;

#[derive(Component)]
struct Runner {
    who: Who,
    vy: f32,
    jumps: u32,
    grounded: bool,
    spin: f32,
}

/// Scenery that slides left; distant things slide slower. Wraps around.
#[derive(Component)]
struct Scenery(f32);

#[derive(Component, Clone, Copy, PartialEq)]
enum Thing {
    Treat,
    Cloud,
    Mushroom,
    Snail,
}

#[derive(Resource, Default)]
struct Course {
    next: f32,
    treats: u32,
}

#[derive(Component)]
struct Counter;

pub fn plugin(app: &mut App) {
    app.init_resource::<Course>()
        .add_systems(OnEnter(Scene::Jump), open)
        .add_systems(Update, (build, scroll, steer, run, touch).chain().run_if(in_state(Scene::Jump)));
}

fn open(mut kit: Kit, mut course: ResMut<Course>) {
    *course = Course::default();
    let scene = || DespawnOnExit(Scene::Jump);
    let half = kit.view.half;
    kit.commands.spawn((
        scene(),
        kit.art.backdrop(Color::srgb(0.36, 0.72, 0.98), Color::srgb(0.88, 0.96, 1.0)),
    ));
    kit.commands.spawn((
        scene(),
        kit.art.emoji(emoji::RAINBOW, 520.0),
        Transform::from_xyz(half.x * 0.55, 40.0, -95.0),
    ));
    kit.commands.spawn((
        scene(),
        kit.art.emoji(emoji::SUN, 210.0),
        Transform::from_xyz(-half.x + 190.0, half.y - 160.0, -94.0),
    ));
    let span = half.x * 2.0 + 700.0;
    for i in 0..6 {
        let x = -half.x - 350.0 + span * i as f32 / 6.0;
        let hill = kit.art.shape(&kit.art.disc, 900.0, Color::srgb(0.62, 0.86, 0.58));
        kit.commands.spawn((
            scene(),
            Scenery(0.25),
            hill,
            Transform::from_xyz(x, GROUND - 250.0 + rnd(-60.0, 60.0), -80.0),
        ));
        kit.commands.spawn((
            scene(),
            Scenery(0.12),
            kit.art.emoji(emoji::CLOUD, rnd(160.0, 260.0)),
            Transform::from_xyz(x + rnd(-80.0, 80.0), rnd(260.0, 440.0), -90.0),
        ));
        let size = rnd(230.0, 340.0);
        kit.commands.spawn((
            scene(),
            Scenery(0.55),
            kit.art.emoji(pick(&[emoji::TREE, emoji::PINE]), size),
            Transform::from_xyz(x + rnd(-90.0, 90.0), GROUND + size * 0.45, -70.0),
        ));
    }
    let earth = Vec2::new(WIDE, 540.0 + GROUND);
    kit.commands.spawn((
        scene(),
        block(earth, Color::srgb(0.72, 0.50, 0.30)),
        Transform::from_xyz(0.0, -540.0, -60.0),
    ));
    kit.commands.spawn((
        scene(),
        block(Vec2::new(WIDE, 56.0), Color::srgb(0.42, 0.78, 0.32)),
        Transform::from_xyz(0.0, GROUND - 56.0, -59.0),
    ));
    // Pebbles and flowers make the speed visible.
    for i in 0..22 {
        let x = -half.x - 350.0 + span * i as f32 / 22.0;
        let mut pebble = kit.art.shape(&kit.art.disc, rnd(24.0, 54.0), Color::srgb(0.62, 0.42, 0.24));
        pebble.custom_size = pebble.custom_size.map(|s| s * Vec2::new(1.4, 0.8));
        kit.commands.spawn((
            scene(),
            Scenery(1.0),
            pebble,
            Transform::from_xyz(x, rnd(-510.0, GROUND - 85.0), -58.0),
        ));
        kit.commands.spawn((
            scene(),
            Scenery(1.0),
            kit.art.emoji(pick(&[emoji::TULIP, emoji::SUNFLOWER, emoji::FLOWER]), rnd(44.0, 70.0)),
            Transform::from_xyz(x + rnd(0.0, 50.0), GROUND + 8.0, -57.0),
        ));
    }
    kit.commands.spawn((
        scene(),
        Transform::from_xyz(0.0, half.y - 80.0, 50.0),
        Visibility::default(),
        children![
            (kit.art.emoji(emoji::STAR, 90.0), Transform::from_xyz(-60.0, 0.0, 0.0)),
            (Counter, kit.art.text("0", 80.0, Color::WHITE), Transform::from_xyz(50.0, 0.0, 0.0)),
        ],
    ));
    add_runner(&mut kit, Who::Desk);
}

/// Each player's usual place on the screen.
fn home(kit: &Kit, who: Who) -> f32 {
    [-0.35, -0.6, -0.1, 0.15, 0.4][who.index() % 5] * kit.view.half.x
}

fn add_runner(kit: &mut Kit, who: Who) {
    let x = home(kit, who);
    let mut body = kit.art.emoji(RUNNERS[who.index() % RUNNERS.len()], FEET * 2.0 + 20.0);
    body.flip_x = true;
    kit.commands.spawn((
        DespawnOnExit(Scene::Jump),
        Runner { who, vy: 0.0, jumps: 0, grounded: false, spin: 0.0 },
        Transform::from_xyz(x, 560.0, 20.0 + who.index() as f32 * 0.1),
        Visibility::default(),
        children![
            (
                kit.art.shape(&kit.art.dot, 240.0, who.color().with_alpha(0.6)),
                Transform::from_xyz(0.0, 0.0, -0.05)
            ),
            (body, PopIn::default()),
        ],
    ));
}

/// Lays out new things just beyond the right edge.
fn build(mut kit: Kit, mut course: ResMut<Course>) {
    course.next -= SPEED * kit.dt();
    if course.next > 0.0 {
        return;
    }
    let x = kit.view.half.x + 250.0;
    let mut put = |thing: Thing, picture: Emoji, size: f32, at: Vec2, z: f32| {
        let sprite = kit.art.emoji(picture, size);
        kit.commands.spawn((
            DespawnOnExit(Scene::Jump),
            thing,
            sprite,
            Transform::from_translation(at.extend(z)),
        ));
    };
    let roll = rnd(0.0, 1.0);
    if roll < 0.30 {
        // An arc of treats, shaped like a jump.
        let treat = pick(&TREATS);
        for i in 0..5 {
            let lift = (i as f32 / 4.0 * 3.14).sin() * 210.0;
            let at = Vec2::new(x + i as f32 * 115.0, GROUND + 110.0 + lift);
            put(Thing::Treat, treat, 95.0, at, 5.0);
        }
        course.next = 800.0;
    } else if roll < 0.60 {
        // A cloud with something nice on top.
        let y = GROUND + rnd(210.0, 330.0);
        put(Thing::Cloud, emoji::CLOUD, 340.0, Vec2::new(x, y), 3.0);
        let treat = pick(&TREATS);
        for i in [-1.0, 0.0, 1.0] {
            put(Thing::Treat, treat, 90.0, Vec2::new(x + i * 95.0, y + 150.0), 5.0);
        }
        course.next = 620.0;
    } else if roll < 0.85 {
        // A mushroom, with treats high above it.
        put(Thing::Mushroom, emoji::MUSHROOM, 170.0, Vec2::new(x, GROUND + 72.0), 6.0);
        for i in 0..3 {
            let at = Vec2::new(x + 70.0 + i as f32 * 110.0, GROUND + 480.0 + i as f32 * 45.0);
            put(Thing::Treat, emoji::GLOW_STAR, 100.0, at, 5.0);
        }
        course.next = 680.0;
    } else {
        put(Thing::Snail, emoji::SNAIL, 120.0, Vec2::new(x, GROUND + 52.0), 6.0);
        course.next = 480.0;
    }
}

fn scroll(
    mut kit: Kit,
    mut scenery: Query<(&Scenery, &mut Transform), Without<Thing>>,
    mut things: Query<(Entity, &Thing, &mut Transform)>,
) {
    let step = SPEED * kit.dt();
    let now = kit.time.elapsed_secs();
    let edge = kit.view.half.x + 350.0;
    for (depth, mut at) in &mut scenery {
        at.translation.x -= step * depth.0;
        if at.translation.x < -edge {
            at.translation.x += 2.0 * edge;
        }
    }
    for (entity, thing, mut at) in &mut things {
        at.translation.x -= step * if *thing == Thing::Snail { 1.15 } else { 1.0 };
        if *thing == Thing::Treat {
            at.rotation = Quat::from_rotation_z((now * 3.0 + at.translation.x * 0.01).sin() * 0.2);
        }
        if at.translation.x < -edge {
            kit.commands.entity(entity).despawn();
        }
    }
}

fn steer(mut kit: Kit, mut smashes: MessageReader<Smash>, mut runners: Query<(&mut Runner, &Transform)>) {
    for smash in smashes.read() {
        let Some((mut r, at)) = runners.iter_mut().find(|(r, _)| r.who == smash.who) else {
            if matches!(smash.who, Who::Pad(_)) {
                add_runner(&mut kit, smash.who);
                kit.play(Play::Chime);
            }
            continue;
        };
        // Sideways steers (see `run`); everything else jumps.
        if smash.dir.is_some_and(|d| d.y <= 0) {
            continue;
        }
        let feet = at.translation.truncate() - Vec2::Y * FEET;
        if r.grounded || r.jumps < AIR_JUMPS {
            r.jumps += 1;
            r.vy = JUMP * if r.grounded { 1.0 } else { 0.8 };
            if !r.grounded {
                r.spin = 1.0;
            }
            r.grounded = false;
            kit.play(Play::Note(4 + r.jumps as usize * 2));
            kit.burst(feet, 6, 220.0, Color::WHITE);
        } else {
            // Out of jumps: still sparkle, so every press does something.
            kit.burst(at.translation.truncate(), 6, 420.0, smash.who.color());
            kit.play(Play::Drum(2));
        }
    }
}

fn run(
    kit: Kit,
    lean: Res<Lean>,
    mut runners: Query<(&mut Runner, &mut Transform), Without<Thing>>,
    clouds: Query<(&Thing, &Transform)>,
) {
    let dt = kit.dt();
    let now = kit.time.elapsed_secs();
    for (mut r, mut at) in &mut runners {
        let push = lean.of(r.who);
        let edge = kit.view.half.x - 90.0;
        let x = at.translation.x + push * 620.0 * dt;
        // Left alone, everyone drifts back to their place.
        let drift = if push == 0.0 { (home(&kit, r.who) - x) * ease(0.6, dt) } else { 0.0 };
        at.translation.x = (x + drift).clamp(-edge, edge);

        let feet = at.translation.y - FEET;
        r.vy -= GRAVITY * dt;
        let next = feet + r.vy * dt;
        // Clouds only catch you on the way down.
        let floor = clouds
            .iter()
            .filter(|(t, c)| {
                **t == Thing::Cloud && (c.translation.x - at.translation.x).abs() < 170.0
            })
            .map(|(_, c)| c.translation.y + 62.0)
            .filter(|top| r.vy <= 0.0 && feet >= top - 6.0)
            .fold(GROUND, f32::max);
        r.grounded = next <= floor;
        let feet = if r.grounded {
            (r.vy, r.jumps, r.spin) = (0.0, 0, 0.0);
            floor
        } else {
            next.min(470.0)
        };
        at.translation.y = feet + FEET;

        // A bouncy trot on the ground, a somersault for mid-air jumps.
        let trot = (now * 11.0 + r.who.index() as f32).sin();
        if r.grounded {
            at.rotation = Quat::from_rotation_z(trot * 0.09);
            at.scale = Vec3::new(1.0 + trot * 0.04, 1.0 - trot * 0.04, 1.0);
        } else {
            r.spin = (r.spin - dt * 2.0).max(0.0);
            at.rotation = Quat::from_rotation_z(-r.spin * std::f32::consts::TAU + 0.12);
            let stretch = (r.vy / 5000.0).clamp(-0.15, 0.2);
            at.scale = Vec3::new(1.0 - stretch, 1.0 + stretch, 1.0);
        }
    }
}

fn touch(
    mut kit: Kit,
    mut course: ResMut<Course>,
    mut runners: Query<(&mut Runner, &Transform)>,
    things: Query<(Entity, &Thing, &Transform, &Sprite)>,
    mut counter: Query<&mut Text2d, With<Counter>>,
) {
    let mut taken = Vec::new();
    for (mut r, at) in &mut runners {
        let pos = at.translation.truncate();
        for (entity, thing, other, sprite) in &things {
            let there = other.translation.truncate();
            let near = |reach: f32| pos.distance(there) < reach;
            match thing {
                Thing::Treat if near(125.0) && !taken.contains(&entity) => {
                    taken.push(entity);
                    kit.commands.entity(entity).despawn();
                    kit.burst(there, 10, 380.0, Color::srgb(1.0, 0.92, 0.45));
                    kit.play(Play::Note(5 + course.treats as usize % 8));
                    course.treats += 1;
                    if course.treats % PARTY_EVERY == 0 {
                        kit.confetti(Vec2::new(0.0, 50.0), 60, &TREATS);
                        kit.play(Play::Tada);
                        kit.play(Play::Say("hooray"));
                    }
                }
                Thing::Mushroom if near(140.0) && r.vy <= 0.0 => {
                    r.vy = 1480.0;
                    (r.jumps, r.grounded, r.spin) = (0, false, 1.0);
                    kit.burst(there, 12, 420.0, Color::srgb(1.0, 0.5, 0.45));
                    kit.play(Play::Boing);
                }
                Thing::Snail if near(115.0) && !taken.contains(&entity) => {
                    // The snail is delighted to be a trampoline.
                    taken.push(entity);
                    kit.commands.entity(entity).despawn();
                    let fly = crate::fx::Particle {
                        gravity: 1400.0,
                        spin: 8.0,
                        ..crate::fx::Particle::new(Vec2::new(420.0, 900.0), 1.6)
                    };
                    kit.particle_with(there, 30.0, sprite.clone(), fly);
                    (r.vy, r.jumps, r.grounded) = (760.0, 0, false);
                    kit.play(Play::Giggle);
                    kit.play(Play::Boing);
                }
                _ => {}
            }
        }
    }
    if !taken.is_empty() {
        for mut text in &mut counter {
            text.0 = course.treats.to_string();
        }
    }
}
EOF
cat > src/modes/letters.rs <<'EOF'
//! Press a letter: see it big, hear its name, and meet something that starts
//! with it. Anything that isn't a letter moves on through the alphabet.

use crate::{
    Scene,
    art::{Art, PALETTE, ease, pick, rnd},
    emoji::{self, Emoji},
    fx::{Jelly, Kit, Particle, PopIn},
    input::Smash,
    sound::Play,
};
use bevy::prelude::*;

/// Letter, voice clip, word and picture.
const LETTERS: [(char, &str, &str, Emoji); 26] = [
    ('A', "A", "Apple", emoji::APPLE),
    ('B', "B", "Ball", emoji::BALL),
    ('C', "C", "Cat", emoji::CAT),
    ('D', "D", "Dog", emoji::DOG),
    ('E', "E", "Elephant", emoji::ELEPHANT),
    ('F', "F", "Fish", emoji::FISH),
    ('G', "G", "Giraffe", emoji::GIRAFFE),
    ('H', "H", "Horse", emoji::HORSE),
    ('I', "I", "Ice cream", emoji::ICE_CREAM),
    ('J', "J", "Juice", emoji::JUICE),
    ('K', "K", "Kangaroo", emoji::KANGAROO),
    ('L', "L", "Lion", emoji::LION),
    ('M', "M", "Monkey", emoji::MONKEY),
    ('N', "N", "Nose", emoji::NOSE),
    ('O', "O", "Octopus", emoji::OCTOPUS),
    ('P', "P", "Pig", emoji::PIG),
    ('Q', "Q", "Queen", emoji::QUEEN),
    ('R', "R", "Rabbit", emoji::RABBIT),
    ('S', "S", "Sun", emoji::SUN),
    ('T', "T", "Tiger", emoji::TIGER),
    ('U', "U", "Umbrella", emoji::UMBRELLA),
    ('V', "V", "Violin", emoji::VIOLIN),
    ('W', "W", "Whale", emoji::WHALE),
    ('X', "X", "Box", emoji::BOX),
    ('Y', "Y", "Yo-yo", emoji::YOYO),
    ('Z', "Z", "Zebra", emoji::ZEBRA),
];

/// A letter stays at least this long, so it can be seen and heard.
const MIN_SHOW: f32 = 1.1;

#[derive(Resource, Default)]
struct Page {
    index: usize,
    age: f32,
}

#[derive(Component)]
struct Shown;

#[derive(Component)]
struct Strip(usize);

pub fn plugin(app: &mut App) {
    app.init_resource::<Page>()
        .add_systems(OnEnter(Scene::Letters), open)
        .add_systems(Update, (press, strip).chain().run_if(in_state(Scene::Letters)));
}

fn color_of(index: usize) -> Color {
    PALETTE[index % PALETTE.len()]
}

fn open(mut kit: Kit, mut page: ResMut<Page>) {
    let scene = || DespawnOnExit(Scene::Letters);
    kit.commands.spawn((
        scene(),
        kit.art.backdrop(Color::srgb(0.16, 0.20, 0.45), Color::srgb(0.24, 0.42, 0.68)),
    ));
    for (i, (c, ..)) in LETTERS.iter().enumerate() {
        kit.commands.spawn((
            scene(),
            Strip(i),
            kit.art.text(*c, 58.0, color_of(i)),
            Transform::from_xyz(0.0, -kit.view.half.y + 70.0, 1.0),
        ));
    }
    *page = Page::default();
    show(&mut kit, 0);
}

fn show(kit: &mut Kit, index: usize) {
    let (letter, _, word, picture) = LETTERS[index];
    let color = color_of(index);
    let big = format!("{letter}{}", letter.to_ascii_lowercase());
    // Fits side by side on any screen shape.
    let side = (kit.view.half.x * 0.46).min(440.0);
    let mut spawn = |at: Vec3, delay: f32| {
        kit.commands
            .spawn((
                Shown,
                DespawnOnExit(Scene::Letters),
                PopIn::after(delay),
                Jelly::default(),
                Transform::from_translation(at).with_scale(Vec3::ZERO),
                Visibility::default(),
            ))
            .id()
    };
    let left = spawn(Vec3::new(-side, 90.0, 10.0), 0.0);
    let right = spawn(Vec3::new(side, 90.0, 10.0), 0.12);
    let below = spawn(Vec3::new(0.0, -315.0, 10.0), 0.22);

    let art = &kit.art;
    let card = Vec2::new((side * 1.8).min(740.0), 560.0);
    let panel = |art: &Art| {
        (art.card(card, Color::srgba(1.0, 1.0, 1.0, 0.95)), Transform::from_xyz(0.0, 0.0, -0.1))
    };
    let size = (side * 0.95).min(400.0);
    let (letter_card, letter_text) = (panel(art), art.text(big, size, color));
    let (picture_card, picture) = (panel(art), art.emoji(picture, (side * 1.1).min(440.0)));
    let word = art.text(word, 120.0, Color::WHITE);
    kit.commands.entity(left).with_children(|p| {
        p.spawn(letter_card);
        p.spawn((letter_text, Transform::from_xyz(0.0, 15.0, 0.0)));
    });
    kit.commands.entity(right).with_children(|p| {
        p.spawn(picture_card);
        p.spawn((picture, Transform::default()));
    });
    kit.commands.entity(below).with_child((word, Transform::default()));
}

fn press(
    mut kit: Kit,
    mut page: ResMut<Page>,
    mut smashes: MessageReader<Smash>,
    mut shown: Query<(Entity, &mut Jelly), With<Shown>>,
) {
    page.age += kit.dt();
    let mut turn = None;
    for smash in smashes.read().filter(|s| !s.is_stick() || s.dir.is_some()) {
        let wanted = smash.letter().map(|c| (c as u8 - b'A') as usize);
        if page.age >= MIN_SHOW && turn.is_none() {
            turn = Some(wanted.unwrap_or((page.index + 1) % LETTERS.len()));
            continue;
        }
        // Too soon for a new page: toss the pressed letter in the air instead.
        let toss = Particle {
            gravity: 1000.0,
            spin: rnd(-3.0, 3.0),
            ..Particle::new(Vec2::new(rnd(-200.0, 200.0), rnd(500.0, 900.0)), 1.5)
        };
        let sprite = match wanted {
            Some(i) => kit.art.emoji(LETTERS[i].3, 120.0),
            None => kit.art.emoji(pick(&[emoji::STAR, emoji::HEART]), 100.0),
        };
        kit.particle_with(smash.pos, 45.0, sprite, toss);
        kit.play(Play::Note((smash.pos.x.abs() / 120.0) as usize + 3));
        for (_, mut jelly) in &mut shown {
            jelly.poke();
        }
    }
    if let Some(index) = turn {
        *page = Page { index, age: 0.0 };
        for (entity, _) in &shown {
            kit.commands.entity(entity).despawn();
        }
        show(&mut kit, index);
        let side = (kit.view.half.x * 0.46).min(440.0);
        kit.burst(Vec2::new(-side, 90.0), 18, 800.0, color_of(index));
        kit.play(Play::Chime);
        kit.play(Play::Say(LETTERS[index].1));
    }
}

/// The alphabet along the bottom, with the current letter standing tall.
fn strip(kit: Kit, page: Res<Page>, mut letters: Query<(&Strip, &mut Transform, &mut TextColor)>) {
    let gap = (kit.view.half.x * 2.0 - 80.0) / 26.0;
    for (s, mut at, mut color) in &mut letters {
        let current = s.0 == page.index;
        let goal = if current { 1.9 } else { (gap / 68.0).min(1.0) };
        let size = at.scale.x + (goal - at.scale.x) * ease(12.0, kit.dt());
        at.scale = Vec3::splat(size);
        at.translation.x = (s.0 as f32 - 12.5) * gap;
        at.translation.y = -kit.view.half.y + 62.0 + (size - 1.0).max(0.0) * 22.0;
        at.translation.z = if current { 3.0 } else { 1.0 };
        color.0 = color_of(s.0).with_alpha(if current { 1.0 } else { 0.55 });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_alphabet_is_in_order() {
        for (i, (c, clip, word, _)) in LETTERS.iter().enumerate() {
            assert_eq!(*c as usize, 'A' as usize + i);
            assert_eq!(*clip, c.to_string());
            assert!(word.to_uppercase().contains(*c));
        }
    }
}
EOF
cat > src/modes/numbers.rs <<'EOF'
//! Press a number and that many animals hop in, counted one by one. Any other
//! key, click or button counts one higher.

use super::{ANIMALS, TREATS};
use crate::{
    Scene,
    art::{PALETTE, pick, rnd},
    emoji::{self, Emoji},
    fx::{Jelly, Kit, Particle, PopIn},
    input::Smash,
    sound::Play,
};
use bevy::prelude::*;

const SPOKEN: [&str; 11] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"];
const FIRST: f32 = 0.9;
const BEAT: f32 = 0.62;

#[derive(Resource)]
struct Count {
    number: usize,
    /// How many have arrived so far.
    shown: usize,
    age: f32,
    picture: Emoji,
}

#[derive(Component)]
struct Page;

#[derive(Component)]
struct Counted;

#[derive(Component)]
struct Numeral;

pub fn plugin(app: &mut App) {
    app.insert_resource(Count { number: 0, shown: 0, age: 0.0, picture: emoji::CHICK })
        .add_systems(OnEnter(Scene::Numbers), open)
        .add_systems(Update, (press, arrive).chain().run_if(in_state(Scene::Numbers)));
}

fn open(mut kit: Kit, mut count: ResMut<Count>) {
    let scene = || DespawnOnExit(Scene::Numbers);
    kit.commands.spawn((
        scene(),
        kit.art.backdrop(Color::srgb(0.13, 0.50, 0.52), Color::srgb(0.40, 0.76, 0.62)),
    ));
    for _ in 0..26 {
        let at = kit.spot() * 1.2;
        kit.commands.spawn((
            scene(),
            kit.art.shape(&kit.art.disc, rnd(60.0, 240.0), Color::srgba(1.0, 1.0, 1.0, 0.05)),
            Transform::from_translation(at.extend(-90.0)),
        ));
    }
    turn_to(&mut kit, &mut count, 1);
}

/// The middle of the numeral, left of the animals.
fn numeral_x(kit: &Kit) -> f32 {
    -kit.view.half.x * 0.60
}

fn turn_to(kit: &mut Kit, count: &mut Count, number: usize) {
    let color = PALETTE[number % PALETTE.len()];
    let picture = if number % 2 == 0 { pick(&ANIMALS).0 } else { pick(&TREATS) };
    *count = Count { number, shown: 0, age: 0.0, picture };
    let size = (kit.view.half.x * 0.55).min(520.0);
    let card = Vec2::new(kit.view.half.x * 0.62, 760.0);
    let at = Vec3::new(numeral_x(kit), 40.0, 5.0);
    kit.commands.spawn((
        Page,
        Numeral,
        DespawnOnExit(Scene::Numbers),
        PopIn::default(),
        Jelly::default(),
        kit.art.card(card, Color::srgba(1.0, 1.0, 1.0, 0.95)),
        Transform::from_translation(at).with_scale(Vec3::ZERO),
        children![(
            kit.art.text(number.to_string(), if number > 9 { size * 0.8 } else { size }, color),
            Transform::from_xyz(0.0, 10.0, 0.1)
        )],
    ));
    // One dot per animal still to come, so the amount is visible at a glance.
    for i in 0..number {
        kit.commands.spawn((
            Page,
            DespawnOnExit(Scene::Numbers),
            kit.art.shape(&kit.art.disc, spacing(kit) * 0.82, Color::srgba(0.0, 0.0, 0.0, 0.12)),
            Transform::from_translation(place(kit, i, number).extend(4.0)),
        ));
    }
    kit.burst(at.truncate(), 16, 700.0, color);
    kit.play(Play::Chime);
    // With one animal the numeral and the count would say the same thing twice.
    if number != 1 {
        kit.play(Play::Say(SPOKEN[number]));
    }
}

fn spacing(kit: &Kit) -> f32 {
    (kit.view.half.x * 1.15 / 4.0).min(250.0)
}

/// Neat rows of up to four, centred in the right-hand part of the screen.
fn place(kit: &Kit, i: usize, total: usize) -> Vec2 {
    let columns = match total {
        0..=3 => total.max(1),
        4 => 2,
        5..=6 => 3,
        _ => 4,
    };
    let rows = total.div_ceil(columns);
    let (col, row) = (i % columns, i / columns);
    let in_row = if row + 1 == rows { total - row * columns } else { columns };
    let gap = spacing(kit);
    Vec2::new(
        kit.view.half.x * 0.34 + (col as f32 - (in_row as f32 - 1.0) / 2.0) * gap,
        40.0 - (row as f32 - (rows as f32 - 1.0) / 2.0) * gap,
    )
}

fn arrive(mut kit: Kit, mut count: ResMut<Count>, mut numeral: Query<&mut Jelly, With<Numeral>>) {
    count.age += kit.dt();
    if count.shown >= count.number || count.age < FIRST + BEAT * count.shown as f32 {
        return;
    }
    let at = place(&kit, count.shown, count.number);
    count.shown += 1;
    kit.commands.spawn((
        Page,
        Counted,
        DespawnOnExit(Scene::Numbers),
        PopIn::default(),
        Jelly::default(),
        kit.art.emoji(count.picture, spacing(&kit) * 0.88),
        Transform::from_translation(at.extend(10.0)).with_scale(Vec3::ZERO),
    ));
    kit.ripple(at, Color::WHITE);
    kit.play(Play::Note(count.shown + 2));
    kit.play(Play::Say(SPOKEN[count.shown]));
    if count.shown == count.number {
        for mut jelly in &mut numeral {
            jelly.poke();
        }
        if count.number >= 5 {
            let x = kit.view.half.x * 0.34;
            kit.confetti(Vec2::new(x, -200.0), 36, &[emoji::STAR, count.picture]);
            kit.play(Play::Tada);
        }
    }
}

fn press(
    mut kit: Kit,
    mut count: ResMut<Count>,
    mut smashes: MessageReader<Smash>,
    pages: Query<Entity, With<Page>>,
    mut counted: Query<&mut Jelly, With<Counted>>,
) {
    let end = FIRST + BEAT * count.number as f32 + 0.5;
    for smash in smashes.read() {
        // A number key may interrupt; mashing waits for the count to finish.
        let digit = smash.digit().map(|d| d as usize).filter(|_| count.age > 1.0);
        let next = digit.or_else(|| (count.age > end).then(|| count.number % 10 + 1));
        if let Some(number) = next {
            for page in &pages {
                kit.commands.entity(page).despawn();
            }
            turn_to(&mut kit, &mut count, number);
            return;
        }
        let toss = Particle {
            gravity: 1000.0,
            spin: rnd(-4.0, 4.0),
            ..Particle::new(Vec2::new(rnd(-200.0, 200.0), rnd(500.0, 900.0)), 1.4)
        };
        let sprite = kit.art.emoji(emoji::STAR, 90.0);
        kit.particle_with(smash.pos, 45.0, sprite, toss);
        kit.play(Play::Drum(smash.pos.x.abs() as usize % 4));
        for mut jelly in &mut counted {
            jelly.poke();
        }
    }
}
EOF
cat > src/modes/music.rs <<'EOF'
//! A rainbow xylophone. Keys play the bar above them, sweeping the pointer
//! across plays each bar in turn, and the band dances along.

use crate::{
    Scene,
    art::{ease, rainbow, rnd},
    emoji::{self, Emoji},
    fx::{Kit, Particle},
    input::{Kind, Pointer, Smash, Who},
    sound::Play,
};
use bevy::prelude::*;

const BARS: usize = 12;
const BAND: [Emoji; 5] = [emoji::MONKEY, emoji::BEAR, emoji::CAT, emoji::FOX, emoji::PANDA];

#[derive(Component)]
struct Bar {
    index: usize,
    /// 1 when struck, fading to 0.
    ring: f32,
}

#[derive(Component)]
struct Dancer {
    place: f32,
    hop: f32,
}

#[derive(Component)]
struct Drum(f32);

#[derive(Resource, Default)]
struct Touching(Vec<(Who, usize)>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Touching>()
        .add_systems(OnEnter(Scene::Music), open)
        .add_systems(Update, (strike, draw).chain().run_if(in_state(Scene::Music)));
}

fn bar_color(index: usize) -> Color {
    rainbow(index as f32 * 360.0 / BARS as f32)
}

fn bar_width(kit: &Kit) -> f32 {
    kit.view.half.x * 2.0 / BARS as f32
}

fn bar_x(kit: &Kit, index: usize) -> f32 {
    (index as f32 - (BARS as f32 - 1.0) / 2.0) * bar_width(kit)
}

fn bar_height(index: usize) -> f32 {
    640.0 - index as f32 * 22.0
}

fn open(mut kit: Kit, mut touching: ResMut<Touching>) {
    touching.0.clear();
    let scene = || DespawnOnExit(Scene::Music);
    kit.commands.spawn((
        scene(),
        kit.art.backdrop(Color::srgb(0.20, 0.12, 0.36), Color::srgb(0.42, 0.22, 0.52)),
    ));
    let width = bar_width(&kit) - 18.0;
    for index in 0..BARS {
        let height = bar_height(index);
        let white = Color::srgba(1.0, 1.0, 1.0, 0.75);
        kit.commands.spawn((
            scene(),
            Bar { index, ring: 0.0 },
            kit.art.card(Vec2::new(width, height), bar_color(index)),
            Transform::from_xyz(bar_x(&kit, index), -190.0, 1.0),
            // The two pegs of a xylophone bar.
            children![
                (
                    kit.art.shape(&kit.art.disc, 30.0, white),
                    Transform::from_xyz(0.0, height / 2.0 - 46.0, 0.1)
                ),
                (
                    kit.art.shape(&kit.art.disc, 30.0, white),
                    Transform::from_xyz(0.0, 46.0 - height / 2.0, 0.1)
                ),
            ],
        ));
    }
    for (i, animal) in BAND.iter().enumerate() {
        let place = i as f32 - 2.0;
        kit.commands.spawn((
            scene(),
            Dancer { place, hop: 0.0 },
            kit.art.emoji(*animal, 190.0),
            Transform::from_xyz(0.0, 0.0, 3.0),
        ));
    }
    for side in [-1.0, 1.0] {
        kit.commands.spawn((
            scene(),
            Drum(side),
            kit.art.emoji(emoji::DRUM, 200.0),
            Transform::from_xyz(side * kit.view.half.x * 0.84, 350.0, 3.0),
        ));
    }
}

fn bar_at(kit: &Kit, pos: Vec2) -> Option<usize> {
    let index = ((pos.x + kit.view.half.x) / bar_width(kit)).floor();
    let index = (index.max(0.0) as usize).min(BARS - 1);
    (pos.y < -190.0 + bar_height(index) / 2.0).then_some(index)
}

fn strike(
    mut kit: Kit,
    mut smashes: MessageReader<Smash>,
    pointers: Query<&Pointer>,
    mut touching: ResMut<Touching>,
    mut bars: Query<&mut Bar>,
    mut dancers: Query<&mut Dancer>,
    mut drums: Query<&mut Transform, With<Drum>>,
) {
    let mut struck: Vec<usize> = Vec::new();
    let mut drum = None;
    for smash in smashes.read().filter(|s| !s.is_stick()) {
        match smash.kind {
            // The big keys around the edge are the drums.
            Kind::Key { ch: None, code } => drum = Some(code as usize),
            Kind::Key { .. } => struck.extend(bar_at(&kit, smash.pos.with_y(-500.0))),
            _ => match bar_at(&kit, smash.pos) {
                Some(bar) => struck.push(bar),
                None => drum = Some(smash.pos.x.abs() as usize),
            },
        }
    }
    // Sliding onto a bar plays it, like running a stick along a fence.
    for p in pointers.iter().filter(|p| p.delta.length() > 1.0) {
        let now = bar_at(&kit, p.pos);
        let before = touching.0.iter().position(|(who, _)| *who == p.who);
        let was = before.map(|i| touching.0.swap_remove(i).1);
        if let Some(bar) = now {
            touching.0.push((p.who, bar));
            if was != now {
                struck.push(bar);
            }
        }
    }
    struck.sort();
    struck.dedup();

    if let Some(which) = drum {
        kit.play(Play::Drum(which));
        for mut at in &mut drums {
            at.scale = Vec3::splat(1.3);
            let pos = at.translation.truncate();
            kit.burst(pos, 6, 350.0, Color::srgb(1.0, 0.85, 0.5));
        }
        for mut d in &mut dancers {
            d.hop = d.hop.max(0.6);
        }
    }
    for index in struck {
        kit.play(Play::Note(index));
        if let Some(mut bar) = bars.iter_mut().find(|b| b.index == index) {
            bar.ring = 1.0;
        }
        let top = Vec2::new(bar_x(&kit, index), -190.0 + bar_height(index) / 2.0);
        let mut note = kit.art.emoji(if index % 2 == 0 { emoji::NOTE } else { emoji::NOTES }, 100.0);
        note.color = Color::srgb(1.6, 1.7, 1.8);
        let float = Particle { spin: 0.0, drag: 0.6, ..Particle::new(Vec2::new(rnd(-70.0, 70.0), 380.0), 1.6) };
        kit.particle_with(top, 40.0, note, float);
        kit.burst(top, 8, 420.0, bar_color(index));
        let place = (index as f32 / (BARS as f32 - 1.0) * 4.0).round() - 2.0;
        for mut d in &mut dancers {
            // The nearest dancer jumps highest.
            let hop = if d.place == place { 1.0 } else { 0.35 };
            d.hop = d.hop.max(hop);
        }
    }
}

fn draw(
    kit: Kit,
    mut bars: Query<(&mut Bar, &mut Transform, &mut Sprite), (Without<Dancer>, Without<Drum>)>,
    mut dancers: Query<(&mut Dancer, &mut Transform), Without<Drum>>,
    mut drums: Query<&mut Transform, With<Drum>>,
) {
    let dt = kit.dt();
    let now = kit.time.elapsed_secs();
    for (mut bar, mut at, mut sprite) in &mut bars {
        bar.ring *= 1.0 - ease(4.0, dt);
        at.translation.x = bar_x(&kit, bar.index) + (now * 60.0).sin() * 5.0 * bar.ring;
        at.scale = Vec3::new(1.0 + 0.10 * bar.ring, 1.0 + 0.04 * bar.ring, 1.0);
        sprite.color = bar_color(bar.index).mix(&Color::WHITE, 0.6 * bar.ring);
    }
    for (mut d, mut at) in &mut dancers {
        d.hop *= 1.0 - ease(3.5, dt);
        let sway = (now * 2.5 + d.place).sin();
        at.translation.x = d.place * kit.view.half.x * 0.29;
        at.translation.y = 330.0 + d.hop * (now * 12.0).sin().abs() * 110.0;
        at.rotation = Quat::from_rotation_z(sway * (0.06 + 0.2 * d.hop));
    }
    for mut at in &mut drums {
        at.scale = at.scale.lerp(Vec3::ONE, ease(8.0, dt));
    }
}
EOF
cat > src/selftest.rs <<'EOF'
//! `childsplay --selftest DIR` plays every game by itself, without a window,
//! and checks the rules that matter. Screenshots are written to DIR.

use crate::{Scene, guard::HOLD_SECONDS, menu::GAMES};
use bevy::{
    app::{AppExit, ScheduleRunnerPlugin},
    audio::{GlobalVolume, Volume},
    camera::RenderTarget,
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
        mouse::MouseButtonInput,
    },
    prelude::*,
    render::{
        render_resource::TextureFormat,
        view::screenshot::{Screenshot, save_to_disk},
    },
    window::ExitCondition,
    winit::WinitPlugin,
};
use std::{path::PathBuf, time::Duration};

/// The picture the camera draws into instead of a window.
#[derive(Resource)]
pub struct Target(Handle<Image>);

impl Target {
    pub fn render_target(&self) -> RenderTarget {
        RenderTarget::Image(self.0.clone().into())
    }
}

/// Stands in for the real mouse position.
#[derive(Resource)]
pub struct FakeMouse(pub Vec2);

#[derive(Resource)]
struct Script {
    dir: PathBuf,
    game: usize,
    step: Step,
    clock: f32,
    shots: u32,
    next_key: f32,
    keys: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Menu,
    Play,
    /// Let go of ESC just before five seconds: must stay in the game.
    ShortHold,
    LongHold,
    Done,
}

const PLAY_SECONDS: f32 = 7.0;
const MASH: [KeyCode; 14] = [
    KeyCode::KeyG, KeyCode::Space, KeyCode::ArrowUp, KeyCode::Digit7, KeyCode::SuperLeft,
    KeyCode::KeyM, KeyCode::ArrowRight, KeyCode::F4, KeyCode::KeyZ, KeyCode::Tab, KeyCode::Enter,
    KeyCode::KeyP, KeyCode::AltLeft, KeyCode::Escape,
];

pub fn build(app: &mut App, dir: PathBuf) {
    std::fs::create_dir_all(&dir).expect("can create the screenshot folder");
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .disable::<WinitPlugin>(),
    )
    .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(1.0 / 60.0)))
    .insert_resource(GlobalVolume::new(Volume::SILENT))
    .insert_resource(FakeMouse(Vec2::new(2000.0, 0.0)))
    .insert_resource(Script {
        dir,
        game: 0,
        step: Step::Menu,
        clock: 0.0,
        shots: 0,
        next_key: 0.0,
        keys: 0,
    })
    .add_systems(PreStartup, |mut commands: Commands, mut images: ResMut<Assets<Image>>| {
        let image = Image::new_target_texture(1920, 1080, TextureFormat::Rgba8UnormSrgb, None);
        commands.insert_resource(Target(images.add(image)));
    })
    .add_systems(First, act);
}

fn act(
    mut commands: Commands,
    mut script: ResMut<Script>,
    target: Res<Target>,
    time: Res<Time<Real>>,
    scene: Res<State<Scene>>,
    mut next: ResMut<NextState<Scene>>,
    mut mouse: ResMut<FakeMouse>,
    mut keys: MessageWriter<KeyboardInput>,
    mut clicks: MessageWriter<MouseButtonInput>,
    mut exit: MessageWriter<AppExit>,
) {
    let mut key = |code: KeyCode, state: ButtonState| {
        keys.write(KeyboardInput {
            key_code: code,
            logical_key: logical(code),
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    };
    let before = script.clock;
    script.clock += time.delta_secs().min(0.1);
    let now = script.clock;
    let passed = |t: f32| before < t && now >= t;
    let mut shoot = |script: &mut Script, name: &str| {
        let path = script.dir.join(format!("{:02}-{name}.png", script.shots));
        script.shots += 1;
        commands.spawn(Screenshot::image(target.0.clone())).observe(save_to_disk(path));
    };
    let go = |script: &mut Script, step: Step| {
        script.step = step;
        script.clock = 0.0;
        script.next_key = 1.2;
    };

    let game = &GAMES[script.game.min(GAMES.len() - 1)];
    match script.step {
        Step::Menu => {
            if passed(1.5) && script.game == 0 {
                assert_eq!(*scene.get(), Scene::Menu, "starts in the menu");
                shoot(&mut script, "menu");
            }
            if now > 2.0 {
                next.set(game.scene);
                go(&mut script, Step::Play);
            }
        }
        Step::Play => {
            // Sweep the mouse around and mash the keyboard.
            mouse.0 = Vec2::new((now * 0.9).sin() * 800.0, (now * 1.7).cos() * 380.0);
            if now > script.next_key {
                script.next_key += 0.23;
                let code = MASH[script.keys % MASH.len()];
                script.keys += 1;
                key(code, ButtonState::Pressed);
                key(code, ButtonState::Released);
                if script.keys % 5 == 0 {
                    for state in [ButtonState::Pressed, ButtonState::Released] {
                        clicks.write(MouseButtonInput {
                            button: MouseButton::Left,
                            state,
                            window: Entity::PLACEHOLDER,
                        });
                    }
                }
            }
            for t in [1.0, 3.5, PLAY_SECONDS - 0.5] {
                if passed(t) {
                    assert_eq!(*scene.get(), game.scene, "mashing must not leave the game");
                    shoot(&mut script, game.name);
                }
            }
            if now > PLAY_SECONDS {
                key(KeyCode::Escape, ButtonState::Pressed);
                go(&mut script, Step::ShortHold);
            }
        }
        Step::ShortHold => {
            if passed(3.5) && script.game == 0 {
                shoot(&mut script, "holding-esc");
            }
            if now > HOLD_SECONDS - 0.4 {
                key(KeyCode::Escape, ButtonState::Released);
                assert_eq!(*scene.get(), game.scene, "a short hold must not leave the game");
                go(&mut script, Step::LongHold);
            }
        }
        Step::LongHold => {
            if passed(0.5) {
                assert_eq!(*scene.get(), game.scene, "a short hold must not leave the game");
                key(KeyCode::Escape, ButtonState::Pressed);
            }
            if now > HOLD_SECONDS + 0.8 {
                assert_eq!(*scene.get(), Scene::Menu, "a five second hold opens the menu");
                key(KeyCode::Escape, ButtonState::Released);
                info!("{} passed", game.name);
                script.game += 1;
                let step = if script.game == GAMES.len() { Step::Done } else { Step::Menu };
                go(&mut script, step);
            }
        }
        Step::Done => {
            if passed(1.0) {
                info!("self test passed");
                exit.write(AppExit::Success);
            }
        }
    }
}

fn logical(code: KeyCode) -> Key {
    let name = format!("{code:?}");
    match name.strip_prefix("Key").or_else(|| name.strip_prefix("Digit")) {
        Some(c) => Key::Character(c.to_lowercase().into()),
        None => Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
    }
}
EOF
cat >> Cargo.toml <<'EOF'

[target.'cfg(target_os = "linux")'.dependencies]
raw-window-handle = "0.6"
wayland-client = { version = "0.31", features = ["system"] }
wayland-protocols = { version = "0.32", features = ["client", "unstable"] }
EOF
grep -n '^system\|^\[features' -A3 ~/.cargo/registry/src/index.crates.io-*/wayland-client-0.31.15/Cargo.toml | head
nice cargo build 2>&1 | grep -E '^(error|warning)' -A9 | head -150
```

</details>

## Claude

Only two errors on a brand new Bevy version. Fixing them:

<details><summary>Command: Fix the two errors and rebuild</summary>

```sh
cd ~/childsplay
grep -rn 'struct Hdr' ~/.cargo/registry/src/index.crates.io-*/bevy_{camera,render,core_pipeline}-0.20.1/src | head
sed -i 's/use bevy::{post_process::bloom::Bloom, prelude::\*, render::view::Hdr};/use bevy::{camera::Hdr, post_process::bloom::Bloom, prelude::*};/' src/modes/sparkles.rs
sed -i 's/Kind::Key { ch: None, code } => drum = Some(code as usize),/Kind::Key { ch: None, .. } => drum = Some(smash.pos.x.abs() as usize),/' src/modes/music.rs
nice cargo build 2>&1 | grep -E '^(error|warning)' -A12 | head -170
```

</details>

<details><summary>Command: Build and run the windowless self test</summary>

```sh
cd ~/childsplay
sed -i 's/^    age: f32,\n}/&/; 0,/    age: f32,/s//    pub age: f32,/' src/fx.rs
sed -i 's/ANIMALS: \[(Emoji, &str); 24\]/ANIMALS: [(Emoji, \&str); 28]/; s/^    (emoji::CHICK, "chick"),/&\n    (emoji::CROCODILE, "crocodile"),\n    (emoji::BUTTERFLY, "butterfly"),\n    (emoji::BEE, "bee"),\n    (emoji::LADYBUG, "ladybug"),/' src/modes/mod.rs
sed -i 's/^struct Drum(f32);/struct Drum;/; s/Drum(side),/Drum,/' src/modes/music.rs
sed -i 's/"\/\/! Generated by tools\/make_atlas.py. Do not edit.\\n",/"\/\/! Generated by tools\/make_atlas.py. Do not edit.\\n",\n       "#![allow(dead_code, reason = \\"not every picture is in use yet\\")]\\n",/' tools/make_atlas.py
python3 tools/make_atlas.py $SCRATCH/emoji3d
nice cargo build 2>&1 | grep -E '^(error|warning)' -A12 | head -120
(time timeout 400 nice target/debug/childsplay --selftest $SCRATCH/shots) 2>&1 | grep -vE 'AdapterInfo' | tail -40; ls $SCRATCH/shots
```

</details>

## Claude

All eight games pass: mashing never exits a game, a 4.6s ESC hold doesn't either, and a 5s hold does. Now to see how it looks.

<details><summary>Command: Assemble screenshots into contact sheets</summary>

```sh
cd $SCRATCH/shots; sed -i 's/\.despawn();/.try_despawn();/' ~/childsplay/src/*.rs ~/childsplay/src/modes/*.rs
montage 00*.png 02*.png 04*.png 06*.png 07*.png 09*.png -tile 2x3 -geometry 960x540+4+4 ../m1.png; montage 11*.png 13*.png 15*.png 16*.png 18*.png 19*.png 21*.png 22*.png 24*.png 25*.png -tile 2x5 -geometry 960x540+4+4 ../m2.png
```

</details>

<details><summary>Command: Polish the games, extend the self test and rebuild</summary>

```sh
cd ~/childsplay
R=$(echo ~/.cargo/registry/src/index.crates.io-*/); grep -n 'pub enum GamepadConnection ' -A22 $R/bevy_input-0.20.1/src/gamepad.rs; grep -n 'pub enum RawGamepadEvent' -A10 $R/bevy_input-0.20.1/src/gamepad.rs; grep -n 'idle_inhibit' $R/wayland-protocols-0.32.13/src/wp.rs
python3 - <<'EOF'
import re
def sub(p, *pairs):
    s=open(p).read()
    for a,b in pairs:
        assert a in s, (p,a[:70]); s=s.replace(a,b,1)
    open(p,'w').write(s)

# --- frog
sub('src/modes/frog.rs',
('''    speed: f32,
    /// River''','''    speed: f32,
    /// Distance after which the lane repeats.
    lap: f32,
    /// River'''),
('''                Traffic { row, speed, greeted: 0.0 },''','''                Traffic { row, speed, lap: count as f32 * gap, greeted: 0.0 },'''),
('''            at.translation.x -= 2.0 * edge * t.speed.signum();''','''            at.translation.x -= t.lap * t.speed.signum();'''),
('''        let dir = smash.dir.unwrap_or(IVec2::Y);
        let edge = kit.view.half.x - 70.0;
        let from = at.translation.truncate();
''','''        let edge = kit.view.half.x - 70.0;
        let from = at.translation.truncate();
        // Clicks hop towards the pointer; any other button hops forward.
        let dir = smash.dir.unwrap_or_else(|| match (smash.kind, smash.pos - from) {
            (Kind::Click, to) if to.x.abs() > to.y.abs() && to.x.abs() > 70.0 => {
                IVec2::new(to.x.signum() as i32, 0)
            }
            (Kind::Click, to) if to.y < -70.0 => IVec2::NEG_Y,
            _ => IVec2::Y,
        });
'''),
('    input::{Smash, Who},','    input::{Kind, Smash, Who},'))

# --- jump: a whole rainbow from two halves
sub('src/modes/jump.rs',('''    kit.commands.spawn((
        scene(),
        kit.art.emoji(emoji::RAINBOW, 520.0),
        Transform::from_xyz(half.x * 0.55, 40.0, -95.0),
    ));
''','''    // The picture is one half of a rainbow; mirror it for the other.
    for right in [false, true] {
        let mut arc = kit.art.emoji(emoji::RAINBOW, 560.0);
        arc.flip_x = right;
        let side = if right { 1.0 } else { -1.0 };
        kit.commands.spawn((
            scene(),
            arc,
            Transform::from_xyz(half.x * 0.22 + side * 279.0, -20.0, -95.0),
        ));
    }
'''))

# --- letters: never an empty screen
sub('src/modes/letters.rs',
('10.0), 0.0);\n    let right','10.0), 0.0);\n    let right'),
('90.0, 10.0), 0.12);','90.0, 10.0), 0.06);'),('10.0), 0.22);','10.0), 0.12);'))
sub('src/fx.rs',('let t = (pop.age - pop.delay) / 0.35;','let t = (pop.age - pop.delay) / 0.3;'))

# --- numbers
sub('src/modes/numbers.rs',('.filter(|_| count.age > 1.0)','.filter(|_| count.age > 2.0 || count.age > end)'))

# --- catch: one runner per part of the meadow
s=open('src/modes/catch.rs').read()
s=s.replace('''    goal: Vec2,
''','''    goal: Vec2,
    /// Which part of the meadow it roams, so animals never pile up.
    part: usize,
''',1)
a=s.index('/// A place for runners'); b=s.index('fn refill(')
s=s[:a]+'''/// A place for a runner: in its own part of the meadow, clear of the friends.
fn meadow(kit: &Kit, part: usize) -> Vec2 {
    let half = kit.view.half;
    let width = 2.0 * half.x / AT_ONCE as f32;
    let left = -half.x + width * part as f32;
    Vec2::new(
        rnd(left + SIZE * 0.6, left + width - SIZE * 0.6),
        rnd(-half.y + 360.0, half.y - 170.0),
    )
}

'''+s[b:]
a=s.index('    if runners.iter().count() >= AT_ONCE'); b=s.index('    let color = pick(&PALETTE).with_alpha(0.5);')
s=s[:a]+'''    let Some(part) = (0..AT_ONCE).find(|part| runners.iter().all(|r| r.part != *part)) else {
        return;
    };
    // Somebody new each time, if there is anybody left.
    let seen = |e: Emoji| {
        runners.iter().any(|r| r.kind.0 == e) || friends.iter().any(|f| f.kind == e)
    };
    let new: Vec<_> = ANIMALS.into_iter().filter(|(e, _)| !seen(*e)).collect();
    let kind = pick(&new);
    let at = meadow(&kit, part);
'''+s[b:]
s=s.replace('Runner { kind, goal: meadow(&kit), age: 0.0 }','Runner { kind, goal: meadow(&kit, part), part, age: 0.0 }')
s=s.replace('r.goal = meadow(&kit);','r.goal = meadow(&kit, r.part);')
s=s.replace('''struct Friend {
''','''struct Friend {
    kind: Emoji,
''').replace('Friend { place: places,','Friend { kind: runner.kind.0, place: places,')
open('src/modes/catch.rs','w').write(s)

# --- keep the screen awake during a game
sub('src/guard.rs',
('''    use wayland_protocols::wp::keyboard''','''    use wayland_protocols::wp::idle_inhibit::zv1::client::{
        zwp_idle_inhibit_manager_v1::ZwpIdleInhibitManagerV1 as IdleManager,
        zwp_idle_inhibitor_v1::ZwpIdleInhibitorV1,
    };
    use wayland_protocols::wp::keyboard'''),
('''    delegate_noop!(Events: Manager);''','''    delegate_noop!(Events: Manager);
    delegate_noop!(Events: IdleManager);
    delegate_noop!(Events: ZwpIdleInhibitorV1);'''),
('''        active: Option<ZwpKeyboardShortcutsInhibitorV1>,
''','''        active: Option<ZwpKeyboardShortcutsInhibitorV1>,
        /// Controllers don't count as activity, so the screen would go dark.
        idle: Option<IdleManager>,
        awake: Option<ZwpIdleInhibitorV1>,
'''),
('''            Ok(Self { connection, queue, seat, manager, surface, active: None })''','''            let idle = globals.bind(&qh, 1..=1, ()).ok();
            Ok(Self { connection, queue, seat, manager, surface, active: None, idle, awake: None })'''),
('''            match (on, self.active.take()) {
                (true, None) => {
                    let qh = self.queue.handle();
                    self.active =
                        Some(self.manager.inhibit_shortcuts(&self.surface, &self.seat, &qh, ()));
                }
                (true, active) => self.active = active,
                (false, Some(active)) => active.destroy(),
                (false, None) => {}
            }
''','''            if on == self.active.is_some() {
                return;
            }
            if on {
                let qh = self.queue.handle();
                self.active =
                    Some(self.manager.inhibit_shortcuts(&self.surface, &self.seat, &qh, ()));
                self.awake =
                    self.idle.as_ref().map(|m| m.create_inhibitor(&self.surface, &qh, ()));
            } else {
                if let Some(active) = self.active.take() {
                    active.destroy();
                }
                if let Some(awake) = self.awake.take() {
                    awake.destroy();
                }
            }
'''))

# --- start options and screen sizes
sub('src/main.rs',
('''    if let Some(i) = args.iter().position(|a| a == "--selftest") {
        let dir = args.get(i + 1).cloned().unwrap_or_else(|| "selftest".into());
        selftest::build(&mut app, dir.into());
    } else {
        let windowed = args.iter().any(|a| a == "--windowed");''','''    let value = |flag: &str| {
        let i = args.iter().position(|a| a == flag)?;
        args.get(i + 1).map(String::as_str)
    };
    let mut first = Scene::Menu;
    if let Some(name) = value("--game") {
        let game = menu::GAMES.iter().find(|g| g.name.eq_ignore_ascii_case(name));
        let Some(game) = game else {
            let names: Vec<_> = menu::GAMES.iter().map(|g| g.name).collect();
            eprintln!("No game called {name:?}. Choose one of: {}", names.join(", "));
            std::process::exit(2);
        };
        first = game.scene;
    }
    app.insert_resource(menu::First(first));

    if let Some(dir) = value("--selftest") {
        let size = value("--size").and_then(|s| {
            let (w, h) = s.split_once('x')?;
            Some(UVec2::new(w.parse().ok()?, h.parse().ok()?))
        });
        selftest::build(&mut app, dir.into(), size.unwrap_or(UVec2::new(1920, 1080)));
    } else {
        let windowed = args.iter().any(|a| a == "--windowed");'''),
('''fn measure_view(mut view: ResMut<View>, window: Query<&Window>) {
    if let Ok(w) = window.single()
        && w.height() > 0.0
    {
        view.half = Vec2::new(540.0 * w.width() / w.height(), 540.0);
    }
}''','''fn measure_view(
    mut view: ResMut<View>,
    window: Query<&Window>,
    target: Option<Res<selftest::Target>>,
) {
    let size = target.map(|t| t.size.as_vec2()).or_else(|| window.single().ok().map(Window::size));
    if let Some(size) = size.filter(|s| s.y > 0.0) {
        view.half = Vec2::new(540.0 * size.x / size.y, 540.0);
    }
}'''))
sub('src/menu.rs',
('''/// The highlighted button''','''/// The screen to open at startup.
#[derive(Resource)]
pub struct First(pub Scene);

/// The highlighted button'''),
('''        .add_systems(Update, (|mut next: ResMut<NextState<Scene>>| next.set(Scene::Menu))
            .run_if(in_state(Scene::Loading)))''','''        .add_systems(
            Update,
            (|first: Res<First>, mut next: ResMut<NextState<Scene>>| next.set(first.0))
                .run_if(in_state(Scene::Loading)),
        )'''))

# --- selftest: sizes and two simulated controllers
sub('src/selftest.rs',
('pub struct Target(Handle<Image>);','pub struct Target {\n    image: Handle<Image>,\n    pub size: UVec2,\n}'),
('RenderTarget::Image(self.0.clone().into())','RenderTarget::Image(self.image.clone().into())'),
('pub fn build(app: &mut App, dir: PathBuf) {','pub fn build(app: &mut App, dir: PathBuf, size: UVec2) {'),
('''    .add_systems(PreStartup, |mut commands: Commands, mut images: ResMut<Assets<Image>>| {
        let image = Image::new_target_texture(1920, 1080, TextureFormat::Rgba8UnormSrgb, None);
        commands.insert_resource(Target(images.add(image)));
    })
    .add_systems(First, act);''','''    .add_systems(PreStartup, move |mut commands: Commands, mut images: ResMut<Assets<Image>>| {
        let image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
        commands.insert_resource(Target { image: images.add(image), size });
    })
    .add_systems(Startup, |mut commands: Commands, mut pads: MessageWriter<RawGamepadEvent>| {
        let players = [0, 1].map(|i| {
            let entity = commands.spawn_empty().id();
            let connection = GamepadConnection::Connected {
                name: format!("Test pad {i}"),
                vendor_id: None,
                product_id: None,
            };
            pads.write(GamepadConnectionEvent::new(entity, connection).into());
            entity
        });
        commands.insert_resource(TestPads(players));
    })
    .add_systems(First, (act, play_pads));'''),
('''fn act(''','''#[derive(Resource)]
struct TestPads([Entity; 2]);

/// Two more children, waving their sticks and pressing buttons.
fn play_pads(
    script: Res<Script>,
    pads: Res<TestPads>,
    mut down: Local<bool>,
    mut next: Local<f32>,
    time: Res<Time<Real>>,
    mut out: MessageWriter<RawGamepadEvent>,
) {
    let now = time.elapsed_secs();
    if script.step != Step::Play {
        return;
    }
    let press = now > *next;
    if press {
        *next = now + 0.2;
        *down = !*down;
    }
    for (i, pad) in pads.0.into_iter().enumerate() {
        let turn = now * 1.3 + i as f32 * 2.0;
        for (axis, value) in [(GamepadAxis::LeftStickX, turn.sin()), (GamepadAxis::LeftStickY, turn.cos())] {
            out.write(RawGamepadAxisChangedEvent::new(pad, axis, value).into());
        }
        if press {
            let value = if *down { 1.0 } else { 0.0 };
            let button = [GamepadButton::South, GamepadButton::East][i];
            out.write(RawGamepadButtonChangedEvent::new(pad, button, value).into());
        }
    }
}

fn act('''),
('Screenshot::image(target.0.clone())','Screenshot::image(target.image.clone())'),
('''    input::{
        ButtonState,
''','''    input::{
        ButtonState,
        gamepad::{
            GamepadConnection, GamepadConnectionEvent, RawGamepadAxisChangedEvent,
            RawGamepadButtonChangedEvent, RawGamepadEvent,
        },
'''))
EOF
sed -i 's/use rand::Rng;/use rand::Rng;/' src/art.rs
cargo fmt; nice cargo build 2>&1 | grep -E '^(error|warning)' -A14 | head -120
```

</details>

## Claude

Clean build. Next I'll run the unit tests and the self test at three screen shapes (16:9, 4:3, ultrawide), now with two simulated controllers joining in.

<details><summary>Command: Run unit tests and self tests at three screen sizes</summary>

```sh
cd ~/childsplay; S=$SCRATCH
nice cargo test 2>&1 | grep -E '^test |result|error' ; rm -rf $S/shots
for s in 1920x1080 1024x768 3440x1440; do (timeout 500 nice target/debug/childsplay --selftest $S/shots/$s --size $s > $S/$s.log 2>&1; echo "$s exit $?") & done; wait
grep -hE 'WARN|ERROR|panic|self test' $S/*.log | sort | uniq -c
cd $S/shots; for s in 1920x1080 1024x768 3440x1440; do montage $s/00* $s/03* $s/07* $s/09* $s/10* $s/12* $s/15* $s/18* $s/22* $s/25* -tile 3x4 -geometry 800x+4+4 ../$s.jpg; done
```

</details>

<details><summary>Command: Apply fixes and re-run the self test</summary>

```sh
cd ~/childsplay; S=$SCRATCH
grep -n 'pub struct Text2dShadow' -A12 ~/.cargo/registry/src/index.crates.io-*/bevy_sprite-0.20.1/src/text2d.rs
python3 - <<'EOF'
def sub(p, *pairs):
    s=open(p).read()
    for a,b in pairs:
        assert a in s, (p,a[:80]); s=s.replace(a,b,1)
    open(p,'w').write(s)
sub('src/modes/jump.rs',('side * 279.0','side * 242.0'))
sub('src/selftest.rs',
('mut pads: MessageWriter<RawGamepadEvent>','mut pads: MessageWriter<GamepadConnectionEvent>'),
('GamepadConnectionEvent::new(entity, connection).into()','GamepadConnectionEvent::new(entity, connection)'))
sub('src/input.rs',
('''    for (entity, pad) in &pads {
        let slot = slots.0.iter().position(|e| *e == entity).unwrap_or_else(|| {
            slots.0.push(entity);
            slots.0.len() - 1
        });
''','''    for (entity, pad) in &pads {
        // A controller joins with its first button press. Some keyboards claim
        // to be controllers too, and must not get a pointer of their own.
        let slot = slots.0.iter().position(|e| *e == entity).or_else(|| {
            pad.get_just_pressed().next()?;
            slots.0.push(entity);
            Some(slots.0.len() - 1)
        });
        let Some(slot) = slot else { continue };
'''))
sub('src/modes/letters.rs',
('''#[derive(Component)]
struct Strip(usize);
''','''/// An old page on its way out, so the screen is never empty.
#[derive(Component)]
struct Leaving(f32);

#[derive(Component)]
struct Strip(usize);
'''),
('(press, strip).chain()','(press, leave, strip).chain()'),
('''            kit.commands.entity(entity).try_despawn();
        }
        show''','''            kit.commands.entity(entity).remove::<(Shown, PopIn, Jelly)>().insert(Leaving(0.0));
        }
        show'''),
('''/// The alphabet along the bottom''','''/// Old pages drop away behind the new one.
fn leave(mut kit: Kit, mut old: Query<(Entity, &mut Leaving, &mut Transform)>) {
    for (entity, mut l, mut at) in &mut old {
        l.0 += kit.dt() * 3.0;
        at.translation.y -= l.0 * 2600.0 * kit.dt();
        at.translation.z = 5.0;
        at.scale = Vec3::splat((1.0 - l.0 * 0.5).max(0.0));
        if l.0 >= 1.0 {
            kit.commands.entity(entity).try_despawn();
        }
    }
}

/// The alphabet along the bottom'''))
sub('src/menu.rs',('''                            art.text(game.name, 50.0, Color::WHITE),
''','''                            art.text(game.name, 50.0, Color::WHITE),
                            Text2dShadow {
                                offset: Vec2::new(0.0, -4.0),
                                color: Color::srgba(0.0, 0.0, 0.0, 0.4),
                            },
'''),('use bevy::{app::AppExit, prelude::*};','use bevy::{app::AppExit, prelude::*, sprite::Text2dShadow};'))
EOF
cargo fmt; nice cargo build 2>&1 | grep -E '^(error|warning)' -A14 | head -60
rm -rf $S/shots; timeout 500 nice target/debug/childsplay --selftest $S/shots > $S/a.log 2>&1; echo exit $?; grep -E 'WARN|panic|ERROR|self test' $S/a.log
cd $S/shots; montage 00* 02* 08* 09* 10* 11* 12* 13* 17* 18* 19* 24* -tile 3x4 -geometry 800x+4+4 ../a.jpg
```

</details>

<details><summary>Command: Check sprite draw ordering in Bevy 0.20</summary>

```sh
cd ~/.cargo/registry/src/index.crates.io-*/; grep -rn 'sort_key' bevy_sprite_render-0.20.1/src/render/mod.rs bevy_sprite_render-0.20.1/src/text2d/*.rs | head; grep -n 'SpriteAlphaMode' -B6 -A22 bevy_sprite-0.20.1/src/sprite.rs | sed -n '/pub enum/,/^}/p;/enum SpriteAlphaMode/,$p' | head -60; grep -n 'sort_key' -B25 bevy_sprite_render-0.20.1/src/render/mod.rs | head -80
```

</details>

<details><summary>Command: Apply remaining fixes and capture a closer look at Letters</summary>

```sh
cd ~/childsplay; S=$SCRATCH
grep -n 'for (entity, pad) in &pads' -A14 src/input.rs | head -20
python3 - <<'EOF'
import re
def sub(p, *pairs):
    s=open(p).read()
    for a,b in pairs:
        assert a in s, (p,a[:80]); s=s.replace(a,b,1)
    open(p,'w').write(s)
s=open('src/input.rs').read()
s,n=re.subn(r'let slot = slots\s*\.0\s*\.iter\(\)\s*\.position\(\|e\| \*e == entity\)\s*\.unwrap_or_else\(\|\| \{\s*slots\.0\.push\(entity\);\s*slots\.0\.len\(\) - 1\s*\}\);','''// A controller joins with its first button press. Some keyboards claim
        // to be controllers too, and must not get a pointer of their own.
        let slot = slots.0.iter().position(|e| *e == entity).or_else(|| {
            pad.get_just_pressed().next()?;
            slots.0.push(entity);
            Some(slots.0.len() - 1)
        });
        let Some(slot) = slot else { continue };''',s)
assert n==1; open('src/input.rs','w').write(s)
s=open('src/modes/letters.rs').read()
for a,b in [('#[derive(Component)]\nstruct Strip(usize);\n','/// An old page on its way out, so the screen is never empty.\n#[derive(Component)]\nstruct Leaving(f32);\n\n#[derive(Component)]\nstruct Strip(usize);\n'),
 ('(press, strip)','(press, leave, strip)'),
 ('''            kit.commands.entity(entity).try_despawn();
        }
        show''','''            kit.commands
                .entity(entity)
                .remove::<(Shown, PopIn, Jelly)>()
                .insert(Leaving(0.0));
        }
        show'''),
 ('/// The alphabet along the bottom','''/// Old pages drop away behind the new one.
fn leave(mut kit: Kit, mut old: Query<(Entity, &mut Leaving, &mut Transform)>) {
    for (entity, mut l, mut at) in &mut old {
        l.0 += kit.dt() * 3.0;
        at.translation.y -= l.0 * 2600.0 * kit.dt();
        at.translation.z = 5.0;
        at.scale = Vec3::splat((1.0 - l.0 * 0.5).max(0.0));
        if l.0 >= 1.0 {
            kit.commands.entity(entity).try_despawn();
        }
    }
}

/// The alphabet along the bottom''')]:
    assert a in s,a[:60]; s=s.replace(a,b,1)
open('src/modes/letters.rs','w').write(s)
s=open('src/menu.rs').read()
i=s.index('art.text(game.name, 50.0, Color::WHITE),'); j=i+len('art.text(game.name, 50.0, Color::WHITE),')
s=s[:j]+'\nText2dShadow { offset: Vec2::new(0.0, -4.0), color: Color::srgba(0.0, 0.0, 0.0, 0.4) },'+s[j:]
s=s.replace('prelude::*};','prelude::*, sprite::Text2dShadow};',1); open('src/menu.rs','w').write(s)
# selftest --game plays just one
s=open('src/selftest.rs').read()
s=s.replace('size: UVec2) {','size: UVec2, only: Option<usize>) {',1).replace('game: 0,','game: only.unwrap_or(0),\n        last: only.unwrap_or(GAMES.len() - 1),',1).replace('    game: usize,\n','    game: usize,\n    last: usize,\n',1).replace('script.game == GAMES.len()','script.game > script.last')
open('src/selftest.rs','w').write(s)
s=open('src/main.rs').read()
s=s.replace('size.unwrap_or(UVec2::new(1920, 1080))','size.unwrap_or(UVec2::new(1920, 1080)), only').replace('let mut first = Scene::Menu;','let mut first = Scene::Menu;\n    let mut only = None;').replace('menu::GAMES.iter().find(|g|','menu::GAMES.iter().position(|g|').replace('first = game.scene;','first = menu::GAMES[game].scene;\n        only = Some(game);')
s=s.replace('    app.insert_resource(menu::First(first));\n','').replace('    if let Some(dir) = value("--selftest") {','    if let Some(dir) = value("--selftest") {\n        first = Scene::Menu;').replace('    app.init_state::<Scene>()','    app.insert_resource(menu::First(first))\n        .init_state::<Scene>()')
open('src/main.rs','w').write(s)
EOF
sed -i 's/for t in \[1.0, 3.5, PLAY_SECONDS - 0.5\]/for t in [1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 5.0, 6.5]/' src/selftest.rs
cargo fmt; nice cargo build 2>&1 | grep -E '^(error|warning)' -A14 | head -60
rm -rf $S/l; timeout 100 nice target/debug/childsplay --selftest $S/l --game letters >$S/l.log 2>&1; echo $?; cd $S/l; montage *Letters.png -tile 3x3 -geometry 800x+4+4 ../l.jpg
```

</details>

<details><summary>Command: Fix the lookup, rebuild and capture Letters</summary>

```sh
cd ~/childsplay; S=$SCRATCH
sed -i 's/\.find(|g| g\.name\.eq/.position(|g| g.name.eq/; s/^            \.find(|g|/            .position(|g|/' src/main.rs; sed -n 68,92p src/main.rs
nice cargo build 2>&1 | grep -E '^(error|warning)' -A14 | head -60
timeout 100 nice target/debug/childsplay --selftest $S/l --game letters >$S/l.log 2>&1; echo $?; cd $S/l; montage *Letters.png -tile 3x3 -geometry 800x+4+4 ../l.jpg
```

</details>

<details><summary>Command: Read the 2D transparent phase sort and sprite batching</summary>

```sh
cd ~/.cargo/registry/src/index.crates.io-*/; grep -n 'for Transparent2d' -A45 bevy_core_pipeline-0.20.1/src/core_2d/mod.rs | grep -n 'sort\|fn ' ; grep -rn 'fn sort\|radsort\|sort_unstable\|sort_by' bevy_render-0.20.1/src/render_phase/mod.rs bevy_core_pipeline-0.20.1/src/core_2d/mod.rs; sed -n 560,760p bevy_sprite_render-0.20.1/src/render/mod.rs
```

</details>

<details><summary>Command: Read the phase container and its sort system</summary>

```sh
cd ~/.cargo/registry/src/index.crates.io-*/; sed -n 290,392p bevy_core_pipeline-0.20.1/src/core_2d/mod.rs; sed -n 1850,1990p bevy_render-0.20.1/src/render_phase/mod.rs; sed -n 2275,2320p bevy_render-0.20.1/src/render_phase/mod.rs; sed -n 440,478p bevy_sprite_render-0.20.1/src/render/mod.rs; sed -n 504,530p bevy_sprite_render-0.20.1/src/render/mod.rs
```

</details>

<details><summary>Command: Read sprite and text extraction</summary>

```sh
cd ~/.cargo/registry/src/index.crates.io-*/; grep -n 'fn extract_sprites' -A125 bevy_sprite_render-0.20.1/src/render/mod.rs; grep -rn 'fn extract_text2d_sprite' -A150 bevy_sprite_render-0.20.1/src/text2d/mod.rs | grep -v '^--' | cut -d- -f3- | head -170
```

</details>

## Claude

Reading the renderer doesn't explain it: the sort is stable and keyed on z. I'll stop theorising and dump the actual depths at the moment a picture is hidden.

<details><summary>Command: Temporarily log sprite depths in Letters</summary>

```sh
cd ~/childsplay; S=$SCRATCH; cp src/modes/letters.rs $S/letters.bak
cat >> src/modes/letters.rs <<'EOF'
fn debug_z(
    q: Query<(Entity, &GlobalTransform, Option<&Sprite>, Option<&Text2d>, &ViewVisibility)>,
    mut n: Local<u32>,
) {
    *n += 1;
    if *n % 30 != 0 { return; }
    let mut v: Vec<_> = q.iter().filter(|(_, t, ..)| t.translation().z > 4.0 && t.translation().z < 12.0)
        .map(|(e, t, s, x, vis)| (t.translation().z, format!("{e} z={} sz={} {} vis={}", t.translation().z, t.scale().z,
            x.map(|x| x.0.clone()).unwrap_or_else(|| s.map(|s| format!("{:?} atlas={}", s.custom_size, s.texture_atlas.is_some())).unwrap_or("-".into())), vis.get()))).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("--- frame {}", *n);
    for (_, s) in v { println!("{s}"); }
}
EOF
sed -i 's/(press, leave, strip)/(press, leave, strip, debug_z)/' src/modes/letters.rs
nice cargo build 2>&1 | grep -E '^error' -A14; timeout 30 nice target/debug/childsplay --selftest $S/l2 --game letters 2>&1 | grep -vE 'INFO|WARN' | sed -n 1,70p
```

</details>

## Claude

The depths are right (card 9.9, picture 10), so my game logic is correct and the fault is further down. Looking at how sliced sprites are extracted:

<details><summary>Command: Read sprite extraction and check the new shots</summary>

```sh
cd ~/.cargo/registry/src/index.crates.io-*/; grep -rn 'fn extract_sprites' bevy_sprite_render-0.20.1/src; sed -n 330,440p bevy_sprite_render-0.20.1/src/render/mod.rs; grep -rn 'transient_items' bevy_*-0.20.1/src | head; S=$SCRATCH; cd $S/l2 && ls && montage *Letters.png -tile 4x -geometry 400x+2+2 ../l2.jpg
```

</details>

<details><summary>Command: Check phase cleanup and system ordering</summary>

```sh
cd ~/.cargo/registry/src/index.crates.io-*/; sed -n 1660,1725p bevy_render-0.20.1/src/render_phase/mod.rs; grep -rn 'sort_phase_system\|queue_sprites\|sweep_old\|PhaseSort' bevy_*-0.20.1/src --include=*.rs | grep -v '^bevy_pbr' ; grep -n 'impl FloatOrd' -A30 bevy_math-0.20.1/src/float_ord.rs; grep -n 'add_systems' -A22 bevy_sprite_render-0.20.1/src/lib.rs | sed -n 1,80p; grep -A2 'name = "indexmap"' ~/work/childsplay/Cargo.lock
```

</details>

<details><summary>Command: Confirm that 2D mesh items keep a stale sort depth</summary>

```sh
cd ~/.cargo/registry/src/index.crates.io-*/; F=$(grep -rln 'fn queue_material2d_meshes' bevy_sprite_render-0.20.1/src); echo $F; grep -n 'sort_key\|add_retained\|add_transient\|mesh_z\|dirty\|translation.z\|for .*visible' $F; grep -n 'fn queue_material2d_meshes' -A75 $F | sed -n 30,110p
```

</details>

<details><summary>Command: Fix the draw-order bug and verify on Letters twice</summary>

```sh
cd ~/childsplay; S=$SCRATCH; cp $S/letters.bak src/modes/letters.rs
python3 - <<'EOF'
import glob,re
for p in glob.glob('src/**/*.rs',recursive=True):
    s=open(p).read(); o=s
    s=s.replace('with_scale(Vec3::ZERO)','with_scale(flat(0.0))')
    s=re.sub(r'(\.scale = )Vec3::splat\(',r'\1flat(',s)
    if s!=o:
        if not p.endswith('art.rs'):
            s=re.sub(r'(art::\{)',r'\1flat, ',s,1) if 'art::{' in s else s
        open(p,'w').write(s); print(p, 'flat' in s.split('fn ')[0])
p='src/art.rs'; s=open(p).read()
s=s.replace('/// Frame-rate independent','''/// A scale for flat things. Depth must stay at 1: Bevy fixes a sprite's drawing
/// order when it first appears, and scaling depth from 0 would leave parents and
/// children at the same depth, drawn in random order. For the same reason, don't
/// change a sprite's z after spawning it.
pub fn flat(scale: f32) -> Vec3 {
    Vec3::new(scale, scale, 1.0)
}

/// Frame-rate independent''',1); open(p,'w').write(s)
p='src/modes/letters.rs'; s=open(p).read()
s=s.replace('        at.translation.z = 5.0;\n','')
s=s.replace('''    index: usize,
    age: f32,
}''','''    index: usize,
    age: f32,
    /// Pages turned so far. Each page lies on top of the one before.
    turned: u32,
}''',1)
s=s.replace('*page = Page { index, age: 0.0 };','*page = Page { index, age: 0.0, turned: page.turned + 1 };')
s=s.replace('show(&mut kit, index);','show(&mut kit, index, page.turned);').replace('show(&mut kit, 0);','show(&mut kit, 0, 0);').replace('fn show(kit: &mut Kit, index: usize) {','fn show(kit: &mut Kit, index: usize, turned: u32) {\n    let z = 10.0 + (turned % 100) as f32 * 0.2;')
s=s.replace('90.0, 10.0)','90.0, z)').replace('-315.0, 10.0)','-315.0, z)')
open(p,'w').write(s)
p='src/modes/frog.rs'; s=open(p).read()
s=s.replace('Transform::from_translation(at.extend(20.0))','Transform::from_translation(at.extend(20.0 + who.index() as f32 * 0.5))'); open(p,'w').write(s)
EOF
grep -n 'splat(' src/*.rs src/modes/*.rs | grep -i 'vec3'
cargo fmt; nice cargo build 2>&1 | grep -E '^(error|warning)' -A14 | head -50
grep -n 'turned + 1' -B2 -A3 src/modes/letters.rs
for i in 1 2; do timeout 100 nice target/debug/childsplay --selftest $S/l$i --game letters >$S/l.log 2>&1; echo $?; done; cd $S; montage l1/*Letters.png l2/*Letters.png -tile 4x -geometry 500x+2+2 l2.jpg
```

</details>

<details><summary>Command: Write docs and scripts, then run a real window for six seconds</summary>

```sh
cd ~/childsplay
sed -i 's/(jelly.age \* 22.0).sin() \* 0.25/(jelly.age * 22.0).sin() * 0.15/' src/fx.rs
python3 - <<'EOF'
p='src/modes/letters.rs'; s=open(p).read()
s=s.replace('let size = (side * 0.95).min(400.0);','// "Mm" and "Ww" are wide, so leave them some room.\n    let size = (side * 0.85).min(360.0);'); open(p,'w').write(s)
EOF
cat >> Cargo.toml <<'EOF'

[profile.release]
lto = "thin"
strip = true
EOF
sed -i '/^\[dependencies\]/i # The whole game, sounds and pictures included, is one self-contained file.\n' Cargo.toml; sed -i '/^# The whole game/,+1d' Cargo.toml
printf '/target\n' > .gitignore
cat > play.sh <<'EOF'
#!/bin/sh
# Builds the game if needed and starts it. Options are passed on, for example:
#   ./play.sh --game letters
cd "$(dirname "$0")" && exec cargo run --release --quiet -- "$@"
EOF
cat > install.sh <<'EOF'
#!/bin/sh
# Adds Childsplay to your app launcher, for this user only.
# Undo with: rm ~/.local/bin/childsplay ~/.local/share/applications/childsplay.desktop
set -e
cd "$(dirname "$0")"
cargo build --release
mkdir -p ~/.local/bin ~/.local/share/applications
install -m 755 target/release/childsplay ~/.local/bin/childsplay
cat > ~/.local/share/applications/childsplay.desktop <<END
[Desktop Entry]
Type=Application
Name=Childsplay
Comment=Toddler-proof mini games
Exec=$HOME/.local/bin/childsplay
Icon=applications-games
Categories=Game;KidsGame;
END
echo "Installed. Look for Childsplay in your launcher, or run: ~/.local/bin/childsplay"
EOF
chmod +x play.sh install.sh
cat > README.md <<'EOF'
# Childsplay

A fullscreen game for toddlers who want to smash the keyboard, wave the mouse
and mash controllers. Every key, click and button does something nice, nothing
can be lost, and they can't get out by accident.

    ./play.sh                     # build and play
    ./play.sh --game "froggy hop" # go straight into one game
    ./install.sh                  # add it to your app launcher

**To leave a game, hold ESC for 5 seconds.** Five dots at the top count along.
In the menu, hold the "Hold to quit" button to close the game.

## The games

| Game | What happens |
| --- | --- |
| Bubbles | Touch a bubble with the pointer to pop it. Keys pop the bubble nearest their place on the keyboard. |
| Fireworks | Every key launches a rocket, and the mouse paints glowing trails. |
| Froggy Hop | Any key hops forward, arrows steer. Cars honk and bounce you back a step; nobody gets hurt. |
| Rabbit Run | The world rolls by. Any key jumps, up to three times in the air. Collect treats, bounce on mushrooms. |
| Catch Me | Pointing practice: reach an animal and it says hello. Eight friends make a party. |
| Letters | Press a letter to see it, hear it and meet something that starts with it. |
| Counting | Press a number and that many animals arrive, counted out loud. |
| Music | A rainbow xylophone. All the notes fit together, whatever gets mashed. |

Keyboard and mouse are one player. Each controller joins as another, with its
own colour, when a button on it is pressed. In Froggy Hop and Rabbit Run it gets
its own animal.

## What is blocked, and what can't be

During a game, on Wayland, the desktop is asked to pass its shortcuts to the
game (SUPER, ALT+TAB, ALT+F4 and so on). Your normal shortcuts come back in the
menu, and also if the game ever crashes. The mouse is kept inside the window and
the screen won't go to sleep.

No app can block these, so keep them in mind:

* CTRL+ALT+F1 to F12 (switches to a text console; CTRL+ALT+F1 or F2 usually goes back)
* The power and sleep buttons
* On X11, desktop shortcuts are not blocked. Use Wayland.

The log prints `desktop shortcuts are blocked` when the lock is active. Some
desktops, such as GNOME, ask for permission the first time. On Hyprland, binds
with the `p` flag (`bindp`) deliberately ignore this lock.

## For developers

    cargo test                                  # unit tests
    cargo run -- --selftest shots               # plays every game without a window
    cargo run -- --selftest shots --size 1024x768 --game letters
    cargo run -- --windowed

The self test mashes keys, mouse and two pretend controllers, takes screenshots,
and checks that mashing or a short ESC hold never leaves a game.

`tools/` holds the scripts that made the pictures and the voice. You only need
them to add more.

## Credits

Pictures: [Noto Emoji](https://github.com/googlefonts/noto-emoji) by Google, SIL
Open Font License 1.1 (`assets/LICENSE-noto-emoji.txt`). Font: Lato by Łukasz
Dziedzic, SIL Open Font License 1.1. Voice: made with Piper, using a model
trained on the public-domain LJ Speech recordings. Made with Bevy.
EOF
cargo fmt; nice cargo build 2>&1 | grep -E '^(error|warning)' -A9
(nice cargo build --release > $SCRATCH/rel.log 2>&1 &) 
timeout 6 target/debug/childsplay --windowed --game bubbles 2>&1 | grep -vE 'AdapterInfo|mapping' | cut -c1-220; echo "exit ${PIPESTATUS[0]}"
```

</details>

<details><summary>Command: Run a real window for seven seconds and read its log</summary>

```sh
cd ~/childsplay; L=$SCRATCH/win.log; timeout 7 target/debug/childsplay --windowed --game bubbles > $L 2>&1; echo "exit $?"; sed 's/\x1b\[[0-9;]*m//g' $L | cut -c1-260; tail -3 $SCRATCH/rel.log
```

</details>

## Claude

Working for real: Hyprland answered `desktop shortcuts are blocked`. I'll take fresh full captures, then hand the game to an independent reviewer.

<details><summary>Command: Release build, full self tests, unit tests and lints</summary>

```sh
cd ~/childsplay; S=$SCRATCH
nice cargo build --release 2>&1 | tail -3; ls -la target/release/childsplay
rm -rf $S/shots; for s in 1920x1080 1024x768; do (timeout 300 target/release/childsplay --selftest $S/shots/$s --size $s > $S/$s.log 2>&1; echo "$s exit $?") & done; wait; grep -hE 'WARN|ERROR|panic' $S/1*.log | grep -v mapping; cargo test 2>&1 | grep 'test result'; cargo clippy 2>&1 | grep -E '^(warning|error)' | sort | uniq -c; ls $S/shots/1920x1080 | wc -l
```

</details>

<details><summary>Command: Clean up lints</summary>

```sh
cd ~/childsplay; S=$SCRATCH
sed -i 's/\b6\.28\b/TAU/g; s/\b3\.14\b/PI/g; s/std::f32::consts::PI\b/PI/g; s/std::f32::consts::TAU\b/TAU/g' src/*.rs src/modes/*.rs
sed -i 's/^use std::f32::consts::TAU;/use std::f32::consts::{PI, TAU};/; s/^use TAU;/use std::f32::consts::{PI, TAU};/' src/sound.rs
for f in src/fx.rs src/modes/*.rs; do u=$(grep -oE '\b(PI|TAU)\b' $f | sort -u | paste -sd, ); [ -n "$u" ] && sed -i "0,/^use bevy/s//use std::f32::consts::{$u};\nuse bevy/" $f; done
cat >> Cargo.toml <<'EOF'

# Bevy systems naturally take many parameters with long query types.
[lints.clippy]
too_many_arguments = "allow"
type_complexity = "allow"
EOF
cargo clippy --fix --allow-no-vcs 2>&1 | grep -E '^(warning|error)' -A6 | head -40; cargo fmt; cargo clippy 2>&1 | grep -E '^(warning|error)' -A8 | head -40; grep -n '^use std' src/sound.rs src/fx.rs src/modes/*.rs; wc -l src/*.rs src/modes/*.rs | tail -1
```

</details>

<details><summary>Command: Finish lint cleanup and retest</summary>

```sh
cd ~/childsplay
sed -i 's/\bState_\b/Status/g; s/Ready(Lock),/Ready(Box<Lock>),/; s/Ok(lock) => Status::Ready(lock)/Ok(lock) => Status::Ready(Box::new(lock))/' src/guard.rs; cargo fmt; cargo clippy 2>&1 | grep -E '^(warning|error)' -A8; cargo build 2>&1 | tail -1; cargo test 2>&1 | grep 'test result'
```

</details>

## Claude asks an independent reviewer

> You are an independent, demanding reviewer. Rate the game in ~/childsplay (Rust, Bevy 0.20) from 1 to 10. Be honest: 10 means you would hand it to two toddlers today and could not name a change that materially matters. Do not inflate, and do not invent filler problems either.
> 
> What the parent asked for, verbatim: "we have two toddlers that want to smash keyboard and play with the mouse and game controllers, the problem is they keep pressing key combinations that get out of games, or they press keys that dont do anything. So I want you to build a rust bevy game that is fullscreen and we have to hold ESC for 5 seconds to get to the menu out of the actual gameplay. Then in the menu there should be a few different gameplay modes. Can you come up with 5 game play modes, ranging from bubble popping, something like frogger, mario, or just visual stimulus like colours and particles. Also some learning modes like the letters, numbers, sounds. And pointing games with the mouse." Later: "continue building out the childsplay game with different game modes. Continue until an agent rates it 10 out of 10."
> 
> How to look at it:
> - Read README.md and all of src/ (about 5000 lines).
> - Screenshots of every game from an automated run are in $SCRATCH/shots/1920x1080 and .../shots/1024x768. View plenty of them with Read.
> - You can make new ones without opening a window: `target/debug/childsplay --selftest DIR [--size WxH] [--game "froggy hop"]` from the repo (write DIR under $SCRATCH/review/). `cargo test` and `cargo clippy` are fine too.
> - Do NOT launch the game without --selftest: this is someone's live desktop, and it would take over their screen. Do NOT modify anything in the repo. You cannot hear audio, but you can inspect the synthesis code and the ogg files in assets/voice (ffprobe, or ffmpeg volumedetect).
> 
> Judge: (1) toddler-proofing and whether every input in every game does something, including sticks, d-pads, triggers, scroll wheel, modifier keys and key repeat; (2) fun, feedback and age fit for roughly 1 to 4 years; (3) two or more children playing at once; (4) learning value and correctness; (5) visuals and layout on different screens; (6) sound: pleasant, not too loud, not overwhelming; (7) parent experience; (8) code bugs, panics, unbounded growth, performance; (9) variety of modes against the request.
> 
> Report: the score, then a ranked list of concrete problems with file:line, why each matters to this family, and a suggested fix. Separate "must fix before 10" from "nice to have". Verify bug claims in the code or by running it before listing them, and say which ones you verified.

## Claude

The game is built and playable now. An independent reviewer is going through it, and I'll keep fixing things until it scores 10/10.

To try it:

```
cd ~/work/childsplay
./play.sh
```

**To get out of a game, hold ESC for 5 seconds.** Five dots at the top count along. To close it completely, hold the "Hold to quit" button in the menu.

| Play | Learn and point |
|---|---|
| **Bubbles**: touch bubbles to pop them, with animals inside | **Letters**: "G is for giraffe", with picture and voice |
| **Fireworks**: every key launches a rocket, the mouse paints trails | **Counting**: press 7 and seven things arrive, counted out loud |
| **Froggy Hop**: any key hops, and cars only bounce you back | **Music**: a rainbow xylophone where any mashing sounds nice |
| **Rabbit Run**: Mario-style, with no way to lose | **Catch Me**: point at animals and they say hello |

Keyboard and mouse together are one player. Each controller joins as another when one of its buttons is pressed.

**What I checked**
- **Staying in the game:** an automated run mashed keys, mouse and two simulated controllers in all eight games. Mashing never left a game, and neither did letting go of ESC just before 5 seconds.
- **Shortcuts:** in a short real-window test, Hyprland confirmed it was blocking desktop shortcuts like SUPER and ALT+TAB during play. They come back in the menu.

**What I haven't checked**
- **Real controllers and sound:** I haven't tested a physical controller, and I can't hear the audio. Check the volume before handing it over.
- **Shortcuts that still get through:** no app can block CTRL+ALT+F1 to F12 or the power button. Hyprland binds made with `bindp` also get through.

## Reviewer's report

#### Score: 8 / 10

This is a polished, kind toddler game. It looks lovely and has 8 distinct modes against the 5 requested. Nothing can be lost, the ESC hold is done properly, and the shortcut blocking is real. It is not a 10. Some inputs the family will use still do nothing, the Letters game cuts off its own lesson while being mashed, and one game crashes on tall screens.

**What I checked**
- I read all of src/ and the README. `cargo test` passes 9/9 and clippy is clean.
- I viewed screenshots of all 8 games at 1920x1080 and 1024x768.
- I ran self-tests of all 8 games at 1080x1920, Catch Me at 1200x1600, and Counting at 3440x1440.
- I measured the voice clips and simulated the note mix.
- I did not test a live window, real controllers, or whether the Wayland lock activates. I could not listen to the audio.

#### Must fix before 10

1. **Letters: mashing cuts off every word.** `modes/letters.rs:45` (`MIN_SHOW = 1.1`), `:158`, `:194`; `sound.rs:225-228`
   - Every letter clip lasts 1.18 to 1.70 s, but a new page is allowed after 1.1 s and stops the old voice. X's final word is spoken at about 0.88-1.44 s and V's runs to 1.52 s, so a mashing child hears "X is in b-".
   - This is the main learning mode, and mashing is how these children play.
   - Fix: wait for the current clip to finish (about 1.8 s, or clip length plus 0.2 s).
   - Also remember the last real letter pressed while waiting. Today it is only tossed as a small picture and never gets its page.
   - *Verified: ffprobe/silencedetect and code.*

2. **The scroll wheel does nothing in any game.** Nothing in `src/` reads wheel input (`input.rs:226-262` reads only keys and mouse buttons).
   - "They press keys that don't do anything" was one of the parent's two complaints, and toddlers love the wheel.
   - Fix: turn wheel movement into a rate-limited `Smash` at the pointer, about one per 0.12 s so a free-spinning wheel cannot flood the game.
   - *Verified: code search.*

3. **Rabbit Run has dead buttons.** `modes/jump.rs:322-324`
   - Anything with `dir.y <= 0` is skipped. Down arrow, S, d-pad down and stick down therefore do nothing: no movement, sound or sparkle.
   - Left/right and A/D make no sound, and a quick tap only nudges the animal.
   - Fix: make down do a squash, spin or fast drop with a "boing". Give sideways presses a puff and a note.
   - *Verified: code.*

4. **Holding a stick, d-pad or arrow in Froggy Hop gives one hop, then nothing.** `input.rs:305-321` (fires once until re-centred), `input.rs:235` (key repeat dropped), `frog.rs:251`
   - A 1 to 3-year-old pushes a stick and keeps it there. The frog hops once and the controller looks broken.
   - Fix: repeat the hop about every 0.35 s while a direction is held. `Lean` already does this for left/right in Rabbit Run.
   - Holding any ordinary key is also silent in every game after the first press. A slow, gentle repeat (about 3 per second) would cover a child leaning on the keyboard.
   - *Verified: code.*

5. **A controller is dead until a button is pressed.** `input.rs:202-209`
   - A child who only waggles the sticks gets no pointer or animal.
   - The reason in the comment is sound: two devices on this machine do register as unmapped gamepads.
   - Fix: also let a controller join when a stick goes from near 0 to above 0.6. That ignores a fake device with a constant value.
   - *Verified: code.*

6. **Catch Me crashes on tall screens.** `modes/catch.rs:105-113`, `art.rs:30`
   - The random range is empty when the screen is narrower than about 0.77:1. The game panics with "cannot sample empty range" and drops the children to the desktop.
   - Today's 1920x1080 monitor is safe. A rotated monitor or a narrow `--windowed` window is not.
   - Fix: clamp the margin in `meadow`, and make `rnd` tolerate `lo > hi`. Add a portrait size to the self-test.
   - *Verified by running: panics at 1080x1920 and 1200x1600. The other seven games passed at 1080x1920.*

7. **When everyone plays, many notes go silent.** `sound.rs:14-15`, `:192-215`, `:76`
   - At most 14 sounds may play at once, each note holds its place for 1.3 s though it is nearly inaudible well before that, and new sounds are dropped rather than old ones.
   - My simulation of random notes dropped about 13% at 10 notes/s, 39% at 15 and 50% at 20. Two children mashing while a pointer sweeps the bars can reach that. In Music, a key with no note breaks the whole idea.
   - The same cap can swallow the "Tada" and chimes.
   - The mix also peaks at about 1.2 to 1.6x full scale in short moments, so it can crackle.
   - Fix: stop the oldest sound to make room, shorten notes to about 0.8 s, reserve room for Tada, and lower per-sound volume as more play.
   - *Cap verified in code; drop rates and peaks are from simulation, notes only.*

8. **Yellow letters and numbers on white are hard to see.** `art.rs:18`, `letters.rs:76,134`, `numbers.rs:79`
   - C, K, S and the number 2 (also 10) are pale yellow on a white card. These are the shapes being taught.
   - Fix: use darker shades for text on white cards, or put white text on a coloured card.
   - *Verified: screenshots for C and 2; palette index for the others.*

#### Worth doing (I would do the first two)

9. **Keyboard child and mouse child share one animal in Froggy Hop and Rabbit Run.** `input.rs:20-23, 254-261`. The family has two toddlers, a keyboard and a mouse, so this is the likeliest pairing, and they will fight over one frog. Let the first mouse click add a separate animal. It is documented as a choice, so I have not made it a blocker. *Verified: code.*

10. **There is no volume control.** `menu.rs:182-219` offers only "Tune: on/off". During a game the desktop lock should also block the volume keys: none of this machine's Hyprland binds has the bypass flag. A parent would then need a 5 s hold first. Add "Sound: quiet / normal" to the menu. *Code and bind list checked; not tried live.*

11. **No on-screen warning if shortcut blocking fails.** `guard.rs:180-183, 296-302` only writes to the log. Someone starting from the launcher never sees that, and escaping by key combination was the parent's main complaint. Show one small line in the menu when the lock is unavailable or was refused.

12. **"Sounds" as a learning mode is thin.** Music is the closest. Animals only say "Hello, cat!", never "meow". An animal-sounds game, or sounds added to Catch Me, would answer the request more directly.

13. **Counting clips the end of "six".** `numbers.rs:17`. The beat is 0.62 s but "six" lasts until 0.73 s, so its final "s" is cut when seven follows. Use about 0.8 s, which also suits toddler counting better. *Verified: silencedetect.*

14. **Runners can half leave the top of the screen in Rabbit Run.** `jump.rs:380`. The height cap puts the animal's centre exactly on the top edge, so triple jumps hide half of it. Cap feet at about 380 and zero the upward speed there. *Verified: screenshots.*

15. **The enlarged letter in the alphabet strip covers its neighbours,** especially M and on 4:3 screens. `letters.rs:215`. Scale it from the gap, or lift it higher. *Verified: screenshots.*

16. **AltGr plus a letter shows the next page, not that letter.** `input.rs:363-381` falls back to key position only for digits. This affects layouts with AltGr symbols, when a child leans on that key. *From code only.*

17. **The self-test would miss most of the above.** It presses only South and East plus a circling left stick: no down key, d-pad, triggers, wheel, held input or portrait size. `selftest.rs:68-83, 162-174`.

#### By area

| Area | Verdict |
| --- | --- |
| Toddler-proofing | Strong. The ESC timer resets on release, ignores frame hitches and fires once. Window close is ignored, and shortcuts are released if the game dies. Gaps are items 2-5. |
| Fun and age fit | Very good. No failure states, generous targets, frequent parties. |
| Several children | Good with controllers; weaker for keyboard plus mouse. |
| Learning | Words and pictures are correct, including "X is in box". Let down by items 1, 8 and 13. |
| Visuals | Excellent at 16:9 and 4:3. Portrait is cramped but usable apart from the crash. |
| Sound | Pentatonic tuning and evenly levelled voices are smart. Needs item 7 and a volume choice. |
| Code | Clean. I found no unbounded growth; particles, bubbles and sounds are all limited. The one panic found is item 6. |

Fixing items 1-8 would put this at 9 to 9.5. Adding 9 and 10 is what I would want before calling it a 10.

Nothing in the repo was modified. My test output is in $SCRATCH/review.

## Claude

Goal acknowledged: I'll keep going until a reviewer gives it 10/10. The first score is **8/10**, with specific problems it backed up by testing, including a real crash on tall screens. I'll fix all 17 points, not just the eight must-fixes.

I'll also add two new modes: **Animal Sounds**, since "sounds" was the thinnest part of your request, and **Painting**. First I need openly licensed recordings of real animals:

<details><summary>Command: Search Wikimedia Commons for freely licensed animal recordings</summary>

```sh
cd $SCRATCH; cat > wm.py <<'EOF'
import json,urllib.request,urllib.parse,sys,re,time
Q={"cow":"cow moo","sheep":"sheep bleat","dog":"dog bark","cat":"cat meow","duck":"duck quack","pig":"pig grunt oink","horse":"horse neigh whinny","rooster":"rooster crow cock","frog":"frog croak","lion":"lion roar","elephant":"elephant trumpet","owl":"owl hoot","bee":"bee buzz","monkey":"monkey chimpanzee call","donkey":"donkey bray","goat":"goat bleat","chicken":"hen cluck chicken","wolf":"wolf howl","turkey":"turkey gobble","whale":"humpback whale song"}
def get(u):
    for i in range(4):
        try: return json.load(urllib.request.urlopen(urllib.request.Request(u,headers={"User-Agent":"asset-search/1.0"})))
        except Exception as e: err=e; time.sleep(3*(i+1))
    raise err
for k,q in Q.items():
    u="https://commons.wikimedia.org/w/api.php?"+urllib.parse.urlencode(dict(action="query",format="json",generator="search",gsrnamespace=6,gsrlimit=12,gsrsearch=q+" filetype:audio",prop="imageinfo",iiprop="url|size|extmetadata|mime",iiextmetadatafilter="LicenseShortName|Artist"))
    d=get(u); print("==",k)
    for p in sorted(d.get("query",{}).get("pages",{}).values(),key=lambda p:p["index"]):
        i=p["imageinfo"][0]; m=i["extmetadata"]
        print("  ",p["title"][5:],"|",round(i.get("duration",0),1),"s |",m.get("LicenseShortName",{}).get("value"),"|",re.sub("<.*?>","",m.get("Artist",{}).get("value","")).strip()[:40])
    time.sleep(1)
EOF
python3 wm.py
```

</details>

## Claude

Good sources, and Wikimedia is asking me to slow down, so I'll do that. The remaining animals can run at a gentle pace in the background while I fix the review findings.

<details><summary>Command: Search for the remaining animals at a gentle pace</summary>

```sh
cd $SCRATCH; python3 - <<'EOF'
s=open('wm.py').read()
a=s.index('Q={'); b=s.index('\n',a)
s=s[:a]+'Q={"duck":"quacking mallard call","pig":"pig grunting squeal farm","rooster":"rooster crowing","lion":"lion roaring","elephant":"elephant trumpeting","owl":"tawny owl call","bee":"bumblebee buzzing","monkey":"chimpanzee vocalization","donkey":"donkey braying","goat":"goat bleating","chicken":"hen clucking","wolf":"wolf howling","frog":"tree frog call","dog":"dog bark single"}'+s[b:]
s=s.replace('time.sleep(3*(i+1))','time.sleep(60)').replace('    time.sleep(1)','    time.sleep(20)')
open('wm2.py','w').write(s)
EOF
python3 -u wm2.py
```

</details>

<details><summary>Command: Re-read input and sound code before reworking them</summary>

```sh
cd ~/childsplay; sed -n 85,420p src/input.rs; sed -n 185,290p src/sound.rs
```

</details>

<details><summary>Command: See which animal recordings have been found so far</summary>

```sh
cat $SESSION_TMP | grep -vE 'En-au|En-us|LL-Q|article|Recorder' | cut -c1-150
```

</details>

<details><summary>Command: Rework input and sound, and check the search</summary>

```sh
cd ~/childsplay
cat > $SCRATCH/p1.py <<'EOF'
import re
def sub(p, *pairs):
    s=open(p).read()
    for a,b in pairs:
        assert a in s, (p,a[:90]); s=s.replace(a,b,1)
    open(p,'w').write(s)
def cut(s,a,b): 
    i=s.index(a); return i, s.index(b,i)

p='src/input.rs'; s=open(p).read()
s=s.replace('''//! The keyboard and mouse together are one player; each controller is another.''','''//! The keyboard, the mouse and every controller are separate players, so two
//! children sharing one computer don't have to share one frog.''')
s=s.replace('''    Desk,
    Pad(usize),''','''    Keys,
    Mouse,
    Pad(usize),''',1)
s=s.replace('''            Who::Desk => 0,
            Who::Pad(i) => i + 1,''','''            Who::Keys => 0,
            Who::Mouse => 1,
            Who::Pad(i) => i + 2,''')
i,j=cut(s,'        [\n            PALETTE[2]','    }\n') if '        [\n            PALETTE[2]' in s else cut(s,'        [PALETTE[2]','    }\n')
s=s[:i]+'        PALETTE[[2, 5, 7, 3, 1, 6, 4, 0][self.index() % 8]]\n'+s[j:]
s=s.replace('''    /// A controller stick pushed over, which only matters for walking games.
    Stick,''','''    /// The mouse wheel.
    Wheel,
    /// A controller stick or d-pad pushed over.
    Stick,''')
s=s.replace('''    /// Set for arrows, WASD, d-pads and sticks.
    pub dir: Option<IVec2>,
''','''    /// Set for arrows, WASD, the wheel, d-pads and sticks.
    pub dir: Option<IVec2>,
    /// True when this is a gentle repeat of something still held down.
    pub held: bool,
''')
s=s.replace('matches!(self.kind, Kind::Click | Kind::Button)','matches!(self.kind, Kind::Click | Kind::Button | Kind::Wheel)')
s=s.replace('Who::Desk, Vec2::ZERO);','Who::Mouse, Vec2::ZERO);').replace('if who == Who::Desk { 99.0 }','if who == Who::Mouse { 99.0 }')
s=s.replace('''    pub fn is_active(&self) -> bool {''','''    pub fn is_active(&self) -> bool {''')
i,j=cut(s,'fn move_pads(','fn draw_pointers(')
s=s[:i]+'''fn move_pads(
    mut commands: Commands,
    art: Res<Art>,
    view: Res<View>,
    time: Res<Time>,
    mut slots: ResMut<PadSlots>,
    mut lean: ResMut<Lean>,
    mut rested: Local<Vec<Entity>>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<(Entity, &Gamepad)>,
    mut pointers: Query<&mut Pointer>,
) {
    lean.0.clear();
    let held = |a, b| keys.any_pressed([a, b]) as i32 as f32;
    let x = held(KeyCode::ArrowRight, KeyCode::KeyD) - held(KeyCode::ArrowLeft, KeyCode::KeyA);
    lean.0.push((Who::Keys, x));

    for (entity, pad) in &pads {
        let push = (pad.left_stick() + pad.right_stick() + pad.dpad()).clamp_length_max(1.0);
        if push.length() < 0.2 && !rested.contains(&entity) {
            rested.push(entity);
        }
        // A controller joins when a button is pressed or a stick is pushed.
        // Some keyboards claim to be controllers too, with a "stick" stuck in
        // one place; those never come to rest, so they never join.
        let slot = slots.0.iter().position(|e| *e == entity).or_else(|| {
            let waved = push.length() > 0.6 && rested.contains(&entity);
            if !waved && pad.get_just_pressed().next().is_none() {
                return None;
            }
            slots.0.push(entity);
            Some(slots.0.len() - 1)
        });
        let Some(slot) = slot else { continue };
        let who = Who::Pad(slot);
        lean.0.push((who, push.x));

        if let Some(mut p) = pointers.iter_mut().find(|p| p.who == who) {
            let edge = view.half - Vec2::splat(30.0);
            let new = (p.pos + push * 1100.0 * time.delta_secs()).clamp(-edge, edge);
            p.delta = new - p.pos;
            p.pos = new;
        } else {
            let pos = Vec2::new(rnd(-400.0, 400.0), rnd(-200.0, 200.0)).clamp(-view.half, view.half);
            spawn_pointer(&mut commands, &art, who, pos);
        }
    }
}

/// How often something held down counts again. Directions are quicker, so that
/// holding a stick keeps the frog hopping.
const REPEAT: f32 = 0.5;
const REPEAT_DIR: f32 = 0.35;
/// A freely spinning wheel must not flood the game.
const WHEEL_GAP: f32 = 0.12;

/// Ticks while something is held, and says when to repeat it.
#[derive(Default)]
struct Repeat(f32);

impl Repeat {
    fn tick(&mut self, held: bool, every: f32, dt: f32) -> bool {
        self.0 = if held { self.0 + dt } else { 0.0 };
        let fire = self.0 >= every;
        if fire {
            self.0 = 0.0;
        }
        fire
    }
}

fn key_smash(code: KeyCode, ch: Option<char>, held: bool, view: &View) -> Smash {
    let spot = key_spot(code).map_or_else(
        || Vec2::new(rnd(-0.8, 0.8), rnd(-0.6, 0.6)),
        |p| p * Vec2::new(0.88, 0.7),
    );
    Smash { who: Who::Keys, kind: Kind::Key { code, ch }, pos: spot * view.half, dir: key_dir(code), held }
}

fn read_keys(
    mut events: MessageReader<KeyboardInput>,
    pressed: Res<ButtonInput<KeyCode>>,
    view: Res<View>,
    time: Res<Time>,
    mut down: Local<Vec<(KeyCode, Option<char>)>>,
    mut turn: Local<usize>,
    mut repeat: Local<(Repeat, Repeat)>,
    mut out: MessageWriter<Smash>,
) {
    for key in events.read().filter(|k| k.state == ButtonState::Pressed && !k.repeat) {
        let ch = typed_char(&key.logical_key, key.key_code);
        out.write(key_smash(key.key_code, ch, false, &view));
        down.retain(|(code, _)| *code != key.key_code);
        down.push((key.key_code, ch));
    }
    // A grown-up holding ESC wants out, not more bubbles.
    down.retain(|(code, _)| pressed.pressed(*code) && *code != KeyCode::Escape);

    // A child leaning on the keyboard gets one key at a time, in turn.
    let dt = time.delta_secs();
    let (arrows, others): (Vec<_>, Vec<_>) =
        down.iter().copied().partition(|(code, _)| key_dir(*code).is_some());
    for (keys, timer, every) in
        [(arrows, &mut repeat.0, REPEAT_DIR), (others, &mut repeat.1, REPEAT)]
    {
        if timer.tick(!keys.is_empty(), every, dt) {
            *turn = turn.wrapping_add(1);
            let (code, ch) = keys[*turn % keys.len()];
            out.write(key_smash(code, ch, true, &view));
        }
    }
}

fn read_mouse(
    buttons: Res<ButtonInput<MouseButton>>,
    mut wheel: MessageReader<MouseWheel>,
    time: Res<Time>,
    pointers: Query<&Pointer>,
    mut since_wheel: Local<f32>,
    mut repeat: Local<Repeat>,
    mut out: MessageWriter<Smash>,
) {
    let pos = pointers.iter().find(|p| p.who == Who::Mouse).map_or(Vec2::ZERO, |p| p.pos);
    let mut smash = |kind, dir, held| {
        out.write(Smash { who: Who::Mouse, kind, pos, dir, held });
    };
    for _ in buttons.get_just_pressed() {
        smash(Kind::Click, None, false);
    }
    let down = buttons.get_pressed().next().is_some();
    if repeat.tick(down, REPEAT, time.delta_secs()) {
        smash(Kind::Click, None, true);
    }

    *since_wheel += time.delta_secs();
    let turned: f32 = wheel.read().map(|w| w.y + w.x).sum();
    if turned != 0.0 && *since_wheel >= WHEEL_GAP {
        *since_wheel = 0.0;
        smash(Kind::Wheel, Some(IVec2::new(0, turned.signum() as i32)), false);
    }
}

#[derive(Default)]
struct PadState {
    pushed: bool,
    direction: Repeat,
    button: Repeat,
}

fn read_pads(
    pads: Query<(Entity, &Gamepad)>,
    slots: Res<PadSlots>,
    time: Res<Time>,
    pointers: Query<&Pointer>,
    mut states: Local<Vec<PadState>>,
    mut out: MessageWriter<Smash>,
) {
    let dt = time.delta_secs();
    for (entity, pad) in &pads {
        let Some(slot) = slots.0.iter().position(|e| *e == entity) else {
            continue;
        };
        if states.len() <= slot {
            states.resize_with(slot + 1, PadState::default);
        }
        let state = &mut states[slot];
        let who = Who::Pad(slot);
        let pos = pointers.iter().find(|p| p.who == who).map_or(Vec2::ZERO, |p| p.pos);
        let mut smash = |kind, dir, held| {
            out.write(Smash { who, kind, pos, dir, held });
        };

        let is_dpad = |b: &GamepadButton| {
            use GamepadButton::*;
            matches!(b, DPadUp | DPadDown | DPadLeft | DPadRight)
        };
        for _ in pad.get_just_pressed().filter(|b| !is_dpad(b)) {
            smash(Kind::Button, None, false);
        }
        let held = pad.get_pressed().any(|b| !is_dpad(b));
        if state.button.tick(held, REPEAT, dt) {
            smash(Kind::Button, None, true);
        }

        // Two thresholds, so that a wobbly stick counts once.
        let push = pad.left_stick() + pad.right_stick() + pad.dpad();
        let pushed = push.length() > if state.pushed { 0.35 } else { 0.6 };
        let dir = if push.x.abs() > push.y.abs() {
            IVec2::new(push.x.signum() as i32, 0)
        } else {
            IVec2::new(0, push.y.signum() as i32)
        };
        if pushed && !state.pushed {
            smash(Kind::Stick, Some(dir), false);
        }
        state.pushed = pushed;
        if state.direction.tick(pushed, REPEAT_DIR, dt) {
            smash(Kind::Stick, Some(dir), true);
        }
    }
}

'''+s[j:]
s=s.replace('(move_mouse, move_pads, read_desk, read_pads)','(move_mouse, move_pads, read_keys, read_mouse, read_pads)')
s=s.replace('Who::Desk','Who::Mouse')
s=s.replace('''        keyboard::{Key, KeyboardInput},
''','''        keyboard::{Key, KeyboardInput},
        mouse::MouseWheel,
''')
s=s.replace('''    let digit = |keys: [KeyCode; 10]|''','''    // Other alphabets, and letters typed with ALT GR, count as the key they're on.
    let foreign = match logical {
        Key::Character(text) => !text.is_ascii(),
        Key::Dead(_) | Key::Unidentified(_) => true,
        _ => false,
    };
    if foreign && let Some(c) = key_letter(code) {
        return Some(c);
    }
    let digit = |keys: [KeyCode; 10]|''')
s=s.replace('''fn key_dir(code''','''fn key_letter(code: KeyCode) -> Option<char> {
    // The names are KeyA to KeyZ.
    format!("{code:?}").strip_prefix("Key")?.chars().next()
}

fn key_dir(code''',1)
s=s.replace('''    #[test]
    fn keys_map''','''    #[test]
    fn letters_typed_with_alt_gr_still_count() {
        assert_eq!(typed_char(&Key::Character("ß".into()), KeyCode::KeyS), Some('S'));
        assert_eq!(typed_char(&Key::Character(",".into()), KeyCode::Comma), None);
    }

    #[test]
    fn holding_repeats_gently() {
        let mut repeat = Repeat::default();
        let count = |repeat: &mut Repeat| (0..100).filter(|_| repeat.tick(true, 0.5, 0.02)).count();
        assert!((3..=4).contains(&count(&mut repeat)));
        assert!(!repeat.tick(false, 0.5, 0.02));
    }

    #[test]
    fn keys_map''')
open(p,'w').write(s)

# ------------------------------------------------------------ art
sub('src/art.rs',
('pub fn rnd(lo: f32, hi: f32) -> f32 {\n    rand::rng().random_range(lo..=hi)','/// A random number. If there is no room between the two, their middle.\npub fn rnd(lo: f32, hi: f32) -> f32 {\n    if lo >= hi {\n        return (lo + hi) / 2.0;\n    }\n    rand::rng().random_range(lo..=hi)'),
('/// Wider than any screen','''/// The same colours, dark enough to read on white.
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

/// Wider than any screen'''))

# ------------------------------------------------------------ sound
p='src/sound.rs'; s=open(p).read()
i,j=cut(s,'/// Loudness limits','#[derive(Message'); 
s=s[:i]+'''/// How many sounds play at once. A new one replaces the oldest, so a key never
/// goes silent, and the more there are the quieter each one gets.
const AT_ONCE: usize = 14;
const PER_FRAME: usize = 5;

'''+s[j:]
s=s.replace('''    /// A spoken clip, cutting off whatever was being said.
    Say(&'static str),''','''    /// A spoken clip, cutting off whatever was being said.
    Say(&'static str),
    /// An animal recording, cutting off the previous animal and any speech.
    Animal(&'static str),''')
s=s.replace('''#[derive(Component)]
struct Effect;
''','''#[derive(Component)]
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
''')
s=s.replace('''        .insert_resource(MusicOn(true))
''','''        .insert_resource(MusicOn(true))
        .insert_resource(Loudness::Normal)
''').replace('(play, play_tune)','(set_loudness, play, play_tune).chain()')
s=s.replace('wav(1.3, |t| music_box(pitch(i), t) * 0.5)','wav(1.0, |t| music_box(pitch(i), t) * 0.5 * fade_out(t, 1.0))')
i,j=cut(s,'fn play(\n','fn play_tune(')
s=s[:i]+'''fn set_loudness(
    mut commands: Commands,
    loudness: Res<Loudness>,
    mut global: ResMut<GlobalVolume>,
    playing: Query<Entity, With<AudioPlayer>>,
) {
    // Sounds keep the volume they started with, so start over.
    if loudness.is_changed() && !loudness.is_added() {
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
    speaking: Query<Entity, With<Voice>>,
) {
    let mut old: Vec<_> = playing.iter().collect();
    old.sort_by(|a, b| b.1.born.total_cmp(&a.1.born));
    let mut voice = None;
    let mut started: Vec<Play> = Vec::new();
    for sound in queue.read() {
        let effect = |name| bank.effects.get(name);
        let (handle, volume, speed) = match *sound {
            Play::Say(name) => {
                voice = bank.voice.get(name);
                continue;
            }
            Play::Animal(name) => {
                voice = bank.animals.get(name);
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
            Effect { born: time.elapsed_secs(), keep },
            AudioPlayer(handle.clone()),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(volume / (1.0 + crowd * 0.12)))
                .with_speed(speed),
        ));
    }
    if let Some(handle) = voice {
        for old in &speaking {
            commands.entity(old).try_despawn();
        }
        commands.spawn((
            Voice,
            AudioPlayer(handle.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.9)),
        ));
    }
}

'''+s[j:]
s=s.replace('''    voice: HashMap<&'static str, Handle<AudioSource>>,
''','''    voice: HashMap<&'static str, Handle<AudioSource>>,
    animals: HashMap<&'static str, Handle<AudioSource>>,
''')
s=s.replace('''    let tune = add(tune());''','''    let animals = ANIMAL_CLIPS
        .iter()
        .map(|(name, bytes)| (*name, add(bytes.to_vec())))
        .collect();
    let tune = add(tune());''').replace('        voice,\n        tune,','        voice,\n        animals,\n        tune,').replace('voice, tune }','voice, animals, tune }')
s=s.replace('use crate::{Scene, art::rnd, voice_clips::CLIPS};','use crate::{Scene, animal_clips::ANIMAL_CLIPS, art::rnd, voice_clips::CLIPS};')
s=s.replace('''        (false, Some(tune)) => commands.entity(tune).despawn(),''','''        (false, Some(tune)) => commands.entity(tune).try_despawn(),''')
s=s.replace('''    let want = on.0 && *scene.get() != Scene::Music;''','''    let want = on.0 && !matches!(scene.get(), Scene::Music | Scene::Animals);''').replace('// In the music room the children make the music.','// In these games the children make the sounds.')
s=s.replace('#[derive(Message, Clone, Copy, Debug)]','#[derive(Message, Clone, Copy, Debug, PartialEq)]')
s=s.replace('''fn sweep(from''','''/// Silences the last moment of a sound, so it never ends in a click.
fn fade_out(t: f32, length: f32) -> f32 {
    ((length - t) / 0.15).clamp(0.0, 1.0)
}

fn sweep(from''',1)
open(p,'w').write(s)
EOF
python3 $SCRATCH/p1.py && cat $SESSION_TMP | grep -vE 'En-au|En-us|LL-Q|article|Recorder' | cut -c1-140 | sed -n '/== lion/,$p'
```

</details>

## Claude

Now the game fixes, the menu for ten tiles, and the Painting game:

<details><summary>Command: Review the game code that needs to change</summary>

```sh
cd ~/childsplay
grep -n 'Who::Desk\|Who::Pad' src/*.rs src/modes/*.rs; grep -n 'PALETTE' src/modes/letters.rs src/modes/numbers.rs; sed -n '/^fn steer/,/^fn touch/p' src/modes/jump.rs | head -130; sed -n '/^fn steer/,/^}/p' src/modes/frog.rs; sed -n '/^fn open/,/^}/p;/^fn step/,/^}/p' src/menu.rs; sed -n '/^fn press/,/^}/p' src/modes/letters.rs
```

</details>

*(The conversation was condensed here to save room. Work went on from a summary.)*

<details><summary>Command: Apply the game, menu and lock fixes and add Painting</summary>

```sh
cd ~/childsplay
cat > $SCRATCH/p2.py <<'EOF'
def sub(p, *pairs):
    s=open(p).read()
    for a,b in pairs:
        assert a in s, (p,a[:90]); s=s.replace(a,b,1)
    open(p,'w').write(s)
# ---------------- frog
sub('src/modes/frog.rs',
('add_hopper(&mut kit, Who::Desk);','add_hopper(&mut kit, Who::Keys);'),
('''            if matches!(smash.who, Who::Pad(_)) {
                add_hopper(&mut kit, smash.who);
                kit.play(Play::Chime);
            }
            continue;''','''            add_hopper(&mut kit, smash.who);
            kit.play(Play::Chime);
            continue;'''),
('''        // Mashing mid-hop is fine, it just doesn't count.
        if h.t < 0.8 || h.tumbling || h.row == GOAL {
            continue;
        }
''','''        // Mashing in mid-air doesn't hop, but it does sparkle.
        if h.t < 0.8 || h.tumbling || h.row == GOAL {
            if !smash.held {
                kit.burst(at.translation.truncate(), 4, 300.0, smash.who.color());
                kit.play(Play::Drum(2));
            }
            continue;
        }
'''),
('HOPPERS: [Emoji; 5]','HOPPERS: [Emoji; 6]'),
('    emoji::PANDA,\n];','    emoji::PANDA,\n    emoji::BEAR,\n];') if '    emoji::PANDA,\n];' in open('src/modes/frog.rs').read() else ('emoji::PANDA]','emoji::PANDA, emoji::BEAR]'),
('let x = [0.0, -240.0, 240.0, -480.0, 480.0][who.index() % 5];','let x = [0.0, -0.25, 0.25, -0.5, 0.5, -0.75][who.index() % 6] * kit.view.half.x;'))
# ---------------- jump
s=open('src/modes/jump.rs').read()
i=s.index('            if matches!(smash.who, Who::Pad(_)) {'); j=s.index('            continue;',i)
s=s[:i]+'            add_runner(&mut kit, smash.who);\n            kit.play(Play::Chime);\n'+s[j:]
s=s.replace('''        // Sideways steers (see `run`); everything else jumps.
        if smash.dir.is_some_and(|d| d.y <= 0) {
            continue;
        }
        let feet = at.translation.truncate() - Vec2::Y * FEET;
''','''        let feet = at.translation.truncate() - Vec2::Y * FEET;
        match smash.dir {
            // Sideways steers (see `run`), with a puff of dust.
            Some(IVec2::X | IVec2::NEG_X) => {
                kit.burst(feet, 4, 180.0, Color::WHITE);
                if !smash.held {
                    kit.play(Play::Drum(3));
                }
                continue;
            }
            // Down is a big squash, or a belly flop from the air.
            Some(IVec2::NEG_Y) => {
                if !r.grounded {
                    r.vy = -1900.0;
                }
                r.squash = 1.0;
                kit.burst(feet, 8, 300.0, smash.who.color());
                kit.play(Play::Boing);
                continue;
            }
            _ => {}
        }
''')
s=s.replace('Who::Desk','Who::Keys').replace('    spin: f32,\n}','    spin: f32,\n    /// 1 when squashed flat, springing back to 0.\n    squash: f32,\n}',1).replace('spin: 0.0,\n        },','spin: 0.0,\n            squash: 0.0,\n        },',1)
s=s.replace('''    lean: Res<Lean>,
''','''    lean: Res<Lean>,
    pointers: Query<&Pointer>,
''',1).replace('input::{Lean, Smash, Who}','input::{Lean, Pointer, Smash, Who}')
s=s.replace('''        let push = lean.of(r.who);
''','''        let push = match r.who {
            // The mouse player's animal runs after the pointer.
            Who::Mouse => pointers
                .iter()
                .find(|p| p.who == Who::Mouse && p.is_active())
                .map_or(0.0, |p| ((p.pos.x - at.translation.x) / 150.0).clamp(-1.0, 1.0)),
            who => lean.of(who),
        };
''')
s=s.replace('''            next.min(470.0)
        };''','''            // Nobody jumps out of sight.
            if next > CEILING {
                r.vy = r.vy.min(0.0);
            }
            next.min(CEILING)
        };''').replace('const PARTY_EVERY','/// The highest anyone\'s feet can go.\nconst CEILING: f32 = 375.0;\nconst PARTY_EVERY')
s=s.replace('''            at.scale = Vec3::new(1.0 - stretch, 1.0 + stretch, 1.0);
        }
''','''            at.scale = Vec3::new(1.0 - stretch, 1.0 + stretch, 1.0);
        }
        r.squash *= 1.0 - ease(6.0, dt);
        at.scale *= Vec3::new(1.0 + 0.5 * r.squash, 1.0 - 0.45 * r.squash, 1.0);
''')
s=s.replace('RUNNERS: [Emoji; 5]','RUNNERS: [Emoji; 6]').replace('emoji::PENGUIN,\n];','emoji::PENGUIN,\n    emoji::CHICK,\n];')
s=s.replace('[-0.35, -0.6, -0.1, 0.15, 0.4][who.index() % 5]','[-0.35, -0.05, -0.65, 0.2, 0.45, -0.85][who.index() % 6]')
open('src/modes/jump.rs','w').write(s)
# ---------------- letters
s=open('src/modes/letters.rs').read()
s=s.replace('''/// A letter stays at least this long, so it can be seen and heard.
const MIN_SHOW: f32 = 1.1;''','''/// A letter stays at least this long. The longest clip takes 1.7 seconds, and
/// cutting it off would cut off the lesson.
const MIN_SHOW: f32 = 1.9;''')
s=s.replace('''    turned: u32,
}''','''    turned: u32,
    /// The last letter pressed while this page was still speaking.
    wanted: Option<usize>,
}''',1)
i=s.index('    let mut turn = None;'); j=s.index('    if let Some(index) = turn {')
s=s[:i]+'''    let ready = page.age >= MIN_SHOW;
    let mut turn = page.wanted.filter(|_| ready);
    for smash in smashes.read() {
        let letter = smash.letter().map(|c| (c as u8 - b'A') as usize);
        // Something held down wiggles the page but doesn't turn it.
        if ready && turn.is_none() && !smash.held {
            turn = Some(letter.unwrap_or((page.index + 1) % LETTERS.len()));
            continue;
        }
        // Too soon for a new page: toss a picture in the air, and remember
        // which letter was asked for.
        if !smash.held {
            page.wanted = letter.or(page.wanted);
        }
        let toss = Particle {
            gravity: 1000.0,
            spin: rnd(-3.0, 3.0),
            ..Particle::new(Vec2::new(rnd(-200.0, 200.0), rnd(500.0, 900.0)), 1.5)
        };
        let sprite = match letter {
            Some(i) => kit.art.emoji(LETTERS[i].3, 120.0),
            None => kit.art.emoji(pick(&[emoji::STAR, emoji::HEART]), 100.0),
        };
        kit.particle_with(smash.pos, 45.0, sprite, toss);
        kit.play(Play::Note((smash.pos.x.abs() / 120.0) as usize + 3));
        for (_, mut jelly) in &mut shown {
            jelly.poke();
        }
    }
'''+s[j:]
s=s.replace('            turned: page.turned + 1,\n','            turned: page.turned + 1,\n            wanted: None,\n')
s=s.replace('art.text(big, size, color)','art.text(big, size, INK[index % INK.len()])').replace('    let color = color_of(index);\n    let big','    let big').replace('art::{Art, PALETTE,','art::{Art, INK, PALETTE,')
s=s.replace('let goal = if current {\n            1.9\n        } else {\n            (gap / 68.0).min(1.0)\n        };','let small = (gap / 68.0).min(1.0);\n        let goal = if current { small * 1.6 } else { small };') if '1.9\n        } else' in s else s.replace('let goal = if current { 1.9 } else { (gap / 68.0).min(1.0) };','let small = (gap / 68.0).min(1.0);\n        let goal = if current { small * 1.6 } else { small };')
assert 'small * 1.6' in s
s=s.replace('at.translation.y = -kit.view.half.y + 62.0 + (size - 1.0).max(0.0) * 22.0;','// The current letter hops up, clear of its neighbours.\n        at.translation.y = -kit.view.half.y + 58.0 + (size - small) * 95.0;')
open('src/modes/letters.rs','w').write(s)
# ---------------- numbers
s=open('src/modes/numbers.rs').read()
s=s.replace('const BEAT: f32 = 0.62;','/// Long enough to say "seven" in full.\nconst BEAT: f32 = 0.85;')
s=s.replace('art::{PALETTE,','art::{INK, PALETTE,').replace('let color = PALETTE[number % PALETTE.len()];','let color = PALETTE[number % PALETTE.len()];\n    let ink = INK[number % INK.len()];')
s=s.replace('color\n            ),','ink\n            ),',1)
assert 'ink\n' in s or 'ink)' in s
s=s.replace('''        let next = digit.or_else(''','''        let next = digit.filter(|_| !smash.held).or_else(''').replace('(count.age > end).then(||','(count.age > end && !smash.held).then(||')
open('src/modes/numbers.rs','w').write(s)
# ---------------- catch
s=open('src/modes/catch.rs').read()
s=s.replace('const SIZE: f32 = 230.0;\n','')
s=s.replace('''/// Where the n-th caught''','''/// How big the animals are: smaller on narrow screens.
fn runner_size(view: &View) -> f32 {
    (view.half.x * 0.4).min(230.0)
}

/// Where the n-th caught''')
s=s.replace('''    let left = -half.x + width * part as f32;''','''    let left = -half.x + width * part as f32;
    let margin = runner_size(&kit.view) * 0.6;''').replace('left + SIZE * 0.6, left + width - SIZE * 0.6','left + margin, left + width - margin')
s=s.replace('    Scene,\n','    Scene, View,\n',1)
s=s.replace('SIZE','runner_size(&kit.view)')
open('src/modes/catch.rs','w').write(s)
# ---------------- bubbles etc: held repeats are fine as they are
# ---------------- guard: tell the menu when shortcuts are not blocked
s=open('src/guard.rs').read()
s=s.replace('''#[derive(Component)]
struct HoldPanel;''','''/// Whether the desktop really hands over its shortcuts during a game.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub enum ShortcutLock {
    /// No game was played yet.
    #[default]
    Untried,
    Works,
    Fails,
}

#[derive(Component)]
struct HoldPanel;''')
s=s.replace('    app.init_resource::<EscHold>()','    app.init_resource::<EscHold>()\n        .init_resource::<ShortcutLock>()')
s=s.replace('    struct Events;','    /// Collects the compositor\'s answer.\n    #[derive(Default)]\n    struct Events {\n        active: bool,\n    }')
s=s.replace('''            _: &mut Self,
            _: &ZwpKeyboardShortcutsInhibitorV1,''','''            events: &mut Self,
            _: &ZwpKeyboardShortcutsInhibitorV1,''')
s=s.replace('inhibitor::Event::Active => info!("desktop shortcuts are blocked"),','inhibitor::Event::Active => {\n                    events.active = true;\n                    info!("desktop shortcuts are blocked");\n                }')
s=s.replace('lock.queue.dispatch_pending(&mut Events)','lock.queue.dispatch_pending(&mut events)')
s=s.replace('''        mut close: MessageReader<WindowCloseRequested>,
    ) {''','''        mut close: MessageReader<WindowCloseRequested>,
        mut report: ResMut<ShortcutLock>,
        mut playing: Local<f32>,
        time: Res<Time<Real>>,
    ) {
        let mut events = Events::default();''')
s=s.rstrip()
k=s.index('        if let Status::Ready(lock) = &mut *state {'); e=s.index('#[cfg(test)]')
tail=s[k:e]; 
tail=tail.rstrip(); assert tail.endswith('}\n    }\n}'), tail[-40:]
tail=tail[:-len('    }\n}')]+'''
        *playing = if scene.in_game() { *playing + time.delta_secs() } else { 0.0 };
        if events.active {
            report.set_if_neq(ShortcutLock::Works);
        } else if *report == ShortcutLock::Untried
            && (*playing > 2.0 || matches!(*state, Status::Unavailable))
        {
            *report = ShortcutLock::Fails;
        }
    }
}

'''
s=s[:k]+tail+s[e:]+'\n'
open('src/guard.rs','w').write(s)
# ---------------- menu
s=open('src/menu.rs').read()
s=s.replace('pub const GAMES: [Game; 8]','pub const GAMES: [Game; 10]')
k=s.index('pub const GAMES'); e=s.index('];',k)
s=s[:k]+'''pub const GAMES: [Game; 10] = [
    Game { scene: Scene::Bubbles, name: "Bubbles", icon: emoji::BUBBLES, hello: "bubbles" },
    Game { scene: Scene::Sparkles, name: "Fireworks", icon: emoji::FIREWORKS, hello: "sparkles" },
    Game { scene: Scene::Paint, name: "Painting", icon: emoji::PALETTE, hello: "paint" },
    Game { scene: Scene::Frog, name: "Froggy Hop", icon: emoji::FROG, hello: "hop" },
    Game { scene: Scene::Jump, name: "Rabbit Run", icon: emoji::RABBIT, hello: "jump" },
    Game { scene: Scene::Catch, name: "Catch Me", icon: emoji::TARGET, hello: "catch" },
    Game { scene: Scene::Animals, name: "Animals", icon: emoji::COW, hello: "animals" },
    Game { scene: Scene::Letters, name: "Letters", icon: emoji::ABC, hello: "letters" },
    Game { scene: Scene::Numbers, name: "Counting", icon: emoji::NUMBERS, hello: "numbers" },
    Game { scene: Scene::Music, name: "Music", icon: emoji::PIANO, hello: "music" },
'''+s[e:]
s=s.replace('const TILE: Vec2 = Vec2::new(380.0, 320.0);','const TILE: Vec2 = Vec2::new(328.0, 310.0);').replace('const GAP: f32 = 36.0;','const GAP: f32 = 32.0;').replace('const COLUMNS: usize = 4;','const COLUMNS: usize = 5;\n/// The small buttons under the games.\nconst EXTRAS: [Action; 3] = [Action::Sound, Action::Music, Action::Quit];').replace('const SMALL: Vec2 = Vec2::new(380.0, 92.0);','const SMALL: Vec2 = Vec2::new(380.0, 88.0);')
s=s.replace('    Start(usize),\n    Music,','    Start(usize),\n    Sound,\n    Music,')
s=s.replace('''struct Button {
    action''','''struct Button {
    /// Games first, then the small buttons.
    index: usize,
    action''')
s=s.replace('#[derive(Component)]\nstruct MusicLabel;','#[derive(Component)]\nstruct Label(Action);')
s=s.replace('fn open(mut kit: Kit, music: Res<MusicOn>) {','fn open(mut kit: Kit, music: Res<MusicOn>, loudness: Res<Loudness>, lock: Res<ShortcutLock>) {')
s=s.replace('''                    Button {
                        action: Action::Start(i),''','''                    Button {
                        index: i,
                        action: Action::Start(i),''').replace('PALETTE[i])','PALETTE[[0, 1, 2, 3, 4, 5, 6, 7, 0, 5][i]])').replace('art.text(game.name, 50.0','art.text(game.name, 46.0').replace('art.emoji(game.icon, 180.0)','art.emoji(game.icon, 175.0)')
k=s.index('            let y = -410.0;'); e=s.index('            root.spawn((\n                art.text(\n                    "Grown-ups')
s=s[:k]+'''            let dark = Color::srgba(0.0, 0.0, 0.0, 0.35);
            for (i, action) in EXTRAS.into_iter().enumerate() {
                let at = Vec2::new((i as f32 - 1.0) * (SMALL.x + GAP), -400.0);
                let mut button = root.spawn((
                    Button { index: GAMES.len() + i, action, at, size: SMALL },
                    art.card(SMALL, dark),
                    Transform::from_translation(at.extend(1.0)),
                ));
                button.with_child((
                    Label(action),
                    art.text(label(action, music.0, *loudness), 36.0, Color::WHITE),
                    Transform::from_xyz(0.0, 0.0, 0.2),
                ));
                if action == Action::Quit {
                    button.with_child((
                        QuitFill,
                        art.card(SMALL, PALETTE[0]),
                        Transform::from_xyz(0.0, 0.0, 0.1),
                    ));
                }
            }
            if *lock == ShortcutLock::Fails {
                root.spawn((
                    art.text(
                        "Careful: shortcuts like ALT+TAB are not blocked on this desktop",
                        30.0,
                        PALETTE[2],
                    ),
                    Transform::from_xyz(0.0, 360.0, 1.0),
                ));
            }
'''+s[e:]
k=s.index('fn music_label'); e=s.index('fn choose(')
s=s[:k]+'''fn label(action: Action, music: bool, loudness: Loudness) -> String {
    match action {
        Action::Sound => format!("Sound: {}", format!("{loudness:?}").to_lowercase()),
        Action::Music => format!("Tune: {}", if music { "on" } else { "off" }),
        Action::Quit => "Hold to quit".into(),
        Action::Start(i) => GAMES[i].name.into(),
    }
}

'''+s[e:]
s=s.replace('''    mut labels: Query<&mut Text2d, With<MusicLabel>>,''','''    mut loudness: ResMut<Loudness>,
    mut labels: Query<(&Label, &mut Text2d)>,''')
s=s.replace('''        buttons
            .iter()
            .position(|b| Rect::from_center_size(b.at, b.size).contains(pos))''','''        buttons
            .iter()
            .find(|b| Rect::from_center_size(b.at, b.size).contains(pos))
            .map(|b| b.index)''')
k=s.index('            Some(Action::Music) => {'); e=s.index('            // Quitting takes a hold')
s=s[:k]+'''            Some(action @ (Action::Music | Action::Sound)) => {
                if action == Action::Music {
                    music.0 = !music.0;
                } else {
                    *loudness = loudness.next();
                }
                for (which, mut text) in &mut labels {
                    text.0 = label(which.0, music.0, *loudness);
                }
                kit.play(Play::Chime);
            }
'''+s[e:]
s=s.replace('        let press = match smash.kind {','        // Holding something down must not press a button over and over.\n        if smash.held {\n            continue;\n        }\n        let press = match smash.kind {')
s=s.replace('            Kind::Stick => false,','            Kind::Stick | Kind::Wheel => false,')
import re
s=re.sub(r'match buttons\s*\.iter\(\)\s*\.nth\(picked\.index\)','match buttons\n            .iter()\n            .find(|b| b.index == picked.index)',s)
s=re.sub(r'let chosen = buttons\s*\.iter\(\)\s*\.nth\(picked\.index\)\s*\.is_some_and\(\|b\| b\.action == Action::Quit\);','let chosen = button.index == picked.index;',s)
s=re.sub(r'let chosen = buttons\s*\.iter\(\)\s*\.nth\(picked\.index\)\s*\.map\(\|\(b, _\)\| b\.action\);\n','',s)
s=s.replace('if Some(button.action) == chosen','if button.index == picked.index')
k=s.index('/// Moves the highlight around'); e=s.index('fn quit(')
s=s[:k]+'''/// Moves the highlight around the grid, with the small buttons below it.
fn step(index: usize, dir: IVec2) -> usize {
    let grid = GAMES.len();
    let across = |i: usize, n: usize| match dir {
        IVec2::X => (i + 1) % n,
        IVec2::NEG_X => (i + n - 1) % n,
        _ => i,
    };
    if index >= grid {
        let i = index - grid;
        return if dir == IVec2::Y { grid - COLUMNS + 1 + i } else { grid + across(i, EXTRAS.len()) };
    }
    let (col, row) = (index % COLUMNS, index / COLUMNS);
    match dir {
        IVec2::Y if row > 0 => index - COLUMNS,
        IVec2::NEG_Y if index + COLUMNS < grid => index + COLUMNS,
        IVec2::NEG_Y => grid + col.saturating_sub(1).min(EXTRAS.len() - 1),
        _ => row * COLUMNS + across(col, COLUMNS),
    }
}

'''+s[e:]
s=s.replace('GAMES.len() + 2','GAMES.len() + EXTRAS.len()').replace('sound::{MusicOn, Play},','guard::ShortcutLock,\n    sound::{Loudness, MusicOn, Play},')
open('src/menu.rs','w').write(s)
# ---------------- main
sub('src/main.rs',('    Music,\n}','    Music,\n    Paint,\n    Animals,\n}'),('mod art;','mod animal_clips;\nmod art;'))
sub('src/modes/mod.rs',('mod bubbles;','mod animals;\nmod bubbles;'),('mod numbers;','mod numbers;\nmod paint;'),('        bubbles::plugin,','        animals::plugin,\n        bubbles::plugin,'),('        numbers::plugin,','        numbers::plugin,\n        paint::plugin,'))
EOF
python3 $SCRATCH/p2.py
cat > src/modes/paint.rs <<'EOF'
//! Finger painting. Moving a pointer paints (no button needed), clicks splat,
//! and keys stamp pictures. Old paint slowly makes room for new.

use super::{ANIMALS, TREATS};
use crate::{
    Scene,
    art::{INK, block, flat, pick, rainbow, rnd},
    emoji::{self, Emoji},
    fx::{Jelly, Kit, PopIn},
    input::{Kind, Pointer, Smash, Who},
    sound::Play,
};
use bevy::prelude::*;
use std::collections::VecDeque;
use std::f32::consts::TAU;

/// Dabs on the canvas before the oldest start to go.
const MOST_DABS: usize = 2600;
const MOST_STAMPS: usize = 60;
const STAMPS: [Emoji; 8] = [
    emoji::FLOWER,
    emoji::STAR,
    emoji::HEART,
    emoji::BUTTERFLY,
    emoji::SUNFLOWER,
    emoji::LADYBUG,
    emoji::BALLOON,
    emoji::RAINBOW,
];

#[derive(Resource, Default)]
struct Canvas {
    dabs: VecDeque<Entity>,
    stamps: VecDeque<Entity>,
    /// Newer paint goes on top.
    layer: u32,
    /// How thick each player's brush is, and how far they have painted.
    brushes: Vec<(Who, f32, f32)>,
}

/// Old paint, shrinking away.
#[derive(Component)]
struct Drying(f32);

pub fn plugin(app: &mut App) {
    app.init_resource::<Canvas>()
        .add_systems(OnEnter(Scene::Paint), open)
        .add_systems(
            Update,
            (brush, stamp, tidy, dry).chain().run_if(in_state(Scene::Paint)),
        );
}

fn open(mut kit: Kit, mut canvas: ResMut<Canvas>) {
    *canvas = Canvas::default();
    let scene = || DespawnOnExit(Scene::Paint);
    let half = kit.view.half;
    kit.commands.spawn((
        scene(),
        kit.art.backdrop(Color::srgb(0.99, 0.97, 0.92), Color::srgb(0.96, 0.93, 0.86)),
    ));
    // Crayons along the bottom, like a paint box.
    let size = Vec2::new(half.x * 2.0 / INK.len() as f32 - 14.0, 34.0);
    for (i, color) in INK.into_iter().enumerate() {
        let x = (i as f32 - (INK.len() as f32 - 1.0) / 2.0) * (size.x + 14.0);
        kit.commands.spawn((scene(), block(size, color), Transform::from_xyz(x, -half.y, 60.0)));
    }
    // A rainbow to start with, so the idea is clear at once.
    for i in 0..90 {
        let t = i as f32 / 89.0;
        let at = Vec2::new((t * 2.0 - 1.0) * half.x * 0.7, (t * TAU).sin() * 150.0);
        dab(&mut kit, &mut canvas, at, 60.0, rainbow(t * 330.0));
    }
}

fn dab(kit: &mut Kit, canvas: &mut Canvas, at: Vec2, size: f32, color: Color) {
    canvas.layer += 1;
    let z = (canvas.layer % 40_000) as f32 * 0.001;
    let id = kit
        .commands
        .spawn((
            DespawnOnExit(Scene::Paint),
            kit.art.shape(&kit.art.disc, size, color),
            Transform::from_translation(at.extend(z)),
        ))
        .id();
    canvas.dabs.push_back(id);
}

/// A player's current colour: their own starting point on the rainbow, moving
/// on as they paint.
fn paint_color(who: Who, painted: f32) -> Color {
    let Hsla { hue, .. } = Hsla::from(who.color());
    Color::hsl((hue + painted * 0.06).rem_euclid(360.0), 0.85, 0.56)
}

fn brush(mut kit: Kit, mut canvas: ResMut<Canvas>, pointers: Query<&Pointer>) {
    for p in pointers.iter().filter(|p| p.delta.length() > 0.5) {
        let i = canvas.brushes.iter().position(|b| b.0 == p.who).unwrap_or_else(|| {
            canvas.brushes.push((p.who, 62.0, 0.0));
            canvas.brushes.len() - 1
        });
        let length = p.delta.length();
        let (_, size, before) = canvas.brushes[i];
        canvas.brushes[i].2 += length;
        // Evenly spaced dabs read as one smooth stroke.
        let gap = size * 0.22;
        let first = (before / gap).floor() as i32 + 1;
        let last = ((before + length) / gap).floor() as i32;
        for n in first..=last.min(first + 40) {
            let along = (n as f32 * gap - before) / length;
            let at = p.pos - p.delta * (1.0 - along);
            dab(&mut kit, &mut canvas, at, size, paint_color(p.who, n as f32 * gap));
            // A little music now and then.
            if n % 24 == 0 {
                let height = (at.y / kit.view.half.y + 1.0) * 6.0;
                kit.play(Play::Note(height as usize));
            }
        }
    }
}

fn stamp(mut kit: Kit, mut canvas: ResMut<Canvas>, mut smashes: MessageReader<Smash>) {
    for smash in smashes.read() {
        match smash.kind {
            // The pointer is already painting.
            Kind::Stick if smash.held => {}
            Kind::Key { .. } => {
                let picture = match rnd(0.0, 3.0) as u32 {
                    0 => pick(&ANIMALS).0,
                    1 => pick(&TREATS),
                    _ => pick(&STAMPS),
                };
                canvas.layer += 1;
                let z = 41.0 + (canvas.layer % 10_000) as f32 * 0.001;
                let at = smash.pos + Vec2::new(rnd(-50.0, 50.0), rnd(-50.0, 50.0));
                let id = kit
                    .commands
                    .spawn((
                        DespawnOnExit(Scene::Paint),
                        PopIn::default(),
                        Jelly::default(),
                        kit.art.emoji(picture, rnd(130.0, 200.0)),
                        Transform::from_translation(at.extend(z)).with_scale(flat(0.0)),
                    ))
                    .id();
                canvas.stamps.push_back(id);
                kit.play(Play::Pop);
                kit.play(Play::Note((smash.pos.x / kit.view.half.x * 5.0 + 6.0).max(0.0) as usize));
            }
            Kind::Click | Kind::Button | Kind::Wheel | Kind::Stick => {
                if smash.kind == Kind::Wheel
                    && let Some(b) = canvas.brushes.iter_mut().find(|b| b.0 == smash.who)
                {
                    let up = smash.dir.is_some_and(|d| d.y > 0);
                    b.1 = (b.1 * if up { 1.25 } else { 0.8 }).clamp(30.0, 150.0);
                }
                let color = rainbow(rnd(0.0, 360.0));
                splat(&mut kit, &mut canvas, smash.pos, color);
                kit.play(Play::Splash);
            }
        }
    }
}

/// A blob with droplets flung outwards.
fn splat(kit: &mut Kit, canvas: &mut Canvas, at: Vec2, color: Color) {
    for _ in 0..5 {
        let off = Vec2::new(rnd(-32.0, 32.0), rnd(-32.0, 32.0));
        dab(kit, canvas, at + off, rnd(90.0, 150.0), color);
    }
    for i in 0..14 {
        let dir = Vec2::from_angle(i as f32 / 14.0 * TAU + rnd(-0.2, 0.2));
        let far = rnd(80.0, 190.0);
        dab(kit, canvas, at + dir * far, rnd(58.0, 70.0) * (1.0 - far / 260.0), color);
    }
    kit.burst(at, 8, 500.0, color);
}

/// Keeps the canvas fast, and never completely full.
fn tidy(mut kit: Kit, mut canvas: ResMut<Canvas>) {
    while canvas.dabs.len() > MOST_DABS {
        if let Some(old) = canvas.dabs.pop_front() {
            kit.commands.entity(old).insert(Drying(1.0));
        }
    }
    while canvas.stamps.len() > MOST_STAMPS {
        if let Some(old) = canvas.stamps.pop_front() {
            kit.commands.entity(old).remove::<(PopIn, Jelly)>().insert(Drying(1.0));
        }
    }
}

fn dry(mut kit: Kit, mut old: Query<(Entity, &mut Drying, &mut Transform)>) {
    for (entity, mut d, mut at) in &mut old {
        d.0 -= kit.dt() * 2.0;
        at.scale = flat(d.0.max(0.0));
        if d.0 <= 0.0 {
            kit.commands.entity(entity).try_despawn();
        }
    }
}
EOF
cat $SESSION_TMP | grep -vE 'En-au|En-us|LL-Q|article|Recorder' | cut -c1-140 | sed -n '/== elephant/,$p'
```

</details>

<details><summary>Command: Download the chosen recordings and find a sound-recognition model</summary>

```sh
cd $SCRATCH; curl -sS "https://huggingface.co/api/models?search=yamnet&limit=20" | python3 -I -c "import json,sys;print([m['id'] for m in json.load(sys.stdin)])"
curl -sSfL -o yamnet_classes.csv https://raw.githubusercontent.com/tensorflow/models/master/research/audioset/yamnet/yamnet_class_map.csv; wc -l yamnet_classes.csv; grep -iE 'moo|sheep|bark|meow|neigh|crow|frog|roar|owl|bee|oink|duck|quack|goat|donkey|elephant|monkey|animal' yamnet_classes.csv
mkdir -p ani; cat > dl.py <<'EOF'
import json,urllib.request,urllib.parse,time,re
F={"cow":"Single Cow Moo.ogg","sheep":"Sheep bleating.ogg","dog":"Barking of a dog.ogg","cat":"Meow of a Siamese cat - freemaster2.wav","horse":"Wiehern.ogg","rooster":"Small rooster crowing.ogg","frog":"Single Frog Croak.oga","lion":"Lion raring-sound1TamilNadu178.ogg","elephant":"Elephant voice - trumpeting.ogg","owl":"Strix aluco - Tawny Owl XC500918.mp3","bee":"Bombus buzz.ogg","monkey":"Pant-hoot call made by a male chimpanzee.ogg","donkey":"157763 felix-blume a-donkey-is-braying-in-his-enclosure-in-south-of-france.wav","duck":"Pekin duck & mallard.ogg","pig1":"Mudchute pig 1.ogg","pig2":"Mudchute pig 2.ogg","pig3":"Mudchute pig 3.ogg"}
out={}
H={"User-Agent":"asset-download/1.0"}
def get(u):
    for i in range(6):
        try: return urllib.request.urlopen(urllib.request.Request(u,headers=H)).read()
        except Exception as e: print("wait",e); time.sleep(45)
for k,f in F.items():
    u="https://commons.wikimedia.org/w/api.php?"+urllib.parse.urlencode(dict(action="query",format="json",titles="File:"+f,prop="imageinfo",iiprop="url|extmetadata"))
    i=next(iter(json.loads(get(u))["query"]["pages"].values()))["imageinfo"][0]; m=i["extmetadata"]
    ext=f.rsplit(".",1)[1]; open(f"ani/{k}.{ext}","wb").write(get(i["url"]))
    out[k]=dict(file=f"{k}.{ext}",title=f,page=i["descriptionurl"],license=m["LicenseShortName"]["value"],author=re.sub("<.*?>","",m["Artist"]["value"]).strip())
    print(k,out[k]["license"],out[k]["author"]); time.sleep(8)
json.dump(out,open("ani/meta.json","w"),indent=1)
EOF
python3 dl.py; ls -la ani
```

</details>

<details><summary>Command: Identify the sounds in each recording</summary>

```sh
cd $SCRATCH; for r in zeropointnine/yamnet-onnx andrelgomes/yamnet-onnx; do curl -sS https://huggingface.co/api/models/$r/tree/main | python3 -I -c "import json,sys;print([(x['path'],x['size']) for x in json.load(sys.stdin)])"; done
curl -sSfL -o yam.onnx https://huggingface.co/zeropointnine/yamnet-onnx/resolve/main/yamnet.onnx || curl -sSfL -o yam.onnx https://huggingface.co/andrelgomes/yamnet-onnx/resolve/main/yamnet.onnx; ls -la yam.onnx
cat > tag.py <<'EOF'
import sys,glob,subprocess,csv,os
sys.path.append('pylib')
import numpy as np, onnxruntime as ort
names=[r[2] for r in list(csv.reader(open('yamnet_classes.csv')))[1:]]
s=ort.InferenceSession('yam.onnx'); i=s.get_inputs()[0]; print([ (x.name,x.shape) for x in s.get_inputs()],[(o.name,o.shape) for o in s.get_outputs()])
for f in sorted(glob.glob(sys.argv[1]+'/*')):
    if f.endswith('json'): continue
    a=np.frombuffer(subprocess.run(["ffmpeg","-v","error","-i",f,"-f","f32le","-ac","1","-ar","16000","-"],capture_output=True).stdout,np.float32)
    a=a/ (abs(a).max()+1e-9)
    o=s.run(None,{i.name:a if len(i.shape)==1 else a[None]}); sc=[x for x in o if x.shape[-1]==521][0].reshape(-1,521)
    n=f"{os.path.basename(f)} {len(a)/16000:.1f}s"
    rms=[np.sqrt((a[k:k+8000]**2).mean()) for k in range(0,max(1,len(a)-4000),8000)]
    top=sc.mean(0).argsort()[::-1][:5]
    print(n,"|"," , ".join(f"{names[t]} {sc[:,t].max():.2f}" for t in top)); print("    rms/0.5s"," ".join(f"{r:.2f}" for r in rms[:50]))
EOF
python3 tag.py ani
```

</details>

<details><summary>Command: Collect and identify alternative recordings</summary>

```sh
cd $SCRATCH; mkdir -p ani2; cat > more.py <<'EOF'
import json,urllib.request,urllib.parse,time,re
H={"User-Agent":"asset-search/1.0"}
def get(u):
    for i in range(8):
        try: return urllib.request.urlopen(urllib.request.Request(u,headers=H)).read()
        except Exception as e: time.sleep(45)
def info(**k):
    u="https://commons.wikimedia.org/w/api.php?"+urllib.parse.urlencode(dict(action="query",format="json",prop="imageinfo",iiprop="url|size|extmetadata",**k))
    return list(json.loads(get(u)).get("query",{}).get("pages",{}).values())
P=[("cat","Felis silvestris catus meows.ogg"),("cat","Meow.ogg"),("cat","Maullido de gata hembra joven.ogg"),("cat","Meow of a pleading cat.oga"),("horse","Segregation-of-information-about-emotional-arousal-and-valence-in-horse-whinnies-srep09989-s2.oga"),("horse","Mares-Prefer-the-Voices-of-Highly-Fertile-Stallions-pone.0118468.s001.oga"),("owl","Strix aluco - Tawny Owl XC583835.mp3"),("owl","Strix aluco - Tawny Owl XC493358.mp3"),("hen","Kokrhající slepice, 2024-04-01, 07 44 58.mp3")]
S=[("owl","bubo hoot"),("elephant","elephant trumpet call"),("elephant","Loxodonta africana sound"),("pig","Sus scrofa domesticus sound"),("pig","pigs grunting"),("pig","Schwein grunzen"),("wolf","wolves howling"),("wolf","canis lupus howl"),("goat","goat Ziege meckern"),("turkey","turkey gobbling Meleagris"),("crow","crow cawing corvus"),("monkey","howler monkey gibbon call"),("seal","sea lion barking seal")]
meta={};n=0
def take(k,p):
    global n
    i=p["imageinfo"][0]; m=i["extmetadata"]; t=p["title"][5:]
    lic=m.get("LicenseShortName",{}).get("value","")
    if i.get("size",0)>9e6 or i.get("duration",0)>70 or re.search(r"^(En-|LL-Q|De-|Nl-|Fr-)",t) or not re.search("CC0|Public|CC BY",lic) or any(v["title"]==t for v in meta.values()): return
    n+=1; f=f"{k}_{n}.{t.rsplit('.',1)[1]}"; open("ani2/"+f,"wb").write(get(i["url"]))
    meta[f]=dict(title=t,page=i["descriptionurl"],license=lic,author=re.sub("<.*?>","",m.get("Artist",{}).get("value","")).strip()[:80]); print(f,t[:70],lic,flush=True)
    json.dump(meta,open("ani2/meta.json","w"),indent=1); time.sleep(6)
for k,t in P:
    for p in info(titles="File:"+t): "imageinfo" in p and take(k,p)
    time.sleep(6)
for k,q in S:
    c=0
    for p in sorted(info(generator="search",gsrnamespace=6,gsrlimit=8,gsrsearch=q+" filetype:audio"),key=lambda p:p["index"]):
        b=n; "imageinfo" in p and take(k,p); c+=n-b
        if c>=4: break
    time.sleep(10)
EOF
python3 more.py; python3 tag.py ani2 | grep -v rms
```

</details>

<details><summary>Command: Write Animal Sounds and generate its pictures and voice clips</summary>

```sh
cd ~/childsplay
cat > src/modes/animals.rs <<'EOF'
//! Real animal sounds. Every key belongs to the animal at its place on the
//! keyboard; pointing at an animal and clicking works too. When things are
//! quiet, a voice says who that was.

use crate::{
    Scene,
    art::{Art, PALETTE, WIDE, block, ease, rnd},
    emoji::{self, Emoji},
    fx::{Jelly, Kit, PopIn},
    input::{Pointer, Smash},
    sound::Play,
};
use bevy::prelude::*;
use std::f32::consts::PI;

struct Animal {
    /// Names both the recording and the spoken clip ("is_cow").
    sound: &'static str,
    says: &'static str,
    name: &'static str,
    picture: Emoji,
}

const COLUMNS: usize = 5;
const ROWS: usize = 3;
#[rustfmt::skip]
const FARM: [Animal; COLUMNS * ROWS] = [
    Animal { sound: "owl", says: "is_owl", name: "Owl", picture: emoji::OWL },
    Animal { sound: "rooster", says: "is_rooster", name: "Rooster", picture: emoji::ROOSTER },
    Animal { sound: "bee", says: "is_bee", name: "Bee", picture: emoji::BEE },
    Animal { sound: "monkey", says: "is_monkey", name: "Monkey", picture: emoji::MONKEY },
    Animal { sound: "lion", says: "is_lion", name: "Lion", picture: emoji::LION },
    Animal { sound: "cow", says: "is_cow", name: "Cow", picture: emoji::COW },
    Animal { sound: "horse", says: "is_horse", name: "Horse", picture: emoji::HORSE },
    Animal { sound: "donkey", says: "is_donkey", name: "Donkey", picture: emoji::DONKEY },
    Animal { sound: "sheep", says: "is_sheep", name: "Sheep", picture: emoji::SHEEP },
    Animal { sound: "elephant", says: "is_elephant", name: "Elephant", picture: emoji::ELEPHANT },
    Animal { sound: "cat", says: "is_cat", name: "Cat", picture: emoji::CAT },
    Animal { sound: "dog", says: "is_dog", name: "Dog", picture: emoji::DOG },
    Animal { sound: "pig", says: "is_pig", name: "Pig", picture: emoji::PIG },
    Animal { sound: "duck", says: "is_duck", name: "Duck", picture: emoji::DUCK },
    Animal { sound: "frog", says: "is_frog", name: "Frog", picture: emoji::FROG },
];

/// An animal gets to finish its first second before another one interrupts.
const MIN_CALL: f32 = 0.9;
/// Quiet time before the voice explains who that was.
const EXPLAIN_AFTER: f32 = 2.6;

#[derive(Component)]
struct Resident {
    index: usize,
    /// 1 right after its turn, fading to 0.
    excited: f32,
}

#[derive(Component)]
struct NameTag;

#[derive(Resource, Default)]
struct Barn {
    /// Who called last, and how long ago.
    last: Option<(usize, f32)>,
    explained: bool,
    /// Who was asked for while another animal was still calling.
    next: Option<usize>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Barn>()
        .add_systems(OnEnter(Scene::Animals), open)
        .add_systems(Update, (call, explain, move_about).chain().run_if(in_state(Scene::Animals)));
}

/// On tall screens the grid is turned on its side.
fn grid(kit: &Kit) -> (usize, usize) {
    if kit.view.half.x < 480.0 { (ROWS, COLUMNS) } else { (COLUMNS, ROWS) }
}

fn place(kit: &Kit, index: usize) -> Vec2 {
    let (columns, rows) = grid(kit);
    let (col, row) = (index % columns, index / columns);
    let cell = Vec2::new(kit.view.half.x * 1.86 / columns as f32, 930.0 / rows as f32);
    Vec2::new(
        (col as f32 - (columns as f32 - 1.0) / 2.0) * cell.x,
        -50.0 - (row as f32 - (rows as f32 - 1.0) / 2.0) * cell.y,
    )
}

fn size(kit: &Kit) -> f32 {
    let (columns, rows) = grid(kit);
    (kit.view.half.x * 1.86 / columns as f32 * 0.75).min(930.0 / rows as f32 * 0.72).min(220.0)
}

fn open(mut kit: Kit, mut barn: ResMut<Barn>) {
    *barn = Barn::default();
    let scene = || DespawnOnExit(Scene::Animals);
    kit.commands.spawn((
        scene(),
        kit.art.backdrop(Color::srgb(0.46, 0.78, 0.98), Color::srgb(0.80, 0.94, 1.0)),
    ));
    // Meadows, lighter towards the horizon.
    let meadows = [
        (830.0, Color::srgb(0.66, 0.87, 0.48)),
        (510.0, Color::srgb(0.55, 0.80, 0.40)),
        (215.0, Color::srgb(0.46, 0.73, 0.34)),
    ];
    for (i, (height, color)) in meadows.into_iter().enumerate() {
        kit.commands.spawn((
            scene(),
            block(Vec2::new(WIDE, height), color),
            Transform::from_xyz(0.0, -kit.view.half.y, -90.0 + i as f32),
        ));
    }
    for _ in 0..26 {
        let at = kit.spot() * 1.15 - Vec2::Y * 120.0;
        let flower = [emoji::FLOWER, emoji::TULIP, emoji::SUNFLOWER][rnd(0.0, 2.9) as usize];
        kit.commands.spawn((
            scene(),
            kit.art.emoji(flower, rnd(30.0, 50.0)),
            Transform::from_translation(at.extend(-80.0)),
        ));
    }
    let size = size(&kit);
    for (index, animal) in FARM.iter().enumerate() {
        let at = place(&kit, index);
        let color = PALETTE[index % PALETTE.len()].with_alpha(0.0);
        let shadow = shadow(&kit.art, size);
        kit.commands
            .spawn((scene(), shadow, Transform::from_translation((at - Vec2::Y * size * 0.46).extend(-1.0))));
        kit.commands.spawn((
            scene(),
            Resident { index, excited: 0.0 },
            PopIn::after(index as f32 * 0.03),
            Jelly::default(),
            kit.art.emoji(animal.picture, size),
            Transform::from_translation(at.extend(index as f32 * 0.1)).with_scale(Vec3::new(0.0, 0.0, 1.0)),
            children![(
                kit.art.shape(&kit.art.dot, size * 2.0, color),
                Transform::from_xyz(0.0, 0.0, -0.05)
            )],
        ));
    }
}

fn shadow(art: &Art, size: f32) -> Sprite {
    let mut shadow = art.shape(&art.disc, size, Color::srgba(0.0, 0.15, 0.0, 0.18));
    shadow.custom_size = Some(Vec2::new(size * 0.85, size * 0.2));
    shadow
}

fn nearest(kit: &Kit, pos: Vec2) -> usize {
    let distance = |i: &usize| place(kit, *i).distance_squared(pos);
    (0..FARM.len()).min_by(|a, b| distance(a).total_cmp(&distance(b))).unwrap_or(0)
}

fn call(
    mut kit: Kit,
    mut barn: ResMut<Barn>,
    mut smashes: MessageReader<Smash>,
    mut residents: Query<(&mut Resident, &mut Jelly)>,
    tags: Query<Entity, With<NameTag>>,
) {
    if let Some((_, ago)) = &mut barn.last {
        *ago += kit.dt();
    }
    for smash in smashes.read() {
        let index = nearest(&kit, smash.pos);
        kit.ripple(smash.pos, smash.who.color());
        if let Some((_, mut jelly)) = residents.iter_mut().find(|(r, _)| r.index == index) {
            jelly.poke();
        }
        if smash.held {
            continue;
        }
        kit.play(Play::Drum(3));
        barn.next = Some(index);
    }
    if barn.last.is_some_and(|(_, ago)| ago < MIN_CALL) {
        return;
    }
    let Some(index) = barn.next.take() else { return };
    let animal = &FARM[index];
    barn.last = Some((index, 0.0));
    barn.explained = false;
    kit.play(Play::Animal(animal.sound));
    if let Some((mut r, _)) = residents.iter_mut().find(|(r, _)| r.index == index) {
        r.excited = 1.0;
    }
    let at = place(&kit, index);
    kit.burst(at, 12, 520.0, PALETTE[index % PALETTE.len()]);

    for tag in &tags {
        kit.commands.entity(tag).try_despawn();
    }
    let tag = Vec2::new(60.0 + animal.name.len() as f32 * 32.0, 78.0);
    let edge = kit.view.half.x - tag.x / 2.0 - 10.0;
    let at = Vec2::new(at.x.clamp(-edge, edge), at.y - size(&kit) * 0.52);
    kit.commands.spawn((
        DespawnOnExit(Scene::Animals),
        NameTag,
        PopIn::default(),
        kit.art.card(tag, Color::WHITE),
        Transform::from_translation(at.extend(30.0)).with_scale(Vec3::new(0.0, 0.0, 1.0)),
        children![(
            kit.art.text(animal.name, 54.0, Color::srgb(0.2, 0.2, 0.35)),
            Transform::from_xyz(0.0, 0.0, 0.1)
        )],
    ));
}

fn explain(mut kit: Kit, mut barn: ResMut<Barn>) {
    if let Some((index, ago)) = barn.last
        && !barn.explained
        && ago > EXPLAIN_AFTER
    {
        barn.explained = true;
        kit.play(Play::Say(FARM[index].says));
    }
}

/// Everyone sways a little. Whoever is calling jumps for joy, and animals near
/// a pointer look up, to show that they can be touched.
fn move_about(
    kit: Kit,
    pointers: Query<&Pointer>,
    mut residents: Query<(&mut Resident, &mut Transform, &Children)>,
    mut halos: Query<&mut Sprite, Without<Resident>>,
) {
    let now = kit.time.elapsed_secs();
    let size = size(&kit);
    for (mut r, mut at, children) in &mut residents {
        let home = place(&kit, r.index);
        r.excited = (r.excited - kit.dt() / 1.6).max(0.0);
        let near = pointers.iter().any(|p| p.is_active() && p.pos.distance(home) < size * 0.6);
        let hop = (r.excited * PI * 3.0).sin().abs() * 70.0 * r.excited;
        let lift = if near { 14.0 } else { 0.0 };
        let goal = home.y + hop + lift;
        at.translation.x = home.x;
        at.translation.y += (goal - at.translation.y) * ease(25.0, kit.dt());
        let sway = (now * 1.8 + r.index as f32 * 1.3).sin() * (0.04 + 0.12 * r.excited);
        at.rotation = Quat::from_rotation_z(sway);
        for child in children.iter() {
            if let Ok(mut halo) = halos.get_mut(child) {
                let glow: f32 = if near { 0.5 } else { 0.0 };
                halo.color.set_alpha(glow.max(r.excited * 0.9));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{animal_clips::ANIMAL_CLIPS, voice_clips::CLIPS};

    #[test]
    fn every_animal_has_a_call_and_a_name() {
        for animal in &FARM {
            assert!(ANIMAL_CLIPS.iter().any(|(n, _)| *n == animal.sound), "{}", animal.name);
            assert!(CLIPS.iter().any(|(n, _)| *n == animal.says), "{}", animal.name);
        }
    }
}
EOF
S=$SCRATCH
sed -i 's/|CROWN 👑|GIFT 🎁/|CROWN 👑|GIFT 🎁\nCOW 🐮|SHEEP 🐑|ROOSTER 🐓|GOAT 🐐|WOLF 🐺|DONKEY 🫏|HEN 🐔|PALETTE 🎨/' tools/make_atlas.py
python3 - <<'EOF'
p='~/childsplay/tools/make_voice.py'; s=open(p).read()
s=s.replace('''say |= {"chick":''','''for w in "cow sheep dog cat horse donkey pig duck frog rooster lion elephant owl monkey bee goat wolf hen".split():
    say[f"is_{w}"] = f"That was {'an' if w[0] in 'aeiou' else 'a'} {w}!"
say |= {"chick":''').replace('"music": "Let\'s play music!"','"music": "Let\'s play music!", "paint": "Let\'s paint!", "animals": "Animal sounds!"')
open(p,'w').write(s)
EOF
python3 tools/make_atlas.py $S/emoji3d; PYTHONPATH=$S/pylib nice python3 tools/make_voice.py $S/voice/lj.onnx 2>&1 | tail -1
mkdir -p $S/v2; cp assets/voice/is_* assets/voice/{paint,animals}.ogg $S/v2; PYTHONPATH=$S/whisper HF_HOME=$S/hf python3 $S/check.py $S/v2 2>/dev/null | paste -sd'|'
```

</details>

<details><summary>Command: Extend the self test to probe every input, then compile</summary>

```sh
cd ~/childsplay
[ -f src/animal_clips.rs ] || printf 'pub const ANIMAL_CLIPS: &[(&str, &[u8])] = &[];\n' > src/animal_clips.rs
python3 - <<'EOF'
p='src/selftest.rs'; s=open(p).read()
def r(a,b):
    global s
    assert a in s,a[:80]; s=s.replace(a,b,1)
r('    /// Let go of ESC just before','    /// Try every kind of input, one at a time: each must do something.\n    Probe,\n    /// Let go of ESC just before')
r('''            if now > PLAY_SECONDS {
                key(KeyCode::Escape, ButtonState::Pressed);
                go(&mut script, Step::ShortHold);
            }
        }
''','''            if now > PLAY_SECONDS {
                go(&mut script, Step::Probe);
            }
        }
        Step::Probe => {
            let slot = (now / PROBE_SECONDS) as usize;
            let start = slot as f32 * PROBE_SECONDS;
            let Some(probe) = PROBES.get(slot) else {
                key(KeyCode::Escape, ButtonState::Pressed);
                go(&mut script, Step::ShortHold);
                return;
            };
            let mut send = |down: bool| {
                let state = if down { ButtonState::Pressed } else { ButtonState::Released };
                let value = if down { 1.0 } else { 0.0 };
                let window = Entity::PLACEHOLDER;
                match *probe {
                    Probe::Key(code) | Probe::HeldKey(code) => key(code, state),
                    Probe::Mouse(button) => {
                        clicks.write(MouseButtonInput { button, state, window });
                    }
                    Probe::Wheel(y) if down => {
                        wheel.write(MouseWheel {
                            unit: MouseScrollUnit::Line,
                            x: 0.0,
                            y,
                            window,
                            phase: TouchPhase::Moved,
                        });
                    }
                    Probe::Wheel(_) => {}
                    Probe::Pad(button) => {
                        pad.write(RawGamepadButtonChangedEvent::new(test_pads.0[0], button, value).into());
                    }
                    Probe::Stick(axis, push) => {
                        pad.write(RawGamepadAxisChangedEvent::new(test_pads.0[0], axis, value * push).into());
                    }
                }
            };
            if passed(start + 0.1) {
                script.seen = reactions.0;
                send(true);
            }
            let held = matches!(probe, Probe::HeldKey(_));
            // For something held down, only count what happens later on.
            if held && passed(start + 0.35) {
                script.seen = reactions.0;
            }
            if passed(start + if held { 0.95 } else { 0.4 }) {
                let reacted = reactions.0 > script.seen;
                assert!(reacted, "{} does not react to {probe:?}", game.name);
                send(false);
            }
        }
''')
r('''const PLAY_SECONDS''','''#[derive(Clone, Copy, Debug)]
enum Probe {
    Key(KeyCode),
    HeldKey(KeyCode),
    Mouse(MouseButton),
    Wheel(f32),
    Pad(GamepadButton),
    Stick(GamepadAxis, f32),
}

const PROBE_SECONDS: f32 = 1.0;
const PROBES: [Probe; 27] = [
    Probe::Key(KeyCode::Space),
    Probe::Key(KeyCode::ShiftLeft),
    Probe::Key(KeyCode::ControlRight),
    Probe::Key(KeyCode::AltLeft),
    Probe::Key(KeyCode::SuperLeft),
    Probe::Key(KeyCode::CapsLock),
    Probe::Key(KeyCode::F5),
    Probe::Key(KeyCode::Escape),
    Probe::Key(KeyCode::AudioVolumeUp),
    Probe::Key(KeyCode::ArrowUp),
    Probe::Key(KeyCode::ArrowDown),
    Probe::Key(KeyCode::ArrowLeft),
    Probe::Key(KeyCode::KeyQ),
    Probe::Key(KeyCode::Digit3),
    Probe::HeldKey(KeyCode::KeyJ),
    Probe::HeldKey(KeyCode::ArrowUp),
    Probe::Mouse(MouseButton::Left),
    Probe::Mouse(MouseButton::Right),
    Probe::Mouse(MouseButton::Back),
    Probe::Wheel(1.0),
    Probe::Wheel(-1.0),
    Probe::Pad(GamepadButton::South),
    Probe::Pad(GamepadButton::LeftTrigger2),
    Probe::Pad(GamepadButton::Start),
    Probe::Pad(GamepadButton::DPadDown),
    Probe::Pad(GamepadButton::DPadLeft),
    Probe::Stick(GamepadAxis::RightStickX, 1.0),
];

/// Sounds started, pointers moved by a controller: proof that the game noticed.
#[derive(Resource, Default)]
struct Reactions(u32);

fn count_reactions(
    mut reactions: ResMut<Reactions>,
    mut sounds: MessageReader<Play>,
    pointers: Query<&Pointer>,
    scene: Res<State<Scene>>,
) {
    let walking = matches!(scene.get(), Scene::Frog | Scene::Jump);
    let moved = pointers
        .iter()
        .filter(|p| !walking && matches!(p.who, Who::Pad(_)) && p.delta.length() > 1.0)
        .count();
    reactions.0 += (sounds.read().count() + moved) as u32;
}

const PLAY_SECONDS''')
r('    keys: usize,\n}','    keys: usize,\n    /// Reactions counted when the current probe was sent.\n    seen: u32,\n}')
r('        keys: 0,\n','        keys: 0,\n        seen: 0,\n')
r('    mut clicks: MessageWriter<MouseButtonInput>,','    mut clicks: MessageWriter<MouseButtonInput>,\n    mut wheel: MessageWriter<MouseWheel>,\n    mut pad: MessageWriter<RawGamepadEvent>,\n    (test_pads, reactions): (Res<TestPads>, Res<Reactions>),')
r('mouse::MouseButtonInput,','mouse::{MouseButtonInput, MouseScrollUnit, MouseWheel},\n        touch::TouchPhase,')
r('use crate::{Scene, guard::HOLD_SECONDS, menu::GAMES};','use crate::{\n    Scene,\n    guard::HOLD_SECONDS,\n    input::{Pointer, Who},\n    menu::GAMES,\n    sound::Play,\n};')
r('.add_systems(First, (act, play_pads));','.init_resource::<Reactions>()\n    .add_systems(First, (act, play_pads).chain())\n    .add_systems(Last, count_reactions);')
# sticks: centre them when play ends; second pad joins by waving only
i=s.index('    if script.step != Step::Play {\n        return;'); j=s.index('    let press = now > *next;')
s=s[:i]+'''    if script.step != Step::Play {
        if *waving {
            *waving = false;
            for pad in pads.0 {
                for axis in [GamepadAxis::LeftStickX, GamepadAxis::LeftStickY] {
                    out.write(RawGamepadAxisChangedEvent::new(pad, axis, 0.0).into());
                }
            }
        }
        return;
    }
    *waving = true;
'''+s[j:]
r('    mut down: Local<bool>,','    mut waving: Local<bool>,\n    mut down: Local<bool>,')
s=s.replace('1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 5.0, 6.5','1.0, 3.5, 6.5')
open(p,'w').write(s)
EOF
cargo fmt; cargo build 2>&1 | grep -E '^(error|warning)' -A12 | head -150
```

</details>

<details><summary>Command: Check the alternative recordings</summary>

```sh
cat $SESSION_TMP | cut -c1-200
```

</details>

<details><summary>Command: Compile and probe every input in all ten games</summary>

```sh
cd ~/childsplay
python3 - <<'EOF'
p='src/input.rs'; s=open(p).read()
s=s.replace('    for (keys, timer, every) in [','    let (arrow_repeat, other_repeat) = &mut *repeat;\n    for (keys, timer, every) in [',1).replace('&mut repeat.0,','arrow_repeat,').replace('&mut repeat.1,','other_repeat,')
open(p,'w').write(s)
EOF
cargo fmt; cargo build 2>&1 | grep -E '^(error|warning)' -A12 | head -80
S=$SCRATCH; rm -rf $S/p; mkdir $S/p
for g in "bubbles" "fireworks" "painting" "froggy hop" "rabbit run"  "catch me" "animals" "letters" "counting" "music"; do n=$(echo $g|tr ' ' _); (timeout 200 nice target/debug/childsplay --selftest $S/p/$n --game "$g" > $S/p/$n.log 2>&1; echo "$g exit $?"; grep -hE -A1 'panicked' $S/p/$n.log) & done; wait
```

</details>

<details><summary>Command: Fix held keys in Animals and the test's leftover button</summary>

```sh
cd ~/childsplay
python3 - <<'EOF'
p='src/modes/animals.rs'; s=open(p).read()
a='''        if smash.held {
            continue;
        }
        kit.play(Play::Drum(3));
'''
assert a in s
s=s.replace(a,'''        kit.play(Play::Drum(3));
        if smash.held {
            continue;
        }
''')
open(p,'w').write(s)
p='src/selftest.rs'; s=open(p).read()
i=s.index('                for axis in [GamepadAxis::LeftStickX, GamepadAxis::LeftStickY] {')
s=s[:i]+'''                for button in [GamepadButton::South, GamepadButton::East] {
                    out.write(RawGamepadButtonChangedEvent::new(pad, button, 0.0).into());
                }
'''+s[i:]
open(p,'w').write(s)
EOF
cargo build 2>&1 | grep -E '^(error|warning)' -A12 | head
cat $SESSION_TMP | cut -c1-200
```

</details>

<details><summary>Command: Make a contact sheet of the two new games</summary>

```sh
S=$SCRATCH; cd $S/p; montage painting/*.png animals/*.png -tile 3x -geometry 800x+4+4 ../new.jpg; ls painting animals
```

</details>

## Claude

Both new games look great. I'll update the README while the recording search finishes.

<details><summary>Command: Update the README and check on the search</summary>

```sh
cd ~/childsplay
python3 - <<'EOF'
p='README.md'; s=open(p).read()
def r(a,b):
    global s
    assert a in s,a[:60]; s=s.replace(a,b,1)
r('| Froggy Hop |','| Painting | Moving the mouse paints, no button needed. Clicks splat, keys stamp pictures, the wheel changes the brush. |\n| Froggy Hop |')
r('| Letters |','| Animals | Fifteen animals with real recordings. Each key belongs to the animal at its place on the keyboard. |\n| Letters |')
r('''Keyboard and mouse are one player. Each controller joins as another, with its
own colour, when a button on it is pressed. In Froggy Hop and Rabbit Run it gets
its own animal.''','''The keyboard, the mouse and each controller are separate players, so two
children can share one computer without sharing one frog. The mouse gets its own
animal in Froggy Hop and Rabbit Run with its first click, and a controller joins
when a button is pressed or a stick is pushed.

The menu has a sound level (normal, quiet or off) and a switch for the
background tune. Volume keys don't work during a game, because they belong to
the desktop shortcuts that are blocked.''')
r('''The log prints `desktop shortcuts are blocked` when the lock is active.''','''If your desktop refuses the lock, the menu warns you after the first game. The
log prints `desktop shortcuts are blocked` when it is active.''')
r('''and checks that mashing or a short ESC hold never leaves a game.''','''and checks that mashing or a short ESC hold never leaves a game. It also sends
every kind of input to every game (modifiers, media keys, wheel, triggers,
things held down) and fails if any of them gets no reaction.''')
r('''trained on the public-domain LJ Speech recordings. Made with Bevy.''','''trained on the public-domain LJ Speech recordings. Animal recordings: see
`assets/animals/CREDITS.md`. Made with Bevy.''')
open(p,'w').write(s)
EOF
cat $SESSION_TMP | cut -c1-160 | tail -n +5
```

</details>

<details><summary>Command: Run all ten games at portrait and ultrawide sizes</summary>

```sh
cd ~/childsplay; S=$SCRATCH; rm -rf $S/p; mkdir $S/p
for sz in 1080x1920 1200x1600 3440x1440; do (timeout 590 nice target/debug/childsplay --selftest $S/p/$sz --size $sz > $S/p/$sz.log 2>&1; echo "$sz exit $?"; grep -hE -A1 'panicked|WARN.*bevy' $S/p/$sz.log) & done; wait
```

</details>

<details><summary>Command: Add the edge bump and read the recording results</summary>

```sh
cd ~/childsplay
python3 - <<'EOF'
p='src/input.rs'; s=open(p).read()
s=s.replace('        .add_systems(Update, draw_pointers);','        .add_systems(Update, (draw_pointers, bump).chain());',1)
s=s.replace('''/// The letter or digit on a key''','''/// A pointer pushed against the edge of the screen can't move, so it bumps.
fn bump(mut kit: Kit, mut smashes: MessageReader<Smash>, pointers: Query<&Pointer>) {
    let edge = kit.view.half - Vec2::splat(32.0);
    for smash in smashes.read().filter(|s| s.is_stick()) {
        let stuck = pointers
            .iter()
            .any(|p| p.who == smash.who && p.pos.abs().cmpge(edge).any() && p.is_active());
        if stuck {
            kit.ripple(smash.pos, smash.who.color());
            kit.play(Play::Drum(0));
        }
    }
}

/// The letter or digit on a key''',1)
s=s.replace('    emoji, selftest,\n','    emoji,\n    fx::Kit,\n    selftest,\n    sound::Play,\n',1)
open(p,'w').write(s)
EOF
cargo fmt; cargo build 2>&1 | grep -E '^(error|warning)' -A12 | head -30
tail -n +6 $SESSION_TMP | cut -c1-230
```

</details>

<details><summary>Command: Retry the missing animal recordings patiently</summary>

```sh
S=$SCRATCH; mkdir -p $S/ani3; cat > $S/more3.py <<'EOF'
import json,urllib.request,urllib.parse,urllib.error,time,re,os
D="$SCRATCH/ani3/"
H={"User-Agent":"asset-search/1.0"}
def get(u):
    for i in range(6):
        try: return urllib.request.urlopen(urllib.request.Request(u,headers=H),timeout=60).read()
        except urllib.error.HTTPError as e:
            w=int(e.headers.get("Retry-After") or 60); print("http",e.code,"wait",w,flush=True)
            if e.code==404: return None
            time.sleep(min(max(w,30),180))
        except Exception as e: print("err",e,flush=True); time.sleep(20)
    return None
def info(**k):
    b=get("https://commons.wikimedia.org/w/api.php?"+urllib.parse.urlencode(dict(action="query",format="json",prop="imageinfo",iiprop="url|size|extmetadata",**k)))
    return list(json.loads(b).get("query",{}).get("pages",{}).values()) if b else []
S=[("owl","owl hooting"),("owl","bubo hoot"),("elephant","elephant trumpet"),("elephant","Loxodonta africana"),("pig","pig grunting"),("pig","Schwein grunzen"),("pig","Sus scrofa"),("wolf","wolf howling"),("goat","goat bleating"),("hen","hen clucking"),("monkey","howler monkey"),("duck","duck quacking")]
meta={};n=0
for k,q in S:
    c=0
    for p in sorted(info(generator="search",gsrnamespace=6,gsrlimit=15,gsrsearch=q+" filetype:audio"),key=lambda p:p["index"]):
        if "imageinfo" not in p or c>=4: continue
        i=p["imageinfo"][0]; m=i["extmetadata"]; t=p["title"][5:]; lic=m.get("LicenseShortName",{}).get("value","")
        if i.get("size",0)>6e6 or i.get("duration",0)>70 or re.search(r"^(En-|LL-Q|De-|Nl-|Fr-)",t) or not re.search("CC0|Public|CC BY",lic) or any(v["title"]==t for v in meta.values()): continue
        b=get(i["url"])
        if not b: print("gave up",t); continue
        n+=1;c+=1; f=f"{k}_{n}.{re.sub('[^a-z0-9]','',t.rsplit('.',1)[1].lower())}"; open(D+f,"wb").write(b)
        meta[f]=dict(title=t,page=i["descriptionurl"],license=lic,author=re.sub("<.*?>","",m.get("Artist",{}).get("value","")).strip()[:80]); print(f,t[:70],lic,flush=True)
        json.dump(meta,open(D+"meta.json","w"),indent=1); time.sleep(12)
    time.sleep(12)
EOF
python3 -I $S/more3.py
```

</details>

<details><summary>Command: Find the cleanest stretch in each recording</summary>

```sh
S=$SCRATCH; cat > $S/seg.py <<'EOF'
import sys,subprocess,csv,os
S="$SCRATCH/"; sys.path.append(S+"pylib")
import numpy as np, onnxruntime as ort
names=[r[2] for r in list(csv.reader(open(S+'yamnet_classes.csv')))[1:]]
s=ort.InferenceSession(S+'yam.onnx')
def audio(f):
    a=np.frombuffer(subprocess.run(["ffmpeg","-v","error","-i",f,"-f","f32le","-ac","1","-ar","16000","-"],capture_output=True).stdout,np.float32)
    return a/(abs(a).max()+1e-9) if len(a) else a
def scores(a): return s.run(None,{'waveform':a})[0]
if __name__=="__main__":
    f=sys.argv[1]; want=sys.argv[2].split("|"); a=audio(f)
    sc=scores(a); sp=sc[:,names.index("Speech")]
    v=sc[:,[names.index(w) for w in want]].max(1)
    print(os.path.basename(f),"best:",[(round(i*.48,1),round(float(v[i]),2),"speech %.2f"%sp[i],names[sc[i].argmax()]) for i in np.argsort(-v)[:8]])
EOF
run(){ python3 -I $S/seg.py "$@"; }
run $S/ani/duck.ogg "Duck|Quack"; run $S/ani/owl.mp3 "Owl|Hoot"; run $S/ani/monkey.ogg "Animal|Wild animals"; run $S/ani/pig1.ogg "Pig|Oink"; run $S/ani/elephant.ogg "Animal|Wild animals|Trumpet"; run $S/ani/donkey.wav "Animal|Livestock, farm animals, working animals"; run $S/ani/bee.ogg "Bee, wasp, etc.|Buzz|Insect"; run $S/ani/sheep.ogg "Sheep|Bleat"; run $S/ani2/horse_5.oga "Neigh, whinny"; run $S/ani2/cat_2.ogg Meow
```

</details>

<details><summary>Command: Run unit tests and the portrait and full HD self tests</summary>

```sh
cd ~/childsplay; cargo test 2>&1 | grep -E '^test |test result|panicked'; S=$SCRATCH; rm -rf $S/p; mkdir $S/p
for sz in 1080x1920 1200x1600 1920x1080; do (timeout 590 nice target/debug/childsplay --selftest $S/p/$sz --size $sz > $S/p/$sz.log 2>&1; echo "$sz exit $?"; grep -hE -A1 'panicked|WARN.*bevy' $S/p/$sz.log) & done; wait
```

</details>

<details><summary>Command: Build contact sheets and check recording search</summary>

```sh
S=$SCRATCH; cd $S/p; ls 1080x1920 | head -50; montage $(ls 1080x1920/*.png | grep -E 'enu|/01-') -tile 6x -geometry 400x+4+4 ../port.jpg; montage $(ls 1920x1080/*.png | grep -E 'enu|/02-') -tile 3x -geometry 800x+4+4 ../land.jpg; cat $SESSION_TMP
```

</details>

## Claude

The menu looks right. My filter matched only the first two files, so here are all the games at both sizes.

<details><summary>Command: Build full contact sheets of all games</summary>

```sh
S=$SCRATCH; cd $S/p; pick(){ ls $1/*.png | grep -vE 'menu|holding' | awk 'NR%3==2'; }
sheet(){ pick "$1" | tr '\n' '\0' | xargs -0 sh -c 'montage "$@" -tile '$2' -geometry '$3' '$4 sh; }
sheet 1080x1920 5x 470x+4+4 ../port.jpg; sheet 1920x1080 3x 800x+4+4 ../land.jpg
```

</details>

<details><summary>Command: Score owl and elephant candidates and write the trimming tool</summary>

```sh
S=$SCRATCH; cd $S/ani3; for f in owl*; do python3 -I $S/seg.py $f "Owl|Hoot"; done; for f in elephant_[67]*; do python3 -I $S/seg.py $f "Animal|Wild animals|Trumpet|Roar"; done; tail -5 $SESSION_TMP
cat > ~/childsplay/tools/make_animals.py <<'EOF'
#!/usr/bin/env python3
"""Cuts the animal recordings to size and writes their credits.

Usage: make_animals.py CUTS.json

CUTS.json lists, per animal: {"file", "start", "length", "title", "author",
"license", "page"}. Needs ffmpeg and numpy.
"""
import json
import pathlib
import subprocess
import sys

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "assets/animals"
RATE = 32000
# About as loud as the spoken clips.
LOUDNESS, PEAK = 0.17, 0.9


def decode(path, start, length):
    raw = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", path, "-ss", str(start), "-t", str(length),
         "-af", "highpass=f=70", "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"],
        check=True, capture_output=True).stdout
    return np.frombuffer(raw, np.float32).copy()


def level(a):
    """Evens out the loudness, judged by the loud parts, and fades the ends."""
    n = RATE // 20
    parts = np.sqrt((a[: len(a) // n * n].reshape(-1, n) ** 2).mean(1))
    a *= LOUDNESS / np.sort(parts)[-max(1, len(parts) // 3):].mean()
    a = np.where(np.abs(a) > 0.6, np.sign(a) * (0.6 + 0.3 * np.tanh((np.abs(a) - 0.6) / 0.3)), a)
    a = a.clip(-PEAK, PEAK)
    fade_in, fade_out = RATE // 60, min(RATE // 4, len(a) // 4)
    a[:fade_in] *= np.linspace(0, 1, fade_in)
    a[-fade_out:] *= np.linspace(1, 0, fade_out)
    return a


def main():
    cuts = json.load(open(sys.argv[1]))
    OUT.mkdir(parents=True, exist_ok=True)
    rows, code = [], []
    for name, c in sorted(cuts.items()):
        a = level(decode(c["file"], c["start"], c["length"]))
        subprocess.run(
            ["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "1", "-i", "-",
             "-map_metadata", "-1", "-c:a", "libvorbis", "-q:a", "4", OUT / f"{name}.ogg"],
            input=a.astype(np.float32).tobytes(), check=True)
        print(f"{name}: {len(a) / RATE:.1f} s")
        rows.append(f"| {name}.ogg | [{c['title']}]({c['page']}) | {c['author']} | {c['license']} |")
        code.append(f'    ("{name}", include_bytes!("../assets/animals/{name}.ogg")),')
    (OUT / "CREDITS.md").write_text(
        "# Animal recordings\n\nAll from Wikimedia Commons. Each was shortened, mixed to mono and "
        "evened out in loudness.\nThe CC BY-SA ones stay under their own licence in this folder.\n\n"
        "| File | Original | By | Licence |\n| --- | --- | --- | --- |\n" + "\n".join(rows) + "\n")
    (ROOT / "src/animal_clips.rs").write_text(
        "//! Generated by tools/make_animals.py.\n\npub const ANIMAL_CLIPS: &[(&str, &[u8])] = &[\n"
        + "\n".join(code) + "\n];\n")


main()
EOF
```

</details>

<details><summary>Command: Look for pig recordings with clear licences in a public sound dataset</summary>

```sh
S=$SCRATCH; mkdir -p $S/esc; cd $S/esc; B=https://raw.githubusercontent.com/karolpiczak/ESC-50/master
curl -sSfL -o meta.csv $B/meta/esc50.csv; curl -sSfL -o LICENSE.txt $B/LICENSE; head -20 LICENSE.txt; wc -l LICENSE.txt
python3 -I - <<'EOF'
import csv,re
L=open('LICENSE.txt',errors='replace').read().splitlines()
for r in csv.DictReader(open('meta.csv')):
    if r['category'] in('pig','crow','hen','chirping_birds'):
        print(r['category'],r['filename'],[l.strip()[:150] for l in L if re.search(r'\b'+r['src_file']+r'\b',l)][:1])
EOF
cd $S; ffmpeg -v error -y -i ani/elephant.ogg -lavfi "showspectrumpic=s=700x400:stop=8000" el.png
python3 -I $S/seg.py $S/ani/elephant.ogg "Elephant|Trumpet" 2>&1 | tail -1
```

</details>

<details><summary>Command: Download and score pig and hen clips, and map loudness over time</summary>

```sh
S=$SCRATCH; cd $S/esc; for f in 5-103415-A-2 5-103416-A-2 5-103418-A-2 5-103420-A-2 5-103421-A-2 2-37870-A-2 4-234644-A-2 5-127990-A-2 1-260640-A-2 3-164216-A-6 2-120586-A-6 4-200330-A-6 3-188390-A-6 4-232495-A-6 5-244315-A-6; do curl -sSfL -o $f.wav https://raw.githubusercontent.com/karolpiczak/ESC-50/master/audio/$f.wav; done
for f in *-2.wav; do python3 -I $S/seg.py $f "Pig|Oink" | cut -c1-190; done; for f in *-6.wav; do python3 -I $S/seg.py $f "Chicken, rooster|Cluck" | cut -c1-190; done
cat > $S/lev.py <<'EOF'
import sys; sys.path.insert(0,"$SCRATCH"); from seg import audio; import numpy as np
for f in sys.argv[1:]:
    a=audio(f); print(f.split('/')[-1]," ".join(f"{np.sqrt((a[k:k+4000]**2).mean())*100:.0f}" for k in range(0,min(len(a),16000*20),4000)))
EOF
echo "levels per 0.25 s"; python3 -I $S/lev.py *-2.wav *-6.wav ../ani/{cow.ogg,sheep.ogg,dog.ogg,rooster.ogg,frog.oga,lion.ogg,bee.ogg,monkey.ogg,donkey.wav} ../ani2/{cat_2.ogg,horse_5.oga} ../ani3/owl_3.mp3
```

</details>

## Claude

Clear winners for every animal. Let me find the owl's hooting phrase precisely, then cut everything.

<details><summary>Command: Locate owl hoots and collect licence details</summary>

```sh
S=$SCRATCH; cd ~/childsplay
python3 -I - <<'EOF'
import sys; S="$SCRATCH/"; sys.path.insert(0,S); from seg import audio; import numpy as np
a=audio(S+"ani3/owl_3.mp3"); r=[np.sqrt((a[k:k+1600]**2).mean()) for k in range(0,len(a),1600)]
print("loud tenths:",[ (i/10,round(float(x),2)) for i,x in enumerate(r) if x>.08])
EOF
grep -E '37870-A|232495-A' $S/esc/LICENSE.txt; python3 -I -c "
import json;m=json.load(open('$S/ani3/meta.json'));print(m['owl_3.mp3']);m=json.load(open('$S/ani2/meta.json'));print(m)"
grep -n 'Animal(' src/sound.rs
```

</details>

<details><summary>Command: Cut all 15 recordings, recheck them, and run tests and lint</summary>

```sh
S=$SCRATCH; cd ~/childsplay
python3 -I - <<'EOF'
import json,html
S="$SCRATCH/"
m={k:dict(v,file=S+"ani/"+v["file"]) for k,v in json.load(open(S+"ani/meta.json")).items()}
a2=json.load(open(S+"ani2/meta.json")); a3=json.load(open(S+"ani3/meta.json"))
m["cat"]=dict(a2["cat_2.ogg"],file=S+"ani2/cat_2.ogg"); m["horse"]=dict(a2["horse_5.oga"],file=S+"ani2/horse_5.oga"); m["owl"]=dict(a3["owl_3.mp3"],file=S+"ani3/owl_3.mp3")
m["pig"]=dict(file=S+"esc/2-37870-A-2.wav",title="Pigs-01.flac",page="https://freesound.org/people/Erdie/sounds/37870/",author="Erdie",license="CC BY 3.0")
m["hen"]=dict(file=S+"esc/4-232495-A-6.wav",title="Polish hen cackling.wav",page="https://freesound.org/people/eksaa/sounds/232495/",author="eksaa",license="CC0")
cut=dict(cow=(.95,1.8),sheep=(5.4,1.8),dog=(.95,1.2),cat=(0,.9),horse=(3.8,2.8),donkey=(6.1,2.4),pig=(1.6,1.8),hen=(2.8,2.1),frog=(1.2,1.85),rooster=(2.4,1.95),lion=(.3,2.2),elephant=(.22,1.2),owl=(8.4,2.1),bee=(5.1,2.0),monkey=(7.4,2.4))
out={k:dict(m[k],start=s,length=l,author=html.unescape(m[k]["author"]).replace("|","/")) for k,(s,l) in cut.items()}
json.dump(out,open(S+"cuts.json","w"),indent=1,ensure_ascii=False)
EOF
sed -i 's/"# Animal recordings\\n\\nAll from Wikimedia Commons. Each/"# Animal recordings\\n\\nFrom Wikimedia Commons and Freesound. Each/' tools/make_animals.py
sed -i 's/sound: "duck", says: "is_duck", name: "Duck", picture: emoji::DUCK/sound: "hen", says: "is_hen", name: "Hen", picture: emoji::HEN/' src/modes/animals.rs
python3 tools/make_animals.py $S/cuts.json; cat assets/animals/CREDITS.md; python3 -I $S/lev.py assets/animals/*.ogg
for p in "cow Moo" "sheep Sheep|Bleat" "dog Dog|Bark" "cat Cat|Meow" "horse Horse" "pig Pig|Oink" "hen Fowl|Cluck" "frog Frog" "rooster Fowl" "lion Roar" "owl Owl|Hoot" "donkey Animal" "monkey Animal" "bee Insect|Buzz" "elephant Animal|Trumpet"; do set -- $p; python3 -I $S/seg.py assets/animals/$1.ogg "$2" 2>/dev/null| cut -c1-75; done
sed -n 250,285p src/sound.rs
cargo fmt; cargo test 2>&1 | grep -E 'FAILED|test result|^error' ; cargo clippy 2>&1 | tail -15
```

</details>

<details><summary>Command: Build the release version</summary>

```sh
cd ~/childsplay; nice cargo build --release 2>&1 | tail -2; ls -lh target/release/childsplay
```

</details>

<details><summary>Command: Self test the release build at three sizes</summary>

```sh
cd ~/childsplay; S=$SCRATCH; rm -rf $S/p; mkdir $S/p
for sz in 1080x1920 1920x1080 3440x1440; do (timeout 590 nice target/release/childsplay --selftest $S/p/$sz --size $sz > $S/p/$sz.log 2>&1; echo "$sz exit $?"; grep -hE -A1 'panicked|WARN|ERROR' $S/p/$sz.log | sort | uniq -c | head -5) & done; wait; sed -n 1,200p README.md
```

</details>

<details><summary>Command: Fix the Froggy Hop gap, then repeat the self tests</summary>

```sh
cd ~/childsplay; S=$SCRATCH
python3 - <<'EOF'
p='src/modes/frog.rs'; s=open(p).read()
a='''            if !smash.held {
                kit.burst(at.translation.truncate(), 4, 300.0, smash.who.color());
                kit.play(Play::Drum(2));
            }
'''
assert a in s
s=s.replace(a,'''            kit.burst(at.translation.truncate(), 4, 300.0, smash.who.color());
            kit.play(Play::Drum(2));
''')
open(p,'w').write(s)
EOF
grep -n 'smash.held\|\.held' src/modes/*.rs
sed -i 's/^`tools\/` holds the scripts that made the pictures and the voice\. You only need$/`tools\/` holds the scripts that made the pictures, the voice and the animal\nrecordings. You only need/' README.md
nice cargo build --release 2>&1 | tail -1
rm -rf $S/q; mkdir $S/q
for i in 1 2 3 4; do for sz in 1920x1080 3440x1440; do (timeout 300 nice target/release/childsplay --selftest $S/q/$i$sz --size $sz --game "froggy hop" > $S/q/$i$sz.log 2>&1; echo "frog $sz #$i exit $?") & done; done; wait
rm -rf $S/p; mkdir $S/p
for r in "1920x1080 a" "3440x1440 b" "1024x768 c"; do set -- $r; (timeout 590 nice target/release/childsplay --selftest $S/p/$1 --size $1 > $S/p/$1.log 2>&1; echo "$1 exit $?"; grep -h 'does not react\|panicked' $S/p/$1.log) & done; wait
```

</details>

## Claude

Froggy Hop passed 8 out of 8. While the full run finishes, I'm starting a new independent review. It isn't told what score I'm after or what the first reviewer said.

## Claude asks an independent reviewer

> Review a finished game and give it an honest score out of 10. Be a strict, independent judge: say what you really find, and don't soften or inflate the score.
> 
> The project is ~/childsplay (Rust + Bevy 0.20). What the owner, a parent of two toddlers, asked for:
> - A fullscreen game where toddlers can smash the keyboard, mouse and game controllers without any key combination leaving the game, and where no key "does nothing".
> - Holding ESC for 5 seconds is the only way from a game back to the menu.
> - A menu with several modes: about 5 gameplay modes (bubble popping, something like Frogger, something like Mario, visual stimulation with colours and particles), learning modes (letters, numbers, sounds) and mouse pointing games.
> - Polished enough that toddlers love it and a parent trusts it.
> 
> Start with README.md, then src/ (modes are in src/modes/, the lockdown is src/guard.rs, input is src/input.rs, the headless autopilot is src/selftest.rs).
> 
> How to see it: a release binary is at target/release/childsplay. Run it headless, for example:
>   nice target/release/childsplay --selftest $SCRATCH/review --size 1920x1080 --game letters
> It plays the game without a window and writes PNG screenshots there; leave out --game for all ten games (several minutes; run in the background or with a long timeout). Really look at the screenshots. Also try an odd size. `cargo test` and `cargo clippy` work too; prefix builds with `nice`.
> 
> Limits: someone is using this desktop, so never start the game without --selftest. Don't read or change anything in the owner's desktop config. Don't edit any project files; write only in the scratchpad folder $SCRATCH/review*. Don't start other agents. You can't hear audio or use a physical controller; judge those from code and say so.
> 
> Judge: does it meet the request; lockdown safety; does every input react; fun and fit for ages 1-4; learning value; visuals at several sizes; robustness; code quality; README accuracy.
> 
> Report back:
> 1. Score out of 10, with one paragraph of reasoning.
> 2. Concrete problems, most important first. For each: file:line, what goes wrong in which situation, and whether you confirmed it by running or only by reading. Mark each as "must fix", "should fix" or "optional taste".
> 3. What you could not check.

## Claude

The game now has ten modes. A second independent review is running; the first one scored it 8 out of 10. I'll fix whatever this one finds and have it reviewed again if needed.

**New since the first review**
- **Painting:** moving the mouse paints without holding a button, clicks splat, and keys stamp pictures.
- **Animals:** 15 animals with real recordings. Each key plays the animal at its place on the keyboard, and a voice then says which one it was.
- **All 17 points from the first review:** for example, letters now finish speaking before the page turns. Keyboard and mouse are separate players, so two children can play together. The menu also has a sound level button.

**Test results**
- **Every input:** the self test now sends 27 kinds of input to every game and fails if one gets no reaction. This caught held keys sometimes doing nothing in Froggy Hop. That's fixed, and the game has since passed 8 out of 8 runs.
- **Full run:** the latest build is still going through all ten games at three screen sizes.

**Only you can check**
- **Sound:** I can't hear it. A sound recognition model identified most of the animals, but not the bee or the elephant, so listen to those two first.
- **Controllers:** I've only tested with simulated ones.

To try it, run `./play.sh` in `~/childsplay`.

<details><summary>Command: Read the full self test result</summary>

```sh
tail -5 $SESSION_TMP
```

</details>

## Claude

The latest build passed the full self test: all ten games at 1920x1080, 3440x1440 and 1024x768. I'm now waiting for the independent review.

## Reviewer's report

#### 1. Score: 8 / 10

The game delivers what the owner asked for and looks good. There are ten working games: more than five play modes, letters/counting/animal sounds/music, and a pointing game. The lockdown uses the right Wayland mechanism. In the self-test, short ESC holds and mashing never left a game, and a 5-second hold always did. Nobody can lose, text and pictures are large, and layouts held up at 1920x1080, 3840x2160, 2560x1080, 1024x768 and 800x1280.

The full ten-game self-test passed, as did six single-game runs, all 12 unit tests and clippy with no warnings. The code is small, readable and well commented, and the README is mostly honest about limits.

It is not a 9 for three reasons:
- **Counting fails under mashing.** That is the situation the game was made for.
- **Duplicate characters.** A real bug puts ghost animals in two games.
- **The self-test promises too much.** Its "every input reacts" check can pass without a reaction, and it misses the duplicates.

I found no way out of a game and no crash.

#### 2. Problems, most important first

I found nothing I would call "must fix".

**Should fix**

1. **Counting rarely finishes while a child mashes** – `src/modes/numbers.rs:204-206`. **Confirmed by running.**
   - After 2 seconds, any digit key restarts the count. With one "7" about every 3.2 s in the mash, the 1080p screenshots show "7" with one animal at 3.5 s, then "7" again with none at 6.5 s.
   - A child hitting the number row hears "seven, one, two, seven…" and never reaches the total, which is the point of the game.
   - The opposite also happens (by reading): a digit pressed in the first 2 seconds is dropped and only throws a star. Letters remembers the request (`wanted`); Counting does not.
   - Suggested fix: let the count finish, or at least run much longer, and queue the last digit.

2. **One player can get two animals in Froggy Hop and Rabbit Run** – `src/modes/frog.rs:255`, `src/modes/jump.rs:321`. **Symptom confirmed by running; cause by reading.**
   - If a new player's first two inputs land in the same frame (stick and button, or two mouse buttons), both find no animal and both spawn one, because spawning is deferred.
   - Screenshots show two penguins and two rabbits (Froggy Hop, 800x1280), and two dinosaurs and two foxes (Rabbit Run, 1024x768). The full run's screenshots did not show it.
   - Only one of the pair is controlled properly. In Froggy Hop the other stands still for the rest of the game.

3. **The "every input reacts" check can pass falsely** – `src/selftest.rs:123-134, 405`. By reading.
   - It counts any sound started, including ones the game makes by itself: counting notes, idle fireworks, collected treats, honks. An ignored key could still pass in Counting, Fireworks, Rabbit Run or Froggy Hop.
   - README's "fails if any of them gets no reaction" is therefore too strong. From reading the input code and all ten games, I found no key, click or button that is ignored.

4. **A lost shortcut lock is not reported to the parent** – `src/guard.rs:200, 341`. By reading.
   - Once the lock has worked, the status stays "Works" for the session. If the desktop later withdraws or refuses it, only the log says so and the menu shows no warning.

5. **README's list of what can't be blocked is incomplete** – `README.md`, "What is blocked". By reading; not tested on a desktop.
   - Touchpad gestures, such as a three-finger workspace swipe, are not keyboard shortcuts, so this lock does not cover them. On a laptop that is a plausible way out.
   - It also doesn't say that building needs Rust and, on Linux, the usual audio/udev development packages.

6. **Painting can briefly go underneath old paint** – `src/modes/paint.rs:85, 152`. By reading.
   - Drawing depth wraps after 40,000 dabs, and for stamps every 10,000. After several minutes of busy painting, new strokes appear behind the old ones until those fade, so painting seems to stop working.

**Optional taste**

7. Animals from popped bubbles start at a random angle, so they often appear sideways or upside down (`src/fx.rs:162`; seen in screenshots). Upright would be easier to recognise.
8. A controller can start a game but can't quit from the menu; quitting needs the mouse or Enter (`src/menu.rs:375`). By reading.
9. Touchscreens do nothing: there is no touch handling. Not requested, but toddlers poke laptop screens. By reading.
10. "One!" starts at 0.9 s and slightly clips the 1.08 s "Let's count!" greeting (`src/modes/numbers.rs`, `FIRST`). From clip lengths and code.
11. Sound and tune settings are not remembered between launches. By reading.
12. In Froggy Hop, W/A/S/D also steer, so "any key hops forward, arrows steer" is not quite exact. By reading.
13. Fireworks is bright and busy with many players. I saw no full-screen flashing in the still images, but a parent of a light-sensitive child should watch first.

#### 3. What I could not check

- **The real lockdown.** Headless runs have no window, so shortcut blocking, pointer confinement, the screen staying awake, multi-monitor behaviour and the GNOME prompt were judged from code only. The owner should try SUPER, ALT+TAB, ALT+F4 and touchpad swipes once on the real desktop before trusting it.
- **Audio.** I only checked code, clip lengths and the levels of the animal recordings. I can't judge voice quality, the mix, or loudness with many sounds at once. One audio buffer underrun was logged while my other jobs loaded the machine, so I don't count it against the game.
- **Physical controllers.** Only simulated pads were used.
- **Frame rate, long sessions and real children.** I judged fun from screenshots and code.
- **Screenshot coverage.** I looked at every game at 1080p, but only Letters, Counting, Froggy Hop, Rabbit Run and Music at other sizes, and the menu only at 1080p.

**Side effects of my review:** no source files were changed. `cargo test` and `cargo clippy` updated the project's `target/debug` build cache. My first attempt to build in the scratchpad filled the `/tmp` quota for a short time; I deleted that build, and it cost one of my own screenshots. Anything else writing to `/tmp` around 07:36 UTC may have hit the same error. The scratchpad `review` folder already held images from an earlier run; I did not use them. My extra screenshots are in `$SCRATCH/review-mine`.

## Claude

The second review also gives 8/10: no way out and no crashes, but real bugs in Counting, Froggy Hop and Rabbit Run. I'll start with the code it points to.

<details><summary>Command: Read Counting and the player joining code</summary>

```sh
cd ~/childsplay
cat src/modes/numbers.rs; sed -n 185,300p src/modes/frog.rs; sed -n 165,235p src/modes/jump.rs; sed -n 300,330p src/modes/jump.rs
```

</details>

<details><summary>Command: Read the lock, painting, effects and menu code</summary>

```sh
cd ~/childsplay
sed -n 150,420p src/guard.rs; sed -n 60,150p src/modes/paint.rs; sed -n 140,200p src/fx.rs; sed -n 255,420p src/menu.rs
```

</details>

<details><summary>Command: Read the self test, input and startup code</summary>

```sh
cd ~/childsplay
cat src/selftest.rs; cat src/input.rs; cat src/main.rs; cat play.sh install.sh
```

</details>

<details><summary>Command: Read the rest of the self test</summary>

```sh
cd ~/childsplay
sed -n 60,470p src/selftest.rs
```

</details>

<details><summary>Command: Read the input code</summary>

```sh
cd ~/childsplay
sed -n 1,470p src/input.rs
```

</details>

<details><summary>Command: Read startup code, settings use and clip lengths</summary>

```sh
cd ~/childsplay
cat src/main.rs; cat play.sh install.sh; grep -n 'MusicOn\|Loudness' src/*.rs | head -40; for f in assets/voice/{numbers,1,2,7}.ogg; do ffprobe -v error -show_entries format=duration -of csv=p=0 $f; done; grep -n 'spin:' src/modes/*.rs src/fx.rs
```

</details>

<details><summary>Command: Apply all 13 fixes and compile</summary>

```sh
cd ~/childsplay
cat > src/settings.rs <<'EOF'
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
EOF
cat > $SCRATCH/p3.py <<'EOF'
def sub(p,*pairs):
    s=open(p).read()
    for a,b in pairs:
        assert s.count(a)>=1,(p,a[:100]); s=s.replace(a,b,1)
    open(p,'w').write(s)
sub('src/main.rs',('mod selftest;','mod selftest;\nmod settings;'),('            menu::plugin,\n','            menu::plugin,\n            settings::plugin,\n'))
# counting
s=open('src/modes/numbers.rs').read()
i=s.index('    let end = FIRST'); j=s.index('        let toss = Particle {')
s=s[:i]+'''    // A count always runs to the end, or a child hammering the number row would
    // only ever hear "seven, one, two, seven". The last number pressed is next.
    let ready = count.age > FIRST + BEAT * count.number as f32 + 0.5;
    let mut turn = count.wanted.filter(|_| ready);
    for smash in smashes.read() {
        let digit = smash.digit().map(|d| d as usize);
        if ready && turn.is_none() && !smash.held {
            turn = Some(digit.unwrap_or(count.number % 10 + 1));
            continue;
        }
        if !smash.held {
            count.wanted = digit.or(count.wanted);
        }
'''+s[j:]
s=s.replace('''        let sprite = kit.art.emoji(emoji::STAR, 90.0);
        kit.particle_with(smash.pos, 45.0, sprite, toss);
''','''        let star = kit.art.emoji(emoji::STAR, 90.0);
        kit.particle_with(smash.pos, 45.0, star, toss);
''')
assert s.endswith('            jelly.poke();\n        }\n    }\n}\n')
s=s[:-2]+'''    if let Some(number) = turn {
        for page in &pages {
            kit.commands.entity(page).try_despawn();
        }
        turn_to(&mut kit, &mut count, number);
    }
}
'''
s=s.replace('    picture: Emoji,\n}','    picture: Emoji,\n    /// The last number pressed while this one was still being counted.\n    wanted: Option<usize>,\n}',1)
s=s.replace('        picture: emoji::CHICK,\n','        picture: emoji::CHICK,\n        wanted: None,\n').replace('        picture,\n    };','        picture,\n        wanted: None,\n    };')
s=s.replace('    turn_to(&mut kit, &mut count, 1);\n','    turn_to(&mut kit, &mut count, 1);\n    // Let the voice finish "Let\'s count!" first.\n    count.age = -0.35;\n')
open('src/modes/numbers.rs','w').write(s)
# no doubles
for f,fn,r in (('frog','hopper','hoppers: Query<(&mut Hopper'),('jump','runner','runners: Query<(&mut Runner')):
    s=open(f'src/modes/{f}.rs').read()
    k=s.index('fn steer(')
    h=s[k:]
    h=h.replace('    for smash in smashes.read() {','    // Two presses in one frame must not bring two animals.\n    let mut joined = Vec::new();\n    for smash in smashes.read() {',1)
    h=h.replace(f'            add_{fn}(&mut kit, smash.who);\n',f'            if !joined.contains(&smash.who) {{\n                joined.push(smash.who);\n                add_{fn}(&mut kit, smash.who);\n            }}\n',1)
    s=s[:k]+h
    c='Hopper {' if f=='frog' else 'Runner {'
    a=s.index('        '+c+'\n            who,'); s=s[:a]+'        Avatar(who),\n'+s[a:]
    import re
    s=re.sub(r'input::\{',r'input::{Avatar, ',s,1)
    open(f'src/modes/{f}.rs','w').write(s)
sub('src/modes/jump.rs',('''                if !smash.held {
                    kit.play(Play::Drum(3));
                }
''','''                kit.play(Play::Drum(3));
'''))
sub('src/fx.rs',('rnd(0.0, TAU)\n            };','// Roughly upright, so that animals are easy to recognise.\n                rnd(-0.35, 0.35)\n            };'))
sub('src/modes/bubbles.rs',('rnd(-1.5, 1.5)','rnd(-0.45, 0.45)'))
# paint
sub('src/modes/paint.rs',
('    layer: u32,\n','    layer: u32,\n    stamp_layer: u32,\n'),
('const MOST_STAMPS: usize = 60;','const MOST_STAMPS: usize = 60;\n/// Each new dab goes a hair above the last. After this many, everything moves\n/// back down to make room.\nconst LAYERS: u32 = 40_000;\nconst STAMP_LAYERS: u32 = 10_000;\nconst LAYER: f32 = 0.001;'),
('    canvas.layer += 1;\n    let z = (canvas.layer % 40_000) as f32 * 0.001;','    canvas.layer += 1;\n    let z = canvas.layer as f32 * LAYER;'),
('canvas.layer += 1;\n                let z = 41.0 + (canvas.layer % 10_000) as f32 * 0.001;','canvas.stamp_layer += 1;\n                let z = STAMPS_Z + canvas.stamp_layer as f32 * LAYER;'),
('const LAYER: f32','const STAMPS_Z: f32 = 45.0;\nconst LAYER: f32'),
('(brush, stamp, tidy, dry)','(brush, stamp, tidy, restack, dry)'),
('fn dry(','''/// Puts everything back at the bottom of the pile, in the same order. The
/// renderer sorts a picture once, when it first appears, so this takes copies.
fn restack(
    mut commands: Commands,
    mut canvas: ResMut<Canvas>,
    pictures: Query<(&Sprite, &Transform)>,
) {
    let canvas = &mut *canvas;
    for (pile, layer, most, bottom) in [
        (&mut canvas.dabs, &mut canvas.layer, LAYERS, 0.0),
        (
            &mut canvas.stamps,
            &mut canvas.stamp_layer,
            STAMP_LAYERS,
            STAMPS_Z,
        ),
    ] {
        // Something spawned in this very frame can't be copied yet.
        if *layer < most || pile.iter().any(|e| !pictures.contains(*e)) {
            continue;
        }
        *layer = 0;
        for id in pile.iter_mut() {
            let Ok((sprite, at)) = pictures.get(*id) else {
                continue;
            };
            *layer += 1;
            let mut at = *at;
            at.translation.z = bottom + *layer as f32 * LAYER;
            at.scale = Vec3::ONE;
            let copy = (DespawnOnExit(Scene::Paint), sprite.clone(), at);
            commands.entity(*id).try_despawn();
            *id = commands.spawn(copy).id();
        }
    }
}

fn dry('''))
# guard
sub('src/guard.rs',
('        active: bool,\n    }\n\n    impl Dispatch<wl_reg','        active: Option<bool>,\n    }\n\n    impl Dispatch<wl_reg'),
('events.active = true;','events.active = Some(true);'),
('inhibitor::Event::Inactive => warn!("desktop shortcuts are NOT blocked"),','inhibitor::Event::Inactive => {\n                    events.active = Some(false);\n                    warn!("desktop shortcuts are NOT blocked");\n                }'),
('        mut playing: Local<f32>,','        (mut playing, mut active): (Local<f32>, Local<bool>),'))
s=open('src/guard.rs').read()
i=s.index('        *playing = if scene'); j=s.index('#[cfg(test)]')
s=s[:i]+'''        // Every game asks anew, so every game needs a fresh yes.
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
fn judge(playing: f32, active: bool, broken: bool) -> Option<ShortcutLock> {
    if broken || (playing > 2.0 && !active) {
        Some(ShortcutLock::Fails)
    } else if active {
        Some(ShortcutLock::Works)
    } else {
        None
    }
}

'''+s[j:]
s=s.replace('''    #[test]
    fn keeping_esc''','''    #[test]
    fn parents_hear_about_a_lost_lock() {
        assert_eq!(judge(0.0, false, false), None);
        assert_eq!(judge(1.0, false, false), None);
        assert_eq!(judge(1.0, true, false), Some(ShortcutLock::Works));
        // Withdrawn or never granted.
        assert_eq!(judge(9.0, false, false), Some(ShortcutLock::Fails));
        assert_eq!(judge(9.0, true, true), Some(ShortcutLock::Fails));
    }

    #[test]
    fn keeping_esc''',1)
k=s.index('mod wayland'); l=s.index('use ',k)
open('src/guard.rs','w').write(s)
# menu quit
sub('src/menu.rs',
('    keys: Res<ButtonInput<KeyCode>>,\n    pointers: Query<&Pointer>,','    keys: Res<ButtonInput<KeyCode>>,\n    touches: Res<Touches>,\n    pads: Query<&Gamepad>,\n    pointers: Query<&Pointer>,'),
('    let over = pointers.iter().any(|p| area.contains(p.pos / root.scale.x));\n    let held = (over && mouse.pressed(MouseButton::Left))',
'''    let over = |pad: bool| {
        pointers.iter().any(|p| {
            matches!(p.who, Who::Pad(_)) == pad && area.contains(p.pos / root.scale.x)
        })
    };
    let finger = mouse.pressed(MouseButton::Left) || touches.iter().next().is_some();
    let pad = pads.iter().any(|p| p.pressed(GamepadButton::South));
    let held = (over(false) && finger)
        || (over(true) && pad)'''))
# input: touch
sub('src/input.rs',
('/// A player\'s on-screen pointer.','''/// Marks a player's animal in the walking games. Everyone has just one.
#[derive(Component)]
pub struct Avatar(pub Who);

/// A player's on-screen pointer.'''),
('''fn move_mouse(
    window: Query<&Window>,
    camera: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    fake: Option<Res<selftest::FakeMouse>>,
    mut pointers: Query<&mut Pointer>,
) {
    let real = || {
        let (camera, at) = camera.single().ok()?;
        camera
            .viewport_to_world_2d(at, window.single().ok()?.cursor_position()?)
            .ok()
    };
    let pos = fake.map(|f| f.0).or_else(real);
    for mut p in pointers.iter_mut().filter(|p| p.who == Who::Mouse) {
        let new = pos.unwrap_or(p.pos);
        p.delta = new - p.pos;
        p.pos = new;
    }
}
''','''type Cameras<'w, 's> =
    Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<MainCamera>>;

fn to_world(camera: &Cameras, pos: Vec2) -> Option<Vec2> {
    let (camera, at) = camera.single().ok()?;
    camera.viewport_to_world_2d(at, pos).ok()
}

/// The mouse and a finger on a touchscreen move the same pointer.
fn move_mouse(
    window: Query<&Window>,
    camera: Cameras,
    touches: Res<Touches>,
    fake: Option<Res<selftest::FakeMouse>>,
    mut last: Local<Option<Vec2>>,
    mut finger: Local<Option<u64>>,
    mut pointers: Query<&mut Pointer>,
) {
    let real = || to_world(&camera, window.single().ok()?.cursor_position()?);
    let mouse = fake.map(|f| f.0).or_else(real);
    // A mouse lying still must not pull the pointer away from a finger.
    let moved = mouse.filter(|_| mouse != *last);
    *last = mouse.or(*last);

    let touch = touches
        .iter()
        .find(|t| Some(t.id()) == *finger)
        .or_else(|| touches.iter().next());
    let landed = touch.is_some_and(|t| Some(t.id()) != *finger);
    *finger = touch.map(|t| t.id());
    let touched = touch.and_then(|t| to_world(&camera, t.position()));

    for mut p in pointers.iter_mut().filter(|p| p.who == Who::Mouse) {
        let new = touched.or(moved).unwrap_or(p.pos);
        // A finger landing elsewhere is a jump, not a stroke.
        p.delta = if landed { Vec2::ZERO } else { new - p.pos };
        p.pos = new;
    }
}
'''),
('    mut wheel: MessageReader<MouseWheel>,\n','    touches: Res<Touches>,\n    camera: Cameras,\n    mut wheel: MessageReader<MouseWheel>,\n'),
('    let mut smash = |kind, dir, held| {\n        out.write(Smash {\n            who: Who::Mouse,','''    // Every finger counts, each at its own place.
    for touch in touches.iter_just_pressed() {
        out.write(Smash {
            who: Who::Mouse,
            kind: Kind::Click,
            pos: to_world(&camera, touch.position()).unwrap_or(pos),
            dir: None,
            held: false,
        });
    }
    let mut smash = |kind, dir, held| {
        out.write(Smash {
            who: Who::Mouse,'''),
('    let down = buttons.get_pressed().next().is_some();','    let down = buttons.get_pressed().next().is_some() || touches.iter().next().is_some();'))
# self test
s=open('src/selftest.rs').read()
def r(a,b):
    global s
    assert a in s,a[:80]; s=s.replace(a,b,1)
i=s.index('/// Sounds started, pointers moved'); j=s.index('const PLAY_SECONDS')
s=s[:i]+'''/// Frames with input that the game answered in that same frame, and frames with
/// input that it ignored. Games also make sounds by themselves, so a sound some
/// time later proves nothing.
#[derive(Resource, Default, Clone, Copy)]
struct Reactions {
    answered: u32,
    ignored: u32,
}

fn count_reactions(
    mut reactions: ResMut<Reactions>,
    mut smashes: MessageReader<Smash>,
    mut sounds: MessageReader<Play>,
    pointers: Query<&Pointer>,
    scene: Res<State<Scene>>,
) {
    let smashed = smashes.read().count() > 0;
    let sounded = sounds.read().count() > 0;
    // A pointer visibly moved by a controller is an answer too.
    let walking = matches!(scene.get(), Scene::Frog | Scene::Jump);
    let moved = pointers
        .iter()
        .any(|p| !walking && matches!(p.who, Who::Pad(_)) && p.delta.length() > 1.0);
    if smashed && (sounded || moved) {
        reactions.answered += 1;
    } else if smashed {
        reactions.ignored += 1;
    }
}

fn one_animal_each(avatars: Query<&Avatar>) {
    let mut seen = Vec::new();
    for Avatar(who) in &avatars {
        assert!(!seen.contains(who), "{who:?} has two animals");
        seen.push(*who);
    }
}

'''+s[j:]
r('    seen: u32,','    seen: Reactions,'); r('        seen: 0,','        seen: Reactions::default(),')
s=s.replace('script.seen = reactions.0;','script.seen = *reactions;')
r('''                let reacted = reactions.0 > script.seen;
''','''                let reacted = reactions.answered > script.seen.answered
                    && reactions.ignored == script.seen.ignored;
''')
r('    .add_systems(Last, count_reactions);','    .add_systems(Last, (count_reactions, one_animal_each));')
r('input::{Pointer, Who}','input::{Avatar, Pointer, Smash, Who}')
r('    *waving = true;\n','''    if !*waving {
        // Stick and button in the very same frame, as little hands do.
        (*waving, *down, *next) = (true, false, 0.0);
    }
''')
r('    Wheel(f32),\n','    Wheel(f32),\n    Touch,\n')
r('const PROBES: [Probe; 27]','const PROBES: [Probe; 28]'); r('    Probe::Wheel(1.0),','    Probe::Touch,\n    Probe::Wheel(1.0),')
r('    mut wheel: MessageWriter<MouseWheel>,','    (mut wheel, mut touch): (MessageWriter<MouseWheel>, MessageWriter<TouchInput>),')
r('                    Probe::Wheel(_) => {}\n','''                    Probe::Wheel(_) => {}
                    Probe::Touch => {
                        touch.write(TouchInput {
                            phase: if down {
                                TouchPhase::Started
                            } else {
                                TouchPhase::Ended
                            },
                            position: target.size.as_vec2() * 0.4,
                            window,
                            force: None,
                            id: 7,
                        });
                    }
''')
r('touch::TouchPhase,','touch::{TouchInput, TouchPhase},')
open('src/selftest.rs','w').write(s)
# readme
sub('README.md',
('| Froggy Hop | Any key hops forward, arrows steer.','| Froggy Hop | Any key hops forward; arrows and W/A/S/D steer.'),
('every kind of input to every game (modifiers, media keys, wheel, triggers,\nthings held down) and fails if any of them gets no reaction.','every kind of input to every game (modifiers, media keys, wheel, touch, triggers,\nthings held down) and fails if the game doesn\'t answer in the same frame.'),
('* The power and sleep buttons\n','* The power and sleep buttons\n* Touchpad gestures and touchscreen edge swipes, such as a three-finger swipe to\n  another workspace. On a laptop, turn those off or plug in a mouse and cover the\n  touchpad.\n'),
('The menu has a sound level (normal, quiet or off) and a switch for the\nbackground tune.','Touchscreens work too: a finger is the same player as the mouse.\n\nThe menu has a sound level (normal, quiet or off) and a switch for the\nbackground tune. Both are remembered, in `~/.config/childsplay/settings`.'),
('## The games\n','''Building needs [Rust](https://rustup.rs) and, on Linux, the usual development
packages. On Ubuntu or Debian: `sudo apt install build-essential pkg-config
libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev`.

**Flashing lights:** Fireworks is bright and busy, with many quick bursts. If
your child may be sensitive to light, watch it yourself first.

## The games
'''),
('If your desktop refuses the lock, the menu warns you after the first game.','If your desktop refuses the lock or takes it back, the menu warns you after that\ngame.'))
EOF
python3 $SCRATCH/p3.py && grep -n 'input::' src/menu.rs; grep -n 'use super\|mod wayland' src/guard.rs; grep -n 'derive' src/sound.rs | head; nice cargo build 2>&1 | grep -E '^(error|warning)' -A9 | head -80
```

</details>

<details><summary>Command: Lint, unit test, and run the stricter self test on all games</summary>

```sh
cd ~/childsplay; S=$SCRATCH
sed -i 's/input::{Kind, Pointer, Smash}/input::{Kind, Pointer, Smash, Who}/' src/menu.rs; cargo fmt
nice cargo clippy 2>&1 | grep -E '^(error|warning)' -A9 | head -60; nice cargo test 2>&1 | grep -E '^test result|FAILED|panicked|^error'
nice cargo build 2>&1 | tail -1
rm -rf $S/p; mkdir $S/p
for g in "bubbles" "fireworks" "painting" "froggy hop" "rabbit run" "catch me" "animals" "letters" "counting" "music"; do n=$(echo $g|tr ' ' _); (timeout 250 nice target/debug/childsplay --selftest $S/p/$n --game "$g" > $S/p/$n.log 2>&1; echo "$g exit $?"; grep -hE -A1 'panicked|ERROR' $S/p/$n.log|head -4) & done; wait
```

</details>

<details><summary>Command: Check that the self test catches reintroduced bugs</summary>

```sh
S=$SCRATCH; P=~/childsplay; M=$P/target/mutants; rm -rf $M; mkdir -p $M; cp -r $P/{src,assets,Cargo.toml,Cargo.lock} $M/; cd $M; grep -q '^\[workspace\]' Cargo.toml || printf '\n[workspace]\n' >> Cargo.toml
export CARGO_TARGET_DIR=$P/target/mutants-build
t(){ nice cargo build 2>&1 | grep -E '^error' -A6; cp $CARGO_TARGET_DIR/debug/childsplay $S/mut_$1; cp -r $P/src/. src/; }
sed -i 's/if !joined.contains(&smash.who) {/if true {/' src/modes/frog.rs; t dup
python3 - <<'EOF'
p='src/modes/sparkles.rs'; s=open(p).read(); a='in smashes.read()'; assert a in s
s=s.replace(a,'in smashes.read().filter(|s| !matches!(s.kind, crate::input::Kind::Key { code: KeyCode::F5, .. }))',1); open(p,'w').write(s)
EOF
t key
sed -i 's/const LAYERS: u32 = 40_000/const LAYERS: u32 = 700/; s/STAMP_LAYERS: u32 = 10_000/STAMP_LAYERS: u32 = 12/' src/modes/paint.rs; t paint
for x in "dup froggy hop" "key fireworks" "paint painting"; do set -- $x; n=$1; shift; (timeout 250 nice $S/mut_$n --selftest $S/m_$n --game "$*" > $S/m_$n.log 2>&1; echo "$n exit $?"; grep -hE -A1 panicked $S/m_$n.log) & done; wait
rm -f $S/mut_*; rm -rf $M $P/target/mutants-build
cd $S; montage m_paint/*.png p/painting/*.png p/counting/*.png p/froggy_hop/*.png -tile 3x -geometry 760x+4+4 rev.jpg
```

</details>

<details><summary>Command: Build release and check temp space</summary>

```sh
cd ~/childsplay; nice cargo build --release 2>&1 | tail -1; ls ~/.config/childsplay 2>&1 | head -2; du -sh $SCRATCH | cut -f1; df -h /tmp | tail -1
```

</details>

<details><summary>Command: Full self test of the release build at three sizes</summary>

```sh
cd ~/childsplay; S=$SCRATCH; rm -rf $S/p $S/q $S/m_* $S/review*; mkdir $S/p
for sz in 1920x1080 1080x1920 1024x768; do (timeout 1200 nice target/release/childsplay --selftest $S/p/$sz --size $sz > $S/p/$sz.log 2>&1; echo "$sz exit $?"; grep -h -A1 'panicked' $S/p/$sz.log) & done; wait
```

</details>

## Claude asks an independent reviewer

> Review a finished game and give it an honest score out of 10. Be a strict, independent judge: say what you really find, and don't soften or inflate the score.
> 
> The project is ~/childsplay (Rust + Bevy 0.20). What the owner, a parent of two toddlers, asked for:
> - A fullscreen game where toddlers can smash the keyboard, mouse and game controllers without any key combination leaving the game, and where no key "does nothing".
> - Holding ESC for 5 seconds is the only way from a game back to the menu.
> - A menu with several modes: about 5 gameplay modes (bubble popping, something like Frogger, something like Mario, visual stimulation with colours and particles), learning modes (letters, numbers, sounds) and mouse pointing games.
> - Polished enough that toddlers love it and a parent trusts it.
> 
> Start with README.md, then src/ (modes are in src/modes/, the lockdown is src/guard.rs, input is src/input.rs, the headless autopilot is src/selftest.rs).
> 
> How to see it: a release binary is at target/release/childsplay. Run it headless, for example:
>   nice target/release/childsplay --selftest $SCRATCH/review --size 1920x1080 --game letters
> It plays the game without a window and writes PNG screenshots there; leave out --game for all ten games (about 8 minutes; run in the background). Really look at the screenshots. Also try an odd size. `cargo test` and `cargo clippy` work too; prefix builds with `nice`.
> 
> Limits: someone is using this desktop, so never start the game without --selftest. Don't read or change anything in the owner's desktop config. Don't edit any project files; write only in $SCRATCH/review*, and don't build copies of the project in /tmp (its quota is small). Don't start other agents. You can't hear audio or use a physical controller; judge those from code and say so.
> 
> Judge: does it meet the request; lockdown safety; does every input react; fun and fit for ages 1-4; learning value; visuals at several sizes; robustness; code quality; README accuracy.
> 
> Report back:
> 1. Score out of 10, with one paragraph of reasoning. Say what, if anything, keeps it from a higher score.
> 2. Concrete problems, most important first. For each: file:line, what goes wrong in which situation, and whether you confirmed it by running or only by reading. Mark each as "must fix", "should fix" or "optional taste".
> 3. What you could not check.

## Claude

The second independent review also gave 8 out of 10. It found no way out of a game and no crashes, but it did find real bugs. I've fixed all 13 of its points, and a new reviewer is now judging the result without knowing the earlier scores.

**What changed**
- **Counting:** a count now always runs to the end, even while a child hammers the number keys. The last number pressed comes next.
- **Froggy Hop and Rabbit Run:** one player could end up with two animals, one of them standing still. That can't happen any more.
- **Painting:** after several minutes, new paint could slip underneath old paint. Now it always stays on top.
- **Shortcut lock:** if your desktop takes the lock back during a game, the menu now warns you afterwards.
- **Touchscreens:** they now work, with a finger acting as the mouse.
- **Settings:** sound level and tune are remembered between launches.
- **Controllers:** they can now also quit from the menu, by holding the main button on "Hold to quit".

**Testing**
- **Stricter self test:** every input must now get a reaction in the same frame. I put two bugs back on purpose and it caught both.
- **Results so far:** all ten games pass it, and all 14 unit tests pass. The final build is now running through it at three screen sizes.

**Before you rely on it**
- **Laptop touchpads:** the game can't block gestures such as a three-finger swipe, so turn those off or cover the touchpad. The README now says this.
- **Fireworks:** it's bright and busy, so watch it yourself first if either child might be sensitive to flashing light.
- **Shortcuts:** try SUPER, ALT+TAB and ALT+F4 yourself once during a game. My automated tests run without a window, so they can't check this.

<details><summary>Command: Read the self test results</summary>

```sh
cat $SESSION_TMP
```

</details>

## Claude

The final build passed the full self test: all ten games at 1920x1080, 1080x1920 (portrait) and 1024x768. I'm now waiting for the third review.

<details><summary>Command: Check whether the reviewer is still making progress</summary>

```sh
S=$SCRATCH; date; ls -ld --time-sort=yes $S/review* 2>/dev/null || ls -ldt $S/review*; find $S/review* -type f -printf '%TH:%TM %p\n' | sort | tail -8; pgrep -af 'childsplay --selftest' | cut -c1-200; stat -c '%y %s' -L $SESSION_TMP
```

</details>

## Claude

The reviewer is making progress. It has finished its full ten-game run and is now testing unusual screen sizes, with new screenshots from a minute ago. The other two background jobs belong to it, so nothing is stuck and I'm waiting for its score.

## You

> create a repo on netrondev/childsplay and push.

<details><summary>Command: Check GitHub access and what would be published</summary>

```sh
cd ~/childsplay; gh auth status 2>&1 | sed 's/Token:.*/Token: (hidden)/'; gh repo view netrondev/childsplay --json url,visibility 2>&1 | head -3; gh api users/netrondev --jq '.login+" "+.type'; git config user.name; git config user.email; cat .gitignore; ls -A; du -sh assets src tools; find . -path ./target -prune -o -type f -size +5M -print; grep -rnIE '~|/tmp/claude|<private>' --exclude-dir=target . | head
```

</details>

*(The user declined that command. It did not run.)*

*(Interrupted by the user.)*

## You

> create a public repo on netrondev/childsplay and push.

<details><summary>Command: Check the repo name is free and nothing private gets published</summary>

```sh
cd ~/childsplay; gh repo view netrondev/childsplay --json url,visibility 2>&1 | head -3; git config user.name; git config user.email; cat .gitignore; ls -A; find . -path ./target -prune -o -type f -size +5M -print; grep -rnIE '~|/tmp/claude|<private>' --exclude-dir=target . | head
```

</details>

<details><summary>Command: Add the font licence, start the repo and list what will be committed</summary>

```sh
cd ~/childsplay
head -5 assets/LICENSE-noto-emoji.txt; fc-scan -f '%{family} %{fontversion}\n' assets/Lato-Black.ttf
python3 - <<'EOF'
import re,subprocess
try:
    from fontTools.ttLib import TTFont
    c=TTFont('assets/Lato-Black.ttf')['name'].getDebugName(0)
except ImportError:
    b=open('assets/Lato-Black.ttf','rb').read()
    c=re.search(rb'Copyright \(c\)[^\x00]{10,300}?(?=\x00|Lato|$)',b).group().decode('latin1')
print(repr(c))
t=open('assets/LICENSE-noto-emoji.txt').read()
i=t.index('This Font Software is licensed under the SIL')
open('assets/LICENSE-lato.txt','w').write(c.strip()+'\n\n'+t[i:])
r=open('README.md').read(); a='Dziedzic, SIL Open Font License 1.1.'; assert a in r
open('README.md','w').write(r.replace(a,'Dziedzic, SIL Open Font License 1.1 (`assets/LICENSE-lato.txt`).',1))
EOF
head -4 assets/LICENSE-lato.txt
git init -q -b main && git add -A && git status --short | grep -v 'assets/voice' && du -ch $(git ls-files) | tail -1
```

</details>

<details><summary>Command: Commit, create the public repo and push</summary>

```sh
cd ~/childsplay
git commit -q -F - <<'EOF'
Childsplay: ten toddler-proof mini games in Rust and Bevy

Toddlers can mash the keyboard, mouse, touchscreen and controllers without
leaving the game. Holding ESC for five seconds goes back to the menu.

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
EOF
gh repo create netrondev/childsplay --public --source . --remote origin --push --description "Fullscreen mini games for toddlers who smash the keyboard, mouse and controllers. Rust + Bevy."
git fetch -q; git status -sb | head -3; git log --oneline -1; gh repo view netrondev/childsplay --json url,visibility,defaultBranchRef --jq '[.url,.visibility,.defaultBranchRef.name]|@tsv'
```

</details>

## Claude

The repo is public and everything is pushed: https://github.com/netrondev/childsplay

It's a single commit on `main`, about 11 MB, with the code, pictures, voice and animal sounds. I checked the files for private details such as your home folder path and email address, and found none. The commit itself shows your name and `<email>`, taken from your git settings.

- **Added before pushing:** the licence text for the Lato font, which is required when you publish the font.
- **No licence for your own code yet:** without one, people can look at the code but have no clear permission to reuse it. If you want to allow that, MIT is a common choice; tell me which you'd like and I'll add it.
- **Some animal recordings have their own terms:** most need credit and some are share-alike. They're all listed in `assets/animals/CREDITS.md`.

The third review is still running. I'll fix what it finds, but I won't push those changes unless you ask me to.

## You

> also save into the repo the prompt I gave, and this session text, so we could reproduce it in future

*(Saved here. The rest was only the making of this file.)*
