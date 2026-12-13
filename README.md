# Childsplay

[![The menu and ten of the games being played](docs/childsplay.gif)](https://youtu.be/vt0j_F0cGHo)

[Watch the video with sound on YouTube](https://youtu.be/vt0j_F0cGHo)

A fullscreen game for toddlers who want to smash the keyboard, wave the mouse
and mash controllers. Every key, click and button does something nice, nothing
can be lost, and they can't get out by accident.

## Download

* [Windows](https://github.com/netrondev/childsplay/releases/latest/download/childsplay-x86_64-windows.zip):
  unzip it and start `childsplay.exe`. Windows may warn about an unknown app the
  first time, because the program isn't signed.
* [Linux](https://github.com/netrondev/childsplay/releases/latest/download/childsplay-x86_64-linux.tar.gz):
  unpack it and start `childsplay`. Made for Ubuntu 22.04 or newer, and other
  systems from 2022 on.

Or build it yourself:

    ./play.sh                     # build and play
    ./play.sh --game "froggy hop" # go straight into one game
    ./install.sh                  # add it to your app launcher

**To leave a game, hold ESC for 5 seconds.** Five dots at the top count along.
In the menu, hold the "Hold to quit" button to close the game.

Building needs [Rust](https://rustup.rs) and, on Linux, the usual development
packages. On Ubuntu or Debian: `sudo apt install build-essential pkg-config
libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev`.

**Flashing lights:** Fireworks is bright and busy, with many quick bursts. If
your child may be sensitive to light, watch it yourself first.

## The games

| Game | What happens |
| --- | --- |
| Bubbles | Touch a bubble with the pointer to pop it. Keys pop the bubble nearest their place on the keyboard. |
| Fireworks | Every key launches a rocket, and the mouse paints glowing trails. |
| Painting | Moving the mouse paints, no button needed. Clicks splat, keys stamp pictures, the wheel changes the brush. |
| Froggy Hop | Any key hops forward; arrows and W/A/S/D steer. Cars honk and bounce you back a step; nobody gets hurt. |
| Rabbit Run | The world rolls by. Any key jumps, and jumps again in mid-air, up to three jumps in a row. Collect treats, bounce on mushrooms. |
| Catch Me | Pointing practice: reach an animal and it says hello. Keys call the nearest animal over. Eight friends make a party. |
| Animals | Fifteen animals with real recordings. Each key belongs to the animal at its place on the keyboard. |
| Letters | Press a letter to see it, hear it and meet something that starts with it. |
| Counting | Press a number and that many animals or treats arrive, counted out loud. |
| Music | A rainbow xylophone. All the notes fit together, whatever gets mashed. |

### Just like the grown-ups

For children who would rather have *your* computer. These look and sound like real
programs, with an arrow pointer and clicking keys, but nothing in them can go wrong
and nothing in them is real: they don't go online or touch your files.

| Game | What happens |
| --- | --- |
| Computer | A desktop. Type any password to log in, then open, drag and close windows: photos, music, notes, a calculator, files, a chart, a terminal and settings. |
| Coding | A code editor with a terminal. Every key types real-looking code, and each finished line does what it says in the preview. Then the program builds and runs. |
| Video Call | A meeting with animals. Keys let them talk, and the microphone, camera, hand, reactions, screen sharing and leave buttons all work. |
| Messages | A chat app. Friends answer with something that starts with the last letter that was typed. |
| Build 3D | A 3D drawing program. Keys put blocks in place until there is a house, a rocket or one of ten other things. Drag to turn it, pick colours to paint it. |

The keyboard, the mouse and each controller are separate players, so two
children can share one computer without sharing one frog. The mouse gets its own
animal in Froggy Hop and Rabbit Run with its first click, and a controller joins
when a button is pressed or a stick is pushed.

Touchscreens work too: a finger is the same player as the mouse.

The menu has a sound level (normal, quiet or off) and a switch for the
background tune. Both are remembered, in `~/.config/childsplay/settings`. Volume
keys don't work during a game, because they belong to the desktop shortcuts that
are blocked.

## What is blocked, and what can't be

During a game, on Wayland, the desktop is asked to pass its shortcuts to the
game (SUPER, ALT+TAB, ALT+F4 and so on). Your normal shortcuts come back in the
menu, and also if the game ever crashes. The mouse is kept inside the window and
the screen won't go to sleep.

**On Windows, shortcuts are not blocked.** The Windows key, ALT+TAB and
CTRL+ALT+DEL still work during a game, so a toddler can end up on the desktop.
Pressing SHIFT five times can also open the Sticky Keys question; you can switch
that off in Windows' accessibility settings.

ALT+F4 never closes the game, on any system, not even in the menu.

No app can block these, so keep them in mind:

* CTRL+ALT+F1 to F12 (switches to a text console; CTRL+ALT+F1 or F2 usually goes back)
* The power and sleep buttons
* Touchpad gestures and touchscreen edge swipes, such as a three-finger swipe to
  another workspace. On a laptop, turn those off or plug in a mouse and cover the
  touchpad.
* On X11, desktop shortcuts are not blocked. Use Wayland.

If your desktop refuses the lock or takes it back, the menu warns you after that
game. The
log prints `desktop shortcuts are blocked` when it is active. Some
desktops, such as GNOME, ask for permission the first time. On Hyprland, binds
with the `p` flag (`bindp`) deliberately ignore this lock.

## For developers

    cargo test                                  # unit tests
    cargo run -- --selftest shots               # plays every game without a window
    cargo run -- --selftest shots --size 1024x768 --game letters
    cargo run -- --selftest shots --game coding --seconds 60 --player keys
    cargo run -- --windowed

The self test mashes keys, mouse and two pretend controllers, takes screenshots,
and checks that mashing or a short ESC hold never leaves a game. It also sends
every kind of input to every game (modifiers, media keys, wheel, touch, triggers,
things held down) and fails if the game doesn't answer in the same frame.

With `--seconds` it only plays, for that long, and takes twelve screenshots. `--player`
(`keys`, `mouse` or `pads`) shows what a child with just that one gets to see.

Pushing a tag such as `v0.1.0` builds the Linux and Windows downloads and publishes
them (`.github/workflows/release.yml`). `tools/release/build.sh linux` (or `windows`)
does the same build on your own computer, and installs nothing.

`tools/` holds the scripts that made the pictures, the voice and the animal
recordings. You only need
them to add more.

The prompts that made this game are in [docs/PROMPTS.md](docs/PROMPTS.md), and the whole
session is in [docs/SESSION.md](docs/SESSION.md).

## Credits

Pictures: [Noto Emoji](https://github.com/googlefonts/noto-emoji) by Google, SIL
Open Font License 1.1 (`assets/LICENSE-noto-emoji.txt`). Font: Lato by Łukasz
Dziedzic, SIL Open Font License 1.1 (`assets/LICENSE-lato.txt`), and JetBrains Mono, SIL Open Font
License 1.1 (`assets/LICENSE-jetbrains-mono.txt`). Voice: made with Piper, using a model
trained on the public-domain LJ Speech recordings. Animal recordings: see
`assets/animals/CREDITS.md`. Made with Bevy.

## Licence

The code is licensed under either the [MIT licence](LICENSE-MIT) or the
[Apache License 2.0](LICENSE-APACHE), whichever you prefer. The pictures, the font
and the animal recordings in `assets/` keep their own licences, listed under Credits.
