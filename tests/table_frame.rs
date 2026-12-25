//! Exercise the actual gallery compositions through their accessible controls.
#[path = "support/keys.rs"]
mod keys;
#[path = "support/rings.rs"]
mod rings;
mod support;
#[path = "../examples/gallery/tables.rs"]
mod tables;

use armature_egui::foundations::{self, Theme};
use armature_egui::molecules::{TableFrame, TableHeading};
use armature_egui::organisms::cell_text;
use egui::{Key, Modifiers, Role, accesskit::SortDirection};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use keys::{press, press_with};
use support::harness;

fn notes(width: f32) -> Harness<'static, tables::Notes> {
    harness()
        .with_size(egui::vec2(width, 700.0))
        .build_ui_state(|ui, app: &mut tables::Notes| app.show(ui), tables::Notes::default())
}

#[test]
fn simple_table_has_scoped_headings() {
    let h = harness().build_ui(tables::simple);
    h.get_by_role_and_label(Role::Table, "Trees");
    h.get_by_role_and_label(Role::ColumnHeader, "Group");
    assert_eq!(h.query_all_by_role(Role::Cell).count(), 4);
}

#[test]
fn tab_visits_the_native_controls_in_reading_order() {
    let mut h = notes(700.0);
    h.get_by_role_and_label(Role::ScrollView, "Field notes").focus();
    h.run();
    for label in [
        "Sort by Name",
        "Alder",
        "Notes for Alder",
        "Birch",
        "Notes for Birch",
        "Cedar",
    ] {
        press(&mut h, Key::Tab);
        assert!(h.get_by_label(label).is_focused(), "{label}");
    }
    press_with(&mut h, Modifiers::SHIFT, Key::Tab);
    assert!(h.get_by_label("Notes for Birch").is_focused());
}

#[test]
fn enter_follows_the_link_without_opening_the_form() {
    let mut h = notes(700.0);
    h.get_by_role_and_label(Role::Link, "Alder").focus();
    h.run();
    press(&mut h, Key::Enter);
    h.get_by_label("Viewing Alder.");
    assert!(h.query_by_role(Role::TextInput).is_none());
}

#[test]
fn the_disclosure_controls_a_full_width_row() {
    let mut h = notes(700.0);
    let button = h.get_by_label("Notes for Alder");
    assert_eq!(button.accesskit_node().data().is_expanded(), Some(false));
    button.click();
    h.run();
    let button = h.get_by_label("Notes for Alder");
    assert!(button.is_focused());
    assert_eq!(button.accesskit_node().data().is_expanded(), Some(true));
    let row = button.accesskit_node().controls().next().unwrap();
    assert_eq!(row.role(), Role::Row);
    assert_eq!(row.data().row_index(), Some(2));
    assert!(
        h.query_all_by_role(Role::Cell)
            .any(|c| c.accesskit_node().data().column_span() == Some(3))
    );
    assert_eq!(h.get_by_role(Role::Table).accesskit_node().data().row_count(), Some(5));
    assert_eq!(h.query_all_by_role(Role::RowHeader).count(), 3);
}

#[test]
fn the_read_only_record_has_no_disclosure() {
    let h = notes(700.0);
    h.get_by_role_and_label(Role::Link, "Cedar");
    assert!(h.query_by_label("Notes for Cedar").is_none());
}

#[test]
fn closing_one_form_leaves_the_other_draft_alone() {
    let mut h = notes(700.0);
    h.get_by_label("Notes for Alder").focus();
    h.run();
    press(&mut h, Key::Space);
    press(&mut h, Key::Tab);
    let input = h.get_by_role_and_label(Role::TextInput, "Note for Alder");
    assert!(input.is_focused());
    input.type_text("East");
    h.run();
    press(&mut h, Key::ArrowLeft);
    h.get_by_label("Note for Alder").type_text("s");
    h.run();
    h.get_by_label("Notes for Birch").click();
    h.run();
    assert_eq!(h.query_all_by_role(Role::TextInput).count(), 2);
    press(&mut h, Key::Enter);
    assert!(h.get_by_label("Notes for Birch").is_focused());
    assert!(h.query_by_role_and_label(Role::TextInput, "Note for Birch").is_none());
    assert_eq!(
        h.get_by_role(Role::TextInput).accesskit_node().value().as_deref(),
        Some("Easst")
    );
}

#[test]
fn sorting_preserves_each_records_draft() {
    let mut h = notes(700.0);
    for (tree, words) in [("Alder", "East"), ("Birch", "West")] {
        h.get_by_label(&format!("Notes for {tree}")).click();
        h.run();
        let label = format!("Note for {tree}");
        let field = h.get_by_role_and_label(Role::TextInput, &label);
        field.focus();
        field.type_text(words);
        h.run();
    }
    h.get_by_label("Sort by Name").click();
    h.run();
    assert!(h.get_by_label("Cedar").rect().top() < h.get_by_label("Alder").rect().top());
    for (tree, words) in [("Alder", "East"), ("Birch", "West")] {
        let label = format!("Note for {tree}");
        let field = h.get_by_role_and_label(Role::TextInput, &label);
        assert_eq!(field.accesskit_node().value().as_deref(), Some(words));
    }
    h.get_by_role_and_label(Role::TextInput, "Note for Birch").focus();
    h.run();
    press(&mut h, Key::Enter);
    h.get_by_label("Saved for Birch: West");
    assert!(h.query_by_label_contains("Saved for Alder").is_none());
}

#[test]
fn the_save_button_commits_the_visible_note() {
    let mut h = notes(700.0);
    h.get_by_label("Notes for Alder").click();
    h.run();
    let field = h.get_by_role(Role::TextInput);
    field.focus();
    field.type_text("East bank");
    h.run();
    h.get_by_label("Save note").click();
    h.run();
    let status = h.get_by_role_and_label(Role::Status, "Saved for Alder: East bank");
    assert_eq!(status.accesskit_node().live(), egui::accesskit::Live::Polite);
}

