//! The top bar.

use crate::a11y::BoundedScope as _;
use crate::foundations;
use egui::{Frame, Margin, RichText, Role, Stroke, Ui, UiBuilder};

/// A band across the top of the page that names where the person is, with
/// the page's actions at its trailing end: Armature's `top_bar` organism.
///
/// The bar is a banner landmark named by `context`, which it shows in small
/// muted text, such as a brand path ("Library / Examples"). `actions` draws
/// the actions and the bar returns what it returns. When the context and the
/// actions do not fit on one line, the actions move to a line of their own
/// under the context.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{self, ButtonVariant};
/// use armature_egui::organisms;
///
/// let activated = organisms::top_bar(ui, "Library / Examples", |ui| {
///     atoms::button(ui, "Activate", ButtonVariant::Secondary).clicked()
/// });
/// # let _ = activated;
/// # });
/// ```
pub fn top_bar<R>(ui: &mut Ui, context: &str, actions: impl FnOnce(&mut Ui) -> R) -> R {
    top_bar_inset(ui, context, foundations::SPACE_SHELL, actions)
}

/// A [`top_bar`] whose context and actions stand `inline` in from its
/// edges, as in the app shell's narrowest layout.
pub(crate) fn top_bar_inset<R>(
    ui: &mut Ui,
    context: &str,
    inline: f32,
    actions: impl FnOnce(&mut Ui) -> R,
) -> R {
    let p = foundations::palette(ui);
    let banner = UiBuilder::new().accessibility_role(Role::Banner).accessibility_label(context);
    ui.scope_with_bounds(banner, |ui| {
        let measured = ui.scope_id().with("actions");
        // The border sits under the bar's padding, in a margin of its own.
        let frame = Frame::new()
            .fill(p.paper)
            .inner_margin(Margin::symmetric(
                foundations::margin(inline),
                foundations::margin(foundations::SPACE_TOP_BAR),
            ))
            .outer_margin(Margin {
                bottom: foundations::margin(foundations::BORDER_WIDTH),
                ..Margin::ZERO
            });
        let shown = frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            let words = RichText::new(context)
                .size(foundations::TEXT_MICRO)
                .line_height(Some(foundations::TEXT_MICRO * foundations::LINE_HEIGHT))
                .color(p.muted);
            let last: f32 = ui.data(|data| data.get_temp(measured)).unwrap_or_default();
            let context_width = ui
                .painter()
                .layout_no_wrap(
                    context.to_owned(),
                    egui::FontId::proportional(foundations::TEXT_MICRO),
                    p.muted,
                )
                .size()
                .x;
            let one_line = context_width + foundations::SPACE_4 + last <= ui.available_width();
            // The actions keep the caller's spacing between them.
            let spacing = ui.spacing().item_spacing;
            let actions = |ui: &mut Ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = spacing;
                    actions(ui)
                })
            };
            let drawn = if one_line {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.label(words);
                    ui.add_space((ui.available_width() - last).max(foundations::SPACE_4));
                    actions(ui)
                })
                .inner
            } else {
                ui.spacing_mut().item_spacing.y = foundations::SPACE_4;
                ui.add(egui::Label::new(words).wrap());
                actions(ui)
            };
            let width = drawn.response.rect.width();
            if (width - last).abs() > f32::EPSILON {
                ui.data_mut(|data| data.insert_temp(measured, width));
                ui.ctx().request_discard("top bar measured its actions");
            }
            drawn.inner
        });
        let edge = shown.response.rect;
        ui.painter().hline(
            edge.x_range(),
            edge.bottom() - foundations::BORDER_WIDTH / 2.0,
            Stroke::new(foundations::BORDER_WIDTH, p.line),
        );
        shown.inner
    })
    .inner
}
