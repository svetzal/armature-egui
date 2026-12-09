//! Single controls and text treatments that compose nothing else.
//!
//! [`Paragraph`] is body text. Use it for your own words inside panels,
//! dialogs, sheets and notices, where [`Ui::label`] would wrap at egui's
//! font height instead of Armature's line height.

use crate::foundations::{self, Palette};
use crate::icons::{self, Glyph};
use crate::keys;
use crate::listbox::{SelectOptions, select_options};
use egui::{
    AsIdSalt, IdSalt, Key, Modifiers, Rect, Response, RichText, Role, Sense, Stroke, Ui,
    WidgetInfo, accesskit,
};

mod meter;
pub use meter::Meter;
mod timestamp;
pub(crate) use timestamp::show_words_in;
pub use timestamp::{Timestamp, TimestampFormat, TimestampWords};

/// The emphasis of a [`button`], as Armature's `button` atom `variant`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    /// The main action of a region: an accent fill.
    #[default]
    Primary,
    /// A supporting action: a paper surface inside a control boundary.
    Secondary,
}

/// A named action: Armature's `button` atom. Its visible words are its
/// accessible name.
///
/// Add it with [`Ui::add`], or use [`button`] for words and a variant alone.
/// The button is at least one compact control tall and draws Armature's
/// focus ring while it has keyboard focus. Enter and Space activate it, as
/// the WAI-ARIA button pattern defines. Check [`Response::clicked`].
///
/// In a disabled [`Ui`] (see [`Ui::add_enabled_ui`]) it takes Armature's
/// disabled treatment for every variant and tone: the canvas surface, muted
/// words and a dashed boundary. It cannot be focused or clicked.
///
/// Set [`Button::busy`] while the action the button started runs: the button
/// keeps its size, colours and name, shows a spinner over its words and
/// reports no click, and it stays a Tab stop that keeps the focus.
///
/// In a layout that justifies across, such as [`Layout::top_down_justified`],
/// a button with words fills the width, as a vertical toolbar's buttons do.
/// An icon-only button keeps its size.
///
/// [`Layout::top_down_justified`]: egui::Layout::top_down_justified
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{Button, Tone};
/// use armature_egui::icons::Icon;
///
/// let add = ui.add(Button::new("Add example").icon(Icon::Plus));
/// let remove = ui.add(Button::new("Remove").tone(Tone::Error));
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use = "add the button with `ui.add(button)`"]
pub struct Button<'a> {
    label: &'a str,
    variant: ButtonVariant,
    tone: Tone,
    icon: Option<Glyph<'a>>,
    trailing_icon: Option<Glyph<'a>>,
    held: bool,
    icon_only: bool,
    pressed: Option<bool>,
    id: Option<egui::Id>,
    busy: bool,
    /// [`Sense::click`], [`Sense::CLICK`] for a button that is not a Tab
    /// stop, or [`Sense::click_and_drag`] for one that drags.
    sense: Sense,
}

impl<'a> Button<'a> {
    /// A primary button named `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            variant: ButtonVariant::Primary,
            tone: Tone::Neutral,
            icon: None,
            trailing_icon: None,
            held: false,
            icon_only: false,
            pressed: None,
            id: None,
            busy: false,
            sense: Sense::click(),
        }
    }

    /// The button's emphasis. Default [`ButtonVariant::Primary`].
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// [`Tone::Error`] marks a destructive action: a primary button takes the
    /// error fill and a secondary one the error words. Its words still say
    /// what it does. Other tones look neutral.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// A decorative glyph before the words: an [`icons::Icon`] or a [`Glyph`].
    pub fn icon(mut self, icon: impl Into<Glyph<'a>>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// A decorative glyph after the words, such as a menu trigger's chevron.
    pub fn trailing_icon(mut self, icon: impl Into<Glyph<'a>>) -> Self {
        self.trailing_icon = Some(icon.into());
        self
    }

    /// Mark the button busy while the action it started runs, and clear it
    /// when the action ends. A busy button keeps its size, its variant's
    /// colours and its name, and shows a spinner centred over its words,
    /// which keep their space unseen. It is reported busy and disabled, stays
    /// a Tab stop that keeps the focus, and reports no click for a pointer,
    /// Enter or Space. The busy state is not announced; report the outcome,
    /// such as with [`crate::molecules::result_notice`].
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Draw the disabled treatment, report the button disabled and never
    /// report a click, while it can still hold the focus: for a control the
    /// contract keeps focusable when it is disabled.
    pub(crate) fn held_disabled(mut self) -> Self {
        self.held = true;
        self
    }

    /// Show the icon alone in a square button, the label naming it only for
    /// assistive technology and as its hover text.
    pub(crate) fn icon_only(mut self) -> Self {
        self.icon_only = true;
        self
    }

    /// Give the button a known id, so its owner can move the focus to it.
    pub(crate) fn id(mut self, id: egui::Id) -> Self {
        self.id = Some(id);
        self
    }

    /// Whether Tab can reach the button. A helper inside another control,
    /// as a combobox's Clear button, takes clicks but not the focus.
    pub(crate) fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.sense = if tab_stop {
            Sense::click()
        } else {
            Sense::CLICK
        };
        self
    }

    /// Let the button be dragged as well as clicked, as a reorderable list's
    /// move button is. A click is still a press and release with no drag.
    pub(crate) fn draggable(mut self) -> Self {
        self.sense = Sense::click_and_drag();
        self
    }

    /// Make the button a toggle in this state: a pressed toggle shows the
    /// selected surface with a marker bar along its lower edge.
    pub(crate) fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    /// The words laid out, the room the glyphs take beside them, and the
    /// button's size.
    fn layout(&self, ui: &Ui) -> (std::sync::Arc<egui::Galley>, f32, egui::Vec2) {
        let font = foundations::emphasis(ui, foundations::TEXT_CONTROL);
        let words = if self.icon_only { "" } else { self.label };
        let galley =
            ui.painter().layout_no_wrap(words.to_owned(), font, egui::Color32::PLACEHOLDER);
        let glyph = foundations::TEXT_LARGE;
        let glyphs = [self.icon, self.trailing_icon].iter().flatten().count();
        #[allow(clippy::cast_precision_loss)]
        let glyph_room = glyphs as f32 * (glyph + foundations::SPACE_CONTROL);
        let line = foundations::TEXT_CONTROL * foundations::LINE_HEIGHT;
        let inset = egui::vec2(
            foundations::SPACE_3 + foundations::BORDER_WIDTH,
            foundations::SPACE_CONTROL + foundations::BORDER_WIDTH,
        );
        let size = if self.icon_only {
            egui::Vec2::splat(foundations::compact_control(ui))
        } else {
            (egui::vec2(galley.size().x + glyph_room, line) + inset * 2.0)
                .max(egui::vec2(foundations::target_size(ui), foundations::compact_control(ui)))
        };
        (galley, glyph_room, size)
    }

    /// The size the button takes, so a row can make room for it.
    pub(crate) fn size(&self, ui: &Ui) -> egui::Vec2 {
        self.layout(ui).2
    }

    /// Paint the button's surface for its state and return the colour of
    /// its words and glyphs.
    fn paint_surface(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        p: Palette,
        enabled: bool,
        hovered: bool,
    ) -> egui::Color32 {
        if enabled {
            let (fill, ink, border) = self.colours(p);
            let fill = if hovered {
                foundations::mix(fill, p.ink, HOVER_MIX)
            } else {
                fill
            };
            painter.rect(
                rect,
                foundations::RADIUS_BASE,
                fill,
                Stroke::new(foundations::BORDER_WIDTH, border),
                egui::StrokeKind::Inside,
            );
            if self.pressed == Some(true) {
                let bar = Rect::from_min_max(
                    egui::pos2(rect.left(), rect.bottom() - foundations::CUE_WIDTH),
                    rect.max,
                );
                painter.rect_filled(
                    bar,
                    egui::CornerRadius {
                        nw: 0,
                        ne: 0,
                        sw: RADIUS_BASE_U8,
                        se: RADIUS_BASE_U8,
                    },
                    border,
                );
            }
            if hovered && (self.variant == ButtonVariant::Secondary || self.pressed == Some(true)) {
                painter.rect_stroke(
                    rect.shrink(foundations::BORDER_WIDTH),
                    foundations::RADIUS_BASE - foundations::BORDER_WIDTH,
                    Stroke::new(foundations::BORDER_WIDTH, border),
                    egui::StrokeKind::Inside,
                );
            }
            ink
        } else {
            painter.rect_filled(rect, foundations::RADIUS_BASE, p.canvas);
            dashed_outline(painter, rect, p.control_border);
            p.muted
        }
    }

    /// The fill, words colour and boundary of an enabled button.
    fn colours(&self, p: Palette) -> (egui::Color32, egui::Color32, egui::Color32) {
        if self.pressed == Some(true) {
            return (p.selected, p.ink, p.selected_cue);
        }
        let error = self.tone == Tone::Error;
        match (self.variant, error) {
            (ButtonVariant::Primary, false) => (p.accent, p.on_accent, p.control_border),
            (ButtonVariant::Primary, true) => (p.error_emphasis, p.on_accent, p.control_border),
            (ButtonVariant::Secondary, false) => (p.paper, p.ink, p.control_border),
            (ButtonVariant::Secondary, true) => (p.paper, p.error_emphasis, p.control_border),
        }
    }
}

impl egui::Widget for Button<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        if self.icon_only && ui.layout().horizontal_justify() {
            // An icon-only button keeps its size, hit area included.
            let natural = ui.layout().with_cross_justify(false);
            return ui.with_layout(natural, |ui| ui.add(self)).inner;
        }
        let p = foundations::palette(ui);
        let enabled = ui.is_enabled() && !self.held;
        let glyph = foundations::TEXT_LARGE;
        let (galley, glyph_room, mut size) = self.layout(ui);
        if !self.icon_only && ui.layout().horizontal_justify() {
            size.x = size.x.max(ui.available_width());
        }
        let (rect, mut response) = match self.id {
            Some(id) => {
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                (rect, ui.interact(rect, id, self.sense))
            }
            None => ui.allocate_exact_size(size, self.sense),
        };
        let acts = enabled && !self.busy;
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(Role::Button, acts, self.label);
            info.selected = self.pressed;
            info
        });
        if self.busy {
            ui.ctx().accesskit_node_builder(response.id, accesskit::Node::set_busy);
        }
        if (self.busy || self.held) && response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::NotAllowed);
        }
        if self.icon_only {
            response = response.on_hover_text(self.label);
        }
        if !acts {
            response.flags.remove(egui::response::Flags::CLICKED);
            response.flags.remove(egui::response::Flags::FAKE_PRIMARY_CLICKED);
        }
        let painter = full_opacity(ui);
        let pressed = acts && response.is_pointer_button_down_on();
        let rect = rect.translate(egui::vec2(
            0.0,
            if pressed {
                foundations::PRESS_OFFSET
            } else {
                0.0
            },
        ));
        let ink = self.paint_surface(&painter, rect, p, enabled, acts && response.hovered());
        if self.busy && enabled {
            paint_ring(ui, &painter, rect.center(), foundations::TEXT_LARGE, ink);
            focus_ring(ui, &response, p);
            return response;
        }
        let content = if self.icon_only {
            glyph
        } else {
            galley.size().x + glyph_room
        };
        let mut x = rect.center().x - content / 2.0;
        let glyph_at = |painter: &egui::Painter, icon: Glyph<'_>, x: &mut f32| {
            let square = Rect::from_min_size(
                egui::pos2(*x, rect.center().y - glyph / 2.0),
                egui::Vec2::splat(glyph),
            );
            icons::paint(painter, square, icon, ink);
            *x += glyph + foundations::SPACE_CONTROL;
        };
        if let Some(icon) = self.icon {
            glyph_at(&painter, icon, &mut x);
        }
        if !self.icon_only {
            let width = galley.size().x;
            painter.galley(egui::pos2(x, rect.center().y - galley.size().y / 2.0), galley, ink);
            x += width + foundations::SPACE_CONTROL;
        }
        if let Some(icon) = self.trailing_icon {
            glyph_at(&painter, icon, &mut x);
        }
        focus_ring(ui, &response, p);
        response
    }
}

