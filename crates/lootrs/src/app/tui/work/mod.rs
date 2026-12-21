//! The real [`Work`]: a thread scanning processes every [`SCAN_INTERVAL`], a thread per
//! job, and foreground commands in the plain terminal.

use std::{
    io::{self, BufRead, Write},
    process::Command,
    sync::mpsc,
    thread,
    time::Duration,
};

use lootrs_core::process;

use crate::{
    app::{commands, supervisor},
    screens::library::{Foreground, Job, summarize},
    settings::{Action, LaunchMode, Settings},
    ui::{Update, Work},
};

/// How often running processes are scanned (and the log pane refreshed).
const SCAN_INTERVAL: Duration = Duration::from_secs(1);

/// Background threads reporting over a channel.
pub struct Threads {
    settings: Settings,
    tx: mpsc::Sender<Update>,
    rx: mpsc::Receiver<Update>,
}

impl Threads {
    /// Starts the scan thread, which ends once these are dropped.
    pub fn start(settings: Settings) -> Self {
        let (tx, rx) = mpsc::channel();
        let scan_tx = tx.clone();
        thread::spawn(move || {
            // Ends when the TUI is gone and the channel closed.
            while scan_tx
                .send(Update::Scan(summarize(&process::scan())))
                .is_ok()
            {
                thread::sleep(SCAN_INTERVAL);
            }
        });
        Self { settings, tx, rx }
    }
}

impl Work for Threads {
    fn start(&mut self, job: Job) {
        let settings = self.settings.clone();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let _ = tx.send(Update::JobDone(run_job(&settings, &job)));
        });
    }

    fn updates(&mut self) -> Vec<Update> {
        self.rx.try_iter().collect()
    }

    fn foreground(&mut self, command: &Foreground) -> io::Result<()> {
        foreground(&self.settings, command)
    }
}

/// Runs a background job; the text is shown in the status bar.
fn run_job(settings: &Settings, job: &Job) -> Result<String, String> {
    let mut out = Vec::new();
    let result = match job {
        Job::Run { game, debug } => {
            let settings = Settings {
                action: Action::Run {
                    game: game.clone(),
                    mode: LaunchMode::Detach,
                    debug: *debug,
                    args: Vec::new(),
                },
                ..settings.clone()
            };
            supervisor::launch(
                &settings,
                supervisor::Request::Game { name: game },
                LaunchMode::Detach,
                *debug,
                &[],
                &mut out,
            )
            .map(drop)
        }
        Job::Execute { profile, program } => {
            let settings = Settings {
                action: Action::Execute {
                    profile: profile.clone(),
                    target: program.clone(),
                    mode: LaunchMode::Detach,
                    debug: false,
                    args: Vec::new(),
                },
                ..settings.clone()
            };
            supervisor::launch(
                &settings,
                supervisor::Request::Execute { profile, program },
                LaunchMode::Detach,
                false,
                &[],
                &mut out,
            )
            .map(drop)
        }
        Job::Stop { game } => commands::stop(settings, game, &mut out),
        Job::Killall => commands::killall(
            &process::scan(),
            false,
            true,
            &mut io::empty(),
            &mut out,
            || {
                process::terminate(
                    process::scan,
                    |processes| process::killall_targets(processes, false),
                    settings.stop_timeout,
                )
            },
        ),
    };
    match result {
        // The first line is the summary ("started `x` (pid 1)"); the log path follows.
        Ok(()) => Ok(String::from_utf8_lossy(&out)
            .lines()
            .next()
            .unwrap_or("done")
            .to_owned()),
        Err(err) => Err(err.to_string().replace('\n', " ")),
    }
}

/// Runs a command in the plain terminal, then waits for Enter.
fn foreground(settings: &Settings, command: &Foreground) -> io::Result<()> {
    let mut out = io::stdout();
    let result = match command {
        Foreground::Pager { path } => {
            let mut words = settings.pager.split_whitespace();
            let program = words.next().unwrap_or(crate::settings::DEFAULT_PAGER);
            match Command::new(program).args(words).arg(path).status() {
                Ok(_) => return Ok(()),
                Err(err) => Err(format!("failed to run `{program}`: {err}")),
            }
        }
        Foreground::Init { profile } => {
            writeln!(out, "lootrs: setting up the prefix of `{profile}`…")?;
            supervisor::init(settings, profile, &mut out).map_err(|err| err.to_string())
        }
        Foreground::Tricks { profile, verbs } => supervisor::launch(
            settings,
            supervisor::Request::Tricks { profile, verbs },
            LaunchMode::Wait,
            false,
            &[],
            &mut out,
        )
        .map_err(|err| err.to_string())
        .and_then(|code| match code {
            0 => Ok(()),
            code => Err(format!("winetricks exited with code {code}")),
        }),
    };
    if let Err(err) = result {
        tracing::warn!("{err}");
        writeln!(out, "lootrs: {err}")?;
    }
    write!(out, "\npress Enter to return to lootrs")?;
    out.flush()?;
    io::stdin().lock().read_line(&mut String::new())?;
    Ok(())
}
