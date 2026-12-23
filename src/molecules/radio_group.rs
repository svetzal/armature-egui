//! A group of radios, in a list or as cards.

use super::check_row::{Mark, check_row, paint_radio};
use super::field_parts::field_messages;
use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::foundations::{self, Palette};
use crate::keys;
use egui::{Key, Rect, Response, RichText, Role, Sense, Stroke, Ui, Widget, WidgetInfo, accesskit};

/// One choice in a [`RadioGroup`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RadioOption<'a> {
    /// The words that name the radio.
    pub label: &'a str,
    /// Whether the radio is disabled: muted, skipped by the arrow keys and
    /// never checked by a click.
    pub disabled: bool,
    /// One line under the label that explains the choice, in small muted
    /// words; it describes the radio.
    pub description: Option<&'a str>,
}

impl<'a> RadioOption<'a> {
    /// An enabled choice named `label`.
    pub const fn new(label: &'a str) -> Self {
        Self {
            label,
            disabled: false,
            description: None,
        }
    }

    /// A disabled choice named `label`.
    pub const fn disabled(label: &'a str) -> Self {
        Self {
            label,
            disabled: true,
            description: None,
        }
    }

    /// The choice with `words` under its label, explaining it.
    #[must_use]
    pub const fn description(mut self, words: &'a str) -> Self {
        self.description = Some(words);
        self
    }
}

/// How a [`RadioGroup`] lays out its options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RadioLayout {
    /// One radio per row.
    #[default]
    List,
    /// Each option a card holding its radio, label and description, in
    /// equal columns at least [`foundations::LAYOUT_MIN_WIDTH`] wide,
    /// stacking one per row when the row is narrower. A click anywhere on a
    /// card checks its radio.
    Cards,
}

/// A choice of one among a few options, with a legend, hint and error:
/// Armature's `radio_group` molecule, the WAI-ARIA Radio Group pattern.
///
/// The legend names the group, above one radio per row in the order given.
/// The application owns which radio is checked, `None` for none yet. The
/// group is one Tab stop, on the checked radio; with none checked, Tab lands
/// on the first and Shift+Tab on the last. Down and Right move to the next
/// radio and check it, Up and Left to the previous one, wrapping at the
/// ends and skipping disabled radios. Space checks the focused radio, and a
/// click on a radio or its label checks it. The hint and error sit beneath
/// the radios and describe the group; every radio reports itself invalid
/// while the group has an error. In a disabled [`Ui`] every radio is
/// disabled.
///
/// An option can have a [`RadioOption::description`], one line under its
/// label that describes its radio. [`RadioGroup::layout`] with
/// [`RadioLayout::Cards`] draws each option as a card, for choices whose
/// descriptions need comparing: paper in a line border, the selected
/// surface in the selected cue's border while checked, with the focus ring
/// around the card. The keys are the same.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::{RadioGroup, RadioOption};
///
/// let options = [RadioOption::new("Standard"), RadioOption::new("Express")];
/// let mut delivery = Some(0);
/// if ui.add(RadioGroup::new("Delivery", &options, &mut delivery)).changed() {
///     // Apply the new choice.
/// }
/// # });
/// ```
#[must_use = "add the group with `ui.add(group)`"]
pub struct RadioGroup<'a> {
    legend: &'a str,
    options: &'a [RadioOption<'a>],
    checked: &'a mut Option<usize>,
    hint: Option<&'a str>,
    error: Option<&'a str>,
    layout: RadioLayout,
}

impl<'a> RadioGroup<'a> {
    /// A group named `legend` of `options`, with `checked` the index of the
    /// checked radio.
    pub fn new(
        legend: &'a str,
        options: &'a [RadioOption<'a>],
        checked: &'a mut Option<usize>,
    ) -> Self {
        Self {
            legend,
            options,
            checked,
            hint: None,
            error: None,
            layout: RadioLayout::List,
        }
    }

    /// How the options are laid out. Default [`RadioLayout::List`].
    pub fn layout(mut self, layout: RadioLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Guidance that stays visible beneath the radios.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// The validation error to show, or `None` when the choice is valid.
    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }
}

