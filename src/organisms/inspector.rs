//! The region beside a list that shows the selected record.

use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::foundations;
use egui::{AsIdSalt, IdSalt, RichText, Role, Sense, Stroke, Ui};

/// A region of details beside or below a list or table of records, on the
/// canvas surface: Armature's `inspector` organism.
///
/// It is a complementary landmark named by its heading, `title`, which is a
/// level 2 heading. A line divides it from what sits before it, along its
/// leading edge. It is no Tab stop and never a live region. A skip link
/// moves the focus to it with [`Inspector::focus`]; it then draws the focus
/// ring and stays focusable until the focus moves on, and Tab goes on into
/// the details.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::Paragraph;
/// use armature_egui::organisms::Inspector;
///
/// Inspector::new("details", "Tree details").show(ui, |ui| {
///     ui.add(Paragraph::new("Select a tree to see its details."));
/// });
/// # });
/// ```
#[must_use = "show the inspector with `show`"]
pub struct Inspector<'a> {
    id_salt: IdSalt,
    title: &'a str,
    focus: bool,
    min_height: f32,
    placement: InspectorPlacement,
}

/// Where an [`Inspector`] sits, which sets its divider and rounded corners.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InspectorPlacement {
    /// On its own, divided along its leading edge, with square corners.
    Alone,
    /// Inside an inspector template's panel, beside the list.
    Beside,
    /// Inside an inspector template's panel, below the list.
    Below,
}

impl<'a> Inspector<'a> {
    /// An inspector whose heading is `title`.
    pub fn new(id_salt: impl AsIdSalt, title: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            title,
            focus: false,
            min_height: 0.0,
            placement: InspectorPlacement::Alone,
        }
    }

    /// Give the inspector the focus this frame, as a skip link to the
    /// details does.
    pub fn focus(mut self, focus: bool) -> Self {
        self.focus = focus;
        self
    }

    /// The least height the region takes, such as the height of the list
    /// beside it.
    pub fn min_height(mut self, height: f32) -> Self {
        self.min_height = height;
        self
    }

    /// Place the inspector inside an inspector template's panel.
    pub(crate) fn placement(mut self, placement: InspectorPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Show the region with `details` drawn inside, beneath the heading.
    /// Returns the landmark's response and what `details` returned.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        details: impl FnOnce(&mut Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let p = foundations::palette(ui);
        let inset = foundations::margin(foundations::SPACE_PANEL);
        // Inside a panel the panel's border sits outside this region, so its
        // corners round one border width less than the panel's.
        let round = foundations::margin(foundations::RADIUS_PANEL - foundations::BORDER_WIDTH);
        #[allow(
            clippy::cast_sign_loss,
            reason = "the panel radius is larger than the border width"
        )]
        let round = round as u8;
        let corners = match self.placement {
            InspectorPlacement::Alone => egui::CornerRadius::ZERO,
            InspectorPlacement::Beside => egui::CornerRadius {
                nw: 0,
                ne: round,
                sw: 0,
                se: round,
            },
            InspectorPlacement::Below => egui::CornerRadius {
                nw: 0,
                ne: 0,
                sw: round,
                se: round,
            },
        };
        let id = ui.make_persistent_id(self.id_salt);
        let focused = ui.memory(|memory| memory.has_focus(id));
        let landmark = egui::UiBuilder::new()
            .scope_id(id)
            .accessibility_role(Role::Complementary)
            .sense(if focused {
                Sense::FOCUSABLE
            } else {
                Sense::hover()
            });
        let region = ui.scope_with_bounds(landmark, |ui| {
            if self.focus {
                ui.response().request_focus();
            }
            egui::Frame::new()
                .fill(p.canvas)
                .corner_radius(corners)
                .inner_margin(inset)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let padding = f32::from(inset) * 2.0;
                    ui.set_min_height((self.min_height - padding).max(0.0));
                    let heading = ui.label(
                        RichText::new(self.title)
                            .font(foundations::emphasis(ui, foundations::TEXT_BASE)),
                    );
                    crate::molecules::expose_heading(ui, &heading, self.title, 2);
                    ui.ctx().accesskit_node_builder(id, |node| {
                        node.push_labelled_by(heading.id.accesskit_id());
                    });
                    crate::molecules::inspector_details(ui, details)
                })
                .inner
        });
        let rect = region.response.rect;
        if focused {
            atoms::focus_outline(ui, rect, 0.0, p.focus);
        }
        let edge = if self.placement == InspectorPlacement::Below {
            [rect.left_top(), rect.right_top()]
        } else {
            [rect.left_top(), rect.left_bottom()]
        };
        ui.painter().line_segment(edge, Stroke::new(foundations::BORDER_WIDTH, p.line));
        region
    }
}
