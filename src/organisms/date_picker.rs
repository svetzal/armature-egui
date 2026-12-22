//! Armature's date picker: a date field with a calendar button that opens a
//! [`Calendar`] in a dialog, as the APG Date Picker Dialog.

use super::calendar::{Calendar, CalendarWords, Shown};
use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::dates::{self, Date, Month, Weekday};
use crate::foundations;
use crate::icons::Icon;
use crate::modal;
use crate::molecules::{self, IconButton};
use egui::{AsIdSalt, Id, IdSalt, Key, Modifiers, Response, Role, Ui, Widget, accesskit};

/// A date field whose calendar button opens a calendar in a dialog:
/// Armature's `date_picker` organism.
///
/// The field edits `value` as a date, `YYYY-MM-DD`, part by part, as
/// [`atoms::InputType::Date`]; the input and the calendar button are its Tab
/// stops. Enter, Space or a click on the button opens the dialog below the
/// input, with the focus on the input's date, else today, in its month; a
/// date in a month with no day from [`DatePicker::min`] to
/// [`DatePicker::max`] gives way to the nearer bound. In the dialog the
/// calendar's keys apply, and Tab and Shift+Tab wrap between its month
/// buttons and its grid. Choosing a day sets `value`, closes the dialog and
/// returns the focus to the button; the response is changed, as when the
/// date is typed. Escape closes the dialog without a change and returns the
/// focus to the button. A click outside closes it without a change and
/// leaves the focus where the click put it.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # armature_egui::dates::set_today(ui.ctx(), armature_egui::dates::Date::new(2028, 3, 15));
/// use armature_egui::dates::Date;
/// use armature_egui::organisms::DatePicker;
///
/// let mut due = String::new();
/// let picker = DatePicker::new("due", "Due date", &mut due)
///     .min(Date::new(2027, 3, 5).unwrap())
///     .max(Date::new(2027, 6, 20).unwrap());
/// if ui.add(picker).changed() {
///     // Save the new due date.
/// }
/// # });
/// ```
#[must_use = "add the date picker with `ui.add(picker)`"]
pub struct DatePicker<'a> {
    id_salt: IdSalt,
    label: &'a str,
    value: &'a mut String,
    min: Option<Date>,
    max: Option<Date>,
    hint: Option<&'a str>,
    error: Option<&'a str>,
    week_start: Weekday,
    words: CalendarWords<'a>,
    choose: &'a str,
}

impl<'a> DatePicker<'a> {
    /// A date picker named `label` that edits `value`.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str, value: &'a mut String) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            value,
            min: None,
            max: None,
            hint: None,
            error: None,
            week_start: Weekday::Sunday,
            words: CalendarWords::ENGLISH,
            choose: "Choose date",
        }
    }

    /// The first date that can be typed or chosen.
    pub fn min(mut self, min: Date) -> Self {
        self.min = Some(min);
        self
    }

    /// The last date that can be typed or chosen.
    pub fn max(mut self, max: Date) -> Self {
        self.max = Some(max);
        self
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

    /// The day each week of the calendar starts on. Default Sunday.
    pub fn week_starts_on(mut self, day: Weekday) -> Self {
        self.week_start = day;
        self
    }

    /// The calendar's words, as [`Calendar::words`]. Default
    /// [`CalendarWords::ENGLISH`].
    pub fn words(mut self, words: CalendarWords<'a>) -> Self {
        self.words = words;
        self
    }

    /// The name of the calendar button and the dialog. Default
    /// "Choose date".
    pub fn choose_label(mut self, words: &'a str) -> Self {
        self.choose = words;
        self
    }
}

/// An open dialog, kept between frames.
#[derive(Clone, Copy)]
struct Open {
    /// The month the calendar shows.
    shown: Month,
    /// The day the focus moves to, until it has it.
    focus: Option<Date>,
}

