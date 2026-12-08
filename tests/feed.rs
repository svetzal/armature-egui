//! Armature's feed, as its contract section "Feed" sets it: the APG Feed.

mod support;

use armature_egui::atoms::{self, ButtonVariant, Paragraph};
use armature_egui::foundations::{self, Palette};
use armature_egui::organisms::{Feed, FeedArticle, FeedEnd};
use egui::accesskit::Role;
use egui::epaint::Shape;
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

/// The application: entries `first` to `last` of `latest`, less the
/// dismissed ones, the end it is loading at, and what the feed asked for.
struct Bench {
    first: u32,
    last: u32,
    latest: u32,
    loading: Option<FeedEnd>,
    dismissed: Vec<u32>,
    asked: Vec<FeedEnd>,
    /// The entry that holds a text input, a select and a multiple select,
    /// if any.
    input: Option<u32>,
    text: String,
    chosen: usize,
    kinds: [bool; 3],
    palette: Option<Palette>,
}

impl Bench {
    fn entries(&self) -> Vec<u32> {
        (self.first..=self.last).filter(|n| !self.dismissed.contains(n)).collect()
    }

    /// The articles that were loading arrive: four more at that end.
    fn arrive(&mut self) {
        match self.loading.take() {
            Some(FeedEnd::Before) => self.first = self.first.saturating_sub(4).max(1),
            Some(FeedEnd::After) => self.last = (self.last + 4).min(self.latest),
            None => {}
        }
    }
}

const KINDS: [&str; 3] = ["Alder", "Birch", "Cedar"];

/// "Before", the feed "Activity" in a scroll area `height` tall, then
/// "After".
fn bench(first: u32, last: u32, latest: u32, height: f32) -> Harness<'static, Bench> {
    // A scroll area takes a few frames to settle on its content's size.
    let mut harness =
        harness().with_size(egui::vec2(600.0, 800.0)).with_max_steps(8).build_ui_state(
            move |ui, bench: &mut Bench| {
                bench.palette = Some(foundations::palette(ui));
                atoms::button(ui, "Before", ButtonVariant::Secondary);
                let entries = bench.entries();
                let labels: Vec<String> = entries.iter().map(|n| format!("Entry {n}")).collect();
                let words: Vec<String> =
                    entries.iter().map(|n| format!("Someone did thing {n}.")).collect();
                let articles: Vec<_> = entries
                    .iter()
                    .enumerate()
                    .map(|(at, n)| FeedArticle {
                        key: *n,
                        label: &labels[at],
                        description: &words[at],
                    })
                    .collect();
                let mut dismissed = None;
                let feed = Feed::new("activity", "Activity")
                    .more(bench.first > 1, bench.last < bench.latest)
                    .loading(bench.loading);
                let input = bench.input;
                let text = &mut bench.text;
                let chosen = &mut bench.chosen;
                let kinds = &mut bench.kinds;
                let shown = egui::ScrollArea::vertical()
                    .max_height(height)
                    .show(ui, |ui| {
                        feed.show(ui, &articles, |ui, at| {
                            ui.add(Paragraph::new(&words[at]));
                            if input == Some(entries[at]) {
                                let reply = ui.label("Reply");
                                ui.text_edit_singleline(text).labelled_by(reply.id);
                                let picked = atoms::Select::new("sort", &KINDS, *chosen)
                                    .accessible_name("Sort")
                                    .show(ui)
                                    .inner;
                                *chosen = picked.unwrap_or(*chosen);
                                ui.add(
                                    atoms::MultiSelect::new("kinds", &KINDS, kinds)
                                        .accessible_name("Kinds"),
                                );
                            }
                            if atoms::button(ui, "Dismiss", ButtonVariant::Secondary).clicked() {
                                dismissed = Some(entries[at]);
                            }
                        })
                    })
                    .inner;
                if let Some(end) = shown.load {
                    bench.asked.push(end);
                    bench.loading = Some(end);
                }
                if let Some(n) = dismissed {
                    bench.dismissed.push(n);
                }
                atoms::button(ui, "After", ButtonVariant::Secondary);
            },
            Bench {
                first,
                last,
                latest,
                loading: None,
                dismissed: Vec::new(),
                asked: Vec::new(),
                input: None,
                text: String::new(),
                chosen: 0,
                kinds: [false; 3],
                palette: None,
            },
        );
    harness.run();
    harness
}

