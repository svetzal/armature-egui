//! Armature's timestamp: a moment in words, absolute or relative.

use crate::dates::Date;
use crate::foundations;
use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId, Id, Response, Role, Ui};
use std::time::{Duration, SystemTime};

/// The words a [`Timestamp`] shows. [`TimestampWords::ENGLISH`] is the
/// default. `{amount}` and `{count}` mark where an amount or a number goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimestampWords<'a> {
    /// The month names, January first.
    pub months: [&'a str; 12],
    /// The zone after a time. Default "UTC".
    pub utc: &'a str,
    /// Less than a minute either way. Default "just now".
    pub just_now: &'a str,
    /// A moment in the past, with `{amount}`. Default "{amount} ago".
    pub past: &'a str,
    /// A moment ahead, with `{amount}`. Default "in {amount}".
    pub future: &'a str,
    /// One minute. Default "1 minute".
    pub minute: &'a str,
    /// More minutes, with `{count}`. Default "{count} minutes".
    pub minutes: &'a str,
    /// One hour. Default "1 hour".
    pub hour: &'a str,
    /// More hours, with `{count}`. Default "{count} hours".
    pub hours: &'a str,
    /// One day. Default "1 day".
    pub day: &'a str,
    /// More days, with `{count}`. Default "{count} days".
    pub days: &'a str,
    /// The words for no moment. Default "Not recorded".
    pub missing: &'a str,
}

impl TimestampWords<'static> {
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
        utc: "UTC",
        just_now: "just now",
        past: "{amount} ago",
        future: "in {amount}",
        minute: "1 minute",
        minutes: "{count} minutes",
        hour: "1 hour",
        hours: "{count} hours",
        day: "1 day",
        days: "{count} days",
        missing: "Not recorded",
    };
}

impl Default for TimestampWords<'static> {
    fn default() -> Self {
        Self::ENGLISH
    }
}

/// How much of a moment a [`Timestamp`] shows, always in UTC.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimestampFormat {
    /// The day: "September 26, 2026".
    Date,
    /// The day and the minute: "September 26, 2026, 14:05 UTC".
    #[default]
    DateTime,
    /// The day and the second: "September 26, 2026, 14:05:09 UTC".
    Precise,
}

/// What a timestamp was given, sorted into what it can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Moment<'a> {
    Missing,
    At(jiff::Timestamp),
    Day(Date),
    Recorded(&'a str),
}

impl<'a> Moment<'a> {
    /// Read `text` as an ISO 8601 date and time with an offset, then one
    /// without (taken as UTC), then a date; anything else is words recorded
    /// as they were.
    fn parse(text: &'a str) -> Self {
        let text_trimmed = text.trim();
        if text_trimmed.is_empty() {
            return Self::Missing;
        }
        if let Ok(at) = text_trimmed.parse::<jiff::Timestamp>() {
            return Self::At(at);
        }
        let has_time = text_trimmed.contains(['T', 't', ' ']);
        if !has_time && let Some(day) = Date::parse(text_trimmed) {
            return Self::Day(day);
        }
        if has_time
            && let Ok(civil) = text_trimmed.parse::<jiff::civil::DateTime>()
            && let Ok(at) = jiff::tz::Offset::UTC.to_timestamp(civil)
        {
            return Self::At(at);
        }
        Self::Recorded(text)
    }
}

/// A moment in words: Armature's `timestamp` atom.
///
/// Every moment shows in UTC, in one of three forms
/// ([`TimestampFormat`]): the day, the day and the minute (the default),
/// or the day and the second. [`Timestamp::relative`] shows how long ago or
/// how far ahead instead, such as "5 minutes ago", followed by the exact
/// moment in parentheses in muted words, so every reader has it without
/// hovering. The relative words count whole units from the `now` the
/// application gives and keep current on their own, changing within a
/// second of each whole unit passing, by egui's input time.
///
/// [`Timestamp::own_words`] shows the application's words in place of any
/// form. [`Timestamp::label`] comes before the words, such as "Observed".
/// With no moment the timestamp shows the missing words, "Not recorded", in
/// muted words and with no label; recorded words that are not a moment show
/// as they were recorded.
///
/// It takes the size and colour of the words around it, with tabular
/// figures. A moment is a `Time` node named by its words; the missing words
/// and recorded words are a `Label`. It takes no focus and is never a live
/// region.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{Timestamp, TimestampFormat};
/// use std::time::{Duration, SystemTime};
///
/// let observed = SystemTime::UNIX_EPOCH + Duration::from_secs(1_790_431_509);
/// ui.add(Timestamp::new(observed).label("Observed"));
/// ui.add(Timestamp::new(observed).format(TimestampFormat::Date));
/// ui.add(Timestamp::new(observed).relative(observed + Duration::from_secs(5_400)));
/// ui.add(Timestamp::parse("at boot, before the clock was set"));
/// ui.add(Timestamp::missing());
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use = "add the timestamp with `ui.add(timestamp)`"]
pub struct Timestamp<'a> {
    moment: Moment<'a>,
    format: TimestampFormat,
    now: Option<SystemTime>,
    own: Option<&'a str>,
    label: Option<&'a str>,
    words: TimestampWords<'a>,
}

