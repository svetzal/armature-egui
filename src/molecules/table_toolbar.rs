//! The search, filters and count above a table.

use super::announcement::announce;
use super::count::group_digits;
use crate::atoms;
use crate::foundations;
use crate::icons::{self, Icon};
use egui::{
    AsIdSalt, FontId, IdSalt, Key, Rect, Response, RichText, Sense, Stroke, Ui, WidgetInfo,
};

/// A search, a polite result count and optional actions above a list or
/// table of records: Armature's `table_toolbar` molecule.
///
/// The search is named by [`TableToolbar::search_label`] for assistive
/// technology and shows a leading search icon. While the query is not
/// empty, a clear button named [`TableToolbar::clear_label`] sits at its
/// trailing end; the search and the clear button are separate Tab stops.
/// Clearing returns the focus to the search. The count reads
/// [`TableToolbar::count_label`] of the total, "1,234 results" by default,
/// in [`foundations::tabular`] figures, and is a polite live region. Actions
/// keep to the trailing end, on the search's line while they fit there and on
/// a line of their own when they do not. A line divides the toolbar from what
/// is below.
///
/// The application owns the query. Each frame it passes the query in, and
/// [`TableToolbarResponse::intent`] says what the person asked for.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::{TableToolbar, TableToolbarIntent};
///
/// let mut query = String::from("bir");
/// let shown = TableToolbar::new("trees").show(ui, &query, 2);
/// match shown.intent {
///     Some(TableToolbarIntent::QueryChanged(text)) => query = text,
///     Some(TableToolbarIntent::Clear) => query.clear(),
///     None => {}
/// }
/// # });
/// ```
#[must_use = "show the toolbar with `show`"]
pub struct TableToolbar<'a> {
    id_salt: IdSalt,
    options: SearchOptions<'a>,
    search_label: &'a str,
    clear_label: &'a str,
    count_label: Box<dyn Fn(usize) -> String + 'a>,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct SearchOptions<'a> {
    pub(crate) delay: std::time::Duration,
    pub(crate) placeholder: &'a str,
    pub(crate) limit: Option<usize>,
}

// HTML maxlength counts UTF-16 units. egui's char_limit counts scalar
// values, so enforce the limit at insertion, including paste and replacement.
struct SearchText {
    value: String,
    limit: Option<usize>,
}

impl egui::TextBuffer for SearchText {
    fn is_mutable(&self) -> bool {
        true
    }

    fn as_str(&self) -> &str {
        &self.value
    }

    fn type_id(&self) -> std::any::TypeId {
        std::any::TypeId::of::<Self>()
    }

    fn delete_char_range(&mut self, range: std::ops::Range<egui::text::CharIndex>) {
        self.value.delete_char_range(range);
    }

    fn insert_text(&mut self, text: &str, index: egui::text::CharIndex) -> usize {
        let Some(limit) = self.limit else {
            return self.value.insert_text(text, index);
        };
        let mut used = self.value.encode_utf16().count();
        for (byte, ch) in text.char_indices() {
            used += ch.len_utf16();
            if used > limit {
                return self.value.insert_text(&text[..byte], index);
            }
        }
        self.value.insert_text(text, index)
    }
}

// Only unreported edits live here. A changed application query supersedes them.
#[derive(Clone, Default)]
struct PendingSearch {
    original: String,
    text: String,
    deadline: f64,
}

impl PendingSearch {
    fn report(self, ui: &Ui, input: &Response, now: f64) -> Option<TableToolbarIntent> {
        if self.deadline <= now || (input.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))) {
            return Some(TableToolbarIntent::QueryChanged(self.text));
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs_f64(self.deadline - now));
        ui.data_mut(|data| data.insert_temp(input.id, self));
        None
    }
}

/// What draws a [`TableToolbar`]'s actions.
pub(crate) type ToolbarActions<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// Armature's name for a toolbar's search.
pub(crate) const SEARCH_LABEL: &str = "Search records";

/// Armature's name for the action that clears a search.
pub(crate) const CLEAR_LABEL: &str = "Clear search";