/// Armature's spinner ring: a circle `diameter` across, in `colour`, with
/// its upper inline-start quarter cut away, turning once every
/// [`foundations::DURATION_LOOP`] seconds, or standing still when
/// [`foundations::reduced_motion`].
pub(crate) fn paint_ring(
    ui: &Ui,
    painter: &egui::Painter,
    centre: egui::Pos2,
    diameter: f32,
    colour: egui::Color32,
) {
    const STEPS: u16 = 24;
    let width = foundations::BORDER_WIDTH * 2.0;
    let radius = (diameter - width) / 2.0;
    let turn = if foundations::reduced_motion(ui) {
        0.0
    } else {
        let ring = Rect::from_center_size(centre, egui::Vec2::splat(radius * 2.0 + width));
        let speed = std::f64::consts::TAU * f64::from(radius) / foundations::DURATION_LOOP;
        next_animation_frame(ui, ring, speed);
        let time = ui.input(|input| input.time);
        // The fraction of a turn is below one, so f32 holds it closely.
        #[allow(clippy::cast_possible_truncation)]
        let fraction = (time / foundations::DURATION_LOOP).fract() as f32;
        fraction * std::f32::consts::TAU
    };
    // Three quarters drawn, clockwise from the top to the inline start.
    let sweep = std::f32::consts::TAU * 0.75;
    let start = -std::f32::consts::FRAC_PI_2 + turn;
    let points = (0..=STEPS)
        .map(|step| {
            let angle = start + sweep * f32::from(step) / f32::from(STEPS);
            centre + radius * egui::vec2(angle.cos(), angle.sin())
        })
        .collect();
    painter.add(egui::Shape::line(points, Stroke::new(width, colour)));
}

/// A turning ring that says something is loading: Armature's `spinner`
/// atom, a polite status.
///
/// The status is named by its words, "Loading" by default, which are hidden
/// unless [`Spinner::show_label`] shows them beside the ring. The ring is the
/// icon size in the text colour, turns once a second, and stands still when
/// [`foundations::reduced_motion`]. The spinner takes no focus. Inside a
/// button, set [`Button::busy`] instead.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::Spinner;
///
/// ui.add(Spinner::new().label("Loading examples").show_label());
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use = "add the spinner with `ui.add(spinner)`"]
pub struct Spinner<'a> {
    label: &'a str,
    show_label: bool,
}

impl Default for Spinner<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Spinner<'a> {
    /// A spinner named "Loading", its words hidden.
    pub fn new() -> Self {
        Self {
            label: "Loading",
            show_label: false,
        }
    }

    /// The words that name the status. Default "Loading".
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    /// Show the words beside the ring.
    pub fn show_label(mut self) -> Self {
        self.show_label = true;
        self
    }
}

impl egui::Widget for Spinner<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let colour = ui.visuals().text_color();
        let ring = foundations::TEXT_LARGE;
        let words = self.show_label.then(|| {
            ui.painter().layout_no_wrap(
                self.label.to_owned(),
                egui::FontId::proportional(foundations::TEXT_BASE),
                colour,
            )
        });
        let width = words
            .as_ref()
            .map_or(ring, |words| ring + foundations::SPACE_CONTROL + words.size().x);
        let height = words.as_ref().map_or(ring, |words| words.size().y.max(ring));
        let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
        let centre = egui::pos2(rect.left() + ring / 2.0, rect.center().y);
        paint_ring(ui, ui.painter(), centre, foundations::TEXT_LARGE, colour);
        if let Some(words) = words {
            let at = egui::pos2(
                rect.left() + ring + foundations::SPACE_CONTROL,
                rect.center().y - words.size().y / 2.0,
            );
            ui.painter().galley(at, words, colour);
        }
        response.widget_info(|| WidgetInfo::labeled(Role::Status, true, self.label));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_live(accesskit::Live::Polite);
        });
        response
    }
}

/// A labelled progress bar: Armature's `progress` atom, with the
/// progressbar role.
///
/// [`Progress::new`] is indeterminate: a short accent segment moves along
/// the track, or stands at its inline start when
/// [`foundations::reduced_motion`]. [`Progress::value`] makes it determinate:
/// the bar fills to the value out of the maximum, and the value words, the
/// rounded percentage unless [`Progress::value_label`] gives others, stand at
/// the end of the label row and are the bar's value text. The label names
/// the bar. Progress takes no focus and is not a live region; report the
/// outcome with a notice or a toast.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::Progress;
///
/// ui.add(Progress::new("Uploading").value(3.0, 8.0).value_label("3 of 8 files"));
/// ui.add(Progress::new("Preparing the export"));
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use = "add the progress bar with `ui.add(progress)`"]
pub struct Progress<'a> {
    label: &'a str,
    value: Option<(f32, f32)>,
    value_label: Option<&'a str>,
}

impl<'a> Progress<'a> {
    /// Indeterminate progress named `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            value: None,
            value_label: None,
        }
    }

    /// Determinate progress: `value` done out of `max`. A value outside
    /// zero to `max` fills the bar no further than its ends.
    pub fn value(mut self, value: f32, max: f32) -> Self {
        self.value = Some((value, max));
        self
    }

    /// The value words of determinate progress, such as "3 of 8 files".
    /// Default the rounded percentage, such as "40%".
    pub fn value_label(mut self, words: &'a str) -> Self {
        self.value_label = Some(words);
        self
    }

    /// The share done, from zero to one, of determinate progress.
    fn fraction(&self) -> Option<f32> {
        self.value.map(|(value, max)| {
            if max > 0.0 {
                (value / max).clamp(0.0, 1.0)
            } else {
                0.0
            }
        })
    }

    /// The width the progress takes on one line: its label, and its value
    /// words after a gap.
    pub(crate) fn natural_width(&self, ui: &Ui) -> f32 {
        let label = ui
            .painter()
            .layout_no_wrap(
                self.label.to_owned(),
                foundations::emphasis(ui, foundations::TEXT_CONTROL),
                egui::Color32::PLACEHOLDER,
            )
            .size()
            .x;
        let value = self.value_words().map_or(0.0, |words| {
            let font = egui::FontId::proportional(foundations::TEXT_CONTROL);
            let font = foundations::tabular(ui, font);
            foundations::SPACE_2
                + ui.painter().layout_no_wrap(words, font, egui::Color32::PLACEHOLDER).size().x
        });
        label + value
    }

    /// The value words of determinate progress.
    fn value_words(&self) -> Option<String> {
        let (value, max) = self.value?;
        Some(self.value_label.map_or_else(
            || {
                let percent = if max > 0.0 { value / max * 100.0 } else { 0.0 };
                format!("{}%", percent.round())
            },
            str::to_owned,
        ))
    }
}

impl egui::Widget for Progress<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        let width = ui.available_width();
        let line = foundations::TEXT_CONTROL * foundations::LINE_HEIGHT;
        let words = self.value_words().map(|words| {
            let font = egui::FontId::proportional(foundations::TEXT_CONTROL);
            ui.painter().layout_no_wrap(words, foundations::tabular(ui, font), p.muted)
        });
        // The label wraps before the value words, as a browser wraps the
        // first of two flex items.
        let room = words
            .as_ref()
            .map_or(width, |words| width - words.size().x - foundations::SPACE_2);
        let format = egui::TextFormat {
            font_id: foundations::emphasis(ui, foundations::TEXT_CONTROL),
            color: p.ink,
            line_height: Some(line),
            ..Default::default()
        };
        let mut job = egui::text::LayoutJob::single_section(self.label.to_owned(), format);
        job.wrap.max_width = room.max(0.0);
        let label = ui.painter().layout_job(job);
        // A row count is small, so it is exact as a float.
        #[allow(clippy::cast_precision_loss)]
        let lines = label.rows.len().max(1) as f32 * line;
        let height = lines + foundations::SPACE_2 + foundations::SPACE_2;
        let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
        let painter = ui.painter();
        // egui rounds a row to whole points; centre the first in the line.
        let row = label.rows.first().map_or(line, |row| row.rect().height());
        painter.galley(rect.left_top() + egui::vec2(0.0, (line - row) / 2.0), label, p.ink);
        if let Some(galley) = words.clone() {
            let at = egui::pos2(
                rect.right() - galley.size().x,
                rect.top() + (line - galley.size().y) / 2.0,
            );
            painter.galley(at, galley, p.muted);
        }
        let bar = Rect::from_min_max(
            egui::pos2(rect.left(), rect.bottom() - foundations::SPACE_2),
            rect.max,
        );
        painter.rect(
            bar,
            foundations::RADIUS_SMALL,
            p.recessed,
            Stroke::new(foundations::BORDER_WIDTH, p.control_border),
            egui::StrokeKind::Inside,
        );
        let inner = bar.shrink(foundations::BORDER_WIDTH);
        let radius = foundations::RADIUS_SMALL - foundations::BORDER_WIDTH;
        let done = if let Some(fraction) = self.fraction() {
            Rect::from_min_size(inner.min, egui::vec2(inner.width() * fraction, inner.height()))
        } else {
            let segment = inner.width() * INDETERMINATE_SHARE;
            let along = if foundations::reduced_motion(ui) {
                0.0
            } else {
                let travel = f64::from(inner.width() - segment);
                next_animation_frame(ui, bar, travel / foundations::DURATION_LOOP);
                sweep(ui.input(|input| input.time))
            };
            Rect::from_min_size(
                egui::pos2(inner.left() + (inner.width() - segment) * along, inner.top()),
                egui::vec2(segment, inner.height()),
            )
        };
        if done.width() > 0.0 {
            painter.rect_filled(done, radius, p.accent);
        }
        response.widget_info(|| WidgetInfo::labeled(Role::ProgressIndicator, true, self.label));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            if let (Some((value, max)), Some(words)) = (self.value, words) {
                let words = words.text().to_owned();
                node.set_numeric_value(f64::from(value));
                node.set_min_numeric_value(0.0);
                node.set_max_numeric_value(f64::from(max));
                node.set_value(words);
            }
        });
        response
    }
}

/// The share of the track indeterminate progress's segment covers.
const INDETERMINATE_SHARE: f32 = 0.3;

/// The fewest frames a second a looping animation is drawn at.
const SLOWEST_ANIMATION: f64 = 10.0;

/// The most frames a second a looping animation asks for, so a display that
/// offers 120 does not double the work for motion no one can tell apart.
const FASTEST_ANIMATION: f64 = 60.0;

/// The most points a looping animation moves between two frames; at this
/// step a moving edge still reads as smooth.
const ANIMATION_STEP: f64 = 2.0;

/// Ask for the next frame of a looping animation in `rect` that moves at
/// `speed` points a second: as soon as it will have moved
/// [`ANIMATION_STEP`] points, between [`SLOWEST_ANIMATION`] and
/// [`FASTEST_ANIMATION`] times a second, and not while `rect` is out of
/// sight. The spinner's ring, 7 points in radius, moves 44 points a second,
/// so it is drawn about 22 times a second; an indeterminate bar's segment
/// moves faster and is drawn up to 60.
fn next_animation_frame(ui: &Ui, rect: Rect, speed: f64) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let wait = (ANIMATION_STEP / speed).clamp(1.0 / FASTEST_ANIMATION, 1.0 / SLOWEST_ANIMATION);
    ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(wait));
}

