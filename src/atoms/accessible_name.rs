//! How a form control gets its accessible name.

use egui::{Response, Ui};

/// How a control ([`Input`](super::Input), [`Select`](super::Select),
/// [`MultiSelect`](super::MultiSelect)) is named for assistive technology.
#[derive(Clone, Copy, Debug)]
pub(super) enum AccessibleName<'a> {
    None,
    LabelledBy(egui::Id),
    Words(&'a str),
}

impl AccessibleName<'_> {
    /// Name the control whose response is `response`.
    pub(super) fn apply(self, ui: &Ui, response: Response) -> Response {
        match self {
            Self::LabelledBy(label) => response.labelled_by(label),
            Self::Words(name) => {
                ui.ctx().accesskit_node_builder(response.id, |node| node.set_label(name));
                response
            }
            Self::None => response,
        }
    }
}
