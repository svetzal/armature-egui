//! Armature's progress atom.

use super::paint::next_animation_frame;
use crate::foundations;
use egui::{Rect, Response, Role, Sense, Stroke, Ui, WidgetInfo};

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
}
