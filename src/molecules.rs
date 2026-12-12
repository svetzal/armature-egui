//! Page headings, fields, feedback, choices, rows and empty states composed
//! from atoms.
//!
//! The application owns every value these show: text, selection and theme.
//! Each molecule reports what the person did and changes nothing else.

use crate::a11y::BoundedScope as _;
use crate::atoms::{self, Tone};
use crate::foundations::{self, Palette};
use crate::icons::{self, Icon};
use crate::keys;
use crate::modal::{self, DialogFocus, Initial};
use egui::text::LayoutJob;
use egui::{
    AsIdSalt, Color32, FontId, IdSalt, Key, Rect, Response, RichText, Role, Sense, Stroke,
    ThemePreference, Ui, Widget, WidgetInfo, accesskit,
};

pub use crate::table::{Column as TableHeading, TableDetail, TableFrame};

mod breadcrumb;
pub use breadcrumb::Breadcrumb;
mod identifier;
pub use identifier::{Identifier, IdentifierWords};
mod message;
pub use message::{Message, message_marker};
mod slider;
pub use slider::SliderField;
mod step_list;
pub use step_list::{StepList, StepListState, StepListStatus, StepListSteps, StepListWords};
mod trace;
pub use trace::{StepState, Trace, TraceSteps};

/// A square, icon-only action with a required name: Armature's
/// `icon_button` molecule.
///
/// `label` names the button for assistive technology and shows as its hover
/// text; the glyph is decorative. It is one compact control square, with the
/// same variants, keys and disabled treatment as [`atoms::Button`]. Set
/// [`IconButton::pressed`] to make it a toggle: a pressed button reports its
/// toggled state and shows the selected surface with a marker bar along its
/// lower edge, so the state does not rest on colour.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::icons::Icon;
/// use armature_egui::molecules::IconButton;
///
/// let mut shown = false;
/// if ui.add(IconButton::new("Add example", Icon::Plus)).clicked() {}
/// if ui.add(IconButton::new("Show hidden items", Icon::Eye).pressed(shown)).clicked() {
///     shown = !shown;
/// }
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use = "add the button with `ui.add(icon_button)`"]
pub struct IconButton<'a> {
    button: atoms::Button<'a>,
}

impl<'a> IconButton<'a> {
    /// A secondary icon button showing `icon`, an [`Icon`] or the
    /// application's own [`crate::icons::Glyph`], named `label`.
    pub fn new(label: &'a str, icon: impl Into<crate::icons::Glyph<'a>>) -> Self {
        Self {
            button: atoms::Button::new(label)
                .variant(atoms::ButtonVariant::Secondary)
                .icon(icon)
                .icon_only(),
        }
    }

    /// The button's emphasis. Default [`atoms::ButtonVariant::Secondary`].
    pub fn variant(mut self, variant: atoms::ButtonVariant) -> Self {
        self.button = self.button.variant(variant);
        self
    }

    /// Make the button a toggle, pressed or not. Leave it unset for an
    /// ordinary action.
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.button = self.button.pressed(pressed);
        self
    }

    /// While `held`, draw the disabled treatment and report the button
    /// disabled, but keep it a Tab stop that does nothing: for a control the
    /// contract keeps focusable when it is disabled.
    pub(crate) fn held_disabled(mut self, held: bool) -> Self {
        if held {
            self.button = self.button.held_disabled();
        }
        self
    }

    /// Give the button a known id, so its owner can move the focus to it.
    pub(crate) fn id(mut self, id: egui::Id) -> Self {
        self.button = self.button.id(id);
        self
    }

    /// Let the button be dragged as well as clicked.
    pub(crate) fn draggable(mut self) -> Self {
        self.button = self.button.draggable();
        self
    }

    /// The size the button takes.
    pub(crate) fn size(&self, ui: &Ui) -> egui::Vec2 {
        self.button.size(ui)
    }

    /// Whether Tab can reach the button, as [`atoms::Button`]'s.
    pub(crate) fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.button = self.button.tab_stop(tab_stop);
        self
    }
}

impl Widget for IconButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.add(self.button)
    }
}

/// The words of a [`page_heading`]: its title and optional context.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "pass the heading to `page_heading`"]
pub struct PageHeading<'a> {
    /// The page's title, exposed as a level 1 heading.
    pub title: &'a str,
    /// Context above the title, drawn as an [`atoms::eyebrow`].
    pub eyebrow: Option<&'a str>,
    /// A muted sentence beneath the title.
    pub description: Option<&'a str>,
}

impl<'a> PageHeading<'a> {
    /// A heading with only a title.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            eyebrow: None,
            description: None,
        }
    }

    /// Context above the title.
    pub fn eyebrow(mut self, eyebrow: &'a str) -> Self {
        self.eyebrow = Some(eyebrow);
        self
    }

    /// A muted sentence beneath the title.
    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }
}

/// A page's title, with an optional eyebrow and description, and its actions.
///
/// The title is exposed to assistive technology as a level 1 heading; the
/// eyebrow adds context and is not a heading. `actions` draws the page's
/// actions or status at the trailing edge, and its value is returned. Pass
/// `|_| ()` for a page without actions.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{self, ButtonVariant};
/// use armature_egui::molecules::{PageHeading, page_heading};
///
/// let heading = PageHeading::new("Overview").eyebrow("Library");
/// let add = page_heading(ui, &heading, |ui| {
///     atoms::button(ui, "Add record", ButtonVariant::Primary).clicked()
/// });
/// # let _ = add;
/// # });
/// ```
pub fn page_heading<R>(
    ui: &mut Ui,
    heading: &PageHeading<'_>,
    actions: impl FnOnce(&mut Ui) -> R,
) -> R {
    page_heading_title(ui, heading, actions).1
}

/// Draw a [`page_heading`] and return its title's response with what the
/// actions returned. The title takes the focus only when asked to, as a
/// skip link asks: it is then in the Tab order, with the focus ring, until
/// the focus moves on.
pub(crate) fn page_heading_title<R>(
    ui: &mut Ui,
    heading: &PageHeading<'_>,
    actions: impl FnOnce(&mut Ui) -> R,
) -> (Response, R) {
    let p = foundations::palette(ui);
    ui.horizontal_top(|ui| {
        let title = ui
            .vertical(|ui| {
                ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
                if let Some(eyebrow) = heading.eyebrow {
                    atoms::eyebrow(ui, eyebrow);
                }
                let title = page_title(ui, heading.title, p);
                expose_heading(ui, &title, heading.title, 1);
                if title.has_focus() {
                    atoms::focus_outline(ui, title.rect, 0.0, p.focus);
                }
                if let Some(description) = heading.description {
                    ui.add(atoms::Paragraph::new(description).muted());
                }
                title
            })
            .inner;
        let actions = ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), actions).inner;
        (title, actions)
    })
    .inner
}

/// The page heading's title, wrapped to the available width. It takes the
/// focus only when asked to. While it has the focus it is focusable, so egui
/// keeps the focus there and Tab and Shift+Tab move on from its place.
/// Otherwise it is not, which keeps it out of the Tab order.
fn page_title(ui: &mut Ui, title: &str, p: Palette) -> Response {
    let focused = ui.memory(|memory| memory.has_focus(ui.next_auto_id()));
    let sense = if focused {
        Sense::FOCUSABLE
    } else {
        Sense::hover()
    };
    let font = foundations::emphasis(ui, foundations::TEXT_PAGE_HEADING);
    let mut job = LayoutJob::simple(title.to_owned(), font, p.ink, ui.available_width());
    for section in &mut job.sections {
        section.format.line_height =
            Some(foundations::TEXT_PAGE_HEADING * foundations::LINE_HEIGHT);
    }
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let (rect, response) = ui.allocate_exact_size(galley.size(), sense);
    ui.painter().galley(rect.min, galley, p.ink);
    response.widget_info(|| WidgetInfo::labeled(Role::Heading, true, title));
    response
}

/// Draw `add` as an inspector's details, where a [`record_header`] has no
/// inline inset of its own.
pub(crate) fn inspector_details<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let key = inspector_key();
    let outer: Option<bool> = ui.data(|data| data.get_temp(key));
    ui.data_mut(|data| data.insert_temp(key, true));
    let inner = add(ui);
    ui.data_mut(|data| match outer {
        Some(outer) => {
            data.insert_temp(key, outer);
        }
        None => data.remove::<bool>(key),
    });
    inner
}

/// Whether `ui` draws inside an inspector's details.
fn in_inspector(ui: &Ui) -> bool {
    ui.data(|data| data.get_temp(inspector_key())).unwrap_or(false)
}

/// Where [`inspector_details`] marks that an inspector's details draw.
fn inspector_key() -> egui::Id {
    egui::Id::unique("armature_inspector_details")
}

/// Expose a text label to assistive technology as a heading of `level`.
pub(crate) fn expose_heading(ui: &Ui, response: &Response, title: &str, level: usize) {
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(Role::Heading);
        node.set_level(level);
        node.set_label(title);
    });
}

/// A labelled text control with an optional hint and error: Armature's
/// `field` of a text-like type, or of type `textarea` with
/// [`Field::textarea`].
///
/// The visible label names the control for assistive technology. The hint
/// stays visible beneath the control; the error appears beneath it in the
/// error emphasis colour, and the control reports itself invalid. Both
/// describe the control. A placeholder is example text inside an empty
/// control and never replaces the hint.
///
/// The control fills the width the surrounding layout gives it. Constrain it
/// with [`Ui::set_max_width`] or a column. Its [`egui::Id`] comes from the
/// `id_salt` and the parent [`Ui`], so focus and cursor survive redraws.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::InputType;
/// use armature_egui::molecules::Field;
///
/// let mut name = String::new();
/// let error = name.is_empty().then_some("Enter a name.");
/// let response = ui.add(
///     Field::new("name", "Name", &mut name)
///         .hint("Use the name people know it by.")
///         .error(error),
/// );
/// if response.changed() {
///     // Validate the new value.
/// }
///
/// let mut quantity = String::from("1");
/// ui.add(Field::new("quantity", "Quantity", &mut quantity).input_type(InputType::Number));
///
/// let mut notes = String::new();
/// ui.add(Field::new("notes", "Notes", &mut notes).textarea(4));
/// # });
/// ```
#[must_use = "add the field with `ui.add(field)`"]
pub struct Field<'a> {
    id_salt: IdSalt,
    label: &'a str,
    value: &'a mut String,
    hint: Option<&'a str>,
    placeholder: Option<&'a str>,
    error: Option<&'a str>,
    kind: atoms::InputType,
    min: Option<&'a str>,
    max: Option<&'a str>,
    step: Option<f64>,
    rows: Option<usize>,
    before_input: Option<BeforeInput<'a>>,
}

/// What runs just before a [`Field`] draws its input, with the input's id
/// and value: for a composite, such as the composer, that takes keys
/// before the input sees them.
type BeforeInput<'a> = Box<dyn FnOnce(&mut Ui, egui::Id, &str) + 'a>;

