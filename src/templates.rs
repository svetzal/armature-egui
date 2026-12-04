//! Complete workflows composed from molecules.

use crate::atoms::{self, ButtonVariant};
use crate::foundations;
use crate::molecules::{ListRow, empty_state, expose_heading};
use egui::{
    Align, AsIdSalt, Color32, FontId, IdSalt, Layout, Rect, RichText, Sense, Stroke, Ui, WidgetInfo,
};

/// One record a [`ListInspector`] lists. The application builds these from
/// its own data, already filtered by the query.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListItem<'a, K> {
    /// The application's identifier for the record. It names the selection
    /// and keeps the row's focus with the record when the list changes.
    pub key: K,
    /// The record's name: the row's label and accessible name.
    pub label: &'a str,
    /// A muted second line that describes the row.
    pub secondary: Option<&'a str>,
}

/// What the person asked a [`ListInspector`] to do. The application applies
/// it to the state it owns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListInspectorIntent<K> {
    /// The search text is now this. Filter the records again.
    QueryChanged(String),
    /// Select the record with this key.
    Selected(K),
    /// Clear the search text. The search field has the focus again.
    ClearSearch,
}

/// A searchable list of records beside the details of the selected one.
///
/// It is Armature's `list_inspector`, drawn on a paper panel. A toolbar holds
/// the search and a count of the results. The search is named "Search
/// records" for assistive technology, with no visible label, and shows a
/// search icon and, while the query is not empty, a clear button. Below the
/// toolbar is a list box named by the list label, with one [`ListRow`]
/// option per record, an [`empty_state`] when a search finds nothing, or
/// plain words when there are no records at all.
///
/// The list box is one Tab stop: Tab lands on the selected row, or the first
/// when none is selected, and Shift+Tab leaves it. Up and Down move to the
/// previous and next row, Home and End to the first and last, without
/// wrapping. The selection follows the focus; Enter and Space also select.
/// The focused row scrolls into view and keeps the focus across redraws. The
/// details region, named by its heading, sits beside the list when the
/// template is at least 704 points wide and below it when it is not.
///
/// The no-results empty state names the query and offers a "Clear search"
/// action. Both clear actions clear the query, return the focus to the search
/// and leave the selection alone. The result count and the selection status
/// ("No record selected." by default) are polite live regions for assistive
/// technology; the selection status is not drawn.
///
/// The application owns the records, the query, the filtering and the
/// selection. Each frame it passes them in, and [`ListInspector::show`]
/// returns what the person asked for. Selection is keyed by record, so it
/// survives searches that hide and show the selected record.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::templates::{ListInspector, ListInspectorIntent, ListItem};
///
/// let records = [(1, "Alder"), (2, "Birch")];
/// let mut query = String::new();
/// let mut selected = None;
///
/// let needle = query.to_lowercase();
/// let items: Vec<_> = records
///     .iter()
///     .filter(|(_, name)| name.to_lowercase().contains(&needle))
///     .map(|&(key, label)| ListItem { key, label, secondary: None })
///     .collect();
/// let intent = ListInspector::new("trees", "Trees").inspector_title("Tree details").show(
///     ui,
///     &query,
///     &items,
///     selected.as_ref(),
///     |ui| {
///         ui.label("Select a tree to see its details.");
///     },
/// );
/// match intent {
///     Some(ListInspectorIntent::QueryChanged(text)) => query = text,
///     Some(ListInspectorIntent::Selected(key)) => selected = Some(key),
///     Some(ListInspectorIntent::ClearSearch) => query.clear(),
///     None => {}
/// }
/// # });
/// ```
#[must_use = "draw the template with `show`"]
pub struct ListInspector<'a> {
    id_salt: IdSalt,
    list_label: &'a str,
    inspector_title: &'a str,
    selection_label: &'a str,
    search_label: &'a str,
    clear_label: &'a str,
    empty_label: &'a str,
    no_results_title: &'a str,
    no_results_label: Box<dyn Fn(&str) -> String + 'a>,
    count_label: Box<dyn Fn(usize) -> String + 'a>,
}