/// Armature's count of `total` results: "1,234 results".
pub(crate) fn count_label(total: usize) -> String {
    format!("{} results", group_digits(total))
}

/// What the person asked a [`TableToolbar`]'s search to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableToolbarIntent {
    /// The person changed the query to this text.
    QueryChanged(String),
    /// The person pressed the clear button. The focus is already back in
    /// the search; the application empties the query.
    Clear,
}

/// What a [`TableToolbar`] showed and reported this frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableToolbarResponse {
    /// The search input's id, to give it the focus, as a "Clear search"
    /// action elsewhere should.
    pub search: egui::Id,
    /// What the person asked of the search, if anything.
    pub intent: Option<TableToolbarIntent>,
}

impl<'a> TableToolbar<'a> {
    /// A toolbar with Armature's default words.
    pub fn new(id_salt: impl AsIdSalt) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            options: SearchOptions::default(),
            search_label: SEARCH_LABEL,
            clear_label: CLEAR_LABEL,
            count_label: Box::new(count_label),
        }
    }

    /// The search's name for assistive technology. Default "Search records".
    pub fn search_label(mut self, label: &'a str) -> Self {
        self.search_label = label;
        self
    }

    /// Report changes after typing pauses for this duration. Default immediate.
    pub fn search_debounce(mut self, delay: std::time::Duration) -> Self {
        self.options.delay = delay;
        self
    }

    /// A hint shown in the empty field, separate from its accessible name.
    pub fn search_placeholder(mut self, hint: &'a str) -> Self {
        self.options.placeholder = hint;
        self
    }

    /// Limit input in UTF-16 code units, as HTML `maxlength` does.
    pub fn search_maxlength(mut self, limit: usize) -> Self {
        self.options.limit = Some(limit);
        self
    }

    pub(crate) fn search_options(mut self, options: SearchOptions<'a>) -> Self {
        self.options = options;
        self
    }

    /// The clear button's name. Default "Clear search".
    pub fn clear_label(mut self, label: &'a str) -> Self {
        self.clear_label = label;
        self
    }

    /// The count's words for a total, so a translation controls the word
    /// order. Default "1,234 results".
    pub fn count_label(mut self, label: impl Fn(usize) -> String + 'a) -> Self {
        self.count_label = Box::new(label);
        self
    }

    /// Show the toolbar for `query`, counting `total` results.
    pub fn show(self, ui: &mut Ui, query: &str, total: usize) -> TableToolbarResponse {
        self.show_with_actions(ui, query, total, None::<fn(&mut Ui)>)
    }

    /// Show the toolbar with `actions`, such as an export button, at its
    /// trailing end.
    pub fn show_with_actions(
        self,
        ui: &mut Ui,
        query: &str,
        total: usize,
        actions: Option<impl FnOnce(&mut Ui)>,
    ) -> TableToolbarResponse {
        let p = foundations::palette(ui);
        let mut intent = None;
        let mut actions = actions.map(|draw| Box::new(draw) as ToolbarActions<'_>);
        let toolbar = ui.push_id(self.id_salt, |ui| {
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(
                    foundations::margin(foundations::SPACE_4),
                    foundations::margin(foundations::SPACE_2),
                ))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let measured = ui.make_persistent_id("actions");
                    let last: f32 = ui.data(|data| data.get_temp(measured)).unwrap_or_default();
                    let mut width = None;
                    // The actions keep to the trailing end, beside the count
                    // or, when they do not fit there, on a line of their own.
                    let mut trailing = |ui: &mut Ui, draw: ToolbarActions<'_>| {
                        ui.add_space((ui.available_width() - last).max(0.0));
                        let drawn = ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = foundations::SPACE_3;
                            draw(ui);
                        });
                        width = Some(drawn.response.rect.width());
                    };
                    let search = ui
                        .horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = foundations::SPACE_3;
                            let search = self.search(ui, query, &mut intent);
                            let count = (self.count_label)(total);
                            let font = FontId::proportional(foundations::TEXT_SMALL);
                            let shown = ui.label(
                                RichText::new(&count)
                                    .font(foundations::tabular(ui, font))
                                    .color(p.muted),
                            );
                            ui.ctx()
                                .accesskit_node_builder(shown.id, |node| announce(node, &count));
                            if last <= ui.available_width()
                                && let Some(draw) = actions.take()
                            {
                                trailing(ui, draw);
                            }
                            search
                        })
                        .inner;
                    if let Some(draw) = actions.take() {
                        ui.add_space(foundations::SPACE_3 - ui.spacing().item_spacing.y);
                        ui.horizontal(|ui| trailing(ui, draw));
                    }
                    if let Some(width) = width.filter(|width| (width - last).abs() > f32::EPSILON) {
                        ui.data_mut(|data| data.insert_temp(measured, width));
                        ui.ctx().request_discard("table toolbar measured its actions");
                    }
                    search
                })
        });
        let edge = toolbar.inner.response.rect;
        ui.painter().line_segment(
            [edge.left_bottom(), edge.right_bottom()],
            Stroke::new(foundations::BORDER_WIDTH, p.line),
        );
        ui.add_space(foundations::BORDER_WIDTH);
        TableToolbarResponse {
            search: toolbar.inner.inner,
            intent,
        }
    }

    fn search_input(
        &self,
        ui: &mut Ui,
        id: egui::Id,
        size: egui::Vec2,
        buffer: &mut SearchText,
    ) -> Response {
        let p = foundations::palette(ui);
        let input = ui
            .allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let inline = foundations::margin(foundations::compact_control(ui));
                ui.add(
                    egui::TextEdit::singleline(buffer)
                        .id(id)
                        .hint_text(egui::RichText::new(self.options.placeholder).color(p.muted))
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
        ui.ctx().accesskit_node_builder(input.id, |node| {
            node.set_label(self.search_label);
            if !self.options.placeholder.is_empty() {
                node.set_placeholder(self.options.placeholder);
            }
        });
        input
    }

    /// The toolbar's search: an input with a leading search icon and, while
    /// the query is not empty, a trailing clear button. Returns the input's id.
    fn search(
        &self,
        ui: &mut Ui,
        query: &str,
        intent: &mut Option<TableToolbarIntent>,
    ) -> egui::Id {
        let p = foundations::palette(ui);
        let id = ui.make_persistent_id("search");
        let size = egui::vec2(
            foundations::SEARCH_WIDTH.min(ui.available_width()),
            foundations::compact_control(ui),
        );
        let pending = ui
            .data_mut(|data| data.remove_temp::<PendingSearch>(id))
            .filter(|edit| edit.original == query);
        let mut deadline = pending.as_ref().map(|edit| edit.deadline);
        let mut buffer = SearchText {
            value: pending.map_or_else(|| query.to_owned(), |edit| edit.text),
            limit: self.options.limit,
        };
        let input = self.search_input(ui, id, size, &mut buffer);
        let text = buffer.value;
        let has_text = !text.is_empty();
        let now = ui.input(|i| i.time);
        if input.changed() {
            deadline = Some(now + self.options.delay.as_secs_f64());
        }
        if let Some(deadline) = deadline {
            *intent = PendingSearch {
                original: query.to_owned(),
                text,
                deadline,
            }
            .report(ui, &input, now);
        }
        let rect = input.rect;
        let icon = egui::Vec2::splat(foundations::TEXT_LARGE);
        icons::paint(
            ui.painter(),
            Rect::from_min_size(
                egui::pos2(rect.left() + foundations::SPACE_DETAIL, rect.center().y - icon.y / 2.0),
                icon,
            ),
            Icon::Search,
            p.muted,
        );
        atoms::focus_ring(ui, &input, p);
        if has_text {
            let target = egui::Vec2::splat(foundations::target_size(ui));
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
            icons::paint(
                ui.painter(),
                Rect::from_center_size(clear_rect.center(), icon),
                Icon::X,
                p.muted,
            );
            atoms::focus_ring(ui, &clear, p);
            if clear.clicked() {
                ui.memory_mut(|memory| memory.request_focus(id));
                ui.data_mut(|data| data.remove::<PendingSearch>(id));
                *intent = Some(TableToolbarIntent::Clear);
            }
        }
        id
    }
}