impl<'a> Field<'a> {
    /// A field named `label` that edits `value`.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str, value: &'a mut String) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            value,
            hint: None,
            placeholder: None,
            error: None,
            kind: atoms::InputType::Text,
            min: None,
            max: None,
            step: None,
            rows: None,
            before_input: None,
        }
    }

    /// Run `hook` just before the input is drawn, with its id and value.
    pub(crate) fn before_input(mut self, hook: impl FnOnce(&mut Ui, egui::Id, &str) + 'a) -> Self {
        self.before_input = Some(Box::new(hook));
        self
    }

    /// Guidance that stays visible beneath the control.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// What the control holds, as [`atoms::Input::input_type`]. Default
    /// [`atoms::InputType::Text`].
    pub fn input_type(mut self, kind: atoms::InputType) -> Self {
        self.kind = kind;
        self
    }

    /// The least value, as [`atoms::Input::min`].
    pub fn min(mut self, min: &'a str) -> Self {
        self.min = Some(min);
        self
    }

    /// The greatest value, as [`atoms::Input::max`].
    pub fn max(mut self, max: &'a str) -> Self {
        self.max = Some(max);
        self
    }

    /// How far Up and Down step a number, as [`atoms::Input::step`].
    pub fn step(mut self, step: f64) -> Self {
        self.step = Some(step);
        self
    }

    /// A multiline text area of `rows` rows, Armature's `field` of type
    /// `textarea`, as [`atoms::Input::multiline`]. It is always text.
    pub fn textarea(mut self, rows: usize) -> Self {
        self.rows = Some(rows);
        self
    }

    /// Example text shown inside the control while it is empty.
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = Some(placeholder);
        self
    }

    /// The validation error to show, or `None` when the value is valid.
    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }
}

impl Widget for Field<'_> {
    /// Returns the text control's response.
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        ui.vertical(|ui| {
            field_gaps(ui);
            let label = atoms::label(ui, self.label);
            let mut input = if let Some(rows) = self.rows {
                atoms::Input::multiline(self.id_salt, self.value, rows)
            } else {
                atoms::Input::new(self.id_salt, self.value).input_type(self.kind)
            };
            // A text area is always text, so its input ignores the bounds.
            if let Some(min) = self.min {
                input = input.min(min);
            }
            if let Some(max) = self.max {
                input = input.max(max);
            }
            if let Some(step) = self.step {
                input = input.step(step);
            }
            let mut input = input.labelled_by(label.id).invalid(self.error.is_some());
            if let Some(placeholder) = self.placeholder {
                input = input.placeholder(placeholder);
            }
            if let Some(hook) = self.before_input {
                hook(ui, input.id(ui), input.value());
            }
            let response = ui.add(input);
            field_messages(ui, &[response.id], self.hint, self.error, p);
            response
        })
        .inner
    }
}

/// Armature's field is a grid with `--armature-space-2` between its parts,
/// whatever the spacing of the layout it sits in.
fn field_gaps(ui: &mut Ui) {
    ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
}

/// A labelled select with an optional hint and error: Armature's `field` of
/// type `select`.
///
/// The visible label names the select for assistive technology, and the hint
/// and error describe it, as for [`Field`]. While there is an error the
/// select reports itself invalid and draws Armature's invalid border. A
/// prompt is an option like any other: put it first, and treat its index as
/// no choice.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::SelectField;
///
/// let options = ["Choose a size", "Small", "Medium", "Large"];
/// let mut size = 0;
/// let error = (size == 0).then_some("Choose a size.");
/// if let Some(choice) = SelectField::new("size", "Size", &options, size).error(error).show(ui).inner {
///     size = choice;
/// }
/// # });
/// ```
#[must_use = "show the field with `show`"]
pub struct SelectField<'a> {
    id_salt: IdSalt,
    label: &'a str,
    options: &'a [&'a str],
    chosen: usize,
    groups: &'a [atoms::OptionGroup<'a>],
    hint: Option<&'a str>,
    error: Option<&'a str>,
}

impl<'a> SelectField<'a> {
    /// A field named `label` that chooses one of `options`, with the option
    /// at index `chosen` chosen.
    pub fn new(
        id_salt: impl AsIdSalt,
        label: &'a str,
        options: &'a [&'a str],
        chosen: usize,
    ) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            options,
            chosen,
            groups: &[],
            hint: None,
            error: None,
        }
    }

    /// Name runs of the options as groups, as [`atoms::Select::groups`].
    pub fn groups(mut self, groups: &'a [atoms::OptionGroup<'a>]) -> Self {
        self.groups = groups;
        self
    }

    /// Guidance that stays visible beneath the select.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// The validation error to show, or `None` when the choice is valid.
    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }

    /// Draw the field. `inner` is the index the person chose when it
    /// differs from the chosen one, as [`atoms::Select::show`].
    pub fn show(self, ui: &mut Ui) -> egui::InnerResponse<Option<usize>> {
        let p = foundations::palette(ui);
        ui.vertical(|ui| {
            field_gaps(ui);
            let label = atoms::label(ui, self.label);
            let shown = atoms::Select::new(self.id_salt, self.options, self.chosen)
                .labelled_by(label.id)
                .groups(self.groups)
                .invalid(self.error.is_some())
                .show(ui);
            field_messages(ui, &[shown.response.id], self.hint, self.error, p);
            shown
        })
        .inner
    }
}

/// A labelled multi-select list box with an optional hint and error:
/// Armature's `field` of type `select` with `multiple`.
///
/// The visible label names the [`atoms::MultiSelect`] for assistive
/// technology, and the hint and error describe it, as for [`Field`]. While
/// there is an error the list box reports itself invalid and draws
/// Armature's invalid border.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::MultiSelectField;
///
/// let options = ["Alder", "Birch", "Cedar", "Douglas fir", "Elm"];
/// let mut chosen = [false; 5];
/// let error = (!chosen.contains(&true)).then_some("Choose at least one tree.");
/// let field = MultiSelectField::new("trees", "Trees", &options, &mut chosen).error(error);
/// if ui.add(field).changed() {
///     // Validate again.
/// }
/// # });
/// ```
#[must_use = "add the field with `ui.add(field)`"]
pub struct MultiSelectField<'a> {
    id_salt: IdSalt,
    label: &'a str,
    options: &'a [&'a str],
    selected: &'a mut [bool],
    rows: Option<usize>,
    hint: Option<&'a str>,
    error: Option<&'a str>,
}

impl<'a> MultiSelectField<'a> {
    /// A field named `label` that chooses any of `options`, where `selected`
    /// holds whether each is chosen.
    pub fn new(
        id_salt: impl AsIdSalt,
        label: &'a str,
        options: &'a [&'a str],
        selected: &'a mut [bool],
    ) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            options,
            selected,
            rows: None,
            hint: None,
            error: None,
        }
    }

    /// How many options show at a time, as [`atoms::MultiSelect::rows`].
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = Some(rows);
        self
    }

    /// Guidance that stays visible beneath the list box.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// The validation error to show, or `None` when the choices are valid.
    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }
}

impl Widget for MultiSelectField<'_> {
    /// Returns the list box's response, which reports a change when a
    /// choice changed.
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        ui.vertical(|ui| {
            field_gaps(ui);
            let label = atoms::label(ui, self.label);
            let mut list = atoms::MultiSelect::new(self.id_salt, self.options, self.selected)
                .labelled_by(label.id)
                .invalid(self.error.is_some());
            if let Some(rows) = self.rows {
                list = list.rows(rows);
            }
            let response = ui.add(list);
            field_messages(ui, &[response.id], self.hint, self.error, p);
            response
        })
        .inner
    }
}

/// A labelled checkbox with an optional hint and error: Armature's `field`
/// of type `checkbox`, the WAI-ARIA dual-state Checkbox pattern.
///
/// The box sits before its label in one row at least the target size tall,
/// and a click anywhere on the row checks or unchecks it. The row is one Tab
/// stop, named by the label; Space checks or unchecks it, and Enter does
/// not. The hint and error sit beneath the row and describe the checkbox,
/// which reports itself invalid while it has an error. In a disabled [`Ui`]
/// it is no Tab stop and ignores clicks. There is no mixed state.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::CheckboxField;
///
/// let mut accepted = false;
/// let error = (!accepted).then_some("Accept the terms to continue.");
/// if ui.add(CheckboxField::new("Accept terms", &mut accepted).error(error)).changed() {
///     // Validate again.
/// }
/// # });
/// ```
#[must_use = "add the field with `ui.add(field)`"]
pub struct CheckboxField<'a> {
    label: &'a str,
    checked: &'a mut bool,
    hint: Option<&'a str>,
    error: Option<&'a str>,
}

impl<'a> CheckboxField<'a> {
    /// A checkbox named `label`, checked while `checked` is true.
    pub fn new(label: &'a str, checked: &'a mut bool) -> Self {
        Self {
            label,
            checked,
            hint: None,
            error: None,
        }
    }

    /// Guidance that stays visible beneath the row.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// The validation error to show, or `None` when the value is valid.
    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }
}

impl Widget for CheckboxField<'_> {
    /// Returns the checkbox's response; it reports a change when the person
    /// checks or unchecks it.
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        ui.vertical(|ui| {
            field_gaps(ui);
            let mut response =
                check_row(ui, self.label, Mark::Checkbox, *self.checked, false, p, None);
            if response.has_focus() && ui.input(|input| input.key_pressed(Key::Enter)) {
                response.flags.remove(egui::response::Flags::FAKE_PRIMARY_CLICKED);
            }
            if response.clicked() {
                *self.checked = !*self.checked;
                response.mark_changed();
            }
            let checked = *self.checked;
            response.widget_info(|| {
                WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), checked, self.label)
            });
            field_messages(ui, &[response.id], self.hint, self.error, p);
            response
        })
        .inner
    }
}

/// A labelled switch with an optional hint and error: Armature's `field` of
/// type `switch`, the WAI-ARIA Switch pattern.
///
/// A switch applies its setting at once, with no Save step; for a choice
/// that waits for a Save, use [`CheckboxField`]. The track sits before its
/// label in one row at least the target size tall, and a click anywhere on
/// the row turns it on or off. Off, the thumb stands at the inline start of
/// a recessed track; on, at the inline end of an accent track, so the state
/// is a position as well as a colour. The row is one Tab stop, named by the
/// label, which does not change with the state; Space turns it on or off,
/// and Enter does not. The hint and error sit beneath the row and describe
/// the switch, which reports itself invalid while it has an error. In a
/// disabled [`Ui`] it is no Tab stop, ignores clicks, and draws a dashed
/// border and a muted thumb on the canvas colour.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::SwitchField;
///
/// let mut updates = false;
/// if ui.add(SwitchField::new("Email me updates", &mut updates)).changed() {
///     // Apply the setting now.
/// }
/// # });
/// ```
#[must_use = "add the field with `ui.add(field)`"]
pub struct SwitchField<'a> {
    label: &'a str,
    on: &'a mut bool,
    hint: Option<&'a str>,
    error: Option<&'a str>,
}

impl<'a> SwitchField<'a> {
    /// A switch named `label`, on while `on` is true.
    pub fn new(label: &'a str, on: &'a mut bool) -> Self {
        Self {
            label,
            on,
            hint: None,
            error: None,
        }
    }

    /// Guidance that stays visible beneath the row.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// The validation error to show, or `None` when the value is valid.
    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }
}

impl Widget for SwitchField<'_> {
    /// Returns the switch's response; it reports a change when the person
    /// turns it on or off.
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        ui.vertical(|ui| {
            field_gaps(ui);
            let invalid = self.error.is_some();
            let mut response = check_row(ui, self.label, Mark::Switch, *self.on, invalid, p, None);
            if response.has_focus() && ui.input(|input| input.key_pressed(Key::Enter)) {
                response.flags.remove(egui::response::Flags::FAKE_PRIMARY_CLICKED);
            }
            if response.clicked() {
                *self.on = !*self.on;
                response.mark_changed();
            }
            let on = *self.on;
            response.widget_info(|| {
                WidgetInfo::selected(Role::Switch, ui.is_enabled(), on, self.label)
            });
            field_messages(ui, &[response.id], self.hint, self.error, p);
            response
        })
        .inner
    }
}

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
        let enabled = ui.is_enabled();
        let ink = if enabled { p.ink } else { p.muted };
        let font = foundations::emphasis(ui, foundations::TEXT_BASE);
        let label = foundations::text_block(ui, self.option.label, font, ink, width);
        let small = egui::FontId::proportional(foundations::TEXT_SMALL);
        let description = self
            .option
            .description
            .map(|words| foundations::text_block(ui, words, small, p.muted, width));
        (label, description)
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

