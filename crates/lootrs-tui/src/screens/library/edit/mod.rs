//! Forms: opening one on the selection, and saving it to `games.toml` or a profile file,
//! refusing to overwrite a file changed by hand since it was loaded.

use std::path::Path;

use lootrs_core::{
    model::{self, Issue, Runner, Severity},
    store,
};

use super::{
    LibraryScreen, Tab,
    form::{Form, Kind},
    mtime,
};
use lootrs_app::validation_context;

impl LibraryScreen {
    pub(super) fn open_form(&mut self, name: Option<&str>) {
        let form = match self.tab {
            Tab::Games => {
                if self.catalog.profiles.is_empty() {
                    self.error("add a profile first (Profiles tab)");
                    return;
                }
                let runners = self
                    .catalog
                    .profiles
                    .iter()
                    .map(|p| (p.name.clone(), p.runner))
                    .collect();
                Form::game(name.and_then(|n| self.catalog.game(n)), runners)
            }
            Tab::Profiles => {
                let profile = name.and_then(|n| self.catalog.profile(n));
                // The form offers only lootrs' runners; saving it would
                // silently change the runner of anything else.
                if let Some(runner) = profile
                    .map(|p| p.runner)
                    .filter(|r| matches!(r, Runner::Proton | Runner::Slr))
                {
                    let tool = if runner == Runner::Proton {
                        "Steam"
                    } else {
                        "sruman"
                    };
                    self.error(format!(
                        "`{runner}` profiles run through {tool}: edit them by hand"
                    ));
                    return;
                }
                Form::profile(profile, &self.settings.dirs.prefix_root)
            }
        };
        self.form = Some(form);
    }

    /// Refuses to overwrite a file someone else changed since it was loaded.
    pub(super) fn check_unchanged(&self, path: &Path) -> Result<(), String> {
        let loaded = self.mtimes.get(path).copied().flatten();
        if mtime(path) == loaded {
            Ok(())
        } else {
            Err(format!(
                "{} changed on disk since lootrs loaded it; press R to reload",
                path.display()
            ))
        }
    }

    pub(super) fn write_games(&mut self, games: &[lootrs_core::model::Game]) -> Result<(), String> {
        let config = &self.settings.dirs.config;
        let path = store::games_path(config);
        if self
            .catalog
            .load_errors
            .iter()
            .any(|err| err.path() == Some(path.as_path()))
        {
            return Err(format!(
                "{} failed to load; fix it by hand first (see `lootrs check`)",
                path.display()
            ));
        }
        self.check_unchanged(&path)?;
        let result = store::save_games(config, games).map_err(|err| err.to_string());
        self.reload();
        result
    }

    pub(super) fn save_form(&mut self) {
        let Some(form) = self.form.take() else {
            return;
        };
        let result = match form.kind {
            Kind::Game => self.save_game(&form),
            Kind::Profile => self.save_profile(&form),
        };
        match result {
            Ok((name, warnings)) => {
                // Select what was just saved.
                let index = match form.kind {
                    Kind::Game => self.catalog.games.iter().position(|g| g.name == name),
                    Kind::Profile => self.catalog.profiles.iter().position(|p| p.name == name),
                };
                if let Some(index) = index {
                    self.select(index);
                }
                match warnings.first() {
                    None => self.info(format!("saved `{name}`")),
                    Some(first) => self.info(format!(
                        "saved `{name}` with {}: {first}",
                        lootrs_app::utils::plural(warnings.len(), "warning")
                    )),
                }
            }
            Err(errors) => {
                let mut form = form;
                form.errors = errors;
                self.form = Some(form);
            }
        }
    }

    /// Splits validation issues into errors (which block saving) and warnings.
    fn split(issues: Vec<Issue>) -> Result<Vec<String>, Vec<String>> {
        let (errors, warnings): (Vec<Issue>, Vec<Issue>) = issues
            .into_iter()
            .partition(|issue| issue.severity == Severity::Error);
        if errors.is_empty() {
            Ok(warnings.into_iter().map(|i| i.message).collect())
        } else {
            Err(errors.into_iter().map(|i| i.message).collect())
        }
    }

    fn save_game(&mut self, form: &Form) -> Result<(String, Vec<String>), Vec<String>> {
        let game = form.to_game();
        let original = form.original.as_deref();
        if Some(game.name.as_str()) != original && self.catalog.game(&game.name).is_some() {
            return Err(vec![format!("a game named `{}` already exists", game.name)]);
        }
        if original.is_some_and(|name| name != game.name && self.is_running(name)) {
            return Err(vec!["stop the game before renaming it".into()]);
        }
        let ctx = validation_context(&self.settings);
        let warnings = Self::split(game.validate(self.catalog.profile(&game.profile), &ctx))?;

        let mut games = self.catalog.games.clone();
        match original.and_then(|name| games.iter().position(|g| g.name == name)) {
            Some(index) => games[index] = game.clone(),
            None => games.push(game.clone()),
        }
        self.write_games(&games).map_err(|err| vec![err])?;
        Ok((game.name, warnings))
    }

    fn save_profile(&mut self, form: &Form) -> Result<(String, Vec<String>), Vec<String>> {
        let profile = form.to_profile();
        let config = &self.settings.dirs.config;
        let path = store::profile_path(config, &profile.name);
        if form.original.is_none()
            && (self.catalog.profile(&profile.name).is_some() || path.exists())
        {
            return Err(vec![format!(
                "a profile named `{}` already exists",
                profile.name
            )]);
        }
        let warnings = Self::split(model::validate_profile(
            &profile,
            &validation_context(&self.settings),
        ))?;

        self.check_unchanged(&path).map_err(|err| vec![err])?;
        let result = store::save_profile(config, &profile).map_err(|err| vec![err.to_string()]);
        self.reload();
        result.map(|()| (profile.name, warnings))
    }
}
