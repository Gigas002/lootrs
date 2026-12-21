use std::{collections::HashMap, ffi::OsString};

use lootrs_app::settings::Overrides;

use super::*;

fn settings() -> Settings {
    let vars: HashMap<&str, OsString> = HashMap::from([("HOME", "/nonexistent-home".into())]);
    Settings::resolve(Overrides::default(), move |key| vars.get(key).cloned()).unwrap()
}

#[test]
fn logs_without_runs() {
    let action = Action::Logs {
        game: "wow".into(),
        path_only: true,
    };
    let err = run(&settings(), &action).unwrap_err();

    assert_eq!(err.exit_code(), 1);
    assert_eq!(err.to_string(), "no run logs for `wow` yet");
}

#[cfg(not(feature = "tui"))]
#[test]
fn tui_needs_the_feature() {
    let err = run(&settings(), &Action::Tui).unwrap_err();

    assert_eq!(err.exit_code(), 2);
    assert!(err.to_string().contains("built without the `tui` feature"));
}
