//! Armature's calendar: a month of days to choose one from, as the grid of
//! the APG Date Picker Dialog.

use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::dates::{self, Date, Month, Weekday};
use crate::foundations::{self, Palette};
use crate::icons::Icon;
use crate::keys;
use crate::molecules::IconButton;
use egui::{
    AsIdSalt, Id, IdSalt, Key, Rect, Response, Role, Sense, Stroke, Ui, UiBuilder, Widget,
    WidgetInfo, accesskit,
};

/// The words a [`Calendar`] shows and reads out. [`CalendarWords::ENGLISH`]
/// is the default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarWords<'a> {
    /// The month names, January first.
    pub months: [&'a str; 12],
    /// The full weekday names, Monday first whatever the week start, read
    /// out for each column.
    pub weekdays: [&'a str; 7],
    /// The weekday abbreviations, Monday first, shown above each column.
    pub abbreviations: [&'a str; 7],
    /// The previous-month button's name.
    pub previous_month: &'a str,
    /// The next-month button's name.
    pub next_month: &'a str,
}

impl CalendarWords<'static> {
    /// Armature's default words, in English.
    pub const ENGLISH: Self = Self {
        months: [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ],
        weekdays: [
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
            "Sunday",
        ],
        abbreviations: ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"],
        previous_month: "Previous month",
        next_month: "Next month",
    };
}

impl Default for CalendarWords<'static> {
    fn default() -> Self {
        Self::ENGLISH
    }
}

/// A month of days to choose one from: Armature's `calendar` organism, with
/// its days drawn as Armature's `calendar_day` atom.
///
/// The application owns the month shown and the selected day; the calendar
/// changes them when the person moves to another month or chooses a day,
/// and the response is changed when a day is chosen. It never shows a month
/// with no day from [`Calendar::min`] to [`Calendar::max`]: given one, it
/// shows the nearer bound's month. The month buttons and the grid are three
/// Tab stops; a month button is disabled, still a Tab stop, in the month of
/// the bound it would pass. In the grid, the arrows, Home, End, Page Up
/// and Page Down (with Shift, a year) move the focus between days, showing
/// another month when the focus moves into it, and Enter, Space or a click
/// chooses the focused day. An arrow, Home or End that would move into a
/// month with no day in the bounds does nothing, and Page Up or Page Down
/// stops at the bound it passed. A day before [`Calendar::min`] or after
/// [`Calendar::max`] can take the focus but cannot be chosen. Today, from
/// [`dates::today`], has a ring.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # armature_egui::dates::set_today(ui.ctx(), armature_egui::dates::Date::new(2028, 3, 15));
/// use armature_egui::dates::{Date, Month};
/// use armature_egui::organisms::Calendar;
///
/// let mut shown = Month::new(2028, 3).unwrap();
/// let mut selected = Date::new(2028, 3, 15);
/// ui.add(Calendar::new("arrival", &mut shown, &mut selected).min(Date::new(2028, 3, 1).unwrap()));
/// # });
/// ```
#[must_use = "add the calendar with `ui.add(calendar)`"]
pub struct Calendar<'a> {
    id_salt: IdSalt,
    shown: &'a mut Month,
    selected: &'a mut Option<Date>,
    min: Option<Date>,
    max: Option<Date>,
    week_start: Weekday,
    words: CalendarWords<'a>,
}