/// A field's hint and error beneath its control, each on its own lines, and
/// their words as the description of the nodes `described`, which are
/// invalid while there is an error.
pub(crate) fn field_messages(
    ui: &mut Ui,
    described: &[egui::Id],
    hint: Option<&str>,
    error: Option<&str>,
    p: Palette,
) {
    for (text, colour) in [(hint, p.muted), (error, p.error_emphasis)] {
        if let Some(text) = text {
            ui.add(
                egui::Label::new(
                    RichText::new(text)
                        .size(foundations::TEXT_SMALL)
                        .line_height(Some(foundations::TEXT_SMALL * foundations::LINE_HEIGHT))
                        .color(colour),
                )
                .wrap(),
            );
        }
    }
    let description = [hint, error].into_iter().flatten().collect::<Vec<_>>();
    for id in described {
        ui.ctx().accesskit_node_builder(*id, |node| {
            if !description.is_empty() {
                node.set_description(description.join(" "));
            }
            if error.is_some() {
                node.set_invalid(accesskit::Invalid::True);
            }
        });
    }
}

/// The control that leads a check row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mark {
    /// A square box with a check mark.
    Checkbox,
    /// A track twice as wide as it is tall with a round thumb.
    Switch,
    /// A native radio's circle.
    Radio,
}

impl Mark {
    /// The control's size, its inline start inset and its vertical shift
    /// from the row's centre, as the browser places the native control.
    fn geometry(self) -> (egui::Vec2, f32, f32) {
        match self {
            Self::Checkbox => (egui::Vec2::splat(foundations::SPACE_4), 0.0, 0.0),
            Self::Switch => {
                (egui::vec2(foundations::SPACE_4 * 2.0, foundations::SPACE_4), 0.0, 0.0)
            }
            // A native radio's margin: 5 points before it, 3 after and above.
            Self::Radio => (egui::Vec2::splat(foundations::SPACE_4), 5.0, 1.5),
        }
    }

    /// The room after the control, before the label.
    fn gap(self) -> f32 {
        match self {
            Self::Radio => foundations::SPACE_2 + 3.0,
            Self::Checkbox | Self::Switch => foundations::SPACE_2,
        }
    }
}

/// A check row: the control, then the label, one widget the person clicks.
/// `interact` gives the row's id and sense when its owner sets them.
fn check_row(
    ui: &mut Ui,
    label: &str,
    mark: Mark,
    checked: bool,
    invalid: bool,
    p: Palette,
    interact: Option<(egui::Id, Sense)>,
) -> Response {
    let enabled = ui.is_enabled();
    // The label is Armature's `label` atom: emphasised words.
    let font = foundations::emphasis(ui, foundations::TEXT_BASE);
    let ink = if enabled { p.ink } else { p.muted };
    let words = ui.painter().layout_no_wrap(label.to_owned(), font, ink);
    let (control, inset, shift) = mark.geometry();
    let lead = inset + control.x + mark.gap();
    let size = egui::vec2(lead + words.size().x, words.size().y.max(foundations::target_size(ui)));
    let (rect, response) = match interact {
        Some((id, sense)) => {
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            (rect, ui.interact(rect, id, sense))
        }
        None => ui.allocate_exact_size(size, Sense::click()),
    };
    let painter = atoms::full_opacity(ui);
    let area = Rect::from_center_size(
        egui::pos2(rect.left() + inset + control.x / 2.0, rect.center().y + shift),
        control,
    );
    match mark {
        Mark::Checkbox => paint_checkbox(&painter, area, checked, enabled, p),
        Mark::Switch => paint_switch(&painter, area, checked, enabled, invalid, p),
        Mark::Radio => paint_radio(&painter, area, checked, enabled, invalid, p),
    }
    let at = egui::pos2(rect.left() + lead, rect.center().y - words.size().y / 2.0);
    painter.galley(at, words, ink);
    if response.has_focus() {
        // The browser draws its outline around the native control.
        let radius = match mark {
            Mark::Checkbox => 0.0,
            Mark::Switch | Mark::Radio => control.y / 2.0,
        };
        atoms::focus_outline(ui, area, radius, p.focus);
    }
    response
}

fn paint_checkbox(painter: &egui::Painter, square: Rect, checked: bool, enabled: bool, p: Palette) {
    let accent = if enabled { p.accent } else { p.muted };
    if checked {
        painter.rect_filled(square, foundations::RADIUS_SMALL / 2.0, accent);
        icons::paint(painter, square.shrink(foundations::SPACE_HALF), Icon::Check, p.on_accent);
    } else {
        let border = if enabled {
            p.input_border
        } else {
            p.control_border
        };
        painter.rect(
            square,
            foundations::RADIUS_SMALL / 2.0,
            if enabled { p.paper } else { p.canvas },
            Stroke::new(foundations::BORDER_WIDTH, border),
            egui::StrokeKind::Inside,
        );
    }
}

fn paint_switch(
    painter: &egui::Painter,
    track: Rect,
    on: bool,
    enabled: bool,
    invalid: bool,
    p: Palette,
) {
    let round = track.height() / 2.0;
    let (fill, border, thumb) = match (enabled, on) {
        (false, _) => (p.canvas, p.control_border, p.muted),
        (true, true) => (p.accent, p.accent, p.on_accent),
        (true, false) => (p.recessed, p.control_border, p.control_border),
    };
    painter.rect_filled(track, round, fill);
    if enabled {
        let stroke = if invalid {
            atoms::invalid_stroke(p)
        } else {
            Stroke::new(foundations::BORDER_WIDTH, border)
        };
        painter.rect_stroke(track, round, stroke, egui::StrokeKind::Inside);
    } else {
        let edge = track.shrink(foundations::BORDER_WIDTH / 2.0);
        painter.extend(egui::Shape::dashed_line(
            &stadium(edge),
            Stroke::new(foundations::BORDER_WIDTH, border),
            atoms::DASH,
            atoms::DASH,
        ));
    }
    // The thumb fills 70 percent of a tile as tall as the inside of the
    // track, at its inline start when off and its inline end when on.
    let inner = track.shrink(foundations::BORDER_WIDTH);
    let tile = inner.height();
    let x = if on {
        inner.right() - tile / 2.0
    } else {
        inner.left() + tile / 2.0
    };
    painter.circle_filled(egui::pos2(x, inner.center().y), tile / 2.0 * 0.73, thumb);
}

fn paint_radio(
    painter: &egui::Painter,
    circle: Rect,
    checked: bool,
    enabled: bool,
    invalid: bool,
    p: Palette,
) {
    let centre = circle.center();
    let radius = circle.width() / 2.0;
    let (fill, border) = match (enabled, checked) {
        (false, _) => (p.canvas, p.control_border),
        (true, true) => (p.paper, p.accent),
        (true, false) => (p.paper, p.input_border),
    };
    let stroke = if invalid && enabled {
        atoms::invalid_stroke(p)
    } else {
        Stroke::new(foundations::BORDER_WIDTH, border)
    };
    painter.circle_filled(centre, radius, fill);
    painter.circle_stroke(centre, radius - stroke.width / 2.0, stroke);
    if checked {
        let dot = if enabled { p.accent } else { p.muted };
        painter.circle_filled(centre, radius - foundations::SPACE_1, dot);
    }
}

/// The outline of a pill filling `rect`, its ends half circles.
fn stadium(rect: Rect) -> Vec<egui::Pos2> {
    const STEPS: u16 = 12;
    let round = rect.height() / 2.0;
    let half_turn = |centre: egui::Pos2, from: f32| {
        (0..=STEPS).map(move |step| {
            let angle = from + std::f32::consts::PI * f32::from(step) / f32::from(STEPS);
            centre + round * egui::vec2(angle.cos(), angle.sin())
        })
    };
    let right = egui::pos2(rect.right() - round, rect.center().y);
    let left = egui::pos2(rect.left() + round, rect.center().y);
    let mut points: Vec<egui::Pos2> = half_turn(right, -std::f32::consts::FRAC_PI_2)
        .chain(half_turn(left, std::f32::consts::FRAC_PI_2))
        .collect();
    points.push(points[0]);
    points
}

/// A disclosure button and the content it shows: Armature's `collapsible`
/// molecule, the WAI-ARIA Disclosure pattern.
///
/// The application owns `open`, so a redraw never closes it; a click,
/// Enter or Space on the button flips it, and the focus stays on the button.
/// While open, `contents` draws below the button, indented to its words,
/// with 8 points between its parts, and its value is returned; while
/// closed, it is not drawn and takes no space. The button is one Tab stop;
/// Tab moves on into open content. An accordion is a stack of collapsibles,
/// each its own Tab stop; Armature stacks them flush, so draw them in a
/// [`Ui`] with no vertical item spacing. `id_salt` tells collapsibles apart.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::Paragraph;
/// use armature_egui::molecules::collapsible;
///
/// let mut open = false;
/// collapsible(ui, "shipping", "Shipping", &mut open, |ui| {
///     ui.add(Paragraph::new("Orders leave the warehouse within two working days."));
/// });
/// # });
/// ```
pub fn collapsible<R>(
    ui: &mut Ui,
    id_salt: impl AsIdSalt,
    label: &str,
    open: &mut bool,
    contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let content = ui.make_persistent_id(id_salt).with("content");
    let flush = egui::UiBuilder::new().layout(egui::Layout::top_down(egui::Align::Min));
    ui.scope_with_bounds(flush, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let button = atoms::disclosure(ui, label, *open, content);
        if button.clicked() {
            *open = !*open;
        }
        if !*open {
            return None;
        }
        let margin = egui::Margin {
            left: foundations::margin(atoms::DISCLOSURE_INDENT),
            right: 0,
            top: foundations::margin(foundations::SPACE_2),
            bottom: foundations::margin(foundations::SPACE_2),
        };
        let region = egui::UiBuilder::new()
            .scope_id(content)
            .layout(egui::Layout::top_down(egui::Align::Min));
        let shown = egui::Frame::new().inner_margin(margin).show(ui, |ui| {
            ui.scope_with_bounds(region, |ui| {
                ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
                contents(ui)
            })
            .inner
        });
        Some(shown.inner)
    })
    .inner
}

fn cue_colour(tone: Tone, p: Palette) -> Color32 {
    match tone {
        Tone::Neutral | Tone::Success => p.accent,
        Tone::Warning => p.warning_emphasis,
        Tone::Error => p.error_emphasis,
    }
}

/// The tone words a success, warning or error [`notice`] starts with, for
/// assistive technology only. [`NoticeWords::ENGLISH`] is the default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoticeWords<'a> {
    /// A success notice's. Default "Success".
    pub success: &'a str,
    /// A warning notice's. Default "Warning".
    pub warning: &'a str,
    /// An error notice's. Default "Error".
    pub error: &'a str,
}

impl NoticeWords<'static> {
    /// Armature's default words, in English.
    pub const ENGLISH: Self = Self {
        success: "Success",
        warning: "Warning",
        error: "Error",
    };
}

