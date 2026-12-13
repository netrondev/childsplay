#!/bin/sh
# Builds the game if needed and starts it. Options are passed on, for example:
#   ./play.sh --game letters
cd "$(dirname "$0")" && exec cargo run --release --quiet -- "$@"
