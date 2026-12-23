//! The one line of words a menu item and a tab are both made of.

use crate::foundations;
use egui::{Galley, Ui, Vec2};
use std::sync::Arc;

/// `words` laid out on one line, and the size of the row they stand in: as
/// wide as the words and their padding, and at least a target tall.
pub(super) fn words_row(ui: &Ui, words: &str) -> (Arc<Galley>, Vec2) {
    let font = egui::FontId::proportional(foundations::TEXT_CONTROL);
    let galley = ui.painter().layout_no_wrap(words.to_owned(), font, egui::Color32::PLACEHOLDER);
    let height = (foundations::TEXT_CONTROL * foundations::LINE_HEIGHT
        + foundations::SPACE_INPUT * 2.0)
        .max(foundations::target_size(ui));
    let size = egui::vec2(galley.size().x + foundations::SPACE_3 * 2.0, height);
    (galley, size)
}