#[test]
fn keyboard_sort_keeps_focus_on_the_sorted_heading() {
    let mut h = notes(700.0);
    h.get_by_label("Sort by Name").focus();
    h.run();
    for (key, direction) in [
        (Key::Enter, SortDirection::Descending),
        (Key::Space, SortDirection::Ascending),
    ] {
        press(&mut h, key);
        assert!(h.get_by_label("Sort by Name").is_focused());
        assert_eq!(
            h.get_by_role_and_label(Role::ColumnHeader, "Name")
                .accesskit_node()
                .data()
                .sort_direction(),
            Some(direction)
        );
        assert_eq!(
            h.get_by_role_and_label(Role::ColumnHeader, "Access")
                .accesskit_node()
                .data()
                .sort_direction(),
            None
        );
    }
}

#[test]
fn narrow_layout_removes_the_optional_column() {
    let h = notes(320.0);
    assert_eq!(h.query_all_by_role(Role::ColumnHeader).count(), 2);
    assert!(h.query_by_label("Editor").is_none());
}

#[test]
fn detail_stays_in_view_during_horizontal_scroll() {
    let mut h = harness().with_size(egui::vec2(300.0, 400.0)).build_ui(|ui| {
        let columns = [
            TableHeading::new("Description"),
            TableHeading::new("Action"),
        ];
        TableFrame::new("wide", "Trees", &columns).show_with_details(
            ui,
            &[1],
            |_| Some(true),
            |ui, _, col, detail| {
                if col == 0 {
                    cell_text(
                        ui,
                        "A very long line of text that needs horizontal scrolling within the table",
                    )
                } else {
                    Some(detail.unwrap().disclosure(ui, "Notes"))
                }
            },
            |ui, _| {
                ui.label("Wrapped note");
            },
        );
    });
    let region = h.get_by_role(Role::ScrollView);
    region.focus();
    h.run();
    let left = h.get_by_label("Notes").rect().left();
    press(&mut h, Key::ArrowRight);
    let moved = h.get_by_label("Notes").rect().left();
    assert!(moved < left);
    for key in [Key::ArrowRight, Key::ArrowLeft] {
        press(&mut h, key);
        let rect = h.get_by_label("Wrapped note").rect();
        let viewport = h.get_by_role(Role::ScrollView).rect();
        assert!(rect.left() >= viewport.left() && rect.right() <= viewport.right());
    }
    assert!(h.get_by_label("Notes").rect().left() >= moved - 1.0);
}

#[test]
fn the_focused_region_scrolls_past_open_forms() {
    let mut h = notes(320.0);
    for name in ["Notes for Alder", "Notes for Birch"] {
        h.get_by_label(name).click();
        h.run();
    }
    h.get_by_role(Role::ScrollView).focus();
    h.run();
    let before = h.get_by_label("Alder").rect().top();
    press(&mut h, Key::ArrowDown);
    let moved = h.get_by_label("Alder").rect().top();
    assert!(moved < before);
    press(&mut h, Key::ArrowUp);
    assert!(h.get_by_label("Alder").rect().top() > moved);
    assert!(h.get_by_role(Role::ScrollView).is_focused());
}

#[test]
fn a_collapsed_record_restores_its_draft_when_reopened() {
    let mut h = notes(320.0);
    h.get_by_label("Notes for Alder").click();
    h.run();
    let field = h.get_by_role(Role::TextInput);
    field.focus();
    field.type_text("Wetland");
    h.run();
    press_with(&mut h, Modifiers::SHIFT, Key::Tab);
    press(&mut h, Key::Space);
    assert!(h.query_by_role(Role::TextInput).is_none());
    press(&mut h, Key::Enter);
    assert_eq!(
        h.get_by_role(Role::TextInput).accesskit_node().value().as_deref(),
        Some("Wetland")
    );
}

#[test]
fn headings_scroll_out_of_the_way_of_a_focused_form() {
    let mut h = notes(320.0);
    for name in ["Notes for Alder", "Notes for Birch"] {
        h.get_by_label(name).click();
        h.run();
    }
    h.get_by_role(Role::ScrollView).focus();
    h.run();
    press(&mut h, Key::ArrowDown);
    let top = h.get_by_label("Sort by Name").rect().top();
    h.get_by_role_and_label(Role::TextInput, "Note for Alder").focus();
    h.run();
    assert!(h.get_by_label("Sort by Name").rect().top() <= top + 1.0);
}

#[test]
fn tab_scrolls_to_a_control_below_the_viewport() {
    let mut h = notes(320.0);
    for name in ["Notes for Alder", "Notes for Birch"] {
        h.get_by_label(name).click();
        h.run();
    }
    for _ in 0..3 {
        press(&mut h, Key::Tab);
    }
    let last = h.get_by_label("Cedar");
    assert!(last.is_focused());
    assert!(last.rect().bottom() <= h.get_by_role(Role::ScrollView).rect().bottom());
}

#[test]
fn the_focused_region_has_its_ring_outside_a_gap() {
    let mut h = notes(700.0);
    h.get_by_role(Role::ScrollView).focus();
    h.run();
    let p = Theme::default().palette(h.ctx.theme());
    let region = h.get_by_role(Role::ScrollView).rect();
    let edge = region.expand(foundations::FOCUS_OFFSET + foundations::FOCUS_WIDTH);
    let radius = foundations::RADIUS_BASE;
    rings::assert_ring(&h, p.focus, edge, radius, egui::StrokeKind::Inside);
}
