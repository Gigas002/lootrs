//! Draws the library's view model: the header, the list (and the log pane under it), the
//! status lines, then the form, its list editor and the dialog over everything.

use ratatui::{
    Frame,
    layout::{Constraint, Layout},
};

use super::view_model::{LibraryVm, List, Overlay};
use crate::widgets::{
    confirm, form, games_table, header, help, list_editor, log_pane, profiles_table, prompt,
    status_bar,
};

#[cfg(test)]
mod tests;

/// Draws `vm` over the whole frame.
pub fn draw(frame: &mut Frame, vm: &LibraryVm) {
    let screen = frame.area();
    let [header_area, body, status_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(2),
    ])
    .areas(screen);
    let buf = frame.buffer_mut();

    header::render(&vm.header, header_area, buf);
    let list_area = match &vm.log {
        Some(log) => {
            let [list, log_area] =
                Layout::vertical([Constraint::Percentage(50), Constraint::Fill(1)]).areas(body);
            log_pane::render(log, log_area, buf);
            list
        }
        None => body,
    };
    match &vm.list {
        List::Games(props) => games_table::render(props, list_area, buf),
        List::Profiles(props) => profiles_table::render(props, list_area, buf),
    }
    status_bar::render(&vm.status, status_area, buf);

    if let Some(props) = &vm.form {
        form::render(props, body, buf);
    }
    if let Some(props) = &vm.editor {
        list_editor::render(props, body, buf);
    }
    match &vm.overlay {
        None => {}
        Some(Overlay::Help) => help::render(screen, buf),
        Some(Overlay::Confirm(props)) => confirm::render(props, screen, buf),
        Some(Overlay::Prompt(props)) => prompt::render(props, screen, buf),
    }
}