impl Default for NoticeWords<'static> {
    fn default() -> Self {
        Self::ENGLISH
    }
}

impl<'a> NoticeWords<'a> {
    /// The words for `tone`; a neutral notice has none.
    pub(crate) fn of(&self, tone: Tone) -> Option<&'a str> {
        match tone {
            Tone::Neutral => None,
            Tone::Success => Some(self.success),
            Tone::Warning => Some(self.warning),
            Tone::Error => Some(self.error),
        }
    }
}

/// A notice's tone icon and its colour; a neutral notice has none.
fn tone_icon(tone: Tone, p: Palette) -> Option<(Icon, Color32)> {
    match tone {
        Tone::Neutral => None,
        Tone::Success => Some((Icon::CircleCheck, p.success_emphasis)),
        Tone::Warning => Some((Icon::TriangleAlert, p.warning_emphasis)),
        Tone::Error => Some((Icon::CircleAlert, p.error_emphasis)),
    }
}

/// Feedback with an optional title, marked by a rule in its tone's colour:
/// Armature's `notice` molecule.
///
/// A success, warning or error notice shows its tone icon (circle-check,
/// triangle-alert or circle-alert) in the tone's emphasis colour, centred on
/// the first line, and starts with its tone in words, "Success", "Warning"
/// or "Error", for assistive technology only, titled or not, so the tone
/// never rests on colour. A neutral notice has neither. `contents` draws the
/// body and its value is returned, so a notice can carry recovery actions.
/// [`notice_with_words`] takes the tone words in another language.
pub fn notice<R>(
    ui: &mut Ui,
    tone: Tone,
    title: Option<&str>,
    contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    notice_with_words(ui, tone, title, &NoticeWords::ENGLISH, contents)
}

/// A [`notice`] whose tone words are `words`.
pub fn notice_with_words<R>(
    ui: &mut Ui,
    tone: Tone,
    title: Option<&str>,
    words: &NoticeWords<'_>,
    contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let p = foundations::palette(ui);
    let inset = foundations::SPACE_TEXT + foundations::CUE_WIDTH;
    let margin = egui::Margin {
        left: foundations::margin(inset),
        right: foundations::margin(foundations::SPACE_TEXT),
        top: foundations::margin(foundations::SPACE_NOTICE),
        bottom: foundations::margin(foundations::SPACE_NOTICE),
    };
    let line = foundations::TEXT_CONTROL * foundations::LINE_HEIGHT;
    let shown = egui::Frame::new().inner_margin(margin).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.style_mut().override_font_id = Some(FontId::proportional(foundations::TEXT_CONTROL));
        let body = |ui: &mut Ui| {
            if let Some(words) = words.of(tone) {
                // The tone in words, ahead of the title and content, for
                // assistive technology only: a point with no ink.
                let at = Rect::from_min_size(ui.cursor().min, egui::Vec2::splat(1.0));
                let said = ui.interact(at, ui.unique_id().with("tone words"), Sense::hover());
                ui.ctx().accesskit_node_builder(said.id, |node| {
                    node.set_role(Role::Label);
                    node.set_label(words);
                    node.set_bounds(crate::a11y::bounds(at));
                });
            }
            if let Some(title) = title {
                ui.label(
                    RichText::new(title)
                        .font(foundations::emphasis(ui, foundations::TEXT_CONTROL))
                        .line_height(Some(line)),
                );
            }
            contents(ui)
        };
        let Some((glyph, colour)) = tone_icon(tone, p) else {
            return body(ui);
        };
        let size = foundations::TEXT_LARGE;
        let top = ui.cursor().min;
        let mark = Rect::from_min_size(
            egui::pos2(top.x, top.y + (line - size) / 2.0),
            egui::Vec2::splat(size),
        );
        icons::paint(ui.painter(), mark, glyph, colour);
        let room = Rect::from_min_max(
            egui::pos2(top.x + size + foundations::SPACE_2, top.y),
            ui.max_rect().right_bottom(),
        );
        let mut inside = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(room)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        let value = body(&mut inside);
        ui.advance_cursor_after_rect(inside.min_rect().union(mark));
        value
    });
    let rule = Rect::from_min_size(
        shown.response.rect.min,
        egui::vec2(foundations::CUE_WIDTH, shown.response.rect.height()),
    );
    ui.painter().rect_filled(rule, 0.0, cue_colour(tone, p));
    shown.inner
}

/// A [`notice`] that reports the result of something the person did, such
/// as "Record saved": Armature's notice with `result` set.
///
/// It is a live region, so assistive technology announces it whole when it
/// appears or changes: an error is an alert, announced at once, and every
/// other tone a polite status. The tone words, the title and `message` are
/// the words announced, and the region's name, because AccessKit's platform
/// adapters announce a live region's name; `actions` draws anything after
/// the message, such as a recovery action, and its value is returned. A
/// plain [`notice`] is static information, and has no live region even when
/// it is an error.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::Tone;
/// use armature_egui::molecules::result_notice;
///
/// result_notice(ui, Tone::Success, Some("Record saved"), "Birch is in the library.", |_| ());
/// # });
/// ```
pub fn result_notice<R>(
    ui: &mut Ui,
    tone: Tone,
    title: Option<&str>,
    message: &str,
    actions: impl FnOnce(&mut Ui) -> R,
) -> R {
    result_notice_with_words(ui, tone, title, message, &NoticeWords::ENGLISH, actions)
}

/// A [`result_notice`] whose tone words are `words`.
pub fn result_notice_with_words<R>(
    ui: &mut Ui,
    tone: Tone,
    title: Option<&str>,
    message: &str,
    words: &NoticeWords<'_>,
    actions: impl FnOnce(&mut Ui) -> R,
) -> R {
    let (role, politeness) = if tone == Tone::Error {
        (Role::Alert, accesskit::Live::Assertive)
    } else {
        (Role::Status, accesskit::Live::Polite)
    };
    let said = [words.of(tone), title, Some(message)].into_iter().flatten();
    let said = said.collect::<Vec<_>>().join(" ");
    let region = egui::UiBuilder::new().accessibility_role(role);
    ui.scope_with_bounds(region, |ui| {
        ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
            node.set_label(said);
            node.set_live(politeness);
            node.set_live_atomic();
        });
        notice_with_words(ui, tone, title, words, |ui| {
            ui.add(atoms::Paragraph::new(message));
            actions(ui)
        })
    })
    .inner
}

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

/// A selectable row with a label and an optional secondary line: Armature's
/// `list_row`.
///
/// The row is one single-select listbox option named by its label, which
/// reports whether it is selected. Place rows in a [`Ui`] whose
/// accessibility role is a list box, named for what it lists, as
/// [`crate::templates::ListInspector`] does. A selected row has the selected
/// surface and an accent bar along its leading edge, so selection never rests
/// on colour alone. The secondary line describes the row. Each row ends in a
/// one-point divider.
///
/// The row is at least [`foundations::ROW_HEIGHT`] tall, divider included,
/// and grows with its text, which wraps: a row with a secondary line is 61
/// points tall. The label is [`foundations::TEXT_CONTROL`] at the emphasis
/// weight; the secondary line is muted [`foundations::TEXT_MICRO`]. The focus
/// ring sits inside the row and covers the selected bar.
///
/// The caller owns selection: check [`Response::clicked`] and pass the new
/// state back on the next frame. Give each row an `id_salt` drawn from the
/// record it shows, so focus follows the record when the list changes.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::ListRow;
///
/// let listbox = egui::UiBuilder::new()
///     .accessibility_role(egui::accesskit::Role::ListBox)
///     .accessibility_label("Trees");
/// ui.scope_builder(listbox, |ui| {
///     let row = ListRow::new("alder", "Alder").secondary("Wet ground").selected(true);
///     if ui.add(row).clicked() {
///         // Select the alder.
///     }
/// });
/// # });
/// ```
#[must_use = "add the row with `ui.add(row)`"]
pub struct ListRow<'a> {
    id_salt: IdSalt,
    label: &'a str,
    secondary: Option<&'a str>,
    selected: bool,
    tab_stop: bool,
}

impl<'a> ListRow<'a> {
    /// A row named `label`.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            secondary: None,
            selected: false,
            tab_stop: true,
        }
    }

    /// Whether Tab can reach the row. A list that is one Tab stop makes
    /// only one row reachable and moves the focus between rows itself.
    pub(crate) fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// A second, muted line beneath the label.
    pub fn secondary(mut self, secondary: &'a str) -> Self {
        self.secondary = Some(secondary);
        self
    }

    /// Whether the row shows the selected state.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

impl Widget for ListRow<'_> {
    /// Returns the row's response. Its rectangle includes the divider.
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        let width = ui.available_width();
        let text_width = (width - foundations::SPACE_4 * 2.0).max(0.0);
        let label_font = foundations::emphasis(ui, foundations::TEXT_CONTROL);
        let lines: Vec<_> =
            std::iter::once(foundations::text_block(ui, self.label, label_font, p.ink, text_width))
                .chain(self.secondary.map(|text| {
                    let font = FontId::proportional(foundations::TEXT_MICRO);
                    foundations::text_block(ui, text, font, p.muted, text_width)
                }))
                .collect();
        let text_height: f32 = lines.iter().map(|line| line.height).sum();
        let height = (text_height + foundations::SPACE_3 * 2.0 + foundations::BORDER_WIDTH)
            .max(foundations::ROW_HEIGHT);
        let (_, rect) = ui.allocate_space(egui::vec2(width, height));
        let sense = if self.tab_stop {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let response = ui.interact(rect, ui.make_persistent_id(self.id_salt), sense);
        response
            .widget_info(|| WidgetInfo::labeled(Role::ListBoxOption, ui.is_enabled(), self.label));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_selected(self.selected);
            if let Some(secondary) = self.secondary {
                node.set_description(secondary);
            }
        });
        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            let fill = if self.selected {
                p.selected
            } else if response.hovered() || response.has_focus() {
                p.hover
            } else {
                Color32::TRANSPARENT
            };
            painter.rect_filled(rect, 0.0, fill);
            let divider_top = rect.bottom() - foundations::BORDER_WIDTH;
            if self.selected {
                let cue = Rect::from_min_max(
                    rect.min,
                    egui::pos2(rect.left() + foundations::CUE_WIDTH, divider_top),
                );
                painter.rect_filled(cue, 0.0, p.accent);
            }
            let divider = Rect::from_min_max(egui::pos2(rect.left(), divider_top), rect.max);
            painter.rect_filled(divider, 0.0, p.line);
            let mut top = rect.top() + (divider_top - rect.top() - text_height) / 2.0;
            for line in lines {
                painter.galley(
                    egui::pos2(rect.left() + foundations::SPACE_4, top),
                    line.galley,
                    p.ink,
                );
                top += line.height;
            }
            if response.has_focus() {
                painter.rect_stroke(
                    rect,
                    0.0,
                    Stroke::new(foundations::FOCUS_WIDTH, p.focus),
                    egui::StrokeKind::Inside,
                );
            }
        }
        response
    }
}

/// What a person chose in a [`ConfirmDialog`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmIntent {
    /// Confirm, the action the dialog asks about.
    Confirm,
    /// Cancel, or Escape: keep things as they are.
    Cancel,
}

