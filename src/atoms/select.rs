//! Armature's select atom: one choice from a list that opens.

use super::accessible_name::AccessibleName;
use super::paint::{focus_ring, invalid_stroke, paint_chevron};
use crate::foundations::{self, Palette};
use crate::keys;
use crate::listbox::{SelectOptions, select_options};
use egui::{AsIdSalt, IdSalt, Key, Modifiers, Rect, Response, Role, Sense, Stroke, Ui, accesskit};

/// What a closed select does with a key, or an open one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectKey {
    /// Show the options with this one active.
    Open(usize),
    /// Make this option active.
    Activate(usize),
    /// Choose the active option and close.
    Choose,
    /// Choose the active option, close, and let the key move the focus on.
    Leave,
    /// Close without choosing.
    Close,
    /// Submit the form the select is in, as Enter on a closed native select
    /// does.
    Submit,
}

/// How a select answers one unmodified key, as the WAI-ARIA select-only
/// combobox pattern defines it, or `None` for a key it leaves alone. A
/// select that submits its form takes Enter, while closed, to submit.
fn select_key(
    key: Key,
    open: Option<usize>,
    chosen: usize,
    last: usize,
    submits: bool,
) -> Option<SelectKey> {
    match (open, key) {
        (None, Key::Enter) if submits => Some(SelectKey::Submit),
        (None, Key::ArrowDown | Key::ArrowUp | Key::Enter | Key::Space) => {
            Some(SelectKey::Open(chosen))
        }
        (None, Key::Home) => Some(SelectKey::Open(0)),
        (None, Key::End) => Some(SelectKey::Open(last)),
        (Some(active), Key::ArrowDown) => Some(SelectKey::Activate((active + 1).min(last))),
        (Some(active), Key::ArrowUp) => Some(SelectKey::Activate(active.saturating_sub(1))),
        (Some(_), Key::Home) => Some(SelectKey::Activate(0)),
        (Some(_), Key::End) => Some(SelectKey::Activate(last)),
        (Some(_), Key::Enter | Key::Space) => Some(SelectKey::Choose),
        (Some(_), Key::Tab) => Some(SelectKey::Leave),
        (Some(_), Key::Escape) => Some(SelectKey::Close),
        _ => None,
    }
}

/// A select's open state: the active option while the options show.
#[derive(Clone, Copy, Debug, Default)]
struct SelectState {
    open: Option<usize>,
    choice: Option<usize>,
    submitted: bool,
}

/// Apply this frame's keys to a focused select.
fn select_keys(
    ui: &mut Ui,
    mut state: SelectState,
    chosen: usize,
    last: usize,
    submits: bool,
) -> SelectState {
    for key in keys::pressed_alone(ui) {
        let Some(action) = select_key(key, state.open, chosen, last, submits) else {
            continue;
        };
        if action != SelectKey::Leave {
            ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
            keys::hold_focus(ui);
        }
        match action {
            SelectKey::Open(active) | SelectKey::Activate(active) => state.open = Some(active),
            SelectKey::Choose | SelectKey::Leave => {
                state.choice = state.open;
                state.open = None;
            }
            SelectKey::Close => state.open = None,
            SelectKey::Submit => state.submitted = true,
        }
    }
    state
}

/// A select-only combobox: Armature's `select` atom. One option of several
/// is chosen; the application owns which.
///
/// Name it with a visible [`label`](super::label()) and [`Select::labelled_by`], or with
/// [`Select::accessible_name`] when the design makes its purpose plain. To
/// offer "no choice", make the first option a prompt such as "Choose a
/// group".
///
/// Keyboard, as the WAI-ARIA select-only combobox pattern defines it: the
/// focus stays on the combobox while its options show, and the active option
/// is its active descendant. Closed, Down, Up, Enter and Space open the
/// options at the chosen one, Home and End at the first and last. Open, Up
/// and Down move through them without wrapping, Home and End go to the ends,
/// Enter and Space choose, Escape closes, and Tab chooses and moves on.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{Select, label};
///
/// let mut group = 0;
/// let name = label(ui, "Group");
/// let options = ["Deciduous", "Evergreen"];
/// if let Some(chosen) = Select::new("group", &options, group).labelled_by(name.id).show(ui).inner {
///     group = chosen;
/// }
/// # });
/// ```
#[must_use = "show the select with `Select::show`"]
pub struct Select<'a> {
    id_salt: IdSalt,
    options: &'a [&'a str],
    chosen: usize,
    name: AccessibleName<'a>,
    height: SelectHeight,
    groups: &'a [OptionGroup<'a>],
    fill: bool,
    submits: bool,
    invalid: bool,
}

