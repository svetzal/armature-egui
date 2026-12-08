//! Armature's slider field, as its contract section "Slider field" sets it:
//! the APG Slider with one thumb.

mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::foundations::{self, Palette};
use armature_egui::molecules::SliderField;
use egui::accesskit::{Invalid, Orientation, Role};
use egui::epaint::{CircleShape, RectShape, Shape};
use egui::{Event, Key, Modifiers, PointerButton};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

/// The application: its three values and the changes each slider reported.
struct Settings {
    brightness: f64,
    distance: f64,
    volume: f64,
    changes: usize,
    palette: Option<Palette>,
}

/// "Before", "Brightness" (0 to 100 in fives, with a hint), "Search
/// distance" (0 to 50 km, with `error`), a disabled "Volume", and "After".
fn sliders(brightness: f64, error: Option<&'static str>) -> Harness<'static, Settings> {
    let mut harness = harness().build_ui_state(
        move |ui, settings: &mut Settings| {
            settings.palette = Some(foundations::palette(ui));
            atoms::button(ui, "Before", ButtonVariant::Secondary);
            let brightness = SliderField::new("Brightness", &mut settings.brightness)
                .step(5.0)
                .unit("%")
                .hint("Applies to every screen.");
            let distance = SliderField::new("Search distance", &mut settings.distance)
                .range(0.0, 50.0)
                .unit(" km")
                .error(error);
            let changed = ui.add(brightness).changed() | ui.add(distance).changed();
            settings.changes += usize::from(changed);
            ui.add_enabled_ui(false, |ui| {
                ui.add(SliderField::new("Volume", &mut settings.volume).unit("%"))
            });
            atoms::button(ui, "After", ButtonVariant::Secondary);
        },
        Settings {
            brightness,
            distance: 10.0,
            volume: 70.0,
            changes: 0,
            palette: None,
        },
    );
    harness.run();
    harness
}

fn slider<'h>(harness: &'h Harness<'_, Settings>, label: &'h str) -> egui_kittest::Node<'h> {
    harness.get_by_role_and_label(Role::Slider, label)
}

fn value(harness: &Harness<'_, Settings>, label: &str) -> Option<f64> {
    slider(harness, label).accesskit_node().numeric_value()
}

fn press(harness: &mut Harness<'_, Settings>, keys: &[Key]) {
    for key in keys {
        harness.key_press(*key);
        harness.run();
    }
}

fn focus(harness: &mut Harness<'_, Settings>, label: &str) {
    slider(harness, label).focus();
    harness.run();
    assert!(slider(harness, label).is_focused());
}