impl RadioGroup<'_> {
    /// The focused radio, and the radio the arrow keys pressed this frame
    /// move to and check, if any. Only `usable` radios are reached.
    fn arrow_keys(
        &self,
        ui: &Ui,
        usable: impl Fn(usize) -> bool,
        radio_id: impl Fn(usize) -> egui::Id,
    ) -> (Option<usize>, Option<usize>) {
        let focused = ui.memory(|memory| {
            (0..self.options.len()).find(|index| memory.has_focus(radio_id(*index)))
        });
        let mut chosen = None;
        if let Some(from) = focused {
            for key in keys::pressed_alone(ui) {
                let forward = match key {
                    Key::ArrowDown | Key::ArrowRight => true,
                    Key::ArrowUp | Key::ArrowLeft => false,
                    _ => continue,
                };
                let at = chosen.unwrap_or(from);
                if let Some(next) = radio_step(self.options.len(), at, forward, &usable) {
                    chosen = Some(next);
                }
                keys::hold_focus(ui);
            }
            if let Some(next) = chosen {
                ui.memory_mut(|memory| memory.request_focus(radio_id(next)));
            }
        }
        (focused, chosen)
    }
}

/// Report a radio's role, state, invalidity and description, and whether a
/// click or Space checked it now.
fn finish_radio(ui: &Ui, choice: &RadioChoice<'_>, usable: bool, mut response: Response) -> bool {
    let option = choice.option;
    response.widget_info(|| {
        WidgetInfo::selected(Role::RadioButton, usable, choice.checked, option.label)
    });
    ui.ctx().accesskit_node_builder(response.id, |node| {
        if choice.invalid {
            node.set_invalid(accesskit::Invalid::True);
        }
        if let Some(description) = option.description {
            node.set_description(description);
        }
    });
    // Space checks the focused radio; Enter does not.
    if response.has_focus() && ui.input(|input| input.key_pressed(Key::Enter)) {
        response.flags.remove(egui::response::Flags::FAKE_PRIMARY_CLICKED);
    }
    let clicked = response.clicked();
    if clicked {
        response.request_focus();
    }
    clicked
}

impl Widget for RadioGroup<'_> {
    /// Returns the group's response; it reports a change when the person
    /// checks another radio.
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        let group = egui::UiBuilder::new()
            .accessibility_role(Role::RadioGroup)
            .layout(egui::Layout::top_down(egui::Align::Min));
        let shown = ui.scope_with_bounds(group, |ui| {
            ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
            let legend = ui.add(egui::Label::new(
                RichText::new(self.legend)
                    .font(foundations::emphasis(ui, foundations::TEXT_BASE))
                    .line_height(Some(foundations::TEXT_BASE * foundations::LINE_HEIGHT))
                    .color(p.ink),
            ));
            ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
                node.push_labelled_by(legend.id.accesskit_id());
            });
            let enabled = ui.is_enabled();
            let usable = |index: usize| enabled && !self.options[index].disabled;
            let group_id = ui.unique_id();
            let radio_id = |index: usize| group_id.with(("armature-radio", index));
            let (focused, mut chosen) = self.arrow_keys(ui, usable, radio_id);
            // The group's Tab stops: the focused radio, else the checked one,
            // else the first and the last usable radios.
            let first = (0..self.options.len()).find(|index| usable(*index));
            let last = (0..self.options.len()).rev().find(|index| usable(*index));
            let current = (*self.checked).filter(|index| usable(*index));
            let stops: Vec<usize> = match chosen.or(focused).or(current) {
                Some(stop) => vec![stop],
                None => first.into_iter().chain(last).collect(),
            };
            let invalid = self.error.is_some();
            let sense_of = |index: usize| {
                if stops.contains(&index) {
                    Sense::click()
                } else {
                    Sense::CLICK
                }
            };
            let plain = self.layout == RadioLayout::List
                && self.options.iter().all(|option| option.description.is_none());
            // Draw option `index`, in `card` when it is one, and note it
            // when it is checked now.
            let mut add = |ui: &mut Ui, index: usize, card: Option<Rect>| {
                let option = &self.options[index];
                let checked = chosen.or(*self.checked) == Some(index);
                let choice = RadioChoice {
                    option,
                    id: radio_id(index),
                    sense: sense_of(index),
                    checked,
                    invalid,
                };
                let response = ui
                    .add_enabled_ui(usable(index), |ui| match card {
                        Some(rect) => choice.card(ui, rect, p),
                        None if plain => {
                            let interact = Some((choice.id, choice.sense));
                            check_row(ui, option.label, Mark::Radio, checked, invalid, p, interact)
                        }
                        None => choice.row(ui, p),
                    })
                    .inner;
                if finish_radio(ui, &choice, usable(index), response) {
                    chosen = Some(index);
                }
            };
            if self.layout == RadioLayout::Cards {
                let height = |ui: &Ui, index: usize, width: f32| {
                    RadioChoice::card_height(&self.options[index], ui, width)
                };
                card_grid(ui, self.options.len(), height, |ui, index, rect| {
                    add(ui, index, Some(rect));
                });
            } else {
                for index in 0..self.options.len() {
                    add(ui, index, None);
                }
            }
            field_messages(ui, &[group_id], self.hint, self.error, p);
            let changed = chosen.is_some_and(|index| *self.checked != Some(index));
            if let Some(index) = chosen {
                *self.checked = Some(index);
            }
            changed
        });
        let mut response = shown.response;
        if shown.inner {
            response.mark_changed();
        }
        response
    }
}

