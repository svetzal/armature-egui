//! What a region shows when it has nothing to show.

use crate::foundations;
use egui::{Rect, RichText, Ui};

/// What an empty list, panel or region means, in words, with a way forward:
/// Armature's `empty_state` molecule.
///
/// `title` says what is missing, in emphasised text, and is optional: pass a
/// title, or `None`. `explanation` says why, or what would put something
/// here: in muted text after a title, or alone, as the one message, in ink.
/// Neither is a heading, so an empty state never changes the heading outline.
/// `actions` adds the controls that move on, such as a button that clears a
/// search, each through [`EmptyStateActions::add`]; pass `|_| ()` for none.
/// Its value is returned. Everything is centred: the actions sit in a row
/// that wraps, each line centred, as Armature's do. The empty state has no
/// surface or border of its own, so it sits on the region that holds it, and
/// it never announces itself: the change that emptied the region does that.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{self, ButtonVariant};
/// use armature_egui::molecules::empty_state;
///
/// let add = empty_state(ui, "No records yet", "Add one to begin.", |actions| {
///     let add = actions.add(|ui| atoms::button(ui, "Add record", ButtonVariant::Primary));
///     actions.add(|ui| atoms::button(ui, "Import", ButtonVariant::Secondary));
///     add.clicked()
/// });
/// # let _ = add;
/// empty_state(ui, None, "Nothing is waiting for you.", |_| ());
/// # });
/// ```
pub fn empty_state<'t, R>(
    ui: &mut Ui,
    title: impl Into<Option<&'t str>>,
    explanation: &str,
    actions: impl FnOnce(&mut EmptyStateActions<'_>) -> R,
) -> R {
    let p = foundations::palette(ui);
    let title = title.into();
    let margin = egui::Margin::symmetric(
        foundations::margin(foundations::SPACE_4),
        foundations::margin(foundations::SPACE_6),
    );
    egui::Frame::new()
        .inner_margin(margin)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
                let centred =
                    |text: RichText| egui::Label::new(text).wrap().halign(egui::Align::Center);
                if let Some(title) = title {
                    ui.add(centred(
                        RichText::new(title)
                            .font(foundations::emphasis(ui, foundations::TEXT_BASE))
                            .line_height(Some(foundations::TEXT_BASE * foundations::LINE_HEIGHT))
                            .color(p.ink),
                    ));
                }
                // After a title the explanation is muted; alone, it is the
                // one message, in ink.
                let colour = if title.is_some() { p.muted } else { p.ink };
                ui.add(centred(
                    RichText::new(explanation)
                        .size(foundations::TEXT_CONTROL)
                        .line_height(Some(foundations::TEXT_CONTROL * foundations::LINE_HEIGHT))
                        .color(colour),
                ));
                ui.add_space(foundations::SPACE_2);
                EmptyStateActions::show(ui, actions)
            })
            .inner
        })
        .inner
}

/// The actions of an [`empty_state`], laid out in a row that wraps, with
/// each line centred and [`foundations::SPACE_2`] between actions and lines.
pub struct EmptyStateActions<'u> {
    ui: &'u mut Ui,
    origin: egui::Pos2,
    /// Where each action stands, from the sizes measured last time.
    places: Vec<egui::Pos2>,
    /// The size of each action this time.
    sizes: Vec<egui::Vec2>,
}

impl EmptyStateActions<'_> {
    /// Draw `actions` in `ui`'s remaining width and return what it returns.
    fn show<R>(ui: &mut Ui, actions: impl FnOnce(&mut EmptyStateActions<'_>) -> R) -> R {
        let measured = ui.unique_id().with("armature-empty-state-actions");
        let last: Vec<egui::Vec2> = ui.data(|data| data.get_temp(measured)).unwrap_or_default();
        let area = ui.available_rect_before_wrap();
        let (places, _) = centred_lines(&last, area.width(), foundations::SPACE_2);
        let mut row = EmptyStateActions {
            ui,
            origin: area.min,
            places,
            sizes: Vec::new(),
        };
        let inner = actions(&mut row);
        let EmptyStateActions { ui, sizes, .. } = row;
        let (_, extent) = centred_lines(&sizes, area.width(), foundations::SPACE_2);
        if extent.y > 0.0 {
            ui.allocate_space(egui::vec2(area.width(), extent.y));
        }
        if sizes != last {
            ui.data_mut(|data| data.insert_temp(measured, sizes));
            ui.ctx().request_discard("empty state measured its actions");
        }
        inner
    }

    /// Add one action, which `action` draws, at its place in the row, and
    /// return what `action` returns.
    pub fn add<R>(&mut self, action: impl FnOnce(&mut Ui) -> R) -> R {
        let index = self.sizes.len();
        let place = self.places.get(index).copied().unwrap_or_default();
        let max = Rect::from_min_size(self.origin + place.to_vec2(), self.ui.available_size());
        let mut child = self.ui.new_child(
            egui::UiBuilder::new()
                .id_salt(("armature-empty-state-action", index))
                .max_rect(max)
                .layout(egui::Layout::left_to_right(egui::Align::Min)),
        );
        let inner = action(&mut child);
        self.sizes.push(child.min_rect().size());
        inner
    }
}

