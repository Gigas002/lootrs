//! What each key does: in a dialog, in a form, on the games or the profiles list. Keys that
//! need other processes or the terminal come back as an [`Effect`] for the loop.

use lootrs_core::{model::Runner, store};

use super::{
    Effect, Foreground, Job, Key, LibraryScreen, LogPane, Modal, Pending, PromptFor, Tab,
    form::{self, Outcome},
};

impl LibraryScreen {
    /// Applies `key`; returns what the loop should do.
    pub fn handle_key(&mut self, key: Key) -> Option<Effect> {
        if key == Key::Ctrl('c') {
            return Some(Effect::Quit);
        }
        if let Some(modal) = self.modal.take() {
            return self.modal_key(modal, key);
        }
        if let Some(form) = &mut self.form {
            match form.handle_key(key) {
                Outcome::Continue => {}
                Outcome::Save => self.save_form(),
                Outcome::Cancel if form.dirty => {
                    self.modal = Some(Modal::Confirm {
                        message: "Discard unsaved changes?".into(),
                        pending: Pending::DiscardForm,
                    });
                }
                Outcome::Cancel => self.form = None,
            }
            return None;
        }
        self.main_key(key)
    }

    fn modal_key(&mut self, modal: Modal, key: Key) -> Option<Effect> {
        match modal {
            Modal::Help => None,
            Modal::Confirm { pending, .. } if key == Key::Char('y') => self.confirmed(pending),
            Modal::Confirm { .. } if matches!(key, Key::Char('n') | Key::Esc) => None,
            Modal::Confirm { .. } => {
                self.modal = Some(modal);
                None
            }
            Modal::Prompt { purpose, input, .. } if key == Key::Enter => {
                self.prompted(purpose, input.text().trim())
            }
            Modal::Prompt { .. } if key == Key::Esc => None,
            Modal::Prompt {
                title,
                hint,
                mut input,
                purpose,
            } => {
                input.handle(key);
                self.modal = Some(Modal::Prompt {
                    title,
                    hint,
                    input,
                    purpose,
                });
                None
            }
        }
    }

    fn main_key(&mut self, key: Key) -> Option<Effect> {
        match key {
            Key::Char('q') => return Some(Effect::Quit),
            Key::Tab | Key::BackTab => {
                self.tab = match self.tab {
                    Tab::Games => Tab::Profiles,
                    Tab::Profiles => Tab::Games,
                };
                self.refresh_log();
            }
            Key::Char('1') => {
                self.tab = Tab::Games;
                self.refresh_log();
            }
            Key::Char('2') => {
                self.tab = Tab::Profiles;
                self.refresh_log();
            }
            Key::Char('?') => self.modal = Some(Modal::Help),
            Key::Up | Key::Char('k') => self.move_selection(-1),
            Key::Down | Key::Char('j') => self.move_selection(1),
            Key::PageUp => self.move_selection(-10),
            Key::PageDown => self.move_selection(10),
            Key::Home | Key::Char('g') => self.select(0),
            Key::End | Key::Char('G') => self.select(usize::MAX),
            Key::Char('l') => {
                self.log = match self.log {
                    Some(_) => None,
                    None => Some(LogPane::default()),
                };
                self.refresh_log();
            }
            Key::Char('L') => match self.log_path() {
                Some(path) => return Some(Effect::Foreground(Foreground::Pager { path })),
                None => self.error("no logs yet"),
            },
            Key::Char('R') => {
                self.reload();
                self.info("reloaded games and profiles");
            }
            Key::Char('K') if self.running.is_empty() => self.info("nothing running"),
            Key::Char('K') => {
                self.modal = Some(Modal::Confirm {
                    message: format!(
                        "Kill everything lootrs started? ({} running)",
                        self.running.len()
                    ),
                    pending: Pending::Killall,
                });
            }
            Key::Char('a') => self.open_form(None),
            Key::Char('e') => {
                let name = match self.tab {
                    Tab::Games => self.selected_game().map(|g| g.name.clone()),
                    Tab::Profiles => self.selected_profile().map(|p| p.name.clone()),
                };
                if name.is_some() {
                    self.open_form(name.as_deref());
                }
            }
            Key::Char('d') => self.ask_delete(),
            key => {
                return match self.tab {
                    Tab::Games => self.games_key(key),
                    Tab::Profiles => self.profiles_key(key),
                };
            }
        }
        None
    }

    fn games_key(&mut self, key: Key) -> Option<Effect> {
        let name = self.selected_game()?.name.clone();
        match key {
            Key::Enter | Key::Char('D') if self.is_running(&name) => {
                self.error(format!("`{name}` is already running"));
                None
            }
            Key::Enter => self.job(Job::Run {
                game: name,
                debug: false,
            }),
            Key::Char('D') => self.job(Job::Run {
                game: name,
                debug: true,
            }),
            Key::Char('s') if !self.is_running(&name) => {
                self.error(format!("`{name}` is not running"));
                None
            }
            Key::Char('s') => self.job(Job::Stop { game: name }),
            _ => None,
        }
    }