fn pointer(harness: &mut Harness<'_, Settings>, at: egui::Pos2, pressed: Option<bool>) {
    harness.hover_at(at);
    harness.run();
    if let Some(pressed) = pressed {
        harness.event(Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        harness.run();
    }
}

/// The point on a slider's track where the thumb's centre sits at
/// `fraction` of the range: half a thumb in from each end.
fn on_track(harness: &Harness<'_, Settings>, label: &str, fraction: f32) -> egui::Pos2 {
    let rect = slider(harness, label).rect();
    let half = foundations::SPACE_4 / 2.0;
    egui::pos2(
        rect.left() + half + (rect.width() - foundations::SPACE_4) * fraction,
        rect.center().y,
    )
}

fn palette(harness: &Harness<'_, Settings>) -> Palette {
    harness.state().palette.expect("drawn")
}

fn shapes(harness: &Harness<'_, Settings>) -> Vec<Shape> {
    harness.output().shapes.iter().map(|clipped| clipped.shape.clone()).collect()
}

/// The thumbs drawn, in order: their circles.
fn thumbs(harness: &Harness<'_, Settings>) -> Vec<CircleShape> {
    shapes(harness)
        .into_iter()
        .filter_map(|shape| match shape {
            Shape::Circle(circle) if (circle.radius - 7.5).abs() < 0.01 => Some(circle),
            _ => None,
        })
        .collect()
}

/// The track rectangles drawn, `space-1` tall, in order.
fn tracks(harness: &Harness<'_, Settings>) -> Vec<RectShape> {
    shapes(harness)
        .into_iter()
        .filter_map(|shape| match shape {
            Shape::Rect(rect) if (rect.rect.height() - foundations::SPACE_1).abs() < 0.01 => {
                Some(rect)
            }
            _ => None,
        })
        .collect()
}

/// The words drawn as `text`: where and in which font and colour.
fn words(harness: &Harness<'_, Settings>, text: &str) -> (egui::Rect, egui::FontId, egui::Color32) {
    shapes(harness)
        .into_iter()
        .find_map(|shape| match shape {
            Shape::Text(shape) if shape.galley.text() == text => {
                let format = &shape.galley.job.sections[0].format;
                Some((shape.visual_bounding_rect(), format.font_id.clone(), shape.fallback_color))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{text} is drawn"))
}

#[test]
fn the_slider_is_named_by_its_label_with_its_value_bounds_step_and_value_text() {
    let harness = sliders(40.0, None);
    let node = slider(&harness, "Brightness").accesskit_node();
    assert_eq!(node.orientation(), Some(Orientation::Horizontal));
    assert_eq!(node.numeric_value(), Some(40.0));
    assert_eq!(node.min_numeric_value(), Some(0.0));
    assert_eq!(node.max_numeric_value(), Some(100.0));
    assert_eq!(node.numeric_value_step(), Some(5.0));
    assert_eq!(node.value().as_deref(), Some("40%"));
    assert_eq!(node.description().as_deref(), Some("Applies to every screen."));
    assert_eq!(node.data().invalid(), None);
    let distance = slider(&harness, "Search distance").accesskit_node();
    assert_eq!(distance.max_numeric_value(), Some(50.0));
    assert_eq!(distance.numeric_value_step(), Some(1.0), "the step is 1 unless set");
    assert_eq!(distance.value().as_deref(), Some("10 km"));
}

#[test]
fn an_error_describes_the_slider_makes_it_invalid_and_draws_the_error_border() {
    let harness = sliders(40.0, Some("Choose 40 km or less."));
    let node = slider(&harness, "Search distance").accesskit_node();
    assert_eq!(node.description().as_deref(), Some("Choose 40 km or less."));
    assert_eq!(node.data().invalid(), Some(Invalid::True));
    let control = slider(&harness, "Search distance").rect();
    let p = palette(&harness);
    let border = shapes(&harness).into_iter().find_map(|shape| match shape {
        Shape::Rect(rect) if rect.stroke.color == p.error_emphasis => Some(rect),
        _ => None,
    });
    let border = border.expect("an error border");
    assert_eq!(border.rect, control, "around the control");
    assert!((border.stroke.width - foundations::BORDER_WIDTH * 2.0).abs() < f32::EPSILON);
    // The border takes a point from each end of the thumb's travel, as an
    // invalid range input's border box does: 10 of 50 km is a fifth of it.
    let start = control.left() + foundations::BORDER_WIDTH + foundations::SPACE_4 / 2.0;
    let travel = control.width() - foundations::BORDER_WIDTH * 2.0 - foundations::SPACE_4;
    let thumb = thumbs(&harness)[1];
    assert!((thumb.center.x - (start + travel * 0.2)).abs() < 0.01);
    let valid = sliders(40.0, None);
    let p = palette(&valid);
    assert!(
        shapes(&valid).iter().all(
            |shape| !matches!(shape, Shape::Rect(rect) if rect.stroke.color == p.error_emphasis)
        ),
        "no border while valid"
    );
}

#[test]
fn the_arrow_keys_move_a_step_and_every_change_is_reported() {
    let mut harness = sliders(40.0, None);
    focus(&mut harness, "Brightness");
    press(&mut harness, &[Key::ArrowRight]);
    assert_eq!(value(&harness, "Brightness"), Some(45.0));
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(value(&harness, "Brightness"), Some(50.0));
    press(&mut harness, &[Key::ArrowLeft, Key::ArrowDown, Key::ArrowDown]);
    assert_eq!(value(&harness, "Brightness"), Some(35.0));
    assert!((harness.state().brightness - 35.0).abs() < f64::EPSILON);
    assert_eq!(harness.state().changes, 5);
    assert!(slider(&harness, "Brightness").is_focused(), "the arrows keep the focus");
    assert_eq!(slider(&harness, "Brightness").accesskit_node().value().as_deref(), Some("35%"));
}

#[test]
fn page_keys_move_a_tenth_of_the_range_and_home_and_end_go_to_the_ends() {
    let mut harness = sliders(40.0, None);
    focus(&mut harness, "Brightness");
    press(&mut harness, &[Key::PageUp]);
    assert_eq!(value(&harness, "Brightness"), Some(50.0));
    press(&mut harness, &[Key::PageDown, Key::PageDown]);
    assert_eq!(value(&harness, "Brightness"), Some(30.0));
    press(&mut harness, &[Key::End]);
    assert_eq!(value(&harness, "Brightness"), Some(100.0));
    press(&mut harness, &[Key::Home]);
    assert_eq!(value(&harness, "Brightness"), Some(0.0));
    focus(&mut harness, "Search distance");
    press(&mut harness, &[Key::PageUp]);
    assert_eq!(value(&harness, "Search distance"), Some(15.0), "a tenth of 0 to 50");
}

#[test]
fn every_key_stops_at_the_ends_and_reports_nothing_there() {
    let mut harness = sliders(100.0, None);
    focus(&mut harness, "Brightness");
    press(&mut harness, &[Key::ArrowRight, Key::PageUp, Key::End]);
    assert_eq!(value(&harness, "Brightness"), Some(100.0));
    assert_eq!(harness.state().changes, 0);
    press(&mut harness, &[Key::Home, Key::ArrowLeft, Key::PageDown]);
    assert_eq!(value(&harness, "Brightness"), Some(0.0));
    assert_eq!(harness.state().changes, 1);
}

#[test]
fn a_key_with_a_modifier_does_not_move_the_slider() {
    let mut harness = sliders(40.0, None);
    focus(&mut harness, "Brightness");
    harness.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
    harness.run();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::End);
    harness.run();
    assert_eq!(value(&harness, "Brightness"), Some(40.0));
}

#[test]
fn each_slider_is_one_tab_stop_and_a_disabled_one_is_none() {
    let mut harness = sliders(40.0, None);
    harness.get_by_label("Before").focus();
    harness.run();
    press(&mut harness, &[Key::Tab]);
    assert!(slider(&harness, "Brightness").is_focused());
    press(&mut harness, &[Key::Tab]);
    assert!(slider(&harness, "Search distance").is_focused());
    press(&mut harness, &[Key::Tab]);
    assert!(harness.get_by_label("After").is_focused(), "Tab passes the disabled slider");
}

#[test]
fn a_press_on_the_track_moves_the_thumb_there_on_a_step_and_takes_the_focus() {
    let mut harness = sliders(40.0, None);
    let at = on_track(&harness, "Brightness", 0.62);
    pointer(&mut harness, at, Some(true));
    assert_eq!(value(&harness, "Brightness"), Some(60.0), "62 is nearest the step at 60");
    assert!(slider(&harness, "Brightness").is_focused());
    pointer(&mut harness, at, Some(false));
    assert_eq!(value(&harness, "Brightness"), Some(60.0));
    assert_eq!(harness.state().changes, 1);
}

#[test]
fn a_drag_follows_the_pointer_on_the_steps_and_reports_each_change() {
    let mut harness = sliders(40.0, None);
    let start = on_track(&harness, "Brightness", 0.4);
    pointer(&mut harness, start, Some(true));
    assert_eq!(harness.state().changes, 0, "a press on the thumb leaves the value");
    let at = on_track(&harness, "Brightness", 0.52);
    pointer(&mut harness, at, None);
    assert_eq!(value(&harness, "Brightness"), Some(50.0));
    let at = on_track(&harness, "Brightness", 0.83);
    pointer(&mut harness, at, None);
    assert_eq!(value(&harness, "Brightness"), Some(85.0));
    let past = slider(&harness, "Brightness").rect().right() + 40.0;
    pointer(&mut harness, egui::pos2(past, start.y), None);
    assert_eq!(value(&harness, "Brightness"), Some(100.0), "held at the maximum");
    pointer(&mut harness, egui::pos2(past, start.y), Some(false));
    assert_eq!(harness.state().changes, 3);
}

#[test]
fn a_click_on_the_label_focuses_the_slider_and_leaves_its_value() {
    let mut harness = sliders(40.0, None);
    let (label, _, _) = words(&harness, "Brightness");
    harness.hover_at(label.center());
    for pressed in [true, false] {
        harness.event(Event::PointerButton {
            pos: label.center(),
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    harness.run();
    assert!(slider(&harness, "Brightness").is_focused());
    assert_eq!(value(&harness, "Brightness"), Some(40.0));
    harness.get_by_role_and_label(Role::Label, "Brightness");
}

#[test]
fn assistive_technology_can_set_increment_and_decrement_the_value() {
    let mut harness = sliders(40.0, None);
    slider(&harness, "Brightness").increment_accesskit();
    harness.run();
    assert_eq!(value(&harness, "Brightness"), Some(45.0));
    slider(&harness, "Brightness").decrement_accesskit();
    harness.run();
    slider(&harness, "Brightness").decrement_accesskit();
    harness.run();
    assert_eq!(value(&harness, "Brightness"), Some(35.0));
    slider(&harness, "Brightness").set_value_accesskit(72.0);
    harness.run();
    assert_eq!(value(&harness, "Brightness"), Some(70.0), "on the nearest step");
    assert_eq!(harness.state().changes, 4);
}

#[test]
fn a_value_outside_the_range_or_between_steps_shows_on_the_nearest_step() {
    let mut harness = sliders(43.0, None);
    assert_eq!(value(&harness, "Brightness"), Some(45.0));
    assert_eq!(harness.state().changes, 0, "showing it is no change");
    assert!((harness.state().brightness - 43.0).abs() < f64::EPSILON);
    focus(&mut harness, "Brightness");
    press(&mut harness, &[Key::ArrowRight]);
    assert_eq!(value(&harness, "Brightness"), Some(50.0), "it moves on from the step shown");
    let high = sliders(140.0, None);
    assert_eq!(value(&high, "Brightness"), Some(100.0));
}

#[test]
fn a_disabled_slider_is_reported_disabled_and_ignores_keys_and_the_pointer() {
    let mut harness = sliders(40.0, None);
    assert!(slider(&harness, "Volume").accesskit_node().is_disabled());
    assert_eq!(value(&harness, "Volume"), Some(70.0));
    let at = on_track(&harness, "Volume", 0.1);
    pointer(&mut harness, at, Some(true));
    pointer(&mut harness, at, Some(false));
    press(&mut harness, &[Key::Home]);
    assert!((harness.state().volume - 70.0).abs() < f64::EPSILON);
    assert!(!slider(&harness, "Volume").is_focused());
}

#[test]
fn the_label_row_has_the_label_at_the_start_and_the_value_in_tabular_figures_at_the_end() {
    let harness = sliders(40.0, None);
    let control = slider(&harness, "Brightness").rect();
    let p = palette(&harness);
    let (label, label_font, label_ink) = words(&harness, "Brightness");
    let (value, value_font, value_ink) = words(&harness, "40%");
    // The B's side bearing puts its ink a point in from the row's start.
    assert!((label.left() - control.left()).abs() <= 1.0, "the label starts the row");
    assert!((value.right() - control.right()).abs() < 1.0, "the value ends it");
    assert!(label.bottom() <= control.top(), "the row is above the track");
    assert_eq!(label_font.family, egui::FontFamily::Name("armature-emphasis".into()));
    assert!(
        matches!(&value_font.family, egui::FontFamily::Name(name) if name.as_ref() == "armature-tabular")
    );
    assert_eq!((label_ink, value_ink), (p.ink, p.ink));
    let (_, _, muted) = words(&harness, "Volume");
    let (_, _, muted_value) = words(&harness, "70%");
    assert_eq!((muted, muted_value), (p.muted, p.muted), "a disabled slider's row is muted");
}

#[test]
fn the_track_is_accent_to_the_thumb_s_centre_and_line_colour_after() {
    let harness = sliders(40.0, None);
    let p = palette(&harness);
    let control = slider(&harness, "Brightness").rect();
    assert!(
        control.height() >= foundations::TARGET_SIZE,
        "the control meets the target size"
    );
    let thumb = thumbs(&harness)[0];
    let expected = on_track(&harness, "Brightness", 0.4);
    assert!((thumb.center.x - expected.x).abs() < 0.01);
    assert!((thumb.center.y - control.center().y).abs() < 0.01);
    assert_eq!(thumb.fill, p.accent);
    assert_eq!(
        thumb.stroke,
        egui::Stroke::new(foundations::BORDER_WIDTH, p.paper),
        "paper ring"
    );
    let drawn = tracks(&harness);
    let (line, fill) = (&drawn[0], &drawn[1]);
    assert_eq!((line.fill, fill.fill), (p.line, p.accent));
    assert_eq!(line.rect.x_range(), control.x_range(), "the track spans the field");
    assert!((fill.rect.left() - control.left()).abs() < 0.01);
    assert!(
        (fill.rect.right() - thumb.center.x).abs() < 0.01,
        "the fill ends under the centre"
    );
}

#[test]
fn a_disabled_slider_has_a_muted_fill_and_thumb() {
    let harness = sliders(40.0, None);
    let p = palette(&harness);
    let thumb = thumbs(&harness)[2];
    assert_eq!(thumb.fill, p.muted);
    let fill = &tracks(&harness)[5];
    assert_eq!(fill.fill, p.muted);
}

#[test]
fn the_focus_ring_surrounds_the_thumb() {
    let mut harness = sliders(40.0, None);
    focus(&mut harness, "Brightness");
    let p = palette(&harness);
    let thumb = thumbs(&harness)[0];
    let ring = shapes(&harness).into_iter().find_map(|shape| match shape {
        Shape::Rect(rect) if rect.stroke.color == p.focus => Some(rect),
        _ => None,
    });
    let ring = ring.expect("a focus ring");
    let around =
        egui::Rect::from_center_size(thumb.center, egui::Vec2::splat(foundations::SPACE_4))
            .expand(foundations::FOCUS_OFFSET);
    assert_eq!(ring.rect, around);
    assert!((ring.stroke.width - foundations::FOCUS_WIDTH).abs() < f32::EPSILON);
}