/// How far along the track, from zero to one, indeterminate progress's
/// segment stands at `time` seconds: across in one loop duration, then back.
fn sweep(time: f64) -> f32 {
    let phase = (time / foundations::DURATION_LOOP).rem_euclid(2.0);
    let along = if phase <= 1.0 { phase } else { 2.0 - phase };
    // A share from zero to one keeps its value as f32.
    #[allow(clippy::cast_possible_truncation)]
    let along = along as f32;
    along
}

/// A disclosure button that shows or hides the content it controls:
/// Armature's `disclosure` atom. [`crate::molecules::collapsible`] draws its
/// button with it.
///
/// The button spans its row, at least the target size tall, with emphasised
/// ink words after a chevron that points to the inline end while collapsed
/// and down while `expanded`. It is reported expanded or collapsed, and
/// controls `content`, the id of the content's [`Ui`], while expanded. It is
/// one Tab stop; Enter, Space and a click report a click, and the caller
/// flips `expanded`.
pub fn disclosure(ui: &mut Ui, words: &str, expanded: bool, content: egui::Id) -> Response {
    let font = foundations::emphasis(ui, foundations::TEXT_CONTROL);
    disclosure_in(ui, words, expanded, content, font)
}

/// A [`disclosure`] whose words are in `font`, such as a trace step's at
/// the normal weight.
pub(crate) fn disclosure_in(
    ui: &mut Ui,
    words: &str,
    expanded: bool,
    content: egui::Id,
    font: egui::FontId,
) -> Response {
    let p = foundations::palette(ui);
    let enabled = ui.is_enabled();
    let ink = if enabled { p.ink } else { p.muted };
    let wrap = (ui.available_width() - DISCLOSURE_INDENT - foundations::SPACE_2).max(0.0);
    let foundations::TextBlock {
        galley,
        height: lines,
    } = foundations::text_block(ui, words, font, ink, wrap);
    let height = (lines + foundations::SPACE_CONTROL * 2.0).max(foundations::target_size(ui));
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), height), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, words));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_expanded(expanded);
        if expanded {
            node.push_controlled(content.accesskit_id());
        }
    });
    let painter = ui.painter();
    if enabled && response.hovered() {
        painter.rect_filled(rect, foundations::RADIUS_BASE, p.hover);
    }
    let glyph = foundations::TEXT_LARGE;
    let centre = egui::pos2(rect.left() + foundations::SPACE_2 + glyph / 2.0, rect.center().y);
    let toward = if expanded {
        egui::Vec2::DOWN
    } else {
        egui::Vec2::RIGHT
    };
    // The chevron's square turns about the centre of the icon box.
    paint_chevron(painter, centre, toward, ink);
    painter.galley(
        egui::pos2(rect.left() + DISCLOSURE_INDENT, rect.center().y - lines / 2.0),
        galley,
        ink,
    );
    focus_ring(ui, &response, p);
    response
}

/// Where a disclosure's words start, and its content with them: the inline
/// padding, the icon box and the gap after it.
pub(crate) const DISCLOSURE_INDENT: f32 =
    foundations::SPACE_2 + foundations::TEXT_LARGE + foundations::SPACE_CONTROL;

/// `--armature-hover-mix`: how much ink a hovered button's fill takes.
const HOVER_MIX: f32 = 0.05;
/// [`foundations::RADIUS_BASE`] as a corner radius.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
const RADIUS_BASE_U8: u8 = foundations::RADIUS_BASE as u8;

/// A button named `label` with the emphasis `variant`. See [`Button`] for a
/// tone or icons.
pub fn button(ui: &mut Ui, label: &str, variant: ButtonVariant) -> Response {
    ui.add(Button::new(label).variant(variant))
}

/// One action in a menu: Armature's `menu_item` atom, with the `menuitem`
/// role. [`crate::organisms::ActionMenu`] draws its items with it.
///
/// Its words are its name. [`Tone::Error`] marks a destructive action with
/// error words. A disabled item stays focusable, as the menu pattern
/// expects: it is reported disabled, draws muted words and never reports a
/// click. Enter and Space activate an enabled item; check
/// [`Response::clicked`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{MenuItem, Tone};
///
/// if ui.add(MenuItem::new("Remove…").tone(Tone::Error)).clicked() {}
/// ui.add(MenuItem::new("Archive").disabled(true));
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use = "add the item with `ui.add(menu_item)`"]
pub struct MenuItem<'a> {
    label: &'a str,
    tone: Tone,
    disabled: bool,
    id: Option<egui::Id>,
    width: f32,
}

impl<'a> MenuItem<'a> {
    /// An enabled, neutral item named `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            tone: Tone::Neutral,
            disabled: false,
            id: None,
            width: 0.0,
        }
    }

    /// [`Tone::Error`] marks a destructive action. Other tones look neutral.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// A disabled item does nothing but keeps its place in the focus order.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The item's words.
    pub(crate) fn label(&self) -> &'a str {
        self.label
    }

    /// Give the item a known id, so its menu can move the focus to it.
    pub(crate) fn id(mut self, id: egui::Id) -> Self {
        self.id = Some(id);
        self
    }

    /// Make the item at least `width` wide, as wide as its menu's widest.
    pub(crate) fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// How wide the item is with its words on one line.
    pub(crate) fn natural_width(&self, ui: &Ui) -> f32 {
        let font = egui::FontId::proportional(foundations::TEXT_CONTROL);
        let words =
            ui.painter()
                .layout_no_wrap(self.label.to_owned(), font, egui::Color32::PLACEHOLDER);
        words.size().x + foundations::SPACE_3 * 2.0
    }
}

impl egui::Widget for MenuItem<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        let font = egui::FontId::proportional(foundations::TEXT_CONTROL);
        let galley =
            ui.painter()
                .layout_no_wrap(self.label.to_owned(), font, egui::Color32::PLACEHOLDER);
        let height = (foundations::TEXT_CONTROL * foundations::LINE_HEIGHT
            + foundations::SPACE_INPUT * 2.0)
            .max(foundations::target_size(ui));
        let size = egui::vec2(self.natural_width(ui).max(self.width), height);
        let (rect, mut response) = match self.id {
            Some(id) => {
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                (rect, ui.interact(rect, id, Sense::click()))
            }
            None => ui.allocate_exact_size(size, Sense::click()),
        };
        let enabled = ui.is_enabled() && !self.disabled;
        response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, enabled, self.label));
        if !enabled {
            response.flags.remove(egui::response::Flags::CLICKED);
            response.flags.remove(egui::response::Flags::FAKE_PRIMARY_CLICKED);
        }
        let painter = ui.painter();
        let focused = response.has_focus();
        if focused || (enabled && response.hovered()) {
            painter.rect_filled(rect, foundations::RADIUS_SMALL, p.hover);
        }
        let ink = match (enabled, self.tone) {
            (false, _) => p.muted,
            (true, Tone::Error) => p.error_emphasis,
            (true, _) => p.ink,
        };
        let at =
            egui::pos2(rect.left() + foundations::SPACE_3, rect.center().y - galley.size().y / 2.0);
        painter.galley(at, galley, ink);
        if focused {
            painter.rect_stroke(
                rect,
                foundations::RADIUS_SMALL,
                Stroke::new(foundations::FOCUS_WIDTH, p.focus),
                egui::StrokeKind::Inside,
            );
        }
        response
    }
}

/// The tone of feedback in a [`status`] or a [`crate::molecules::notice`]. Tone supports words; it never carries meaning alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    /// Guidance or information.
    #[default]
    Neutral,
    /// Something finished as intended.
    Success,
    /// Something needs attention.
    Warning,
    /// Something failed.
    Error,
}

/// A compact status label: short words in a bordered chip, tinted by tone.
///
/// The words carry the meaning; the tone only supports them, so say
/// "Failed", not just a red chip. It is Armature's `status` atom. It shows
/// state and does nothing else: it is not a Tab stop and cannot be clicked.
pub fn status(ui: &mut Ui, label: &str, tone: Tone) -> Response {
    let p = foundations::palette(ui);
    let (ink, fill) = status_colours(tone, p);
    let font = foundations::emphasis(ui, foundations::TEXT_MICRO);
    let line = font.size * foundations::LINE_HEIGHT;
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, ink);
    let inset = egui::vec2(
        foundations::SPACE_INPUT + foundations::BORDER_WIDTH,
        foundations::SPACE_HALF + foundations::BORDER_WIDTH,
    );
    let size = egui::vec2(galley.size().x, line) + inset * 2.0;
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, label));
    ui.painter().rect(
        rect,
        foundations::RADIUS_SMALL,
        fill,
        Stroke::new(foundations::BORDER_WIDTH, p.line),
        egui::StrokeKind::Inside,
    );
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, ink);
    response
}

/// A badge's text colour and surface for each tone, as Armature's
/// `armature-tone-*` classes pair them.
fn status_colours(tone: Tone, p: Palette) -> (egui::Color32, egui::Color32) {
    match tone {
        Tone::Neutral => (p.ink, p.canvas),
        Tone::Success => (p.success_emphasis, p.success_bg),
        Tone::Warning => (p.warning_emphasis, p.warning_bg),
        Tone::Error => (p.error_emphasis, p.error_bg),
    }
}

/// Words that name a control: Armature's `label` atom, emphasised.
///
/// Pass the returned response's id to the control, as
/// [`Input::labelled_by`] or [`Select::labelled_by`], so assistive
/// technology reads the label as the control's name. When the design already
/// makes a control's purpose plain, skip the label and give the control an
/// accessible name instead.
pub fn label(ui: &mut Ui, text: &str) -> Response {
    let p = foundations::palette(ui);
    ui.add(
        egui::Label::new(
            RichText::new(text)
                .font(foundations::emphasis(ui, foundations::TEXT_BASE))
                .line_height(Some(foundations::TEXT_BASE * foundations::LINE_HEIGHT))
                .color(p.ink),
        )
        .wrap(),
    )
}

/// Body text: words in ink, wrapping at Armature's 1.5 line height, as
/// Armature's panels and app shell set prose.
///
/// The words take the size the [`Ui`] gives text: Armature's base size,
/// or the smaller control size inside a [`crate::molecules::notice`], as a
/// browser's notice sets it.
///
/// egui has no line height for a whole [`Ui`], so [`Ui::label`] wraps its
/// lines at the font's own height, 17 points at Armature's 14 where a
/// browser draws 21. Use a paragraph for your own words inside panels,
/// dialogs, sheets and notices, so they wrap as Armature's do.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::Paragraph;
///
/// ui.add(Paragraph::new("Birch grows well in wet ground."));
/// ui.add(Paragraph::new("Updated an hour ago.").muted());
/// # });
/// ```
#[must_use = "add the paragraph with `ui.add(paragraph)`"]
pub struct Paragraph<'a> {
    text: &'a str,
    muted: bool,
}

impl<'a> Paragraph<'a> {
    /// `text` in ink.
    pub const fn new(text: &'a str) -> Self {
        Self { text, muted: false }
    }

    /// The text in Armature's muted colour, for words that support the
    /// main content, such as a page heading's description.
    pub const fn muted(mut self) -> Self {
        self.muted = true;
        self
    }
}

impl egui::Widget for Paragraph<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        let font = egui::FontSelection::Default.resolve(ui.style());
        let line = font.size * foundations::LINE_HEIGHT;
        let words = RichText::new(self.text)
            .font(font)
            .line_height(Some(line))
            .color(if self.muted { p.muted } else { p.ink });
        ui.add(egui::Label::new(words).wrap())
    }
}

