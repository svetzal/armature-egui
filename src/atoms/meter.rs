//! Armature's meter: a value in a known range, such as disk use or a score.

use crate::foundations::{self, Palette};
use egui::{Color32, Rect, Response, Role, Sense, Ui, WidgetInfo};

/// A labelled meter: Armature's `meter` atom, with the meter role.
///
/// A meter shows a value in a known range, such as disk use or a score. It
/// is not progress: nothing is under way and it does not move on its own.
/// The label stands above a bar the full width of its container, with
/// fully round ends and no border, so it does not look like progress. The
/// value words stand at the end of the label row, in tabular figures, and
/// are the meter's value text: the rounded percentage of the range unless
/// [`Meter::value_label`] gives others.
///
/// With no [`Meter::low`], [`Meter::high`] or [`Meter::optimum`], the fill
/// is ink. With any of them, its tone follows HTML's meter element: the low
/// and high thresholds divide the range into three regions, the one holding
/// the optimum is good (success), the one next to it fair (warning) and
/// the one furthest from it poor (error). The colour is never the only
/// cue, so give the value words the tone's meaning too, such as "18 GB
/// free, low". A meter takes no focus and is not a live region.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::Meter;
///
/// ui.add(
///     Meter::new("Storage free", 18.0)
///         .range(0.0, 64.0)
///         .low(10.0)
///         .high(30.0)
///         .optimum(64.0)
///         .value_label("18 GB free, getting low"),
/// );
/// ui.add(Meter::new("Profile complete", 72.0));
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use = "add the meter with `ui.add(meter)`"]
pub struct Meter<'a> {
    label: &'a str,
    value: f64,
    min: f64,
    max: f64,
    low: Option<f64>,
    high: Option<f64>,
    optimum: Option<f64>,
    value_label: Option<&'a str>,
}

impl<'a> Meter<'a> {
    /// A meter named `label` at `value`, from 0 to 100.
    pub const fn new(label: &'a str, value: f64) -> Self {
        Self {
            label,
            value,
            min: 0.0,
            max: 100.0,
            low: None,
            high: None,
            optimum: None,
            value_label: None,
        }
    }

    /// The least and greatest values. A value outside them fills the bar no
    /// further than its ends.
    pub const fn range(mut self, min: f64, max: f64) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    /// The low threshold: the top of the low region. Default the minimum.
    pub const fn low(mut self, low: f64) -> Self {
        self.low = Some(low);
        self
    }

    /// The high threshold: the bottom of the high region. Default the
    /// maximum.
    pub const fn high(mut self, high: f64) -> Self {
        self.high = Some(high);
        self
    }

    /// The best value, whose region is good. Default the middle of the
    /// range.
    pub const fn optimum(mut self, optimum: f64) -> Self {
        self.optimum = Some(optimum);
        self
    }

    /// The value words, such as "18 GB free, low". Default the rounded
    /// percentage of the range, such as "72%".
    pub const fn value_label(mut self, words: &'a str) -> Self {
        self.value_label = Some(words);
        self
    }

    /// The share of the range below the value, from zero to one.
    fn fraction(&self) -> f64 {
        if self.max > self.min {
            (self.value.clamp(self.min, self.max) - self.min) / (self.max - self.min)
        } else {
            0.0
        }
    }

    /// The value words.
    fn value_words(&self) -> String {
        self.value_label
            .map_or_else(|| format!("{}%", (self.fraction() * 100.0).round()), str::to_owned)
    }

    /// The meter's tone, as HTML's meter element sets it: the low and high
    /// thresholds default to the ends and are held in the range, and the
    /// optimum defaults to the middle.
    fn tone(&self) -> MeterTone {
        if self.low.is_none() && self.high.is_none() && self.optimum.is_none() {
            return MeterTone::Neutral;
        }
        let (min, max) = (self.min, self.max.max(self.min));
        let value = self.value.clamp(min, max);
        let low = self.low.unwrap_or(min).clamp(min, max);
        let high = self.high.unwrap_or(max).clamp(low, max);
        let optimum = self.optimum.unwrap_or(f64::midpoint(min, max)).clamp(min, max);
        let region = |below, between, above| {
            if value < low {
                below
            } else if value > high {
                above
            } else {
                between
            }
        };
        if optimum < low {
            region(MeterTone::Good, MeterTone::Fair, MeterTone::Poor)
        } else if optimum > high {
            region(MeterTone::Poor, MeterTone::Fair, MeterTone::Good)
        } else {
            region(MeterTone::Fair, MeterTone::Good, MeterTone::Fair)
        }
    }
}

/// How good a meter's value is, which colours its fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MeterTone {
    Neutral,
    Good,
    Fair,
    Poor,
}

impl MeterTone {
    const fn fill(self, p: Palette) -> Color32 {
        match self {
            Self::Neutral => p.ink,
            Self::Good => p.success_emphasis,
            Self::Fair => p.warning_emphasis,
            Self::Poor => p.error_emphasis,
        }
    }
}

