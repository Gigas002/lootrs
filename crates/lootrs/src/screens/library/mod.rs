//! The library: the games and profiles lists, the log pane, the status lines, the forms
//! and the dialogs, as state. Keys arrive as [`Key`]s (`keys`) and the results of
//! background work through [`LibraryScreen::on_scan`] and [`LibraryScreen::on_job_done`];
//! what needs other processes or the terminal goes out as an [`Effect`] for the loop
//! (`ui::run`). What it shows is [`view_model`], drawn by [`view`].

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::SystemTime,
};

use lootrs_core::{
    model::{Issue, Subject},
    process::{self, Owner, Process},
    runlog::{self, RunKind},
    store::{self, Catalog},
};

use self::form::Form;
use lootrs_app::{settings::Settings, validation_context};

mod edit;
pub mod form;
mod keys;
pub mod view;
pub mod view_model;

#[cfg(test)]
mod tests;

/// Lines kept in the log pane.
const LOG_LINES: usize = 200;

/// A key press, independent of the terminal library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// A character.
    Char(char),
    /// A character with Ctrl, lowercase.
    Ctrl(char),
    /// Enter.
    Enter,
    /// Escape.
    Esc,
    /// Tab.
    Tab,
    /// Shift-Tab.
    BackTab,
    /// Backspace.
    Backspace,
    /// Delete.
    Delete,
    /// Up.
    Up,
    /// Down.
    Down,
    /// Left.
    Left,
    /// Right.
    Right,
    /// Home.
    Home,
    /// End.
    End,
    /// Page Up.
    PageUp,
    /// Page Down.
    PageDown,
}

/// The two lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    /// The games.
    Games,
    /// The profiles.
    Profiles,
}

/// Live processes of one game or session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Running {
    /// How many processes.
    pub procs: usize,
    /// Distinct command names, wine infrastructure left out.
    pub commands: Vec<String>,
}

/// Groups tagged processes by owner, see [`process::running`].
pub fn summarize(processes: &[Process]) -> BTreeMap<Owner, Running> {
    process::running(processes)
        .into_iter()
        .map(|(owner, group)| {
            let mut commands: Vec<String> = Vec::new();
            for process in group.iter().filter(|p| !p.is_wine_infrastructure()) {
                if !commands.contains(&process.comm) {
                    commands.push(process.comm.clone());
                }
            }
            let procs = group.len();
            (owner, Running { procs, commands })
        })
        .collect()
}

/// Work that runs on a background thread; its result comes back as a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Job {
    /// Launch a game.
    Run {
        /// The game.
        game: String,
        /// With verbose runner logging.
        debug: bool,
    },
    /// Run a program once with a profile.
    Execute {
        /// The profile.
        profile: String,
        /// The program.
        program: PathBuf,
    },
    /// Stop a game.
    Stop {
        /// The game.
        game: String,
    },
    /// Kill everything lootrs started.
    Killall,
}

/// Commands that take over the terminal; the TUI comes back afterwards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Foreground {
    /// Create or update a profile's prefix.
    Init {
        /// The profile.
        profile: String,
    },
    /// winetricks in a profile's prefix.
    Tricks {
        /// The profile.
        profile: String,
        /// The verbs.
        verbs: Vec<String>,
    },
    /// A log in `$PAGER`.
    Pager {
        /// The log.
        path: PathBuf,
    },
}

/// What a key asks the loop to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// Leave the TUI.
    Quit,
    /// Start background work.
    Job(Job),
    /// Hand the terminal to a command.
    Foreground(Foreground),
}

/// What a confirmation dialog confirms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pending {
    /// Delete a game, by name.
    DeleteGame(String),
    /// Delete a profile, by name.
    DeleteProfile(String),
    /// Kill everything lootrs started.
    Killall,
    /// Close the form, losing its changes.
    DiscardForm,
}

/// What a text prompt asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromptFor {
    /// winetricks verbs for a profile.
    Tricks {
        /// The profile.
        profile: String,
    },
    /// A program to execute with a profile.
    Execute {
        /// The profile.
        profile: String,
    },
}

/// A dialog over the lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Modal {
    /// The key reference.
    Help,
    /// A yes/no question.
    Confirm {
        /// The question.
        message: String,
        /// What yes does.
        pending: Pending,
    },
    /// A one-line text prompt.
    Prompt {
        /// Its title.
        title: String,
        /// What to type.
        hint: String,
        /// What was typed.
        input: form::Input,
        /// What the text is for.
        purpose: PromptFor,
    },
}

/// The status line's message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    /// The message.
    pub text: String,
    /// Whether it reports a failure.
    pub error: bool,
}

/// The tail of the selected game's (or profile's) latest run log.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LogPane {
    /// The log; `None` before any run.
    pub path: Option<PathBuf>,
    /// Its last lines.
    pub lines: Vec<String>,
}

/// The TUI's state: what is loaded, selected, running and open.
pub struct LibraryScreen {
    /// The settings it started with.
    pub settings: Settings,
    /// The games and profiles on disk.
    pub catalog: Catalog,
    /// Validation issues per game and per profile, from the last load.
    pub game_issues: BTreeMap<String, Vec<Issue>>,
    /// Validation issues per profile.
    pub profile_issues: BTreeMap<String, Vec<Issue>>,
    /// Modification times at load, to refuse overwriting hand edits.
    mtimes: BTreeMap<PathBuf, Option<SystemTime>>,
    /// The list shown.
    pub tab: Tab,
    selected: [usize; 2],
    /// What runs, from the last scan.
    pub running: BTreeMap<Owner, Running>,
    /// Shown when `Some`.
    pub log: Option<LogPane>,
    /// The last message.
    pub status: Option<Status>,
    /// Background jobs still running.
    pub jobs: usize,
    /// The open form.
    pub form: Option<Form>,
    /// The open dialog.
    pub modal: Option<Modal>,
}