/// How a control ([`Input`], [`Select`], [`MultiSelect`]) is named for
/// assistive technology.
#[derive(Clone, Copy, Debug)]
enum AccessibleName<'a> {
    None,
    LabelledBy(egui::Id),
    Words(&'a str),
}

impl AccessibleName<'_> {
    /// Name the control whose response is `response`.
    fn apply(self, ui: &Ui, response: Response) -> Response {
        match self {
            Self::LabelledBy(label) => response.labelled_by(label),
            Self::Words(name) => {
                ui.ctx().accesskit_node_builder(response.id, |node| node.set_label(name));
                response
            }
            Self::None => response,
        }
    }
}

/// A single-line text control: Armature's `input` atom.
///
/// It fills the width its layout gives it and is one control tall. Name it
/// with a visible [`label`] or an accessible name. Hovering turns its
/// boundary accent; an invalid input has a double-weight error boundary and
/// reports itself invalid. In a disabled [`Ui`] it takes Armature's disabled
/// treatment (canvas surface, muted words, dashed boundary) and is not a Tab
/// stop. For a labelled input with a hint and an error message, use
/// [`crate::molecules::Field`].
#[must_use = "add the input with `ui.add(input)`"]
pub struct Input<'a> {
    id_salt: IdSalt,
    value: &'a mut String,
    name: AccessibleName<'a>,
    placeholder: Option<&'a str>,
    kind: InputType,
    bounds: Bounds<'a>,
    invalid: bool,
    rows: Option<usize>,
    /// Whether Enter leaves a single line with the focus, as in a browser,
    /// where egui's single line gives the focus up.
    enter_keeps_focus: bool,
}

/// An input's `min`, `max` and `step`, as HTML's.
#[derive(Clone, Copy, Debug, Default)]
struct Bounds<'a> {
    min: Option<&'a str>,
    max: Option<&'a str>,
    step: Option<f64>,
}

/// What an [`Input`] holds, as the `type` of Armature's native input: it sets
/// the role assistive technology reports and, for some types, the keys.
///
/// egui draws a date, a time or a date and time in parts, as a browser does,
/// and every other type as a text field. A plain input has no calendar or
/// clock picker; [`crate::organisms::DatePicker`] is a date with a calendar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputType {
    /// Plain text, the default.
    #[default]
    Text,
    /// A password: the characters are hidden.
    Password,
    /// An email address.
    Email,
    /// A web address.
    Url,
    /// A telephone number.
    Tel,
    /// Search words.
    Search,
    /// A number. Up and Down step it by [`Input::step`], one unless set,
    /// within [`Input::min`] and [`Input::max`], when the value is a number.
    Number,
    /// A date, as `2026-12-04`, edited in its parts: year, month and day,
    /// in that order. Each part is a Tab stop. Up and Down change the focused
    /// part and wrap, the year within the years of [`Input::min`] and
    /// [`Input::max`]; digits type into it and move on when it is complete;
    /// Backspace and Delete empty it. While a part is empty, or the parts
    /// make no real date, the value is empty.
    Date,
    /// A time of day on a 24-hour clock, as `14:30` or `14:30:05`, edited in
    /// its parts as [`InputType::Date`] is. It shows seconds when the
    /// value's seconds are not zero, or when [`Input::step`] is not a whole
    /// number of minutes.
    Time,
    /// A date and a time of day, a browser's `datetime-local`, as
    /// `2026-12-04T14:30` or `2026-12-04T14:30:05`, edited in its parts: the
    /// date's, then the time's, as [`InputType::Date`] and
    /// [`InputType::Time`] are. A part wraps without carrying into the next.
    /// The value drops zero seconds.
    DateTime,
}

impl InputType {
    /// The role an input of this type reports.
    fn role(self) -> Role {
        match self {
            Self::Text => Role::TextInput,
            Self::Password => Role::PasswordInput,
            Self::Email => Role::EmailInput,
            Self::Url => Role::UrlInput,
            Self::Tel => Role::PhoneNumberInput,
            Self::Search => Role::SearchInput,
            Self::Number => Role::NumberInput,
            Self::Date => Role::DateInput,
            Self::Time => Role::TimeInput,
            Self::DateTime => Role::DateTimeInput,
        }
    }

    /// Whether `value` lies outside `min` and `max`, as a browser's range
    /// underflow and overflow: a number compared as a number, a date as
    /// `YYYY-MM-DD`, a time as `HH:MM` or `HH:MM:SS` and a date and time as
    /// the two joined by `T`, where no seconds means zero. An empty value, one
    /// that is not of this type, a bound that is not, and the other types
    /// are never out of range.
    ///
    /// ```
    /// use armature_egui::atoms::InputType;
    ///
    /// assert!(InputType::Number.out_of_range("12", Some("1"), Some("10")));
    /// assert!(InputType::Date.out_of_range("2026-01-05", Some("2026-02-01"), None));
    /// assert!(!InputType::Time.out_of_range("9:30", Some("10:00"), None), "not HH:MM");
    /// assert!(!InputType::DateTime.out_of_range("2026-01-05T10:30", None, Some("2026-01-05T10:30:00")));
    /// assert!(!InputType::Time.out_of_range("10:30:00", None, Some("10:30")), "no seconds is zero");
    /// ```
    #[must_use]
    pub fn out_of_range(self, value: &str, min: Option<&str>, max: Option<&str>) -> bool {
        let value = value.trim();
        match self {
            Self::Number => {
                let parse = |text: &str| text.trim().parse::<f64>().ok();
                let Some(number) = parse(value) else {
                    return false;
                };
                min.and_then(parse).is_some_and(|min| number < min)
                    || max.and_then(parse).is_some_and(|max| number > max)
            }
            Self::Date | Self::Time | Self::DateTime => {
                // Well-formed dates and times order as their text does, once
                // a time without seconds has its zero seconds.
                let ordered = |text: &str| {
                    let text = text.trim();
                    self.well_formed(text).then(|| {
                        let short = matches!(self, Self::Time if text.len() == 5)
                            || matches!(self, Self::DateTime if text.len() == 16);
                        if short {
                            format!("{text}:00")
                        } else {
                            text.to_owned()
                        }
                    })
                };
                let Some(value) = ordered(value) else {
                    return false;
                };
                min.and_then(ordered).is_some_and(|min| value < min)
                    || max.and_then(ordered).is_some_and(|max| value > max)
            }
            _ => false,
        }
    }

    /// Whether `text` is a date as `YYYY-MM-DD`, a time as `HH:MM` or
    /// `HH:MM:SS`, or a date and time as the two joined by `T`, for those
    /// types.
    fn well_formed(self, text: &str) -> bool {
        let pattern: &[&str] = match self {
            Self::Date => &["dddd-dd-dd"],
            Self::Time => &["dd:dd", "dd:dd:dd"],
            Self::DateTime => &["dddd-dd-ddTdd:dd", "dddd-dd-ddTdd:dd:dd"],
            _ => &[],
        };
        pattern.iter().any(|pattern| {
            pattern.len() == text.len()
                && pattern.bytes().zip(text.bytes()).all(|(want, got)| match want {
                    b'd' => got.is_ascii_digit(),
                    other => other == got,
                })
        })
    }
}

impl<'a> Input<'a> {
    /// A single-line input that edits `value`.
    pub fn new(id_salt: impl AsIdSalt, value: &'a mut String) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            value,
            name: AccessibleName::None,
            placeholder: None,
            kind: InputType::Text,
            bounds: Bounds::default(),
            invalid: false,
            rows: None,
            enter_keeps_focus: false,
        }
    }

    /// A multiline input of `rows` visible lines that edits `value`:
    /// Armature's `textarea` atom. Enter starts a new line.
    pub fn multiline(id_salt: impl AsIdSalt, value: &'a mut String, rows: usize) -> Self {
        Self {
            rows: Some(rows.max(1)),
            ..Self::new(id_salt, value)
        }
    }

    /// Name the input by a visible label, such as one from [`label`].
    pub fn labelled_by(mut self, label: egui::Id) -> Self {
        self.name = AccessibleName::LabelledBy(label);
        self
    }

    /// Name the input for assistive technology only.
    pub fn accessible_name(mut self, name: &'a str) -> Self {
        self.name = AccessibleName::Words(name);
        self
    }

    /// Example text shown inside the input while it is empty. It never
    /// replaces a label or a hint.
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = Some(placeholder);
        self
    }

    /// Hide the characters, as for a password: [`InputType::Password`].
    pub fn password(self) -> Self {
        self.input_type(InputType::Password)
    }

    /// What the input holds. Default [`InputType::Text`]. A multiline input
    /// is always text.
    pub fn input_type(mut self, kind: InputType) -> Self {
        self.kind = kind;
        self
    }

    /// The least value, as HTML's `min`: a number for a number input, a
    /// date or time for those. Up and Down stop at it, and a value below it
    /// is reported invalid to assistive technology, as a browser reports a
    /// range underflow. Armature draws no error border for it; show an error
    /// with [`InputType::out_of_range`].
    pub fn min(mut self, min: &'a str) -> Self {
        self.bounds.min = Some(min);
        self
    }

    /// The greatest value, as HTML's `max`. As [`Input::min`], above.
    pub fn max(mut self, max: &'a str) -> Self {
        self.bounds.max = Some(max);
        self
    }

    /// How far Up and Down step a number input, as HTML's `step`, counted
    /// from [`Input::min`] or else from zero. Default one; a step that is not
    /// above zero is one.
    ///
    /// For a time, as HTML's, the step is in seconds, and a step that is not
    /// a whole number of minutes shows a seconds part.
    pub fn step(mut self, step: f64) -> Self {
        self.bounds.step = Some(step);
        self
    }

    /// Keep the focus on Enter, where egui's single line gives it up as its
    /// submit, for a control that reports Enter itself.
    pub(crate) fn enter_keeps_focus(mut self) -> Self {
        self.enter_keeps_focus = true;
        self
    }

    /// Mark the value invalid. Say why in words beside the input.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl Input<'_> {
    /// The id the input takes when it is added to `ui`.
    pub(crate) fn id(&self, ui: &Ui) -> egui::Id {
        ui.make_persistent_id(self.id_salt)
    }

    /// What the input holds.
    pub(crate) fn value(&self) -> &str {
        self.value
    }
}