impl<'a> Calendar<'a> {
    /// A calendar showing `shown`, with `selected` as the chosen day.
    pub fn new(
        id_salt: impl AsIdSalt,
        shown: &'a mut Month,
        selected: &'a mut Option<Date>,
    ) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            shown,
            selected,
            min: None,
            max: None,
            week_start: Weekday::Sunday,
            words: CalendarWords::ENGLISH,
        }
    }

    /// The first day that can be chosen.
    pub fn min(mut self, min: Date) -> Self {
        self.min = Some(min);
        self
    }

    /// The last day that can be chosen.
    pub fn max(mut self, max: Date) -> Self {
        self.max = Some(max);
        self
    }

    /// The day each week starts on. Default Sunday.
    pub fn week_starts_on(mut self, day: Weekday) -> Self {
        self.week_start = day;
        self
    }

    /// The month and weekday names and the month buttons' names. Default
    /// [`CalendarWords::ENGLISH`].
    pub fn words(mut self, words: CalendarWords<'a>) -> Self {
        self.words = words;
        self
    }

    /// Draw the calendar, in a date picker's dialog when `dialog` is given.
    fn show(self, ui: &mut Ui, dialog: Option<InDialog>) -> Shown {
        let id = ui.make_persistent_id(self.id_salt);
        let days = Days {
            id,
            min: self.min,
            max: self.max,
            week_start: self.week_start,
            today: dates::today(ui.ctx()),
        };
        let buttons = (id.with("previous"), id.with("next"));
        // The calendar never shows a month with no day from min to max.
        *self.shown = days.within(*self.shown);
        if let Some(dialog) = dialog {
            if let Some(day) = dialog.focus {
                let day = days.within_day(day);
                *self.shown = Month::of(day);
                ui.memory_mut(|memory| memory.request_focus(days.id_of(day)));
            }
            days.wrap_tab(ui, *self.shown, *self.selected, buttons.0);
        }
        // The keys count from the day with the focus, which is in the month
        // shown: a move into another month shows it at once, so a second
        // key in the same frame counts from where the first one went.
        let focused = days.focused(ui, *self.shown).map(|day| {
            let to = days.moved(ui, day);
            if to != day {
                *self.shown = Month::of(to);
                ui.memory_mut(|memory| memory.request_focus(days.id_of(to)));
            }
            to
        });
        let cell = cell_size(ui);
        let heading_id = id.with("heading");
        let shown = &mut *self.shown;
        let selected = *self.selected;
        let words = &self.words;
        let (response, chosen) = ui
            .vertical(|ui| {
                // The heading row sits a small space above the grid.
                ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
                month_row(ui, shown, &days, (heading_id, buttons), cell, words);
                let view = View {
                    shown: *shown,
                    selected,
                    focused,
                    stop: focused.unwrap_or_else(|| days.tab_stop(*shown, selected)),
                    cell,
                };
                grid(ui, &days, &view, words)
            })
            .inner;
        let mut response = response.labelled_by(heading_id);
        if let Some(day) = chosen {
            *self.selected = Some(day);
            response.mark_changed();
        }
        Shown {
            response,
            chosen,
            focused: days.focused(ui, *self.shown),
        }
    }

    /// Draw the calendar in a date picker's dialog: Tab and Shift+Tab wrap
    /// between its Tab stops, and the focus moves to `focus`, or the nearer
    /// bound when its month has no day from min to max, showing its month.
    pub(crate) fn show_in_dialog(self, ui: &mut Ui, focus: Option<Date>) -> Shown {
        self.show(ui, Some(InDialog { focus }))
    }
}

/// What a date picker asks of the calendar in its dialog.
#[derive(Clone, Copy)]
struct InDialog {
    /// The day to move the focus to this frame.
    focus: Option<Date>,
}

/// What a calendar did this frame.
pub(crate) struct Shown {
    /// The grid's response, changed when a day is chosen.
    pub(crate) response: Response,
    /// The day chosen this frame, which may be the day already selected.
    pub(crate) chosen: Option<Date>,
    /// The day with the focus after drawing, if any.
    pub(crate) focused: Option<Date>,
}

impl Widget for Calendar<'_> {
    /// Returns the grid's response, changed when a day is chosen.
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui, None).response
    }
}

/// What the calendar knows of every day: where its id comes from, the days
/// that can be chosen, the first day of a week and today.
struct Days {
    id: Id,
    min: Option<Date>,
    max: Option<Date>,
    week_start: Weekday,
    today: Date,
}

impl Days {
    fn id_of(&self, day: Date) -> Id {
        self.id.with(("day", day))
    }

