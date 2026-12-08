//! Armature's breadcrumb, as its contract section "Breadcrumb" sets it.

mod support;

use armature_egui::foundations::{self, Theme};
use armature_egui::molecules::Breadcrumb;
use egui::epaint::Shape;
use egui::{Key, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

const TRAIL: [&str; 3] = ["Orders", "Order 1042", "Delivery"];

/// The trail, how many times each page was followed, and a button after it.
type Bench = [usize; 3];

fn breadcrumb_with(trail: &'static [&'static str], width: f32) -> Harness<'static, Bench> {
    let mut harness = harness().with_size(egui::vec2(width, 300.0)).build_ui_state(
        move |ui, followed: &mut Bench| {
            if let Some(page) = Breadcrumb::new("trail", trail).show(ui) {
                followed[page] += 1;
            }
            let _ = ui.button("After");
        },
        [0; 3],
    );
    harness.run();
    harness
}

fn breadcrumb() -> Harness<'static, Bench> {
    breadcrumb_with(&TRAIL, 600.0)
}

fn focused_link(harness: &Harness<'_, Bench>) -> Option<String> {
    harness
        .query_all_by_role(Role::Link)
        .find(egui_kittest::Node::is_focused)
        .and_then(|link| link.accesskit_node().label())
}

fn press(harness: &mut Harness<'_, Bench>, key: Key) {
    harness.key_press(key);
    harness.run();
}

/// The colours of the chevrons the last frame drew: every stroked line that
/// is not text.
fn chevrons(harness: &Harness<'_, Bench>) -> Vec<egui::Color32> {
    harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Path(path) if !path.closed => Some(path.stroke.color.clone()),
            _ => None,
        })
        .map(|colour| match colour {
            egui::epaint::ColorMode::Solid(colour) => colour,
            egui::epaint::ColorMode::UV(_) => egui::Color32::TRANSPARENT,
        })
        .collect()
}

// Semantics.

#[test]
fn a_navigation_landmark_named_breadcrumb_holding_a_list_of_the_pages() {
    let harness = breadcrumb();
    let nav = harness.get_by_role_and_label(Role::Navigation, "Breadcrumb");
    let list = harness.get_by_role(Role::List);
    assert!(
        nav.accesskit_node()
            .children()
            .any(|child| child.id() == list.accesskit_node().id())
    );
    assert_eq!(harness.query_all_by_role(Role::ListItem).count(), 3);
}

#[test]
fn the_landmarks_name_is_a_parameter() {
    let mut harness = harness().build_ui(|ui| {
        let _ = Breadcrumb::new("trail", &TRAIL).label("Fil d'Ariane").show(ui);
    });
    harness.run();
    harness.get_by_role_and_label(Role::Navigation, "Fil d'Ariane");
}

#[test]
fn each_ancestor_is_a_link_named_by_its_words_and_the_current_page_is_plain_words() {
    let harness = breadcrumb();
    let links: Vec<_> = harness
        .query_all_by_role(Role::Link)
        .filter_map(|link| link.accesskit_node().label())
        .collect();
    assert_eq!(links, ["Orders", "Order 1042"]);
    let current = harness.get_by_role_and_label(Role::Label, "Delivery");
    let data = current.accesskit_node();
    assert_eq!(data.data().aria_current(), Some(egui::accesskit::AriaCurrent::Page));
}

#[test]
fn a_trail_of_one_shows_only_the_current_page() {
    let harness = breadcrumb_with(&["Orders"], 600.0);
    assert_eq!(harness.query_all_by_role(Role::Link).count(), 0);
    harness.get_by_role_and_label(Role::Label, "Orders");
    assert!(chevrons(&harness).is_empty(), "no separator");
}

// Keys.

#[test]
fn the_ancestors_are_tab_stops_in_order_and_the_current_page_is_not() {
    let mut harness = breadcrumb();
    press(&mut harness, Key::Tab);
    assert_eq!(focused_link(&harness).as_deref(), Some("Orders"));
    press(&mut harness, Key::Tab);
    assert_eq!(focused_link(&harness).as_deref(), Some("Order 1042"));
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("After").is_focused());
}

#[test]
fn enter_follows_a_link_and_space_does_not() {
    let mut harness = breadcrumb();
    press(&mut harness, Key::Tab);
    press(&mut harness, Key::Tab);
    press(&mut harness, Key::Space);
    assert_eq!(harness.state(), &[0, 0, 0]);
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state(), &[0, 1, 0]);
}

#[test]
fn a_click_follows_a_link() {
    let mut harness = breadcrumb();
    harness.get_by_role_and_label(Role::Link, "Orders").click();
    harness.run();
    assert_eq!(harness.state(), &[1, 0, 0]);
    harness.get_by_role_and_label(Role::Label, "Delivery").click();
    harness.run();
    assert_eq!(harness.state(), &[1, 0, 0], "the current page is not a link");
}

// Appearance.

#[test]
fn a_muted_chevron_follows_each_page_but_the_current_one() {
    let harness = breadcrumb();
    let p = Theme::default().palette(harness.ctx.theme());
    assert_eq!(chevrons(&harness), [p.muted, p.muted]);
    let first = harness.get_by_role_and_label(Role::Link, "Orders").rect();
    let item = harness.query_all_by_role(Role::ListItem).next().unwrap().rect();
    assert!((first.left() - item.left()).abs() < 0.5, "nothing before the first item");
    let current = harness.get_by_role_and_label(Role::Label, "Delivery").rect();
    let last = harness.query_all_by_role(Role::ListItem).last().unwrap().rect();
    assert!((current.right() - last.right()).abs() < 0.5, "nothing after the current page");
}