impl egui::Widget for Input<'_> {
    /// Returns the text control's response.
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        let id = self.id(ui);
        let input_type = if self.rows.is_some() {
            InputType::Text
        } else {
            self.kind
        };
        let stepped = input_type == InputType::Number
            && ui.is_enabled()
            && ui.memory(|memory| memory.has_focus(id))
            && step_number(ui, self.value, &NumberRange::of(self.bounds));
        let parts = match (input_type, self.rows) {
            (InputType::Date, None) => Some(crate::dates::Format::Date),
            (InputType::Time, None) => Some(crate::dates::Format::Time),
            (InputType::DateTime, None) => Some(crate::dates::Format::DateTime),
            _ => None,
        };
        let response = if let Some(format) = parts.filter(|_| ui.is_enabled()) {
            let current = crate::dates::today(ui.ctx()).year();
            let years = crate::dates::Years::of(self.bounds.min, self.bounds.max, current);
            // A time's step is in seconds, as HTML's.
            let seconds = self.bounds.step.is_some_and(|step| step % 60.0 > 0.0);
            crate::segmented::show(ui, id, self.value, format, seconds, years, p)
        } else if ui.is_enabled() {
            // A text area's lines are Armature's line height apart, as its
            // words are laid out by the layouter below.
            let ink = ui
                .visuals()
                .override_text_color
                .unwrap_or_else(|| ui.visuals().widgets.inactive.text_color());
            let mut lines = move |ui: &Ui, text: &dyn egui::TextBuffer, wrap_width: f32| {
                let mut job = egui::text::LayoutJob::simple(
                    text.as_str().to_owned(),
                    egui::FontId::proportional(foundations::TEXT_CONTROL),
                    ink,
                    wrap_width,
                );
                job.sections[0].format.line_height =
                    Some(foundations::TEXT_CONTROL * foundations::LINE_HEIGHT);
                ui.fonts_mut(|fonts| fonts.layout_job(job))
            };
            let edit = match self.rows {
                Some(rows) => {
                    egui::TextEdit::multiline(self.value).desired_rows(rows).layouter(&mut lines)
                }
                // A browser centres a single line in an input taller than
                // the line, as an enlarged target's input is.
                None => egui::TextEdit::singleline(self.value)
                    .password(input_type == InputType::Password)
                    .align(egui::Align2::LEFT_CENTER),
            };
            let mut edit = edit
                .id(id)
                .font(egui::FontId::proportional(foundations::TEXT_CONTROL))
                .desired_width(f32::INFINITY)
                .min_size(egui::vec2(
                    0.0,
                    self.rows.map_or(0.0, textarea_height).max(foundations::control_height(ui)),
                ))
                .margin(egui::Margin::symmetric(
                    foundations::margin(foundations::SPACE_DETAIL),
                    foundations::margin(foundations::SPACE_INPUT),
                ));
            if let Some(placeholder) = self.placeholder {
                edit = edit.hint_text(placeholder);
            }
            if self.enter_keeps_focus {
                edit = edit.return_key(None);
            }
            // egui paints the hint in the weak text colour, which Armature
            // has as muted.
            ui.scope(|ui| {
                ui.visuals_mut().weak_text_color = Some(p.muted);
                ui.add(edit)
            })
            .inner
        } else {
            disabled_input(ui, id, self.value, self.rows.unwrap_or(1), p)
        };
        let mut response = response;
        if stepped {
            response.mark_changed();
        }
        if input_type != InputType::Text {
            type_node(ui, response.id, input_type, self.value, self.bounds);
        }
        let response = self.name.apply(ui, response);
        if self.invalid {
            ui.painter().rect_stroke(
                response.rect,
                foundations::RADIUS_BASE,
                invalid_stroke(p),
                egui::StrokeKind::Inside,
            );
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_invalid(accesskit::Invalid::True);
            });
        }
        focus_ring(ui, &response, p);
        response
    }
}

/// What assistive technology learns of an input of `kind` holding `value`:
/// its role, a number's value, bounds and step, and whether the value is out
/// of range.
fn type_node(ui: &Ui, id: egui::Id, kind: InputType, value: &str, bounds: Bounds<'_>) {
    let out_of_range = kind.out_of_range(value, bounds.min, bounds.max);
    ui.ctx().accesskit_node_builder(id, |node| {
        node.set_role(kind.role());
        if kind == InputType::Number {
            let range = NumberRange::of(bounds);
            node.set_numeric_value_step(range.step);
            if let Ok(number) = value.trim().parse::<f64>() {
                node.set_numeric_value(number);
            }
            if let Some(min) = range.min {
                node.set_min_numeric_value(min);
            }
            if let Some(max) = range.max {
                node.set_max_numeric_value(max);
            }
        }
        if out_of_range {
            node.set_invalid(accesskit::Invalid::True);
        }
    });
}

/// A number input's bounds and step, as numbers.
struct NumberRange {
    min: Option<f64>,
    max: Option<f64>,
    step: f64,
}

impl NumberRange {
    fn of(bounds: Bounds<'_>) -> Self {
        let parse = |text: &str| text.trim().parse::<f64>().ok();
        Self {
            min: bounds.min.and_then(parse),
            max: bounds.max.and_then(parse),
            step: bounds.step.filter(|step| *step > 0.0).unwrap_or(1.0),
        }
    }

    /// The value one step up or down from `number`, as Armature's contract
    /// sets it: the next value a whole number of steps from the minimum (or
    /// zero), kept within the bounds. A number outside the bounds steps only
    /// toward them, to the nearest such value inside them; a step away
    /// leaves it as it is.
    fn step_from(&self, number: f64, up: bool) -> f64 {
        let base = self.min.unwrap_or(0.0);
        // The greatest value a whole number of steps from the base that is
        // not above `max`.
        let last_under = |max: f64| base + ((max - base) / self.step).floor() * self.step;
        if let Some(max) = self.max.filter(|max| number > *max) {
            return if up { number } else { last_under(max) };
        }
        if let Some(min) = self.min.filter(|min| number < *min) {
            // The minimum is the base, so it is a whole number of steps.
            return if up { min } else { number };
        }
        // Round away the float error in "how many steps", so 0.3 is three
        // steps of 0.1.
        let steps = ((number - base) / self.step * 1e9).round() / 1e9;
        let steps = if up {
            steps.floor() + 1.0
        } else {
            steps.ceil() - 1.0
        };
        let next = base + steps * self.step;
        match (self.min, self.max) {
            (_, Some(max)) if next > max => last_under(max).max(number),
            (Some(min), _) if next < min => min.min(number),
            _ => next,
        }
    }
}

/// `number` as a number input shows it, without float noise such as
/// `0.30000000000000004`.
fn number_words(number: f64) -> String {
    let rounded = (number * 1e10).round() / 1e10;
    // No "-0".
    (rounded + 0.0).to_string()
}

/// Take Up and Down, pressed with no modifier, from the input queue and step
/// `value` once for each, when it is a number. Returns whether the value
/// changed.
fn step_number(ui: &Ui, value: &mut String, range: &NumberRange) -> bool {
    let Ok(mut number) = value.trim().parse::<f64>() else {
        return false;
    };
    let (up, down) = ui.input_mut(|input| {
        let mut count = |key| {
            let mut times = 0_u16;
            while input.consume_key(egui::Modifiers::NONE, key) {
                times += 1;
            }
            times
        };
        (count(Key::ArrowUp), count(Key::ArrowDown))
    });
    for up in std::iter::repeat_n(true, up.into()).chain(std::iter::repeat_n(false, down.into())) {
        number = range.step_from(number, up);
    }
    let words = number_words(number);
    if up + down == 0 || words == *value {
        return false;
    }
    *value = words;
    true
}

/// Armature's disabled text control, drawn at full opacity: the canvas
/// surface, muted words and a dashed boundary. It is reported as a disabled
/// text input and cannot take the focus.
fn disabled_input(ui: &mut Ui, id: egui::Id, value: &str, rows: usize, p: Palette) -> Response {
    let font = egui::FontId::proportional(foundations::TEXT_CONTROL);
    let line = foundations::TEXT_CONTROL * foundations::LINE_HEIGHT;
    let height = textarea_height(rows).max(foundations::control_height(ui));
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), height), Sense::hover());
    let response = ui.interact(rect, id, Sense::hover());
    response.widget_info(|| WidgetInfo::text_edit(false, value, value, ""));
    let painter = full_opacity(ui);
    painter.rect_filled(rect, foundations::RADIUS_BASE, p.canvas);
    dashed_outline(&painter, rect, p.control_border);
    let galley = painter.layout(
        value.to_owned(),
        font,
        p.muted,
        rect.width() - foundations::SPACE_DETAIL * 2.0,
    );
    // Each line of text sits in the middle of its 1.5 line height.
    #[allow(clippy::cast_precision_loss)]
    let row = galley.size().y / galley.rows.len().max(1) as f32;
    let inset =
        egui::vec2(foundations::SPACE_DETAIL, foundations::SPACE_INPUT + (line - row) / 2.0);
    painter.galley(rect.min + inset, galley, p.muted);
    response
}

/// The height of an input that shows `rows` lines: the lines at Armature's
/// line height, the input's inset above and below, and its border.
fn textarea_height(rows: usize) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let lines = rows as f32;
    foundations::TEXT_CONTROL * foundations::LINE_HEIGHT * lines
        + (foundations::SPACE_INPUT + foundations::BORDER_WIDTH) * 2.0
}

/// A dashed boundary just inside `rect`, with corners of `radius`.
pub(crate) fn dashed_rounded(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    colour: egui::Color32,
) {
    painter.extend(dashed_rounded_shapes(rect, radius, colour));
}

/// The dashes of a boundary just inside `rect`, with corners of `radius`.
pub(crate) fn dashed_rounded_shapes(
    rect: Rect,
    radius: f32,
    colour: egui::Color32,
) -> Vec<egui::Shape> {
    const STEPS: u16 = 6;
    let edge = rect.shrink(foundations::BORDER_WIDTH / 2.0);
    let round = radius.min(edge.width() / 2.0).min(edge.height() / 2.0).max(0.0);
    let quarter = std::f32::consts::FRAC_PI_2;
    // Each corner's centre and the angle its arc starts at, clockwise from
    // the top left.
    let corners = [
        (egui::pos2(edge.left() + round, edge.top() + round), 2.0 * quarter),
        (egui::pos2(edge.right() - round, edge.top() + round), 3.0 * quarter),
        (egui::pos2(edge.right() - round, edge.bottom() - round), 0.0),
        (egui::pos2(edge.left() + round, edge.bottom() - round), quarter),
    ];
    let mut outline: Vec<egui::Pos2> = corners
        .iter()
        .flat_map(|(centre, from)| {
            (0..=STEPS).map(move |step| {
                let angle = from + quarter * f32::from(step) / f32::from(STEPS);
                *centre + round * egui::vec2(angle.cos(), angle.sin())
            })
        })
        .collect();
    outline.push(outline[0]);
    egui::Shape::dashed_line(&outline, Stroke::new(foundations::BORDER_WIDTH, colour), DASH, DASH)
}

/// A dashed boundary just inside `rect`.
fn dashed_outline(painter: &egui::Painter, rect: Rect, colour: egui::Color32) {
    let edge = rect.shrink(foundations::BORDER_WIDTH / 2.0);
    let outline = [
        edge.left_top(),
        edge.right_top(),
        edge.right_bottom(),
        edge.left_bottom(),
        edge.left_top(),
    ];
    painter.extend(egui::Shape::dashed_line(
        &outline,
        Stroke::new(foundations::BORDER_WIDTH, colour),
        DASH,
        DASH,
    ));
}

/// What a closed select does with a key, or an open one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectKey {
    /// Show the options with this one active.
    Open(usize),
    /// Make this option active.
    Activate(usize),
    /// Choose the active option and close.
    Choose,
    /// Choose the active option, close, and let the key move the focus on.
    Leave,
    /// Close without choosing.
    Close,
    /// Submit the form the select is in, as Enter on a closed native select
    /// does.
    Submit,
}

/// How a select answers one unmodified key, as the WAI-ARIA select-only
/// combobox pattern defines it, or `None` for a key it leaves alone. A
/// select that submits its form takes Enter, while closed, to submit.
fn select_key(
    key: Key,
    open: Option<usize>,
    chosen: usize,
    last: usize,
    submits: bool,
) -> Option<SelectKey> {
    match (open, key) {
        (None, Key::Enter) if submits => Some(SelectKey::Submit),
        (None, Key::ArrowDown | Key::ArrowUp | Key::Enter | Key::Space) => {
            Some(SelectKey::Open(chosen))
        }
        (None, Key::Home) => Some(SelectKey::Open(0)),
        (None, Key::End) => Some(SelectKey::Open(last)),
        (Some(active), Key::ArrowDown) => Some(SelectKey::Activate((active + 1).min(last))),
        (Some(active), Key::ArrowUp) => Some(SelectKey::Activate(active.saturating_sub(1))),
        (Some(_), Key::Home) => Some(SelectKey::Activate(0)),
        (Some(_), Key::End) => Some(SelectKey::Activate(last)),
        (Some(_), Key::Enter | Key::Space) => Some(SelectKey::Choose),
        (Some(_), Key::Tab) => Some(SelectKey::Leave),
        (Some(_), Key::Escape) => Some(SelectKey::Close),
        _ => None,
    }
}

