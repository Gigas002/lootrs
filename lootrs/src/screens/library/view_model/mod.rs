//! What the library shows, built from its state without drawing: the header, the list of
//! the shown tab, the log pane, the status lines, the form and its list editor, and the
//! dialog on top.

use super::{LibraryScreen, Modal, Tab};
use crate::widgets::{
    confirm, form, games_table, header, list_editor, log_pane, profiles_table, prompt, status_bar,
};

#[cfg(test)]
mod tests;

/// The shown tab's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum List {
    /// The games.
    Games(games_table::Props),
    /// The profiles.
    Profiles(profiles_table::Props),
}

/// The dialog over everything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Overlay {
    /// The key reference.
    Help,
    /// A yes/no question.
    Confirm(confirm::Props),
    /// A text prompt.
    Prompt(prompt::Props),
}

/// The whole screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryVm {
    /// The top line.
    pub header: header::Props,
    /// The shown tab's list.
    pub list: List,
    /// The log pane, when open.
    pub log: Option<log_pane::Props>,
    /// The bottom lines.
    pub status: status_bar::Props,
    /// The open form.
    pub form: Option<form::Props>,
    /// The form's list editor, when open.
    pub editor: Option<list_editor::Props>,
    /// The dialog on top.
    pub overlay: Option<Overlay>,
}

impl LibraryVm {
    /// What `screen` shows.
    pub fn new(screen: &LibraryScreen) -> Self {
        let list = match screen.tab {
            Tab::Games => List::Games(games_table::props(screen)),
            Tab::Profiles => List::Profiles(profiles_table::props(screen)),
        };
        let overlay = screen.modal.as_ref().map(|modal| match modal {
            Modal::Help => Overlay::Help,
            Modal::Confirm { message, .. } => Overlay::Confirm(confirm::Props {
                message: message.clone(),
            }),
            Modal::Prompt {
                title, hint, input, ..
            } => Overlay::Prompt(prompt::Props {
                title: title.clone(),
                hint: hint.clone(),
                text: input.text().to_owned(),
                cursor: input.cursor(),
            }),
        });
        Self {
            header: header::props(screen),
            list,
            log: screen.log.as_ref().map(log_pane::props),
            status: status_bar::props(screen),
            form: screen.form.as_ref().map(form::props),
            editor: screen.form.as_ref().and_then(|form| {
                form.editor
                    .as_ref()
                    .map(|editor| list_editor::props(form, editor))
            }),
            overlay,
        }
    }
}
