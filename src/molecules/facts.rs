//! A list of names and values.

use crate::a11y::BoundedScope as _;
use crate::foundations;
use egui::{RichText, Role, Ui};

/// Labelled facts about one record, added by the closure given to [`facts`].
pub struct Facts<'u> {
    ui: &'u mut Ui,
}

impl Facts<'_> {
    /// A fact whose value is words.
    pub fn text(&mut self, label: &str, value: &str) {
        self.fact(label, |ui| {
            let words = RichText::new(value)
                .line_height(Some(foundations::TEXT_BASE * foundations::LINE_HEIGHT));
            ui.add(egui::Label::new(words).wrap());
        });
    }

    /// A fact whose value `contents` draws, such as an [`atoms::status`](crate::atoms::status).
    /// Text in it is emphasised, with [`foundations::tabular`] figures.
    /// Returns what `contents` returns.
    pub fn fact<R>(&mut self, label: &str, contents: impl FnOnce(&mut Ui) -> R) -> R {
        let p = foundations::palette(self.ui);
        self.ui
            .scope_with_bounds(egui::UiBuilder::new().accessibility_role(Role::Group), |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.scope_with_bounds(egui::UiBuilder::new().accessibility_role(Role::Term), |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(label)
                                .size(foundations::TEXT_SMALL)
                                .line_height(Some(
                                    foundations::TEXT_SMALL * foundations::LINE_HEIGHT,
                                ))
                                .color(p.muted),
                        )
                        .wrap(),
                    );
                });
                ui.scope_with_bounds(
                    egui::UiBuilder::new().accessibility_role(Role::Definition),
                    |ui| {
                        let emphasis = foundations::emphasis(ui, foundations::TEXT_BASE);
                        let font = foundations::tabular(ui, emphasis);
                        let style = ui.style_mut();
                        style.override_font_id = Some(font);
                        style.visuals.override_text_color = Some(p.ink);
                        contents(ui)
                    },
                )
                .inner
            })
            .inner
    }
}

/// A list of labelled facts: each label small and muted, each value
/// emphasised beneath it. It is a description list for assistive
/// technology, each label a term and each value its definition.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{self, Tone};
/// use armature_egui::molecules::facts;
///
/// facts(ui, |list| {
///     list.text("Identifier", "R-001");
///     list.fact("State", |ui| atoms::status(ui, "Available", Tone::Success));
/// });
/// # });
/// ```
pub fn facts<R>(ui: &mut Ui, add: impl FnOnce(&mut Facts<'_>) -> R) -> R {
    // A browser's 1em margin above and below a description list.
    foundations::gap(ui, foundations::TEXT_BASE);
    let inner = ui
        .scope_with_bounds(egui::UiBuilder::new().accessibility_role(Role::DescriptionList), |ui| {
            ui.spacing_mut().item_spacing.y = foundations::SPACE_DETAIL;
            add(&mut Facts { ui })
        })
        .inner;
    foundations::gap(ui, foundations::TEXT_BASE);
    inner
}
