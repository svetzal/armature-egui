//! Armature's combobox field: a text input whose popup lists the options the
//! application gives for the typed words, as the APG Combobox with list
//! autocomplete and manual selection.

use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::foundations::{self, Palette};
use crate::icons::Icon;
use crate::keys;
use crate::modal;
use crate::molecules::{IconButton, announce, field_messages};
use egui::{
    AsIdSalt, Color32, FontId, Galley, Id, IdSalt, Key, Modifiers, Rect, Response, Role, Sense, Ui,
    UiBuilder, Widget, WidgetInfo, accesskit,
};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

/// The most options the popup shows before it scrolls.
const SHOWN_OPTIONS: usize = 8;

/// One option a [`ComboboxField`] offers: the value it stands for, the
/// words that name it, and an optional muted detail line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComboboxOption<K> {
    /// What choosing the option chooses, such as a record's key.
    pub value: K,
    /// The words that name the option, which the input shows once it is
    /// chosen.
    pub words: String,
    /// A muted line beneath the words, which also describes the option to
    /// assistive technology.
    pub detail: Option<String>,
}

impl<K> ComboboxOption<K> {
    /// An option for `value`, named `words`.
    pub fn new(value: K, words: impl Into<String>) -> Self {
        Self {
            value,
            words: words.into(),
            detail: None,
        }
    }

    /// A muted line beneath the option's words.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

/// The application's options for the typed words.
type Options<'a, K> = Box<dyn FnMut(&str) -> Vec<ComboboxOption<K>> + 'a>;

/// A field that chooses one option from those the application gives for
/// the typed words: Armature's `combobox` organism.
///
/// The field's value is `chosen`, never the typed words. Typing opens the
/// popup with the options that `options` gives for the words, in its order;
/// `options` runs each frame while the input has the focus. Down and Up open
/// the popup on the first or last option and then move between options,
/// wrapping; Alt+Down opens it with no option in visual focus and Alt+Up
/// closes it. The focus stays in the input: an option in visual focus is
/// only shown, and is the input's active descendant. Only Enter on an option,
/// or a click on it, chooses it; Tab never does. Enter with the popup open
/// and no option in visual focus closes it; with the popup closed, Enter is
/// reported as [`ComboboxOutput::submitted`] and the focus stays. Escape closes the
/// popup, and on a closed popup empties the input and clears the choice.
///
/// Leaving the field closes the popup; an empty input clears the choice, and
/// otherwise the input shows the chosen option's words again, or empties.
/// The clear button, shown while there are words or a choice, empties the
/// input and clears the choice; it takes clicks but is not a Tab stop. When
/// the options `options` gives change, no option is in visual focus.
///
/// The returned response is the input's, changed only when the choice
/// changes.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::organisms::{ComboboxField, ComboboxOption};
///
/// let customers = [(7, "Ada Lovelace", "Toronto"), (9, "Alan Turing", "Oshawa")];
/// let mut chosen: Option<ComboboxOption<u32>> = None;
/// let field = ComboboxField::new("customer", "Customer", &mut chosen, |words: &str| {
///     let words = words.to_lowercase();
///     customers
///         .iter()
///         .filter(|(_, name, _)| name.to_lowercase().contains(&words))
///         .map(|(key, name, town)| ComboboxOption::new(*key, *name).detail(*town))
///         .collect()
/// });
/// if ui.add(field).changed() {
///     // Save the chosen customer.
/// }
/// # });
/// ```
#[must_use = "add the combobox with `ui.add(field)`"]
pub struct ComboboxField<'a, K> {
    id_salt: IdSalt,
    label: &'a str,
    chosen: &'a mut Option<ComboboxOption<K>>,
    options: Options<'a, K>,
    hint: Option<&'a str>,
    error: Option<&'a str>,
    no_matches: &'a str,
    clear: &'a str,
    count_label: Box<dyn Fn(usize) -> String + 'a>,
}

