//! Armature's split with a separator, as its contract section "Split with a
//! separator" sets it: the APG Window Splitter between a split's panes.

mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::foundations::{self, Theme};
use armature_egui::layouts::ResizableSplit;
use egui::epaint::Shape;
use egui::{Event, Key, Modifiers, PointerButton, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

/// The application: the value it keeps, and the values the split reported.
struct Bench {
    value: u8,
    reports: Vec<u8>,
}

/// The split's width in an 800-wide window, inside egui's margin.
const WIDTH: f32 = 784.0;

/// "Before", the split ("First pane" and "Second pane", each with words
/// above), then "After", in a window `width` wide.
fn bench(width: f32, value: u8) -> Harness<'static, Bench> {
    let mut harness = harness().with_size(egui::vec2(width, 400.0)).build_ui_state(
        |ui, bench: &mut Bench| {
            atoms::button(ui, "Before", ButtonVariant::Secondary);
            let shown = ResizableSplit::new("list", "Resize the list", bench.value).show(
                ui,
                |ui| {
                    ui.label("List");
                    atoms::button(ui, "First pane", ButtonVariant::Secondary)
                },
                |ui| {
                    ui.label("Details");
                    atoms::button(ui, "Second pane", ButtonVariant::Secondary)
                },
            );
            if let Some(settled) = shown.settled {
                bench.value = settled;
                bench.reports.push(settled);
            }
            atoms::button(ui, "After", ButtonVariant::Secondary);
        },
        Bench {
            value,
            reports: Vec::new(),
        },
    );
    harness.run();
    harness
}

fn separator<'h>(harness: &'h Harness<'_, Bench>) -> egui_kittest::Node<'h> {
    harness.get_by_role(Role::Splitter)
}

fn value(harness: &Harness<'_, Bench>) -> Option<f64> {
    separator(harness).accesskit_node().numeric_value()
}

fn press(harness: &mut Harness<'_, Bench>, keys: &[Key]) {
    for key in keys {
        harness.key_press(*key);
        harness.run();
    }
}

fn focus_separator(harness: &mut Harness<'_, Bench>) {
    harness.get_by_label("First pane").focus();
    harness.run();
    press(harness, &[Key::Tab]);
    assert!(separator(harness).is_focused());
}