/// Below this width the details stack beneath the list: Armature's `44rem`
/// container query on the inspector workflow.
const STACK_BELOW: f32 = 704.0;

impl<'a> ListInspector<'a> {
    /// A list inspector whose list of records is named `list_label` for
    /// assistive technology, such as "Trees". The other words are Armature's
    /// defaults.
    pub fn new(id_salt: impl AsIdSalt, list_label: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            list_label,
            inspector_title: "Record details",
            selection_label: "No record selected.",
            search_label: "Search records",
            clear_label: "Clear search",
            empty_label: "No records to display.",
            no_results_title: "No matching records",
            no_results_label: Box::new(|query| format!("No records match “{query}”.")),
            count_label: Box::new(|total| format!("{} results", group_digits(total))),
        }
    }

    /// The heading that names the details region. Default "Record details".
    pub fn inspector_title(mut self, title: &'a str) -> Self {
        self.inspector_title = title;
        self
    }

    /// The selection status assistive technology announces when it changes,
    /// such as "Birch selected.". Default "No record selected.".
    pub fn selection_label(mut self, label: &'a str) -> Self {
        self.selection_label = label;
        self
    }

    /// The search's accessible name. Default "Search records".
    pub fn search_label(mut self, label: &'a str) -> Self {
        self.search_label = label;
        self
    }

    /// The name of both actions that clear the search. Default "Clear search".
    pub fn clear_label(mut self, label: &'a str) -> Self {
        self.clear_label = label;
        self
    }

    /// The plain words shown when there are no records and no query.
    /// Default "No records to display.".
    pub fn empty_label(mut self, label: &'a str) -> Self {
        self.empty_label = label;
        self
    }

    /// The title of the empty state shown when a search finds nothing.
    /// Default "No matching records".
    pub fn no_results_title(mut self, title: &'a str) -> Self {
        self.no_results_title = title;
        self
    }

    /// The explanation shown when a search finds nothing, as a function of
    /// the query, so a translation controls the word order. Default
    /// "No records match “query”.".
    pub fn no_results_label(mut self, label: impl Fn(&str) -> String + 'a) -> Self {
        self.no_results_label = Box::new(label);
        self
    }

    /// The result count, as a function of the number of items. Default
    /// "1,234 results", with digits grouped in threes.
    pub fn count_label(mut self, label: impl Fn(usize) -> String + 'a) -> Self {
        self.count_label = Box::new(label);
        self
    }

    /// Draw the list for `query`, the `items` that match it and the
    /// `selected` key; `details` draws the details region's content.
    pub fn show<K: Clone + PartialEq + AsIdSalt>(
        self,
        ui: &mut Ui,
        query: &str,
        items: &[ListItem<'_, K>],
        selected: Option<&K>,
        details: impl FnOnce(&mut Ui),
    ) -> Option<ListInspectorIntent<K>> {
        let p = foundations::palette(ui);
        ui.push_id(self.id_salt, |ui| {
            let status = ui.make_persistent_id("selection-status");
            ui.ctx().accesskit_node_builder(status, |node| {
                announce(node, self.selection_label);
            });
            egui::Frame::new()
                .fill(p.paper)
                .stroke(Stroke::new(foundations::BORDER_WIDTH, p.line))
                .corner_radius(foundations::RADIUS_PANEL)
                .show(ui, |ui| {
                    let width = ui.available_width();
                    if width >= STACK_BELOW {
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            let list = ui.allocate_ui_with_layout(
                                egui::vec2(
                                    width - foundations::INSPECTOR_WIDTH,
                                    ui.available_height(),
                                ),
                                Layout::top_down(Align::Min),
                                |ui| self.list(ui, query, items, selected),
                            );
                            let height = list.response.rect.height();
                            ui.allocate_ui_with_layout(
                                egui::vec2(foundations::INSPECTOR_WIDTH, height),
                                Layout::top_down(Align::Min),
                                |ui| self.inspector(ui, details, height, true),
                            );
                            list.inner
                        })
                        .inner
                    } else {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let intent = self.list(ui, query, items, selected);
                        self.inspector(ui, details, 0.0, false);
                        intent
                    }
                })
                .inner
        })
        .inner
    }

    fn list<K: Clone + PartialEq + AsIdSalt>(
        &self,
        ui: &mut Ui,
        query: &str,
        items: &[ListItem<'_, K>],
        selected: Option<&K>,
    ) -> Option<ListInspectorIntent<K>> {
        let p = foundations::palette(ui);
        ui.spacing_mut().item_spacing.y = 0.0;
        let width = ui.available_width();
        let mut intent = None;
        let toolbar = egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(
                foundations::margin(foundations::SPACE_4),
                foundations::margin(foundations::SPACE_2),
            ))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = foundations::SPACE_3;
                    let search = self.search(ui, query, &mut intent);
                    let count = (self.count_label)(items.len());
                    let shown = ui
                        .label(RichText::new(&count).size(foundations::TEXT_SMALL).color(p.muted));
                    ui.ctx().accesskit_node_builder(shown.id, |node| announce(node, &count));
                    search
                })
                .inner
            });
        let search = toolbar.inner;
        let edge = toolbar.response.rect;
        ui.painter().line_segment(
            [edge.left_bottom(), edge.right_bottom()],
            Stroke::new(foundations::BORDER_WIDTH, p.line),
        );
        ui.add_space(foundations::BORDER_WIDTH);
        let inset = foundations::FOCUS_WIDTH + foundations::FOCUS_OFFSET;
        egui::Frame::new().inner_margin(foundations::margin(inset)).show(ui, |ui| {
            ui.set_width(width - inset * 2.0);
            if items.is_empty() && query.is_empty() {
                ui.add_space(foundations::SPACE_3);
                ui.add(egui::Label::new(
                    RichText::new(self.empty_label)
                        .size(foundations::TEXT_BASE)
                        .line_height(Some(foundations::TEXT_BASE * foundations::LINE_HEIGHT)),
                ));
                ui.add_space(foundations::SPACE_3);
            } else if items.is_empty() {
                let explanation = (self.no_results_label)(query);
                let cleared = empty_state(ui, self.no_results_title, &explanation, |ui| {
                    atoms::button(ui, self.clear_label, ButtonVariant::Secondary).clicked()
                });
                if cleared {
                    ui.memory_mut(|memory| memory.request_focus(search));
                    intent = Some(ListInspectorIntent::ClearSearch);
                }
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("rows")
                    .max_height(foundations::CONTROL_HEIGHT * 12.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        let listbox = egui::UiBuilder::new()
                            .accessibility_role(egui::accesskit::Role::ListBox)
                            .accessibility_label(self.list_label);
                        let chosen = ui.scope_builder(listbox, |ui| rows(ui, items, selected));
                        if let Some(key) = chosen.inner {
                            intent = Some(ListInspectorIntent::Selected(key));
                        }
                    });
            }
        });
        intent
    }

    /// The toolbar's search: an input with a leading search icon and, while
    /// the query is not empty, a trailing clear button. Returns the input's id.
    fn search<K>(
        &self,
        ui: &mut Ui,
        query: &str,
        intent: &mut Option<ListInspectorIntent<K>>,
    ) -> egui::Id {
        let p = foundations::palette(ui);
        let id = ui.make_persistent_id("search");
        let size = egui::vec2(
            foundations::SEARCH_WIDTH.min(ui.available_width()),
            foundations::CONTROL_HEIGHT_COMPACT,
        );
        let mut text = query.to_owned();
        let input = ui
            .allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
                let inline = foundations::margin(foundations::CONTROL_HEIGHT_COMPACT);
                ui.add(
                    egui::TextEdit::singleline(&mut text)
                        .id(id)
                        .font(FontId::proportional(foundations::TEXT_CONTROL))
                        .desired_width(f32::INFINITY)
                        .min_size(size)
                        .align(egui::Align2::LEFT_CENTER)
                        .margin(egui::Margin {
                            left: inline,
                            right: inline,
                            top: foundations::margin(foundations::SPACE_1),
                            bottom: foundations::margin(foundations::SPACE_1),
                        }),
                )
            })
            .inner;
        ui.ctx()
            .accesskit_node_builder(input.id, |node| node.set_label(self.search_label));
        if input.changed() {
            *intent = Some(ListInspectorIntent::QueryChanged(text));
        }
        let rect = input.rect;
        let icon = egui::Vec2::splat(foundations::TEXT_LARGE);
        search_icon(
            ui,
            Rect::from_min_size(
                egui::pos2(rect.left() + foundations::SPACE_DETAIL, rect.center().y - icon.y / 2.0),
                icon,
            ),
            p.muted,
        );
        atoms::focus_ring(ui, &input, p);
        if !query.is_empty() {
            let target = egui::Vec2::splat(foundations::TARGET_SIZE);
            let clear_rect = Rect::from_min_size(
                egui::pos2(
                    rect.right() - foundations::BORDER_WIDTH - target.x,
                    rect.center().y - target.y / 2.0,
                ),
                target,
            );
            let clear = ui.interact(clear_rect, id.with("clear"), Sense::click());
            clear.widget_info(|| {
                WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), self.clear_label)
            });
            if clear.hovered() {
                ui.painter().rect_stroke(
                    clear_rect,
                    foundations::RADIUS_BASE,
                    Stroke::new(foundations::BORDER_WIDTH, p.control_border),
                    egui::StrokeKind::Inside,
                );
            }
            clear_icon(ui, Rect::from_center_size(clear_rect.center(), icon), p.muted);
            atoms::focus_ring(ui, &clear, p);
            if clear.clicked() {
                ui.memory_mut(|memory| memory.request_focus(id));
                *intent = Some(ListInspectorIntent::ClearSearch);
            }
        }
        id
    }

    /// The details region on the canvas surface, divided from the list along
    /// its leading edge when it sits beside the list and along its top edge
    /// when it sits below. Beside the list it is at least `min_height` tall.
    fn inspector(&self, ui: &mut Ui, details: impl FnOnce(&mut Ui), min_height: f32, beside: bool) {
        let p = foundations::palette(ui);
        let inset = foundations::margin(foundations::SPACE_PANEL);
        // The panel's border sits outside this region, so its corners round
        // one border width less than the panel's.
        let round = foundations::margin(foundations::RADIUS_PANEL - foundations::BORDER_WIDTH);
        #[allow(clippy::cast_sign_loss)]
        let round = round as u8;
        let corners = if beside {
            egui::CornerRadius {
                nw: 0,
                ne: round,
                sw: 0,
                se: round,
            }
        } else {
            egui::CornerRadius {
                nw: 0,
                ne: 0,
                sw: round,
                se: round,
            }
        };
        let region = egui::Frame::new()
            .fill(p.canvas)
            .corner_radius(corners)
            .inner_margin(inset)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let padding = f32::from(inset) * 2.0;
                ui.set_min_height((min_height - padding).max(0.0));
                let heading = ui.label(
                    RichText::new(self.inspector_title)
                        .font(foundations::emphasis(ui, foundations::TEXT_BASE)),
                );
                expose_heading(ui, &heading, self.inspector_title, 2);
                details(ui);
            });
        let rect = region.response.rect;
        let edge = if beside {
            [rect.left_top(), rect.left_bottom()]
        } else {
            [rect.left_top(), rect.right_top()]
        };
        ui.painter().line_segment(edge, Stroke::new(foundations::BORDER_WIDTH, p.line));
    }
}