impl<'a, K: Clone + PartialEq> ComboboxField<'a, K> {
    /// A combobox named `label` that chooses `chosen` from the options
    /// `options` gives for the typed words.
    pub fn new(
        id_salt: impl AsIdSalt,
        label: &'a str,
        chosen: &'a mut Option<ComboboxOption<K>>,
        options: impl FnMut(&str) -> Vec<ComboboxOption<K>> + 'a,
    ) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            chosen,
            options: Box::new(options),
            hint: None,
            error: None,
            no_matches: "No matches",
            clear: "Clear",
            count_label: Box::new(count_label),
        }
    }

    /// Guidance that stays visible beneath the field.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// The validation error to show, or `None` when the value is valid.
    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }

    /// The words the popup shows when there are no options. Default
    /// "No matches".
    pub fn no_matches_label(mut self, words: &'a str) -> Self {
        self.no_matches = words;
        self
    }

    /// The clear button's name. Default "Clear".
    pub fn clear_label(mut self, words: &'a str) -> Self {
        self.clear = words;
        self
    }

    /// The count of options the popup shows, announced politely. Default
    /// "1 result" and "{count} results".
    pub fn count_label(mut self, label: impl Fn(usize) -> String + 'a) -> Self {
        self.count_label = Box::new(label);
        self
    }
}

/// Armature's count of `count` options: "1 result" or "{count} results".
fn count_label(count: usize) -> String {
    if count == 1 {
        "1 result".to_owned()
    } else {
        format!("{count} results")
    }
}

/// What the combobox keeps between frames.
#[derive(Clone, Default)]
struct State {
    /// The words in the input.
    words: String,
    /// The chosen option's words as of last frame, to see the application
    /// set a new choice.
    chosen_words: Option<String>,
    open: bool,
    /// The option in visual focus.
    active: Option<usize>,
    /// The options shown, as their words and details hash.
    fingerprint: u64,
    /// The input's id, known once it has been drawn.
    input: Option<Id>,
    /// Whether the input had the focus at the end of last frame.
    focused: bool,
}

impl State {
    /// Take `options` as the ones shown. When they differ from those
    /// shown before, no option is in visual focus.
    fn show<K>(&mut self, options: &[ComboboxOption<K>]) {
        let mut hasher = DefaultHasher::new();
        for option in options {
            (&option.words, &option.detail).hash(&mut hasher);
        }
        let fingerprint = hasher.finish();
        if fingerprint != self.fingerprint {
            self.fingerprint = fingerprint;
            self.active = None;
        }
    }

    fn close(&mut self) {
        self.open = false;
        self.active = None;
    }

    /// Move visual focus by one option, down or up, opening the popup on
    /// the first or last option, and wrapping.
    fn step(&mut self, count: usize, down: bool) {
        let opening = !self.open;
        self.open = true;
        if count == 0 {
            self.active = None;
            return;
        }
        self.active = Some(match (self.active.filter(|_| !opening), down) {
            (None, true) => 0,
            (None, false) => count - 1,
            (Some(at), true) => (at + 1) % count,
            (Some(at), false) => (at + count - 1) % count,
        });
    }
}

