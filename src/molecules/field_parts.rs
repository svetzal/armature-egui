//! The spacing and messages every field shares.

use crate::foundations::{self, Palette};
use egui::{RichText, Ui, accesskit};

/// Armature's field is a grid with `--armature-space-2` between its parts,
/// whatever the spacing of the layout it sits in.
pub(super) fn field_gaps(ui: &mut Ui) {
    ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
}

/// A field's hint and error beneath its control, each on its own lines, and
/// their words as the description of the nodes `described`, which are
/// invalid while there is an error.
pub(crate) fn field_messages(
    ui: &mut Ui,
    described: &[egui::Id],
    hint: Option<&str>,
    error: Option<&str>,
    p: Palette,
) {
    for (text, colour) in [(hint, p.muted), (error, p.error_emphasis)] {
        if let Some(text) = text {
            ui.add(
                egui::Label::new(
                    RichText::new(text)
                        .size(foundations::TEXT_SMALL)
                        .line_height(Some(foundations::TEXT_SMALL * foundations::LINE_HEIGHT))
                        .color(colour),
                )
                .wrap(),
            );
        }
    }
    let description = [hint, error].into_iter().flatten().collect::<Vec<_>>();
    for id in described {
        ui.ctx().accesskit_node_builder(*id, |node| {
            if !description.is_empty() {
                node.set_description(description.join(" "));
            }
            if error.is_some() {
                node.set_invalid(accesskit::Invalid::True);
            }
        });
    }
}
