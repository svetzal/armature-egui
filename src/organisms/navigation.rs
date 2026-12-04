//! The side navigation rail.

use crate::atoms;
use crate::foundations::{self, Palette};
use egui::{
    AsIdSalt, Frame, Id, IdSalt, Margin, Rect, Response, RichText, Role, Sense, Stroke, Ui,
    UiBuilder, Vec2, WidgetInfo, accesskit,
};

/// A named navigation landmark with an optional brand, section caption and
/// footnote, on the rail's dark surface: Armature's `side_nav` organism.
///
/// Each link is named by its words. The application owns the current page:
/// [`SideNav::current`] marks one link as the current page, and
/// [`SideNav::show`] reports in [`SideNavResponse::chosen`] a link the
/// person activated with a click or Enter (Space does not activate a link,
/// as on the web). Each link is a Tab stop.
///
/// The landmark is named "Main" unless [`SideNav::label`] names it; give a
/// second rail in the same window its own name. [`SideNav::title`] and
/// [`SideNav::subtitle`] form the brand, and [`SideNav::section_label`]
/// adds a caption above the links. Each is drawn only when given.
/// [`SideNav::home_link`] makes the title a link to the application's index,
/// named the title followed by " home" unless [`SideNav::home_label`] names
/// it. [`SideNav::mark`] puts a logo before the title,
/// [`foundations::BRAND_MARK_SIZE`] high, in the title's link; the title
/// names the brand, so the mark has no accessible name of its own.
///
/// The brand title wraps only between words; a single word too long for
/// the rail breaks rather than overflow it.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::organisms::SideNav;
///
/// let mut current = 0;
/// let shown = SideNav::new("rail", &["Overview", "Guidance"])
///     .title("Library")
///     .subtitle("Example application")
///     .current(current)
///     .show(ui);
/// if let Some(chosen) = shown.chosen {
///     current = chosen;
/// }
/// # });
/// ```
#[must_use = "show the side navigation with `SideNav::show`"]
pub struct SideNav<'a> {
    id_salt: IdSalt,
    links: &'a [&'a str],
    current: Option<usize>,
    label: &'a str,
    title: Option<&'a str>,
    subtitle: Option<&'a str>,
    section_label: Option<&'a str>,
    home_link: bool,
    home_label: Option<&'a str>,
    mark: Option<egui::Image<'a>>,
    footnote: Option<&'a str>,
}

/// What [`SideNav`] reports in a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SideNavResponse {
    /// The link the person activated this frame.
    pub chosen: Option<usize>,
    /// Whether the person activated the title's home link this frame.
    pub home: bool,
}

