//! The row a checkbox, switch or radio shares: its mark and its label.

use crate::atoms;
use crate::foundations::{self, Palette};
use crate::icons::{self, Icon};
use egui::{Rect, Response, Sense, Stroke, Ui};

/// The control that leads a check row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mark {
    /// A square box with a check mark.
    Checkbox,
    /// A track twice as wide as it is tall with a round thumb.
    Switch,
    /// A native radio's circle.
    Radio,
}

impl Mark {
    /// The control's size, its inline start inset and its vertical shift
    /// from the row's centre, as the browser places the native control.
    pub(super) fn geometry(self) -> (egui::Vec2, f32, f32) {
        match self {
            Self::Checkbox => (egui::Vec2::splat(foundations::SPACE_4), 0.0, 0.0),
            Self::Switch => {
                (egui::vec2(foundations::SPACE_4 * 2.0, foundations::SPACE_4), 0.0, 0.0)
            }
            // A native radio's margin: 5 points before it, 3 after and above.
            Self::Radio => (egui::Vec2::splat(foundations::SPACE_4), 5.0, 1.5),
        }
    }

    /// The room after the control, before the label.
    pub(super) fn gap(self) -> f32 {
        match self {
            Self::Radio => foundations::SPACE_2 + 3.0,
            Self::Checkbox | Self::Switch => foundations::SPACE_2,
        }
    }
}

/// A check row: the control, then the label, one widget the person clicks.
/// `interact` gives the row's id and sense when its owner sets them.
pub(super) fn check_row(
    ui: &mut Ui,
    label: &str,
    mark: Mark,
    checked: bool,
    invalid: bool,
    p: Palette,
    interact: Option<(egui::Id, Sense)>,
) -> Response {
    let enabled = ui.is_enabled();
    // The label is Armature's `label` atom: emphasised words.
    let font = foundations::emphasis(ui, foundations::TEXT_BASE);
    let ink = if enabled { p.ink } else { p.muted };
    let words = ui.painter().layout_no_wrap(label.to_owned(), font, ink);
    let (control, inset, shift) = mark.geometry();
    let lead = inset + control.x + mark.gap();
    let size = egui::vec2(lead + words.size().x, words.size().y.max(foundations::target_size(ui)));
    let (rect, response) = match interact {
        Some((id, sense)) => {
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            (rect, ui.interact(rect, id, sense))
        }
        None => ui.allocate_exact_size(size, Sense::click()),
    };
    let painter = atoms::full_opacity(ui);
    let area = Rect::from_center_size(
        egui::pos2(rect.left() + inset + control.x / 2.0, rect.center().y + shift),
        control,
    );
    match mark {
        Mark::Checkbox => paint_checkbox(&painter, area, checked, enabled, p),
        Mark::Switch => paint_switch(&painter, area, checked, enabled, invalid, p),
        Mark::Radio => paint_radio(&painter, area, checked, enabled, invalid, p),
    }
    let at = egui::pos2(rect.left() + lead, rect.center().y - words.size().y / 2.0);
    painter.galley(at, words, ink);
    if response.has_focus() {
        // The browser draws its outline around the native control.
        let radius = match mark {
            Mark::Checkbox => 0.0,
            Mark::Switch | Mark::Radio => control.y / 2.0,
        };
        atoms::focus_outline(ui, area, radius, p.focus);
    }
    response
}

fn paint_checkbox(painter: &egui::Painter, square: Rect, checked: bool, enabled: bool, p: Palette) {
    let accent = if enabled { p.accent } else { p.muted };
    if checked {
        painter.rect_filled(square, foundations::RADIUS_SMALL / 2.0, accent);
        icons::paint(painter, square.shrink(foundations::SPACE_HALF), Icon::Check, p.on_accent);
    } else {
        let border = if enabled {
            p.input_border
        } else {
            p.control_border
        };
        painter.rect(
            square,
            foundations::RADIUS_SMALL / 2.0,
            if enabled { p.paper } else { p.canvas },
            Stroke::new(foundations::BORDER_WIDTH, border),
            egui::StrokeKind::Inside,
        );
    }
}

fn paint_switch(
    painter: &egui::Painter,
    track: Rect,
    on: bool,
    enabled: bool,
    invalid: bool,
    p: Palette,
) {
    let round = track.height() / 2.0;
    let (fill, border, thumb) = match (enabled, on) {
        (false, _) => (p.canvas, p.control_border, p.muted),
        (true, true) => (p.accent, p.accent, p.on_accent),
        (true, false) => (p.recessed, p.control_border, p.control_border),
    };
    painter.rect_filled(track, round, fill);
    if enabled {
        let stroke = if invalid {
            atoms::invalid_stroke(p)
        } else {
            Stroke::new(foundations::BORDER_WIDTH, border)
        };
        painter.rect_stroke(track, round, stroke, egui::StrokeKind::Inside);
    } else {
        let edge = track.shrink(foundations::BORDER_WIDTH / 2.0);
        painter.extend(egui::Shape::dashed_line(
            &stadium(edge),
            Stroke::new(foundations::BORDER_WIDTH, border),
            atoms::DASH,
            atoms::DASH,
        ));
    }
    // The thumb fills 70 percent of a tile as tall as the inside of the
    // track, at its inline start when off and its inline end when on.
    let inner = track.shrink(foundations::BORDER_WIDTH);
    let tile = inner.height();
    let x = if on {
        inner.right() - tile / 2.0
    } else {
        inner.left() + tile / 2.0
    };
    painter.circle_filled(egui::pos2(x, inner.center().y), tile / 2.0 * 0.73, thumb);
}

pub(super) fn paint_radio(
    painter: &egui::Painter,
    circle: Rect,
    checked: bool,
    enabled: bool,
    invalid: bool,
    p: Palette,
) {
    let centre = circle.center();
    let radius = circle.width() / 2.0;
    let (fill, border) = match (enabled, checked) {
        (false, _) => (p.canvas, p.control_border),
        (true, true) => (p.paper, p.accent),
        (true, false) => (p.paper, p.input_border),
    };
    let stroke = if invalid && enabled {
        atoms::invalid_stroke(p)
    } else {
        Stroke::new(foundations::BORDER_WIDTH, border)
    };
    painter.circle_filled(centre, radius, fill);
    painter.circle_stroke(centre, radius - stroke.width / 2.0, stroke);
    if checked {
        let dot = if enabled { p.accent } else { p.muted };
        painter.circle_filled(centre, radius - foundations::SPACE_1, dot);
    }
}

/// The outline of a pill filling `rect`, its ends half circles.
fn stadium(rect: Rect) -> Vec<egui::Pos2> {
    const STEPS: u16 = 12;
    let round = rect.height() / 2.0;
    let half_turn = |centre: egui::Pos2, from: f32| {
        (0..=STEPS).map(move |step| {
            let angle = from + std::f32::consts::PI * f32::from(step) / f32::from(STEPS);
            centre + round * egui::vec2(angle.cos(), angle.sin())
        })
    };
    let right = egui::pos2(rect.right() - round, rect.center().y);
    let left = egui::pos2(rect.left() + round, rect.center().y);
    let mut points: Vec<egui::Pos2> = half_turn(right, -std::f32::consts::FRAC_PI_2)
        .chain(half_turn(left, std::f32::consts::FRAC_PI_2))
        .collect();
    points.push(points[0]);
    points
}
