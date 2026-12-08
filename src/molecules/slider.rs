//! Armature's slider field: a labelled single-thumb slider, as the APG
//! Slider on a native range input.

use super::field_messages;
use crate::atoms;
use crate::foundations::{self, Palette};
use crate::keys;
use egui::{Key, Rect, Response, Role, Sense, Stroke, Ui, Widget, accesskit};

/// A labelled slider with an optional hint and error: Armature's `field` of
/// type `range`, the WAI-ARIA Slider pattern with one thumb.
///
/// The label row has the label at its start and the value, with the
/// application's unit, in tabular figures at its end. Below it the track
/// spans the field, accent from its start to the thumb's centre and line
/// colour after. The slider is one Tab stop, named by the label. Right and
/// Up increase the value by a step, Left and Down decrease it; Page Up and
/// Page Down move a tenth of the range, and at least a step; Home and End
/// go to the minimum and maximum. Every key stops at the ends. A press on
/// the track moves the thumb there and a drag follows the pointer, on the
/// steps. The response reports a change each time the value changes.
///
/// The range is 0 to 100 in steps of 1 unless [`SliderField::range`] and
/// [`SliderField::step`] set others. The application owns the value; a
/// value outside the range or between steps is shown on the nearest step
/// within it, and the slider moves on from there.
///
/// Assistive technology meets a slider with the value, minimum, maximum and
/// step, whose value text is the value with the unit, such as "40%". The
/// hint and error sit beneath the track and describe it; it reports itself
/// invalid, and draws the error border around the track, while it has an
/// error. In a disabled [`Ui`] it is no Tab stop, its track and thumb are
/// muted, and so are its label and value.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::SliderField;
///
/// let mut brightness = 40.0;
/// let slider = SliderField::new("Brightness", &mut brightness).step(5.0).unit("%");
/// if ui.add(slider).changed() {
///     // Apply the new brightness.
/// }
/// # });
/// ```
#[must_use = "add the field with `ui.add(field)`"]
pub struct SliderField<'a> {
    label: &'a str,
    value: &'a mut f64,
    range: Range,
    unit: &'a str,
    hint: Option<&'a str>,
    error: Option<&'a str>,
}

impl<'a> SliderField<'a> {
    /// A slider named `label` for `value`, from 0 to 100 in steps of 1.
    pub fn new(label: &'a str, value: &'a mut f64) -> Self {
        Self {
            label,
            value,
            range: Range::default(),
            unit: "",
            hint: None,
            error: None,
        }
    }

    /// The least and greatest values. A maximum below the minimum is the
    /// minimum, as a browser's range input takes it.
    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.range.min = min;
        self.range.max = max.max(min);
        self
    }

    /// The distance between values the slider can take. A step that is not
    /// above zero is 1, as a browser's range input takes it.
    pub fn step(mut self, step: f64) -> Self {
        self.range.step = if step > 0.0 { step } else { 1.0 };
        self
    }

    /// The words after the value, such as `"%"` or `" km"`, in the label row
    /// and the value text.
    pub fn unit(mut self, unit: &'a str) -> Self {
        self.unit = unit;
        self
    }

    /// Guidance that stays visible beneath the track.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// The validation error to show, or `None` when the value is valid.
    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }
}

impl Widget for SliderField<'_> {
    /// Returns the slider's response; it reports a change when the value
    /// changes.
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
            let enabled = ui.is_enabled();
            let id = ui.make_persistent_id(("slider", self.label));
            let shown = self.range.settle(*self.value);
            let label = label_row(ui, self.label, &self.range.words(shown, self.unit), p);
            let height = foundations::target_size(ui);
            let (rect, _) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), height), Sense::hover());
            let mut response = ui.interact(rect, id, Sense::click_and_drag());
            if label.clicked() {
                response.request_focus();
            }
            let track = Track::new(rect, self.error.is_some());
            let mut value = shown;
            if let Some(x) = pressed_at(ui, &response) {
                value = self.range.settle(self.range.at(track.fraction_at(x)));
            }
            value = keyed(ui, &response, &self.range, value);
            value = assisted(ui, id, &self.range, value);
            // Both are settled on the same steps, so equal values are equal
            // to the bit.
            #[allow(clippy::float_cmp)]
            let moved = value != shown;
            if moved {
                *self.value = value;
                response.mark_changed();
            }
            if enabled {
                response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
            }
            let words = self.range.words(value, self.unit);
            describe(ui, id, self.label, &self.range, value, &words);
            track.paint(ui, &response, self.range.fraction(value), p);
            field_messages(ui, &[id], self.hint, self.error, p);
            response
        })
        .inner
    }
}