fn article<'h>(harness: &'h Harness<'_, Bench>, n: u32) -> egui_kittest::Node<'h> {
    harness
        .get_all_by_role(Role::Article)
        .find(|node| node.accesskit_node().label().as_deref() == Some(&format!("Entry {n}")))
        .unwrap_or_else(|| panic!("entry {n} is shown"))
}

fn focused_article(harness: &Harness<'_, Bench>) -> Option<String> {
    harness
        .get_all_by_role(Role::Article)
        .find(egui_kittest::Node::is_focused)
        .and_then(|node| node.accesskit_node().label())
}

fn press(harness: &mut Harness<'_, Bench>, keys: &[Key]) {
    for key in keys {
        harness.key_press(*key);
        harness.run();
    }
}

/// Turns the mouse wheel over the feed by `delta` points: a negative delta
/// moves the articles up.
fn wheel(harness: &mut Harness<'_, Bench>, delta: f32) {
    let over = harness.get_by_label("Before").rect().bottom() + 50.0;
    harness.hover_at(egui::pos2(100.0, over));
    harness.run();
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, delta),
        modifiers: Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
    });
    harness.run();
}

fn focus(harness: &mut Harness<'_, Bench>, n: u32) {
    article(harness, n).focus();
    harness.run();
    assert_eq!(focused_article(harness).as_deref(), Some(format!("Entry {n}").as_str()));
}

#[test]
fn the_feed_is_named_and_each_article_labelled_described_and_placed() {
    let harness = bench(1, 3, 3, 600.0);
    let feed = harness.get_by_role(Role::Feed);
    assert_eq!(feed.accesskit_node().label().as_deref(), Some("Activity"));
    assert!(!feed.accesskit_node().is_busy());
    let second = article(&harness, 2).accesskit_node();
    assert_eq!(second.description().as_deref(), Some("Someone did thing 2."));
    assert_eq!(second.position_in_set(), Some(1), "AccessKit counts from zero");
    assert_eq!(second.size_of_set(), Some(3), "the size while there is no more");
}

#[test]
fn the_size_is_unknown_while_more_can_load() {
    let harness = bench(2, 4, 4, 600.0);
    assert_eq!(article(&harness, 2).accesskit_node().size_of_set(), None);
}

#[test]
fn each_article_is_a_tab_stop_followed_by_its_controls() {
    let mut harness = bench(1, 2, 2, 600.0);
    harness.get_by_label("Before").focus();
    harness.run();
    press(&mut harness, &[Key::Tab]);
    assert_eq!(focused_article(&harness).as_deref(), Some("Entry 1"));
    press(&mut harness, &[Key::Tab]);
    assert!(harness.get_all_by_label("Dismiss").next().expect("a button").is_focused());
    press(&mut harness, &[Key::Tab]);
    assert_eq!(focused_article(&harness).as_deref(), Some("Entry 2"));
}

#[test]
fn page_down_and_page_up_move_between_articles_from_an_article_or_inside_one() {
    let mut harness = bench(1, 3, 3, 600.0);
    focus(&mut harness, 1);
    press(&mut harness, &[Key::PageDown]);
    assert_eq!(focused_article(&harness).as_deref(), Some("Entry 2"));
    press(&mut harness, &[Key::Tab]);
    assert!(focused_article(&harness).is_none(), "on entry 2's Dismiss");
    press(&mut harness, &[Key::PageDown]);
    assert_eq!(focused_article(&harness).as_deref(), Some("Entry 3"));
    press(&mut harness, &[Key::PageUp, Key::PageUp]);
    assert_eq!(focused_article(&harness).as_deref(), Some("Entry 1"));
}

#[test]
fn past_the_ends_without_more_the_page_keys_do_nothing() {
    let mut harness = bench(1, 3, 3, 600.0);
    focus(&mut harness, 3);
    press(&mut harness, &[Key::PageDown]);
    assert_eq!(focused_article(&harness).as_deref(), Some("Entry 3"));
    focus(&mut harness, 1);
    press(&mut harness, &[Key::PageUp]);
    assert_eq!(focused_article(&harness).as_deref(), Some("Entry 1"));
    assert!(harness.state().asked.is_empty(), "nothing more at either end");
}

