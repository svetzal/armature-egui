//! Calendar dates, and today's date for the components that show it.
//!
//! [`Date`], [`Month`] and [`Weekday`] carry the calendar arithmetic.
//! [`today`] is the date a date input steps an empty year to; an application, or a test, can set it with
//! [`set_today`].

/// The least and greatest year a date takes: four digits.
const YEAR_RANGE: (u32, u32) = (1, 9999);

/// A day in the Gregorian calendar, from the year 1 to 9999. Dates order as
/// time does.
///
/// ```
/// use armature_egui::dates::{Date, Weekday};
///
/// let date = Date::parse("2028-02-29").expect("a leap day");
/// assert_eq!(date.weekday(), Weekday::Tuesday);
/// assert_eq!(date.to_string(), "2028-02-29");
/// assert_eq!(Date::new(2026, 2, 29), None, "2026 has no leap day");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: u32,
    month: u32,
    day: u32,
}

impl Date {
    /// The date of `day` in `month` (1 to 12) of `year`, if there is one.
    #[must_use]
    pub fn new(year: u32, month: u32, day: u32) -> Option<Self> {
        let real = (YEAR_RANGE.0..=YEAR_RANGE.1).contains(&year)
            && (1..=12).contains(&month)
            && (1..=days_in_month(Some(year), Some(month))).contains(&day);
        real.then_some(Self { year, month, day })
    }

    /// The date written as `YYYY-MM-DD`, as a date input's value is, if it
    /// is one.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let parts = Parts::parse(Format::Date, text);
        Self::new(parts.get(0)?, parts.get(1)?, parts.get(2)?)
    }

    /// The year.
    #[must_use]
    pub fn year(self) -> u32 {
        self.year
    }

    /// The month, 1 to 12.
    #[must_use]
    pub fn month(self) -> u32 {
        self.month
    }

    /// The day of the month, from 1.
    #[must_use]
    pub fn day(self) -> u32 {
        self.day
    }

    /// The day of the week.
    #[must_use]
    pub fn weekday(self) -> Weekday {
        // 1 January 1970 was a Thursday.
        Weekday::from_sunday(self.days_since_1970() + 4)
    }

    /// The date `days` later, or earlier when negative, if it is within the
    /// years a date takes.
    #[must_use]
    pub fn add_days(self, days: i64) -> Option<Self> {
        Self::from_days_since_1970(self.days_since_1970().checked_add(days)?)
    }

    /// The same day `months` later, or earlier when negative, or the last
    /// day of that month when it is shorter.
    #[must_use]
    pub fn add_months(self, months: i64) -> Option<Self> {
        let month = Month::of(self).add_months(months)?;
        Self::new(month.year, month.month, self.day.min(month.days()))
    }

    /// Days from 1 January 1970, by the civil-from-days arithmetic of
    /// Howard Hinnant's "chrono-Compatible Low-Level Date Algorithms".
    fn days_since_1970(self) -> i64 {
        let (month, day) = (i64::from(self.month), i64::from(self.day));
        let year = i64::from(self.year) - i64::from(month <= 2);
        let era = year.div_euclid(400);
        let year_of_era = year - era * 400;
        let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146_097 + day_of_era - 719_468
    }

    /// The date `days` from 1 January 1970, the inverse of
    /// [`Date::days_since_1970`].
    fn from_days_since_1970(days: i64) -> Option<Self> {
        let days = days.checked_add(719_468)?;
        let era = days.div_euclid(146_097);
        let day_of_era = days - era * 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * shifted + 2) / 5 + 1;
        let month = if shifted < 10 {
            shifted + 3
        } else {
            shifted - 9
        };
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        Self::new(u32::try_from(year).ok()?, u32::try_from(month).ok()?, u32::try_from(day).ok()?)
    }
}

impl std::fmt::Display for Date {
    /// The date as `YYYY-MM-DD`, a date input's value.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// A month of a year: the month a calendar shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Month {
    year: u32,
    month: u32,
}

impl Month {
    /// `month` (1 to 12) of `year`, if there is one.
    #[must_use]
    pub fn new(year: u32, month: u32) -> Option<Self> {
        Date::new(year, month, 1).map(Self::of)
    }

    /// The month `date` is in.
    #[must_use]
    pub fn of(date: Date) -> Self {
        Self {
            year: date.year,
            month: date.month,
        }
    }

