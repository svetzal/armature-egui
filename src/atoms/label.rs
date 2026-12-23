//! The visible label of a form control.

use crate::foundations;
use egui::{Response, RichText, Ui};

/// Words that name a control: Armature's `label` atom, emphasised.
///
/// Pass the returned response's id to the control, as
/// [`Input::labelled_by`](super::Input::labelled_by) or
/// [`Select::labelled_by`](super::Select::labelled_by), so assistive
/// technology reads the label as the control's name. When the design already
/// makes a control's purpose plain, skip the label and give the control an
/// accessible name instead.
pub fn label(ui: &mut Ui, text: &str) -> Response {
    let p = foundations::palette(ui);
    ui.add(
        egui::Label::new(
            RichText::new(text)
                .font(foundations::emphasis(ui, foundations::TEXT_BASE))
                .line_height(Some(foundations::TEXT_BASE * foundations::LINE_HEIGHT))
                .color(p.ink),
        )
        .wrap(),
    )
}