    /// Whether `day` can be chosen.
    fn enabled(&self, day: Date) -> bool {
        self.min.is_none_or(|min| day >= min) && self.max.is_none_or(|max| day <= max)
    }

    /// The day the grid's Tab stop is on in `shown`: the selected day, else
    /// today, else the first day that can be chosen, else the first day.
    fn tab_stop(&self, shown: Month, selected: Option<Date>) -> Date {
        let in_month = |day: &Date| Month::of(*day) == shown;
        selected
            .filter(in_month)
            .or(Some(self.today).filter(in_month))
            .or_else(|| month_days(shown).find(|day| self.enabled(*day)))
            .unwrap_or_else(|| shown.first())
    }

    /// The day this frame's keys move the focus to from `day`.
    fn moved(&self, ui: &Ui, mut day: Date) -> Date {
        for (key, modifiers) in keys::pressed(ui) {
            let shift = modifiers.shift_only();
            if !modifiers.is_none() && !shift {
                continue;
            }
            let into_week = i64::try_from(
                (day.weekday().days_from_sunday() + 7 - self.week_start.days_from_sunday()) % 7,
            )
            .unwrap_or_default();
            let to = match (key, shift) {
                (Key::ArrowLeft, false) => day.add_days(-1),
                (Key::ArrowRight, false) => day.add_days(1),
                (Key::ArrowUp, false) => day.add_days(-7),
                (Key::ArrowDown, false) => day.add_days(7),
                (Key::Home, false) => day.add_days(-into_week),
                (Key::End, false) => day.add_days(6 - into_week),
                (Key::PageUp, false) => day.add_months(-1),
                (Key::PageDown, false) => day.add_months(1),
                (Key::PageUp, true) => day.add_months(-12),
                (Key::PageDown, true) => day.add_months(12),
                _ => continue,
            };
            // egui would move the focus to the widget in the arrow's
            // direction.
            keys::hold_focus(ui);
            let to = to.filter(|to| self.month_in_range(Month::of(*to)));
            // A page key stops at the bound it passed; an arrow, Home or End
            // does nothing.
            let bound = match key {
                Key::PageUp => self.min,
                Key::PageDown => self.max,
                _ => None,
            };
            day = to.or(bound).unwrap_or(day);
        }
        day
    }
}

impl Days {
    /// Whether `month` has a day from `min` to `max`.
    fn month_in_range(&self, month: Month) -> bool {
        self.min.is_none_or(|min| month >= Month::of(min))
            && self.max.is_none_or(|max| month <= Month::of(max))
    }

    /// `month`, or the month of the nearer bound when it has no day from
    /// `min` to `max`.
    fn within(&self, month: Month) -> Month {
        match (self.min, self.max) {
            (Some(min), _) if month < Month::of(min) => Month::of(min),
            (_, Some(max)) if month > Month::of(max) => Month::of(max),
            _ => month,
        }
    }

    /// `day`, or the nearer bound when its month has no day from `min` to
    /// `max`.
    fn within_day(&self, day: Date) -> Date {
        match (self.min, self.max) {
            (Some(min), _) if Month::of(day) < Month::of(min) => min,
            (_, Some(max)) if Month::of(day) > Month::of(max) => max,
            _ => day,
        }
    }

    /// The day of `shown` with the focus, if any.
    fn focused(&self, ui: &Ui, shown: Month) -> Option<Date> {
        month_days(shown).find(|day| ui.memory(|memory| memory.has_focus(self.id_of(*day))))
    }

    /// Wrap this frame's Tab from the grid to the `previous` month button,
    /// and Shift+Tab from that button to the grid's Tab stop, keeping the
    /// focus inside a dialog.
    fn wrap_tab(&self, ui: &Ui, shown: Month, selected: Option<Date>, previous: Id) {
        let in_grid = self.focused(ui, shown).is_some();
        let on_previous = ui.memory(|memory| memory.has_focus(previous));
        for (key, modifiers) in keys::pressed(ui) {
            let target = match key {
                Key::Tab if modifiers.is_none() && in_grid => previous,
                Key::Tab if modifiers.shift_only() && on_previous => {
                    self.id_of(self.tab_stop(shown, selected))
                }
                _ => continue,
            };
            ui.memory_mut(|memory| memory.request_focus(target));
            keys::hold_focus(ui);
        }
    }

