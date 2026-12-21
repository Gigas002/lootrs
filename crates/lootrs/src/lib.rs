//! lootrs binary internals, exposed as a library for integration tests.

pub mod app;
pub mod cli;
pub mod config;
pub mod logger;
#[cfg(feature = "tui")]
pub mod screens;
pub mod settings;
#[cfg(all(test, feature = "tui"))]
pub mod testing;
#[cfg(feature = "tui")]
pub mod ui;
pub mod utils;
#[cfg(feature = "tui")]
pub mod widgets;