impl<'a> Timestamp<'a> {
    const fn with(moment: Moment<'a>) -> Self {
        Self {
            moment,
            format: TimestampFormat::DateTime,
            now: None,
            own: None,
            label: None,
            words: TimestampWords::ENGLISH,
        }
    }

    /// The moment `at`. A moment outside the years -9999 to 9999 shows as
    /// missing.
    pub fn new(at: SystemTime) -> Self {
        Self::with(jiff::Timestamp::try_from(at).map_or(Moment::Missing, Moment::At))
    }

    /// A day without a time. It shows only its date and has no relative
    /// form.
    pub const fn day(day: Date) -> Self {
        Self::with(Moment::Day(day))
    }

    /// `text` read as an ISO 8601 date and time, such as recorded evidence:
    /// with an offset, it is shifted to UTC; without one, it is taken as
    /// UTC; a date alone is a day. Empty text is no moment, and other words
    /// show as they were recorded.
    pub fn parse(text: &'a str) -> Self {
        Self::with(Moment::parse(text))
    }

    /// No moment: the missing words.
    pub const fn missing() -> Self {
        Self::with(Moment::Missing)
    }

    /// How much of the moment shows. Default [`TimestampFormat::DateTime`].
    pub const fn format(mut self, format: TimestampFormat) -> Self {
        self.format = format;
        self
    }

    /// Show how long ago or how far ahead the moment is from `now`, then
    /// the exact moment in parentheses. `now` is the application's time of
    /// drawing; the words keep counting from it by egui's input time until
    /// the application gives another. A day has no relative form and shows
    /// its date; [`Timestamp::own_words`] replace the relative words.
    pub const fn relative(mut self, now: SystemTime) -> Self {
        self.now = Some(now);
        self
    }

    /// The application's words for the moment, in place of any form, such
    /// as a shorter form or a translation.
    pub const fn own_words(mut self, words: &'a str) -> Self {
        self.own = Some(words);
        self
    }

    /// Words before the timestamp's, such as "Observed". They do not show
    /// with the missing words.
    pub const fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    /// The words to show in place of the English defaults.
    pub const fn words(mut self, words: TimestampWords<'a>) -> Self {
        self.words = words;
        self
    }

    /// The parts to show, each with whether it is muted, and the node's
    /// role. `now` is the moment relative words count from.
    fn parts(&self, now: Option<jiff::Timestamp>) -> (Vec<(String, bool)>, Role) {
        let words = &self.words;
        let mut parts = Vec::new();
        let label = |parts: &mut Vec<(String, bool)>| {
            if let Some(label) = self.label {
                parts.push((format!("{label} "), false));
            }
        };
        match self.moment {
            Moment::Missing => {
                parts.push((words.missing.to_owned(), true));
                (parts, Role::Label)
            }
            Moment::Recorded(text) => {
                label(&mut parts);
                parts.push((text.to_owned(), false));
                (parts, Role::Label)
            }
            Moment::Day(day) => {
                label(&mut parts);
                let shown = self.own.map_or_else(|| day_words(day, words), str::to_owned);
                parts.push((shown, false));
                (parts, Role::Time)
            }
            Moment::At(at) => {
                label(&mut parts);
                let exact = absolute(at, self.format, words);
                match (self.own, now) {
                    (Some(own), _) => parts.push((own.to_owned(), false)),
                    (None, Some(now)) => {
                        parts.push((format!("{} ", relative(at, now, words)), false));
                        parts.push((format!("({exact})"), true));
                    }
                    (None, None) => parts.push((exact, false)),
                }
                (parts, Role::Time)
            }
        }
    }
}

