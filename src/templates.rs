//! Complete workflows composed from molecules.

use crate::atoms::{self, ButtonVariant};
use crate::foundations;
use crate::molecules::{Field, ListRow, empty_state, expose_heading};
use egui::{Align, AsIdSalt, IdSalt, Layout, RichText, Ui};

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
/// It composes a labelled search [`Field`], one [`ListRow`] per record, an
/// [`empty_state`] when a search finds nothing, and a details region named by
/// its heading. The empty state names the query and offers a "Clear search"
/// action; choosing it clears the query, returns the focus to the search
/// field and leaves the selection alone. With no query and no records the
/// list shows plain words instead. The details sit beside the list when there is room and below it
/// when there is not.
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
/// let intent = ListInspector::new("trees", "Tree details").show(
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
    inspector_title: &'a str,
    search_label: &'a str,
    clear_label: &'a str,
    empty_label: &'a str,
    no_results_title: &'a str,
    no_results_label: Box<dyn Fn(&str) -> String + 'a>,
}

impl<'a> ListInspector<'a> {
    /// A list inspector whose details region is headed `inspector_title`.
    pub fn new(id_salt: impl AsIdSalt, inspector_title: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            inspector_title,
            search_label: "Search records",
            clear_label: "Clear search",
            empty_label: "No records to display.",
            no_results_title: "No matching records",
            no_results_label: Box::new(|query| format!("No records match “{query}”.")),
        }
    }

    /// The search field's label. Default "Search records".
    pub fn search_label(mut self, label: &'a str) -> Self {
        self.search_label = label;
        self
    }

    /// The no-results action that clears the search. Default "Clear search".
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
        let side_by_side = ui.available_width()
            >= foundations::LAYOUT_MIN_WIDTH + foundations::SPACE_4 + foundations::INSPECTOR_WIDTH;
        ui.push_id(self.id_salt, |ui| {
            if side_by_side {
                let height = ui.available_height();
                ui.horizontal_top(|ui| {
                    let list_width =
                        ui.available_width() - foundations::SPACE_4 - foundations::INSPECTOR_WIDTH;
                    let intent = ui
                        .allocate_ui_with_layout(
                            egui::vec2(list_width, height),
                            Layout::top_down(Align::Min),
                            |ui| self.list(ui, query, items, selected, height),
                        )
                        .inner;
                    ui.allocate_ui_with_layout(
                        egui::vec2(foundations::INSPECTOR_WIDTH, height),
                        Layout::top_down(Align::Min),
                        |ui| self.inspector(ui, details, side_by_side),
                    );
                    intent
                })
                .inner
            } else {
                let rows_height = ui.available_height() / 2.0;
                let intent = self.list(ui, query, items, selected, rows_height);
                self.inspector(ui, details, side_by_side);
                intent
            }
        })
        .inner
    }

    fn list<K: Clone + PartialEq + AsIdSalt>(
        &self,
        ui: &mut Ui,
        query: &str,
        items: &[ListItem<'_, K>],
        selected: Option<&K>,
        max_height: f32,
    ) -> Option<ListInspectorIntent<K>> {
        let mut intent = None;
        let mut text = query.to_owned();
        let search = ui.add(Field::new("search", self.search_label, &mut text));
        if search.changed() {
            intent = Some(ListInspectorIntent::QueryChanged(text));
        }
        if items.is_empty() && query.is_empty() {
            ui.label(RichText::new(self.empty_label).size(foundations::TEXT_CONTROL));
        } else if items.is_empty() {
            let explanation = (self.no_results_label)(query);
            let cleared = empty_state(ui, self.no_results_title, &explanation, |ui| {
                atoms::button(ui, self.clear_label, ButtonVariant::Secondary).clicked()
            });
            if cleared {
                ui.memory_mut(|memory| memory.request_focus(search.id));
                intent = Some(ListInspectorIntent::ClearSearch);
            }
        } else {
            egui::ScrollArea::vertical()
                .id_salt("rows")
                .max_height(max_height)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for item in items {
                        let mut row = ListRow::new(("row", &item.key), item.label)
                            .selected(selected == Some(&item.key));
                        if let Some(secondary) = item.secondary {
                            row = row.secondary(secondary);
                        }
                        if ui.add(row).clicked() {
                            intent = Some(ListInspectorIntent::Selected(item.key.clone()));
                        }
                    }
                });
        }
        intent
    }

    /// The details region, divided from the list along its leading edge when
    /// it sits beside the list and along its top edge when it sits below.
    fn inspector(&self, ui: &mut Ui, details: impl FnOnce(&mut Ui), beside: bool) {
        let p = foundations::palette(ui);
        let inset = foundations::margin(foundations::SPACE_PANEL);
        let region = egui::Frame::new().fill(p.canvas).inner_margin(inset).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let heading =
                ui.label(RichText::new(self.inspector_title).size(foundations::TEXT_BASE));
            expose_heading(ui, &heading, self.inspector_title, 2);
            details(ui);
        });
        let rect = region.response.rect;
        let edge = if beside {
            [rect.left_top(), rect.left_bottom()]
        } else {
            [rect.left_top(), rect.right_top()]
        };
        ui.painter()
            .line_segment(edge, egui::Stroke::new(foundations::BORDER_WIDTH, p.line));
    }
}
