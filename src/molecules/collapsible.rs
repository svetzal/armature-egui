//! A disclosure button with the content it opens.

use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::foundations;
use egui::{AsIdSalt, Ui};

/// A disclosure button and the content it shows: Armature's `collapsible`
/// molecule, the WAI-ARIA Disclosure pattern.
///
/// The application owns `open`, so a redraw never closes it; a click,
/// Enter or Space on the button flips it, and the focus stays on the button.
/// While open, `contents` draws below the button, indented to its words,
/// with 8 points between its parts, and its value is returned; while
/// closed, it is not drawn and takes no space. The button is one Tab stop;
/// Tab moves on into open content. An accordion is a stack of collapsibles,
/// each its own Tab stop; Armature stacks them flush, so draw them in a
/// [`Ui`] with no vertical item spacing. `id_salt` tells collapsibles apart.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::Paragraph;
/// use armature_egui::molecules::collapsible;
///
/// let mut open = false;
/// collapsible(ui, "shipping", "Shipping", &mut open, |ui| {
///     ui.add(Paragraph::new("Orders leave the warehouse within two working days."));
/// });
/// # });
/// ```
pub fn collapsible<R>(
    ui: &mut Ui,
    id_salt: impl AsIdSalt,
    label: &str,
    open: &mut bool,
    contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let content = ui.make_persistent_id(id_salt).with("content");
    let flush = egui::UiBuilder::new().layout(egui::Layout::top_down(egui::Align::Min));
    ui.scope_with_bounds(flush, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let button = atoms::disclosure(ui, label, *open, content);
        if button.clicked() {
            *open = !*open;
        }
        if !*open {
            return None;
        }
        let margin = egui::Margin {
            left: foundations::margin(atoms::DISCLOSURE_INDENT),
            right: 0,
            top: foundations::margin(foundations::SPACE_2),
            bottom: foundations::margin(foundations::SPACE_2),
        };
        let region = egui::UiBuilder::new()
            .scope_id(content)
            .layout(egui::Layout::top_down(egui::Align::Min));
        let shown = egui::Frame::new().inner_margin(margin).show(ui, |ui| {
            ui.scope_with_bounds(region, |ui| {
                ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
                contents(ui)
            })
            .inner
        });
        Some(shown.inner)
    })
    .inner
}