/// One [`ListRow`] per item, as a single Tab stop with arrow-key movement.
///
/// The Tab stop is the focused row, else the selected row, else the first.
/// Up and Down move the focus one row, Home and End to the first and last,
/// without wrapping, and the selection follows the focus. Several presses in
/// one frame apply in order. Returns the key the person selected, by pointer,
/// Enter, Space or a movement key.
fn rows<K: Clone + PartialEq + AsIdSalt>(
    ui: &mut Ui,
    items: &[ListItem<'_, K>],
    selected: Option<&K>,
) -> Option<K> {
    let salt = |item: &ListItem<'_, K>| IdSalt::new(("row", &item.key));
    // A row's id is its persistent id for the salt it is given.
    let ids: Vec<_> = items
        .iter()
        .map(|item| ui.make_persistent_id(IdSalt::new(salt(item))))
        .collect();
    let focused = ui.memory(|memory| ids.iter().position(|id| memory.has_focus(*id)));
    let moved = focused.and_then(|from| moved_to(ui, from, items.len() - 1));
    if let Some(to) = moved {
        ui.memory_mut(|memory| {
            // The list moves the focus itself; egui must not also move it
            // to the nearest widget in the arrow's direction.
            memory.move_focus(egui::FocusDirection::None);
            memory.request_focus(ids[to]);
        });
    }
    let tab_stop = moved
        .or(focused)
        .or_else(|| items.iter().position(|item| selected == Some(&item.key)))
        .unwrap_or(0);
    let mut chosen = moved.filter(|to| Some(*to) != focused);
    for (index, item) in items.iter().enumerate() {
        let mut row = ListRow::new(salt(item), item.label)
            .selected(selected == Some(&item.key))
            .tab_stop(index == tab_stop);
        if let Some(secondary) = item.secondary {
            row = row.secondary(secondary);
        }
        let response = ui.add(row);
        if response.clicked() {
            response.request_focus();
            chosen = Some(index);
        }
        if moved == Some(index) {
            response.scroll_to_me(None);
        }
    }
    chosen.map(|index| items[index].key.clone())
}

/// The row the movement keys pressed this frame lead to from row `from`,
/// in a list whose last row is `last`, or `None` when none was pressed.
fn moved_to(ui: &Ui, from: usize, last: usize) -> Option<usize> {
    ui.input(|input| {
        input.events.iter().fold(None, |at: Option<usize>, event| {
            let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
            else {
                return at;
            };
            if modifiers.any() {
                return at;
            }
            let here = at.unwrap_or(from);
            match key {
                egui::Key::ArrowUp => Some(here.saturating_sub(1)),
                egui::Key::ArrowDown => Some((here + 1).min(last)),
                egui::Key::Home => Some(0),
                egui::Key::End => Some(last),
                _ => at,
            }
        })
    })
}

/// Make `node` a polite, atomic status that assistive technology announces
/// as `text` whenever `text` changes.
fn announce(node: &mut egui::accesskit::Node, text: &str) {
    use egui::accesskit::{Live, Role};
    node.set_role(Role::Status);
    node.set_label(text);
    node.set_live(Live::Polite);
    node.set_live_atomic();
}

/// `count` with its digits grouped in threes by commas, as Armature counts.
fn group_digits(count: usize) -> String {
    let digits = count.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

/// A magnifying glass, drawn as vectors so no font glyph is needed.
fn search_icon(ui: &Ui, rect: Rect, colour: Color32) {
    let stroke = Stroke::new(1.5, colour);
    let point = |x: f32, y: f32| rect.min + egui::vec2(x * rect.width(), y * rect.height());
    ui.painter().circle_stroke(point(0.44, 0.44), rect.width() * 0.29, stroke);
    ui.painter().line_segment([point(0.66, 0.66), point(0.88, 0.88)], stroke);
}

/// A cross, drawn as vectors so no font glyph is needed.
fn clear_icon(ui: &Ui, rect: Rect, colour: Color32) {
    let stroke = Stroke::new(1.5, colour);
    let point = |x: f32, y: f32| rect.min + egui::vec2(x * rect.width(), y * rect.height());
    ui.painter().line_segment([point(0.25, 0.25), point(0.75, 0.75)], stroke);
    ui.painter().line_segment([point(0.75, 0.25), point(0.25, 0.75)], stroke);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_group_their_digits_in_threes() {
        assert_eq!(group_digits(0), "0");
        assert_eq!(group_digits(999), "999");
        assert_eq!(group_digits(1_234), "1,234");
        assert_eq!(group_digits(50_000), "50,000");
        assert_eq!(group_digits(1_234_567), "1,234,567");
    }
}
