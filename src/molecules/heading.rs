//! How words become a heading for assistive technology.

use egui::{Response, Role, Ui};

/// Expose a text label to assistive technology as a heading of `level`.
pub(crate) fn expose_heading(ui: &Ui, response: &Response, title: &str, level: usize) {
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(Role::Heading);
        node.set_level(level);
        node.set_label(title);
    });
}
