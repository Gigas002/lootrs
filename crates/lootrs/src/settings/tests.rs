use std::{collections::HashMap, ffi::OsString, path::Path};

use lootrs_app::settings::SupervisorProgram;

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

fn overrides(action: Action) -> CliOverrides {
    CliOverrides {
        config_dir: None,
        log_dir: None,
        log_level: None,
        action,
    }
}

#[test]
fn commands_log_to_stderr() {
    let root = tempfile::tempdir().unwrap();

    let (settings, action) = overrides(Action::List { json: false })
        .resolve(env(root.path()))
        .unwrap();

    assert!(settings.logging.stderr);
    assert_eq!(action, Action::List { json: false });
}

#[test]
fn execute_paths_become_absolute_bare_names_stay() {
    let root = tempfile::tempdir().unwrap();
    let execute = |target: &str| {
        overrides(Action::Execute {
            profile: "p".into(),
            target: target.into(),
            mode: LaunchMode::Detach(SupervisorProgram::CurrentExe),
            debug: false,
            args: Vec::new(),
        })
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
    let run = |mode| {
        overrides(Action::Run {
            game: "g".into(),
            mode,
            debug: false,
            args: Vec::new(),
        })
    };

    let (supervised, _) = run(LaunchMode::Supervised)
        .resolve(env(root.path()))
        .unwrap();
    let (detached, _) = run(LaunchMode::Detach(SupervisorProgram::CurrentExe))
        .resolve(env(root.path()))
        .unwrap();

    assert!(!supervised.logging.stderr);
    assert!(detached.logging.stderr);
}
