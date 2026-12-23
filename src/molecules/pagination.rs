//! The controls that move through the pages of a list.

use super::announcement::announce;
use super::count::group_digits;
use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::foundations::{self, Palette};
use egui::{FontId, RichText, Role, Stroke, Ui};

/// The page state and words of a [`pagination`]. The application owns the
/// page state; the defaults for the words are Armature's.
#[must_use = "pass the pagination to `pagination`"]
pub struct Pagination<'a> {
    page: usize,
    pages: usize,
    first: usize,
    last: usize,
    total: usize,
    page_size: usize,
    page_sizes: &'a [usize],
    label: &'a str,
    previous_label: &'a str,
    next_label: &'a str,
    page_size_label: &'a str,
    range_label: Box<dyn Fn(usize, usize, usize) -> String + 'a>,
}

impl<'a> Pagination<'a> {
    /// The number of records across every page.
    pub(crate) fn total(&self) -> usize {
        self.total
    }

    /// Page `page` of `pages`, showing records `first` to `last` of `total`.
    /// Pass page 1 of 1 and the range 0 to 0 when there are no results.
    pub fn new(page: usize, pages: usize, first: usize, last: usize, total: usize) -> Self {
        Self {
            page,
            pages,
            first,
            last,
            total,
            page_size: 0,
            page_sizes: &[],
            label: "Table pages",
            previous_label: "Previous",
            next_label: "Next",
            page_size_label: "Records per page",
            range_label: Box::new(|first, last, total| {
                format!("{}–{} of {}", group_digits(first), group_digits(last), group_digits(total))
            }),
        }
    }

    /// Offer these page sizes, with `page_size` chosen, in a labelled select.
    pub fn page_sizes(mut self, page_sizes: &'a [usize], page_size: usize) -> Self {
        self.page_sizes = page_sizes;
        self.page_size = page_size;
        self
    }

    /// The name of the page controls as a group. Default "Table pages".
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    /// The previous-page button's words. Default "Previous".
    pub fn previous_label(mut self, label: &'a str) -> Self {
        self.previous_label = label;
        self
    }

    /// The next-page button's words. Default "Next".
    pub fn next_label(mut self, label: &'a str) -> Self {
        self.next_label = label;
        self
    }

    /// The page-size select's label. Default "Records per page".
    pub fn page_size_label(mut self, label: &'a str) -> Self {
        self.page_size_label = label;
        self
    }

    /// The range, as a function of the first, last and total record numbers,
    /// so a translation controls word order and grouping. Default
    /// "26–50 of 2,000".
    pub fn range_label(mut self, label: impl Fn(usize, usize, usize) -> String + 'a) -> Self {
        self.range_label = Box::new(label);
        self
    }
}

/// What the person asked a [`pagination`] to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaginationIntent {
    /// Show this page.
    Page(usize),
    /// Show this many records on each page.
    PageSize(usize),
}

/// Named page controls with the range they show: Armature's `pagination`.
///
/// The range ("1–25 of 200") is a polite live region. Previous and Next are
/// [`atoms::button`]s, disabled on the first and last page. With page sizes,
/// a select labelled "Records per page" offers them. Each control is its own
/// Tab stop. Returns the page or page size the person chose.
pub fn pagination(ui: &mut Ui, pagination: &Pagination<'_>) -> Option<PaginationIntent> {
    let p = foundations::palette(ui);
    let group = egui::UiBuilder::new()
        .accessibility_role(Role::Navigation)
        .accessibility_label(pagination.label);
    ui.scope_with_bounds(group, |ui| {
        let frame = egui::Frame::new().inner_margin(egui::Margin::symmetric(
            foundations::margin(foundations::SPACE_4),
            foundations::margin(foundations::SPACE_DETAIL),
        ));
        let drawn = frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            let font = FontId::proportional(foundations::TEXT_SMALL);
            ui.style_mut().override_font_id = Some(foundations::tabular(ui, font));
            ui.horizontal(|ui| page_controls(ui, pagination, p)).inner
        });
        let edge = drawn.response.rect;
        ui.painter().line_segment(
            [edge.left_top(), edge.right_top()],
            Stroke::new(foundations::BORDER_WIDTH, p.line),
        );
        drawn.inner
    })
    .inner
}

