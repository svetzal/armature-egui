//! The focus rings the last frame drew.

use egui::epaint::{CornerRadius, RectShape, Shape};
use egui::{Color32, Rect, StrokeKind};
use egui_kittest::Harness;

/// Each rectangle the last frame drew whose stroke has `colour`.
pub fn stroked<State>(harness: &Harness<'_, State>, colour: Color32) -> Vec<RectShape> {
    harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Rect(rect) if rect.stroke.color == colour => Some(rect.clone()),
            _ => None,
        })
        .collect()
}

/// Assert that the last frame drew a focus ring in `colour` on `rect`, whose
/// corners have `radius`, on the side of its edge that `kind` says.
#[track_caller]
pub fn assert_ring<State>(
    harness: &Harness<'_, State>,
    colour: Color32,
    rect: Rect,
    radius: f32,
    kind: StrokeKind,
) {
    let drawn: Vec<_> = stroked(harness, colour)
        .into_iter()
        .map(|ring| (ring.rect, ring.corner_radius, ring.stroke.width, ring.stroke_kind))
        .collect();
    let expected =
        (rect, CornerRadius::from(radius), armature_egui::foundations::FOCUS_WIDTH, kind);
    assert!(drawn.contains(&expected), "expected {expected:?}, drew {drawn:?}");
}