/// The label row: the label at the start and the value words in tabular
/// figures at the end, both muted while disabled. Returns the label's
/// response, which a click on gives the slider the focus, as a browser's
/// label does.
fn label_row(ui: &mut Ui, label: &str, value: &str, p: Palette) -> Response {
    let ink = if ui.is_enabled() { p.ink } else { p.muted };
    let line = foundations::TEXT_BASE * foundations::LINE_HEIGHT;
    let base = egui::FontId::proportional(foundations::TEXT_BASE);
    let value = text(ui, value, foundations::tabular(ui, base), ink, f32::INFINITY);
    let room = ui.available_width() - value.size().x - foundations::SPACE_2;
    let font = foundations::emphasis(ui, foundations::TEXT_BASE);
    let words = text(ui, label, font, ink, room.max(0.0));
    let height = words.size().y.max(line);
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), height), Sense::CLICK);
    let painter = atoms::full_opacity(ui);
    painter.galley(rect.min, words, ink);
    painter.galley(egui::pos2(rect.right() - value.size().x, rect.top()), value, ink);
    // The value words are the slider's value text, so only the label is
    // read here.
    let enabled = ui.is_enabled();
    response.widget_info(|| egui::WidgetInfo::labeled(Role::Label, enabled, label));
    response
}

/// `words` laid out at Armature's line height, wrapping at `width`.
fn text(
    ui: &Ui,
    words: &str,
    font_id: egui::FontId,
    colour: egui::Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let format = egui::TextFormat {
        line_height: Some(font_id.size * foundations::LINE_HEIGHT),
        font_id,
        color: colour,
        ..Default::default()
    };
    let mut job = egui::text::LayoutJob::single_section(words.to_owned(), format);
    job.wrap.max_width = width;
    ui.painter().layout_job(job)
}

/// Where the pointer presses or drags on the slider, giving it the focus
/// when the press starts, as a browser's range input takes it.
fn pressed_at(ui: &Ui, response: &Response) -> Option<f32> {
    if !response.is_pointer_button_down_on() {
        return None;
    }
    if ui.input(|input| input.pointer.any_pressed()) {
        response.request_focus();
    }
    response.interact_pointer_pos().map(|at| at.x)
}

/// The value after this frame's keys, from `value`.
fn keyed(ui: &Ui, response: &Response, range: &Range, value: f64) -> f64 {
    if !response.has_focus() {
        return value;
    }
    let mut at = value;
    for key in keys::pressed_alone(ui) {
        if let Some(to) = range.moved(at, key) {
            if matches!(key, Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown) {
                keys::hold_focus(ui);
            }
            at = to;
        }
    }
    at
}

/// The value after this frame's requests from assistive technology, from
/// `value`: a value it set, then its increments less its decrements.
fn assisted(ui: &Ui, id: egui::Id, range: &Range, value: f64) -> f64 {
    use accesskit::{Action, ActionData};
    ui.input(|input| {
        let set = input
            .accesskit_action_requests(id, Action::SetValue)
            .filter_map(|request| match request.data {
                Some(ActionData::NumericValue(to)) => Some(to),
                _ => None,
            })
            .last();
        let count = |action| input.num_accesskit_action_requests(id, action);
        // A frame's action requests are few, so they are exact as floats.
        #[allow(clippy::cast_precision_loss)]
        let steps = count(Action::Increment) as f64 - count(Action::Decrement) as f64;
        range.settle(set.unwrap_or(value) + steps * range.step)
    })
}

/// The slider's node: its role, name, value, bounds, step and value text,
/// and the actions that set, increment and decrement it.
fn describe(ui: &Ui, id: egui::Id, label: &str, range: &Range, value: f64, words: &str) {
    let enabled = ui.is_enabled();
    ui.ctx().accesskit_node_builder(id, |node| {
        node.set_role(Role::Slider);
        node.set_label(label);
        node.set_orientation(accesskit::Orientation::Horizontal);
        node.set_numeric_value(value);
        node.set_min_numeric_value(range.min);
        node.set_max_numeric_value(range.max);
        node.set_numeric_value_step(range.step);
        node.set_value(words);
        if enabled {
            node.add_action(accesskit::Action::SetValue);
            node.add_action(accesskit::Action::Increment);
            node.add_action(accesskit::Action::Decrement);
        }
    });
}

/// The slider's track and thumb in the control's box.
struct Track {
    control: Rect,
    invalid: bool,
}

impl Track {
    const fn new(control: Rect, invalid: bool) -> Self {
        Self { control, invalid }
    }