/// The range, the page-size select, Previous and Next, spread across the
/// row with equal space between them, as Armature's `space-between` does.
/// They are drawn in reading order, so Tab meets them in the order they are
/// read; their widths come from the previous frame.
fn page_controls(ui: &mut Ui, pagination: &Pagination<'_>, p: Palette) -> Option<PaginationIntent> {
    let widths_id = ui.make_persistent_id("pagination-widths");
    let widths: Vec<f32> = ui.data(|data| data.get_temp(widths_id)).unwrap_or_default();
    let gaps = widths.len().saturating_sub(1).max(1);
    // At most four controls: the count is exact as a float.
    #[allow(clippy::cast_precision_loss)]
    let gap = ((ui.available_width() - widths.iter().sum::<f32>()) / gaps as f32)
        .max(foundations::SPACE_3);
    ui.spacing_mut().item_spacing.x = 0.0;
    let mut drawn = Vec::with_capacity(4);
    let mut intent = None;
    let mut item = |ui: &mut Ui, draw: &mut dyn FnMut(&mut Ui)| {
        if !drawn.is_empty() {
            ui.add_space(gap);
        }
        let start = ui.cursor().left();
        draw(ui);
        drawn.push(ui.min_rect().right() - start);
    };
    let range = (pagination.range_label)(pagination.first, pagination.last, pagination.total);
    item(ui, &mut |ui| {
        let shown = ui.label(RichText::new(&range).color(p.muted));
        ui.ctx().accesskit_node_builder(shown.id, |node| announce(node, &range));
    });
    if !pagination.page_sizes.is_empty() {
        item(ui, &mut |ui| {
            if let Some(size) = page_size_select(ui, pagination, p) {
                intent = Some(PaginationIntent::PageSize(size));
            }
        });
    }
    ui.spacing_mut().button_padding.x = foundations::SPACE_DETAIL;
    let pages = [
        (
            pagination.page > 1,
            pagination.previous_label,
            pagination.page.saturating_sub(1),
        ),
        (pagination.page < pagination.pages, pagination.next_label, pagination.page + 1),
    ];
    for (enabled, label, page) in pages {
        item(ui, &mut |ui| {
            let clicked = ui.push_id(label, |ui| page_button(ui, label, enabled)).inner;
            if clicked {
                intent = Some(PaginationIntent::Page(page));
            }
        });
    }
    let changed = drawn.len() != widths.len()
        || drawn.iter().zip(&widths).any(|(now, before)| (now - before).abs() > 0.5);
    if changed {
        ui.data_mut(|data| data.insert_temp(widths_id, drawn));
        ui.ctx().request_discard("pagination controls measured");
    }
    intent
}

/// Previous or Next. A disabled button that has the focus keeps it, so
/// pressing Next onto the last page leaves the focus where it was: it is
/// drawn and reported as disabled, and pressing it does nothing. Returns
/// whether an enabled button was pressed.
fn page_button(ui: &mut Ui, label: &str, enabled: bool) -> bool {
    let id = ui.next_auto_id();
    if enabled {
        return atoms::button(ui, label, atoms::ButtonVariant::Secondary).clicked();
    }
    if ui.memory(|memory| memory.has_focus(id)) {
        ui.add(
            atoms::Button::new(label)
                .variant(atoms::ButtonVariant::Secondary)
                .held_disabled(),
        );
    } else {
        ui.add_enabled_ui(false, |ui| atoms::button(ui, label, atoms::ButtonVariant::Secondary));
    }
    false
}

/// The labelled page-size select.
fn page_size_select(ui: &mut Ui, pagination: &Pagination<'_>, p: Palette) -> Option<usize> {
    let label = ui.label(RichText::new(pagination.page_size_label).color(p.muted));
    ui.add_space(foundations::SPACE_2);
    let choice = pagination.page_sizes.iter().position(|size| *size == pagination.page_size);
    let words: Vec<String> = pagination.page_sizes.iter().map(ToString::to_string).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    atoms::Select::new("page-size", &words, choice.unwrap_or(0))
        .labelled_by(label.id)
        .compact()
        .show(ui)
        .inner
        .map(|index| pagination.page_sizes[index])
}