/// A modal question that asks a person to confirm an action: Armature's
/// `confirm_dialog` molecule, the WAI-ARIA Alert Dialog pattern.
///
/// The title asks the question and names the dialog; the explanation the
/// caller draws says what will happen and describes it. Cancel comes before
/// Confirm and takes the focus when the dialog opens, because it is the
/// least destructive action. [`Tone::Error`] gives Confirm the error tone for
/// a destructive action.
///
/// The application owns whether the dialog is open and closes it when
/// [`ConfirmDialog::show`] returns an intent. While it is open the rest of
/// the page takes no input or focus: Tab and Shift+Tab move between Cancel
/// and Confirm and wrap, Enter and Space activate the focused button, and
/// Escape cancels. When it closes, the focus returns to the widget that had
/// it when the dialog opened; if that widget is gone, as after a removal, it
/// goes to [`ConfirmDialog::return_focus`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{Paragraph, Tone};
/// use armature_egui::molecules::{ConfirmDialog, ConfirmIntent};
///
/// let mut confirming = Some("Birch");
/// if let Some(name) = confirming {
///     let title = format!("Remove {name}?");
///     let dialog = ConfirmDialog::new("remove-tree", &title, "Remove").tone(Tone::Error);
///     let words = format!("{name} leaves the list.");
///     match dialog.show(ui, true, |ui| ui.add(Paragraph::new(&words))) {
///         Some(ConfirmIntent::Confirm) => confirming = None, // and remove it
///         Some(ConfirmIntent::Cancel) => confirming = None,
///         None => {}
///     }
/// }
/// # });
/// ```
#[must_use = "show the dialog with `ConfirmDialog::show`"]
pub struct ConfirmDialog<'a> {
    id_salt: IdSalt,
    title: &'a str,
    confirm_label: &'a str,
    cancel_label: &'a str,
    tone: Tone,
    return_focus: Option<egui::Id>,
}

impl<'a> ConfirmDialog<'a> {
    /// A dialog asking `title`, whose confirm button says `confirm_label`,
    /// such as "Remove". The cancel button says "Cancel".
    pub fn new(id_salt: impl AsIdSalt, title: &'a str, confirm_label: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            title,
            confirm_label,
            cancel_label: "Cancel",
            tone: Tone::Neutral,
            return_focus: None,
        }
    }

    /// The cancel button's words, in place of "Cancel".
    pub fn cancel_label(mut self, words: &'a str) -> Self {
        self.cancel_label = words;
        self
    }

    /// [`Tone::Error`] gives Confirm the error tone. Other tones look neutral.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// The widget that takes the focus when the dialog closes and the widget
    /// that opened it is gone, such as the heading of a list after a removal.
    pub fn return_focus(mut self, id: egui::Id) -> Self {
        self.return_focus = Some(id);
        self
    }

    /// Show the dialog while `open`, with `explanation` beneath the title.
    /// Returns the person's choice in the frame they make it.
    pub fn show(
        self,
        ui: &mut Ui,
        open: bool,
        explanation: impl FnOnce(&mut Ui) -> Response,
    ) -> Option<ConfirmIntent> {
        let id = ui.make_persistent_id(self.id_salt);
        let state_id = id.with("state");
        let cancel_id = id.with("cancel");
        let confirm_id = id.with("confirm");
        let focus =
            DialogFocus::begin(ui, state_id, open, Initial::Widget(cancel_id), self.return_focus);
        let (intent, layer) = if open {
            let (intent, layer) = self.modal(ui, id, cancel_id, confirm_id, explanation);
            (intent, Some(layer))
        } else {
            (None, None)
        };
        focus.end(ui, state_id, open, layer);
        intent
    }

    /// The open dialog over a dimmed page.
    fn modal(
        &self,
        ui: &Ui,
        id: egui::Id,
        cancel_id: egui::Id,
        confirm_id: egui::Id,
        explanation: impl FnOnce(&mut Ui) -> Response,
    ) -> (Option<ConfirmIntent>, egui::LayerId) {
        let p = foundations::palette(ui);
        let escaped = keys::pressed_alone(ui).contains(&Key::Escape);
        let modal = egui::Modal::new(id.with("modal"))
            .backdrop_color(p.shadow)
            .frame(modal::surface(p))
            .show(ui.ctx(), |ui| {
                ui.set_width(modal::width(ui));
                crate::a11y::plain_layer(ui);
                let dialog = egui::UiBuilder::new()
                    .accessibility_role(Role::AlertDialog)
                    .accessibility_label(self.title);
                ui.scope_with_bounds(dialog, |ui| {
                    self.contents(ui, cancel_id, confirm_id, explanation)
                })
                .inner
            });
        let intent = if escaped {
            Some(ConfirmIntent::Cancel)
        } else {
            modal.inner
        };
        (intent, modal.response.layer_id)
    }

    /// The title, explanation and the two buttons.
    fn contents(
        &self,
        ui: &mut Ui,
        cancel_id: egui::Id,
        confirm_id: egui::Id,
        explanation: impl FnOnce(&mut Ui) -> Response,
    ) -> Option<ConfirmIntent> {
        let p = foundations::palette(ui);
        ui.spacing_mut().item_spacing.y = 0.0;
        let title = ui.add(
            egui::Label::new(
                RichText::new(self.title)
                    .font(foundations::emphasis(ui, foundations::TEXT_HEADING))
                    .line_height(Some(foundations::TEXT_HEADING * foundations::LINE_HEIGHT))
                    .color(p.ink),
            )
            .wrap(),
        );
        expose_heading(ui, &title, self.title, 2);
        ui.add_space(foundations::SPACE_2);
        let described = explanation(ui);
        let dialog = ui.unique_id();
        ui.ctx().accesskit_node_builder(dialog, |node| {
            node.push_described_by(described.id.accesskit_id());
        });
        ui.add_space(foundations::SPACE_PANEL);
        // Cancel comes first in reading and focus order, and the pair sits
        // at the trailing edge.
        let cancel = atoms::Button::new(self.cancel_label)
            .variant(atoms::ButtonVariant::Secondary)
            .id(cancel_id);
        let confirm = atoms::Button::new(self.confirm_label).tone(self.tone).id(confirm_id);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = foundations::SPACE_CONTROL;
            let pair = cancel.size(ui).x + foundations::SPACE_CONTROL + confirm.size(ui).x;
            ui.add_space(ui.available_width() - pair - foundations::SPACE_CONTROL);
            let cancelled = ui.add(cancel).clicked();
            let confirmed = ui.add(confirm).clicked();
            if cancelled {
                Some(ConfirmIntent::Cancel)
            } else {
                confirmed.then_some(ConfirmIntent::Confirm)
            }
        })
        .inner
    }
}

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

/// Labelled facts about one record, added by the closure given to [`facts`].
pub struct Facts<'u> {
    ui: &'u mut Ui,
}

impl Facts<'_> {
    /// A fact whose value is words.
    pub fn text(&mut self, label: &str, value: &str) {
        self.fact(label, |ui| {
            let words = RichText::new(value)
                .line_height(Some(foundations::TEXT_BASE * foundations::LINE_HEIGHT));
            ui.add(egui::Label::new(words).wrap());
        });
    }

    /// A fact whose value `contents` draws, such as an [`atoms::status`].
    /// Text in it is emphasised, with [`foundations::tabular`] figures.
    /// Returns what `contents` returns.
    pub fn fact<R>(&mut self, label: &str, contents: impl FnOnce(&mut Ui) -> R) -> R {
        let p = foundations::palette(self.ui);
        self.ui
            .scope_with_bounds(egui::UiBuilder::new().accessibility_role(Role::Group), |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.scope_with_bounds(egui::UiBuilder::new().accessibility_role(Role::Term), |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(label)
                                .size(foundations::TEXT_SMALL)
                                .line_height(Some(
                                    foundations::TEXT_SMALL * foundations::LINE_HEIGHT,
                                ))
                                .color(p.muted),
                        )
                        .wrap(),
                    );
                });
                ui.scope_with_bounds(
                    egui::UiBuilder::new().accessibility_role(Role::Definition),
                    |ui| {
                        let emphasis = foundations::emphasis(ui, foundations::TEXT_BASE);
                        let font = foundations::tabular(ui, emphasis);
                        let style = ui.style_mut();
                        style.override_font_id = Some(font);
                        style.visuals.override_text_color = Some(p.ink);
                        contents(ui)
                    },
                )
                .inner
            })
            .inner
    }
}

/// A list of labelled facts: each label small and muted, each value
/// emphasised beneath it. It is a description list for assistive
/// technology, each label a term and each value its definition.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{self, Tone};
/// use armature_egui::molecules::facts;
///
/// facts(ui, |list| {
///     list.text("Identifier", "R-001");
///     list.fact("State", |ui| atoms::status(ui, "Available", Tone::Success));
/// });
/// # });
/// ```
pub fn facts<R>(ui: &mut Ui, add: impl FnOnce(&mut Facts<'_>) -> R) -> R {
    // A browser's 1em margin above and below a description list.
    foundations::gap(ui, foundations::TEXT_BASE);
    let inner = ui
        .scope_with_bounds(egui::UiBuilder::new().accessibility_role(Role::DescriptionList), |ui| {
            ui.spacing_mut().item_spacing.y = foundations::SPACE_DETAIL;
            add(&mut Facts { ui })
        })
        .inner;
    foundations::gap(ui, foundations::TEXT_BASE);
    inner
}

/// The words of a [`record_header`]: the record's title and optional context
/// and status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "pass the header to `record_header`"]
pub struct RecordHeader<'a> {
    /// The record's name, exposed as a level 2 heading.
    pub title: &'a str,
    /// Small muted words beneath the title, such as an identifier.
    pub context: Option<&'a str>,
    /// The record's state in words, drawn as a neutral [`atoms::status`].
    pub status: Option<&'a str>,
}

impl<'a> RecordHeader<'a> {
    /// A header with only a title.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            context: None,
            status: None,
        }
    }

    /// Small muted words beneath the title, such as an identifier.
    pub fn context(mut self, context: &'a str) -> Self {
        self.context = Some(context);
        self
    }

    /// The record's state in words.
    pub fn status(mut self, status: &'a str) -> Self {
        self.status = Some(status);
        self
    }
}

/// The head of one record's details: its title, context and status on the
/// leading side, `actions` on the trailing side, and a divider beneath.
///
/// Returns what `actions` returns. It stands 20 points in from every edge,
/// except in an inspector template's details, where it has no inline inset
/// so it lines up with the details around it, as Armature's does.
pub fn record_header<R>(
    ui: &mut Ui,
    header: &RecordHeader<'_>,
    actions: impl FnOnce(&mut Ui) -> R,
) -> R {
    let p = foundations::palette(ui);
    let block = foundations::margin(foundations::SPACE_PANEL);
    let inline = if in_inspector(ui) { 0 } else { block };
    let shown =
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(inline, block))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let title = ui.add(
                            egui::Label::new(
                                RichText::new(header.title)
                                    .font(foundations::emphasis(ui, foundations::TEXT_HEADING))
                                    .line_height(Some(
                                        foundations::TEXT_HEADING * foundations::LINE_HEIGHT,
                                    ))
                                    .color(p.ink),
                            )
                            .wrap(),
                        );
                        expose_heading(ui, &title, header.title, 2);
                        if let Some(context) = header.context {
                            ui.add_space(foundations::SPACE_1);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(context)
                                        .size(foundations::TEXT_SMALL)
                                        .line_height(Some(
                                            foundations::TEXT_SMALL * foundations::LINE_HEIGHT,
                                        ))
                                        .color(p.muted),
                                )
                                .wrap(),
                            );
                            ui.add_space(foundations::SPACE_1);
                        }
                        if let Some(status) = header.status {
                            atoms::status(ui, status, Tone::Neutral);
                        }
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), actions).inner
                })
                .inner
            });
    let edge = shown.response.rect;
    ui.painter().line_segment(
        [edge.left_bottom(), edge.right_bottom()],
        Stroke::new(foundations::BORDER_WIDTH, p.line),
    );
    ui.add_space(foundations::BORDER_WIDTH);
    shown.inner
}

