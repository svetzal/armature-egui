//! The choice between the light, dark and system themes.

use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::foundations;
use crate::icons::{self, Icon};
use crate::keys;
use egui::{Key, Rect, Role, Sense, Stroke, ThemePreference, Ui, WidgetInfo};

/// The words of a [`theme_switch`]. The defaults are Armature's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeSwitchLabels<'a> {
    /// What the group chooses. Default "Theme".
    pub legend: &'a str,
    /// The choice that follows the platform. Default "System".
    pub system: &'a str,
    /// The light choice. Default "Light".
    pub light: &'a str,
    /// The dark choice. Default "Dark".
    pub dark: &'a str,
}

impl Default for ThemeSwitchLabels<'_> {
    fn default() -> Self {
        Self {
            legend: "Theme",
            system: "System",
            light: "Light",
            dark: "Dark",
        }
    }
}

const THEME_CHOICES: [ThemePreference; 3] = [
    ThemePreference::System,
    ThemePreference::Light,
    ThemePreference::Dark,
];

/// The choice an arrow key moves to: the next or previous, wrapping at the ends.
fn step(choice: ThemePreference, forward: bool) -> ThemePreference {
    let index = THEME_CHOICES.iter().position(|c| *c == choice).unwrap_or(0);
    let len = THEME_CHOICES.len();
    THEME_CHOICES[if forward {
        (index + 1) % len
    } else {
        (index + len - 1) % len
    }]
}

/// A three-way System, Light or Dark choice on a recessed track.
///
/// It is a radio group named "Theme", and each choice is a radio button named
/// by its words, "Dark" and so on, drawn as an icon. The checked choice is a raised thumb. The group follows the WAI-ARIA
/// radio group pattern: it is one Tab stop, on the checked choice; Right and
/// Down move to the next choice and check it, Left and Up to the previous,
/// wrapping at the ends; Space checks the focused choice. Returns the new
/// choice when the person changes it; apply it with
/// [`egui::Context::set_theme`].
pub fn theme_switch(
    ui: &mut Ui,
    current: ThemePreference,
    labels: &ThemeSwitchLabels<'_>,
) -> Option<ThemePreference> {
    let group = egui::UiBuilder::new()
        .accessibility_role(Role::RadioGroup)
        .accessibility_label(labels.legend);
    ui.scope_with_bounds(group, |ui| theme_choices(ui, current, labels)).inner
}

/// The choices of a [`theme_switch`], inside its radio group.
fn theme_choices(
    ui: &mut Ui,
    current: ThemePreference,
    labels: &ThemeSwitchLabels<'_>,
) -> Option<ThemePreference> {
    const PAD: f32 = 4.0;
    const GAP: f32 = 2.0;
    // Each choice is a little wider than tall, and at least the target size.
    let target = foundations::target_size(ui);
    let pill = egui::vec2(target + foundations::SPACE_3, target);
    let p = foundations::palette(ui);
    let (_, track) =
        ui.allocate_space(egui::vec2(PAD * 2.0 + pill.x * 3.0 + GAP * 2.0, pill.y + PAD * 2.0));
    ui.painter().rect_filled(track, foundations::RADIUS_PILL, p.recessed);
    let choice_id = |choice: ThemePreference| ui.scope_id().with(("armature-theme-choice", choice));
    // The group is one Tab stop: the focused choice, else the checked one.
    let focused = ui.memory(|memory| {
        THEME_CHOICES.into_iter().find(|choice| memory.has_focus(choice_id(*choice)))
    });
    let mut chosen = None;
    if let Some(from) = focused {
        let steps: Vec<bool> = keys::pressed_alone(ui)
            .into_iter()
            .filter_map(|key| match key {
                Key::ArrowRight | Key::ArrowDown => Some(true),
                Key::ArrowLeft | Key::ArrowUp => Some(false),
                _ => None,
            })
            .collect();
        if !steps.is_empty() {
            let next = steps.into_iter().fold(from, step);
            chosen = Some(next);
            keys::hold_focus(ui);
            ui.memory_mut(|memory| memory.request_focus(choice_id(next)));
        }
    }
    // A widget that has the focus but cannot take it loses it, so the choice
    // the arrows moved to is the Tab stop from this frame on.
    let tab_stop = chosen.or(focused).unwrap_or(current);
    for (index, choice) in THEME_CHOICES.into_iter().enumerate() {
        // Three choices: the index is exact as a float.
        #[allow(clippy::cast_precision_loss)]
        let offset = index as f32 * (pill.x + GAP);
        let rect = Rect::from_min_size(
            egui::pos2(track.left() + PAD + offset, track.center().y - pill.y / 2.0),
            pill,
        );
        let name = match choice {
            ThemePreference::System => labels.system,
            ThemePreference::Light => labels.light,
            ThemePreference::Dark => labels.dark,
        };
        let sense = if choice == tab_stop {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let response = ui.interact(rect, choice_id(choice), sense);
        response.widget_info(|| {
            WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), current == choice, name)
        });
        if response.clicked() {
            response.request_focus();
            chosen = Some(choice);
        }
        let checked = chosen.unwrap_or(current) == choice;
        if checked {
            let thumb = rect;
            ui.painter().rect_filled(
                thumb.translate(egui::vec2(0.0, 1.0)),
                foundations::RADIUS_PILL,
                p.shadow,
            );
            ui.painter().rect_filled(thumb, foundations::RADIUS_PILL, p.paper);
            ui.painter().rect_stroke(
                thumb,
                foundations::RADIUS_PILL,
                Stroke::new(foundations::BORDER_WIDTH, p.control_border),
                egui::StrokeKind::Inside,
            );
        } else if response.hovered() {
            ui.painter().rect_filled(rect, foundations::RADIUS_PILL, p.hover);
        }
        let glyph = match choice {
            ThemePreference::System => Icon::Monitor,
            ThemePreference::Light => Icon::Sun,
            ThemePreference::Dark => Icon::Moon,
        };
        icons::paint(
            ui.painter(),
            Rect::from_center_size(rect.center(), egui::Vec2::splat(foundations::TEXT_LARGE)),
            glyph,
            if checked || response.hovered() {
                p.ink
            } else {
                p.muted
            },
        );
        atoms::focus_ring(ui, &response, p);
    }
    chosen.filter(|choice| *choice != current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_move_through_the_theme_choices_and_wrap() {
        assert_eq!(step(ThemePreference::System, true), ThemePreference::Light);
        assert_eq!(step(ThemePreference::Light, true), ThemePreference::Dark);
        assert_eq!(step(ThemePreference::Dark, true), ThemePreference::System);
        assert_eq!(step(ThemePreference::System, false), ThemePreference::Dark);
        assert_eq!(step(ThemePreference::Dark, false), ThemePreference::Light);
    }
}
