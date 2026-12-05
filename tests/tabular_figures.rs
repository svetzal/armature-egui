//! Figures that Armature sets with `font-variant-numeric: tabular-nums` take
//! the same width for every digit.

use armature_egui::atoms::Progress;
use armature_egui::foundations::{self, Theme};
use armature_egui::molecules::{Pagination, facts, pagination};
use armature_egui::organisms::{Column, DataTable, cell_text};
use armature_egui::templates::{ListInspector, ListItem};
use egui::epaint::Shape;

/// The width of each text shape `draw` paints, by its words, after a
/// context with Armature's fonts has settled.
fn widths(mut draw: impl FnMut(&mut egui::Ui)) -> Vec<(String, f32)> {
    let ctx = egui::Context::default();
    foundations::install(&ctx, Theme::default());
    let mut widths = vec![];
    for _ in 0..3 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 600.0),
            )),
            ..egui::RawInput::default()
        };
        let mut output = ctx.run_ui(input, |ui| draw(ui));
        output.textures_delta.clear();
        widths = output
            .shapes
            .into_iter()
            .filter_map(|clipped| match clipped.shape {
                Shape::Text(text) => Some((text.galley.text().to_owned(), text.galley.size().x)),
                _ => None,
            })
            .collect();
    }
    widths
}

fn width(widths: &[(String, f32)], words: &str) -> f32 {
    widths
        .iter()
        .find(|(text, _)| text == words)
        .unwrap_or_else(|| panic!("{words:?} is drawn, among {widths:?}"))
        .1
}

/// Ones and eights: the narrowest and a wide Barlow figure.
const NARROW: &str = "111";
const WIDE: &str = "888";

#[test]
fn tabular_figures_are_all_one_width_in_both_weights() {
    let drawn = widths(|ui| {
        let regular = egui::FontId::proportional(16.0);
        let emphasis = foundations::emphasis(ui, 16.0);
        for (words, font) in [("111", regular.clone()), ("888", regular.clone())] {
            ui.label(egui::RichText::new(words).font(font));
        }
        for (words, font) in [
            ("1111", foundations::tabular(ui, regular.clone())),
            ("8888", foundations::tabular(ui, regular)),
            ("11111", foundations::tabular(ui, emphasis.clone())),
            ("88888", foundations::tabular(ui, emphasis)),
        ] {
            ui.label(egui::RichText::new(words).font(font));
        }
    });
    assert!(width(&drawn, "111") < width(&drawn, "888"), "Barlow's own figures differ");
    assert_eq!(width(&drawn, "1111"), width(&drawn, "8888"));
    assert_eq!(width(&drawn, "11111"), width(&drawn, "88888"));
    let regular_figure = width(&drawn, "8888") / 4.0;
    let emphasis_figure = width(&drawn, "88888") / 5.0;
    assert!(emphasis_figure > regular_figure, "the emphasis weight stays");
}

#[test]
fn fact_values_have_tabular_figures() {
    let drawn = widths(|ui| {
        facts(ui, |facts| {
            facts.text("Height", NARROW);
            facts.text("Girth", WIDE);
        });
    });
    assert_eq!(width(&drawn, NARROW), width(&drawn, WIDE));
}

#[test]
fn a_numeric_column_has_tabular_figures_and_a_text_column_does_not() {
    let columns = [Column::new("Name"), Column::new("Height").numeric()];
    let rows = [(NARROW, NARROW), (WIDE, WIDE)];
    let keys = [0_usize, 1];
    let drawn = widths(|ui| {
        DataTable::new("trees", "Trees", &columns).show(ui, &keys, None, |ui, key, column| {
            let (name, height) = rows[*key];
            let words = if column == 0 {
                format!("{name} m")
            } else {
                height.to_owned()
            };
            cell_text(ui, &words)
        });
    });
    assert_eq!(width(&drawn, NARROW), width(&drawn, WIDE));
    assert!(width(&drawn, "111 m") < width(&drawn, "888 m"));
}

#[test]
fn the_pagination_range_has_tabular_figures() {
    let drawn = widths(|ui| {
        for words in [NARROW, WIDE] {
            let controls =
                Pagination::new(1, 2, 1, 10, 20).range_label(move |_, _, _| words.to_owned());
            let _ = pagination(ui, &controls);
        }
    });
    assert_eq!(width(&drawn, NARROW), width(&drawn, WIDE));
}

#[test]
fn the_result_count_has_tabular_figures() {
    let drawn =
        widths(|ui| {
            for (salt, words) in [("narrow", NARROW), ("wide", WIDE)] {
                let items = [ListItem {
                    key: 1,
                    label: "Alder",
                    secondary: None,
                }];
                let _ = ListInspector::new(salt, "Trees")
                    .count_label(move |_| words.to_owned())
                    .show(ui, "", &items, None, |_| ());
            }
        });
    assert_eq!(width(&drawn, NARROW), width(&drawn, WIDE));
}

#[test]
fn progress_value_words_have_tabular_figures() {
    let drawn = widths(|ui| {
        ui.add(Progress::new("Import").value(1.0, 4.0).value_label(NARROW));
        ui.add(Progress::new("Export").value(1.0, 4.0).value_label(WIDE));
    });
    assert_eq!(width(&drawn, NARROW), width(&drawn, WIDE));
}