fn mtime(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

impl LibraryScreen {
    /// Loads the config directory and validates it.
    pub fn new(settings: Settings) -> Self {
        let mut tui = Self {
            settings,
            catalog: Catalog::default(),
            game_issues: BTreeMap::new(),
            profile_issues: BTreeMap::new(),
            mtimes: BTreeMap::new(),
            tab: Tab::Games,
            selected: [0, 0],
            running: BTreeMap::new(),
            log: None,
            status: None,
            jobs: 0,
            form: None,
            modal: None,
        };
        tui.reload();
        if !tui.catalog.load_errors.is_empty() {
            tui.error(format!(
                "{} failed to load; see `lootrs check`",
                lootrs_app::utils::plural(tui.catalog.load_errors.len(), "file")
            ));
        }
        tui
    }

    /// Reads games and profiles from disk again.
    pub fn reload(&mut self) {
        let config = &self.settings.dirs.config;
        self.catalog = Catalog::load(config);
        for err in &self.catalog.load_errors {
            tracing::warn!("{err}");
        }

        self.mtimes.clear();
        let games = store::games_path(config);
        self.mtimes.insert(games.clone(), mtime(&games));
        for entry in std::fs::read_dir(store::profiles_dir(config))
            .into_iter()
            .flatten()
            .flatten()
        {
            let path = entry.path();
            self.mtimes.insert(path.clone(), mtime(&path));
        }

        self.game_issues.clear();
        self.profile_issues.clear();
        let ctx = validation_context(&self.settings);
        for issue in self.catalog.validate(&ctx) {
            match &issue.subject {
                Subject::Game(name) => self.game_issues.entry(name.clone()),
                Subject::Profile(name) => self.profile_issues.entry(name.clone()),
                Subject::File(_) => continue,
            }
            .or_default()
            .push(issue);
        }

        self.selected[0] = self.selected[0].min(self.catalog.games.len().saturating_sub(1));
        self.selected[1] = self.selected[1].min(self.catalog.profiles.len().saturating_sub(1));
        self.refresh_log();
    }

    /// The selected row of the shown list.
    pub fn selected(&self) -> usize {
        self.selected[self.tab as usize]
    }

    fn len(&self) -> usize {
        match self.tab {
            Tab::Games => self.catalog.games.len(),
            Tab::Profiles => self.catalog.profiles.len(),
        }
    }

    fn select(&mut self, index: usize) {
        let last = self.len().saturating_sub(1);
        self.selected[self.tab as usize] = index.min(last);
        self.refresh_log();
    }

    fn move_selection(&mut self, delta: isize) {
        self.select(self.selected().saturating_add_signed(delta));
    }

    /// The selected game.
    pub fn selected_game(&self) -> Option<&lootrs_core::model::Game> {
        self.catalog.games.get(self.selected[Tab::Games as usize])
    }

    /// The selected profile.
    pub fn selected_profile(&self) -> Option<&lootrs_core::model::Profile> {
        self.catalog
            .profiles
            .get(self.selected[Tab::Profiles as usize])
    }

    /// Whether `game` has live processes.
    pub fn is_running(&self, game: &str) -> bool {
        self.running.contains_key(&Owner::Game(game.to_owned()))
    }

    fn info(&mut self, text: impl Into<String>) {
        self.status = Some(Status {
            text: text.into(),
            error: false,
        });
    }

    fn error(&mut self, text: impl Into<String>) {
        let text = text.into();
        tracing::warn!("{text}");
        self.status = Some(Status { text, error: true });
    }

    /// New process scan results; also refreshes the log pane.
    pub fn on_scan(&mut self, running: BTreeMap<Owner, Running>) {
        self.running = running;
        self.refresh_log();
    }

    /// A background job finished: its message, or its error.
    pub fn on_job_done(&mut self, result: Result<String, String>) {
        self.jobs = self.jobs.saturating_sub(1);
        match result {
            Ok(text) => self.info(text),
            Err(text) => self.error(text),
        }
    }

    /// The latest run log for the selection: a game's runs, or a profile's
    /// newest `execute`/`tricks`/`init` log.
    pub fn log_path(&self) -> Option<PathBuf> {
        let logs = &self.settings.logging.dir;
        match self.tab {
            Tab::Games => runlog::latest(logs, RunKind::Game(&self.selected_game()?.name)),
            Tab::Profiles => {
                let name = &self.selected_profile()?.name;
                [
                    RunKind::Execute(name),
                    RunKind::Tricks(name),
                    RunKind::Init(name),
                ]
                .into_iter()
                .filter_map(|kind| runlog::latest(logs, kind))
                .max_by_key(|path| mtime(path))
            }
        }
    }

    fn refresh_log(&mut self) {
        if self.log.is_none() {
            return;
        }
        let path = self.log_path();
        let lines = path
            .as_deref()
            .and_then(|path| runlog::tail(path, LOG_LINES).ok())
            .unwrap_or_default();
        self.log = Some(LogPane { path, lines });
    }
}