impl<K: Clone + PartialEq> ComboboxField<'_, K> {
    /// Make `option` the choice: the input shows its words and the popup
    /// closes. Returns whether the choice changed.
    fn choose(&mut self, state: &mut State, option: &ComboboxOption<K>) -> bool {
        state.words.clone_from(&option.words);
        state.chosen_words = Some(option.words.clone());
        state.close();
        let changed = self.chosen.as_ref() != Some(option);
        *self.chosen = Some(option.clone());
        changed
    }

    /// Whether there is anything to clear: words or a choice.
    fn clearable(&self, state: &State) -> bool {
        !state.words.is_empty() || self.chosen.is_some()
    }

    /// Clear the choice and the words. Returns whether the choice changed.
    fn clear_choice(&mut self, state: &mut State) -> bool {
        state.words.clear();
        state.chosen_words = None;
        self.chosen.take().is_some()
    }

    /// Act on this frame's keys while the input has the focus, before the
    /// input sees them. Returns whether the choice changed and whether
    /// Enter on the closed popup asked to submit.
    fn keys(&mut self, ui: &Ui, state: &mut State, options: &[ComboboxOption<K>]) -> (bool, bool) {
        let mut changed = false;
        let mut submitted = false;
        for (key, modifiers) in keys::pressed(ui) {
            let alone = modifiers.is_none();
            let alt = modifiers == Modifiers::ALT;
            let mut consume = true;
            match key {
                Key::ArrowDown | Key::ArrowUp if alone => {
                    state.step(options.len(), key == Key::ArrowDown);
                    keys::hold_focus(ui);
                }
                Key::ArrowDown if alt => {
                    state.open = true;
                    state.active = None;
                }
                Key::ArrowUp if alt => state.close(),
                Key::Enter if alone && state.open => {
                    match state.active.and_then(|at| options.get(at)) {
                        Some(option) => changed |= self.choose(state, option),
                        None => state.close(),
                    }
                }
                Key::Enter if alone => submitted = true,
                Key::Escape if alone && state.open => state.close(),
                Key::Escape if alone && self.clearable(state) => {
                    changed |= self.clear_choice(state);
                }
                Key::Home | Key::End | Key::ArrowLeft | Key::ArrowRight => {
                    state.active = None;
                    consume = false;
                }
                _ => consume = false,
            }
            if consume {
                ui.input_mut(|input| input.consume_key(modifiers, key));
            }
        }
        (changed, submitted)
    }

    /// Leave the field: close the popup, and clear the choice if the input
    /// is empty or else show the chosen words again. Returns whether the
    /// choice changed.
    fn leave(&mut self, state: &mut State) -> bool {
        state.close();
        if state.words.is_empty() {
            self.clear_choice(state)
        } else {
            state.words = state.chosen_words.clone().unwrap_or_default();
            false
        }
    }

    /// Show the open popup below `input` and the status that counts its
    /// options. Returns the listbox's id and whether a click chose an
    /// option.
    fn popup(
        &mut self,
        ui: &Ui,
        id: Id,
        state: &mut State,
        options: &[ComboboxOption<K>],
        input: &Response,
        reveal: bool,
    ) -> (Id, bool) {
        let popup = Popup {
            id: id.with("popup"),
            // The field's row: the input and the place of the clear button.
            under: input.rect.with_max_x(
                input.rect.right() + foundations::SPACE_2 + foundations::compact_control(ui),
            ),
            label: self.label,
            options,
            active: state.active,
            reveal,
            no_matches: self.no_matches,
        };
        let (clicked, listbox) = popup.show(ui);
        if let Some(option) = clicked.and_then(|at| options.get(at)) {
            ui.memory_mut(|memory| memory.request_focus(input.id));
            return (listbox, self.choose(state, option));
        }
        let count = if options.is_empty() {
            self.no_matches.to_owned()
        } else {
            (self.count_label)(options.len())
        };
        status(ui, id.with("status"), input.rect, &count);
        (listbox, false)
    }

    /// The label, the row of the input and the clear button, and the hint
    /// and error. Returns the input's response and the clear button's.
    fn field(&self, ui: &mut Ui, state: &mut State) -> (Response, Option<Response>) {
        let p = foundations::palette(ui);
        let clearable = ui.is_enabled() && self.clearable(state);
        ui.vertical(|ui| {
            let label = atoms::label(ui, self.label);
            let row = ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = foundations::SPACE_2;
                // The input keeps its width whether or not the button shows.
                let side = foundations::compact_control(ui);
                let width = (ui.available_width() - side - foundations::SPACE_2).max(0.0);
                let height = foundations::control_height(ui);
                let field = atoms::Input::new(self.id_salt, &mut state.words)
                    .labelled_by(label.id)
                    .invalid(self.error.is_some())
                    .enter_keeps_focus();
                let input = ui.allocate_ui(egui::vec2(width, height), |ui| ui.add(field)).inner;
                let clear =
                    clearable.then(|| ui.add(IconButton::new(self.clear, Icon::X).tab_stop(false)));
                (input, clear)
            });
            field_messages(ui, &[row.inner.0.id], self.hint, self.error, p);
            row.inner
        })
        .inner
    }
}