/// The page state and words of a [`pagination`]. The application owns the
/// page state; the defaults for the words are Armature's.
#[must_use = "pass the pagination to `pagination`"]
pub struct Pagination<'a> {
    page: usize,
    pages: usize,
    first: usize,
    last: usize,
    total: usize,
    page_size: usize,
    page_sizes: &'a [usize],
    label: &'a str,
    previous_label: &'a str,
    next_label: &'a str,
    page_size_label: &'a str,
    range_label: Box<dyn Fn(usize, usize, usize) -> String + 'a>,
}

impl<'a> Pagination<'a> {
    /// The number of records across every page.
    pub(crate) fn total(&self) -> usize {
        self.total
    }

    /// Page `page` of `pages`, showing records `first` to `last` of `total`.
    /// Pass page 1 of 1 and the range 0 to 0 when there are no results.
    pub fn new(page: usize, pages: usize, first: usize, last: usize, total: usize) -> Self {
        Self {
            page,
            pages,
            first,
            last,
            total,
            page_size: 0,
            page_sizes: &[],
            label: "Table pages",
            previous_label: "Previous",
            next_label: "Next",
            page_size_label: "Records per page",
            range_label: Box::new(|first, last, total| {
                format!("{}–{} of {}", group_digits(first), group_digits(last), group_digits(total))
            }),
        }
    }

    /// Offer these page sizes, with `page_size` chosen, in a labelled select.
    pub fn page_sizes(mut self, page_sizes: &'a [usize], page_size: usize) -> Self {
        self.page_sizes = page_sizes;
        self.page_size = page_size;
        self
    }

    /// The name of the page controls as a group. Default "Table pages".
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    /// The previous-page button's words. Default "Previous".
    pub fn previous_label(mut self, label: &'a str) -> Self {
        self.previous_label = label;
        self
    }

    /// The next-page button's words. Default "Next".
    pub fn next_label(mut self, label: &'a str) -> Self {
        self.next_label = label;
        self
    }

    /// The page-size select's label. Default "Records per page".
    pub fn page_size_label(mut self, label: &'a str) -> Self {
        self.page_size_label = label;
        self
    }

    /// The range, as a function of the first, last and total record numbers,
    /// so a translation controls word order and grouping. Default
    /// "26–50 of 2,000".
    pub fn range_label(mut self, label: impl Fn(usize, usize, usize) -> String + 'a) -> Self {
        self.range_label = Box::new(label);
        self
    }
}

/// What the person asked a [`pagination`] to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaginationIntent {
    /// Show this page.
    Page(usize),
    /// Show this many records on each page.
    PageSize(usize),
}

/// Named page controls with the range they show: Armature's `pagination`.
///
/// The range ("1–25 of 200") is a polite live region. Previous and Next are
/// [`atoms::button`]s, disabled on the first and last page. With page sizes,
/// a select labelled "Records per page" offers them. Each control is its own
/// Tab stop. Returns the page or page size the person chose.
pub fn pagination(ui: &mut Ui, pagination: &Pagination<'_>) -> Option<PaginationIntent> {
    let p = foundations::palette(ui);
    let group = egui::UiBuilder::new()
        .accessibility_role(Role::Navigation)
        .accessibility_label(pagination.label);
    ui.scope_with_bounds(group, |ui| {
        let frame = egui::Frame::new().inner_margin(egui::Margin::symmetric(
            foundations::margin(foundations::SPACE_4),
            foundations::margin(foundations::SPACE_DETAIL),
        ));
        let drawn = frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            let font = FontId::proportional(foundations::TEXT_SMALL);
            ui.style_mut().override_font_id = Some(foundations::tabular(ui, font));
            ui.horizontal(|ui| page_controls(ui, pagination, p)).inner
        });
        let edge = drawn.response.rect;
        ui.painter().line_segment(
            [edge.left_top(), edge.right_top()],
            Stroke::new(foundations::BORDER_WIDTH, p.line),
        );
        drawn.inner
    })
    .inner
}

/// The range, the page-size select, Previous and Next, spread across the
/// row with equal space between them, as Armature's `space-between` does.
/// They are drawn in reading order, so Tab meets them in the order they are
/// read; their widths come from the previous frame.
fn page_controls(ui: &mut Ui, pagination: &Pagination<'_>, p: Palette) -> Option<PaginationIntent> {
    let widths_id = ui.make_persistent_id("pagination-widths");
    let widths: Vec<f32> = ui.data(|data| data.get_temp(widths_id)).unwrap_or_default();
    let gaps = widths.len().saturating_sub(1).max(1);
    // At most four controls: the count is exact as a float.
    #[allow(clippy::cast_precision_loss)]
    let gap = ((ui.available_width() - widths.iter().sum::<f32>()) / gaps as f32)
        .max(foundations::SPACE_3);
    ui.spacing_mut().item_spacing.x = 0.0;
    let mut drawn = Vec::with_capacity(4);
    let mut intent = None;
    let mut item = |ui: &mut Ui, draw: &mut dyn FnMut(&mut Ui)| {
        if !drawn.is_empty() {
            ui.add_space(gap);
        }
        let start = ui.cursor().left();
        draw(ui);
        drawn.push(ui.min_rect().right() - start);
    };
    let range = (pagination.range_label)(pagination.first, pagination.last, pagination.total);
    item(ui, &mut |ui| {
        let shown = ui.label(RichText::new(&range).color(p.muted));
        ui.ctx().accesskit_node_builder(shown.id, |node| announce(node, &range));
    });
    if !pagination.page_sizes.is_empty() {
        item(ui, &mut |ui| {
            if let Some(size) = page_size_select(ui, pagination, p) {
                intent = Some(PaginationIntent::PageSize(size));
            }
        });
    }
    ui.spacing_mut().button_padding.x = foundations::SPACE_DETAIL;
    let pages = [
        (
            pagination.page > 1,
            pagination.previous_label,
            pagination.page.saturating_sub(1),
        ),
        (pagination.page < pagination.pages, pagination.next_label, pagination.page + 1),
    ];
    for (enabled, label, page) in pages {
        item(ui, &mut |ui| {
            let clicked = ui.push_id(label, |ui| page_button(ui, label, enabled)).inner;
            if clicked {
                intent = Some(PaginationIntent::Page(page));
            }
        });
    }
    let changed = drawn.len() != widths.len()
        || drawn.iter().zip(&widths).any(|(now, before)| (now - before).abs() > 0.5);
    if changed {
        ui.data_mut(|data| data.insert_temp(widths_id, drawn));
        ui.ctx().request_discard("pagination controls measured");
    }
    intent
}

/// Previous or Next. A disabled button that has the focus keeps it, so
/// pressing Next onto the last page leaves the focus where it was: it is
/// drawn and reported as disabled, and pressing it does nothing. Returns
/// whether an enabled button was pressed.
fn page_button(ui: &mut Ui, label: &str, enabled: bool) -> bool {
    let id = ui.next_auto_id();
    if enabled {
        return atoms::button(ui, label, atoms::ButtonVariant::Secondary).clicked();
    }
    if ui.memory(|memory| memory.has_focus(id)) {
        ui.add(
            atoms::Button::new(label)
                .variant(atoms::ButtonVariant::Secondary)
                .held_disabled(),
        );
    } else {
        ui.add_enabled_ui(false, |ui| atoms::button(ui, label, atoms::ButtonVariant::Secondary));
    }
    false
}

/// The labelled page-size select.
fn page_size_select(ui: &mut Ui, pagination: &Pagination<'_>, p: Palette) -> Option<usize> {
    let label = ui.label(RichText::new(pagination.page_size_label).color(p.muted));
    ui.add_space(foundations::SPACE_2);
    let choice = pagination.page_sizes.iter().position(|size| *size == pagination.page_size);
    let words: Vec<String> = pagination.page_sizes.iter().map(ToString::to_string).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    atoms::Select::new("page-size", &words, choice.unwrap_or(0))
        .labelled_by(label.id)
        .compact()
        .show(ui)
        .inner
        .map(|index| pagination.page_sizes[index])
}

/// A search, a polite result count and optional actions above a list or
/// table of records: Armature's `table_toolbar` molecule.
///
/// The search is named by [`TableToolbar::search_label`] for assistive
/// technology and shows a leading search icon. While the query is not
/// empty, a clear button named [`TableToolbar::clear_label`] sits at its
/// trailing end; the search and the clear button are separate Tab stops.
/// Clearing returns the focus to the search. The count reads
/// [`TableToolbar::count_label`] of the total, "1,234 results" by default,
/// in [`foundations::tabular`] figures, and is a polite live region. Actions
/// keep to the trailing end, on the search's line while they fit there and on
/// a line of their own when they do not. A line divides the toolbar from what
/// is below.
///
/// The application owns the query. Each frame it passes the query in, and
/// [`TableToolbarResponse::intent`] says what the person asked for.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::{TableToolbar, TableToolbarIntent};
///
/// let mut query = String::from("bir");
/// let shown = TableToolbar::new("trees").show(ui, &query, 2);
/// match shown.intent {
///     Some(TableToolbarIntent::QueryChanged(text)) => query = text,
///     Some(TableToolbarIntent::Clear) => query.clear(),
///     None => {}
/// }
/// # });
/// ```
#[must_use = "show the toolbar with `show`"]
pub struct TableToolbar<'a> {
    id_salt: IdSalt,
    options: SearchOptions<'a>,
    search_label: &'a str,
    clear_label: &'a str,
    count_label: Box<dyn Fn(usize) -> String + 'a>,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct SearchOptions<'a> {
    pub(crate) delay: std::time::Duration,
    pub(crate) placeholder: &'a str,
    pub(crate) limit: Option<usize>,
}

// HTML maxlength counts UTF-16 units. egui's char_limit counts scalar
// values, so enforce the limit at insertion, including paste and replacement.
struct SearchText {
    value: String,
    limit: Option<usize>,
}

impl egui::TextBuffer for SearchText {
    fn is_mutable(&self) -> bool {
        true
    }

    fn as_str(&self) -> &str {
        &self.value
    }

    fn type_id(&self) -> std::any::TypeId {
        std::any::TypeId::of::<Self>()
    }

    fn delete_char_range(&mut self, range: std::ops::Range<egui::text::CharIndex>) {
        self.value.delete_char_range(range);
    }

    fn insert_text(&mut self, text: &str, index: egui::text::CharIndex) -> usize {
        let Some(limit) = self.limit else {
            return self.value.insert_text(text, index);
        };
        let mut used = self.value.encode_utf16().count();
        for (byte, ch) in text.char_indices() {
            used += ch.len_utf16();
            if used > limit {
                return self.value.insert_text(&text[..byte], index);
            }
        }
        self.value.insert_text(text, index)
    }
}

// Only unreported edits live here. A changed application query supersedes them.
#[derive(Clone, Default)]
struct PendingSearch {
    original: String,
    text: String,
    deadline: f64,
}

impl PendingSearch {
    fn report(self, ui: &Ui, input: &Response, now: f64) -> Option<TableToolbarIntent> {
        if self.deadline <= now || (input.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))) {
            return Some(TableToolbarIntent::QueryChanged(self.text));
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs_f64(self.deadline - now));
        ui.data_mut(|data| data.insert_temp(input.id, self));
        None
    }
}