fn pointer(harness: &mut Harness<'_, Bench>, at: egui::Pos2, pressed: Option<bool>) {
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

/// The split's left edge, where its first pane starts.
fn left(harness: &Harness<'_, Bench>) -> f32 {
    harness.get_by_label("List").rect().left()
}

#[test]
fn the_separator_is_a_named_vertical_splitter_with_its_value_and_bounds() {
    let harness = bench(800.0, 40);
    let node = separator(&harness).accesskit_node();
    assert_eq!(node.label().as_deref(), Some("Resize the list"));
    assert_eq!(node.orientation(), Some(egui::accesskit::Orientation::Vertical));
    assert_eq!(node.numeric_value(), Some(40.0));
    assert_eq!(node.min_numeric_value(), Some(20.0));
    assert_eq!(node.max_numeric_value(), Some(80.0));
    let controlled: Vec<_> = node.data().controls().to_vec();
    assert_eq!(controlled.len(), 1);
    let list = harness.get_by_label("List").accesskit_node();
    let pane = list.parent().map(|pane| pane.locate().0);
    assert_eq!(pane, Some(controlled[0]), "the primary pane");
}

#[test]
fn the_bounds_and_step_are_the_application_s() {
    let harness = harness().build_ui(|ui| {
        let _ = ResizableSplit::new("list", "Resize", 95).bounds(10, 90).step(10).show(
            ui,
            |ui| ui.label("A"),
            |ui| ui.label("B"),
        );
    });
    let node = harness.get_by_role(Role::Splitter).accesskit_node();
    assert_eq!(node.numeric_value(), Some(90.0), "a value past the bounds is held at them");
    assert_eq!(node.min_numeric_value(), Some(10.0));
    assert_eq!(node.max_numeric_value(), Some(90.0));
    assert_eq!(node.data().numeric_value_step(), Some(10.0));
}

#[test]
fn the_separator_is_one_tab_stop_between_the_panes() {
    let mut harness = bench(800.0, 50);
    harness.get_by_label("Before").focus();
    harness.run();
    press(&mut harness, &[Key::Tab]);
    assert!(harness.get_by_label("First pane").is_focused());
    press(&mut harness, &[Key::Tab]);
    assert!(separator(&harness).is_focused());
    press(&mut harness, &[Key::Tab]);
    assert!(harness.get_by_label("Second pane").is_focused());
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    harness.run();
    assert!(separator(&harness).is_focused());
}

#[test]
fn left_and_right_step_and_stop_at_the_bounds_reporting_each_move() {
    let mut harness = bench(800.0, 50);
    focus_separator(&mut harness);
    press(&mut harness, &[Key::ArrowLeft]);
    assert_eq!(value(&harness), Some(45.0));
    press(&mut harness, &[Key::ArrowRight, Key::ArrowRight]);
    assert_eq!(value(&harness), Some(55.0));
    for _ in 0..6 {
        press(&mut harness, &[Key::ArrowRight]);
    }
    assert_eq!(value(&harness), Some(80.0), "stops at the maximum");
    assert!(separator(&harness).is_focused(), "the arrows keep the focus");
    assert_eq!(
        harness.state().reports,
        [45, 50, 55, 60, 65, 70, 75, 80],
        "no report at the end"
    );
}

#[test]
fn home_and_end_go_to_the_bounds() {
    let mut harness = bench(800.0, 50);
    focus_separator(&mut harness);
    press(&mut harness, &[Key::Home]);
    assert_eq!(value(&harness), Some(20.0));
    press(&mut harness, &[Key::End]);
    assert_eq!(value(&harness), Some(80.0));
    assert_eq!(harness.state().reports, [20, 80]);
}

#[test]
fn no_other_key_moves_it() {
    let mut harness = bench(800.0, 50);
    focus_separator(&mut harness);
    press(
        &mut harness,
        &[
            Key::ArrowUp,
            Key::ArrowDown,
            Key::PageUp,
            Key::PageDown,
            Key::Enter,
        ],
    );
    harness.key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
    harness.run();
    assert_eq!(value(&harness), Some(50.0));
    assert_eq!(harness.state().reports, [] as [u8; 0]);
    assert!(separator(&harness).is_focused());
}

#[test]
fn the_primary_pane_takes_its_share_and_the_line_sits_in_the_gap() {
    let harness = bench(800.0, 40);
    let start = left(&harness);
    let first = harness.get_by_label("List").rect();
    let second = harness.get_by_label("Details").rect();
    let line = WIDTH * 0.4;
    assert!((second.left() - start - (line + foundations::SPACE_2)).abs() < 0.5);
    let first_pane = harness.get_by_label("First pane").rect();
    assert!(first_pane.right() <= start + line - foundations::SPACE_2 + 0.5);
    assert!((first.top() - second.top()).abs() < 0.5);
    let hit = separator(&harness).rect();
    assert!((hit.center().x - start - line).abs() < 0.5);
    assert!((hit.width() - foundations::TARGET_SIZE).abs() < 0.5);
    let p = Theme::default().palette(harness.ctx.theme());
    let (x, stroke) = vline(&harness).expect("the separator's line");
    assert!((x - start - line).abs() < 0.5);
    assert_eq!(stroke, egui::Stroke::new(foundations::BORDER_WIDTH, p.line));
}

/// The x and stroke of the vertical line the last frame drew.
fn vline(harness: &Harness<'_, Bench>) -> Option<(f32, egui::Stroke)> {
    harness.output().shapes.iter().find_map(|clipped| match &clipped.shape {
        Shape::LineSegment { points, stroke } if (points[0].x - points[1].x).abs() < 0.01 => {
            Some((points[0].x, egui::Stroke::new(stroke.width, stroke.color)))
        }
        _ => None,
    })
}

#[test]
fn hovering_shows_the_accent_cue_and_the_focus_ring_surrounds_the_hit_area() {
    let mut harness = bench(800.0, 50);
    let p = Theme::default().palette(harness.ctx.theme());
    let hit = separator(&harness).rect();
    pointer(&mut harness, hit.center(), None);
    let (_, stroke) = vline(&harness).expect("the separator's line");
    assert_eq!(stroke, egui::Stroke::new(foundations::CUE_WIDTH, p.accent));
    pointer(&mut harness, egui::pos2(5.0, 390.0), None);
    focus_separator(&mut harness);
    let ring = harness.output().shapes.iter().find_map(|clipped| match &clipped.shape {
        Shape::Rect(rect) if rect.stroke.color == p.focus => Some(rect.clone()),
        _ => None,
    });
    let ring = ring.expect("a focus ring");
    assert_eq!(ring.rect, separator(&harness).rect());
    assert_eq!(ring.stroke_kind, egui::StrokeKind::Outside);
}

#[test]
fn a_drag_follows_the_pointer_and_reports_only_the_settled_whole_percent() {
    let mut harness = bench(800.0, 50);
    harness.get_by_label("Before").focus();
    harness.run();
    let start = left(&harness);
    let hit = separator(&harness).rect();
    pointer(&mut harness, hit.center(), Some(true));
    let to = egui::pos2(start + WIDTH * 0.333, hit.center().y);
    pointer(&mut harness, egui::pos2(start + WIDTH * 0.42, to.y), None);
    pointer(&mut harness, to, None);
    harness.run();
    let details = harness.get_by_label("Details").rect().left() - start;
    assert!(
        (details - (WIDTH * 0.333 + foundations::SPACE_2)).abs() < 0.5,
        "follows the pointer between whole percents: {details}"
    );
    assert_eq!(value(&harness), Some(33.0), "the value is a whole percent throughout");
    assert_eq!(harness.state().reports, [] as [u8; 0], "nothing during the drag");
    pointer(&mut harness, to, Some(false));
    harness.run();
    assert_eq!(harness.state().reports, [33]);
    assert_eq!(harness.state().value, 33);
    let details = harness.get_by_label("Details").rect().left() - start;
    assert!((details - (WIDTH * 0.33 + foundations::SPACE_2)).abs() < 0.5, "settled");
    assert!(harness.get_by_label("Before").is_focused(), "a drag does not move the focus");
}

#[test]
fn a_drag_is_held_between_the_bounds() {
    let mut harness = bench(800.0, 50);
    let hit = separator(&harness).rect();
    pointer(&mut harness, hit.center(), Some(true));
    pointer(&mut harness, egui::pos2(20.0, hit.center().y), None);
    pointer(&mut harness, egui::pos2(19.0, hit.center().y), Some(false));
    assert_eq!(harness.state().reports, [20]);
}

#[test]
fn a_press_without_a_drag_leaves_the_focus_and_the_value() {
    let mut harness = bench(800.0, 50);
    harness.get_by_label("Before").focus();
    harness.run();
    let hit = separator(&harness).rect();
    let off_the_line = hit.center() + egui::vec2(8.0, 0.0);
    pointer(&mut harness, off_the_line, Some(true));
    pointer(&mut harness, off_the_line, Some(false));
    assert!(harness.get_by_label("Before").is_focused());
    assert_eq!(value(&harness), Some(50.0), "the separator moves only with the pointer");
    assert_eq!(harness.state().reports, [] as [u8; 0]);
}

#[test]
fn a_redraw_keeps_the_position_and_the_focus() {
    let mut harness = bench(800.0, 50);
    focus_separator(&mut harness);
    press(&mut harness, &[Key::ArrowLeft]);
    harness.run();
    harness.run();
    assert_eq!(value(&harness), Some(45.0));
    assert!(separator(&harness).is_focused());
}

#[test]
fn a_narrow_split_stacks_its_panes_and_hides_the_separator() {
    let narrow = 2.0 * foundations::LAYOUT_MIN_WIDTH + foundations::SPACE_4;
    let mut harness = bench(narrow - 1.0 + 16.0, 30);
    assert!(harness.query_by_role(Role::Splitter).is_none());
    let first = harness.get_by_label("First pane").rect();
    let details = harness.get_by_label("Details").rect();
    assert!((details.top() - first.bottom() - foundations::SPACE_4).abs() < 0.5);
    assert!((details.left() - left(&harness)).abs() < 0.5, "primary first, then secondary");
    harness.get_by_label("First pane").focus();
    harness.run();
    press(&mut harness, &[Key::Tab]);
    assert!(harness.get_by_label("Second pane").is_focused(), "no Tab stop between");
    let wide = bench(narrow + 16.0, 30);
    assert!(
        wide.query_by_role(Role::Splitter).is_some(),
        "as wide as two regions and the gap"
    );
}

#[test]
fn a_focused_control_in_a_pane_keeps_the_focus_as_the_separator_moves() {
    let mut harness = bench(800.0, 50);
    harness.get_by_label("Second pane").focus();
    harness.run();
    harness.state_mut().value = 25;
    harness.run();
    harness.run();
    assert!(harness.get_by_label("Second pane").is_focused());
}