    /// The year.
    #[must_use]
    pub fn year(self) -> u32 {
        self.year
    }

    /// The month, 1 to 12.
    #[must_use]
    pub fn month(self) -> u32 {
        self.month
    }

    /// How many days the month has.
    #[must_use]
    pub fn days(self) -> u32 {
        days_in_month(Some(self.year), Some(self.month))
    }

    /// Its first day.
    #[must_use]
    pub fn first(self) -> Date {
        Date {
            year: self.year,
            month: self.month,
            day: 1,
        }
    }

    /// The month `months` later, or earlier when negative, if it is within
    /// the years a date takes.
    #[must_use]
    pub fn add_months(self, months: i64) -> Option<Self> {
        let index = i64::from(self.year) * 12 + i64::from(self.month) - 1 + months;
        Self::new(
            u32::try_from(index.div_euclid(12)).ok()?,
            u32::try_from(index.rem_euclid(12) + 1).ok()?,
        )
    }
}

/// A day of the week.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weekday {
    /// The first day of a week by default.
    Sunday,
    #[allow(missing_docs)]
    Monday,
    #[allow(missing_docs)]
    Tuesday,
    #[allow(missing_docs)]
    Wednesday,
    #[allow(missing_docs)]
    Thursday,
    #[allow(missing_docs)]
    Friday,
    #[allow(missing_docs)]
    Saturday,
}

impl Weekday {
    /// The seven days from Sunday.
    pub const ALL: [Self; 7] = [
        Self::Sunday,
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
    ];

    /// How many days the weekday comes after Sunday, 0 to 6.
    #[must_use]
    pub fn days_from_sunday(self) -> usize {
        self as usize
    }

    /// The weekday `days` after a Sunday.
    fn from_sunday(days: i64) -> Self {
        let index = usize::try_from(days.rem_euclid(7)).unwrap_or_default();
        Self::ALL[index]
    }
}

/// Today's date as `ctx`'s components see it: the date [`set_today`] gave,
/// or else the system clock's date in UTC.
///
/// The standard library has no time zone, so from the evening in the
/// Americas, and until the morning east of Greenwich, the system clock's
/// date in UTC is not the local date. An application that knows the local
/// date sets it with [`set_today`].
#[must_use]
pub fn today(ctx: &egui::Context) -> Date {
    ctx.data(|data| data.get_temp::<Date>(today_id())).unwrap_or_else(system_today)
}

/// Make `today` the date [`today`] gives for `ctx`, or with `None`, go back
/// to the system clock.
pub fn set_today(ctx: &egui::Context, today: Option<Date>) {
    ctx.data_mut(|data| {
        if let Some(today) = today {
            data.insert_temp(today_id(), today);
        } else {
            data.remove::<Date>(today_id());
        }
    });
}

fn today_id() -> egui::Id {
    egui::Id::unique("armature_egui::dates::today")
}

/// The system clock's date in UTC.
fn system_today() -> Date {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let days = i64::try_from(seconds / 86_400).unwrap_or_default();
    Date::from_days_since_1970(days).unwrap_or(Date {
        year: 1970,
        month: 1,
        day: 1,
    })
}

/// Whether `year` has a 29 February, in the Gregorian calendar.
pub(crate) fn is_leap_year(year: u32) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

/// How many days `month` (1 to 12) of `year` has. With no year, February has
/// 29 days, the most it can have; with no month, a month has 31.
pub(crate) fn days_in_month(year: Option<u32>, month: Option<u32>) -> u32 {
    match month {
        Some(2) if year.is_none_or(is_leap_year) => 29,
        Some(2) => 28,
        Some(4 | 6 | 9 | 11) => 30,
        _ => 31,
    }
}

/// What a set of [`Parts`] holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
    /// Year, month and day, as `YYYY-MM-DD`.
    Date,
    /// Hours and minutes, and seconds when the value has them, as `HH:MM` or
    /// `HH:MM:SS`, on a 24-hour clock.
    Time,
}

/// One part of a date or time: what it is called and the values it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Segment {
    /// The part's name for assistive technology.
    pub(crate) name: &'static str,
    /// The words shown while the part is empty.
    pub(crate) placeholder: &'static str,
    /// How many digits the part shows, with leading zeros.
    pub(crate) width: usize,
    /// How many digits can be typed into it.
    pub(crate) digits: usize,
    pub(crate) min: u32,
    pub(crate) max: u32,
}

