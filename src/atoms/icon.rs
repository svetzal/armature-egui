//! One icon drawn at the size of text.

use crate::foundations;
use crate::icons::{self, Glyph};
use egui::{Rect, Ui};

/// A decorative glyph, `--armature-text-large` square, in the [`Ui`]'s text
/// colour: Armature's `icon` atom. The glyph is an [`icons::Icon`] from the base
/// set or the application's own [`Glyph::Svg`].
///
/// It is hidden from assistive technology. Put the accessible name on the
/// control around it, as [`crate::atoms::button`](super::button()) words or
/// an icon button's label. Returns the square it was drawn in.
pub fn icon<'a>(ui: &mut Ui, icon: impl Into<Glyph<'a>>) -> Rect {
    let (_, rect) = ui.allocate_space(egui::Vec2::splat(foundations::TEXT_LARGE));
    icons::paint(ui.painter(), rect, icon, ui.visuals().text_color());
    rect
}
