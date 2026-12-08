//! Armature's breadcrumb: the trail of pages from the top page to the
//! current one, as the APG Breadcrumb.

use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::foundations;
use crate::icons::{self, Icon};
use egui::{AsIdSalt, Id, IdSalt, Rect, Role, Sense, Ui, UiBuilder, accesskit};

/// The trail of pages from the top page to the current one: Armature's
/// `breadcrumb` molecule.
///
/// It is a navigation landmark named "Breadcrumb", holding a list with one
/// item per page. Each page above the current one is a link and a Tab stop,
/// in order, which Enter or a click follows; the current page, last in the
/// trail, is plain words marked as the current page, and not a Tab stop.
/// Muted chevrons between the items are hidden from assistive technology.
/// The trail wraps onto more lines between items, and a long item's words
/// wrap within it; nothing is hidden or cut short. A link is the target
/// size tall but only as wide as its words.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::Breadcrumb;
///
/// let trail = ["Orders", "Order 1042", "Delivery"];
/// if let Some(page) = Breadcrumb::new("trail", &trail).show(ui) {
///     // Go to trail[page].
/// }
/// # });
/// ```
#[must_use = "show the breadcrumb with `show`"]
pub struct Breadcrumb<'a> {
    id_salt: IdSalt,
    trail: &'a [&'a str],
    label: &'a str,
}

impl<'a> Breadcrumb<'a> {
    /// A breadcrumb of `trail`, the pages' words from the top page to the
    /// current one.
    pub fn new(id_salt: impl AsIdSalt, trail: &'a [&'a str]) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            trail,
            label: "Breadcrumb",
        }
    }

    /// The landmark's name. Default "Breadcrumb".
    pub fn label(mut self, words: &'a str) -> Self {
        self.label = words;
        self
    }

    /// Draw the trail. Returns the index in the trail of the page whose link
    /// was followed this frame, if any.
    pub fn show(self, ui: &mut Ui) -> Option<usize> {
        let id = ui.make_persistent_id(self.id_salt);
        let nav = UiBuilder::new()
            .accessibility_role(Role::Navigation)
            .accessibility_label(self.label);
        ui.scope_with_bounds(nav, |ui| {
            let list = UiBuilder::new().accessibility_role(Role::List);
            ui.scope_with_bounds(list, |ui| {
                let width = ui.available_width();
                // A line of the trail is as tall as its items, with no
                // control height beneath them.
                ui.spacing_mut().interact_size.y = 0.0;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                    let current = self.trail.len().saturating_sub(1);
                    let mut followed = None;
                    for (index, words) in self.trail.iter().enumerate() {
                        let item = Item {
                            id: id.with(("page", index)),
                            words,
                            separated: index < current,
                            current: index == current,
                            width,
                        };
                        if item.show(ui) {
                            followed = Some(index);
                        }
                    }
                    followed
                })
                .inner
            })
            .inner
        })
        .inner
    }
}

/// One page of the trail.
struct Item<'a> {
    id: Id,
    words: &'a str,
    /// Whether a chevron follows it, as one follows every page but the
    /// current one.
    separated: bool,
    /// Whether it is the current page, plain words rather than a link.
    current: bool,
    /// The trail's width, which a long item's words wrap within.
    width: f32,
}

impl Item<'_> {
    /// Draw the item, with its chevron after it, as one piece that wraps
    /// onto the next line whole. Returns whether its link was followed.
    fn show(&self, ui: &mut Ui) -> bool {
        let p = foundations::palette(ui);
        let chevron = if self.separated {
            foundations::TEXT_SMALL + foundations::SPACE_1 * 2.0
        } else {
            0.0
        };
        let wrap = (self.width - chevron).max(foundations::TEXT_SMALL);
        let (galley, size) = if self.current {
            let line = foundations::TEXT_BASE * foundations::LINE_HEIGHT;
            let format = egui::TextFormat {
                font_id: foundations::emphasis(ui, foundations::TEXT_BASE),
                color: p.ink,
                line_height: Some(line),
                ..Default::default()
            };
            let mut job = egui::text::LayoutJob::single_section(self.words.to_owned(), format);
            job.wrap.max_width = wrap;
            let galley = ui.painter().layout_job(job);
            let size = egui::vec2(galley.size().x, galley.size().y.max(line));
            (galley, size)
        } else {
            let galley = atoms::link_galley(ui, self.words, wrap);
            let mut size = atoms::link_size(ui, &galley);
            // A link here is as wide as its words, with no minimum width, so
            // the gaps between items are even on every pointer. Words that
            // wrap take the whole line, as a wrapping flex item does, so the
            // chevron ends the line.
            size.x = if galley.rows.len() > 1 {
                wrap
            } else {
                galley.size().x
            };
            (galley, size)
        };
        // The wrapping row places the item, chevron and all, then the item's
        // node is a scope over that place, as Armature's list item holds its
        // link and the chevron after it.
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(chevron + size.x, size.y), Sense::hover());
        let builder = UiBuilder::new().max_rect(rect).accessibility_role(Role::ListItem);
        ui.scope_with_bounds(builder, |ui| {
            ui.allocate_exact_size(rect.size(), Sense::hover());
            let words = Rect::from_min_size(rect.min, size);
            if self.separated {
                let square = foundations::TEXT_SMALL;
                let at = egui::pos2(
                    words.right() + foundations::SPACE_1,
                    rect.center().y - square / 2.0,
                );
                let glyph = Rect::from_min_size(at, egui::Vec2::splat(square));
                icons::paint(ui.painter(), glyph, Icon::ChevronRight, p.muted);
            }
            if self.current {
                self.current_page(ui, words, galley);
                false
            } else {
                let response = ui.interact(words, self.id, Sense::click());
                atoms::finish_link(ui, words, response, galley, self.words).clicked()
            }
        })
        .inner
    }

    /// The current page's words, marked as the current page.
    fn current_page(&self, ui: &mut Ui, rect: Rect, galley: std::sync::Arc<egui::Galley>) {
        let p = foundations::palette(ui);
        let at = egui::pos2(rect.left(), rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(at, galley, p.ink);
        // A node of its own, which takes no click and no focus.
        ui.interact(rect, self.id, Sense::hover());
        ui.ctx().accesskit_node_builder(self.id, |node| {
            // AccessKit keeps static text's words in its value.
            node.set_role(Role::Label);
            node.set_value(self.words);
            node.set_aria_current(accesskit::AriaCurrent::Page);
            node.set_bounds(crate::a11y::bounds(rect));
        });
    }
}
