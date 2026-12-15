//! Localized date/time string conversion declarations
//! (`blender::date_string` in the original header).
//!
//! Localization is based on the CLDR conventions of the current locale;
//! the concrete pattern tables live in `intern/date_string.cc`. This file
//! carries the format enums, a `std::tm` stand-in, and the API surface as
//! a trait so callers can be written against it before wiring.

pub const ORIGINAL_PATH: &str = "source/blender/blentranslation/BLT_date_string.hh";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written";

/// Date ordering / separator convention. Discriminants match the original.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DateFormat {
    /// Convention based on output language (locale pattern table).
    #[default]
    Default = 0,
    /// `dd/mm/yyyy` (little-endian, slash).
    LeSlash = 1,
    /// `dd.mm.yyyy`.
    LeDot = 2,
    /// `dd-mm-yyyy`.
    LeDash = 3,
    /// `mm/dd/yyyy` (middle-endian, slash).
    MeSlash = 4,
    /// `yyyy/mm/dd` (big-endian, slash).
    BeSlash = 5,
    /// `yyyy.mm.dd`.
    BeDot = 6,
    /// `yyyy-mm-dd`.
    BeDash = 7,
}

impl DateFormat {
    pub const ALL: [DateFormat; 8] = [
        DateFormat::Default,
        DateFormat::LeSlash,
        DateFormat::LeDot,
        DateFormat::LeDash,
        DateFormat::MeSlash,
        DateFormat::BeSlash,
        DateFormat::BeDot,
        DateFormat::BeDash,
    ];

    pub fn from_u8(v: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|f| *f as u8 == v)
    }

    /// Explicit numeric pattern (`{d}`/`{m}`/`{Y}` placeholders), or `None`
    /// for `Default`, whose pattern comes from the locale table.
    pub fn explicit_pattern(self) -> Option<&'static str> {
        Some(match self {
            DateFormat::Default => return None,
            DateFormat::LeSlash => "{d:02}/{m:02}/{Y}",
            DateFormat::LeDot => "{d:02}.{m:02}.{Y}",
            DateFormat::LeDash => "{d:02}-{m:02}-{Y}",
            DateFormat::MeSlash => "{m:02}/{d:02}/{Y}",
            DateFormat::BeSlash => "{Y}/{m:02}/{d:02}",
            DateFormat::BeDot => "{Y}.{m:02}.{d:02}",
            DateFormat::BeDash => "{Y}-{m:02}-{d:02}",
        })
    }

    pub fn is_big_endian(self) -> bool {
        matches!(self, DateFormat::BeSlash | DateFormat::BeDot | DateFormat::BeDash)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TimeFormat {
    /// `23:59`.
    #[default]
    H24 = 0,
    /// `11:59 PM`.
    H12 = 1,
}

impl TimeFormat {
    pub fn pattern(self) -> &'static str {
        match self {
            TimeFormat::H24 => "{H:02}:{M:02}",
            TimeFormat::H12 => "{I}:{M:02} {p}",
        }
    }
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(TimeFormat::H24),
            1 => Some(TimeFormat::H12),
            _ => None,
        }
    }
}

/// Stand-in for `std::tm` with the C field conventions preserved:
/// `mon` is 0-based, `year` is years since 1900, `yday` is 0-based.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tm {
    pub sec: i32,
    pub min: i32,
    pub hour: i32,
    pub mday: i32,
    pub mon: i32,
    pub year: i32,
    pub wday: i32,
    pub yday: i32,
    pub isdst: i32,
}

impl Tm {
    pub fn full_year(&self) -> i32 {
        self.year + 1900
    }
    /// 1-based month, as printed.
    pub fn month_number(&self) -> i32 {
        self.mon + 1
    }
    /// 12-hour-clock hour in `1..=12` (0 and 12 both display as 12).
    pub fn hour12(&self) -> i32 {
        match self.hour % 12 {
            0 => 12,
            h => h,
        }
    }
    pub fn is_pm(&self) -> bool {
        self.hour >= 12
    }
    /// Same calendar day (the today/yesterday test in `datetime`).
    pub fn same_day(&self, other: &Tm) -> bool {
        self.yday == other.yday && self.year == other.year
    }
}

/// The declared functions. `localtime_safe` is an OS/clock action, so it
/// is part of the trait surface rather than implemented here.
pub trait DateStringApi {
    /// `localtime` that never fails: falls back to the epoch on error.
    fn localtime_safe(&self, time: i64) -> Tm;
    fn date(&self, date_time: &Tm, locale_iso: &str, format: DateFormat) -> String;
    fn time(&self, date_time: &Tm, format: TimeFormat) -> String;
    /// Date + time, substituting `today`/`yesterday` labels when `now`
    /// is given and both labels are non-empty.
    #[allow(clippy::too_many_arguments)]
    fn datetime(
        &self,
        date_time: &Tm,
        locale_iso: &str,
        date_format: DateFormat,
        time_format: TimeFormat,
        now: Option<&Tm>,
        today: &str,
        yesterday: &str,
    ) -> String;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discriminants_and_patterns() {
        assert_eq!(DateFormat::Default as u8, 0);
        assert_eq!(DateFormat::BeDash as u8, 7);
        assert_eq!(DateFormat::from_u8(4), Some(DateFormat::MeSlash));
        assert_eq!(DateFormat::from_u8(8), None);
        assert_eq!(DateFormat::Default.explicit_pattern(), None);
        assert_eq!(DateFormat::LeSlash.explicit_pattern(), Some("{d:02}/{m:02}/{Y}"));
        assert!(DateFormat::BeDot.is_big_endian());
        assert!(!DateFormat::MeSlash.is_big_endian());
        assert_eq!(TimeFormat::H12.pattern(), "{I}:{M:02} {p}");
    }

    #[test]
    fn tm_conventions() {
        let t = Tm { hour: 0, mon: 11, year: 126, yday: 364, ..Default::default() };
        assert_eq!(t.full_year(), 2026);
        assert_eq!(t.month_number(), 12);
        assert_eq!(t.hour12(), 12);
        assert!(!t.is_pm());
        assert_eq!(Tm { hour: 13, ..t }.hour12(), 1);
        assert!(Tm { hour: 12, ..t }.is_pm());
        assert!(t.same_day(&Tm { hour: 23, ..t }));
        assert!(!t.same_day(&Tm { year: 125, ..t }));
    }
}
