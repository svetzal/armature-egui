//! Armature's reorderable list, as its contract section "Reorderable list"
//! sets it.

#[path = "support/focus.rs"]
mod focus;
#[path = "support/keys.rs"]
mod keys;
mod support;

use armature_egui::foundations::{self, Theme};
use armature_egui::organisms::{ReorderableItem, ReorderableList, ReorderableListWords};
use egui::accesskit::{Live, Role, Toggled};
use egui::{Color32, Event, Key, Modifiers, PointerButton, Pos2, Rect};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use focus::focused_label;
use keys::{press, press_each};
use support::harness;

const QUEUES: [&str; 7] = [
    "Inbox",
    "Invoices",
    "Receipts",
    "Contracts",
    "Reports",
    "Drafts",
    "Archive",
];

/// The application: the order it keeps, which refuses any move that takes
/// Archive off the last place, and the moves it was sent.
struct Bench {
    queues: Vec<String>,
    sent: Vec<(String, usize)>,
}

impl Bench {
    fn new() -> Self {
        Self {
            queues: QUEUES.iter().map(|queue| (*queue).to_owned()).collect(),
            sent: Vec::new(),
        }
    }
}

fn bench() -> Harness<'static, Bench> {
    let mut harness = harness().build_ui_state(
        |ui, bench: &mut Bench| {
            let items: Vec<_> = bench
                .queues
                .iter()
                .map(|queue| ReorderableItem::new(queue.clone(), queue.as_str()))
                .collect();
            let output =
                ReorderableList::new("queues", "Queue order").show(ui, &items, |ui, item| {
                    ui.label(format!("{} queue", item.label));
                });
            ui.label("Note");
            if let Some(moved) = output.reordered {
                bench.sent.push((moved.key.clone(), moved.position));
                let mut order = bench.queues.clone();
                order.retain(|queue| *queue != moved.key);
                order.insert(moved.position - 1, moved.key);
                if order.last().map(String::as_str) == Some("Archive") {
                    bench.queues = order;
                }
            }
        },
        Bench::new(),
    );
    harness.run();
    harness
}

fn order(harness: &Harness<'_, Bench>) -> Vec<String> {
    harness.state().queues.clone()
}

fn button<'h>(harness: &'h Harness<'_, Bench>, label: &str) -> egui_kittest::Node<'h> {
    let name = format!("Move {label}");
    harness
        .query_all_by_role(Role::Button)
        .find(|node| node.accesskit_node().label().as_deref() == Some(name.as_str()))
        .expect("the move button is there")
}

fn pressed(harness: &Harness<'_, Bench>, label: &str) -> Option<Toggled> {
    button(harness, label).accesskit_node().toggled()
}

fn status(harness: &Harness<'_, Bench>) -> String {
    harness.get_by_role(Role::Status).accesskit_node().label().unwrap_or_default()
}

/// The labels of the rows, top to bottom, as drawn.
fn shown(harness: &Harness<'_, Bench>) -> Vec<String> {
    let mut rows: Vec<(f32, String)> = QUEUES
        .iter()
        .map(|queue| (button(harness, queue).rect().top(), (*queue).to_owned()))
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|(_, label)| label).collect()
}

fn pick_up(harness: &mut Harness<'_, Bench>, label: &str) {
    button(harness, label).focus();
    harness.run();
    press(harness, Key::Space);
}

fn expected(order: &[&str]) -> Vec<String> {
    order.iter().map(|queue| (*queue).to_owned()).collect()
}

#[test]
fn a_list_named_by_its_label_and_described_by_the_hint() {
    let harness = bench();
    let list = harness.get_by_role_and_label(Role::List, "Queue order");
    let hint = ReorderableListWords::ENGLISH.hint;
    assert_eq!(list.accesskit_node().description(), Some(hint.to_owned()));
    assert_eq!(harness.query_all_by_role(Role::ListItem).count(), 7);
    assert!(harness.query_by_label(hint).is_some(), "the hint is shown");
}

#[test]
fn each_move_button_is_a_toggle_named_move_and_its_label_described_by_the_hint() {
    let harness = bench();
    let invoices = button(&harness, "Invoices");
    assert_eq!(invoices.accesskit_node().toggled(), Some(Toggled::False));
    assert_eq!(
        invoices.accesskit_node().description(),
        Some(ReorderableListWords::ENGLISH.hint.to_owned())
    );
}

#[test]
fn the_status_is_polite_and_empty_at_first() {
    let harness = bench();
    let node = harness.get_by_role(Role::Status);
    assert_eq!(node.accesskit_node().live(), Live::Polite);
    assert_eq!(status(&harness), "");
}

