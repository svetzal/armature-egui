//! The open options of a select: a listbox popup beneath the control,
//! whose options take clicks while the focus stays on the control.

use crate::a11y::BoundedScope as _;
use crate::atoms::OptionGroup;
use crate::foundations::{self, Palette};
use egui::{Rect, Response, Role, Sense, Stroke, Ui, WidgetInfo};

/// What the open options of a select show.
pub(crate) struct SelectOptions<'a> {
    pub(crate) under: Rect,
    pub(crate) words: &'a [&'a str],
    pub(crate) groups: &'a [OptionGroup<'a>],
    pub(crate) active: usize,
    pub(crate) shown: usize,
    pub(crate) font: &'a egui::FontId,
}

/// The runs of a select's options in list order: each group, named, and
/// each run of options outside a group. The groups are in order and do not
/// overlap.
fn option_runs<'a>(
    len: usize,
    groups: &[OptionGroup<'a>],
) -> Vec<(Option<&'a str>, std::ops::Range<usize>)> {
    let mut runs = Vec::new();
    let mut next = 0;
    for group in groups {
        if group.options.start > next {
            runs.push((None, next..group.options.start));
        }
        runs.push((Some(group.label), group.options.clone()));
        next = group.options.end;
    }
    if next < len {
        runs.push((None, next..len));
    }
    runs
}

/// Where one option of an open select goes: its index, the row's size and
/// how far its words stand in beyond the list's own inset.
struct OptionRow {
    index: usize,
    size: egui::Vec2,
    inset: f32,
}

/// Draw one option of an open select. Returns whether it was clicked.
fn option_row(
    ui: &mut Ui,
    options: &SelectOptions<'_>,
    row: &OptionRow,
    option_id: &impl Fn(usize) -> egui::Id,
    p: Palette,
) -> bool {
    let index = row.index;
    let words = options.words[index];
    let (rect, _) = ui.allocate_exact_size(row.size, Sense::hover());
    // The focus stays on the select: an option is clickable but never a Tab
    // stop.
    let option = ui.interact(rect, option_id(index), Sense::CLICK);
    option.widget_info(|| WidgetInfo::labeled(Role::ListBoxOption, true, words));
    ui.ctx().accesskit_node_builder(option.id, |node| {
        node.set_selected(index == options.shown);
    });
    if index == options.active || option.hovered() {
        ui.painter().rect_filled(rect, foundations::RADIUS_BASE, p.hover);
    }
    let colour = if index == options.shown {
        p.accent
    } else {
        p.ink
    };
    ui.painter().text(
        rect.left_center() + egui::vec2(foundations::SPACE_2 + row.inset, 0.0),
        egui::Align2::LEFT_CENTER,
        words,
        options.font.clone(),
        colour,
    );
    option.clicked()
}

/// The open options in a listbox beneath the select. Returns the option
/// clicked, if any, and the listbox's response.
pub(crate) fn select_options(
    ui: &Ui,
    options: &SelectOptions<'_>,
    option_id: impl Fn(usize) -> egui::Id,
    p: Palette,
) -> (Option<usize>, Response) {
    let mut clicked = None;
    let area = egui::Area::new(option_id(usize::MAX))
        .order(egui::Order::Foreground)
        .fixed_pos(options.under.left_bottom() + egui::vec2(0.0, foundations::SPACE_1))
        .show(ui.ctx(), |ui| {
            let listbox = egui::UiBuilder::new().accessibility_role(Role::ListBox);
            ui.scope_with_bounds(listbox, |ui| {
                egui::Frame::new()
                    .fill(p.paper)
                    .stroke(Stroke::new(foundations::BORDER_WIDTH, p.line))
                    .corner_radius(foundations::RADIUS_BASE)
                    .inner_margin(foundations::SPACE_1)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let size = egui::vec2(
                            options.under.width() - foundations::SPACE_1 * 2.0,
                            foundations::TARGET_SIZE + foundations::SPACE_1,
                        );
                        let mut rows = |ui: &mut Ui, run: std::ops::Range<usize>, inset: f32| {
                            for index in run {
                                let row = OptionRow { index, size, inset };
                                if option_row(ui, options, &row, &option_id, p) {
                                    clicked = Some(index);
                                }
                            }
                        };
                        for (label, run) in option_runs(options.words.len(), options.groups) {
                            let Some(label) = label else {
                                rows(ui, run, 0.0);
                                continue;
                            };
                            let group = egui::UiBuilder::new()
                                .accessibility_role(Role::Group)
                                .accessibility_label(label);
                            ui.scope_with_bounds(group, |ui| {
                                let (heading, _) = ui.allocate_exact_size(size, Sense::hover());
                                ui.painter().text(
                                    heading.left_center() + egui::vec2(foundations::SPACE_2, 0.0),
                                    egui::Align2::LEFT_CENTER,
                                    label,
                                    foundations::emphasis(ui, options.font.size),
                                    p.ink,
                                );
                                rows(ui, run, foundations::SPACE_2);
                            });
                        }
                    });
            });
        });
    (clicked, area.response)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn option_runs_name_each_group_and_keep_the_options_between_them() {
        let groups = [
            OptionGroup {
                label: "Examples",
                options: 1..3,
            },
            OptionGroup {
                label: "Reference",
                options: 3..4,
            },
        ];
        assert_eq!(
            option_runs(5, &groups),
            [
                (None, 0..1),
                (Some("Examples"), 1..3),
                (Some("Reference"), 3..4),
                (None, 4..5)
            ]
        );
        assert_eq!(option_runs(2, &[]), [(None, 0..2)]);
    }
}
