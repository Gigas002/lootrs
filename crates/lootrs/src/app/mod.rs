//! Command dispatch: runs a subcommand through the use cases (`lootrs-app`).

use std::io::{self, Write};

use lootrs_app::{
    AppError, commands, launch_context, load_catalog,
    settings::{LaunchMode, Settings},
    supervisor, validation_context,
};
use lootrs_core::{process, store::Catalog};

use crate::settings::Action;

#[cfg(feature = "tui")]
pub mod tui;

#[cfg(test)]
mod tests;

/// Runs the resolved action; `Ok` carries the process exit code.
pub fn run(settings: &Settings, action: &Action) -> Result<u8, AppError> {
    let _span = tracing::info_span!("command", name = action.name()).entered();
    tracing::debug!(?settings, ?action, "resolved settings");

    // Not locked: the supervisor's output threads write to stdout too.
    let mut out = io::stdout();
    let done = |result: Result<(), AppError>| result.map(|()| 0);
    let code = match action {
        Action::Run {
            game,
            mode,
            debug,
            args,
        } => supervisor::launch(
            settings,
            supervisor::Request::Game { name: game },
            *mode,
            *debug,
            args,
            &mut out,
        ),
        Action::Execute {
            profile,
            target,
            mode,
            debug,
            args,
        } => supervisor::launch(
            settings,
            supervisor::Request::Execute {
                profile,
                program: target,
            },
            *mode,
            *debug,
            args,
            &mut out,
        ),
        Action::Logs { game, path_only } => {
            done(commands::logs(settings, game, *path_only, &mut out))
        }
        Action::List { json: false } => done(commands::list(&load_catalog(settings), &mut out)),
        Action::List { json: true } => done(commands::list_json(
            &load_catalog(settings),
            &process::scan(),
            &mut out,
        )),
        Action::Profiles { json: false } => {
            done(commands::profiles(&load_catalog(settings), &mut out))
        }
        Action::Profiles { json: true } => {
            done(commands::profiles_json(&load_catalog(settings), &mut out))
        }
        Action::Check { target } => done(commands::check(
            &Catalog::load(&settings.dirs.config),
            &validation_context(settings),
            &launch_context(settings),
            target,
            &mut out,
        )),
        Action::Stop { game } => done(commands::stop(settings, game, &mut out)),
        Action::Status { json: false } => done(commands::status(&process::scan(), &mut out)),
        Action::Status { json: true } => done(commands::status_json(&process::scan(), &mut out)),
        Action::Killall { everything, yes } => done(commands::killall(
            &process::scan(),
            *everything,
            *yes,
            &mut io::stdin().lock(),
            &mut out,
            || {
                process::terminate(
                    process::scan,
                    |processes| process::killall_targets(processes, *everything),
                    settings.stop_timeout,
                )
            },
        )),
        Action::Init { profile } => done(supervisor::init(settings, profile, &mut out)),
        // Interactive, so always in the foreground.
        Action::Tricks { profile, verbs } => supervisor::launch(
            settings,
            supervisor::Request::Tricks { profile, verbs },
            LaunchMode::Wait,
            false,
            &[],
            &mut out,
        ),
        #[cfg(feature = "tui")]
        Action::Tui => tui::run(settings),
        // The CLI requires a subcommand without the `tui` feature.
        #[cfg(not(feature = "tui"))]
        Action::Tui => Err(AppError::Invalid(
            "lootrs was built without the `tui` feature; run a subcommand (see --help)".into(),
        )),
    }?;
    out.flush()?;
    Ok(code)
}