/// How tall a closed [`Select`] stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectHeight {
    /// One control tall, as in a form.
    Control,
    /// One compact control tall, as in a pagination bar.
    Compact,
}

/// A named run of a select's options, as an HTML `optgroup`.
///
/// In the open list the group's name stands above its options, and
/// assistive technology meets the options inside a group named by it.
/// Options outside every group stand ungrouped where they fall.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionGroup<'a> {
    /// The group's name, shown above its options.
    pub label: &'a str,
    /// The indices of the options in the group, in order.
    pub options: std::ops::Range<usize>,
}

/// What a [`Select`] reported in a frame, from [`Select::show_output`].
#[derive(Debug)]
pub struct SelectOutput {
    /// The select's response.
    pub response: Response,
    /// The option the person chose, when it differs from the chosen one.
    pub choice: Option<usize>,
    /// Whether the person pressed Enter on the closed select to submit it,
    /// which only a [`Select::submits`] select reports.
    pub submitted: bool,
}

impl<'a> Select<'a> {
    /// A select of `options` with the option at index `chosen` chosen.
    pub fn new(id_salt: impl AsIdSalt, options: &'a [&'a str], chosen: usize) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            options,
            chosen,
            name: AccessibleName::None,
            height: SelectHeight::Control,
            groups: &[],
            fill: false,
            submits: false,
            invalid: false,
        }
    }

    /// Mark the select invalid: Armature's error border, and an invalid
    /// state for assistive technology. Pair it with a visible error, as
    /// [`crate::molecules::SelectField`] does.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Name the select by a visible label, such as one from [`label`](super::label()).
    pub fn labelled_by(mut self, label: egui::Id) -> Self {
        self.name = AccessibleName::LabelledBy(label);
        self
    }

    /// Name the select for assistive technology only.
    pub fn accessible_name(mut self, name: &'a str) -> Self {
        self.name = AccessibleName::Words(name);
        self
    }

    /// One compact control tall, as in a pagination bar.
    pub(crate) fn compact(mut self) -> Self {
        self.height = SelectHeight::Compact;
        self
    }

    /// Name runs of the options as groups in the open list.
    pub fn groups(mut self, groups: &'a [OptionGroup<'a>]) -> Self {
        self.groups = groups;
        self
    }

    /// Fill the width the layout gives the select.
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }

    /// Let Enter on the closed select submit it rather than open it, as
    /// Enter submits the form a native select is in. Read the submission from
    /// [`Select::show_output`]. Down, Up and Space still open it.
    pub fn submits(mut self) -> Self {
        self.submits = true;
        self
    }

    /// Draw the select. `inner` is the index the person chose when it
    /// differs from the chosen one.
    pub fn show(self, ui: &mut Ui) -> egui::InnerResponse<Option<usize>> {
        let shown = self.show_output(ui);
        egui::InnerResponse::new(shown.choice, shown.response)
    }

    /// The closed select's size: wide enough for its widest option, or the
    /// whole width when it fills, and one control tall.
    fn size(&self, ui: &Ui, font: &egui::FontId) -> egui::Vec2 {
        let height = match self.height {
            SelectHeight::Control => foundations::control_height(ui),
            SelectHeight::Compact => foundations::compact_control(ui),
        };
        if self.fill {
            return egui::vec2(ui.available_width(), height);
        }
        let widest = self
            .options
            .iter()
            .map(|words| {
                ui.painter()
                    .layout_no_wrap((*words).to_owned(), font.clone(), egui::Color32::PLACEHOLDER)
                    .size()
                    .x
            })
            .fold(0.0, f32::max);
        let inline = foundations::BORDER_WIDTH * 2.0
            + foundations::SPACE_DETAIL
            + foundations::CONTROL_HEIGHT_COMPACT;
        egui::vec2(widest + inline, height)
    }

    /// Draw the select and report everything the person did with it,
    /// including a submission.
    pub fn show_output(self, ui: &mut Ui) -> SelectOutput {
        let p = foundations::palette(ui);
        let id = ui.make_persistent_id(self.id_salt);
        let open_id = id.with("open");
        let last = self.options.len().saturating_sub(1);
        let chosen = self.chosen.min(last);
        let mut state = SelectState {
            open: ui.data(|data| data.get_temp::<usize>(open_id)),
            choice: None,
            submitted: false,
        };
        if ui.memory(|memory| memory.has_focus(id)) {
            keys::keep_page_keys(ui, id);
            state = select_keys(ui, state, chosen, last, self.submits);
        }
        let font = egui::FontId::proportional(foundations::TEXT_CONTROL);
        let (rect, _) = ui.allocate_exact_size(self.size(ui, &font), Sense::hover());
        let response = self.name.apply(ui, ui.interact(rect, id, Sense::click()));
        let shown = state.choice.unwrap_or(chosen);
        if response.clicked() {
            response.request_focus();
            state.open = if state.open.is_some() {
                None
            } else {
                Some(shown)
            };
        }
        if ui.memory(|memory| memory.focused().is_some_and(|focused| focused != id)) {
            state.open = None;
        }
        let words = self.options.get(shown).copied().unwrap_or_default();
        paint_select(ui, &response, words, &font, p);
        if self.invalid {
            ui.painter().rect_stroke(
                rect,
                foundations::RADIUS_BASE,
                invalid_stroke(p),
                egui::StrokeKind::Inside,
            );
        }

        let option_id = |index: usize| id.with(("option", index));
        if let Some(active) = state.open {
            let options = SelectOptions {
                under: rect,
                words: self.options,
                groups: self.groups,
                active,
                shown,
                font: &font,
            };
            let (clicked, area) = select_options(ui, &options, option_id, p);
            if clicked.is_some() {
                state.choice = clicked;
                state.open = None;
                response.request_focus();
            } else if area.clicked_elsewhere() && !response.clicked() {
                state.open = None;
            }
        }

        let value = self.options.get(state.choice.unwrap_or(chosen)).copied().unwrap_or_default();
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_role(Role::ComboBox);
            node.set_value(value);
            node.set_has_popup(accesskit::HasPopup::Listbox);
            node.set_expanded(state.open.is_some());
            if let Some(active) = state.open {
                node.set_active_descendant(option_id(active).accesskit_id());
            }
            if self.invalid {
                node.set_invalid(accesskit::Invalid::True);
            }
        });
        // While the options are open, Escape closes them rather than leaving
        // the select, as egui otherwise would.
        let filter = egui::EventFilter {
            escape: state.open.is_some(),
            ..Default::default()
        };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(id, filter));
        ui.data_mut(|data| match state.open {
            Some(active) => {
                data.insert_temp(open_id, active);
            }
            None => data.remove::<usize>(open_id),
        });
        SelectOutput {
            response,
            choice: state.choice.filter(|index| *index != chosen),
            submitted: state.submitted,
        }
    }
}

