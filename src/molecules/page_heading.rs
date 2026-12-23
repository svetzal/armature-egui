//! The heading at the top of a page.

use super::heading::expose_heading;
use crate::atoms;
use crate::foundations::{self, Palette};
use egui::text::LayoutJob;
use egui::{Response, Role, Sense, Ui, WidgetInfo};

/// The words of a [`page_heading`]: its title and optional context.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "pass the heading to `page_heading`"]
pub struct PageHeading<'a> {
    /// The page's title, exposed as a level 1 heading.
    pub title: &'a str,
    /// Context above the title, drawn as an [`atoms::eyebrow`].
    pub eyebrow: Option<&'a str>,
    /// A muted sentence beneath the title.
    pub description: Option<&'a str>,
}

impl<'a> PageHeading<'a> {
    /// A heading with only a title.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            eyebrow: None,
            description: None,
        }
    }

    /// Context above the title.
    pub fn eyebrow(mut self, eyebrow: &'a str) -> Self {
        self.eyebrow = Some(eyebrow);
        self
    }

    /// A muted sentence beneath the title.
    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }
}

/// A page's title, with an optional eyebrow and description, and its actions.
///
/// The title is exposed to assistive technology as a level 1 heading; the
/// eyebrow adds context and is not a heading. `actions` draws the page's
/// actions or status at the trailing edge, and its value is returned. Pass
/// `|_| ()` for a page without actions.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{self, ButtonVariant};
/// use armature_egui::molecules::{PageHeading, page_heading};
///
/// let heading = PageHeading::new("Overview").eyebrow("Library");
/// let add = page_heading(ui, &heading, |ui| {
///     atoms::button(ui, "Add record", ButtonVariant::Primary).clicked()
/// });
/// # let _ = add;
/// # });
/// ```
pub fn page_heading<R>(
    ui: &mut Ui,
    heading: &PageHeading<'_>,
    actions: impl FnOnce(&mut Ui) -> R,
) -> R {
    page_heading_title(ui, heading, actions).1
}

/// Draw a [`page_heading`] and return its title's response with what the
/// actions returned. The title takes the focus only when asked to, as a
/// skip link asks: it is then in the Tab order, with the focus ring, until
/// the focus moves on.
pub(crate) fn page_heading_title<R>(
    ui: &mut Ui,
    heading: &PageHeading<'_>,
    actions: impl FnOnce(&mut Ui) -> R,
) -> (Response, R) {
    let p = foundations::palette(ui);
    ui.horizontal_top(|ui| {
        let title = ui
            .vertical(|ui| {
                ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
                if let Some(eyebrow) = heading.eyebrow {
                    atoms::eyebrow(ui, eyebrow);
                }
                let title = page_title(ui, heading.title, p);
                expose_heading(ui, &title, heading.title, 1);
                if title.has_focus() {
                    atoms::focus_outline(ui, title.rect, 0.0, p.focus);
                }
                if let Some(description) = heading.description {
                    ui.add(atoms::Paragraph::new(description).muted());
                }
                title
            })
            .inner;
        let actions = ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), actions).inner;
        (title, actions)
    })
    .inner
}

/// The page heading's title, wrapped to the available width. It takes the
/// focus only when asked to. While it has the focus it is focusable, so egui
/// keeps the focus there and Tab and Shift+Tab move on from its place.
/// Otherwise it is not, which keeps it out of the Tab order.
fn page_title(ui: &mut Ui, title: &str, p: Palette) -> Response {
    let focused = ui.memory(|memory| memory.has_focus(ui.next_auto_id()));
    let sense = if focused {
        Sense::FOCUSABLE
    } else {
        Sense::hover()
    };
    let font = foundations::emphasis(ui, foundations::TEXT_PAGE_HEADING);
    let mut job = LayoutJob::simple(title.to_owned(), font, p.ink, ui.available_width());
    for section in &mut job.sections {
        section.format.line_height =
            Some(foundations::TEXT_PAGE_HEADING * foundations::LINE_HEIGHT);
    }
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let (rect, response) = ui.allocate_exact_size(galley.size(), sense);
    ui.painter().galley(rect.min, galley, p.ink);
    response.widget_info(|| WidgetInfo::labeled(Role::Heading, true, title));
    response
}