/// A select's open state: the active option while the options show.
#[derive(Clone, Copy, Debug, Default)]
struct SelectState {
    open: Option<usize>,
    choice: Option<usize>,
    submitted: bool,
}

/// Apply this frame's keys to a focused select.
fn select_keys(
    ui: &mut Ui,
    mut state: SelectState,
    chosen: usize,
    last: usize,
    submits: bool,
) -> SelectState {
    for key in keys::pressed_alone(ui) {
        let Some(action) = select_key(key, state.open, chosen, last, submits) else {
            continue;
        };
        if action != SelectKey::Leave {
            ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
            keys::hold_focus(ui);
        }
        match action {
            SelectKey::Open(active) | SelectKey::Activate(active) => state.open = Some(active),
            SelectKey::Choose | SelectKey::Leave => {
                state.choice = state.open;
                state.open = None;
            }
            SelectKey::Close => state.open = None,
            SelectKey::Submit => state.submitted = true,
        }
    }
    state
}

/// A select-only combobox: Armature's `select` atom. One option of several
/// is chosen; the application owns which.
///
/// Name it with a visible [`label`] and [`Select::labelled_by`], or with
/// [`Select::accessible_name`] when the design makes its purpose plain. To
/// offer "no choice", make the first option a prompt such as "Choose a
/// group".
///
/// Keyboard, as the WAI-ARIA select-only combobox pattern defines it: the
/// focus stays on the combobox while its options show, and the active option
/// is its active descendant. Closed, Down, Up, Enter and Space open the
/// options at the chosen one, Home and End at the first and last. Open, Up
/// and Down move through them without wrapping, Home and End go to the ends,
/// Enter and Space choose, Escape closes, and Tab chooses and moves on.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{Select, label};
///
/// let mut group = 0;
/// let name = label(ui, "Group");
/// let options = ["Deciduous", "Evergreen"];
/// if let Some(chosen) = Select::new("group", &options, group).labelled_by(name.id).show(ui).inner {
///     group = chosen;
/// }
/// # });
/// ```
#[must_use = "show the select with `Select::show`"]
pub struct Select<'a> {
    id_salt: IdSalt,
    options: &'a [&'a str],
    chosen: usize,
    name: AccessibleName<'a>,
    height: SelectHeight,
    groups: &'a [OptionGroup<'a>],
    fill: bool,
    submits: bool,
    invalid: bool,
}

/// How tall a closed [`Select`] stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectHeight {
    /// One control tall, as in a form.
    Control,
    /// One compact control tall, as in a pagination bar.
    Compact,
}

/// A named run of a select's options, as an HTML `optgroup`.
///
/// In the open list the group's name stands above its options, and
/// assistive technology meets the options inside a group named by it.
/// Options outside every group stand ungrouped where they fall.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionGroup<'a> {
    /// The group's name, shown above its options.
    pub label: &'a str,
    /// The indices of the options in the group, in order.
    pub options: std::ops::Range<usize>,
}

/// What a [`Select`] reported in a frame, from [`Select::show_output`].
#[derive(Debug)]
pub struct SelectOutput {
    /// The select's response.
    pub response: Response,
    /// The option the person chose, when it differs from the chosen one.
    pub choice: Option<usize>,
    /// Whether the person pressed Enter on the closed select to submit it,
    /// which only a [`Select::submits`] select reports.
    pub submitted: bool,
}

impl<'a> Select<'a> {
    /// A select of `options` with the option at index `chosen` chosen.
    pub fn new(id_salt: impl AsIdSalt, options: &'a [&'a str], chosen: usize) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            options,
            chosen,
            name: AccessibleName::None,
            height: SelectHeight::Control,
            groups: &[],
            fill: false,
            submits: false,
            invalid: false,
        }
    }

    /// Mark the select invalid: Armature's error border, and an invalid
    /// state for assistive technology. Pair it with a visible error, as
    /// [`crate::molecules::SelectField`] does.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Name the select by a visible label, such as one from [`label`].
    pub fn labelled_by(mut self, label: egui::Id) -> Self {
        self.name = AccessibleName::LabelledBy(label);
        self
    }

    /// Name the select for assistive technology only.
    pub fn accessible_name(mut self, name: &'a str) -> Self {
        self.name = AccessibleName::Words(name);
        self
    }

    /// One compact control tall, as in a pagination bar.
    pub(crate) fn compact(mut self) -> Self {
        self.height = SelectHeight::Compact;
        self
    }

    /// Name runs of the options as groups in the open list.
    pub fn groups(mut self, groups: &'a [OptionGroup<'a>]) -> Self {
        self.groups = groups;
        self
    }

    /// Fill the width the layout gives the select.
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }

    /// Let Enter on the closed select submit it rather than open it, as
    /// Enter submits the form a native select is in. Read the submission from
    /// [`Select::show_output`]. Down, Up and Space still open it.
    pub fn submits(mut self) -> Self {
        self.submits = true;
        self
    }

    /// Draw the select. `inner` is the index the person chose when it
    /// differs from the chosen one.
    pub fn show(self, ui: &mut Ui) -> egui::InnerResponse<Option<usize>> {
        let shown = self.show_output(ui);
        egui::InnerResponse::new(shown.choice, shown.response)
    }

    /// The closed select's size: wide enough for its widest option, or the
    /// whole width when it fills, and one control tall.
    fn size(&self, ui: &Ui, font: &egui::FontId) -> egui::Vec2 {
        let height = match self.height {
            SelectHeight::Control => foundations::control_height(ui),
            SelectHeight::Compact => foundations::compact_control(ui),
        };
        if self.fill {
            return egui::vec2(ui.available_width(), height);
        }
        let widest = self
            .options
            .iter()
            .map(|words| {
                ui.painter()
                    .layout_no_wrap((*words).to_owned(), font.clone(), egui::Color32::PLACEHOLDER)
                    .size()
                    .x
            })
            .fold(0.0, f32::max);
        let inline = foundations::BORDER_WIDTH * 2.0
            + foundations::SPACE_DETAIL
            + foundations::CONTROL_HEIGHT_COMPACT;
        egui::vec2(widest + inline, height)
    }

    /// Draw the select and report everything the person did with it,
    /// including a submission.
    pub fn show_output(self, ui: &mut Ui) -> SelectOutput {
        let p = foundations::palette(ui);
        let id = ui.make_persistent_id(self.id_salt);
        let open_id = id.with("open");
        let last = self.options.len().saturating_sub(1);
        let chosen = self.chosen.min(last);
        let mut state = SelectState {
            open: ui.data(|data| data.get_temp::<usize>(open_id)),
            choice: None,
            submitted: false,
        };
        if ui.memory(|memory| memory.has_focus(id)) {
            keys::keep_page_keys(ui, id);
            state = select_keys(ui, state, chosen, last, self.submits);
        }
        let font = egui::FontId::proportional(foundations::TEXT_CONTROL);
        let (rect, _) = ui.allocate_exact_size(self.size(ui, &font), Sense::hover());
        let response = self.name.apply(ui, ui.interact(rect, id, Sense::click()));
        let shown = state.choice.unwrap_or(chosen);
        if response.clicked() {
            response.request_focus();
            state.open = if state.open.is_some() {
                None
            } else {
                Some(shown)
            };
        }
        if ui.memory(|memory| memory.focused().is_some_and(|focused| focused != id)) {
            state.open = None;
        }
        let words = self.options.get(shown).copied().unwrap_or_default();
        paint_select(ui, &response, words, &font, p);
        if self.invalid {
            ui.painter().rect_stroke(
                rect,
                foundations::RADIUS_BASE,
                invalid_stroke(p),
                egui::StrokeKind::Inside,
            );
        }

        let option_id = |index: usize| id.with(("option", index));
        if let Some(active) = state.open {
            let options = SelectOptions {
                under: rect,
                words: self.options,
                groups: self.groups,
                active,
                shown,
                font: &font,
            };
            let (clicked, area) = select_options(ui, &options, option_id, p);
            if clicked.is_some() {
                state.choice = clicked;
                state.open = None;
                response.request_focus();
            } else if area.clicked_elsewhere() && !response.clicked() {
                state.open = None;
            }
        }

        let value = self.options.get(state.choice.unwrap_or(chosen)).copied().unwrap_or_default();
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_role(Role::ComboBox);
            node.set_value(value);
            node.set_has_popup(accesskit::HasPopup::Listbox);
            node.set_expanded(state.open.is_some());
            if let Some(active) = state.open {
                node.set_active_descendant(option_id(active).accesskit_id());
            }
            if self.invalid {
                node.set_invalid(accesskit::Invalid::True);
            }
        });
        // While the options are open, Escape closes them rather than leaving
        // the select, as egui otherwise would.
        let filter = egui::EventFilter {
            escape: state.open.is_some(),
            ..Default::default()
        };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(id, filter));
        ui.data_mut(|data| match state.open {
            Some(active) => {
                data.insert_temp(open_id, active);
            }
            None => data.remove::<usize>(open_id),
        });
        SelectOutput {
            response,
            choice: state.choice.filter(|index| *index != chosen),
            submitted: state.submitted,
        }
    }
}

/// A list box that chooses any number of options: Armature's `select` with
/// `multiple`, as the WAI-ARIA multi-select Listbox pattern with its
/// recommended selection model, in which no key needs a modifier held.
///
/// The application owns which options are chosen: one flag in `selected`
/// for each option. The list box is one Tab stop. The focus enters on the
/// first chosen option, or on the first option when none is chosen. Up and
/// Down move the focus between the options without wrapping, and Home and End
/// go to the first and last. Space chooses or unchooses the focused option.
/// Shift with Up or Down moves the focus and chooses or unchooses the option
/// it lands on. A click on an option chooses or unchooses it. The response
/// reports a change when a choice changed.
///
/// It shows [`MultiSelect::rows`] options at a time, four unless set, and
/// scrolls the rest. Assistive technology finds a multi-selectable list box
/// whose options say whether they are chosen, with the focused option as its
/// active descendant. In a disabled [`Ui`] it is no Tab stop, ignores clicks
/// and draws Armature's disabled control.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{MultiSelect, label};
///
/// let options = ["Alder", "Birch", "Cedar", "Douglas fir", "Elm"];
/// let mut chosen = [false, true, false, false, false];
/// let shown = label(ui, "Trees");
/// let list = MultiSelect::new("trees", &options, &mut chosen).labelled_by(shown.id);
/// if ui.add(list).changed() {
///     // Act on the new choices.
/// }
/// # });
/// ```
#[must_use = "add the list box with `ui.add(list)`"]
pub struct MultiSelect<'a> {
    id_salt: IdSalt,
    options: &'a [&'a str],
    selected: &'a mut [bool],
    name: AccessibleName<'a>,
    rows: usize,
    invalid: bool,
}