/// What a [`ComboboxField`] reported in a frame, from
/// [`ComboboxField::show_output`].
#[derive(Debug)]
pub struct ComboboxOutput {
    /// The input's response, changed when the choice changes.
    pub response: Response,
    /// Whether the person pressed Enter on the closed popup, which submits
    /// the form the field is in, as Enter in a text input does.
    pub submitted: bool,
}

impl<K: Clone + PartialEq> Widget for ComboboxField<'_, K> {
    /// Returns the input's response, changed when the choice changes.
    fn ui(self, ui: &mut Ui) -> Response {
        self.show_output(ui).response
    }
}

impl<K: Clone + PartialEq> ComboboxField<'_, K> {
    /// Draw the field. Returns its response and whether Enter asked to
    /// submit.
    pub fn show_output(mut self, ui: &mut Ui) -> ComboboxOutput {
        let id = ui.make_persistent_id(self.id_salt);
        let popup_id = id.with("popup");
        let mut state = ui.data(|data| data.get_temp::<State>(id)).unwrap_or_default();
        let mut changed = false;
        let mut submitted = false;
        let typed_before = state.words.clone();
        // The application can set the choice, and the input then shows it.
        let chosen_words = self.chosen.as_ref().map(|option| option.words.clone());
        if chosen_words != state.chosen_words {
            state.words = chosen_words.clone().unwrap_or_default();
            state.chosen_words = chosen_words;
        }
        // egui drops the focus on Escape. The combobox takes it back when
        // Escape closes the popup or clears, and otherwise lets it pass on.
        let escape = ui.input(|input| input.key_pressed(Key::Escape))
            && (state.open || self.clearable(&state));
        let focused = ui.is_enabled()
            && state.input.is_some_and(|input| {
                let has = ui.memory(|memory| memory.has_focus(input));
                if !has && escape && state.focused {
                    ui.memory_mut(|memory| memory.request_focus(input));
                }
                has || (escape && state.focused)
            });
        let active_before = state.active;
        let mut options = Vec::new();
        if focused {
            options = (self.options)(&state.words);
            state.show(&options);
            let (chose, submits) = self.keys(ui, &mut state, &options);
            changed |= chose;
            submitted = submits;
        }
        let set_by_code = state.words != typed_before;
        let (mut input, clear) = self.field(ui, &mut state);
        let typed = state.words.clone();
        state.input = Some(input.id);
        let mut now = ui.memory(|memory| memory.has_focus(input.id));
        if input.changed() {
            state.open = true;
            state.active = None;
        }
        if input.clicked() {
            state.open = true;
        }
        if clear.as_ref().is_some_and(Response::clicked) {
            changed |= self.clear_choice(&mut state);
            state.close();
            ui.memory_mut(|memory| memory.request_focus(input.id));
            now = true;
        }
        if state.focused && !now {
            let kept = [
                ui.memory(|memory| memory.area_rect(popup_id)),
                clear.map(|clear| clear.rect),
            ];
            if pressed_inside(ui, &kept) {
                // A press on the popup or the clear button takes egui's
                // focus from the input, but is not leaving the field.
                ui.memory_mut(|memory| memory.request_focus(input.id));
                now = true;
            } else {
                changed |= self.leave(&mut state);
            }
        }
        if now && (input.changed() || !focused) {
            options = (self.options)(&state.words);
            state.show(&options);
        }
        let listbox = (state.open && now).then(|| {
            let reveal = state.active != active_before;
            let (list, chose) = self.popup(ui, id, &mut state, &options, &input, reveal);
            changed |= chose;
            list
        });
        let active = state.active.filter(|_| listbox.is_some());
        combobox_node(ui, input.id, listbox, active.map(|at| option_id(popup_id, at)));
        if set_by_code || state.words != typed {
            cursor_to_end(ui, input.id, &state.words);
        }
        state.focused = now;
        ui.data_mut(|data| data.insert_temp(id, state));
        input.flags.remove(egui::response::Flags::CHANGED);
        if changed {
            input.mark_changed();
        }
        ComboboxOutput {
            response: input,
            submitted,
        }
    }
}

