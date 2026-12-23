//! A bordered region with a heading.

use crate::a11y::BoundedScope as _;
use crate::foundations;
use egui::{Align, Layout, RichText, Role, Stroke, Ui};

/// A named region on the paper surface: a level 2 heading with `actions`
/// at its trailing edge, then `contents`.
///
/// Assistive technology meets a region named by the heading. Put loading,
/// empty, invalid and failed states in the contents as words, with a
/// [`crate::molecules::notice`] or an [`atoms::status`](crate::atoms::status). Returns what
/// `actions` and `contents` return.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{self, ButtonVariant, Paragraph};
/// use armature_egui::organisms::panel;
///
/// let (refresh, ()) = panel(
///     ui,
///     "Usage",
///     |ui| atoms::button(ui, "Refresh", ButtonVariant::Secondary).clicked(),
///     |ui| {
///         ui.add(Paragraph::new("Nothing used yet."));
///     },
/// );
/// # });
/// ```
pub fn panel<A, R>(
    ui: &mut Ui,
    heading: &str,
    actions: impl FnOnce(&mut Ui) -> A,
    contents: impl FnOnce(&mut Ui) -> R,
) -> (A, R) {
    let p = foundations::palette(ui);
    let region = egui::UiBuilder::new()
        .accessibility_role(Role::Region)
        .accessibility_label(heading);
    ui.scope_with_bounds(region, |ui| {
        egui::Frame::new()
            .fill(p.paper)
            .stroke(Stroke::new(foundations::BORDER_WIDTH, p.line))
            .corner_radius(foundations::RADIUS_PANEL)
            .inner_margin(foundations::margin(foundations::SPACE_PANEL_CONTENT))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                // The row is as tall as its tallest item, never egui's
                // minimum interaction height. Items centre in the height of
                // the tallest item last frame.
                let row = ui.unique_id().with("heading-row");
                let last = ui.data(|data| data.get_temp::<f32>(row)).unwrap_or_default();
                let interact = ui.spacing().interact_size.y;
                ui.spacing_mut().interact_size.y = last;
                let shown = ui.horizontal(|ui| {
                    ui.spacing_mut().interact_size.y = interact;
                    let title = ui.add(
                        egui::Label::new(
                            RichText::new(heading)
                                .font(foundations::emphasis(ui, foundations::TEXT_HEADING))
                                .line_height(Some(
                                    foundations::TEXT_HEADING * foundations::LINE_HEIGHT,
                                ))
                                .color(p.ink),
                        )
                        .wrap(),
                    );
                    crate::molecules::expose_heading(ui, &title, heading, 2);
                    let acted = ui.with_layout(Layout::right_to_left(Align::Center), actions);
                    (acted.inner, title.rect.height().max(acted.response.rect.height()))
                });
                ui.spacing_mut().interact_size.y = interact;
                let (acted, height) = shown.inner;
                if (height - last).abs() > f32::EPSILON {
                    ui.data_mut(|data| data.insert_temp(row, height));
                    ui.ctx().request_discard("panel heading row height changed");
                }
                foundations::gap(ui, foundations::SPACE_4);
                (acted, contents(ui))
            })
            .inner
    })
    .inner
}