impl egui::Widget for Timestamp<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let now = match (self.moment, self.own, self.now) {
            (Moment::At(at), None, Some(given)) => Some(counted_now(ui, at, given)),
            _ => None,
        };
        let (parts, role) = self.parts(now);
        if let (Some(now), Moment::At(at)) = (now, self.moment) {
            let wait = seconds_to_next_change(now.duration_since(at).as_secs_f64());
            ui.ctx().request_repaint_after(Duration::from_secs_f64(wait));
        }
        let parts: Vec<(&str, bool)> =
            parts.iter().map(|(text, muted)| (text.as_str(), *muted)).collect();
        show_words(ui, &parts, role)
    }
}

/// Draw `parts` as one run of words in the size and colour around them,
/// with tabular figures, muted where marked, wrapping as words do: a node
/// with `role`, named by all the words.
pub(crate) fn show_words(ui: &mut Ui, parts: &[(&str, bool)], role: Role) -> Response {
    let p = foundations::palette(ui);
    let base = ui
        .style()
        .override_font_id
        .clone()
        .unwrap_or_else(|| egui::TextStyle::Body.resolve(ui.style()));
    show_words_in(ui, parts, role, &base, ui.visuals().text_color(), p.muted)
}

/// Draw `parts` as [`show_words`] does, in `font`, `colour` and `muted`.
pub(crate) fn show_words_in(
    ui: &mut Ui,
    parts: &[(&str, bool)],
    role: Role,
    font: &FontId,
    colour: Color32,
    muted: Color32,
) -> Response {
    let font = foundations::tabular(ui, font.clone());
    let line = font.size * foundations::LINE_HEIGHT;
    let mut job = LayoutJob::default();
    for (text, is_muted) in parts {
        let format = TextFormat {
            font_id: font.clone(),
            line_height: Some(line),
            color: if *is_muted { muted } else { colour },
            ..Default::default()
        };
        job.append(text, 0.0, format);
    }
    let name: String = parts.iter().map(|(text, _)| *text).collect();
    let response = ui.add(egui::Label::new(job).wrap_mode(egui::TextWrapMode::Wrap));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(role);
        node.set_label(name);
    });
    response
}

/// The moment relative words count from: the application's `given` now,
/// moved on by the egui input time since that now was first drawn for
/// `at`.
fn counted_now(ui: &Ui, at: jiff::Timestamp, given: SystemTime) -> jiff::Timestamp {
    let Ok(given_at) = jiff::Timestamp::try_from(given) else {
        return at;
    };
    let id = Id::unique("armature_egui::Timestamp").with((at, given_at));
    let time = ui.input(|input| input.time);
    let since = ui.data_mut(|data| *data.get_temp_mut_or_insert_with(id, || time));
    let elapsed = jiff::SignedDuration::try_from_secs_f64((time - since).max(0.0))
        .unwrap_or(jiff::SignedDuration::ZERO);
    given_at.checked_add(elapsed).unwrap_or(given_at)
}

/// A minute, an hour and a day in seconds.
const MINUTE: i64 = 60;
const HOUR: i64 = 3_600;
const DAY: i64 = 86_400;

/// How long ago `at` was from `now`, or how far ahead, in whole units with
/// any part unit dropped.
fn relative(at: jiff::Timestamp, now: jiff::Timestamp, words: &TimestampWords<'_>) -> String {
    let seconds = now.as_second() - at.as_second();
    let gap = seconds.abs();
    let amount = if gap < MINUTE {
        return words.just_now.to_owned();
    } else if gap < HOUR {
        count(gap / MINUTE, words.minute, words.minutes)
    } else if gap < DAY {
        count(gap / HOUR, words.hour, words.hours)
    } else {
        count(gap / DAY, words.day, words.days)
    };
    let template = if seconds > 0 {
        words.past
    } else {
        words.future
    };
    template.replace("{amount}", &amount)
}

/// `one` for 1, else `many` with `{count}` replaced.
fn count(count: i64, one: &str, many: &str) -> String {
    if count == 1 {
        one.to_owned()
    } else {
        many.replace("{count}", &count.to_string())
    }
}

/// Seconds until the relative words for a moment `gap` seconds ago
/// (negative when ahead) next change, a little after the change.
fn seconds_to_next_change(gap: f64) -> f64 {
    const PAST_THE_CHANGE: f64 = 0.05;
    // The unit the words count in at `gap` seconds either way.
    let unit = |gap: f64| match gap {
        g if g < 3_600.0 => 60.0,
        g if g < 86_400.0 => 3_600.0,
        _ => 86_400.0,
    };
    let wait = if gap >= 0.0 {
        // The gap grows to the next whole unit.
        let size = unit(gap);
        ((gap / size).floor() + 1.0) * size - gap
    } else if -gap < 60.0 {
        // "just now" until the moment is a minute past.
        60.0 - gap
    } else {
        // The gap ahead shrinks below its whole units.
        let ahead = -gap;
        ahead.rem_euclid(unit(ahead))
    };
    wait + PAST_THE_CHANGE
}

