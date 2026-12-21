//! lootrs-tui binary internals, exposed as a library for tests.

pub mod app;
pub mod cli;
pub mod logger;
pub mod screens;
#[cfg(test)]
pub mod testing;
pub mod ui;
pub mod widgets;
