//! Dates and times of day as the parts a person edits, and the calendar
//! arithmetic those parts need. Pure: no clock, no egui.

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
    /// How many digits the part shows.
    pub(crate) width: usize,
    pub(crate) min: u32,
    pub(crate) max: u32,
}

/// The years a year part wraps within: those of `min` and `max`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Years {
    pub(crate) min: Option<u32>,
    pub(crate) max: Option<u32>,
}

impl Years {
    /// The years of the dates `min` and `max`, where each is a date as
    /// `YYYY-MM-DD`.
    pub(crate) fn of(min: Option<&str>, max: Option<&str>) -> Self {
        let year = |bound: Option<&str>| {
            bound.and_then(|bound| Parts::parse(Format::Date, bound).values[0])
        };
        Self {
            min: year(min),
            max: year(max),
        }
    }
}

/// The least and greatest year a year part takes, four digits.
const YEAR_RANGE: (u32, u32) = (1, 9999);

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
            Format::Date => (&[&[4, 2, 2]], 3),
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

    /// What part `index` is, and the values it takes as the other parts
    /// stand: a day takes the days of its month.
    pub(crate) fn segment(&self, index: usize) -> Segment {
        let two = |name, placeholder, max| Segment {
            name,
            placeholder,
            width: 2,
            min: 0,
            max,
        };
        match (self.format, index) {
            (Format::Date, 0) => Segment {
                name: "Year",
                placeholder: "yyyy",
                width: 4,
                min: YEAR_RANGE.0,
                max: YEAR_RANGE.1,
            },
            (Format::Date, 1) => Segment {
                min: 1,
                ..two("Month", "mm", 12)
            },
            (Format::Date, _) => Segment {
                min: 1,
                ..two("Day", "dd", days_in_month(self.get(0), self.get(1)))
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
    /// to the least and Down to the greatest; an empty year goes to the year
    /// of `min` on Up and of `max` on Down, and stays empty without it.
    pub(crate) fn step(&mut self, index: usize, up: bool, years: Years) {
        let segment = self.segment(index);
        let year = self.format == Format::Date && index == 0;
        let (least, most) = if year {
            (years.min.unwrap_or(YEAR_RANGE.0), years.max.unwrap_or(YEAR_RANGE.1))
        } else {
            (segment.min, segment.max)
        };
        let next = match self.get(index) {
            None if year => {
                if up {
                    years.min
                } else {
                    years.max
                }
            }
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
    /// complete: it has all its digits, or another digit would make too
    /// much.
    pub(crate) fn type_digit(&mut self, index: usize, typed: &mut String, digit: char) -> bool {
        let segment = self.segment(index);
        typed.push(digit);
        let parse = |text: &str| text.parse::<u32>().unwrap_or(0);
        if typed.len() > segment.width || parse(typed) > segment.max {
            typed.clear();
            typed.push(digit);
        }
        let value = parse(typed);
        if let Some(slot) = self.values.get_mut(index) {
            *slot = Some(value);
        }
        typed.len() >= segment.width || value * 10 > segment.max
    }

    /// The value the parts make: a date as `YYYY-MM-DD` or a time as
    /// `HH:MM` or `HH:MM:SS`. While a part is empty or the parts make no
    /// real date or time, such as 31 April, the value is empty, as a
    /// browser's.
    pub(crate) fn value(&self) -> String {
        let real = (0..self.len()).all(|index| {
            let segment = self.segment(index);
            self.get(index)
                .is_some_and(|value| (segment.min..=segment.max).contains(&value))
        });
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

    fn years(min: u32, max: u32) -> Years {
        Years {
            min: Some(min),
            max: Some(max),
        }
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
        parts.step(1, true, Years::default());
        assert_eq!(parts.value(), "2028-01-31", "the month wraps, the year stays");
        parts.step(2, true, Years::default());
        assert_eq!(parts.value(), "2028-01-01");
        parts.step(2, false, Years::default());
        assert_eq!(parts.value(), "2028-01-31");

        let mut clock = time("23:59");
        clock.step(0, true, Years::default());
        clock.step(1, true, Years::default());
        assert_eq!(clock.value(), "00:00");
        clock.step(1, false, Years::default());
        assert_eq!(clock.value(), "00:59", "the hour is not carried");
    }

    #[test]
    fn a_day_wraps_within_the_days_of_its_month() {
        let mut parts = date("2026-02-28");
        parts.step(2, true, Years::default());
        assert_eq!(parts.value(), "2026-02-01");
        let mut leap = date("2028-02-01");
        leap.step(2, false, Years::default());
        assert_eq!(leap.value(), "2028-02-29");
    }

    #[test]
    fn a_month_that_cannot_hold_the_day_leaves_no_value() {
        let mut parts = date("2028-01-31");
        parts.step(1, true, Years::default());
        assert_eq!(parts.words(1), "02");
        assert_eq!(parts.words(2), "31", "the day is not changed");
        assert_eq!(parts.value(), "", "31 February is no date");
    }

    // The contract's examples, as Armature's browser tests state them.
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

    #[test]
    fn an_empty_year_goes_to_a_bound_year_and_stays_empty_without_one() {
        let mut parts = date("");
        parts.step(0, true, years(2027, 2029));
        assert_eq!(parts.get(0), Some(2027));
        let mut parts = date("");
        parts.step(0, false, years(2027, 2029));
        assert_eq!(parts.get(0), Some(2029));
        let mut parts = date("");
        parts.step(0, true, Years::default());
        assert_eq!(parts.get(0), None);
    }

    #[test]
    fn an_empty_part_goes_to_its_least_on_up_and_its_greatest_on_down() {
        let mut parts = date("");
        parts.step(1, true, Years::default());
        parts.step(2, false, Years::default());
        assert_eq!((parts.get(1), parts.get(2)), (Some(1), Some(31)));
        let mut clock = time("");
        clock.step(0, false, Years::default());
        assert_eq!(clock.get(0), Some(23));
    }

    #[test]
    fn the_years_are_those_of_well_formed_bounds() {
        assert_eq!(Years::of(Some("2027-01-01"), Some("2029-12-31")), years(2027, 2029));
        assert_eq!(Years::of(Some("2027"), None), Years::default());
    }

    #[test]
    fn typing_fills_a_part_and_says_when_it_is_complete() {
        let mut parts = date("");
        let mut typed = String::new();
        let complete: Vec<_> =
            "2028".chars().map(|digit| parts.type_digit(0, &mut typed, digit)).collect();
        assert_eq!(complete, [false, false, false, true]);
        assert_eq!(parts.get(0), Some(2028));

        let mut typed = String::new();
        assert!(!parts.type_digit(1, &mut typed, '1'), "10 to 12 may follow");
        assert!(parts.type_digit(1, &mut typed, '1'));
        assert_eq!(parts.get(1), Some(11));

        let mut typed = String::new();
        assert!(parts.type_digit(1, &mut typed, '4'), "no month is 40 or more");
        assert_eq!(parts.get(1), Some(4));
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
}
