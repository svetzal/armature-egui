//! The side navigation rail.

use crate::a11y::BoundedScope as _;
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
    footnote: Option<Footnote<'a>>,
    layout: RailLayout,
    fill_height: bool,
}

/// What the rail's footnote holds.
enum Footnote<'a> {
    /// Words.
    Words(&'a str),
    /// Whatever the closure draws.
    Drawn(Box<dyn FnOnce(&mut Ui) + 'a>),
}

/// How the app shell lays out its rail for the shell's width.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum RailLayout {
    /// A column of the brand, caption, links and footnote.
    #[default]
    Column,
    /// A column whose brand title steps down to three quarters of its size,
    /// so a one-word title fits the narrow rail.
    Narrow,
    /// A wrapping row across the top: the brand title, then the links. The
    /// subtitle, caption and footnote hide.
    Row,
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
            layout: RailLayout::Column,
            fill_height: false,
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
        self.footnote = Some(Footnote::Words(footnote));
        self
    }

    /// A footnote that `draw` draws, such as words with a link, in the
    /// footnote's small muted text. It replaces [`SideNav::footnote`].
    pub fn footnote_ui(mut self, draw: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.footnote = Some(Footnote::Drawn(Box::new(draw)));
        self
    }

    /// Lay the rail out for the app shell's width.
    pub(crate) fn layout(mut self, layout: RailLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Fill the available height, with the footnote at the foot of the rail.
    pub(crate) fn fill_height(mut self) -> Self {
        self.fill_height = true;
        self
    }

    /// Draw the rail across the available width.
    pub fn show(mut self, ui: &mut Ui) -> SideNavResponse {
        let p = foundations::palette(ui);
        let row = self.layout == RailLayout::Row;
        let padding = if row {
            Margin::same(foundations::margin(foundations::SPACE_3))
        } else {
            Margin::symmetric(
                foundations::margin(foundations::SPACE_TEXT),
                foundations::margin(foundations::SPACE_6),
            )
        };
        let frame = Frame::new().fill(p.rail_surface).inner_margin(padding);
        let id = ui.make_persistent_id(self.id_salt);
        frame
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                if self.fill_height {
                    ui.set_min_height(ui.available_height());
                }
                ui.spacing_mut().item_spacing = Vec2::new(0.0, foundations::SPACE_RAIL_GAP);
                let home = self.brand(ui, p);
                if let Some(caption) = self.section_label.filter(|_| !row) {
                    inset(ui, foundations::SPACE_DETAIL, foundations::SPACE_DETAIL, |ui| {
                        atoms::eyebrow_in(ui, caption, p.rail_muted)
                    });
                }
                let chosen = self.links(ui, id, p);
                if let Some(footnote) = self.footnote.take().filter(|_| !row) {
                    let at_foot = if self.fill_height {
                        egui::Layout::bottom_up(egui::Align::Min)
                    } else {
                        *ui.layout()
                    };
                    ui.with_layout(at_foot, |ui| {
                        inset(ui, foundations::SPACE_6, 0.0, |ui| match footnote {
                            Footnote::Words(words) => {
                                ui.label(
                                    RichText::new(words)
                                        .size(foundations::TEXT_MICRO)
                                        .line_height(Some(
                                            foundations::TEXT_MICRO * foundations::LINE_HEIGHT,
                                        ))
                                        .color(p.rail_muted),
                                );
                            }
                            Footnote::Drawn(draw) => {
                                ui.style_mut().override_font_id =
                                    Some(egui::FontId::proportional(foundations::TEXT_MICRO));
                                ui.visuals_mut().override_text_color = Some(p.rail_muted);
                                draw(ui);
                            }
                        });
                    });
                }
                SideNavResponse { chosen, home }
            })
            .inner
    }

    /// The navigation landmark and its links: a column, or a wrapping row
    /// of links as wide as their words. Returns the link chosen.
    fn links(&self, ui: &mut Ui, id: Id, p: Palette) -> Option<usize> {
        let nav = UiBuilder::new()
            .accessibility_role(Role::Navigation)
            .accessibility_label(self.label);
        ui.scope_with_bounds(nav, |ui| {
            let row = self.layout == RailLayout::Row;
            let mut chosen = None;
            let mut draw = |ui: &mut Ui| {
                for (index, words) in self.links.iter().enumerate() {
                    let link = id.with(("link", index));
                    let current = self.current == Some(index);
                    if rail_link(ui, link, words, current, !row, p).clicked() {
                        chosen = Some(index);
                    }
                }
            };
            if row {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(foundations::SPACE_RAIL_GAP);
                    draw(ui);
                });
            } else {
                draw(ui);
            }
            chosen
        })
        .inner
    }

    /// Draw the brand, if there is one, with the divider under it. Returns
    /// whether the person activated the home link.
    fn brand(&self, ui: &mut Ui, p: Palette) -> bool {
        if self.title.is_none() && self.subtitle.is_none() {
            return false;
        }
        let row = self.layout == RailLayout::Row;
        if row && self.title.is_none() {
            return false;
        }
        let below = if row { 0.0 } else { foundations::SPACE_6 };
        let shown = inset(ui, 0.0, below, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let (home, indent) = match self.title {
                Some(title) => self.brand_title(ui, title, p),
                None => (false, 0.0),
            };
            if let Some(subtitle) = self.subtitle.filter(|_| !row) {
                let mut beside_mark = ui.available_rect_before_wrap();
                beside_mark.min.x += indent;
                ui.scope_with_bounds(UiBuilder::new().max_rect(beside_mark), |ui| {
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
        if row {
            return shown.inner;
        }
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
        let size = if self.layout == RailLayout::Narrow {
            foundations::TEXT_BRAND * 0.75
        } else {
            foundations::TEXT_BRAND
        };
        let format = egui::TextFormat {
            font_id: foundations::emphasis(ui, size),
            extra_letter_spacing: foundations::TRACKING_BRAND,
            line_height: Some(size * foundations::LINE_HEIGHT),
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
/// emphasis, at least [`foundations::TARGET_ENHANCED`] tall, across the rail
/// when it `fill`s and as wide as its words otherwise.
fn rail_link(ui: &mut Ui, id: Id, words: &str, current: bool, fill: bool, p: Palette) -> Response {
    let (font, colour) = if current {
        (foundations::emphasis(ui, foundations::TEXT_BASE), p.rail_current_text)
    } else {
        (egui::FontId::proportional(foundations::TEXT_BASE), p.rail_text)
    };
    let padding = Vec2::new(foundations::SPACE_3, foundations::SPACE_NAV);
    let link = nav_link(ui, id, words, current, font, padding, fill);
    let painter = ui.painter();
    if current {
        painter.rect_filled(link.rect, foundations::RADIUS_BASE, p.rail_current_surface);
    }
    if link.response.hovered() {
        painter.rect_stroke(
            link.rect,
            foundations::RADIUS_BASE,
            Stroke::new(foundations::BORDER_WIDTH, p.rail_muted),
            egui::StrokeKind::Inside,
        );
    }
    link.paint_words(ui, padding.x, colour);
    if link.response.has_focus() {
        if current {
            // The current link's ring sits inside its surface, in the
            // colour that contrasts with that surface.
            ui.painter().rect_stroke(
                link.rect,
                foundations::RADIUS_BASE,
                Stroke::new(foundations::FOCUS_WIDTH, p.rail_current_focus),
                egui::StrokeKind::Inside,
            );
        } else {
            atoms::focus_outline(ui, link.rect, foundations::RADIUS_BASE, p.rail_focus);
        }
    }
    link.response
}

/// A navigation link laid out across the available width, ready to paint.
struct NavLink {
    response: Response,
    /// Where to paint the link: its place, moved down while it is pressed.
    rect: Rect,
    words: std::sync::Arc<egui::Galley>,
}

impl NavLink {
    /// Paint the words `inset` in from the link's leading edge, centred down
    /// it, in `ink`.
    fn paint_words(&self, ui: &Ui, inset: f32, ink: egui::Color32) {
        let at =
            egui::pos2(self.rect.left() + inset, self.rect.center().y - self.words.size().y / 2.0);
        ui.painter().galley(at, self.words.clone(), ink);
    }
}

/// Lay out a link named by its `words`, at least
/// [`foundations::TARGET_ENHANCED`] tall with `padding` around the words,
/// marked as the current page when `current`, across the available width
/// when it `fill`s and as wide as its words otherwise. Enter or a click
/// follows it and Space does not, as on the web.
fn nav_link(
    ui: &mut Ui,
    id: Id,
    words: &str,
    current: bool,
    font: egui::FontId,
    padding: Vec2,
    fill: bool,
) -> NavLink {
    let room = ui.available_width();
    let galley = ui.painter().layout(
        words.to_owned(),
        font,
        egui::Color32::PLACEHOLDER,
        room - 2.0 * padding.x,
    );
    let width = if fill {
        room
    } else {
        galley.size().x + 2.0 * padding.x
    };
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
    let drop = if response.is_pointer_button_down_on() {
        foundations::PRESS_OFFSET
    } else {
        0.0
    };
    NavLink {
        rect: rect.translate(Vec2::new(0.0, drop)),
        response,
        words: galley,
    }
}

/// A named group of links in a [`GroupedNav`].
#[derive(Clone, Copy, Debug)]
pub struct NavGroup<'a> {
    /// The group's name, shown above its links and over its options.
    pub label: &'a str,
    /// The words of each link, which name it.
    pub links: &'a [&'a str],
}

/// A link in a [`GroupedNav`]: its group, and its place in the group.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Destination {
    /// The index of the link's group.
    pub group: usize,
    /// The index of the link in its group.
    pub link: usize,
}

/// Grouped navigation links, or on a narrow page a labelled select with a
/// Go button: Armature's `grouped_nav` organism.
///
/// Where it has room, it is a navigation landmark named by its label, with
/// each group's name above its links. Each link is a Tab stop that Enter or
/// a click follows; Space does not, as on the web. The current page's link
/// is marked as the current page.
///
/// Inside a [`crate::layouts::nav_layout`] narrower than 760 points (the
/// app shell's content area is one), the links give way to a picker: a
/// select of the destinations under their group names, labelled by the
/// label, with a prompt as its first option, and a Go button. Changing the
/// select never navigates by itself. Go, or Enter on the closed select,
/// submits the chosen destination, and the focus stays on the control that
/// submitted. A hint under the select describes it.
///
/// [`GroupedNav::show`] returns the destination the person chose. The
/// application owns the current page and the navigation.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::organisms::{Destination, GroupedNav, NavGroup};
///
/// let groups = [NavGroup { label: "Examples", links: &["Overview", "Guidance"] }];
/// let mut current = Destination { group: 0, link: 0 };
/// if let Some(chosen) = GroupedNav::new("components", "Example components", &groups)
///     .current(current)
///     .show(ui)
/// {
///     current = chosen;
/// }
/// # });
/// ```
#[must_use = "show the grouped navigation with `GroupedNav::show`"]
pub struct GroupedNav<'a> {
    id_salt: IdSalt,
    label: &'a str,
    groups: &'a [NavGroup<'a>],
    current: Option<Destination>,
    prompt: &'a str,
    hint: &'a str,
    go_label: &'a str,
}

/// Below this nav layout width a [`GroupedNav`] shows its picker.
const NAV_PICKER_BELOW: f32 = 760.0;

impl<'a> GroupedNav<'a> {
    /// A grouped navigation named `label`, with `groups` of links.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str, groups: &'a [NavGroup<'a>]) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            groups,
            current: None,
            prompt: "Choose a destination",
            hint: "Choose a page, then Go.",
            go_label: "Go",
        }
    }

    /// Mark `destination` as the current page.
    pub fn current(mut self, destination: Destination) -> Self {
        self.current = Some(destination);
        self
    }

    /// The picker's empty first option, instead of "Choose a destination".
    pub fn prompt(mut self, prompt: &'a str) -> Self {
        self.prompt = prompt;
        self
    }

    /// The hint under the picker, instead of "Choose a page, then Go.".
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = hint;
        self
    }

    /// The picker button's words, instead of "Go".
    pub fn go_label(mut self, go_label: &'a str) -> Self {
        self.go_label = go_label;
        self
    }

    /// Draw the links, or the picker on a narrow page. Returns the
    /// destination the person chose this frame.
    pub fn show(self, ui: &mut Ui) -> Option<Destination> {
        let id = ui.make_persistent_id(self.id_salt);
        let narrow =
            crate::layouts::nav_layout_width(ui).is_some_and(|width| width < NAV_PICKER_BELOW);
        if narrow {
            self.picker(ui, id)
        } else {
            self.links(ui, id)
        }
    }

    /// The groups of links, with a line along their trailing edge.
    fn links(&self, ui: &mut Ui, id: Id) -> Option<Destination> {
        let p = foundations::palette(ui);
        let nav = UiBuilder::new()
            .accessibility_role(Role::Navigation)
            .accessibility_label(self.label);
        let shown = ui.scope_with_bounds(nav, |ui| {
            let frame = Frame::new().inner_margin(Margin {
                right: foundations::margin(foundations::SPACE_TEXT),
                ..Margin::ZERO
            });
            frame
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let mut chosen = None;
                    for (group, links) in self.groups.iter().enumerate() {
                        if group > 0 {
                            ui.add_space(foundations::SPACE_4);
                        }
                        group_caption(ui, links.label, p);
                        for (link, words) in links.links.iter().enumerate() {
                            let destination = Destination { group, link };
                            let current = self.current == Some(destination);
                            let link_id = id.with(("link", group, link));
                            if grouped_link(ui, link_id, words, current, p).clicked() {
                                chosen = Some(destination);
                            }
                        }
                    }
                    chosen
                })
                .inner
        });
        let edge = shown.response.rect;
        ui.painter().vline(
            edge.right() - foundations::BORDER_WIDTH / 2.0,
            edge.y_range(),
            Stroke::new(foundations::BORDER_WIDTH, p.line),
        );
        shown.inner
    }

    /// The label, the select with its Go button, and the hint.
    fn picker(&self, ui: &mut Ui, id: Id) -> Option<Destination> {
        let p = foundations::palette(ui);
        let mut options = vec![self.prompt];
        let mut groups = Vec::with_capacity(self.groups.len());
        for group in self.groups {
            let start = options.len();
            options.extend_from_slice(group.links);
            groups.push(atoms::OptionGroup {
                label: group.label,
                options: start..options.len(),
            });
        }
        let destination_at = |index: usize| {
            let mut first = 1;
            self.groups.iter().enumerate().find_map(|(group, links)| {
                let range = first..first + links.links.len();
                first = range.end;
                range.contains(&index).then(|| Destination {
                    group,
                    link: index - range.start,
                })
            })
        };
        let current = (1..options.len())
            .find(|index| {
                self.current.is_some_and(|current| destination_at(*index) == Some(current))
            })
            .unwrap_or(0);
        let pending_id = id.with("pending");
        let pending: usize = ui.data(|data| data.get_temp(pending_id)).unwrap_or(current);
        ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
        let label = ui.label(
            RichText::new(self.label)
                .size(foundations::TEXT_BASE)
                .line_height(Some(foundations::TEXT_BASE * foundations::LINE_HEIGHT))
                .color(p.ink),
        );
        let (select, go) = ui
            .horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = foundations::SPACE_2;
                let go = atoms::Button::new(self.go_label).variant(atoms::ButtonVariant::Secondary);
                let room = ui.available_width() - go.size(ui).x - foundations::SPACE_2;
                let select = ui
                    .allocate_ui(Vec2::new(room, foundations::control_height(ui)), |ui| {
                        atoms::Select::new(id.with("choice"), &options, pending)
                            .labelled_by(label.id)
                            .groups(&groups)
                            .fill()
                            .submits()
                            .show_output(ui)
                    })
                    .inner;
                (select, ui.add(go))
            })
            .inner;
        ui.label(
            RichText::new(self.hint)
                .size(foundations::TEXT_MICRO)
                .line_height(Some(foundations::TEXT_MICRO * foundations::LINE_HEIGHT))
                .color(p.muted),
        );
        ui.ctx().accesskit_node_builder(select.response.id, |node| {
            node.set_description(self.hint);
        });
        let pending = select.choice.unwrap_or(pending);
        ui.data_mut(|data| data.insert_temp(pending_id, pending));
        (select.submitted || go.clicked()).then(|| destination_at(pending)).flatten()
    }
}

