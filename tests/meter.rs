//! Armature's meter, as its contract section "Meter" sets it.

#[path = "support/keys.rs"]
mod keys;
mod support;

use armature_egui::atoms::{self, ButtonVariant, Meter};
use armature_egui::foundations::{self, Palette};
use egui::accesskit::Role;
use egui::epaint::{RectShape, Shape};
use egui::{Key, Rect};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

/// The catalogue's meters, with "Before" and "After" around them: "Storage
/// free" at `free` of 64 GB, low at 10, high at 30 and best at 64;
/// "Profile complete" at 72 with no thresholds; and "Response time" at 180
/// of 1000 ms, best at 0.
fn meters(free: f64) -> Harness<'static, Option<Palette>> {
    let mut harness = harness().build_ui_state(
        move |ui, palette: &mut Option<Palette>| {
            *palette = Some(foundations::palette(ui));
            atoms::button(ui, "Before", ButtonVariant::Secondary);
            let words = format!("{free} GB free");
            ui.add(
                Meter::new("Storage free", free)
                    .range(0.0, 64.0)
                    .low(10.0)
                    .high(30.0)
                    .optimum(64.0)
                    .value_label(&words),
            );
            ui.add(Meter::new("Profile complete", 72.0));
            ui.add(
                Meter::new("Response time", 180.0)
                    .range(0.0, 1000.0)
                    .low(200.0)
                    .high(500.0)
                    .optimum(0.0)
                    .value_label("180 ms, fast"),
            );
            atoms::button(ui, "After", ButtonVariant::Secondary);
        },
        None,
    );
    harness.run();
    harness
}

fn palette(harness: &Harness<'_, Option<Palette>>) -> Palette {
    harness.state().expect("drawn")
}

/// The bar rectangles drawn inside `meter`'s rect, `space-2` tall, with the
/// clip each was drawn in.
fn bars(harness: &Harness<'_, Option<Palette>>, meter: Rect) -> Vec<(RectShape, Rect)> {
    harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Rect(rect)
                if (rect.rect.height() - foundations::SPACE_2).abs() < 0.01
                    && meter.contains_rect(rect.rect) =>
            {
                Some((rect.clone(), clipped.clip_rect))
            }
            _ => None,
        })
        .collect()
}

fn meter<'h>(harness: &'h Harness<'_, Option<Palette>>, label: &'h str) -> egui_kittest::Node<'h> {
    harness.get_by_role_and_label(Role::Meter, label)
}

#[test]
fn a_meter_is_named_by_its_label_with_its_value_range_and_value_words() {
    let harness = meters(18.0);
    let storage = meter(&harness, "Storage free").accesskit_node();
    assert_eq!(storage.numeric_value(), Some(18.0));
    assert_eq!(storage.min_numeric_value(), Some(0.0));
    assert_eq!(storage.max_numeric_value(), Some(64.0));
    assert_eq!(storage.value().as_deref(), Some("18 GB free"));
    let profile = meter(&harness, "Profile complete").accesskit_node();
    assert_eq!(profile.value().as_deref(), Some("72%"), "the rounded percentage by default");
}

#[test]
fn a_meter_is_not_focusable_and_not_a_live_region() {
    let mut harness = meters(18.0);
    harness.get_by_label("Before").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("After").is_focused(), "Tab passes every meter");
    assert_eq!(
        meter(&harness, "Storage free").accesskit_node().live(),
        egui::accesskit::Live::Off
    );
}

#[test]
fn the_bar_spans_the_width_on_a_line_track_and_the_fill_runs_full_height_to_the_value() {
    let harness = meters(72.0);
    let p = palette(&harness);
    let rect = meter(&harness, "Profile complete").rect();
    let drawn = bars(&harness, rect);
    let (track, _) = &drawn[0];
    assert_eq!(track.fill, p.line);
    assert_eq!(track.rect.x_range(), rect.x_range(), "the bar spans the width");
    assert!((track.rect.bottom() - rect.bottom()).abs() < 0.01, "below the label row");
    assert_eq!(track.corner_radius, egui::CornerRadius::same(4), "fully round ends");
    assert!(track.stroke.is_empty(), "no border");
    let (fill, clip) = &drawn[1];
    assert_eq!(fill.fill, p.ink, "neutral without thresholds");
    assert_eq!(fill.rect, track.rect, "the fill is the bar's full height, cut at the value");
    let end = rect.left() + rect.width() * 0.72;
    assert!((clip.right() - end).abs() < 0.01);
    assert!((clip.left() - rect.left()).abs() < 0.01);
}

#[test]
fn the_fill_takes_the_tone_of_the_value_s_region() {
    let p = palette(&meters(40.0));
    for (free, colour) in [
        (40.0, p.success_emphasis),
        (24.0, p.warning_emphasis),
        (8.0, p.error_emphasis),
    ] {
        let harness = meters(free);
        let rect = meter(&harness, "Storage free").rect();
        assert_eq!(bars(&harness, rect)[1].0.fill, colour, "at {free} GB");
    }
    let harness = meters(40.0);
    let rect = meter(&harness, "Response time").rect();
    assert_eq!(bars(&harness, rect)[1].0.fill, p.success_emphasis, "180 ms is fast");
}

#[test]
fn an_empty_meter_draws_only_its_track() {
    let harness = meters(0.0);
    let rect = meter(&harness, "Storage free").rect();
    assert_eq!(bars(&harness, rect).len(), 1);
}

#[test]
fn the_label_row_has_the_label_at_the_start_and_muted_tabular_words_at_the_end() {
    let harness = meters(18.0);
    let p = palette(&harness);
    let rect = meter(&harness, "Storage free").rect();
    let text = |words: &str| {
        harness
            .output()
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                Shape::Text(text) if text.galley.text() == words => Some(text.clone()),
                _ => None,
            })
            .expect("drawn")
    };
    let label = text("Storage free");
    let words = text("18 GB free");
    assert_eq!(label.fallback_color, p.ink);
    assert_eq!(words.fallback_color, p.muted);
    let font =
        |shape: &egui::epaint::TextShape| shape.galley.job.sections[0].format.font_id.clone();
    assert_eq!(font(&label).family, egui::FontFamily::Name("armature-emphasis".into()));
    assert_eq!(font(&words).family, egui::FontFamily::Name("armature-tabular".into()));
    assert!((font(&label).size - foundations::TEXT_CONTROL).abs() < f32::EPSILON);
    assert!((words.visual_bounding_rect().right() - rect.right()).abs() < 1.0);
    let line = foundations::TEXT_CONTROL * foundations::LINE_HEIGHT;
    let expected = line + foundations::SPACE_2 * 2.0;
    assert!((rect.height() - expected).abs() < 0.01, "label row, gap, bar");
}