    /// Whether the month buttons are disabled with `shown` in view: the
    /// previous one in the month of `min`, the next one in the month of
    /// `max`.
    fn month_buttons_disabled(&self, shown: Month) -> (bool, bool) {
        (
            self.min.is_some_and(|min| shown <= Month::of(min)),
            self.max.is_some_and(|max| shown >= Month::of(max)),
        )
    }
}

/// The days of `month`, in order.
fn month_days(month: Month) -> impl Iterator<Item = Date> {
    (1..=month.days()).filter_map(move |day| Date::new(month.year(), month.month(), day))
}

/// A day's side: one compact control, and never under the target size.
fn cell_size(ui: &Ui) -> f32 {
    foundations::compact_control(ui)
}

/// The heading row: the previous-month button, the month and year, and the
/// next-month button, which change `shown`.
fn month_row(
    ui: &mut Ui,
    shown: &mut Month,
    days: &Days,
    (heading_id, (previous_id, next_id)): (Id, (Id, Id)),
    cell: f32,
    words: &CalendarWords<'_>,
) {
    let height = foundations::compact_control(ui);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(cell * 7.0, height), Sense::hover());
    let button = |at: egui::Pos2| Rect::from_min_size(at, egui::vec2(height, height));
    // A disabled month button stays a Tab stop and does nothing, as
    // pagination's boundary buttons.
    let (first, last) = days.month_buttons_disabled(*shown);
    let previous = ui.put(
        button(rect.min),
        IconButton::new(words.previous_month, Icon::ChevronLeft)
            .id(previous_id)
            .held_disabled(first),
    );
    let next = ui.put(
        button(rect.right_top() - egui::vec2(height, 0.0)),
        IconButton::new(words.next_month, Icon::ChevronRight)
            .id(next_id)
            .held_disabled(last),
    );
    let step = if previous.clicked() {
        -1
    } else {
        i64::from(next.clicked())
    };
    if let Some(month) = shown.add_months(step) {
        *shown = month;
    }
    let month_name = usize::try_from(shown.month() - 1)
        .ok()
        .and_then(|index| words.months.get(index))
        .copied()
        .unwrap_or_default();
    let title = format!("{month_name} {}", shown.year());
    let heading = ui.interact(rect.shrink2(egui::vec2(height, 0.0)), heading_id, Sense::hover());
    let p = foundations::palette(ui);
    ui.painter().text(
        heading.rect.center(),
        egui::Align2::CENTER_CENTER,
        &title,
        foundations::emphasis(ui, foundations::TEXT_BASE),
        p.ink,
    );
    ui.ctx().accesskit_node_builder(heading_id, |node| {
        node.set_role(Role::Heading);
        node.set_level(2);
        node.set_label(title.as_str());
        node.set_live(accesskit::Live::Polite);
        node.set_bounds(crate::a11y::bounds(heading.rect));
    });
}

/// What the grid draws this frame.
struct View {
    shown: Month,
    selected: Option<Date>,
    /// The day with the focus, after this frame's keys.
    focused: Option<Date>,
    /// The day that is the grid's Tab stop.
    stop: Date,
    cell: f32,
}

impl View {
    /// The first day of the first week shown.
    fn start(&self, week_start: Weekday) -> Date {
        let first = self.shown.first();
        let before = (first.weekday().days_from_sunday() + 7 - week_start.days_from_sunday()) % 7;
        first.add_days(-i64::try_from(before).unwrap_or_default()).unwrap_or(first)
    }