/// What draws a [`TableToolbar`]'s actions.
pub(crate) type ToolbarActions<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// Armature's name for a toolbar's search.
pub(crate) const SEARCH_LABEL: &str = "Search records";
/// Armature's name for the action that clears a search.
pub(crate) const CLEAR_LABEL: &str = "Clear search";

/// Armature's count of `total` results: "1,234 results".
pub(crate) fn count_label(total: usize) -> String {
    format!("{} results", group_digits(total))
}

/// What the person asked a [`TableToolbar`]'s search to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableToolbarIntent {
    /// The person changed the query to this text.
    QueryChanged(String),
    /// The person pressed the clear button. The focus is already back in
    /// the search; the application empties the query.
    Clear,
}

/// What a [`TableToolbar`] showed and reported this frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableToolbarResponse {
    /// The search input's id, to give it the focus, as a "Clear search"
    /// action elsewhere should.
    pub search: egui::Id,
    /// What the person asked of the search, if anything.
    pub intent: Option<TableToolbarIntent>,
}

impl<'a> TableToolbar<'a> {
    /// A toolbar with Armature's default words.
    pub fn new(id_salt: impl AsIdSalt) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            options: SearchOptions::default(),
            search_label: SEARCH_LABEL,
            clear_label: CLEAR_LABEL,
            count_label: Box::new(count_label),
        }
    }

    /// The search's name for assistive technology. Default "Search records".
    pub fn search_label(mut self, label: &'a str) -> Self {
        self.search_label = label;
        self
    }

    /// Report changes after typing pauses for this duration. Default immediate.
    pub fn search_debounce(mut self, delay: std::time::Duration) -> Self {
        self.options.delay = delay;
        self
    }

    /// A hint shown in the empty field, separate from its accessible name.
    pub fn search_placeholder(mut self, hint: &'a str) -> Self {
        self.options.placeholder = hint;
        self
    }

    /// Limit input in UTF-16 code units, as HTML `maxlength` does.
    pub fn search_maxlength(mut self, limit: usize) -> Self {
        self.options.limit = Some(limit);
        self
    }

    pub(crate) fn search_options(mut self, options: SearchOptions<'a>) -> Self {
        self.options = options;
        self
    }

    /// The clear button's name. Default "Clear search".
    pub fn clear_label(mut self, label: &'a str) -> Self {
        self.clear_label = label;
        self
    }

    /// The count's words for a total, so a translation controls the word
    /// order. Default "1,234 results".
    pub fn count_label(mut self, label: impl Fn(usize) -> String + 'a) -> Self {
        self.count_label = Box::new(label);
        self
    }

    /// Show the toolbar for `query`, counting `total` results.
    pub fn show(self, ui: &mut Ui, query: &str, total: usize) -> TableToolbarResponse {
        self.show_with_actions(ui, query, total, None::<fn(&mut Ui)>)
    }

    /// Show the toolbar with `actions`, such as an export button, at its
    /// trailing end.
    pub fn show_with_actions(
        self,
        ui: &mut Ui,
        query: &str,
        total: usize,
        actions: Option<impl FnOnce(&mut Ui)>,
    ) -> TableToolbarResponse {
        let p = foundations::palette(ui);
        let mut intent = None;
        let mut actions = actions.map(|draw| Box::new(draw) as ToolbarActions<'_>);
        let toolbar = ui.push_id(self.id_salt, |ui| {
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(
                    foundations::margin(foundations::SPACE_4),
                    foundations::margin(foundations::SPACE_2),
                ))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let measured = ui.make_persistent_id("actions");
                    let last: f32 = ui.data(|data| data.get_temp(measured)).unwrap_or_default();
                    let mut width = None;
                    // The actions keep to the trailing end, beside the count
                    // or, when they do not fit there, on a line of their own.
                    let mut trailing = |ui: &mut Ui, draw: ToolbarActions<'_>| {
                        ui.add_space((ui.available_width() - last).max(0.0));
                        let drawn = ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = foundations::SPACE_3;
                            draw(ui);
                        });
                        width = Some(drawn.response.rect.width());
                    };
                    let search = ui
                        .horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = foundations::SPACE_3;
                            let search = self.search(ui, query, &mut intent);
                            let count = (self.count_label)(total);
                            let font = FontId::proportional(foundations::TEXT_SMALL);
                            let shown = ui.label(
                                RichText::new(&count)
                                    .font(foundations::tabular(ui, font))
                                    .color(p.muted),
                            );
                            ui.ctx()
                                .accesskit_node_builder(shown.id, |node| announce(node, &count));
                            if last <= ui.available_width()
                                && let Some(draw) = actions.take()
                            {
                                trailing(ui, draw);
                            }
                            search
                        })
                        .inner;
                    if let Some(draw) = actions.take() {
                        ui.add_space(foundations::SPACE_3 - ui.spacing().item_spacing.y);
                        ui.horizontal(|ui| trailing(ui, draw));
                    }
                    if let Some(width) = width.filter(|width| (width - last).abs() > f32::EPSILON) {
                        ui.data_mut(|data| data.insert_temp(measured, width));
                        ui.ctx().request_discard("table toolbar measured its actions");
                    }
                    search
                })
        });
        let edge = toolbar.inner.response.rect;
        ui.painter().line_segment(
            [edge.left_bottom(), edge.right_bottom()],
            Stroke::new(foundations::BORDER_WIDTH, p.line),
        );
        ui.add_space(foundations::BORDER_WIDTH);
        TableToolbarResponse {
            search: toolbar.inner.inner,
            intent,
        }
    }

    fn search_input(
        &self,
        ui: &mut Ui,
        id: egui::Id,
        size: egui::Vec2,
        buffer: &mut SearchText,
    ) -> Response {
        let p = foundations::palette(ui);
        let input = ui
            .allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let inline = foundations::margin(foundations::compact_control(ui));
                ui.add(
                    egui::TextEdit::singleline(buffer)
                        .id(id)
                        .hint_text(egui::RichText::new(self.options.placeholder).color(p.muted))
                        .font(FontId::proportional(foundations::TEXT_CONTROL))
                        .desired_width(f32::INFINITY)
                        .min_size(size)
                        .align(egui::Align2::LEFT_CENTER)
                        .margin(egui::Margin {
                            left: inline,
                            right: inline,
                            top: foundations::margin(foundations::SPACE_1),
                            bottom: foundations::margin(foundations::SPACE_1),
                        }),
                )
            })
            .inner;
        ui.ctx().accesskit_node_builder(input.id, |node| {
            node.set_label(self.search_label);
            if !self.options.placeholder.is_empty() {
                node.set_placeholder(self.options.placeholder);
            }
        });
        input
    }

    /// The toolbar's search: an input with a leading search icon and, while
    /// the query is not empty, a trailing clear button. Returns the input's id.
    fn search(
        &self,
        ui: &mut Ui,
        query: &str,
        intent: &mut Option<TableToolbarIntent>,
    ) -> egui::Id {
        let p = foundations::palette(ui);
        let id = ui.make_persistent_id("search");
        let size = egui::vec2(
            foundations::SEARCH_WIDTH.min(ui.available_width()),
            foundations::compact_control(ui),
        );
        let pending = ui
            .data_mut(|data| data.remove_temp::<PendingSearch>(id))
            .filter(|edit| edit.original == query);
        let mut deadline = pending.as_ref().map(|edit| edit.deadline);
        let mut buffer = SearchText {
            value: pending.map_or_else(|| query.to_owned(), |edit| edit.text),
            limit: self.options.limit,
        };
        let input = self.search_input(ui, id, size, &mut buffer);
        let text = buffer.value;
        let has_text = !text.is_empty();
        let now = ui.input(|i| i.time);
        if input.changed() {
            deadline = Some(now + self.options.delay.as_secs_f64());
        }
        if let Some(deadline) = deadline {
            *intent = PendingSearch {
                original: query.to_owned(),
                text,
                deadline,
            }
            .report(ui, &input, now);
        }
        let rect = input.rect;
        let icon = egui::Vec2::splat(foundations::TEXT_LARGE);
        icons::paint(
            ui.painter(),
            Rect::from_min_size(
                egui::pos2(rect.left() + foundations::SPACE_DETAIL, rect.center().y - icon.y / 2.0),
                icon,
            ),
            Icon::Search,
            p.muted,
        );
        atoms::focus_ring(ui, &input, p);
        if has_text {
            let target = egui::Vec2::splat(foundations::target_size(ui));
            let clear_rect = Rect::from_min_size(
                egui::pos2(
                    rect.right() - foundations::BORDER_WIDTH - target.x,
                    rect.center().y - target.y / 2.0,
                ),
                target,
            );
            let clear = ui.interact(clear_rect, id.with("clear"), Sense::click());
            clear.widget_info(|| {
                WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), self.clear_label)
            });
            if clear.hovered() {
                ui.painter().rect_stroke(
                    clear_rect,
                    foundations::RADIUS_BASE,
                    Stroke::new(foundations::BORDER_WIDTH, p.control_border),
                    egui::StrokeKind::Inside,
                );
            }
            icons::paint(
                ui.painter(),
                Rect::from_center_size(clear_rect.center(), icon),
                Icon::X,
                p.muted,
            );
            atoms::focus_ring(ui, &clear, p);
            if clear.clicked() {
                ui.memory_mut(|memory| memory.request_focus(id));
                ui.data_mut(|data| data.remove::<PendingSearch>(id));
                *intent = Some(TableToolbarIntent::Clear);
            }
        }
        id
    }
}

/// `count` with its digits grouped in threes by commas, as Armature counts.
pub(crate) fn group_digits(count: usize) -> String {
    let digits = count.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

/// Make `node` a polite, atomic status that assistive technology announces
/// as `text` whenever `text` changes.
pub(crate) fn announce(node: &mut accesskit::Node, text: &str) {
    node.set_role(Role::Status);
    node.set_label(text);
    node.set_live(accesskit::Live::Polite);
    node.set_live_atomic();
}

/// A set of controls that is one Tab stop: Armature's `toolbar` molecule,
/// the WAI-ARIA Toolbar pattern.
///
/// Controls go in groups, a separator divides one group from the next, and
/// a group can have a name. Add each control with [`ToolbarGroup::add`] so
/// the toolbar knows it. The toolbar holds no state of the application's:
/// the caller owns what each control does and whether it is pressed or
/// disabled.
///
/// Tab reaches one control: the one last focused, at first the first. Left
/// and Right (Up and Down in a vertical toolbar) move between the enabled
/// controls and wrap; Home and End go to the first and last. Tab and
/// Shift+Tab leave the toolbar. A control added with
/// [`ToolbarGroup::add_field`], such as a text field, keeps its own keys.
///
/// A toolbar is a wrapping row. [`Toolbar::vertical`] stacks it, with the
/// buttons that have words as wide as the widest control.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::icons::Icon;
/// use armature_egui::molecules::{IconButton, Toolbar};
///
/// let mut items = 2;
/// Toolbar::new("actions", "Item actions").show(ui, |bar| {
///     bar.group(|group| {
///         if group.add(IconButton::new("Add", Icon::Plus)).clicked() {
///             items += 1;
///         }
///     });
///     bar.named_group("View", |group| {
///         group.add(IconButton::new("Show hidden items", Icon::Eye).pressed(false));
///     });
/// });
/// # });
/// ```
#[must_use = "show the toolbar with `Toolbar::show`"]
pub struct Toolbar<'a> {
    id_salt: IdSalt,
    label: &'a str,
    vertical: bool,
}