impl<'a> SideNav<'a> {
    /// A side navigation with a link for each of `links`.
    pub fn new(id_salt: impl AsIdSalt, links: &'a [&'a str]) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            links,
            current: None,
            label: "Main",
            title: None,
            subtitle: None,
            section_label: None,
            home_link: false,
            home_label: None,
            mark: None,
            footnote: None,
        }
    }

    /// Mark the link at `index` as the current page.
    pub fn current(mut self, index: usize) -> Self {
        self.current = Some(index);
        self
    }

    /// Name the navigation landmark `label` instead of "Main".
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    /// The brand's title, which names the application.
    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    /// A line under the brand's title.
    pub fn subtitle(mut self, subtitle: &'a str) -> Self {
        self.subtitle = Some(subtitle);
        self
    }

    /// A caption above the links.
    pub fn section_label(mut self, section_label: &'a str) -> Self {
        self.section_label = Some(section_label);
        self
    }

    /// Make the title a link to the application's index;
    /// [`SideNavResponse::home`] reports its activation.
    pub fn home_link(mut self) -> Self {
        self.home_link = true;
        self
    }

    /// Name the home link `label` instead of the title followed by " home".
    pub fn home_label(mut self, label: &'a str) -> Self {
        self.home_label = Some(label);
        self
    }

    /// A logo or symbol before the title. It is drawn only with a title.
    pub fn mark(mut self, mark: egui::Image<'a>) -> Self {
        self.mark = Some(mark);
        self
    }

    /// Fine print below the links.
    pub fn footnote(mut self, footnote: &'a str) -> Self {
        self.footnote = Some(footnote);
        self
    }

    /// Draw the rail across the available width.
    pub fn show(self, ui: &mut Ui) -> SideNavResponse {
        let p = foundations::palette(ui);
        let frame = Frame::new().fill(p.rail_surface).inner_margin(Margin::symmetric(
            foundations::margin(foundations::SPACE_TEXT),
            foundations::margin(foundations::SPACE_6),
        ));
        let id = ui.make_persistent_id(self.id_salt);
        frame
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = Vec2::new(0.0, foundations::SPACE_RAIL_GAP);
                let home = self.brand(ui, p);
                if let Some(caption) = self.section_label {
                    inset(ui, foundations::SPACE_DETAIL, foundations::SPACE_DETAIL, |ui| {
                        atoms::eyebrow_in(ui, caption, p.rail_muted)
                    });
                }
                let nav = UiBuilder::new()
                    .accessibility_role(Role::Navigation)
                    .accessibility_label(self.label);
                let chosen = ui
                    .scope_builder(nav, |ui| {
                        let mut chosen = None;
                        for (index, words) in self.links.iter().enumerate() {
                            let link = id.with(("link", index));
                            if rail_link(ui, link, words, self.current == Some(index), p).clicked()
                            {
                                chosen = Some(index);
                            }
                        }
                        chosen
                    })
                    .inner;
                if let Some(footnote) = self.footnote {
                    inset(ui, foundations::SPACE_6, 0.0, |ui| {
                        ui.label(
                            RichText::new(footnote)
                                .size(foundations::TEXT_MICRO)
                                .line_height(Some(
                                    foundations::TEXT_MICRO * foundations::LINE_HEIGHT,
                                ))
                                .color(p.rail_muted),
                        )
                    });
                }
                SideNavResponse { chosen, home }
            })
            .inner
    }

    /// Draw the brand, if there is one, with the divider under it. Returns
    /// whether the person activated the home link.
    fn brand(&self, ui: &mut Ui, p: Palette) -> bool {
        if self.title.is_none() && self.subtitle.is_none() {
            return false;
        }
        let shown = inset(ui, 0.0, foundations::SPACE_6, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let (home, indent) = match self.title {
                Some(title) => self.brand_title(ui, title, p),
                None => (false, 0.0),
            };
            if let Some(subtitle) = self.subtitle {
                let mut beside_mark = ui.available_rect_before_wrap();
                beside_mark.min.x += indent;
                ui.scope_builder(UiBuilder::new().max_rect(beside_mark), |ui| {
                    ui.label(
                        RichText::new(subtitle)
                            .size(foundations::TEXT_SMALL)
                            .line_height(Some(foundations::TEXT_SMALL * foundations::LINE_HEIGHT))
                            .color(p.rail_muted),
                    );
                });
            }
            home
        });
        let edge = ui.min_rect();
        ui.painter().hline(
            edge.x_range(),
            shown.response.rect.bottom(),
            Stroke::new(foundations::BORDER_WIDTH, p.rail_divider),
        );
        ui.add_space(foundations::SPACE_4);
        shown.inner
    }

    /// Draw the title row, with the mark before the title, as the home link
    /// when there is one. Returns whether the link was activated and how far
    /// the title stands in from the row's leading edge.
    fn brand_title(&self, ui: &mut Ui, title: &str, p: Palette) -> (bool, f32) {
        let width = ui.available_width();
        let mark = self.mark.as_ref().map(|mark| {
            let mark =
                mark.clone().fit_to_exact_size(Vec2::new(width, foundations::BRAND_MARK_SIZE));
            let bound = Vec2::new(width, foundations::BRAND_MARK_SIZE);
            let size = mark
                .load_and_calc_size(ui, bound)
                .unwrap_or(Vec2::splat(foundations::BRAND_MARK_SIZE));
            (mark, size)
        });
        let indent = mark.as_ref().map_or(0.0, |(_, size)| size.x + foundations::SPACE_2);
        let format = egui::TextFormat {
            font_id: foundations::emphasis(ui, foundations::TEXT_BRAND),
            extra_letter_spacing: foundations::TRACKING_BRAND,
            line_height: Some(foundations::TEXT_BRAND * foundations::LINE_HEIGHT),
            color: p.rail_text,
            ..Default::default()
        };
        let mut job = egui::text::LayoutJob::single_section(title.to_owned(), format);
        job.wrap.max_width = width - indent;
        let galley = ui.painter().layout_job(job);
        let height = galley.size().y.max(foundations::BRAND_MARK_SIZE);
        let sense = if self.home_link {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(width, height), sense);
        if self.home_link {
            let name = self.home_label.map_or_else(|| format!("{title} home"), str::to_owned);
            response.widget_info(|| WidgetInfo::labeled(Role::Link, ui.is_enabled(), &name));
            atoms::activate_as_link(ui, &mut response);
            response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
        } else {
            response.widget_info(|| WidgetInfo::labeled(Role::Label, ui.is_enabled(), title));
        }
        if let Some((mark, size)) = mark {
            let at = egui::pos2(rect.left(), rect.center().y - size.y / 2.0);
            mark.paint_at(ui, Rect::from_min_size(at, size));
        }
        let at = egui::pos2(rect.left() + indent, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(at, galley, p.rail_text);
        if response.has_focus() {
            atoms::focus_outline(ui, rect, foundations::RADIUS_BASE, p.rail_focus);
        }
        (response.clicked(), indent)
    }
}