/// Put the input's text cursor after `words`, which the combobox set.
fn cursor_to_end(ui: &Ui, input: Id, words: &str) {
    let mut edit = egui::text_edit::TextEditState::load(ui.ctx(), input).unwrap_or_default();
    let end = egui::text::CCursor::new(words.chars().count());
    edit.cursor.set_char_range(Some(egui::text::CCursorRange::one(end)));
    edit.store(ui.ctx(), input);
}

/// Whether this frame's press or click, which egui gives the focus up on,
/// was inside one of `rects`.
fn pressed_inside(ui: &Ui, rects: &[Option<Rect>]) -> bool {
    let origin = ui.input(|input| {
        let pointer = &input.pointer;
        let pressed = pointer.any_pressed() || pointer.any_click();
        pointer
            .press_origin()
            .or_else(|| pressed.then(|| pointer.interact_pos()).flatten())
    });
    origin.is_some_and(|origin| rects.iter().flatten().any(|rect| rect.contains(origin)))
}

/// What assistive technology learns of the input: a combobox with list
/// autocomplete, expanded while it controls the open `listbox`, whose
/// `active` option is its active descendant.
fn combobox_node(ui: &Ui, input: Id, listbox: Option<Id>, active: Option<Id>) {
    ui.ctx().accesskit_node_builder(input, |node| {
        node.set_role(Role::ComboBox);
        node.set_auto_complete(accesskit::AutoComplete::List);
        node.set_has_popup(accesskit::HasPopup::Listbox);
        node.set_expanded(listbox.is_some());
        if let Some(list) = listbox {
            node.push_controlled(list.accesskit_id());
        }
        if let Some(active) = active {
            node.set_active_descendant(active.accesskit_id());
        }
    });
}

/// The id of the option at `index` in the popup `popup`.
fn option_id(popup: Id, index: usize) -> Id {
    popup.with(("option", index))
}

/// A polite status near `under` that announces `words`.
fn status(ui: &Ui, id: Id, under: Rect, words: &str) {
    let rect = Rect::from_min_size(under.left_bottom(), egui::Vec2::splat(1.0));
    ui.interact(rect, id, Sense::hover());
    ui.ctx().accesskit_node_builder(id, |node| {
        announce(node, words);
        node.set_bounds(crate::a11y::bounds(rect));
    });
}

/// The open popup beneath the input.
struct Popup<'o, K> {
    id: Id,
    under: Rect,
    label: &'o str,
    options: &'o [ComboboxOption<K>],
    active: Option<usize>,
    /// Whether to scroll the option in visual focus into view.
    reveal: bool,
    no_matches: &'o str,
}

/// An option's words and detail, each laid out on one line.
struct Row {
    words: Arc<Galley>,
    detail: Option<Arc<Galley>>,
}

impl Row {
    fn of<K>(ui: &Ui, option: &ComboboxOption<K>, p: Palette) -> Self {
        Self {
            words: line(ui, &option.words, foundations::TEXT_BASE, p.ink),
            detail: option
                .detail
                .as_deref()
                .map(|detail| line(ui, detail, foundations::TEXT_SMALL, p.muted)),
        }
    }

    /// How wide the row is: its widest line and the inline padding.
    fn width(&self) -> f32 {
        let detail = self.detail.as_ref().map_or(0.0, |detail| detail.size().x);
        self.words.size().x.max(detail) + foundations::SPACE_3 * 2.0
    }
}