/// A group's name above its links: an eyebrow in fine print.
fn group_caption(ui: &mut Ui, label: &str, p: Palette) {
    ui.label(
        RichText::new(label.to_uppercase())
            .font(foundations::emphasis(ui, foundations::TEXT_MICRO))
            .extra_letter_spacing(foundations::TRACKING_BRAND)
            .line_height(Some(foundations::TEXT_MICRO * foundations::LINE_HEIGHT))
            .color(p.muted),
    );
}

/// One link in a group: accent words, or the current page's selected
/// surface, emphasis and cue, at least [`foundations::TARGET_ENHANCED`]
/// tall.
fn grouped_link(ui: &mut Ui, id: Id, words: &str, current: bool, p: Palette) -> Response {
    let font = if current {
        foundations::emphasis(ui, foundations::TEXT_CONTROL)
    } else {
        egui::FontId::proportional(foundations::TEXT_CONTROL)
    };
    let padding = Vec2::new(foundations::SPACE_NAV, foundations::SPACE_INPUT);
    let link = nav_link(ui, id, words, current, font, padding, true);
    let painter = ui.painter();
    if current {
        painter.rect_filled(link.rect, foundations::RADIUS_SMALL, p.selected);
        let cue = Rect::from_min_size(
            link.rect.min,
            Vec2::new(foundations::CUE_WIDTH, link.rect.height()),
        );
        painter.rect_filled(
            cue,
            egui::CornerRadius {
                nw: foundations::margin(foundations::RADIUS_SMALL).unsigned_abs(),
                sw: foundations::margin(foundations::RADIUS_SMALL).unsigned_abs(),
                ..egui::CornerRadius::ZERO
            },
            p.selected_cue,
        );
    } else if link.response.hovered() {
        painter.rect_filled(link.rect, foundations::RADIUS_SMALL, p.hover);
    }
    link.paint_words(ui, padding.x, p.accent);
    if link.response.has_focus() {
        atoms::focus_outline(ui, link.rect, foundations::RADIUS_SMALL, p.focus);
    }
    link.response
}