impl egui::Widget for Meter<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        let width = ui.available_width();
        let line = foundations::TEXT_CONTROL * foundations::LINE_HEIGHT;
        let words = self.value_words();
        let height = line + foundations::SPACE_2 + foundations::SPACE_2;
        let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
        let painter = ui.painter();
        let label = painter.layout_no_wrap(
            self.label.to_owned(),
            foundations::emphasis(ui, foundations::TEXT_CONTROL),
            p.ink,
        );
        painter.galley(
            egui::pos2(rect.left(), rect.top() + (line - label.size().y) / 2.0),
            label,
            p.ink,
        );
        let font = egui::FontId::proportional(foundations::TEXT_CONTROL);
        let value = painter.layout_no_wrap(words.clone(), foundations::tabular(ui, font), p.muted);
        let at =
            egui::pos2(rect.right() - value.size().x, rect.top() + (line - value.size().y) / 2.0);
        painter.galley(at, value, p.muted);
        let bar = Rect::from_min_max(
            egui::pos2(rect.left(), rect.bottom() - foundations::SPACE_2),
            rect.max,
        );
        let round = foundations::SPACE_2 / 2.0;
        painter.rect_filled(bar, round, p.line);
        // The bar clips the fill to its round ends, as the meter's overflow
        // does in a browser: the fill is the whole bar shape, cut at the
        // value.
        // A share of the range is between 0 and 1, so a float holds it.
        #[allow(clippy::cast_possible_truncation)]
        let end = bar.left() + bar.width() * self.fraction() as f32;
        if end > bar.left() {
            let mut clip = bar;
            clip.set_right(end);
            painter.with_clip_rect(clip.intersect(painter.clip_rect())).rect_filled(
                bar,
                round,
                self.tone().fill(p),
            );
        }
        response.widget_info(|| WidgetInfo::labeled(Role::Meter, true, self.label));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_numeric_value(self.value.clamp(self.min, self.max.max(self.min)));
            node.set_min_numeric_value(self.min);
            node.set_max_numeric_value(self.max.max(self.min));
            node.set_value(words);
        });
        response
    }
}

#[cfg(test)]
mod tests {
    use super::{Meter, MeterTone};

    /// The tone of a meter of `value` on Phoenix's test meter "Disk".
    fn disk(value: f64) -> Meter<'static> {
        Meter::new("Disk", value)
    }

    #[test]
    fn with_no_thresholds_and_no_optimum_it_is_neutral() {
        assert_eq!(disk(72.0).tone(), MeterTone::Neutral);
    }

    #[test]
    fn an_optimum_above_high_is_good_above_high_fair_between_poor_below_low() {
        let tone = |value| disk(value).range(0.0, 64.0).low(10.0).high(30.0).optimum(64.0).tone();
        assert_eq!(tone(40.0), MeterTone::Good);
        assert_eq!(tone(30.0), MeterTone::Fair);
        assert_eq!(tone(10.0), MeterTone::Fair);
        assert_eq!(tone(9.0), MeterTone::Poor);
    }

    #[test]
    fn an_optimum_below_low_is_good_below_low_fair_between_poor_above_high() {
        let tone =
            |value| disk(value).range(0.0, 1000.0).low(200.0).high(500.0).optimum(0.0).tone();
        assert_eq!(tone(180.0), MeterTone::Good);
        assert_eq!(tone(200.0), MeterTone::Fair);
        assert_eq!(tone(500.0), MeterTone::Fair);
        assert_eq!(tone(501.0), MeterTone::Poor);
    }

    #[test]
    fn an_optimum_between_the_thresholds_is_good_between_them_and_fair_outside() {
        let tone = |value| disk(value).low(20.0).high(80.0).optimum(50.0).tone();
        assert_eq!(tone(50.0), MeterTone::Good);
        assert_eq!(tone(10.0), MeterTone::Fair);
        assert_eq!(tone(90.0), MeterTone::Fair);
    }

    #[test]
    fn missing_thresholds_default_to_the_ends_and_the_optimum_to_the_middle() {
        assert_eq!(disk(90.0).low(25.0).tone(), MeterTone::Good);
        assert_eq!(disk(10.0).low(25.0).tone(), MeterTone::Fair);
        assert_eq!(disk(10.0).high(75.0).tone(), MeterTone::Good);
        assert_eq!(disk(90.0).high(75.0).tone(), MeterTone::Fair);
        assert_eq!(disk(10.0).optimum(0.0).tone(), MeterTone::Good, "one region");
        assert_eq!(disk(10.0).optimum(100.0).high(50.0).tone(), MeterTone::Fair);
    }

    #[test]
    fn thresholds_are_held_in_the_range_and_high_is_never_below_low() {
        let tone = disk(5.0).low(-50.0).high(-10.0).optimum(100.0).tone();
        assert_eq!(tone, MeterTone::Good, "low and high are both 0, so 5 is above high");
        assert_eq!(disk(50.0).low(60.0).high(40.0).optimum(100.0).tone(), MeterTone::Poor);
    }

    #[test]
    fn the_words_are_the_rounded_percentage_of_the_range_by_default() {
        assert_eq!(disk(30.0).range(20.0, 40.0).value_words(), "50%");
        assert_eq!(disk(140.0).value_words(), "100%");
        assert_eq!(disk(5.0).range(5.0, 5.0).value_words(), "0%");
        assert_eq!(disk(18.0).value_label("18 GB free, low").value_words(), "18 GB free, low");
    }
}