impl<'a> MultiSelect<'a> {
    /// A list box of `options`, where `selected` holds whether each option
    /// is chosen. An option with no flag is not chosen and cannot be.
    pub fn new(id_salt: impl AsIdSalt, options: &'a [&'a str], selected: &'a mut [bool]) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            options,
            selected,
            name: AccessibleName::None,
            rows: 4,
            invalid: false,
        }
    }

    /// Name the list box by a visible label, such as one from [`label`].
    pub fn labelled_by(mut self, label: egui::Id) -> Self {
        self.name = AccessibleName::LabelledBy(label);
        self
    }

    /// Name the list box for assistive technology only.
    pub fn accessible_name(mut self, name: &'a str) -> Self {
        self.name = AccessibleName::Words(name);
        self
    }

    /// How many options show at a time, at least one. Default four, as a
    /// browser's multiple select.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    /// Mark the list box invalid: Armature's error border, and an invalid
    /// state for assistive technology. Pair it with a visible error.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl egui::Widget for MultiSelect<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        let id = ui.make_persistent_id(self.id_salt);
        let active_id = id.with("active");
        let enabled = ui.is_enabled();
        let focused = enabled && ui.memory(|memory| memory.has_focus(id));
        let mut list = ListState {
            active: None,
            moved: false,
            changed: false,
        };
        if focused {
            let entry = self.selected.iter().position(|chosen| *chosen).unwrap_or(0);
            let at = ui.data(|data| data.get_temp(active_id)).unwrap_or(entry);
            list.active = Some(at);
            list_keys(ui, &mut list, self.selected, self.options.len().saturating_sub(1));
        }

        let row_height = foundations::TARGET_SIZE + foundations::SPACE_1;
        #[allow(clippy::cast_precision_loss)]
        let shown = self.rows.min(self.options.len().max(1)) as f32;
        let height = row_height * shown + foundations::SPACE_1 * 2.0;
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), height), Sense::hover());
        paint_list_box(&full_opacity(ui), rect, enabled, self.invalid, p);

        let option_id = |index: usize| id.with(("option", index));
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let builder = egui::UiBuilder::new()
            .scope_id(id)
            .max_rect(rect.shrink(foundations::SPACE_1))
            .accessibility_role(Role::ListBox)
            .sense(sense);
        let selected = &*self.selected;
        let mut clicked = None;
        let mut response = ui
            .scope_builder(builder, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("options")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for (index, words) in self.options.iter().enumerate() {
                            let row = ListRow {
                                id: option_id(index),
                                words,
                                height: row_height,
                                chosen: selected.get(index).copied().unwrap_or(false),
                                active: focused && list.active == Some(index),
                            };
                            let option = list_option(ui, &row, p);
                            if row.active && list.moved {
                                ui.scroll_to_rect(option.rect, None);
                            }
                            if option.clicked() {
                                clicked = Some(index);
                            }
                        }
                    });
            })
            .response;
        if let Some(index) = clicked {
            list.active = Some(index);
            list.changed |= toggle(self.selected, index);
            response.request_focus();
        }
        response = self.name.apply(ui, response);
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_bounds(crate::a11y::bounds(rect));
            node.set_multiselectable();
            if let Some(active) = list.active.filter(|_| focused) {
                node.set_active_descendant(option_id(active).accesskit_id());
            }
            if self.invalid {
                node.set_invalid(accesskit::Invalid::True);
            }
        });
        let keep = list.active.filter(|_| focused || clicked.is_some());
        ui.data_mut(|data| match keep {
            Some(active) => {
                data.insert_temp(active_id, active);
            }
            None => data.remove::<usize>(active_id),
        });
        if response.has_focus() {
            keys::keep_page_keys(ui, response.id);
            focus_outline(ui, rect, foundations::RADIUS_BASE, p.focus);
        }
        if list.changed {
            response.mark_changed();
        }
        response
    }
}

/// A [`MultiSelect`]'s box: paper with the input border, the error border
/// while invalid, or Armature's disabled canvas and dashed boundary.
fn paint_list_box(painter: &egui::Painter, rect: Rect, enabled: bool, invalid: bool, p: Palette) {
    if !enabled {
        painter.rect_filled(rect, foundations::RADIUS_BASE, p.canvas);
        dashed_outline(painter, rect, p.control_border);
        return;
    }
    painter.rect_filled(rect, foundations::RADIUS_BASE, p.paper);
    let border = if invalid {
        invalid_stroke(p)
    } else {
        Stroke::new(foundations::BORDER_WIDTH, p.input_border)
    };
    painter.rect_stroke(rect, foundations::RADIUS_BASE, border, egui::StrokeKind::Inside);
}

/// What the keys and clicks did to a [`MultiSelect`] this frame.
struct ListState {
    /// The option with the focus, while the list box has it.
    active: Option<usize>,
    /// Whether the keys moved the focus to another option.
    moved: bool,
    /// Whether a choice changed.
    changed: bool,
}

/// Apply the keys pressed this frame to a focused [`MultiSelect`] whose last
/// option is `last`.
fn list_keys(ui: &Ui, state: &mut ListState, selected: &mut [bool], last: usize) {
    let Some(mut at) = state.active else {
        return;
    };
    for (key, modifiers) in keys::pressed(ui) {
        let to = match key {
            Key::ArrowDown => Some((at + 1).min(last)),
            Key::ArrowUp => Some(at.saturating_sub(1)),
            Key::Home => Some(0),
            Key::End => Some(last),
            _ => None,
        };
        let vertical = matches!(key, Key::ArrowDown | Key::ArrowUp);
        match to {
            Some(to) if modifiers.is_none() => {
                keys::hold_focus(ui);
                state.moved |= to != at;
                at = to;
            }
            Some(to) if vertical && modifiers.shift_only() => {
                keys::hold_focus(ui);
                if to != at {
                    at = to;
                    state.moved = true;
                    state.changed |= toggle(selected, at);
                }
            }
            None if key == Key::Space && modifiers.is_none() => {
                state.changed |= toggle(selected, at);
            }
            _ => {}
        }
    }
    state.active = Some(at);
}

/// Choose the option at `index` if it was not chosen, or unchoose it if it
/// was. Returns whether it has a flag to change.
fn toggle(selected: &mut [bool], index: usize) -> bool {
    selected.get_mut(index).is_some_and(|chosen| {
        *chosen = !*chosen;
        true
    })
}

/// One option of a [`MultiSelect`].
struct ListRow<'a> {
    id: egui::Id,
    words: &'a str,
    height: f32,
    chosen: bool,
    /// Whether the option has the focus.
    active: bool,
}

/// Draw one option of a [`MultiSelect`]: chosen, it has Armature's selected
/// surface and accent cue; with the focus, a focus ring inside its edges.
fn list_option(ui: &mut Ui, row: &ListRow<'_>, p: Palette) -> Response {
    let enabled = ui.is_enabled();
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), row.height), Sense::hover());
    // The focus stays on the list box: an option is clickable but never a
    // Tab stop.
    let sense = if enabled {
        Sense::CLICK
    } else {
        Sense::hover()
    };
    let option = ui.interact(rect, row.id, sense);
    option.widget_info(|| WidgetInfo::labeled(Role::ListBoxOption, enabled, row.words));
    ui.ctx().accesskit_node_builder(option.id, |node| node.set_selected(row.chosen));
    let painter = full_opacity(ui);
    if row.chosen {
        painter.rect_filled(rect, foundations::RADIUS_SMALL, p.selected);
        let cue = Rect::from_min_size(rect.min, egui::vec2(foundations::CUE_WIDTH, rect.height()));
        painter.rect_filled(cue, 0.0, if enabled { p.accent } else { p.muted });
    } else if enabled && option.hovered() {
        painter.rect_filled(rect, foundations::RADIUS_SMALL, p.hover);
    }
    if row.active {
        painter.rect_stroke(
            rect,
            foundations::RADIUS_SMALL,
            Stroke::new(foundations::FOCUS_WIDTH, p.focus),
            egui::StrokeKind::Inside,
        );
    }
    painter.text(
        rect.left_center() + egui::vec2(foundations::SPACE_2, 0.0),
        egui::Align2::LEFT_CENTER,
        row.words,
        egui::FontId::proportional(foundations::TEXT_CONTROL),
        if enabled { p.ink } else { p.muted },
    );
    option
}

/// `ui`'s painter at full opacity. egui fades a disabled `Ui`; Armature's
/// disabled treatment is already muted, so it is drawn at full opacity.
pub(crate) fn full_opacity(ui: &Ui) -> egui::Painter {
    let mut painter = ui.painter().clone();
    painter.set_opacity(1.0);
    painter
}

/// The border of an invalid control: the error colour at double weight, so
/// the state does not rest on a colour change alone.
pub(crate) fn invalid_stroke(p: Palette) -> Stroke {
    Stroke::new(foundations::BORDER_WIDTH * 2.0, p.error_emphasis)
}

/// The closed select: its box, chosen words, chevron and focus ring.
fn paint_select(ui: &Ui, response: &Response, words: &str, font: &egui::FontId, p: Palette) {
    let rect = response.rect;
    let painter = ui.painter();
    let border = if response.hovered() {
        p.accent
    } else {
        p.control_border
    };
    painter.rect(
        rect,
        foundations::RADIUS_BASE,
        p.paper,
        Stroke::new(foundations::BORDER_WIDTH, border),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.left_center() + egui::vec2(foundations::BORDER_WIDTH + foundations::SPACE_DETAIL, 0.0),
        egui::Align2::LEFT_CENTER,
        words,
        font.clone(),
        p.ink,
    );
    chevron(ui, rect, p.muted);
    focus_ring(ui, response, p);
}

/// Armature's select chevron: two edges of a small square turned 45
/// degrees, 16 points in from the trailing edge of `rect`.
fn chevron(ui: &Ui, rect: Rect, colour: egui::Color32) {
    let size = foundations::CHEVRON_SIZE;
    let centre = egui::pos2(
        rect.right() - foundations::SPACE_4 - size / 2.0,
        rect.center().y - size * 0.75 + size / 2.0,
    );
    paint_chevron(ui.painter(), centre, egui::Vec2::DOWN, colour);
}

/// Armature's chevron: two edges of a square [`foundations::CHEVRON_SIZE`]
/// across, centred on `centre` and turned so their corner points `toward`,
/// a unit direction.
pub(crate) fn paint_chevron(
    painter: &egui::Painter,
    centre: egui::Pos2,
    toward: egui::Vec2,
    colour: egui::Color32,
) {
    let reach = foundations::CHEVRON_SIZE * std::f32::consts::FRAC_1_SQRT_2;
    let across = toward.rot90() * reach;
    painter.add(egui::Shape::line(
        vec![centre - across, centre + toward * reach, centre + across],
        Stroke::new(foundations::BORDER_WIDTH, colour),
    ));
}

/// The dash and gap length of a dashed boundary.
pub(crate) const DASH: f32 = 3.0;

/// A named way to somewhere else: accent words, underlined.
///
/// The words are its accessible name; say where it goes, not "click here".
/// It is a Tab stop at least one target size tall and wide, and draws
/// Armature's focus ring. Enter activates it, as a web link; Space does not.
/// Check [`Response::clicked`] and navigate, or open a URL with
/// [`egui::Context::open_url`].
pub fn link(ui: &mut Ui, label: &str) -> Response {
    let galley = link_galley(ui, label, f32::INFINITY);
    let (rect, response) = ui.allocate_exact_size(link_size(ui, &galley), egui::Sense::click());
    finish_link(ui, rect, response, galley, label)
}