impl<'a> Toolbar<'a> {
    /// A horizontal toolbar named `label`.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            vertical: false,
        }
    }

    /// Stack the toolbar's controls vertically.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Draw the toolbar, with `add` adding its groups.
    pub fn show<R>(self, ui: &mut Ui, add: impl FnOnce(&mut ToolbarUi<'_>) -> R) -> R {
        let id = ui.make_persistent_id(self.id_salt);
        let mut state: ToolbarState = ui.data(|data| data.get_temp(id)).unwrap_or_default();
        let leaving = toolbar_keys(ui, &state.controls, self.vertical);
        let sizing = self.vertical && state.width.is_none();
        let layout = if self.vertical {
            egui::Layout::top_down_justified(egui::Align::Min)
        } else {
            egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true)
        };
        let mut toolbar = egui::UiBuilder::new()
            .accessibility_role(Role::Toolbar)
            .accessibility_label(self.label)
            .layout(layout);
        if sizing {
            toolbar = toolbar.sizing_pass().invisible();
        }
        if !self.vertical {
            // As egui's own wrapping row: one control tall to start, so the
            // row is not centred in all the height left.
            let row = egui::vec2(ui.available_size_before_wrap().x, ui.spacing().interact_size.y);
            toolbar = toolbar.max_rect(Rect::from_min_size(ui.cursor().min, row));
        }
        let shown = ui.scope_with_bounds(toolbar, |ui| {
            let orientation = if self.vertical {
                accesskit::Orientation::Vertical
            } else {
                accesskit::Orientation::Horizontal
            };
            ui.ctx()
                .accesskit_node_builder(ui.unique_id(), |node| node.set_orientation(orientation));
            if let Some(width) = state.width.filter(|_| self.vertical) {
                ui.set_max_width(width);
            }
            ui.spacing_mut().item_spacing = egui::Vec2::splat(foundations::SPACE_2);
            let mut bar = ToolbarUi {
                ui,
                controls: Vec::new(),
                groups: 0,
                vertical: self.vertical,
                last_height: 0.0,
            };
            let inner = add(&mut bar);
            (inner, bar.controls)
        });
        let (inner, controls) = shown.inner;
        if sizing {
            // Measured with every control disabled; only the count is kept.
            state.width = Some(shown.response.rect.width());
            state.controls = controls;
            ui.ctx().request_discard("toolbar sized its column");
        } else {
            if self.vertical && controls.len() != state.controls.len() {
                state.width = None;
                ui.ctx().request_repaint();
            }
            state.follow_focus(ui, controls, leaving);
        }
        ui.data_mut(|data| data.insert_temp(id, state));
        inner
    }
}

/// A [`Toolbar`] as its groups are added.
pub struct ToolbarUi<'u> {
    ui: &'u mut Ui,
    controls: Vec<ToolbarControl>,
    groups: usize,
    vertical: bool,
    last_height: f32,
}

impl ToolbarUi<'_> {
    /// Add a group of controls, after a separator unless it is the first.
    pub fn group<R>(&mut self, add: impl FnOnce(&mut ToolbarGroup<'_>) -> R) -> R {
        self.add_group(None, add)
    }

    /// Add a group of controls named `label`.
    pub fn named_group<R>(
        &mut self,
        label: &str,
        add: impl FnOnce(&mut ToolbarGroup<'_>) -> R,
    ) -> R {
        self.add_group(Some(label), add)
    }

    fn add_group<R>(
        &mut self,
        label: Option<&str>,
        add: impl FnOnce(&mut ToolbarGroup<'_>) -> R,
    ) -> R {
        if self.groups > 0 {
            self.separator();
        }
        self.groups += 1;
        let layout = if self.vertical {
            egui::Layout::top_down_justified(egui::Align::Min)
        } else {
            egui::Layout::left_to_right(egui::Align::Center)
        };
        let mut group = egui::UiBuilder::new().layout(layout);
        if let Some(label) = label {
            group = group.accessibility_role(Role::Group).accessibility_label(label);
        }
        let controls = &mut self.controls;
        let shown = self.ui.scope_with_bounds(group, |ui| {
            ui.spacing_mut().item_spacing = egui::Vec2::splat(foundations::SPACE_1);
            add(&mut ToolbarGroup { ui, controls })
        });
        self.last_height = shown.response.rect.height();
        shown.inner
    }

    /// A decorative line between groups, across the toolbar's direction.
    /// It is painted only: the contract names the groups, not the lines.
    fn separator(&mut self) {
        let p = foundations::palette(self.ui);
        let line = Stroke::new(foundations::BORDER_WIDTH, p.line);
        let inset = foundations::SPACE_1;
        if self.vertical {
            // While the toolbar measures its controls, the line takes no width.
            let across = if self.ui.is_sizing_pass() {
                0.0
            } else {
                self.ui.available_width()
            };
            let size = egui::vec2(across, foundations::BORDER_WIDTH);
            let (rect, _) = self.ui.allocate_exact_size(size, Sense::hover());
            self.ui.painter().hline(
                rect.left() + inset..=rect.right() - inset,
                rect.center().y,
                line,
            );
        } else {
            let size = egui::vec2(foundations::BORDER_WIDTH, self.last_height);
            let (rect, _) = self.ui.allocate_exact_size(size, Sense::hover());
            self.ui.painter().vline(
                rect.center().x,
                rect.top() + inset..=rect.bottom() - inset,
                line,
            );
        }
    }
}

/// A group in a [`Toolbar`], to which its controls are added.
pub struct ToolbarGroup<'g> {
    ui: &'g mut Ui,
    controls: &'g mut Vec<ToolbarControl>,
}

impl ToolbarGroup<'_> {
    /// Add a control. The arrow keys, Home and End move away from it.
    pub fn add(&mut self, widget: impl Widget) -> Response {
        self.add_control(widget, false)
    }

    /// Add a control whose keys keep their own meaning, such as a text field
    /// or a select. Tab still leaves the toolbar from it.
    pub fn add_field(&mut self, widget: impl Widget) -> Response {
        self.add_control(widget, true)
    }

    fn add_control(&mut self, widget: impl Widget, field: bool) -> Response {
        let response = self.ui.add(widget);
        self.controls.push(ToolbarControl {
            id: response.id,
            enabled: response.enabled() && response.sense.is_focusable(),
            field,
        });
        response
    }
}

/// One control a [`Toolbar`] knows.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ToolbarControl {
    id: egui::Id,
    enabled: bool,
    /// Its keys keep their own meaning.
    field: bool,
}

/// What a [`Toolbar`] remembers between frames.
#[derive(Clone, Debug, Default)]
struct ToolbarState {
    /// The controls in the order they were added last frame.
    controls: Vec<ToolbarControl>,
    /// The control Tab reaches.
    stop: Option<egui::Id>,
    /// Whether the focus was on one of the controls.
    inside: bool,
    /// A vertical toolbar's width, measured once its controls are known.
    width: Option<f32>,
}

impl ToolbarState {
    /// After drawing: keep the stop on the focused control, and send focus
    /// that Tab or Shift+Tab brought in from outside to the stop.
    fn follow_focus(&mut self, ui: &Ui, controls: Vec<ToolbarControl>, leaving: bool) {
        let first = controls.iter().find(|control| control.enabled).map(|control| control.id);
        let stop = self
            .stop
            .filter(|stop| controls.iter().any(|control| control.id == *stop && control.enabled))
            .or(first);
        let focused = ui.memory(egui::Memory::focused);
        let on = focused.filter(|focused| controls.iter().any(|control| control.id == *focused));
        self.stop = match on {
            Some(_) if leaving => stop,
            Some(on) => {
                let tabbed = matches!(
                    ui.memory(egui::Memory::focused_via),
                    Some(egui::FocusDirection::Next | egui::FocusDirection::Previous)
                );
                match stop {
                    Some(stop) if tabbed && !self.inside && stop != on => {
                        ui.memory_mut(|memory| memory.request_focus(stop));
                        Some(stop)
                    }
                    _ => Some(on),
                }
            }
            None => stop,
        };
        self.inside = on.is_some() && !leaving;
        self.controls = controls;
    }
}

/// Before drawing: move the focus with the arrow keys, Home and End, and
/// send Tab and Shift+Tab past the toolbar's ends. Returns whether the focus
/// is leaving the toolbar.
fn toolbar_keys(ui: &Ui, controls: &[ToolbarControl], vertical: bool) -> bool {
    let Some(focused) = ui.memory(egui::Memory::focused) else {
        return false;
    };
    let Some(at) = controls.iter().position(|control| control.id == focused) else {
        return false;
    };
    let enabled: Vec<usize> =
        (0..controls.len()).filter(|index| controls[*index].enabled).collect();
    let (Some(&first), Some(&last)) = (enabled.first(), enabled.last()) else {
        return false;
    };
    let (previous, next) = if vertical {
        (Key::ArrowUp, Key::ArrowDown)
    } else {
        (Key::ArrowLeft, Key::ArrowRight)
    };
    let mut current = at;
    for (key, modifiers) in keys::pressed(ui) {
        if key == Key::Tab && (modifiers.is_none() || modifiers.shift_only()) {
            let (end, direction) = if modifiers.shift_only() {
                (first, egui::FocusDirection::Previous)
            } else {
                (last, egui::FocusDirection::Next)
            };
            ui.memory_mut(|memory| {
                memory.request_focus(controls[end].id);
                memory.move_focus(direction);
            });
            return true;
        }
        if controls[current].field || !modifiers.is_none() {
            continue;
        }
        let place = enabled.iter().position(|index| *index == current).unwrap_or_default();
        let target = match key {
            _ if key == next => Some(enabled[(place + 1) % enabled.len()]),
            _ if key == previous => Some(enabled[(place + enabled.len() - 1) % enabled.len()]),
            Key::Home => Some(first),
            Key::End => Some(last),
            _ => None,
        };
        if matches!(key, Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight) {
            keys::hold_focus(ui);
        }
        if let Some(target) = target {
            current = target;
            ui.memory_mut(|memory| memory.request_focus(controls[target].id));
        }
    }
    false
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

    use super::*;

    #[test]
    fn arrows_move_through_the_theme_choices_and_wrap() {
        assert_eq!(step(ThemePreference::System, true), ThemePreference::Light);
        assert_eq!(step(ThemePreference::Light, true), ThemePreference::Dark);
        assert_eq!(step(ThemePreference::Dark, true), ThemePreference::System);
        assert_eq!(step(ThemePreference::System, false), ThemePreference::Dark);
        assert_eq!(step(ThemePreference::Dark, false), ThemePreference::Light);
    }

    #[test]
    fn counts_group_their_digits_in_threes() {
        assert_eq!(group_digits(0), "0");
        assert_eq!(group_digits(999), "999");
        assert_eq!(group_digits(1_234), "1,234");
        assert_eq!(group_digits(50_000), "50,000");
        assert_eq!(group_digits(1_234_567), "1,234,567");
    }

    #[test]
    fn notice_rules_follow_armature_tone_colours() {
        let p = Palette::LIGHT;
        assert_eq!(cue_colour(Tone::Neutral, p), p.accent);
        assert_eq!(cue_colour(Tone::Success, p), p.accent);
        assert_eq!(cue_colour(Tone::Warning, p), p.warning_emphasis);
        assert_eq!(cue_colour(Tone::Error, p), p.error_emphasis);
    }
}
