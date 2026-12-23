//! The heading of one record, on a page or in an inspector.

use super::heading::expose_heading;
use crate::atoms::{self, Tone};
use crate::foundations;
use egui::{RichText, Stroke, Ui};

/// Draw `add` as an inspector's details, where a [`record_header`] has no
/// inline inset of its own.
pub(crate) fn inspector_details<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let key = inspector_key();
    let outer: Option<bool> = ui.data(|data| data.get_temp(key));
    ui.data_mut(|data| data.insert_temp(key, true));
    let inner = add(ui);
    ui.data_mut(|data| match outer {
        Some(outer) => {
            data.insert_temp(key, outer);
        }
        None => data.remove::<bool>(key),
    });
    inner
}

/// Whether `ui` draws inside an inspector's details.
fn in_inspector(ui: &Ui) -> bool {
    ui.data(|data| data.get_temp(inspector_key())).unwrap_or(false)
}

/// Where [`inspector_details`] marks that an inspector's details draw.
fn inspector_key() -> egui::Id {
    egui::Id::unique("armature_inspector_details")
}

/// The words of a [`record_header`]: the record's title and optional context
/// and status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "pass the header to `record_header`"]
pub struct RecordHeader<'a> {
    /// The record's name, exposed as a level 2 heading.
    pub title: &'a str,
    /// Small muted words beneath the title, such as an identifier.
    pub context: Option<&'a str>,
    /// The record's state in words, drawn as a neutral [`atoms::status`].
    pub status: Option<&'a str>,
}

impl<'a> RecordHeader<'a> {
    /// A header with only a title.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            context: None,
            status: None,
        }
    }

    /// Small muted words beneath the title, such as an identifier.
    pub fn context(mut self, context: &'a str) -> Self {
        self.context = Some(context);
        self
    }

    /// The record's state in words.
    pub fn status(mut self, status: &'a str) -> Self {
        self.status = Some(status);
        self
    }
}

/// The head of one record's details: its title, context and status on the
/// leading side, `actions` on the trailing side, and a divider beneath.
///
/// Returns what `actions` returns. It stands 20 points in from every edge,
/// except in an inspector template's details, where it has no inline inset
/// so it lines up with the details around it, as Armature's does.
pub fn record_header<R>(
    ui: &mut Ui,
    header: &RecordHeader<'_>,
    actions: impl FnOnce(&mut Ui) -> R,
) -> R {
    let p = foundations::palette(ui);
    let block = foundations::margin(foundations::SPACE_PANEL);
    let inline = if in_inspector(ui) { 0 } else { block };
    let shown =
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(inline, block))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let title = ui.add(
                            egui::Label::new(
                                RichText::new(header.title)
                                    .font(foundations::emphasis(ui, foundations::TEXT_HEADING))
                                    .line_height(Some(
                                        foundations::TEXT_HEADING * foundations::LINE_HEIGHT,
                                    ))
                                    .color(p.ink),
                            )
                            .wrap(),
                        );
                        expose_heading(ui, &title, header.title, 2);
                        if let Some(context) = header.context {
                            ui.add_space(foundations::SPACE_1);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(context)
                                        .size(foundations::TEXT_SMALL)
                                        .line_height(Some(
                                            foundations::TEXT_SMALL * foundations::LINE_HEIGHT,
                                        ))
                                        .color(p.muted),
                                )
                                .wrap(),
                            );
                            ui.add_space(foundations::SPACE_1);
                        }
                        if let Some(status) = header.status {
                            atoms::status(ui, status, Tone::Neutral);
                        }
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), actions).inner
                })
                .inner
            });
    let edge = shown.response.rect;
    ui.painter().line_segment(
        [edge.left_bottom(), edge.right_bottom()],
        Stroke::new(foundations::BORDER_WIDTH, p.line),
    );
    ui.add_space(foundations::BORDER_WIDTH);
    shown.inner
}