    /// How many weeks the month spans.
    fn weeks(&self, week_start: Weekday) -> usize {
        let before = (self.shown.first().weekday().days_from_sunday() + 7
            - week_start.days_from_sunday())
            % 7;
        let days = usize::try_from(self.shown.days()).unwrap_or(31);
        (before + days).div_ceil(7)
    }
}

/// The weekday heading row and the weeks. Returns the grid's response and
/// the day chosen, if any.
fn grid(
    ui: &mut Ui,
    days: &Days,
    view: &View,
    words: &CalendarWords<'_>,
) -> (Response, Option<Date>) {
    let weeks = view.weeks(days.week_start);
    let heading = foundations::TEXT_SMALL * foundations::LINE_HEIGHT;
    #[allow(
        clippy::cast_precision_loss,
        reason = "a week count is small, so it is exact as a float"
    )]
    let size = egui::vec2(view.cell * 7.0, heading + view.cell * weeks as f32);
    let builder = UiBuilder::new().id_salt("grid").accessibility_role(Role::Grid);
    let mut chosen = None;
    let shown = ui.scope_with_bounds(builder, |ui| {
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let week_rect = |week: usize| {
            #[allow(
                clippy::cast_precision_loss,
                reason = "a week count is small, so it is exact as a float"
            )]
            let top = rect.top() + heading + view.cell * week as f32;
            Rect::from_min_size(egui::pos2(rect.left(), top), egui::vec2(rect.width(), view.cell))
        };
        let heading_rect = Rect::from_min_size(rect.min, egui::vec2(rect.width(), heading));
        row(ui, heading_rect, |ui, rect| weekday_headings(ui, rect, days, view.cell, words));
        let start = view.start(days.week_start);
        for week in 0..weeks {
            row(ui, week_rect(week), |ui, rect| {
                for column in 0..7 {
                    let offset = i64::try_from(week * 7 + column).unwrap_or_default();
                    let Some(day) = start.add_days(offset) else {
                        continue;
                    };
                    #[allow(
                        clippy::cast_precision_loss,
                        reason = "a column count is small, so it is exact as a float"
                    )]
                    let at = rect.min + egui::vec2(view.cell * column as f32, 0.0);
                    let cell = Rect::from_min_size(at, egui::vec2(view.cell, view.cell));
                    if day_cell(ui, cell, day, days, view) {
                        chosen = Some(day);
                    }
                }
            });
        }
    });
    (shown.response, chosen)
}

/// A row of the grid in `rect`.
fn row(ui: &mut Ui, rect: Rect, add: impl FnOnce(&mut Ui, Rect)) {
    let builder = UiBuilder::new().max_rect(rect).accessibility_role(Role::Row);
    ui.scope_with_bounds(builder, |ui| {
        ui.allocate_exact_size(rect.size(), Sense::hover());
        add(ui, rect);
    });
}

/// The weekday abbreviations, muted, each a column heading with its full
/// name.
fn weekday_headings(ui: &mut Ui, rect: Rect, days: &Days, cell: f32, words: &CalendarWords<'_>) {
    let p = foundations::palette(ui);
    for column in 0..7 {
        let weekday = (days.week_start.days_from_sunday() + column) % 7;
        #[allow(
            clippy::cast_precision_loss,
            reason = "a column count is small, so it is exact as a float"
        )]
        let at = rect.min + egui::vec2(cell * column as f32, 0.0);
        let heading = Rect::from_min_size(at, egui::vec2(cell, rect.height()));
        let id = days.id.with(("weekday", weekday));
        // The words are Monday first.
        let word = (weekday + 6) % 7;
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_role(Role::ColumnHeader);
            node.set_label(words.weekdays[word]);
            node.set_bounds(crate::a11y::bounds(heading));
        });
        ui.painter().text(
            heading.center(),
            egui::Align2::CENTER_CENTER,
            words.abbreviations[word],
            foundations::emphasis(ui, foundations::TEXT_SMALL),
            p.muted,
        );
    }
}