/// Draw `add` inset by `--armature-space-3` at the sides, `top` above and
/// `bottom` below.
fn inset<R>(
    ui: &mut Ui,
    top: f32,
    bottom: f32,
    add: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    let side = foundations::margin(foundations::SPACE_3);
    let margin = Margin {
        left: side,
        right: side,
        top: foundations::margin(top),
        bottom: foundations::margin(bottom),
    };
    Frame::new().inner_margin(margin).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui)
    })
}

/// One link in the rail: rail text, or the current page's surface and
/// emphasis, at least [`foundations::TARGET_ENHANCED`] tall.
fn rail_link(ui: &mut Ui, id: Id, words: &str, current: bool, p: Palette) -> Response {
    let (font, ink) = if current {
        (foundations::emphasis(ui, foundations::TEXT_BASE), p.rail_current_text)
    } else {
        (egui::FontId::proportional(foundations::TEXT_BASE), p.rail_text)
    };
    let width = ui.available_width();
    let padding = Vec2::new(foundations::SPACE_3, foundations::SPACE_NAV);
    let galley = ui.painter().layout(words.to_owned(), font, ink, width - 2.0 * padding.x);
    let height = (galley.size().y + 2.0 * padding.y).max(foundations::TARGET_ENHANCED);
    let rect = ui.allocate_space(Vec2::new(width, height)).1;
    let mut response = ui.interact(rect, id, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Link, ui.is_enabled(), words));
    if current {
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_aria_current(accesskit::AriaCurrent::Page);
        });
    }
    atoms::activate_as_link(ui, &mut response);
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let pressed = response.is_pointer_button_down_on();
    let shown = rect.translate(Vec2::new(
        0.0,
        if pressed {
            foundations::PRESS_OFFSET
        } else {
            0.0
        },
    ));
    let painter = ui.painter();
    if current {
        painter.rect_filled(shown, foundations::RADIUS_BASE, p.rail_current_surface);
    }
    if response.hovered() {
        painter.rect_stroke(
            shown,
            foundations::RADIUS_BASE,
            Stroke::new(foundations::BORDER_WIDTH, p.rail_muted),
            egui::StrokeKind::Inside,
        );
    }
    let at = egui::pos2(shown.left() + padding.x, shown.center().y - galley.size().y / 2.0);
    painter.galley(at, galley, ink);
    if response.has_focus() {
        if current {
            // The current link's ring sits inside its surface, in the
            // colour that contrasts with that surface.
            painter.rect_stroke(
                shown,
                foundations::RADIUS_BASE,
                Stroke::new(foundations::FOCUS_WIDTH, p.rail_current_focus),
                egui::StrokeKind::Inside,
            );
        } else {
            atoms::focus_outline(ui, shown, foundations::RADIUS_BASE, p.rail_focus);
        }
    }
    response
}
