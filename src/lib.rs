//! Core of the Snow Fix installer: reads the player's own game archives,
//! applies the snow patches and writes the result as a mod package.

pub mod game;
pub mod hashfs;
pub mod package;
pub mod patch;
pub mod payload;
pub mod services;