#[test]
fn links_are_at_least_the_target_size_tall_and_the_current_page_is_ink() {
    let harness = breadcrumb();
    let p = Theme::default().palette(harness.ctx.theme());
    let link = harness.get_by_role_and_label(Role::Link, "Orders").rect();
    assert!(link.height() >= foundations::TARGET_SIZE - 0.01, "{link:?}");
    let nav = harness.get_by_role(Role::Navigation).rect();
    assert!(
        (nav.height() - link.height()).abs() < 0.5,
        "a line is as tall as its items: {nav:?}"
    );
    let current = harness.output().shapes.iter().find_map(|clipped| match &clipped.shape {
        Shape::Text(text) if text.galley.text() == "Delivery" => Some(text.fallback_color),
        _ => None,
    });
    assert_eq!(current, Some(p.ink));
}

#[test]
fn on_a_narrow_screen_the_trail_wraps_and_nothing_leaves_the_width() {
    let long: &'static [&'static str] = &[
        "Orders",
        "Order 1042 for the north field planting",
        "Delivery and planting instructions for the crew",
    ];
    let harness = breadcrumb_with(long, 200.0);
    let width = harness.ctx.content_rect().width();
    let items: Vec<_> = harness.query_all_by_role(Role::ListItem).map(|item| item.rect()).collect();
    assert!(items.iter().all(|item| item.right() <= width + 0.5), "{items:?} within {width}");
    assert!(items[2].top() > items[0].top(), "the trail wraps onto more lines");
    let trail = harness.get_by_role(Role::Navigation).rect();
    assert!(
        (items[1].right() - trail.right()).abs() < 1.0,
        "a wrapped item ends the line: {items:?} in {trail:?}"
    );
    assert!(
        (items[2].height() - foundations::TEXT_BASE * foundations::LINE_HEIGHT * 2.0).abs() < 0.5,
        "the current page's lines too: {items:?}"
    );
    let line = foundations::TEXT_BASE * foundations::LINE_HEIGHT;
    let tops: Vec<f32> = harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.galley.text() == long[1] => {
                Some(text.galley.rows.iter().map(egui::epaint::text::PlacedRow::min_y).collect())
            }
            _ => None,
        })
        .expect("the long link's words");
    assert!(tops.len() >= 2, "a long item's words wrap within it");
    assert!(
        (tops[1] - tops[0] - line).abs() < 0.5,
        "its lines are a line height apart: {tops:?}"
    );
}

#[test]
fn links_keep_the_target_height_and_only_their_words_width_on_every_pointer() {
    let trail: &'static [&'static str] = &["A", "Order 1042"];
    let fine = breadcrumb_with(trail, 800.0);
    let link = fine.get_by_role_and_label(Role::Link, "A").rect();
    assert!(link.height() >= foundations::TARGET_SIZE - 0.01, "fine: {link:?}");
    assert!(link.width() < foundations::TARGET_SIZE, "fine, no minimum width: {link:?}");
    let narrow = breadcrumb_with(trail, foundations::NARROW_VIEWPORT);
    let link = narrow.get_by_role_and_label(Role::Link, "A").rect();
    assert!(link.height() >= foundations::TARGET_COARSE - 0.01, "{link:?}");
    assert!(link.width() < foundations::TARGET_SIZE, "no minimum width: {link:?}");
    let item = narrow.query_all_by_role(Role::ListItem).next().unwrap().rect();
    let chevron = foundations::TEXT_SMALL + foundations::SPACE_1 * 2.0;
    assert!(
        (item.right() - link.right() - chevron).abs() < 0.5,
        "only the chevron after: {item:?}"
    );
}

#[test]
fn a_wrapped_links_underline_stops_before_the_space_it_wraps_at() {
    let long: &'static [&'static str] = &["Order 1042 for the north field planting", "Here"];
    let harness = breadcrumb_with(long, 200.0);
    let galley = harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.galley.text() == long[0] => Some(text.galley.clone()),
            _ => None,
        })
        .expect("the link's words");
    assert!(galley.rows.len() >= 2, "the link wraps");
    let bare: Vec<&str> = galley
        .job
        .sections
        .iter()
        .filter(|section| section.format.underline == egui::Stroke::NONE)
        .map(|section| &galley.job.text[section.byte_range.start.0..section.byte_range.end.0])
        .collect();
    assert_eq!(bare.len(), galley.rows.len() - 1, "one bare space per wrap: {bare:?}");
    assert!(bare.iter().all(|text| text.chars().all(char::is_whitespace)), "{bare:?}");
    for row in &galley.rows[..galley.rows.len() - 1] {
        assert!(row.glyphs.last().is_some_and(|glyph| glyph.chr.is_whitespace()));
    }
    let underlined = galley.job.text.len() - bare.iter().map(|text| text.len()).sum::<usize>();
    assert!(
        underlined > galley.job.text.len() / 2,
        "the words, inner spaces too, are underlined"
    );
}
