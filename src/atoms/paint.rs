//! The marks several components draw: focus rings, borders, dashes, the
//! select's chevron and the timing of animations.

use crate::foundations::{self, Palette};
use egui::{Rect, Response, Stroke, Ui};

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
pub(super) fn next_animation_frame(ui: &Ui, rect: Rect, speed: f64) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let wait = (ANIMATION_STEP / speed).clamp(1.0 / FASTEST_ANIMATION, 1.0 / SLOWEST_ANIMATION);
    ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(wait));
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
pub(super) fn dashed_outline(painter: &egui::Painter, rect: Rect, colour: egui::Color32) {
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

/// Draw Armature's focus ring outside a widget that has keyboard focus.
pub(crate) fn focus_ring(ui: &Ui, response: &Response, p: Palette) {
    if response.has_focus() {
        focus_outline(ui, response.rect, foundations::RADIUS_BASE, p.focus);
    }
}

/// Draw Armature's focus ring in `colour` outside `rect`, whose corners have
/// `radius`. As a browser's outline, the ring rounds only round corners.
pub(crate) fn focus_outline(ui: &Ui, rect: Rect, radius: f32, colour: egui::Color32) {
    focus_outline_on(ui.painter(), rect, radius, colour);
}

/// As [`focus_outline`], with a `painter` other than the `Ui`'s own.
pub(crate) fn focus_outline_on(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    colour: egui::Color32,
) {
    let round = if radius > 0.0 {
        radius + foundations::FOCUS_OFFSET
    } else {
        0.0
    };
    focus_around(painter, rect.expand(foundations::FOCUS_OFFSET), round, colour);
}

/// Draw Armature's focus ring in `colour` against the outside of `rect`,
/// with no gap, for a widget whose rectangle already stands clear of what it
/// holds.
pub(crate) fn focus_around(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    colour: egui::Color32,
) {
    ring(painter, rect, radius, colour, egui::StrokeKind::Outside);
}

/// Draw Armature's focus ring in `colour` inside the edges of `rect`, for a
/// widget whose surroundings would clip or cover a ring outside it.
pub(crate) fn focus_inside(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    colour: egui::Color32,
) {
    ring(painter, rect, radius, colour, egui::StrokeKind::Inside);
}

/// The one definition of the focus ring's stroke, on the side of `rect`'s
/// edge that `kind` says.
fn ring(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    colour: egui::Color32,
    kind: egui::StrokeKind,
) {
    painter.rect_stroke(rect, radius, Stroke::new(foundations::FOCUS_WIDTH, colour), kind);
}