/// The closed select: its box, chosen words, chevron and focus ring.
fn paint_select(ui: &Ui, response: &Response, words: &str, font: &egui::FontId, p: Palette) {
    let rect = response.rect;
    let painter = ui.painter();
    let border = if response.hovered() {
        p.accent
    } else {
        p.control_border
    };
    painter.rect(
        rect,
        foundations::RADIUS_BASE,
        p.paper,
        Stroke::new(foundations::BORDER_WIDTH, border),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.left_center() + egui::vec2(foundations::BORDER_WIDTH + foundations::SPACE_DETAIL, 0.0),
        egui::Align2::LEFT_CENTER,
        words,
        font.clone(),
        p.ink,
    );
    chevron(ui, rect, p.muted);
    focus_ring(ui, response, p);
}

/// Armature's select chevron: two edges of a small square turned 45
/// degrees, 16 points in from the trailing edge of `rect`.
fn chevron(ui: &Ui, rect: Rect, colour: egui::Color32) {
    let size = foundations::CHEVRON_SIZE;
    let centre = egui::pos2(
        rect.right() - foundations::SPACE_4 - size / 2.0,
        rect.center().y - size * 0.75 + size / 2.0,
    );
    paint_chevron(ui.painter(), centre, egui::Vec2::DOWN, colour);
}
