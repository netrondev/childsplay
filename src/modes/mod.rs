//! The games. Each one is a plugin that owns a [`Scene`](crate::Scene).

mod animals;
mod bubbles;
mod build;
mod call;
mod catch;
mod coding;
mod computer;
mod frog;
mod jump;
mod letters;
mod messages;
mod music;
mod numbers;
mod paint;
mod sparkles;
mod work;

use crate::emoji::{self, Emoji};
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_plugins((
        animals::plugin,
        bubbles::plugin,
        build::plugin,
        call::plugin,
        catch::plugin,
        coding::plugin,
        computer::plugin,
        frog::plugin,
        jump::plugin,
        letters::plugin,
        messages::plugin,
        music::plugin,
        numbers::plugin,
        paint::plugin,
        sparkles::plugin,
    ))
    .add_plugins(work::plugin);
}

/// Animals that can introduce themselves, with the clip that says hello.
const ANIMALS: [(Emoji, &str); 28] = [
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
    (emoji::CROCODILE, "crocodile"),
    (emoji::BUTTERFLY, "butterfly"),
    (emoji::BEE, "bee"),
    (emoji::LADYBUG, "ladybug"),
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
