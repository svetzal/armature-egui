//! A date or time input edited part by part, as a browser's native date and
//! time inputs: Armature's contract, "Number, date and time fields".

use crate::atoms::{focus_outline, full_opacity};
use crate::dates::{Format, Parts, Years};
use crate::foundations::{self, Palette};
use crate::keys;
use egui::{Key, Modifiers, Rect, Response, Role, Sense, Stroke, Ui, UiBuilder};

/// What a date or time input keeps between frames.
#[derive(Clone)]
struct Kept {
    parts: Parts,
    /// The value the parts last made. A different value comes from the
    /// application, and the parts are read from it again.
    made: String,
    /// The part the person is typing into and the digits typed so far.
    typed: Option<(usize, String)>,
}

/// Draw a date or time input that edits `value` part by part: year, month and
/// day, or hours and minutes, with seconds when the value's seconds are not
/// zero or `seconds_by_step`, because the step is not whole minutes. Each
/// part is a Tab stop. Up and Down change the focused part, digits type into
/// it and move on when it is complete, and Backspace or Delete empty it.
/// An edit sets `value` to the date or time the parts make, or empty while
/// they make none; until then it stays as the application gave it. Returns the response of the whole input, whose id is `id`.
pub(crate) fn show(
    ui: &mut Ui,
    id: egui::Id,
    value: &mut String,
    format: Format,
    seconds_by_step: bool,
    years: Years,
    p: Palette,
) -> Response {
    let kept_id = id.with("parts");
    let mut kept = ui
        .data(|data| data.get_temp::<Kept>(kept_id))
        .filter(|kept| kept.made == *value)
        .unwrap_or_else(|| Kept {
            parts: Parts::parse(format, value).with_seconds(seconds_by_step),
            made: value.clone(),
            typed: None,
        });
    let before = kept.parts.clone();
    let part_id = |index: usize| id.with(("part", index));
    let focused = (0..kept.parts.len()).find(|index| ui.memory(|m| m.has_focus(part_id(*index))));
    if kept.typed.as_ref().map(|(index, _)| *index) != focused {
        kept.typed = focused.map(|index| (index, String::new()));
    }
    if let Some((index, typed)) = kept.typed.as_mut() {
        let done = part_keys(ui, &mut kept.parts, *index, typed, years);
        if done && *index + 1 < kept.parts.len() {
            ui.memory_mut(|memory| memory.request_focus(part_id(*index + 1)));
        }
    }

    let builder = UiBuilder::new().scope_id(id).accessibility_role(match format {
        Format::Date => Role::DateInput,
        Format::Time => Role::TimeInput,
        Format::DateTime => Role::DateTimeInput,
    });
    let parts = &kept.parts;
    let mut response = ui
        .scope_builder(builder, |ui| {
            let rect = ui
                .allocate_exact_size(
                    egui::vec2(ui.available_width(), foundations::control_height(ui)),
                    Sense::hover(),
                )
                .0;
            paint_box(ui, rect, p);
            draw_parts(ui, parts, &part_id, focused, rect, p);
        })
        .response;
    let rect = response.rect;
    if focused.is_some() {
        focus_outline(ui, rect, foundations::RADIUS_BASE, p.focus);
    }
    let made = kept.parts.value();
    if kept.parts != before && made != *value {
        *value = made;
        response.mark_changed();
    }
    ui.ctx().accesskit_node_builder(id, |node| {
        node.set_bounds(crate::a11y::bounds(rect));
        node.set_value(value.as_str());
    });
    kept.made.clone_from(value);
    ui.data_mut(|data| data.insert_temp(kept_id, kept));
    response
}

/// The input's box: paper inside the control border, which turns accent
/// while the pointer is over it.
fn paint_box(ui: &Ui, rect: Rect, p: Palette) {
    let painter = full_opacity(ui);
    painter.rect_filled(rect, foundations::RADIUS_BASE, p.paper);
    let border = if ui.rect_contains_pointer(rect) {
        p.accent
    } else {
        p.control_border
    };
    painter.rect_stroke(
        rect,
        foundations::RADIUS_BASE,
        Stroke::new(foundations::BORDER_WIDTH, border),
        egui::StrokeKind::Inside,
    );
}

/// Apply this frame's keys to part `index` of `parts`, which has the focus.
/// Returns whether typing completed the part.
fn part_keys(ui: &Ui, parts: &mut Parts, index: usize, typed: &mut String, years: Years) -> bool {
    let mut done = false;
    for (key, modifiers) in keys::pressed(ui) {
        if modifiers != Modifiers::NONE {
            continue;
        }
        match key {
            Key::ArrowUp | Key::ArrowDown => {
                // egui would move the focus to the widget above or below.
                keys::hold_focus(ui);
                typed.clear();
                parts.step(index, key == Key::ArrowUp, years);
            }
            Key::Backspace | Key::Delete => {
                typed.clear();
                parts.clear(index);
            }
            _ => {}
        }
    }
    let text: String = ui.input(|input| {
        input
            .events
            .iter()
            .filter_map(|event| match event {
                egui::Event::Text(text) => Some(text.as_str()),
                _ => None,
            })
            .collect()
    });
    for digit in text.chars().filter(char::is_ascii_digit) {
        done = parts.type_digit(index, typed, digit);
    }
    done
}

/// Draw each part of `parts` in `rect`, with the separators between them.
/// While every part is empty the input is muted, as a placeholder; once any
/// part has a value, every part and separator is ink. The part with the
/// focus has Armature's selected surface. A part takes the focus when
/// clicked.
fn draw_parts(
    ui: &mut Ui,
    parts: &Parts,
    part_id: &dyn Fn(usize) -> egui::Id,
    focused: Option<usize>,
    rect: Rect,
    p: Palette,
) {
    let font = egui::FontId::proportional(foundations::TEXT_CONTROL);
    let painter = ui.painter().clone();
    let filled = (0..parts.len()).any(|index| parts.get(index).is_some());
    let colour = if filled { p.ink } else { p.muted };
    let mut x = rect.left() + foundations::SPACE_DETAIL;
    for index in 0..parts.len() {
        if index > 0 {
            let separator = parts.separator_before(index).to_owned();
            let galley = painter.layout_no_wrap(separator, font.clone(), colour);
            let width = galley.size().x;
            painter.galley(egui::pos2(x, rect.center().y - galley.size().y / 2.0), galley, colour);
            x += width;
        }
        let galley = painter.layout_no_wrap(parts.words(index), font.clone(), colour);
        let size = galley.size();
        let part_rect = Rect::from_min_size(egui::pos2(x, rect.center().y - size.y / 2.0), size);
        x += size.x;
        let part = ui.interact(part_rect, part_id(index), Sense::click());
        if part.clicked() {
            part.request_focus();
        }
        if focused == Some(index) {
            painter.rect_filled(part_rect, foundations::RADIUS_SMALL, p.selected);
        }
        painter.galley(part_rect.min, galley, colour);
        spin_node(ui, &part, parts, index);
    }
}

/// What assistive technology learns of one part: a spin button named for the
/// part, with its value and the values it takes.
fn spin_node(ui: &Ui, part: &Response, parts: &Parts, index: usize) {
    let segment = parts.segment(index);
    let value = parts.get(index);
    ui.ctx().accesskit_node_builder(part.id, |node| {
        node.set_role(Role::SpinButton);
        node.set_label(segment.name);
        node.set_min_numeric_value(f64::from(segment.min));
        node.set_max_numeric_value(f64::from(segment.max));
        node.set_value(parts.words(index));
        if let Some(value) = value {
            node.set_numeric_value(f64::from(value));
        }
    });
}