/// Lay out items of `sizes` in lines no wider than `width`, with `gap`
/// between items and between lines, each line centred and each item
/// centred down its line. Returns each item's offset from the top-left
/// corner, and the size of all the lines together.
fn centred_lines(sizes: &[egui::Vec2], width: f32, gap: f32) -> (Vec<egui::Pos2>, egui::Vec2) {
    let mut lines: Vec<std::ops::Range<usize>> = Vec::new();
    let mut start = 0;
    let mut used = 0.0;
    for (index, size) in sizes.iter().enumerate() {
        let needed = if index == start {
            size.x
        } else {
            used + gap + size.x
        };
        if index > start && needed > width {
            lines.push(start..index);
            start = index;
            used = size.x;
        } else {
            used = needed;
        }
    }
    if start < sizes.len() {
        lines.push(start..sizes.len());
    }
    let mut places = Vec::with_capacity(sizes.len());
    let mut top = 0.0;
    let mut widest: f32 = 0.0;
    for (number, line) in lines.iter().enumerate() {
        let items = &sizes[line.clone()];
        // A line holds a handful of actions; the count is exact as an f32.
        #[expect(clippy::cast_precision_loss)]
        let gaps = (items.len() - 1) as f32;
        let line_width: f32 = items.iter().map(|size| size.x).sum::<f32>() + gap * gaps;
        let height = items.iter().map(|size| size.y).fold(0.0, f32::max);
        let mut left = ((width - line_width) / 2.0).max(0.0);
        for size in items {
            places.push(egui::pos2(left, top + (height - size.y) / 2.0));
            left += size.x + gap;
        }
        widest = widest.max(line_width);
        top += height;
        if number + 1 < lines.len() {
            top += gap;
        }
    }
    (places, egui::vec2(widest, top))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_that_fit_share_one_centred_line() {
        let sizes = [egui::vec2(100.0, 34.0), egui::vec2(60.0, 34.0)];
        let (places, extent) = centred_lines(&sizes, 300.0, 8.0);
        assert_eq!(places, [egui::pos2(66.0, 0.0), egui::pos2(174.0, 0.0)]);
        assert_eq!(extent, egui::vec2(168.0, 34.0));
    }

    #[test]
    fn actions_wrap_and_each_line_is_centred() {
        let sizes = [
            egui::vec2(100.0, 34.0),
            egui::vec2(100.0, 34.0),
            egui::vec2(60.0, 24.0),
        ];
        let (places, extent) = centred_lines(&sizes, 210.0, 8.0);
        assert_eq!(
            places,
            [
                egui::pos2(1.0, 0.0),
                egui::pos2(109.0, 0.0),
                egui::pos2(75.0, 42.0)
            ],
            "the third wraps, centred on its line"
        );
        assert_eq!(extent, egui::vec2(208.0, 66.0));
    }

    #[test]
    fn an_action_wider_than_the_line_stands_alone_at_its_start() {
        let sizes = [egui::vec2(300.0, 34.0), egui::vec2(50.0, 34.0)];
        let (places, _) = centred_lines(&sizes, 200.0, 8.0);
        assert_eq!(places, [egui::pos2(0.0, 0.0), egui::pos2(75.0, 42.0)]);
        assert_eq!(centred_lines(&[], 200.0, 8.0), (Vec::new(), egui::Vec2::ZERO));
    }
}
