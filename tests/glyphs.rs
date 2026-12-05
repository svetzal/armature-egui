//! The application's own glyphs draw as the base set's do.

mod support;

use armature_egui::atoms::{self, Button};
use armature_egui::icons::{Glyph, Icon};
use armature_egui::molecules::IconButton;
use egui::Role;
use egui::epaint::Shape;
use egui_kittest::kittest::Queryable;
use support::harness;

/// Lucide's `plus`, as the base set holds it.
const PLUS: &str = r#"<path d="M5 12h14" /><path d="M12 5v14" />"#;

/// The shapes one settled pass of `draw` paints, with Armature's theme.
fn shapes(mut draw: impl FnMut(&mut egui::Ui)) -> Vec<Shape> {
    let ctx = egui::Context::default();
    armature_egui::foundations::install(&ctx, armature_egui::foundations::Theme::default());
    let mut shapes = vec![];
    for _ in 0..2 {
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| draw(ui));
        output.textures_delta.clear();
        shapes = output.shapes.into_iter().map(|clipped| clipped.shape).collect();
    }
    shapes
}

#[test]
fn an_svg_glyph_draws_as_the_base_set_icon_with_the_same_markup() {
    let base = shapes(|ui| {
        atoms::icon(ui, Icon::Plus);
    });
    let own = shapes(|ui| {
        atoms::icon(ui, Glyph::Svg(PLUS));
    });
    assert!(!own.is_empty(), "the glyph is drawn");
    assert_eq!(own, base);
}

#[test]
fn an_svg_glyph_is_drawn_in_the_text_colour() {
    let ink = egui::Color32::from_rgb(10, 20, 30);
    let drawn = shapes(|ui| {
        ui.visuals_mut().override_text_color = Some(ink);
        atoms::icon(ui, Glyph::Svg(r#"<line x1="4" y1="4" x2="20" y2="20" />"#));
    });
    let colours: Vec<_> = drawn
        .iter()
        .filter_map(|shape| match shape {
            Shape::Path(path) => Some(path.stroke.color.clone()),
            Shape::Circle(circle) => Some(egui::epaint::ColorMode::Solid(circle.fill)),
            _ => None,
        })
        .collect();
    assert!(!colours.is_empty(), "the glyph is drawn");
    let solid = egui::epaint::ColorMode::Solid(ink);
    assert!(colours.iter().all(|colour| *colour == solid), "{colours:?}");
}

#[test]
fn elements_outside_the_base_sets_forms_are_not_drawn() {
    let drawn = shapes(|ui| {
        atoms::icon(ui, Glyph::Svg(r#"<polygon points="1,1 5,5 1,5" /><text>A</text>"#));
    });
    assert!(drawn.is_empty(), "{drawn:?}");
}

#[test]
fn buttons_and_icon_buttons_take_the_applications_glyph_and_keep_their_names() {
    let harness = harness().build_ui(|ui| {
        ui.add(Button::new("Add example").icon(Glyph::Svg(PLUS)));
        ui.add(IconButton::new("Add tree", Glyph::Svg(PLUS)));
    });
    harness.get_by_role_and_label(Role::Button, "Add example");
    harness.get_by_role_and_label(Role::Button, "Add tree");
    let words_only = shapes(|ui| {
        ui.add(Button::new("Add example"));
    });
    let with_glyph = shapes(|ui| {
        ui.add(Button::new("Add example").icon(Glyph::Svg(PLUS)));
    });
    assert!(with_glyph.len() > words_only.len(), "the glyph adds its outlines");
}