/// The years a year part wraps within, those of `min` and `max`, and the
/// current year, which an empty year goes to without them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Years {
    pub(crate) min: Option<u32>,
    pub(crate) max: Option<u32>,
    pub(crate) current: u32,
}

impl Years {
    /// The year an empty year goes to on Up or Down, where the years wrap
    /// within `least` and `most`.
    fn empty_year(self, up: bool, least: u32, most: u32) -> u32 {
        match (up, self.min, self.max) {
            (true, Some(min), _) => min,
            (true, None, Some(max)) if self.current > max => least,
            (false, _, Some(max)) => max,
            (false, Some(min), None) if self.current < min => most,
            _ => self.current,
        }
    }

    /// The years of the dates `min` and `max`, where each is a date as
    /// `YYYY-MM-DD`, and the `current` year.
    pub(crate) fn of(min: Option<&str>, max: Option<&str>, current: u32) -> Self {
        let year = |bound: Option<&str>| {
            bound.and_then(|bound| Parts::parse(Format::Date, bound).values[0])
        };
        Self {
            min: year(min),
            max: year(max),
            current,
        }
    }
}

/// The greatest year a year part takes, as a browser's.
const PART_YEAR_MAX: u32 = 275_760;

/// A date or time as its parts, each of which may be empty while the person
/// fills it in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Parts {
    format: Format,
    values: Vec<Option<u32>>,
}

impl Parts {
    /// The parts of `text`, a date as `YYYY-MM-DD` or a time as `HH:MM` or
    /// `HH:MM:SS`. Text that is not one, such as an empty value, gives empty
    /// parts: three for a date, hours and minutes for a time.
    pub(crate) fn parse(format: Format, text: &str) -> Self {
        let (shapes, empty): (&[&[usize]], usize) = match format {
            Format::Date => (&[&[4, 2, 2], &[5, 2, 2], &[6, 2, 2]], 3),
            Format::Time => (&[&[2, 2], &[2, 2, 2]], 2),
        };
        let separator = match format {
            Format::Date => '-',
            Format::Time => ':',
        };
        let pieces: Vec<&str> = text.trim().split(separator).collect();
        let values = shapes
            .iter()
            .find(|widths| {
                widths.len() == pieces.len()
                    && widths.iter().zip(&pieces).all(|(width, piece)| {
                        piece.len() == *width && piece.bytes().all(|b| b.is_ascii_digit())
                    })
            })
            .map_or_else(
                || vec![None; empty],
                |_| pieces.iter().map(|piece| piece.parse().ok()).collect(),
            );
        Self { format, values }
    }

    /// A time's parts with a seconds part when a browser shows one: when
    /// the seconds are not zero, or when `by_step`, because the input's step
    /// is not a whole number of minutes. A date's parts are unchanged.
    pub(crate) fn with_seconds(mut self, by_step: bool) -> Self {
        if self.format == Format::Time {
            match (self.values.len(), self.get(2)) {
                (3, Some(0)) if !by_step => self.values.truncate(2),
                (2, _) if by_step => {
                    let seconds = self.get(0).map(|_| 0);
                    self.values.push(seconds);
                }
                _ => {}
            }
        }
        self
    }

    /// How many parts there are.
    pub(crate) fn len(&self) -> usize {
        self.values.len()
    }