/// One day of the grid in `rect`. A day of the month shown is a cell with a
/// button; a day of the next or previous month is only its muted number.
/// Returns whether the day was chosen.
fn day_cell(ui: &mut Ui, rect: Rect, day: Date, days: &Days, view: &View) -> bool {
    let p = foundations::palette(ui);
    let words = day.day().to_string();
    if Month::of(day) != view.shown {
        let font = day_font(ui, false);
        ui.painter()
            .text(rect.center(), egui::Align2::CENTER_CENTER, &words, font, p.muted);
        return false;
    }
    let enabled = days.enabled(day);
    let selected = view.selected == Some(day);
    let builder = UiBuilder::new().max_rect(rect).accessibility_role(Role::Cell);
    let mut chosen = false;
    let cell = ui.scope_with_bounds(builder, |ui| {
        ui.allocate_exact_size(rect.size(), Sense::hover());
        // Only the Tab stop is in the Tab order; the others take a click.
        let sense = if day == view.stop {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let button = ui.interact(rect, days.id_of(day), sense);
        button.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &words));
        // As a browser's day with tabindex -1: out of the Tab order, but
        // assistive technology can still move the focus to it.
        if day != view.stop {
            ui.ctx().accesskit_node_builder(button.id, |node| {
                node.add_action(accesskit::Action::Focus);
            });
            let asked = ui.input(|input| {
                input.has_accesskit_action_request(button.id, accesskit::Action::Focus)
            });
            if asked {
                button.request_focus();
            }
        }
        if day == days.today {
            ui.ctx().accesskit_node_builder(button.id, |node| {
                node.set_aria_current(accesskit::AriaCurrent::Date);
            });
        }
        if button.clicked() {
            button.request_focus();
            chosen = enabled;
        }
        let state = DayState {
            enabled,
            selected,
            today: day == days.today,
            hovered: button.hovered(),
            focused: view.focused == Some(day) || button.has_focus(),
        };
        if !enabled && button.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::NotAllowed);
        }
        paint_day(ui, rect, &words, state, p);
    });
    ui.ctx().accesskit_node_builder(cell.response.id, |node| {
        node.set_selected(selected);
    });
    chosen
}

/// How a day of the month shown looks.
#[derive(Clone, Copy)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "the states are independent, and several can hold at once"
)]
struct DayState {
    enabled: bool,
    selected: bool,
    today: bool,
    hovered: bool,
    focused: bool,
}

/// Paint a day: Armature's hover surface, today's ring, the selected fill,
/// the disabled line through and the focus ring inside the cell.
fn paint_day(ui: &Ui, rect: Rect, words: &str, state: DayState, p: Palette) {
    let painter = ui.painter();
    let radius = foundations::RADIUS_BASE;
    let colour = if state.selected {
        p.on_accent
    } else if state.enabled {
        p.ink
    } else {
        p.muted
    };
    if state.selected {
        painter.rect_filled(rect, radius, p.accent);
    } else if state.enabled && state.hovered {
        painter.rect_filled(rect, radius, p.hover);
    }
    if state.today {
        let ring = Stroke::new(foundations::BORDER_WIDTH, p.selected_cue);
        painter.rect_stroke(rect, radius, ring, egui::StrokeKind::Inside);
    }
    let font = day_font(ui, state.selected);
    let text = painter.text(rect.center(), egui::Align2::CENTER_CENTER, words, font, colour);
    if !state.enabled {
        let y = text.center().y;
        painter.line_segment(
            [egui::pos2(text.left(), y), egui::pos2(text.right(), y)],
            Stroke::new(foundations::BORDER_WIDTH, colour),
        );
    }
    if state.focused {
        atoms::focus_inside(painter, rect, radius, p.focus);
    }
}

/// A day number's font: the control size with tabular figures, emphasised
/// when the day is selected.
fn day_font(ui: &Ui, emphasis: bool) -> egui::FontId {
    let font = if emphasis {
        foundations::emphasis(ui, foundations::TEXT_CONTROL)
    } else {
        egui::FontId::proportional(foundations::TEXT_CONTROL)
    };
    foundations::tabular(ui, font)
}
