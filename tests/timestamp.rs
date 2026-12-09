//! Armature's timestamp, as its contract section "Timestamp" sets it.

mod support;

use armature_egui::atoms::{Timestamp, TimestampFormat, TimestampWords};
use armature_egui::dates::Date;
use armature_egui::foundations::{self, Palette};
use armature_egui::molecules::Message;
use egui::Role;
use egui::epaint::{Shape, TextShape};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use std::time::{Duration, SystemTime};

/// 2026-09-26T14:05:09Z.
fn observed() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_790_431_509)
}

/// The catalogue's now, 2026-09-26T14:10:30Z.
fn now() -> SystemTime {
    observed() + Duration::from_secs(321)
}

/// A harness drawing `add`, a second of egui input time per step, keeping
/// the palette.
fn drawn(add: impl FnMut(&mut egui::Ui) + 'static) -> Harness<'static, Option<Palette>> {
    let mut add = add;
    let mut harness = support::harness().with_step_dt(1.0).build_ui_state(
        move |ui, palette: &mut Option<Palette>| {
            *palette = Some(foundations::palette(ui));
            add(ui);
        },
        None,
    );
    harness.run();
    harness
}

/// The drawn text that reads `words`.
fn text(harness: &Harness<'_, Option<Palette>>, words: &str) -> TextShape {
    harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.galley.text() == words => Some(text.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{words:?} is drawn"))
}

fn role(harness: &Harness<'_, Option<Palette>>, words: &str) -> Role {
    harness.get_by_label(words).accesskit_node().role()
}

#[test]
fn each_form_shows_the_moment_in_utc_as_a_time() {
    let harness = drawn(|ui| {
        ui.add(Timestamp::new(observed()).format(TimestampFormat::Date));
        ui.add(Timestamp::new(observed()));
        ui.add(Timestamp::new(observed()).format(TimestampFormat::Precise));
        ui.add(Timestamp::parse("2026-09-26T10:05:09-04:00").label("Observed"));
        ui.add(Timestamp::day(Date::new(2026, 9, 27).expect("a day")));
    });
    for words in [
        "September 26, 2026",
        "September 26, 2026, 14:05 UTC",
        "September 26, 2026, 14:05:09 UTC",
        "Observed September 26, 2026, 14:05 UTC",
        "September 27, 2026",
    ] {
        assert_eq!(role(&harness, words), Role::Time, "{words}");
    }
}

#[test]
fn own_words_replace_the_form() {
    let harness = drawn(|ui| {
        ui.add(Timestamp::new(observed()).own_words("Sep 26, 14:05 UTC"));
    });
    assert_eq!(role(&harness, "Sep 26, 14:05 UTC"), Role::Time);
}

#[test]
fn a_missing_moment_shows_muted_missing_words_without_its_label() {
    let harness = drawn(|ui| {
        ui.add(Timestamp::missing().label("Observed"));
        ui.add(Timestamp::parse("").words(TimestampWords {
            missing: "Never published",
            ..TimestampWords::ENGLISH
        }));
    });
    let p = harness.state().expect("drawn");
    assert_eq!(role(&harness, "Not recorded"), Role::Label, "plain words, not a time");
    assert_eq!(text(&harness, "Not recorded").galley.job.sections[0].format.color, p.muted);
    harness.get_by_label("Never published");
}

#[test]
fn recorded_words_that_are_not_a_moment_show_as_recorded() {
    let harness = drawn(|ui| {
        ui.add(Timestamp::parse("at boot, before the clock was set").label("Observed"));
    });
    assert_eq!(role(&harness, "Observed at boot, before the clock was set"), Role::Label);
}

#[test]
fn relative_words_show_the_exact_moment_beside_them_in_muted_words() {
    let harness = drawn(|ui| {
        ui.add(Timestamp::new(observed()).relative(now()));
    });
    let p = harness.state().expect("drawn");
    let words = "5 minutes ago (September 26, 2026, 14:05 UTC)";
    assert_eq!(role(&harness, words), Role::Time);
    let shape = text(&harness, words);
    let colours: Vec<_> = shape.galley.job.sections.iter().map(|s| s.format.color).collect();
    assert_eq!(colours, [p.ink, p.muted], "the relative words in ink, the exact moment muted");
}

#[test]
fn relative_words_stay_current_with_no_new_now_from_the_application() {
    let mut harness = drawn(|ui| {
        ui.add(Timestamp::new(observed()).relative(now()));
        ui.add(Timestamp::new(now() + Duration::from_secs(90)).relative(now()));
        ui.add(
            Timestamp::new(now() - Duration::from_secs(10))
                .relative(now())
                .format(TimestampFormat::Precise),
        );
    });
    harness.get_by_label("just now (September 26, 2026, 14:10:20 UTC)");
    harness.get_by_label("in 1 minute (September 26, 2026, 14:12 UTC)");
    harness.run_steps(40);
    harness.get_by_label("6 minutes ago (September 26, 2026, 14:05 UTC)");
    harness.get_by_label("just now (September 26, 2026, 14:12 UTC)");
    harness.run_steps(20);
    harness.get_by_label("1 minute ago (September 26, 2026, 14:10:20 UTC)");
}

#[test]
fn a_new_now_from_the_application_counts_from_there() {
    let mut harness = support::harness().with_step_dt(1.0).build_ui_state(
        |ui, now: &mut SystemTime| {
            ui.add(Timestamp::new(observed()).relative(*now));
        },
        now(),
    );
    harness.run();
    harness.run_steps(40);
    harness.get_by_label("6 minutes ago (September 26, 2026, 14:05 UTC)");
    *harness.state_mut() = observed() + Duration::from_hours(3);
    harness.run();
    harness.get_by_label("3 hours ago (September 26, 2026, 14:05 UTC)");
}

#[test]
fn a_timestamp_is_never_a_live_region_and_takes_no_focus() {
    let mut harness = drawn(|ui| {
        ui.add(Timestamp::new(observed()).relative(now()));
    });
    let words = "5 minutes ago (September 26, 2026, 14:05 UTC)";
    assert_eq!(harness.get_by_label(words).accesskit_node().live(), egui::accesskit::Live::Off);
    harness.key_press(egui::Key::Tab);
    harness.run();
    assert!(!harness.get_by_label(words).is_focused());
}

#[test]
fn a_timestamp_has_tabular_figures_in_the_size_around_it() {
    let harness = drawn(|ui| {
        ui.add(Timestamp::new(observed()));
    });
    let shape = text(&harness, "September 26, 2026, 14:05 UTC");
    let font = &shape.galley.job.sections[0].format.font_id;
    assert_eq!(font.size, foundations::TEXT_BASE);
    assert_eq!(font.family, egui::FontFamily::Name("armature-tabular".into()));
}

#[test]
fn a_message_time_is_a_timestamp_in_the_application_s_words() {
    let harness = drawn(|ui| {
        ui.add(Message::start("Ada Lovelace", "Is the March invoice ready?").time("9:41 AM"));
    });
    assert_eq!(role(&harness, "9:41 AM"), Role::Time);
    let shape = text(&harness, "9:41 AM");
    let font = &shape.galley.job.sections[0].format.font_id;
    assert_eq!(font.family, egui::FontFamily::Name("armature-tabular".into()));
    assert_eq!(font.size, foundations::TEXT_SMALL);
}