/// Place `count` cards in rows of equal columns at least
/// [`foundations::LAYOUT_MIN_WIDTH`] wide, as many as fit and no more than
/// there are cards, `space-2` apart. Each card in a row is as tall as the
/// tallest one's `height` at the column's width; `draw` draws card `index`
/// in its rect.
fn card_grid(
    ui: &mut Ui,
    count: usize,
    height: impl Fn(&Ui, usize, f32) -> f32,
    mut draw: impl FnMut(&mut Ui, usize, Rect),
) {
    let width = ui.available_width();
    let gap = foundations::SPACE_2;
    let fit = ((width + gap) / (foundations::LAYOUT_MIN_WIDTH + gap)).floor();
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a column count is small and at least 1"
    )]
    let columns = (fit.max(1.0) as usize).min(count.max(1));
    #[allow(clippy::cast_precision_loss, reason = "a column count is small")]
    let across = columns as f32;
    let card_width = (width - gap * (across - 1.0)) / across;
    let indices: Vec<usize> = (0..count).collect();
    for row in indices.chunks(columns) {
        let tallest = row.iter().map(|index| height(ui, *index, card_width)).fold(0.0, f32::max);
        let top = ui.cursor().min;
        for (column, index) in row.iter().enumerate() {
            #[allow(clippy::cast_precision_loss, reason = "a column is small")]
            let left = top.x + (card_width + gap) * column as f32;
            let rect =
                Rect::from_min_size(egui::pos2(left, top.y), egui::vec2(card_width, tallest));
            draw(ui, *index, rect);
        }
        ui.allocate_rect(Rect::from_min_size(top, egui::vec2(width, tallest)), Sense::hover());
    }
}

/// `option`'s label and description laid out to `width`: the label's
/// emphasised words, muted when disabled, and the description's small muted
/// words.
fn words_of(
    option: &RadioOption<'_>,
    ui: &Ui,
    width: f32,
    p: Palette,
) -> (foundations::TextBlock, Option<foundations::TextBlock>) {
    let ink = if ui.is_enabled() { p.ink } else { p.muted };
    let font = foundations::emphasis(ui, foundations::TEXT_BASE);
    let label = foundations::text_block(ui, option.label, font, ink, width);
    let small = egui::FontId::proportional(foundations::TEXT_SMALL);
    let description = option
        .description
        .map(|words| foundations::text_block(ui, words, small, p.muted, width));
    (label, description)
}

/// One option of a [`RadioGroup`] with a description or in a card, and how
/// it is drawn.
struct RadioChoice<'o> {
    option: &'o RadioOption<'o>,
    id: egui::Id,
    sense: Sense,
    checked: bool,
    invalid: bool,
}