#[test]
fn page_down_past_the_last_asks_for_more_and_moves_on_when_it_arrives() {
    let mut harness = bench(1, 3, 10, 600.0);
    focus(&mut harness, 2);
    harness.state_mut().asked.clear();
    press(&mut harness, &[Key::PageDown]);
    assert_eq!(harness.state().asked, [FeedEnd::After], "reaching the last asks");
    harness.state_mut().arrive();
    harness.run();
    harness.state_mut().asked.clear();
    focus(&mut harness, 7);
    let asked = harness.state().asked.clone();
    assert_eq!(asked, [FeedEnd::After]);
    press(&mut harness, &[Key::PageDown]);
    assert_eq!(focused_article(&harness).as_deref(), Some("Entry 7"), "focus waits");
    assert!(harness.get_by_role(Role::Feed).accesskit_node().is_busy());
    assert!(harness.query_by_label("Loading").is_some(), "a spinner at the end");
    harness.state_mut().arrive();
    harness.run();
    assert_eq!(focused_article(&harness).as_deref(), Some("Entry 8"));
    assert!(!harness.get_by_role(Role::Feed).accesskit_node().is_busy());
}

#[test]
fn page_up_past_the_first_asks_for_more_before() {
    let mut harness = bench(5, 7, 7, 600.0);
    focus(&mut harness, 5);
    assert_eq!(harness.state().asked, [FeedEnd::Before], "the focus reaching the first asks");
    harness.state_mut().arrive();
    harness.run();
    focus(&mut harness, 1);
    press(&mut harness, &[Key::PageUp]);
    assert_eq!(focused_article(&harness).as_deref(), Some("Entry 1"), "no more before 1");
}

#[test]
fn the_feed_asks_once_while_it_is_busy() {
    let mut harness = bench(1, 3, 10, 600.0);
    focus(&mut harness, 3);
    let asked = harness.state().asked.len();
    press(&mut harness, &[Key::PageDown, Key::PageDown]);
    assert_eq!(harness.state().asked.len(), asked, "already loading after");
}

#[test]
fn ctrl_end_and_ctrl_home_leave_the_feed() {
    let mut harness = bench(1, 3, 3, 600.0);
    focus(&mut harness, 2);
    harness.key_press_modifiers(Modifiers::CTRL, Key::End);
    harness.run();
    assert!(harness.get_by_label("After").is_focused());
    focus(&mut harness, 2);
    press(&mut harness, &[Key::Tab]);
    harness.key_press_modifiers(Modifiers::CTRL, Key::Home);
    harness.run();
    assert!(harness.get_by_label("Before").is_focused(), "from a control in an article too");
}

/// Whether the control named `name` with `role` holds the focus. A list
/// box reports it on its active option.
fn holds_focus(harness: &Harness<'_, Bench>, role: Role, name: &str) -> bool {
    if role == Role::ListBox {
        harness.query_all_by_role(Role::ListBoxOption).any(|option| option.is_focused())
    } else {
        harness.get_by_role_and_label(role, name).is_focused()
    }
}

#[test]
fn a_text_input_a_select_and_a_multiple_select_in_an_article_keep_the_feed_keys() {
    let mut harness = bench(1, 3, 3, 600.0);
    harness.state_mut().input = Some(2);
    harness.run();
    harness.get_by_role_and_label(Role::TextInput, "Reply").focus();
    harness.run();
    // Each control in turn, by Tab from the one before.
    for (role, name) in [
        (Role::TextInput, "Reply"),
        (Role::ComboBox, "Sort"),
        (Role::ListBox, "Kinds"),
    ] {
        if role != Role::TextInput {
            press(&mut harness, &[Key::Tab]);
        }
        assert!(holds_focus(&harness, role, name), "{name} has the focus");
        press(&mut harness, &[Key::PageDown, Key::PageUp]);
        for key in [Key::End, Key::Home] {
            harness.key_press_modifiers(Modifiers::CTRL, key);
            harness.run();
        }
        assert!(holds_focus(&harness, role, name), "{name} keeps the focus");
    }
}

#[test]
fn a_scroll_that_brings_an_end_into_view_asks_and_one_already_in_view_does_not() {
    let mut harness = bench(1, 12, 20, 200.0);
    assert!(harness.state().asked.is_empty(), "the first entry is in view when it opens");
    wheel(&mut harness, -5000.0);
    assert_eq!(harness.state().asked, [FeedEnd::After], "the last came into view");
    harness.state_mut().loading = None;
    wheel(&mut harness, -40.0);
    assert_eq!(harness.state().asked, [FeedEnd::After], "it was already in view");
}