    /// The separator shown between two parts.
    pub(crate) fn separator(&self) -> &'static str {
        match self.format {
            Format::Date => "-",
            Format::Time => ":",
        }
    }

    /// The value of part `index`, if it has one.
    pub(crate) fn get(&self, index: usize) -> Option<u32> {
        self.values.get(index).copied().flatten()
    }

    /// What part `index` is, and the values it takes. A day takes 1 to 31
    /// whatever the month, as a browser's.
    pub(crate) fn segment(&self, index: usize) -> Segment {
        let two = |name, placeholder, max| Segment {
            name,
            placeholder,
            width: 2,
            digits: 2,
            min: 0,
            max,
        };
        match (self.format, index) {
            (Format::Date, 0) => Segment {
                name: "Year",
                placeholder: "yyyy",
                width: 4,
                digits: 6,
                min: 1,
                max: PART_YEAR_MAX,
            },
            (Format::Date, 1) => Segment {
                min: 1,
                ..two("Month", "mm", 12)
            },
            (Format::Date, _) => Segment {
                min: 1,
                ..two("Day", "dd", 31)
            },
            (Format::Time, 0) => two("Hours", "--", 23),
            (Format::Time, 1) => two("Minutes", "--", 59),
            (Format::Time, _) => two("Seconds", "--", 59),
        }
    }

    /// The words part `index` shows: its value with leading zeros, or its
    /// placeholder while it is empty.
    pub(crate) fn words(&self, index: usize) -> String {
        let segment = self.segment(index);
        self.get(index).map_or_else(
            || segment.placeholder.to_owned(),
            |value| format!("{value:0width$}", width = segment.width),
        )
    }

    /// Empty part `index`.
    pub(crate) fn clear(&mut self, index: usize) {
        if let Some(value) = self.values.get_mut(index) {
            *value = None;
        }
    }

    /// Change part `index` by one, up or down, as Armature's contract sets
    /// it. A part wraps from its greatest value to its least and back. An
    /// empty part goes to its least value on Up and its greatest on Down.
    /// The year wraps within `years`, and from a year outside them Up goes
    /// to the least and Down to the greatest. An empty year goes to the year
    /// of `min` on Up; with no `min`, to the current year, or to year 1 if
    /// the current year is after `max`. On Down it goes to the year of
    /// `max`; with no `max`, to the current year, or to the greatest year if
    /// the current year is before `min`. So a browser does.
    pub(crate) fn step(&mut self, index: usize, up: bool, years: Years) {
        let segment = self.segment(index);
        let year = self.format == Format::Date && index == 0;
        let (least, most) = if year {
            (years.min.unwrap_or(segment.min), years.max.unwrap_or(segment.max))
        } else {
            (segment.min, segment.max)
        };
        let next = match self.get(index) {
            None if year => Some(years.empty_year(up, least, most)),
            None => Some(if up { least } else { most }),
            Some(value) if value < least || value > most => Some(if up { least } else { most }),
            Some(value) if up => Some(if value >= most { least } else { value + 1 }),
            Some(value) => Some(if value <= least { most } else { value - 1 }),
        };
        if let Some(slot) = self.values.get_mut(index) {
            *slot = next.or(*slot);
        }
    }

    /// Type `digit` into part `index`, after the digits in `typed`, which the
    /// person has typed into it since it took the focus; `typed` gains it.
    /// When the digits would make more than the part's greatest value, the
    /// part starts again from this digit. Returns whether the part is
    /// complete: no further digit can give a value in its range.
    pub(crate) fn type_digit(&mut self, index: usize, typed: &mut String, digit: char) -> bool {
        let segment = self.segment(index);
        typed.push(digit);
        let parse = |text: &str| text.parse::<u32>().unwrap_or(0);
        if typed.len() > segment.digits || parse(typed) > segment.max {
            typed.clear();
            typed.push(digit);
        }
        let value = parse(typed);
        if let Some(slot) = self.values.get_mut(index) {
            *slot = Some(value);
        }
        typed.len() >= segment.digits || value * 10 > segment.max
    }

    /// The value the parts make: a date as `YYYY-MM-DD` or a time as
    /// `HH:MM` or `HH:MM:SS`. While a part is empty or the parts make no
    /// real date or time, such as 31 April, the value is empty, as a
    /// browser's.
    pub(crate) fn value(&self) -> String {
        let in_range = (0..self.len()).all(|index| {
            let segment = self.segment(index);
            self.get(index)
                .is_some_and(|value| (segment.min..=segment.max).contains(&value))
        });
        let real = in_range
            && (self.format == Format::Time
                || self.get(2) <= Some(days_in_month(self.get(0), self.get(1))));
        if !real {
            return String::new();
        }
        (0..self.len())
            .map(|index| self.words(index))
            .collect::<Vec<_>>()
            .join(self.separator())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(text: &str) -> Parts {
        Parts::parse(Format::Date, text)
    }

    fn time(text: &str) -> Parts {
        Parts::parse(Format::Time, text)
    }

    /// No bounds, in 2026.
    const UNBOUNDED: Years = Years {
        min: None,
        max: None,
        current: 2026,
    };

    fn years(min: u32, max: u32) -> Years {
        Years {
            min: Some(min),
            max: Some(max),
            ..UNBOUNDED
        }
    }

    fn day(year: u32, month: u32, day: u32) -> Date {
        Date::new(year, month, day).expect("a real date")
    }

    #[test]
    fn a_leap_year_is_every_fourth_but_not_a_century_unless_the_fourth() {
        assert!(is_leap_year(2028));
        assert!(!is_leap_year(2026));
        assert!(!is_leap_year(1900));
        assert!(is_leap_year(2000));
    }

    #[test]
    fn a_month_has_its_days_and_february_follows_the_year() {
        assert_eq!(days_in_month(Some(2026), Some(1)), 31);
        assert_eq!(days_in_month(Some(2026), Some(4)), 30);
        assert_eq!(days_in_month(Some(2026), Some(2)), 28);
        assert_eq!(days_in_month(Some(2028), Some(2)), 29);
        assert_eq!(days_in_month(None, Some(2)), 29, "February at its most");
        assert_eq!(days_in_month(Some(2026), None), 31, "a month at its most");
    }

    #[test]
    fn a_date_or_time_parses_into_its_parts_and_composes_back() {
        assert_eq!(date("2028-03-15").value(), "2028-03-15");
        assert_eq!(time("10:30").value(), "10:30");
        assert_eq!(time("10:30:05").value(), "10:30:05");
        assert_eq!(time("10:30:05").len(), 3);
    }

    #[test]
    fn text_that_is_not_a_date_or_time_gives_empty_parts() {
        for text in ["", "2028-3-15", "March 15", "2028-03-15-01"] {
            let parts = date(text);
            assert_eq!(parts.len(), 3, "{text}");
            assert_eq!(parts.get(0), None, "{text}");
            assert_eq!(parts.value(), "", "{text}");
        }
        assert_eq!(time("9:30").len(), 2);
        assert_eq!(time("9:30").words(0), "--");
    }

    #[test]
    fn empty_parts_show_their_placeholders_and_values_their_zeros() {
        let parts = date("");
        let shown: Vec<_> = (0..3).map(|index| parts.words(index)).collect();
        assert_eq!(shown, ["yyyy", "mm", "dd"]);
        assert_eq!(date("0987-03-05").words(0), "0987");
        assert_eq!(date("0987-03-05").words(2), "05");
    }

    #[test]
    fn up_and_down_change_a_part_by_one_and_wrap() {
        let mut parts = date("2028-12-31");
        parts.step(1, true, UNBOUNDED);
        assert_eq!(parts.value(), "2028-01-31", "the month wraps, the year stays");
        parts.step(2, true, UNBOUNDED);
        assert_eq!(parts.value(), "2028-01-01");
        parts.step(2, false, UNBOUNDED);
        assert_eq!(parts.value(), "2028-01-31");

        let mut clock = time("23:59");
        clock.step(0, true, UNBOUNDED);
        clock.step(1, true, UNBOUNDED);
        assert_eq!(clock.value(), "00:00");
        clock.step(1, false, UNBOUNDED);
        assert_eq!(clock.value(), "00:59", "the hour is not carried");
    }

    // Armature's browser test: the day wraps from 31 to 1 whatever the
    // month, and a day the month lacks empties the value.
    #[test]
    fn a_day_wraps_from_31_to_1_whatever_the_month() {
        let mut parts = date("2028-02-28");
        let mut seen = vec![];
        for up in [true, true, true, true, false] {
            parts.step(2, up, UNBOUNDED);
            seen.push((parts.get(2).unwrap(), parts.value()));
        }
        let expected = [
            (29, "2028-02-29"),
            (30, ""),
            (31, ""),
            (1, "2028-02-01"),
            (31, ""),
        ];
        let expected: Vec<_> =
            expected.iter().map(|(day, value)| (*day, (*value).to_owned())).collect();
        assert_eq!(seen, expected);
    }

    #[test]
    fn the_year_wraps_within_the_years_of_min_and_max() {
        let bounds = years(2027, 2029);
        let mut parts = date("2028-03-15");
        let mut stepped = vec![];
        for up in [true, true, false] {
            parts.step(0, up, bounds);
            stepped.push(parts.get(0).unwrap());
        }
        assert_eq!(stepped, [2029, 2027, 2029]);
    }

    #[test]
    fn from_a_year_outside_them_up_goes_to_min_and_down_to_max() {
        let bounds = years(2027, 2029);
        for (from, up, to) in [
            ("2026-12-31", true, 2027),
            ("2026-12-31", false, 2029),
            ("2031-12-31", true, 2027),
            ("2031-12-31", false, 2029),
        ] {
            let mut parts = date(from);
            parts.step(0, up, bounds);
            assert_eq!(parts.get(0), Some(to), "{from} up {up}");
        }
    }

    // Armature's browser test, with the current year 2031.
    #[test]
    fn an_empty_year_goes_to_a_bound_year_or_the_current_year() {
        let bounds = |min, max| Years {
            min,
            max,
            current: 2031,
        };
        for (case, years, up, down) in [
            ("no bounds", bounds(None, None), 2031, 2031),
            ("both bounds", bounds(Some(2027), Some(2029)), 2027, 2029),
            ("min before now", bounds(Some(2027), None), 2027, 2031),
            ("min after now", bounds(Some(2035), None), 2035, 275_760),
            ("max after now", bounds(None, Some(2035)), 2031, 2035),
            ("max before now", bounds(None, Some(2029)), 1, 2029),
        ] {
            let stepped = |key_up| {
                let mut parts = date("");
                parts.step(0, key_up, years);
                parts.get(0)
            };
            assert_eq!((stepped(true), stepped(false)), (Some(up), Some(down)), "{case}");
        }
    }

    // Armature's browser test: which values and steps show seconds.
    #[test]
    fn a_time_shows_seconds_when_they_are_not_zero_or_the_step_needs_them() {
        for (value, by_step, shown) in [
            ("10:30:15", false, true),
            ("10:30", false, false),
            ("10:30:00", false, false),
            ("10:30", true, true),
            ("", true, true),
        ] {
            let parts = time(value).with_seconds(by_step);
            assert_eq!(parts.len() == 3, shown, "{value} by step {by_step}");
        }
        assert_eq!(time("10:30").with_seconds(true).value(), "10:30:00");
        assert_eq!(date("2028-03-15").with_seconds(true).len(), 3);
    }

    #[test]
    fn changing_the_month_never_changes_the_day() {
        let mut parts = date("2028-01-31");
        parts.step(1, true, UNBOUNDED);
        assert_eq!((parts.get(1), parts.get(2), parts.value()), (Some(2), Some(31), String::new()));
        parts.step(1, true, UNBOUNDED);
        assert_eq!(parts.value(), "2028-03-31");
    }

    #[test]
    fn an_empty_part_goes_to_its_least_on_up_and_its_greatest_on_down() {
        let mut parts = date("");
        parts.step(1, true, UNBOUNDED);
        parts.step(2, false, UNBOUNDED);
        assert_eq!((parts.get(1), parts.get(2)), (Some(1), Some(31)));
        let mut clock = time("");
        clock.step(0, false, UNBOUNDED);
        assert_eq!(clock.get(0), Some(23));
    }

    #[test]
    fn the_years_are_those_of_well_formed_bounds() {
        assert_eq!(Years::of(Some("2027-01-01"), Some("2029-12-31"), 2026), years(2027, 2029));
        assert_eq!(Years::of(Some("2027"), None, 2026), UNBOUNDED);
    }

    #[test]
    fn a_year_takes_up_to_six_digits_and_is_complete_at_the_sixth() {
        let mut parts = date("");
        let mut typed = String::new();
        let complete: Vec<_> =
            "202810".chars().map(|digit| parts.type_digit(0, &mut typed, digit)).collect();
        assert_eq!(complete, [false, false, false, false, false, true]);
        assert_eq!(parts.get(0), Some(202_810));
        assert_eq!(parts.words(0), "202810");
        assert_eq!(date("0002-01-01").words(0), "0002");
    }

    #[test]
    fn a_month_is_complete_after_2_to_9_or_after_two_digits() {
        let mut parts = date("");
        let mut typed = String::new();
        assert!(!parts.type_digit(1, &mut typed, '1'), "10 to 12 may follow");
        assert!(parts.type_digit(1, &mut typed, '1'));
        assert_eq!(parts.get(1), Some(11));
        for digit in '2'..='9' {
            let mut typed = String::new();
            assert!(parts.type_digit(1, &mut typed, digit), "{digit}");
        }
        let mut clock = time("");
        let mut typed = String::new();
        assert!(clock.type_digit(0, &mut typed, '9'), "no hour is 90 or more");
        assert!(!clock.type_digit(1, &mut String::new(), '4'), "40 to 49 may follow");
    }

    #[test]
    fn a_digit_that_would_make_too_much_starts_the_part_again() {
        let mut parts = date("");
        let mut typed = String::new();
        parts.type_digit(1, &mut typed, '1');
        parts.type_digit(1, &mut typed, '3');
        assert_eq!(parts.get(1), Some(3));
        assert_eq!(typed, "3");
    }

    #[test]
    fn a_part_typed_as_zero_leaves_no_value_until_it_is_real() {
        let mut parts = date("2028-03-15");
        let mut typed = String::new();
        parts.type_digit(2, &mut typed, '0');
        assert_eq!(parts.words(2), "00");
        assert_eq!(parts.value(), "");
        parts.type_digit(2, &mut typed, '7');
        assert_eq!(parts.value(), "2028-03-07");
    }

    #[test]
    fn a_cleared_part_leaves_no_value() {
        let mut parts = time("10:30");
        parts.clear(1);
        assert_eq!(parts.words(1), "--");
        assert_eq!(parts.value(), "");
    }

    #[test]
    fn a_date_is_real_or_none() {
        assert_eq!(Date::new(2028, 2, 29).map(Date::day), Some(29));
        for (year, month, day) in [
            (2026, 2, 29),
            (2026, 13, 1),
            (2026, 4, 31),
            (0, 1, 1),
            (10_000, 1, 1),
            (2026, 1, 0),
        ] {
            assert_eq!(Date::new(year, month, day), None, "{year}-{month}-{day}");
        }
        assert_eq!(Date::parse("2026-12-08"), Some(day(2026, 12, 8)));
        assert_eq!(Date::parse("2026-02-30"), None);
        assert_eq!(Date::parse("8 December"), None);
        assert_eq!(day(987, 3, 5).to_string(), "0987-03-05");
        assert!(day(2026, 12, 31) < day(2027, 1, 1));
    }

    #[test]
    fn a_date_knows_its_weekday() {
        assert_eq!(day(1970, 1, 1).weekday(), Weekday::Thursday);
        assert_eq!(day(2026, 12, 8).weekday(), Weekday::Tuesday);
        assert_eq!(day(2000, 2, 29).weekday(), Weekday::Tuesday);
        assert_eq!(day(1, 1, 1).weekday(), Weekday::Monday);
        assert_eq!(day(9999, 12, 31).weekday(), Weekday::Friday);
        assert_eq!(Weekday::Saturday.days_from_sunday(), 6);
    }

    #[test]
    fn days_add_across_months_years_and_leap_days() {
        assert_eq!(day(2026, 12, 31).add_days(1), Some(day(2027, 1, 1)));
        assert_eq!(day(2028, 3, 1).add_days(-1), Some(day(2028, 2, 29)));
        assert_eq!(day(1969, 12, 31).add_days(366), Some(day(1971, 1, 1)));
        assert_eq!(day(1, 1, 1).add_days(-1), None, "before the year 1");
        assert_eq!(day(9999, 12, 31).add_days(1), None, "after 9999");
    }

    #[test]
    fn months_add_to_the_same_day_or_the_last_of_a_shorter_month() {
        assert_eq!(day(2028, 1, 31).add_months(1), Some(day(2028, 2, 29)));
        assert_eq!(day(2028, 3, 15).add_months(-3), Some(day(2027, 12, 15)));
        assert_eq!(day(2028, 2, 29).add_months(12), Some(day(2029, 2, 28)));
        assert_eq!(day(9999, 12, 1).add_months(1), None);
    }

    #[test]
    fn a_month_knows_its_days_and_first_day() {
        let month = Month::of(day(2028, 2, 14));
        assert_eq!((month.year(), month.month()), (2028, 2));
        assert_eq!(month.days(), 29);
        assert_eq!(month.first(), day(2028, 2, 1));
        assert_eq!(month.add_months(-2), Month::new(2027, 12));
        assert_eq!(Month::new(2028, 0), None);
    }

    #[test]
    fn today_is_the_date_set_or_else_the_system_clock_date() {
        let ctx = egui::Context::default();
        set_today(&ctx, Some(day(2028, 3, 15)));
        assert_eq!(today(&ctx), day(2028, 3, 15));
        set_today(&ctx, None);
        let clock = today(&ctx);
        assert!(clock >= day(2026, 1, 1), "{clock}");
    }
}
