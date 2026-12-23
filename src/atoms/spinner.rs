//! Armature's spinner atom, and the ring other components spin.

use super::paint::next_animation_frame;
use crate::foundations;
use egui::{Rect, Response, Role, Sense, Stroke, Ui, WidgetInfo, accesskit};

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
/// button, set [`Button::busy`](super::Button::busy) instead.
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