#[test]
fn articles_added_before_keep_the_articles_in_view_where_they_are() {
    let mut harness = bench(9, 20, 20, 200.0);
    wheel(&mut harness, -150.0);
    let top = article(&harness, 12).rect().top();
    harness.state_mut().first = 5;
    harness.state_mut().loading = None;
    harness.run();
    let after = article(&harness, 12).rect().top();
    assert!((after - top).abs() < 0.5, "entry 12 stays at {top}, not {after}");
}

#[test]
fn a_feed_at_its_end_stays_there_as_articles_arrive_after_the_last() {
    let mut harness = bench(1, 12, 20, 200.0);
    wheel(&mut harness, -5000.0);
    let view = harness.get_by_label("After").rect().top();
    assert!(article(&harness, 12).rect().bottom() <= view, "scrolled to the end");
    harness.state_mut().last = 14;
    harness.state_mut().loading = None;
    harness.run();
    let last = article(&harness, 14).rect();
    assert!(last.bottom() <= view + 0.5, "the new last entry is in view");
}

#[test]
fn when_the_focused_article_leaves_the_focus_moves_to_the_next_else_the_previous() {
    let mut harness = bench(1, 3, 3, 600.0);
    focus(&mut harness, 2);
    harness.state_mut().dismissed.push(2);
    harness.run();
    assert_eq!(focused_article(&harness).as_deref(), Some("Entry 3"));
    harness.state_mut().dismissed.push(3);
    harness.run();
    assert_eq!(focused_article(&harness).as_deref(), Some("Entry 1"));
}

#[test]
fn dismissing_from_inside_an_article_moves_the_focus_to_the_next() {
    let mut harness = bench(1, 3, 3, 600.0);
    focus(&mut harness, 1);
    press(&mut harness, &[Key::Tab, Key::Enter]);
    assert_eq!(focused_article(&harness).as_deref(), Some("Entry 2"));
}

#[test]
fn a_feed_with_no_articles_and_no_more_says_no_items() {
    let harness = bench(1, 0, 0, 600.0);
    assert!(harness.query_by_label("No items").is_some());
    let more = bench(5, 4, 9, 600.0);
    assert!(more.query_by_label("No items").is_none(), "more can still load");
}

#[test]
fn lines_divide_the_articles_and_the_focus_ring_is_inside_the_article() {
    let mut harness = bench(1, 3, 3, 600.0);
    focus(&mut harness, 2);
    let p = harness.state().palette.expect("drawn");
    let second = article(&harness, 2).rect();
    let shapes: Vec<Shape> =
        harness.output().shapes.iter().map(|clipped| clipped.shape.clone()).collect();
    let ring = shapes.iter().find_map(|shape| match shape {
        Shape::Rect(rect) if rect.stroke.color == p.focus => Some(rect.clone()),
        _ => None,
    });
    let ring = ring.expect("a focus ring");
    assert_eq!(ring.rect, second);
    assert_eq!(ring.stroke_kind, egui::StrokeKind::Inside);
    let lines = shapes
        .iter()
        .filter(
            |shape| matches!(shape, Shape::LineSegment { stroke, .. } if stroke.color == p.line),
        )
        .count();
    assert_eq!(lines, 2, "between three articles");
}

#[test]
fn a_feed_that_opens_or_grows_with_an_end_in_view_asks_for_nothing() {
    let mut harness = bench(5, 7, 10, 600.0);
    assert!(harness.state().asked.is_empty(), "both ends are in view when it opens");
    harness.state_mut().last = 8;
    harness.run();
    assert!(harness.state().asked.is_empty(), "an article arriving is not a scroll");
}

#[test]
fn the_loading_row_is_one_line_with_space_3_around_it_and_the_articles_follow_flush() {
    let mut harness = bench(5, 7, 10, 600.0);
    harness.state_mut().loading = Some(FeedEnd::Before);
    harness.step();
    let spinner = harness.get_by_label("Loading").rect();
    let feed = harness.get_by_role(Role::Feed).rect();
    let line = foundations::TEXT_BASE * foundations::LINE_HEIGHT;
    assert_eq!(spinner.height(), line);
    assert_eq!(feed.top() - spinner.top(), line + foundations::SPACE_3);
}
