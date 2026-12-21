//! Hand-written fakes at the TUI's ports, and a library screen on a temporary config
//! directory, for tests.

use std::{collections::HashMap, collections::VecDeque, ffi::OsString, io, time::Duration};

use lootrs_app::settings::{Overrides, Settings};
use ratatui::backend::TestBackend;

use crate::{
    screens::library::{Foreground, Job, Key, LibraryScreen, view, view_model::LibraryVm},
    ui::{Terminal, Update, Work},
};

/// A library on a temporary config directory: games `a` and `b` (native profile `n`) and
/// the wine profile `w`. Keep the directory alive as long as the screen.
pub fn screen() -> (tempfile::TempDir, LibraryScreen) {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config");
    std::fs::create_dir_all(config.join("profiles")).unwrap();
    std::fs::write(
        config.join("profiles/n.toml"),
        "name = \"n\"\nrunner = \"native\"\n",
    )
    .unwrap();
    std::fs::write(
        config.join("profiles/w.toml"),
        "name = \"w\"\nrunner = \"wine\"\nprefix = \"/pfx/w\"\n",
    )
    .unwrap();
    std::fs::write(
        config.join("games.toml"),
        "[[game]]\nname = \"a\"\nexe = \"/bin/sh\"\nprofile = \"n\"\n\n\
         [[game]]\nname = \"b\"\nexe = \"/bin/sh\"\nprofile = \"n\"\n",
    )
    .unwrap();
    let vars: HashMap<&str, OsString> = HashMap::from([("HOME", dir.path().into())]);
    let cli = Overrides {
        config_dir: Some(config),
        log_dir: Some(dir.path().join("logs")),
        ..Overrides::default()
    };
    let settings = Settings::resolve(cli, move |key| vars.get(key).cloned()).unwrap();
    (dir, LibraryScreen::new(settings))
}

/// A terminal that presses scripted keys, one per poll, and keeps each frame as text;
/// when the keys run out, reading fails with "no more keys".
pub struct ScriptedTerminal {
    keys: VecDeque<Key>,
    /// Every frame drawn, one line per row.
    pub frames: Vec<String>,
    /// How often it was handed over.
    pub suspended: usize,
}

impl ScriptedTerminal {
    /// A terminal pressing `keys` in order.
    pub fn new(keys: impl IntoIterator<Item = Key>) -> Self {
        Self {
            keys: keys.into_iter().collect(),
            frames: Vec::new(),
            suspended: 0,
        }
    }
}

impl Terminal for ScriptedTerminal {
    fn draw(&mut self, screen: &LibraryScreen) -> io::Result<()> {
        let Ok(mut terminal) = ratatui::Terminal::new(TestBackend::new(100, 30));
        let Ok(_) = terminal.draw(|frame| view::draw(frame, &LibraryVm::new(screen)));
        let buffer = terminal.backend().buffer();
        let text = (0..buffer.area.height)
            .map(|y| {
                (0..buffer.area.width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
                    .trim_end()
                    .to_owned()
            })
            .collect::<Vec<_>>()
            .join("\n");
        self.frames.push(text);
        Ok(())
    }

    fn poll_key(&mut self, _timeout: Duration) -> io::Result<Option<Key>> {
        match self.keys.pop_front() {
            Some(key) => Ok(Some(key)),
            None => Err(io::Error::other("no more keys")),
        }
    }

    fn suspend(&mut self, run: &mut dyn FnMut() -> io::Result<()>) -> io::Result<()> {
        self.suspended += 1;
        run()
    }
}

/// Background work that records what it was asked and reports scripted updates, all on
/// the first call.
#[derive(Debug, Default)]
pub struct FakeWork {
    /// The jobs started.
    pub started: Vec<Job>,
    /// The foreground commands run.
    pub foreground: Vec<Foreground>,
    /// What the next call to `updates` reports.
    pub replies: Vec<Update>,
}

impl Work for FakeWork {
    fn start(&mut self, job: Job) {
        self.started.push(job);
    }

    fn updates(&mut self) -> Vec<Update> {
        std::mem::take(&mut self.replies)
    }

    fn foreground(&mut self, command: &Foreground) -> io::Result<()> {
        self.foreground.push(command.clone());
        Ok(())
    }
}