impl DatePicker<'_> {
    /// The label, the row of the input and the calendar button, and the
    /// hint and error. Returns the input's and the button's responses.
    fn field(&mut self, ui: &mut Ui, button_id: Id) -> (Response, Response) {
        let p = foundations::palette(ui);
        let (min, max) = (self.min.map(|d| d.to_string()), self.max.map(|d| d.to_string()));
        ui.vertical(|ui| {
            let label = atoms::label(ui, self.label);
            let row = ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = foundations::SPACE_2;
                // The input takes the row but for the button.
                let side = foundations::compact_control(ui);
                let width = (ui.available_width() - side - foundations::SPACE_2).max(0.0);
                let height = foundations::control_height(ui);
                let mut field = atoms::Input::new(self.id_salt, &mut *self.value)
                    .input_type(atoms::InputType::Date)
                    .labelled_by(label.id)
                    .invalid(self.error.is_some());
                if let Some(min) = &min {
                    field = field.min(min);
                }
                if let Some(max) = &max {
                    field = field.max(max);
                }
                let input = ui.allocate_ui(egui::vec2(width, height), |ui| ui.add(field)).inner;
                let button = ui.add(IconButton::new(self.choose, Icon::Calendar).id(button_id));
                (input, button)
            });
            molecules::field_messages(ui, &[row.inner.0.id], self.hint, self.error, p);
            row.inner
        })
        .inner
    }

    /// The dialog below `input`, holding the calendar. Returns what the
    /// calendar did and the dialog's response.
    fn dialog(&self, ui: &Ui, id: Id, input: &Response, state: &mut Open) -> (Shown, Response) {
        let p = foundations::palette(ui);
        let mut selected = Date::parse(self.value);
        let mut calendar = Calendar::new(id.with("calendar"), &mut state.shown, &mut selected)
            .week_starts_on(self.week_start)
            .words(self.words);
        if let Some(min) = self.min {
            calendar = calendar.min(min);
        }
        if let Some(max) = self.max {
            calendar = calendar.max(max);
        }
        let focus = state.focus;
        let area = egui::Area::new(id.with("area"))
            .order(egui::Order::Foreground)
            .fixed_pos(input.rect.left_bottom() + egui::vec2(0.0, foundations::SPACE_1))
            .show(ui.ctx(), |ui| {
                let dialog = egui::UiBuilder::new()
                    .accessibility_role(Role::Dialog)
                    .accessibility_label(self.choose);
                ui.scope_with_bounds(dialog, |ui| {
                    ui.ctx().accesskit_node_builder(ui.unique_id(), accesskit::Node::set_modal);
                    egui::Frame::new()
                        .fill(p.paper)
                        .stroke(egui::Stroke::new(foundations::BORDER_WIDTH, p.line))
                        .corner_radius(foundations::RADIUS_PANEL)
                        .inner_margin(foundations::margin(foundations::SPACE_3))
                        .shadow(modal::shadow(p))
                        .show(ui, |ui| calendar.show_in_dialog(ui, focus))
                        .inner
                })
                .inner
            });
        if area.inner.focused.is_some() {
            state.focus = None;
        }
        (area.inner, area.response)
    }
}

impl Widget for DatePicker<'_> {
    /// Returns the input's response, changed when a day is chosen.
    fn ui(mut self, ui: &mut Ui) -> Response {
        let id = ui.make_persistent_id(self.id_salt);
        let button_id = id.with("open");
        let open_id = id.with("dialog");
        let mut open = ui.data(|data| data.get_temp::<Open>(open_id));
        if open.is_some() && escape(ui) {
            open = None;
            ui.memory_mut(|memory| memory.request_focus(button_id));
        }
        let (mut input, button) = self.field(ui, button_id);
        if button.clicked() {
            // The button opens the dialog, and closes it as a popover's
            // invoker does.
            open = if open.is_some() {
                None
            } else {
                let start = Date::parse(self.value).unwrap_or_else(|| dates::today(ui.ctx()));
                Some(Open {
                    shown: Month::of(start),
                    focus: Some(start),
                })
            };
        }
        if let Some(mut state) = open {
            let (shown, dialog) = self.dialog(ui, id, &input, &mut state);
            open = Some(state);
            if let Some(day) = shown.chosen {
                *self.value = day.to_string();
                input.mark_changed();
                open = None;
                ui.memory_mut(|memory| memory.request_focus(button_id));
            } else if dialog.clicked_elsewhere() && !button.clicked() {
                open = None;
            }
        }
        ui.ctx().accesskit_node_builder(button_id, |node| {
            node.set_has_popup(accesskit::HasPopup::Dialog);
            node.set_expanded(open.is_some());
        });
        ui.data_mut(|data| {
            if let Some(state) = open {
                data.insert_temp(open_id, state);
            } else {
                data.remove::<Open>(open_id);
            }
        });
        input
    }
}

/// Whether Escape was pressed this frame, which the dialog takes so that
/// nothing around it closes too.
fn escape(ui: &Ui) -> bool {
    ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape))
}
