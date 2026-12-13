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
