//! Body text at Armature's line height.

use crate::foundations;
use egui::{Response, RichText, Ui};

/// Body text: words in ink, wrapping at Armature's 1.5 line height, as
/// Armature's panels and app shell set prose.
///
/// The words take the size the [`Ui`] gives text: Armature's base size,
/// or the smaller control size inside a [`crate::molecules::notice`], as a
/// browser's notice sets it.
///
/// egui has no line height for a whole [`Ui`], so [`Ui::label`] wraps its
/// lines at the font's own height, 17 points at Armature's 14 where a
/// browser draws 21. Use a paragraph for your own words inside panels,
/// dialogs, sheets and notices, so they wrap as Armature's do.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::Paragraph;
///
/// ui.add(Paragraph::new("Birch grows well in wet ground."));
/// ui.add(Paragraph::new("Updated an hour ago.").muted());
/// # });
/// ```
#[must_use = "add the paragraph with `ui.add(paragraph)`"]
pub struct Paragraph<'a> {
    text: &'a str,
    muted: bool,
}

impl<'a> Paragraph<'a> {
    /// `text` in ink.
    pub const fn new(text: &'a str) -> Self {
        Self { text, muted: false }
    }

    /// The text in Armature's muted colour, for words that support the
    /// main content, such as a page heading's description.
    pub const fn muted(mut self) -> Self {
        self.muted = true;
        self
    }
}

impl egui::Widget for Paragraph<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        let font = egui::FontSelection::Default.resolve(ui.style());
        let line = font.size * foundations::LINE_HEIGHT;
        let words = RichText::new(self.text)
            .font(font)
            .line_height(Some(line))
            .color(if self.muted { p.muted } else { p.ink });
        ui.add(egui::Label::new(words).wrap())
    }
}
