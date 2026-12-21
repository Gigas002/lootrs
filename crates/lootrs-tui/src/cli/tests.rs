use clap::{CommandFactory, Parser, error::ErrorKind};

use super::*;

fn parse(args: &[&str]) -> Overrides {
    Cli::try_parse_from(std::iter::once("lootrs-tui").chain(args.iter().copied()))
        .unwrap()
        .into()
}

fn parse_err(args: &[&str]) -> ErrorKind {
    Cli::try_parse_from(std::iter::once("lootrs-tui").chain(args.iter().copied()))
        .unwrap_err()
        .kind()
}

#[test]
fn cli_definition_is_valid() {
    Cli::command().debug_assert();
}

#[test]
fn no_arguments_open_the_tui_without_stderr_logging() {
    assert_eq!(parse(&[]), Overrides::default());
    assert!(!parse(&["-v"]).stderr);
}

#[test]
fn global_flags() {
    let cli = parse(&["--config-dir", "/c", "--log-dir", "/l"]);

    assert_eq!(cli.config_dir, Some("/c".into()));
    assert_eq!(cli.log_dir, Some("/l".into()));
}

#[test]
fn verbosity_flags() {
    assert_eq!(parse(&["-v"]).log_level, Some(LogLevel::Debug));
    assert_eq!(parse(&["-vv"]).log_level, Some(LogLevel::Trace));
    assert_eq!(parse(&["-q"]).log_level, Some(LogLevel::Error));
    assert_eq!(
        parse(&["--log-level", "warn"]).log_level,
        Some(LogLevel::Warn)
    );
    assert_eq!(parse_err(&["-v", "-q"]), ErrorKind::ArgumentConflict);
    assert_eq!(
        parse_err(&["--log-level", "info", "-v"]),
        ErrorKind::ArgumentConflict
    );
}

#[test]
fn subcommands_are_the_cli_s() {
    assert_eq!(parse_err(&["run", "wow"]), ErrorKind::UnknownArgument);
}
