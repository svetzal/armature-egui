//! A kittest harness with Armature's theme installed.

use armature_egui::dates::{self, Date};
use armature_egui::foundations::{self, Theme};
use egui_kittest::{Harness, HarnessBuilder};

/// A harness builder for an 800 by 600 window with Armature's default theme,
/// and today pinned to 2027-03-18 before the first frame, so that no test
/// reads the system clock. A test may set another date over it.
pub fn harness<State>() -> HarnessBuilder<State> {
    Harness::builder()
        .with_size(egui::vec2(800.0, 600.0))
        .with_context_setup(|ctx| {
            foundations::install(ctx, Theme::default());
            dates::set_today(ctx, Date::new(2027, 3, 18));
        })
}