#[test]
fn each_move_button_is_a_tab_stop_in_the_list_order() {
    let mut harness = bench();
    button(&harness, "Inbox").focus();
    harness.run();
    press(&mut harness, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Move Invoices"));
}

#[test]
fn space_picks_up_down_moves_space_drops_and_the_application_keeps_the_order() {
    let mut harness = bench();
    pick_up(&mut harness, "Invoices");
    assert_eq!(status(&harness), "Picked up Invoices. Position 2 of 7.");
    assert_eq!(pressed(&harness, "Invoices"), Some(Toggled::True));
    press(&mut harness, Key::ArrowDown);
    assert_eq!(status(&harness), "Moved Invoices to position 3 of 7.");
    assert_eq!(focused_label(&harness).as_deref(), Some("Move Invoices"), "the arrows reach it");
    assert_eq!(shown(&harness)[2], "Invoices");
    assert_eq!(harness.state().sent, Vec::new(), "nothing is sent before the drop");
    press(&mut harness, Key::Space);
    assert_eq!(status(&harness), "Dropped Invoices at position 3 of 7.");
    assert_eq!(harness.state().sent, [("Invoices".to_owned(), 3)]);
    assert_eq!(
        order(&harness),
        expected(&[
            "Inbox",
            "Receipts",
            "Invoices",
            "Contracts",
            "Reports",
            "Drafts",
            "Archive"
        ])
    );
    assert_eq!(pressed(&harness, "Invoices"), Some(Toggled::False));
    assert_eq!(focused_label(&harness).as_deref(), Some("Move Invoices"));
}

#[test]
fn enter_picks_up_and_drops_as_space_does() {
    let mut harness = bench();
    button(&harness, "Reports").focus();
    harness.run();
    press(&mut harness, Key::Enter);
    assert_eq!(pressed(&harness, "Reports"), Some(Toggled::True));
    press_each(&mut harness, &[Key::ArrowUp, Key::Enter]);
    assert_eq!(harness.state().sent, [("Reports".to_owned(), 4)]);
}

#[test]
fn home_and_end_move_to_the_top_and_the_bottom() {
    let mut harness = bench();
    pick_up(&mut harness, "Receipts");
    press(&mut harness, Key::Home);
    assert_eq!(status(&harness), "Moved Receipts to position 1 of 7.");
    press(&mut harness, Key::End);
    assert_eq!(status(&harness), "Moved Receipts to position 7 of 7.");
}

#[test]
fn at_the_top_or_the_bottom_an_item_stays_where_it_is() {
    let mut harness = bench();
    pick_up(&mut harness, "Inbox");
    press(&mut harness, Key::ArrowUp);
    assert_eq!(status(&harness), "Picked up Inbox. Position 1 of 7.");
    assert_eq!(shown(&harness)[0], "Inbox");
}

#[test]
fn escape_puts_the_item_back_and_the_focus_stays() {
    let mut harness = bench();
    pick_up(&mut harness, "Invoices");
    press_each(&mut harness, &[Key::ArrowDown, Key::ArrowDown, Key::Escape]);
    assert_eq!(status(&harness), "Cancelled. Invoices is back at position 2 of 7.");
    assert_eq!(shown(&harness), expected(&QUEUES));
    assert_eq!(pressed(&harness, "Invoices"), Some(Toggled::False));
    assert_eq!(focused_label(&harness).as_deref(), Some("Move Invoices"));
    assert_eq!(harness.state().sent, Vec::new());
}

#[test]
fn focus_leaving_the_move_button_cancels_the_move() {
    let mut harness = bench();
    pick_up(&mut harness, "Invoices");
    press_each(&mut harness, &[Key::ArrowDown, Key::Tab]);
    assert_eq!(status(&harness), "Cancelled. Invoices is back at position 2 of 7.");
    assert_eq!(shown(&harness), expected(&QUEUES));
    assert_eq!(harness.state().sent, Vec::new());
}

#[test]
fn a_drop_where_the_item_started_sends_nothing() {
    let mut harness = bench();
    pick_up(&mut harness, "Drafts");
    press_each(&mut harness, &[Key::ArrowUp, Key::ArrowDown, Key::Space]);
    assert_eq!(status(&harness), "Dropped Drafts at position 6 of 7.");
    assert_eq!(harness.state().sent, Vec::new());
}

#[test]
fn a_move_the_application_refuses_goes_back() {
    let mut harness = bench();
    pick_up(&mut harness, "Archive");
    press_each(&mut harness, &[Key::ArrowUp, Key::Space]);
    assert_eq!(harness.state().sent, [("Archive".to_owned(), 6)]);
    assert_eq!(shown(&harness), expected(&QUEUES));
}

#[test]
fn a_new_order_keeps_the_picked_item_picked_up_at_the_place_it_gives() {
    let mut harness = bench();
    pick_up(&mut harness, "Invoices");
    press(&mut harness, Key::ArrowDown);
    harness.state_mut().queues.insert(6, "Queue 1".to_owned());
    harness.run();
    assert_eq!(pressed(&harness, "Invoices"), Some(Toggled::True));
    assert_eq!(focused_label(&harness).as_deref(), Some("Move Invoices"));
    assert_eq!(shown(&harness)[1], "Invoices");
    press(&mut harness, Key::ArrowDown);
    assert_eq!(status(&harness), "Moved Invoices to position 3 of 8.");
    press(&mut harness, Key::Escape);
    assert_eq!(status(&harness), "Cancelled. Invoices is back at position 2 of 8.");
}

/// Move the pointer to `at`, then press or release the primary button there.
fn pointer(harness: &mut Harness<'_, Bench>, at: Pos2, pressed: Option<bool>) {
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

/// A quick click at `at`: the press and the release one frame apart, well
/// inside egui's longest click.
fn click(harness: &mut Harness<'_, Bench>, at: Pos2) {
    harness.hover_at(at);
    harness.run();
    for pressed in [true, false] {
        harness.event(Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        harness.step();
    }
    harness.run();
}

fn centre_of_row(harness: &Harness<'_, Bench>, label: &str) -> Pos2 {
    let button = button(harness, label).rect();
    harness
        .query_all_by_role(Role::ListItem)
        .map(|item| item.rect())
        .find(|row| row.contains(button.center()))
        .expect("the button is in a row")
        .center()
}

#[test]
fn a_drag_from_a_move_button_moves_the_item_to_the_place_under_the_pointer() {
    let mut harness = bench();
    let from = button(&harness, "Invoices").rect().center();
    let to = centre_of_row(&harness, "Reports");
    pointer(&mut harness, from, Some(true));
    pointer(&mut harness, from + egui::vec2(0.0, 10.0), None);
    assert!(status(&harness).contains("Invoices"));
    pointer(&mut harness, Pos2::new(from.x, to.y + 4.0), None);
    pointer(&mut harness, Pos2::new(from.x, to.y + 4.0), Some(false));
    assert_eq!(status(&harness), "Dropped Invoices at position 5 of 7.");
    assert_eq!(
        order(&harness),
        expected(&[
            "Inbox",
            "Receipts",
            "Contracts",
            "Reports",
            "Invoices",
            "Drafts",
            "Archive"
        ])
    );
    assert_eq!(pressed(&harness, "Invoices"), Some(Toggled::False));
}

#[test]
fn a_drag_that_does_not_start_on_a_move_button_moves_nothing() {
    let mut harness = bench();
    let from = harness.get_by_label("Invoices queue").rect().center();
    pointer(&mut harness, from, Some(true));
    pointer(&mut harness, from + egui::vec2(0.0, 120.0), None);
    pointer(&mut harness, from + egui::vec2(0.0, 120.0), Some(false));
    assert_eq!(order(&harness), expected(&QUEUES));
    assert_eq!(status(&harness), "");
}

#[test]
fn escape_during_a_drag_puts_the_item_back() {
    let mut harness = bench();
    let from = button(&harness, "Invoices").rect().center();
    pointer(&mut harness, from, Some(true));
    pointer(&mut harness, from + egui::vec2(0.0, 130.0), None);
    press(&mut harness, Key::Escape);
    assert_eq!(status(&harness), "Cancelled. Invoices is back at position 2 of 7.");
    pointer(&mut harness, from + egui::vec2(0.0, 140.0), None);
    pointer(&mut harness, from + egui::vec2(0.0, 140.0), Some(false));
    assert_eq!(order(&harness), expected(&QUEUES));
    assert_eq!(shown(&harness), expected(&QUEUES));
    assert_eq!(harness.state().sent, Vec::new());
}

#[test]
fn a_press_anywhere_but_the_move_button_puts_a_picked_item_back() {
    let mut harness = bench();
    pick_up(&mut harness, "Invoices");
    press(&mut harness, Key::ArrowDown);
    let note = harness.get_by_label("Note").rect().center();
    click(&mut harness, note);
    assert_eq!(status(&harness), "Cancelled. Invoices is back at position 2 of 7.");
    assert_eq!(shown(&harness), expected(&QUEUES));
    assert_eq!(pressed(&harness, "Invoices"), Some(Toggled::False));
}

#[test]
fn a_click_with_no_drag_picks_up_and_a_second_click_drops() {
    let mut harness = bench();
    let at = button(&harness, "Contracts").rect().center();
    click(&mut harness, at);
    assert_eq!(pressed(&harness, "Contracts"), Some(Toggled::True));
    assert_eq!(focused_label(&harness).as_deref(), Some("Move Contracts"));
    press(&mut harness, Key::ArrowUp);
    let at = button(&harness, "Contracts").rect().center();
    click(&mut harness, at);
    assert_eq!(harness.state().sent, [("Contracts".to_owned(), 3)]);
}

#[test]
fn a_click_on_another_move_button_puts_the_first_back_and_picks_up_the_other() {
    let mut harness = bench();
    pick_up(&mut harness, "Invoices");
    press(&mut harness, Key::ArrowDown);
    let at = button(&harness, "Drafts").rect().center();
    click(&mut harness, at);
    assert_eq!(pressed(&harness, "Invoices"), Some(Toggled::False));
    assert_eq!(pressed(&harness, "Drafts"), Some(Toggled::True));
    assert_eq!(status(&harness), "Picked up Drafts. Position 6 of 7.");
    assert_eq!(shown(&harness), expected(&QUEUES));
}

/// The fill and border of the row whose rect is `row`.
fn surface(harness: &Harness<'_, Bench>, row: Rect) -> (Color32, Color32) {
    let mut found = None;
    for clipped in &harness.output().shapes {
        let mut visit = |shape: &egui::Shape| {
            if let egui::Shape::Rect(rect) = shape
                && rect.rect == row
                && rect.fill != Color32::TRANSPARENT
            {
                found = Some((rect.fill, rect.stroke.color));
            }
        };
        match &clipped.shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(&mut visit),
            shape => visit(shape),
        }
    }
    found.expect("the row's surface is drawn")
}

#[test]
fn rows_are_paper_in_a_line_border_and_the_picked_row_is_selected_in_the_selected_cue() {
    let mut harness = bench();
    let p = Theme::default().palette(harness.ctx.theme());
    let row = |harness: &Harness<'_, Bench>, label: &str| {
        let button = button(harness, label).rect();
        harness
            .query_all_by_role(Role::ListItem)
            .map(|item| item.rect())
            .find(|row| row.contains(button.center()))
            .expect("the button is in a row")
    };
    let inbox = row(&harness, "Inbox");
    assert_eq!(surface(&harness, inbox), (p.paper, p.line));
    pick_up(&mut harness, "Inbox");
    assert_eq!(surface(&harness, inbox), (p.selected, p.selected_cue));
}

#[test]
fn rows_stand_one_per_row_space_2_apart_with_the_move_button_at_the_start() {
    let harness = bench();
    let rows: Vec<Rect> =
        harness.query_all_by_role(Role::ListItem).map(|item| item.rect()).collect();
    let gap = rows[1].top() - rows[0].bottom();
    assert!((gap - foundations::SPACE_2).abs() < 0.5, "gap {gap}");
    let first = button(&harness, "Inbox").rect();
    let inset = foundations::BORDER_WIDTH + foundations::SPACE_2;
    assert!((first.left() - rows[0].left() - inset).abs() < 0.5);
    assert!((first.center().y - rows[0].center().y).abs() < 0.5, "centred");
}

#[test]
fn the_words_are_parameters() {
    let words = ReorderableListWords {
        move_button: "Déplacer {label}",
        picked: "{label} pris, {position} sur {count}.",
        ..ReorderableListWords::ENGLISH
    };
    let mut harness = harness().build_ui(|ui| {
        let items = [
            ReorderableItem::new(1, "Boîte"),
            ReorderableItem::new(2, "Factures"),
        ];
        let _ = ReorderableList::new("files", "Ordre")
            .words(words)
            .show(ui, &items, |ui, item| {
                ui.label(item.label);
            });
    });
    harness.run();
    harness.get_by_role_and_label(Role::Button, "Déplacer Factures").focus();
    harness.run();
    press(&mut harness, Key::Space);
    let said = harness.get_by_role(Role::Status).accesskit_node().label();
    assert_eq!(said.as_deref(), Some("Factures pris, 2 sur 2."));
}