    /// The thumb's centre runs from half a thumb in from the start to half
    /// a thumb in from the end, as on a browser's range input. An invalid
    /// input's border takes a point from each end, as a browser's border
    /// box does.
    fn travel(&self) -> (f32, f32) {
        let border = if self.invalid {
            foundations::BORDER_WIDTH
        } else {
            0.0
        };
        let half = foundations::SPACE_4 / 2.0;
        (
            self.control.left() + border + half,
            self.control.width() - border * 2.0 - foundations::SPACE_4,
        )
    }

    /// The share of the range under `x`, between 0 and 1.
    fn fraction_at(&self, x: f32) -> f64 {
        let (start, length) = self.travel();
        if length <= 0.0 {
            return 0.0;
        }
        f64::from(((x - start) / length).clamp(0.0, 1.0))
    }

    /// Draw the track, filled to the thumb's centre, the thumb at
    /// `fraction` of the range, and the focus ring and error border.
    fn paint(&self, ui: &Ui, response: &Response, fraction: f64, p: Palette) {
        let enabled = ui.is_enabled();
        let painter = atoms::full_opacity(ui);
        let (start, length) = self.travel();
        // A share of the range is between 0 and 1, so a float holds it.
        #[allow(clippy::cast_possible_truncation)]
        let centre_x = start + length * fraction as f32;
        let centre = egui::pos2(centre_x, self.control.center().y);
        let track = Rect::from_min_max(
            egui::pos2(self.control.left(), centre.y - foundations::SPACE_1 / 2.0),
            egui::pos2(self.control.right(), centre.y + foundations::SPACE_1 / 2.0),
        );
        let round = foundations::SPACE_1 / 2.0;
        painter.rect_filled(track, round, p.line);
        let fill = if enabled { p.accent } else { p.muted };
        let filled = Rect::from_min_max(track.min, egui::pos2(centre.x, track.max.y));
        let ends = egui::CornerRadius {
            nw: corner(round),
            sw: corner(round),
            ne: 0,
            se: 0,
        };
        painter.rect_filled(filled, ends, fill);
        let radius = foundations::SPACE_4 / 2.0;
        painter.circle(
            centre,
            radius - foundations::BORDER_WIDTH / 2.0,
            fill,
            Stroke::new(foundations::BORDER_WIDTH, p.paper),
        );
        if self.invalid {
            painter.rect_stroke(
                self.control,
                foundations::RADIUS_BASE,
                atoms::invalid_stroke(p),
                egui::StrokeKind::Inside,
            );
        }
        if response.has_focus() {
            let thumb = Rect::from_center_size(centre, egui::Vec2::splat(foundations::SPACE_4));
            atoms::focus_outline(ui, thumb, radius, p.focus);
        }
    }
}

/// A corner radius in whole points, as egui's corners take it.
fn corner(radius: f32) -> u8 {
    // The track's round ends are a couple of points.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let whole = radius.round() as u8;
    whole
}

/// The values a slider can take: from `min` to `max` in steps of `step`
/// from `min`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Range {
    min: f64,
    max: f64,
    step: f64,
}

impl Default for Range {
    fn default() -> Self {
        Self {
            min: 0.0,
            max: 100.0,
            step: 1.0,
        }
    }
}

impl Range {
    /// The digits after the point in the step, which every value keeps.
    fn decimals(&self) -> usize {
        let step = self.step.to_string();
        step.split_once('.').map_or(0, |(_, after)| after.len())
    }

    /// `value` on the nearest step, within the range, without float noise.
    fn settle(&self, value: f64) -> f64 {
        if !value.is_finite() {
            return self.min;
        }
        let steps = ((value - self.min) / self.step).round();
        let settled = round_to(self.min + steps * self.step, self.decimals());
        settled.clamp(self.min, self.max)
    }

    /// The value at `fraction` of the range.
    fn at(&self, fraction: f64) -> f64 {
        self.min + (self.max - self.min) * fraction
    }