impl<K> Popup<'_, K> {
    /// Draw the popup. Returns the option clicked, if any, and the
    /// listbox's id.
    fn show(&self, ui: &Ui) -> (Option<usize>, Id) {
        let p = foundations::palette(ui);
        let rows: Vec<Row> = self.options.iter().map(|option| Row::of(ui, option, p)).collect();
        let empty = line(ui, self.no_matches, foundations::TEXT_BASE, p.muted);
        let detailed = self.options.iter().any(|option| option.detail.is_some());
        let height = row_height(ui, detailed);
        let width = rows
            .iter()
            .map(Row::width)
            .fold(self.under.width(), f32::max)
            .max(empty.size().x + foundations::SPACE_3 * 2.0);
        // The rows fill the panel, inside its border, which the frame
        // draws outside them.
        let inner = width - foundations::BORDER_WIDTH * 2.0;
        // At most eight rows, so the count is exact as a float.
        #[allow(clippy::cast_precision_loss)]
        let shown = height * rows.len().min(SHOWN_OPTIONS) as f32;
        let area = egui::Area::new(self.id)
            .order(egui::Order::Foreground)
            .fixed_pos(self.under.left_bottom() + egui::vec2(0.0, foundations::SPACE_1))
            .show(ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(p.paper)
                    .stroke(egui::Stroke::new(foundations::BORDER_WIDTH, p.line))
                    .corner_radius(foundations::RADIUS_PANEL)
                    .shadow(modal::shadow(p))
                    .show(ui, |ui| {
                        ui.set_width(inner);
                        let listbox = UiBuilder::new()
                            .accessibility_role(Role::ListBox)
                            .accessibility_label(self.label);
                        ui.scope_with_bounds(listbox, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            if rows.is_empty() {
                                let size = egui::vec2(inner, row_height(ui, false));
                                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                                paint_lines(ui, rect, &empty, None);
                                return (None, ui.unique_id());
                            }
                            let clicked = egui::ScrollArea::vertical()
                                .max_height(shown)
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    let mut clicked = None;
                                    for (index, row) in rows.iter().enumerate() {
                                        if self.option(ui, index, row, height, p) {
                                            clicked = Some(index);
                                        }
                                    }
                                    clicked
                                })
                                .inner;
                            (clicked, ui.unique_id())
                        })
                        .inner
                    })
                    .inner
            });
        area.inner
    }

    /// Draw the option at `index`. Returns whether it was clicked.
    fn option(&self, ui: &mut Ui, index: usize, row: &Row, height: f32, p: Palette) -> bool {
        let option = &self.options[index];
        let size = egui::vec2(ui.available_width(), height);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        // The focus stays in the input: an option takes clicks but is never
        // a Tab stop.
        let response = ui.interact(rect, option_id(self.id, index), Sense::CLICK);
        let active = self.active == Some(index);
        response.widget_info(|| WidgetInfo::labeled(Role::ListBoxOption, true, &option.words));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_selected(active);
            if let Some(detail) = &option.detail {
                node.set_description(detail.as_str());
            }
        });
        if active {
            ui.painter().rect_filled(rect, 0.0, p.selected);
            if self.reveal {
                ui.scroll_to_rect(rect, None);
            }
        } else if response.hovered() {
            ui.painter().rect_filled(rect, 0.0, p.hover);
        }
        paint_lines(ui, rect, &row.words, row.detail.as_ref());
        response.clicked()
    }
}

/// `text` on one line at `size`, Armature's line height tall.
fn line(ui: &Ui, text: &str, size: f32, colour: Color32) -> Arc<Galley> {
    let format = egui::TextFormat {
        font_id: FontId::proportional(size),
        color: colour,
        line_height: Some(size * foundations::LINE_HEIGHT),
        ..Default::default()
    };
    ui.painter()
        .layout_job(egui::text::LayoutJob::single_section(text.to_owned(), format))
}

/// A row's height: a line of base text, and one of small text when the
/// options have details, with space above and below, at least the target
/// size.
fn row_height(ui: &Ui, detailed: bool) -> f32 {
    let mut text = foundations::TEXT_BASE * foundations::LINE_HEIGHT;
    if detailed {
        text += foundations::TEXT_SMALL * foundations::LINE_HEIGHT;
    }
    (text + foundations::SPACE_1 * 2.0).max(foundations::target_size(ui))
}

/// Paint `words`, and `detail` beneath them, centred down `rect` with the
/// row's inline padding.
fn paint_lines(ui: &Ui, rect: Rect, words: &Arc<Galley>, detail: Option<&Arc<Galley>>) {
    let text = words.size().y + detail.map_or(0.0, |detail| detail.size().y);
    let at = egui::pos2(rect.left() + foundations::SPACE_3, rect.center().y - text / 2.0);
    ui.painter().galley(at, words.clone(), Color32::PLACEHOLDER);
    if let Some(detail) = detail {
        let below = at + egui::vec2(0.0, words.size().y);
        ui.painter().galley(below, detail.clone(), Color32::PLACEHOLDER);
    }
}
