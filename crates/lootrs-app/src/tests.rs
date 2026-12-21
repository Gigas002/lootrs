use std::{collections::HashMap, ffi::OsString, path::Path};

use super::*;
use crate::settings::Overrides;

fn settings() -> Settings {
    let vars: HashMap<&str, OsString> = HashMap::from([("HOME", "/nonexistent-home".into())]);
    Settings::resolve(Overrides::default(), move |key| vars.get(key).cloned()).unwrap()
}

#[test]
fn busy_prefix_exit_code() {
    let busy = AppError::Prefix(PrefixError::Busy {
        prefix: "/p".into(),
    });

    assert_eq!(busy.exit_code(), 4);
}

#[test]
fn process_state_exit_codes() {
    assert_eq!(AppError::NotRunning("g".into()).exit_code(), 3);
    assert_eq!(AppError::AlreadyRunning("g".into()).exit_code(), 4);
}

#[test]
fn validation_errors_exit_with_usage_code() {
    assert_eq!(AppError::UnknownGame("x".into()).exit_code(), 2);
    assert_eq!(AppError::CheckFailed("1 error".into()).exit_code(), 2);
}

#[test]
fn validation_context_from_settings() {
    let mut settings = settings();
    settings.anticheat.eac = Some("/eac".into());

    let ctx = validation_context(&settings);

    assert_eq!(ctx.home, Path::new("/nonexistent-home"));
    assert!(!ctx.battleye_runtime);
    assert!(ctx.eac_runtime);
}

#[test]
fn broken_pipe_is_recognized() {
    let pipe = AppError::Output(io::Error::from(io::ErrorKind::BrokenPipe));
    let other = AppError::Output(io::Error::from(io::ErrorKind::PermissionDenied));

    assert!(pipe.is_broken_pipe());
    assert!(!other.is_broken_pipe());
    assert!(!AppError::Cancelled.is_broken_pipe());
}