/// A link's words laid out, wrapping at `wrap` wide.
pub(crate) fn link_galley(ui: &Ui, label: &str, wrap: f32) -> std::sync::Arc<egui::Galley> {
    let p = foundations::palette(ui);
    let format = egui::TextFormat {
        font_id: egui::FontId::proportional(foundations::TEXT_BASE),
        color: p.accent,
        underline: Stroke::new(foundations::BORDER_WIDTH, p.accent),
        // Wrapped lines are Armature's line height apart.
        line_height: Some(foundations::TEXT_BASE * foundations::LINE_HEIGHT),
        ..Default::default()
    };
    let mut job = egui::text::LayoutJob::single_section(label.to_owned(), format.clone());
    job.wrap.max_width = wrap;
    let galley = ui.painter().layout_job(job.clone());
    let breaks = wrap_spaces(&galley);
    if breaks.is_empty() {
        return galley;
    }
    // A browser draws no underline under the space a line wraps at. The
    // same words in the same font wrap at the same places, so lay them out
    // again with those spaces not underlined.
    let bare = egui::TextFormat {
        underline: Stroke::NONE,
        ..format.clone()
    };
    job.text.clear();
    job.sections.clear();
    let mut at = 0;
    for gap in breaks {
        job.append(&label[at..gap.start], 0.0, format.clone());
        job.append(&label[gap.clone()], 0.0, bare.clone());
        at = gap.end;
    }
    job.append(&label[at..], 0.0, format);
    ui.painter().layout_job(job)
}

/// The byte ranges of the spaces that end each wrapped line of `galley` but
/// the last.
fn wrap_spaces(galley: &egui::Galley) -> Vec<std::ops::Range<usize>> {
    let text = galley.text();
    let starts: Vec<usize> = text.char_indices().map(|(at, _)| at).chain([text.len()]).collect();
    let mut breaks = Vec::new();
    let mut chars = 0;
    for row in &galley.rows {
        let end = chars + row.glyphs.len();
        if !row.ends_with_newline && end < starts.len() - 1 {
            let spaces =
                row.glyphs.iter().rev().take_while(|glyph| glyph.chr.is_whitespace()).count();
            if spaces > 0 {
                breaks.push(starts[end - spaces]..starts[end]);
            }
        }
        chars = end + usize::from(row.ends_with_newline);
    }
    breaks
}

/// The size a link with these words takes: its words, at least a line and
/// the target size.
pub(crate) fn link_size(ui: &Ui, galley: &egui::Galley) -> egui::Vec2 {
    let line = foundations::TEXT_BASE * foundations::LINE_HEIGHT;
    egui::vec2(galley.size().x, galley.size().y.max(line))
        .max(egui::Vec2::splat(foundations::target_size(ui)))
}

/// Make `response`, a click in `rect`, the link `label`: its role, Enter
/// and not Space, the pointing hand, its words and the focus ring.
pub(crate) fn finish_link(
    ui: &Ui,
    rect: Rect,
    mut response: Response,
    galley: std::sync::Arc<egui::Galley>,
    label: &str,
) -> Response {
    let p = foundations::palette(ui);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, ui.is_enabled(), label));
    activate_as_link(ui, &mut response);
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let at = egui::pos2(rect.left(), rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(at, galley, p.accent);
    focus_ring(ui, &response, p);
    response
}

/// Let Enter activate a focused link and not Space, as a web link. egui
/// activates any focused widget with either key.
pub(crate) fn activate_as_link(ui: &Ui, response: &mut Response) {
    if response.has_focus() && ui.input(|i| i.key_pressed(Key::Space) && !i.key_pressed(Key::Enter))
    {
        response.flags.remove(egui::response::Flags::FAKE_PRIMARY_CLICKED);
    }
}

/// A decorative glyph, `--armature-text-large` square, in the [`Ui`]'s text
/// colour: Armature's `icon` atom. The glyph is an [`icons::Icon`] from the base
/// set or the application's own [`Glyph::Svg`].
///
/// It is hidden from assistive technology. Put the accessible name on the
/// control around it, as [`crate::atoms::button`] words or an icon button's
/// label. Returns the square it was drawn in.
pub fn icon<'a>(ui: &mut Ui, icon: impl Into<Glyph<'a>>) -> Rect {
    let (_, rect) = ui.allocate_space(egui::Vec2::splat(foundations::TEXT_LARGE));
    icons::paint(ui.painter(), rect, icon, ui.visuals().text_color());
    rect
}

/// A contextual label above a heading: small, spaced, upper-case muted text.
///
/// It adds context to the heading it sits above. It is not a heading itself.
pub fn eyebrow(ui: &mut Ui, text: &str) -> Response {
    let muted = foundations::palette(ui).muted;
    eyebrow_in(ui, text, muted)
}

/// An [`eyebrow`] in `colour`, for a surface other than paper.
pub(crate) fn eyebrow_in(ui: &mut Ui, text: &str, colour: egui::Color32) -> Response {
    ui.label(
        RichText::new(text.to_uppercase())
            .font(foundations::emphasis(ui, foundations::TEXT_EYEBROW))
            .extra_letter_spacing(foundations::TRACKING_EYEBROW)
            .line_height(Some(foundations::TEXT_EYEBROW * foundations::LINE_HEIGHT))
            .color(colour),
    )
}

/// One tab in a tab list: Armature's `tab` atom.
///
/// The tab's words are muted, or ink when it is selected, with a bar in the
/// selected cue colour along its lower edge. Only the selected tab is a Tab
/// stop; [`crate::organisms::Tabs`] moves between the others with the arrow
/// keys. A click or Enter or Space on a tab reports a click, so the
/// application can select it; a clicked tab takes the focus.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::Tab;
///
/// let mut selected = 0;
/// for (index, words) in ["First", "Second"].into_iter().enumerate() {
///     if ui.add(Tab::new(words).selected(index == selected)).clicked() {
///         selected = index;
///     }
/// }
/// # });
/// ```
#[must_use = "add the tab with `ui.add`"]
pub struct Tab<'a> {
    label: &'a str,
    selected: bool,
    stop: Option<bool>,
    vertical: bool,
    id: Option<egui::Id>,
    width: f32,
}

impl<'a> Tab<'a> {
    /// An unselected tab named `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            selected: false,
            stop: None,
            vertical: false,
            id: None,
            width: 0.0,
        }
    }

    /// Whether this tab is the selected one.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Whether Tab reaches this tab, in place of "only when selected": a tab
    /// list keeps the focused tab its Tab stop.
    pub(crate) fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.stop = Some(tab_stop);
        self
    }

    /// Put the selected bar along the trailing edge, for a vertical list.
    pub(crate) fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Give the tab a known id, so its list can move the focus to it.
    pub(crate) fn id(mut self, id: egui::Id) -> Self {
        self.id = Some(id);
        self
    }

    /// Make the tab at least `width` wide, as wide as a vertical list.
    pub(crate) fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// How wide the tab is with its words on one line.
    pub(crate) fn natural_width(&self, ui: &Ui) -> f32 {
        let font = egui::FontId::proportional(foundations::TEXT_CONTROL);
        let words =
            ui.painter()
                .layout_no_wrap(self.label.to_owned(), font, egui::Color32::PLACEHOLDER);
        words.size().x + foundations::SPACE_3 * 2.0
    }
}

impl egui::Widget for Tab<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        let font = egui::FontId::proportional(foundations::TEXT_CONTROL);
        let galley =
            ui.painter()
                .layout_no_wrap(self.label.to_owned(), font, egui::Color32::PLACEHOLDER);
        let height = (foundations::TEXT_CONTROL * foundations::LINE_HEIGHT
            + foundations::SPACE_INPUT * 2.0)
            .max(foundations::target_size(ui));
        let size = egui::vec2(self.natural_width(ui).max(self.width), height);
        let sense = if self.stop.unwrap_or(self.selected) {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let (rect, response) = match self.id {
            Some(id) => {
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                (rect, ui.interact(rect, id, sense))
            }
            None => ui.allocate_exact_size(size, sense),
        };
        if response.clicked() {
            response.request_focus();
        }
        response.widget_info(|| WidgetInfo::labeled(Role::Tab, ui.is_enabled(), self.label));
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_selected(self.selected));
        let painter = ui.painter();
        if response.hovered() {
            painter.rect_filled(rect, 0.0, p.hover);
        }
        let ink = if self.selected { p.ink } else { p.muted };
        let at =
            egui::pos2(rect.left() + foundations::SPACE_3, rect.center().y - galley.size().y / 2.0);
        painter.galley(at, galley, ink);
        if self.selected {
            let bar = if self.vertical {
                Rect::from_min_max(
                    egui::pos2(rect.right() - foundations::CUE_WIDTH, rect.top()),
                    rect.max,
                )
            } else {
                Rect::from_min_max(
                    egui::pos2(rect.left(), rect.bottom() - foundations::CUE_WIDTH),
                    rect.max,
                )
            };
            painter.rect_filled(bar, 0.0, p.selected_cue);
        }
        if response.has_focus() {
            focus_outline(ui, rect, 0.0, p.focus);
        }
        response
    }
}

/// Draw Armature's focus ring outside a widget that has keyboard focus.
pub(crate) fn focus_ring(ui: &Ui, response: &Response, p: Palette) {
    if response.has_focus() {
        focus_outline(ui, response.rect, foundations::RADIUS_BASE, p.focus);
    }
}

/// Draw Armature's focus ring in `colour` outside `rect`, whose corners have
/// `radius`. As a browser's outline, the ring rounds only round corners.
pub(crate) fn focus_outline(ui: &Ui, rect: Rect, radius: f32, colour: egui::Color32) {
    let ring = if radius > 0.0 {
        radius + foundations::FOCUS_OFFSET
    } else {
        0.0
    };
    ui.painter().rect_stroke(
        rect.expand(foundations::FOCUS_OFFSET),
        ring,
        Stroke::new(foundations::FOCUS_WIDTH, colour),
        egui::StrokeKind::Outside,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_indeterminate_segment_crosses_in_one_loop_and_comes_back_in_the_next() {
        assert_eq!(sweep(0.0), 0.0);
        assert_eq!(sweep(0.25), 0.25);
        assert_eq!(sweep(1.0), 1.0);
        assert_eq!(sweep(1.5), 0.5);
        assert_eq!(sweep(2.0), 0.0);
    }

    #[test]
    fn determinate_progress_words_default_to_the_rounded_percentage() {
        assert_eq!(Progress::new("Import").value(1.0, 3.0).value_words().as_deref(), Some("33%"));
        assert_eq!(Progress::new("Import").value(0.0, 0.0).fraction(), Some(0.0));
        assert_eq!(Progress::new("Import").value(5.0, 4.0).fraction(), Some(1.0));
        assert_eq!(Progress::new("Import").value_words(), None);
    }

    #[test]
    fn error_tone_fills_a_primary_button_and_colours_a_secondary_one() {
        let p = Palette::LIGHT;
        let error = Button::new("Remove").tone(Tone::Error);
        assert_eq!(error.colours(p), (p.error_emphasis, p.on_accent, p.control_border));
        let secondary = error.variant(ButtonVariant::Secondary);
        assert_eq!(secondary.colours(p), (p.paper, p.error_emphasis, p.control_border));
        let plain = Button::new("Save").tone(Tone::Warning);
        assert_eq!(
            plain.colours(p),
            (p.accent, p.on_accent, p.control_border),
            "other tones look neutral"
        );
    }

    #[test]
    fn status_tones_pair_armature_text_and_surface_colours() {
        let p = Palette::LIGHT;
        assert_eq!(status_colours(Tone::Neutral, p), (p.ink, p.canvas));
        assert_eq!(status_colours(Tone::Success, p), (p.success_emphasis, p.success_bg));
        assert_eq!(status_colours(Tone::Warning, p), (p.warning_emphasis, p.warning_bg));
        assert_eq!(status_colours(Tone::Error, p), (p.error_emphasis, p.error_bg));
    }
}
