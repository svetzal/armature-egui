//! Key presses, each followed by a frame, as a person presses them.

// Each test binary includes this file and uses only some of its helpers.
#![allow(dead_code)]

use egui::{Key, Modifiers};
use egui_kittest::Harness;

/// Press `key` and run the frames it causes.
pub fn press<State>(harness: &mut Harness<'_, State>, key: Key) {
    harness.key_press(key);
    harness.run();
}

/// Press each of `keys` in turn, running the frames after each.
pub fn press_each<State>(harness: &mut Harness<'_, State>, keys: &[Key]) {
    for key in keys {
        press(harness, *key);
    }
}

/// Press `key` with `modifiers` held and run the frames it causes.
pub fn press_with<State>(harness: &mut Harness<'_, State>, modifiers: Modifiers, key: Key) {
    harness.key_press_modifiers(modifiers, key);
    harness.run();
}