    fn profiles_key(&mut self, key: Key) -> Option<Effect> {
        let profile = self.selected_profile()?;
        let name = profile.name.clone();
        let runner = profile.runner;
        if matches!(key, Key::Char('i' | 't')) && runner == Runner::Native {
            self.error(format!(
                "`{name}` uses runner `native`, which has no prefix"
            ));
            return None;
        }
        match key {
            Key::Char('i') => Some(Effect::Foreground(Foreground::Init { profile: name })),
            Key::Char('t') => {
                let hint = match runner {
                    Runner::Umu => "verbs, e.g. `corefonts vcrun2022` (required with umu)",
                    _ => "verbs, e.g. `corefonts vcrun2022`; empty opens the winetricks GUI",
                };
                self.prompt(
                    format!("winetricks in `{name}`"),
                    hint,
                    PromptFor::Tricks { profile: name },
                );
                None
            }
            Key::Char('x') => {
                self.prompt(
                    format!("execute with `{name}`"),
                    "path to a program, or a wine builtin such as `winecfg`",
                    PromptFor::Execute { profile: name },
                );
                None
            }
            _ => None,
        }
    }

    fn prompt(&mut self, title: String, hint: &str, purpose: PromptFor) {
        self.modal = Some(Modal::Prompt {
            title,
            hint: hint.to_owned(),
            input: form::Input::default(),
            purpose,
        });
    }

    fn prompted(&mut self, purpose: PromptFor, text: &str) -> Option<Effect> {
        match purpose {
            PromptFor::Tricks { profile } => {
                let verbs = text.split_whitespace().map(str::to_owned).collect();
                Some(Effect::Foreground(Foreground::Tricks { profile, verbs }))
            }
            PromptFor::Execute { .. } if text.is_empty() => None,
            PromptFor::Execute { profile } => self.job(Job::Execute {
                profile,
                program: text.into(),
            }),
        }
    }

    fn job(&mut self, job: Job) -> Option<Effect> {
        let text = match &job {
            Job::Run { game, .. } => format!("starting `{game}`…"),
            Job::Execute { program, .. } => format!("starting {}…", program.display()),
            Job::Stop { game } => format!("stopping `{game}`…"),
            Job::Killall => "killing everything lootrs started…".to_owned(),
        };
        self.info(text);
        self.jobs += 1;
        Some(Effect::Job(job))
    }

    fn ask_delete(&mut self) {
        let (message, pending) = match self.tab {
            Tab::Games => {
                let Some(game) = self.selected_game() else {
                    return;
                };
                (
                    format!("Delete game `{}`? (its logs and files are kept)", game.name),
                    Pending::DeleteGame(game.name.clone()),
                )
            }
            Tab::Profiles => {
                let Some(profile) = self.selected_profile() else {
                    return;
                };
                let name = profile.name.clone();
                let users = self.games_using(&name);
                if !users.is_empty() {
                    self.error(format!(
                        "`{name}` is used by {}; change their profile first",
                        users.join(", ")
                    ));
                    return;
                }
                (
                    format!("Delete profile `{name}`? (its prefix is kept)"),
                    Pending::DeleteProfile(name),
                )
            }
        };
        self.modal = Some(Modal::Confirm { message, pending });
    }

    fn games_using(&self, profile: &str) -> Vec<String> {
        self.catalog
            .games
            .iter()
            .filter(|game| game.profile == profile)
            .map(|game| game.name.clone())
            .collect()
    }

    fn confirmed(&mut self, pending: Pending) -> Option<Effect> {
        match pending {
            Pending::DiscardForm => self.form = None,
            Pending::Killall => return self.job(Job::Killall),
            Pending::DeleteGame(name) => {
                let mut games = self.catalog.games.clone();
                games.retain(|game| game.name != name);
                match self.write_games(&games) {
                    Ok(()) => self.info(format!("deleted game `{name}`")),
                    Err(err) => self.error(err),
                }
            }
            Pending::DeleteProfile(name) => {
                let path = store::profile_path(&self.settings.dirs.config, &name);
                let result = self.check_unchanged(&path).and_then(|()| {
                    store::remove_profile(&self.settings.dirs.config, &name)
                        .map_err(|err| err.to_string())
                });
                self.reload();
                match result {
                    Ok(()) => self.info(format!("deleted profile `{name}`")),
                    Err(err) => self.error(err),
                }
            }
        }
        None
    }
}