/// `at` in `format`, in UTC.
fn absolute(at: jiff::Timestamp, format: TimestampFormat, words: &TimestampWords<'_>) -> String {
    let civil = jiff::tz::Offset::UTC.to_datetime(at);
    let month = words.months[usize::try_from(civil.month() - 1).unwrap_or(0)];
    let date = format!("{month} {}, {}", civil.day(), civil.year());
    match format {
        TimestampFormat::Date => date,
        TimestampFormat::DateTime => {
            format!("{date}, {:02}:{:02} {}", civil.hour(), civil.minute(), words.utc)
        }
        TimestampFormat::Precise => format!(
            "{date}, {:02}:{:02}:{:02} {}",
            civil.hour(),
            civil.minute(),
            civil.second(),
            words.utc
        ),
    }
}

/// `day` in words: "September 26, 2026".
fn day_words(day: Date, words: &TimestampWords<'_>) -> String {
    let month = words.months[usize::try_from(day.month() - 1).unwrap_or(0)];
    format!("{month} {}, {}", day.day(), day.year())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> jiff::Timestamp {
        text.parse().expect("a moment")
    }

    fn ago(seconds: i64) -> String {
        let now = at("2026-09-26T14:10:30Z");
        let then = now.checked_sub(jiff::SignedDuration::from_secs(seconds)).expect("in range");
        relative(then, now, &TimestampWords::ENGLISH)
    }

    #[test]
    fn the_forms_show_the_moment_in_utc() {
        let moment = at("2026-09-26T10:05:09-04:00");
        let words = TimestampWords::ENGLISH;
        assert_eq!(absolute(moment, TimestampFormat::Date, &words), "September 26, 2026");
        assert_eq!(
            absolute(moment, TimestampFormat::DateTime, &words),
            "September 26, 2026, 14:05 UTC"
        );
        assert_eq!(
            absolute(moment, TimestampFormat::Precise, &words),
            "September 26, 2026, 14:05:09 UTC"
        );
    }

    #[test]
    fn relative_words_count_whole_units_and_drop_part_units() {
        assert_eq!(ago(0), "just now");
        assert_eq!(ago(59), "just now");
        assert_eq!(ago(-59), "just now");
        assert_eq!(ago(60), "1 minute ago");
        assert_eq!(ago(119), "1 minute ago");
        assert_eq!(ago(321), "5 minutes ago");
        assert_eq!(ago(3_599), "59 minutes ago");
        assert_eq!(ago(3_600), "1 hour ago");
        assert_eq!(ago(9_000), "2 hours ago");
        assert_eq!(ago(86_399), "23 hours ago");
        assert_eq!(ago(86_400), "1 day ago");
        assert_eq!(ago(3 * 86_400 + 5), "3 days ago");
        assert_eq!(ago(-9_000), "in 2 hours");
        assert_eq!(ago(-60), "in 1 minute");
    }

    #[test]
    fn text_is_read_as_a_moment_a_day_or_recorded_words() {
        assert_eq!(Moment::parse(""), Moment::Missing);
        assert_eq!(Moment::parse("2026-09-26T14:05:09Z"), Moment::At(at("2026-09-26T14:05:09Z")));
        assert_eq!(
            Moment::parse("2026-09-26T10:05:09-04:00"),
            Moment::At(at("2026-09-26T14:05:09Z")),
            "shifted to UTC"
        );
        assert_eq!(
            Moment::parse("2026-09-26T14:05:09"),
            Moment::At(at("2026-09-26T14:05:09Z")),
            "a moment without a zone is UTC"
        );
        assert_eq!(
            Moment::parse("2026-09-26"),
            Moment::Day(Date::new(2026, 9, 26).expect("a day"))
        );
        assert_eq!(Moment::parse("at boot"), Moment::Recorded("at boot"));
    }

    #[test]
    fn the_next_change_comes_just_after_the_next_whole_unit() {
        let close = |got: f64, want: f64| assert!((got - want).abs() < 0.1, "{got} is not {want}");
        close(seconds_to_next_change(30.0), 30.0);
        close(seconds_to_next_change(90.0), 30.0);
        close(seconds_to_next_change(3_600.0 + 30.0), 3_570.0);
        close(seconds_to_next_change(-30.0), 90.0);
        close(seconds_to_next_change(-90.0), 30.0);
        close(seconds_to_next_change(-7_200.0 - 5.0), 5.0);
    }
}