impl RadioChoice<'_> {
    /// The label and description laid out to `width`, and their colours.
    fn words(
        &self,
        ui: &Ui,
        width: f32,
        p: Palette,
    ) -> (foundations::TextBlock, Option<foundations::TextBlock>) {
        words_of(self.option, ui, width, p)
    }

    /// The room before the label: the radio and its margins.
    fn lead() -> f32 {
        let (control, inset, _) = Mark::Radio.geometry();
        inset + control.x + Mark::Radio.gap()
    }

    /// Draw the radio, label and description from `at`, in a row
    /// `height` tall, with words `width` wide.
    fn paint(&self, ui: &Ui, at: egui::Pos2, height: f32, width: f32, p: Palette) {
        let (control, inset, shift) = Mark::Radio.geometry();
        let (label, description) = self.words(ui, width, p);
        let lines = label.height + description.as_ref().map_or(0.0, |block| block.height);
        let top = at.y + (height - lines).max(0.0) / 2.0;
        // The radio is centred on the label's first line.
        let radio_centre =
            egui::pos2(at.x + inset + control.x / 2.0, top + label.height / 2.0 + shift);
        let area = Rect::from_center_size(radio_centre, control);
        let painter = atoms::full_opacity(ui);
        paint_radio(&painter, area, self.checked, ui.is_enabled(), self.invalid, p);
        let words_left = at.x + Self::lead();
        let ink = if ui.is_enabled() { p.ink } else { p.muted };
        painter.galley(egui::pos2(words_left, top), label.galley, ink);
        if let Some(block) = description {
            painter.galley(egui::pos2(words_left, top + label.height), block.galley, p.muted);
        }
    }

    /// The option as a row in a list: the radio and label, the description
    /// under the label, at least a target tall.
    fn row(&self, ui: &mut Ui, p: Palette) -> Response {
        let width = (ui.available_width() - Self::lead()).max(0.0);
        let (label, description) = self.words(ui, width, p);
        let used = label
            .galley
            .size()
            .x
            .max(description.as_ref().map_or(0.0, |block| block.galley.size().x));
        let lines = label.height + description.as_ref().map_or(0.0, |block| block.height);
        let height = lines.max(foundations::target_size(ui));
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(Self::lead() + used, height), Sense::hover());
        let response = ui.interact(rect, self.id, self.sense);
        self.paint(ui, rect.min, height, width, p);
        if response.has_focus() {
            let (control, inset, shift) = Mark::Radio.geometry();
            let top = rect.top() + (height - lines).max(0.0) / 2.0;
            let centre =
                egui::pos2(rect.left() + inset + control.x / 2.0, top + label.height / 2.0 + shift);
            atoms::focus_outline(
                ui,
                Rect::from_center_size(centre, control),
                control.y / 2.0,
                p.focus,
            );
        }
        response
    }

    /// The height of `option`'s card `width` wide.
    fn card_height(option: &RadioOption<'_>, ui: &Ui, width: f32) -> f32 {
        let p = foundations::palette(ui);
        let inside = Self::card_inside(width);
        let (label, description) = words_of(option, ui, (inside - Self::lead()).max(0.0), p);
        let lines = label.height + description.map_or(0.0, |block| block.height);
        lines.max(foundations::target_size(ui))
            + 2.0 * (foundations::SPACE_3 + foundations::BORDER_WIDTH)
    }

    /// The width inside a card `width` wide.
    fn card_inside(width: f32) -> f32 {
        width - 2.0 * (foundations::SPACE_3 + foundations::BORDER_WIDTH)
    }

    /// The option as a card filling `rect`: a click anywhere on it checks
    /// its radio, and the focus ring goes around it.
    fn card(&self, ui: &mut Ui, rect: Rect, p: Palette) -> Response {
        let response = ui.interact(rect, self.id, self.sense);
        let enabled = ui.is_enabled();
        let (fill, border) = if !enabled {
            (p.canvas, p.line)
        } else if self.checked {
            (p.selected, p.selected_cue)
        } else if response.hovered() {
            (p.hover, p.line)
        } else {
            (p.paper, p.line)
        };
        let painter = atoms::full_opacity(ui);
        if enabled {
            painter.rect(
                rect,
                foundations::RADIUS_PANEL,
                fill,
                Stroke::new(foundations::BORDER_WIDTH, border),
                egui::StrokeKind::Inside,
            );
        } else {
            painter.rect_filled(rect, foundations::RADIUS_PANEL, fill);
            atoms::dashed_rounded(&painter, rect, foundations::RADIUS_PANEL, border);
        }
        let pad = foundations::SPACE_3 + foundations::BORDER_WIDTH;
        let inside = Self::card_inside(rect.width());
        let (label, description) = self.words(ui, (inside - Self::lead()).max(0.0), p);
        let lines = label.height + description.map_or(0.0, |block| block.height);
        // The card's contents start at its top, as tall as a target at
        // least.
        let height = lines.max(foundations::target_size(ui));
        self.paint(
            ui,
            rect.min + egui::vec2(pad, pad),
            height,
            (inside - Self::lead()).max(0.0),
            p,
        );
        if response.has_focus() {
            atoms::focus_outline(ui, rect, foundations::RADIUS_PANEL, p.focus);
        }
        response
    }
}

/// The radio after `from`, or before it when not `forward`, among `count`,
/// skipping those that are not `usable` and wrapping at the ends; `None`
/// when no other radio is usable.
fn radio_step(
    count: usize,
    from: usize,
    forward: bool,
    usable: impl Fn(usize) -> bool,
) -> Option<usize> {
    (1..count)
        .map(|offset| {
            if forward {
                (from + offset) % count
            } else {
                (from + count - offset) % count
            }
        })
        .find(|index| usable(*index))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_radio_step_skips_unusable_radios_and_wraps() {
        let usable = |index: usize| index != 2;
        assert_eq!(super::radio_step(4, 1, true, usable), Some(3));
        assert_eq!(super::radio_step(4, 3, true, usable), Some(0));
        assert_eq!(super::radio_step(4, 0, false, usable), Some(3));
        assert_eq!(super::radio_step(4, 3, false, usable), Some(1));
        assert_eq!(super::radio_step(1, 0, true, |_| true), None, "a lone radio has no other");
    }
}