    /// The share of the range below `value`, between 0 and 1.
    fn fraction(&self, value: f64) -> f64 {
        if self.max > self.min {
            ((value - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// A Page Up or Page Down: a tenth of the range on the steps, and at
    /// least one step.
    fn page(&self) -> f64 {
        let tenth = ((self.max - self.min) / 10.0 / self.step).round() * self.step;
        tenth.max(self.step)
    }

    /// Where `key` moves the value from `value`, or `None` for a key that
    /// does not move it.
    fn moved(&self, value: f64, key: Key) -> Option<f64> {
        let to = match key {
            Key::ArrowRight | Key::ArrowUp => value + self.step,
            Key::ArrowLeft | Key::ArrowDown => value - self.step,
            Key::PageUp => value + self.page(),
            Key::PageDown => value - self.page(),
            Key::Home => self.min,
            Key::End => self.max,
            _ => return None,
        };
        Some(self.settle(to))
    }

    /// `value` as words with `unit`: whole numbers without a point, and
    /// others with no trailing zeros, as a browser's range input writes
    /// its value.
    fn words(&self, value: f64, unit: &str) -> String {
        let digits = format!("{value:.*}", self.decimals());
        let number = if digits.contains('.') {
            digits.trim_end_matches('0').trim_end_matches('.')
        } else {
            &digits
        };
        let number = if number == "-0" { "0" } else { number };
        format!("{number}{unit}")
    }
}

/// `value` rounded to `decimals` digits after the point.
fn round_to(value: f64, decimals: usize) -> f64 {
    let digits = format!("{value:.decimals$}");
    digits.parse().unwrap_or(value)
}

#[cfg(test)]
mod tests {
    use super::{Range, round_to};
    use egui::Key;

    fn range(min: f64, max: f64, step: f64) -> Range {
        Range { min, max, step }
    }

    #[test]
    fn a_value_settles_on_the_nearest_step_within_the_range() {
        let r = range(0.0, 100.0, 5.0);
        assert!((r.settle(42.0) - 40.0).abs() < f64::EPSILON);
        assert!((r.settle(43.0) - 45.0).abs() < f64::EPSILON);
        assert!((r.settle(-10.0)).abs() < f64::EPSILON);
        assert!((r.settle(120.0) - 100.0).abs() < f64::EPSILON);
        assert!((r.settle(f64::NAN)).abs() < f64::EPSILON);
    }

    #[test]
    fn steps_count_from_the_minimum_without_float_noise() {
        let r = range(1.0, 2.0, 0.1);
        assert!((r.settle(1.3) - 1.3).abs() < f64::EPSILON);
        assert_eq!(r.words(r.settle(1.0 + 0.1 * 3.0), ""), "1.3");
        let odd = range(3.0, 20.0, 5.0);
        assert!((odd.settle(9.0) - 8.0).abs() < f64::EPSILON);
        assert!((odd.settle(20.0) - 18.0).abs() < f64::EPSILON);
    }

    #[test]
    fn a_page_is_a_tenth_of_the_range_on_the_steps_and_at_least_one_step() {
        assert!((range(0.0, 100.0, 1.0).page() - 10.0).abs() < f64::EPSILON);
        assert!((range(0.0, 50.0, 1.0).page() - 5.0).abs() < f64::EPSILON);
        assert!((range(0.0, 100.0, 15.0).page() - 15.0).abs() < f64::EPSILON);
        assert!((range(0.0, 10.0, 5.0).page() - 5.0).abs() < f64::EPSILON);
    }

    #[test]
    fn every_key_stops_at_the_ends() {
        let r = range(0.0, 10.0, 1.0);
        let moved = |value, key| r.moved(value, key).expect("a slider key");
        assert!((moved(10.0, Key::ArrowRight) - 10.0).abs() < f64::EPSILON);
        assert!((moved(0.0, Key::ArrowDown)).abs() < f64::EPSILON);
        assert!((moved(9.0, Key::PageUp) - 10.0).abs() < f64::EPSILON);
        assert!((moved(1.0, Key::PageDown)).abs() < f64::EPSILON);
        assert_eq!(r.moved(5.0, Key::Enter), None);
    }

    #[test]
    fn words_drop_a_whole_number_s_point_and_trailing_zeros() {
        let half = range(0.0, 10.0, 0.5);
        assert_eq!(half.words(2.0, " km"), "2 km");
        assert_eq!(half.words(2.5, " km"), "2.5 km");
        assert_eq!(range(0.0, 100.0, 1.0).words(40.0, "%"), "40%");
        assert_eq!(range(-1.0, 1.0, 0.25).words(-0.0, ""), "0");
    }

    #[test]
    fn the_fraction_is_zero_for_an_empty_range() {
        assert!((range(5.0, 5.0, 1.0).fraction(5.0)).abs() < f64::EPSILON);
        assert!((range(0.0, 50.0, 1.0).fraction(10.0) - 0.2).abs() < f64::EPSILON);
    }

    #[test]
    fn rounding_keeps_the_given_digits() {
        assert!((round_to(0.300_000_000_000_000_04, 1) - 0.3).abs() < f64::EPSILON);
    }
}
