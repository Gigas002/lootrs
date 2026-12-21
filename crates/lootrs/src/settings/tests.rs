use std::{collections::HashMap, ffi::OsString, path::Path};

use super::*;

/// Environment with `HOME` and XDG dirs inside `root`.
fn env(root: &Path) -> impl Fn(&str) -> Option<OsString> + use<> {
    let vars: HashMap<&str, OsString> = HashMap::from([
        ("HOME", root.join("home").into()),
        ("XDG_CONFIG_HOME", root.join("config").into()),
        ("XDG_RUNTIME_DIR", root.join("run").into()),
    ]);
    move |key| vars.get(key).cloned()
}

fn list_action() -> CliOverrides {
    CliOverrides {
        action: Action::List { json: false },
        ..CliOverrides::default()
    }
}

fn tui_action() -> CliOverrides {
    CliOverrides {
        action: Action::Tui,
        ..CliOverrides::default()
    }
}

#[test]
fn stderr_logging_only_outside_tui() {
    let root = tempfile::tempdir().unwrap();

    let (tui, _) = tui_action().resolve(env(root.path())).unwrap();
    let (cli, action) = list_action().resolve(env(root.path())).unwrap();

    assert!(!tui.logging.stderr);
    assert!(cli.logging.stderr);
    assert_eq!(action, Action::List { json: false });
}

#[test]
fn execute_paths_become_absolute_bare_names_stay() {
    let root = tempfile::tempdir().unwrap();
    let execute = |target: &str| CliOverrides {
        action: Action::Execute {
            profile: "p".into(),
            target: target.into(),
            mode: LaunchMode::Detach,
            debug: false,
            args: Vec::new(),
        },
        ..CliOverrides::default()
    };
    let target = |cli: CliOverrides| match cli.resolve(env(root.path())).unwrap().1 {
        Action::Execute { target, .. } => target,
        _ => unreachable!(),
    };

    assert_eq!(target(execute("winecfg")), Path::new("winecfg"));
    assert_eq!(
        target(execute("dl/setup.exe")),
        std::env::current_dir().unwrap().join("dl/setup.exe")
    );
}

#[test]
fn supervisor_does_not_log_to_stderr() {
    let root = tempfile::tempdir().unwrap();
    let run = |mode| CliOverrides {
        action: Action::Run {
            game: "g".into(),
            mode,
            debug: false,
            args: Vec::new(),
        },
        ..CliOverrides::default()
    };

    let (supervised, _) = run(LaunchMode::Supervised)
        .resolve(env(root.path()))
        .unwrap();
    let (detached, _) = run(LaunchMode::Detach).resolve(env(root.path())).unwrap();

    assert!(!supervised.logging.stderr);
    assert!(detached.logging.stderr);
}
