//! Localized date/time formatting: locale pattern table, explicit
//! numeric formats, 12/24-hour times, and today/yesterday substitution.
//! Month abbreviations and AM/PM markers pass through translation
//! (context "Time"); here that lookup is an injected function so the
//! formatting logic stays pure. `localtime`/`mktime` are OS actions.

pub const ORIGINAL_PATH: &str = "source/blender/blentranslation/intern/date_string.cc";
pub const ORIGINAL_LINES: u32 = 170;
pub const STATUS: &str = "written";

/// Translation context for month names and AM/PM markers.
pub const I18N_CONTEXT_TIME: &str = "Time";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum DateFormat {
    #[default]
    Default = 0,
    LeSlash = 1,
    LeDot = 2,
    LeDash = 3,
    MeSlash = 4,
    BeSlash = 5,
    BeDot = 6,
    BeDash = 7,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum TimeFormat {
    #[default]
    H24 = 0,
    H12 = 1,
}

/// `std::tm` stand-in, C conventions: `mon`/`yday` 0-based, `year`
/// since 1900.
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

pub struct LocalePatterns {
    pub locale: &'static str,
    pub date: &'static str,
}

/// CLDR-derived default date patterns for the locales that differ from
/// (or pin down) the fallback; index 0 is the fallback itself.
pub const LOCALE_PATTERNS: [LocalePatterns; 9] = [
    LocalePatterns { locale: "", date: "{d:02} {b} {Y}" },
    LocalePatterns { locale: "en_US", date: "{d:02} {b} {Y}" },
    LocalePatterns { locale: "ar_EG", date: "{d:02} {b} {Y}" },
    LocalePatterns { locale: "zh_HANS", date: "{Y}年{m}月{d}日" },
    LocalePatterns { locale: "zh_HANT", date: "{Y}年{m}月{d}日" },
    LocalePatterns { locale: "hu_HU", date: "{Y}. {b} {d:02}" },
    LocalePatterns { locale: "ja_JP", date: "{Y}年{m}月{d}日" },
    LocalePatterns { locale: "ko_KR", date: "{Y}년 {m}월 {d}일" },
    LocalePatterns { locale: "ur", date: "{d:02} {b} {Y}" },
];

pub fn get_locale_patterns(locale_iso: &str) -> &'static LocalePatterns {
    LOCALE_PATTERNS
        .iter()
        .find(|p| p.locale == locale_iso)
        .unwrap_or(&LOCALE_PATTERNS[0])
}

pub const MONTH_ABBREVIATIONS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Minimal `{name}` / `{name:02}` pattern renderer (the subset of
/// fmt-style placeholders these patterns use). Unknown placeholders are
/// left untouched.
fn render(pattern: &str, args: &[(&str, String)]) -> String {
    let mut out = String::with_capacity(pattern.len() + 16);
    let mut rest = pattern;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let Some(close) = rest[open..].find('}') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let inner = &rest[open + 1..open + close];
        let (name, pad) = match inner.split_once(':') {
            Some((n, "02")) => (n, true),
            _ => (inner, false),
        };
        match args.iter().find(|(n, _)| *n == name) {
            Some((_, value)) => {
                if pad && value.len() < 2 && value.bytes().all(|b| b.is_ascii_digit()) {
                    out.push('0');
                }
                out.push_str(value);
            }
            None => out.push_str(&rest[open..=open + close]),
        }
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    out
}

/// `localtime` that never fails: on error the epoch's local time is
/// used. Both conversions are injected OS actions.
pub fn localtime_safe(
    time: i64,
    localtime: impl Fn(i64) -> Option<Tm>,
) -> Tm {
    localtime(time).unwrap_or_else(|| localtime(0).unwrap_or_default())
}

pub fn time(
    date_time: &Tm,
    format: TimeFormat,
    translate: &dyn Fn(&str, &str) -> String,
) -> String {
    let pattern = match format {
        TimeFormat::H24 => "{H:02}:{M:02}",
        TimeFormat::H12 => "{I}:{M:02} {p}",
    };
    let hour12 = match date_time.hour % 12 {
        0 => 12,
        h => h,
    };
    let marker = if date_time.hour < 12 { "AM" } else { "PM" };
    render(
        pattern,
        &[
            ("H", date_time.hour.to_string()),
            ("M", date_time.min.to_string()),
            ("S", date_time.sec.to_string()),
            ("I", hour12.to_string()),
            ("p", translate(I18N_CONTEXT_TIME, marker)),
        ],
    )
}

pub fn date(
    date_time: &Tm,
    locale_iso: &str,
    format: DateFormat,
    translate: &dyn Fn(&str, &str) -> String,
) -> String {
    debug_assert!((0..12).contains(&date_time.mon));
    let month_index = date_time.mon.clamp(0, 11) as usize;
    let pattern = match format {
        DateFormat::Default => get_locale_patterns(locale_iso).date,
        DateFormat::LeSlash => "{d:02}/{m:02}/{Y}",
        DateFormat::LeDot => "{d:02}.{m:02}.{Y}",
        DateFormat::LeDash => "{d:02}-{m:02}-{Y}",
        DateFormat::MeSlash => "{m:02}/{d:02}/{Y}",
        DateFormat::BeSlash => "{Y}/{m:02}/{d:02}",
        DateFormat::BeDot => "{Y}.{m:02}.{d:02}",
        DateFormat::BeDash => "{Y}-{m:02}-{d:02}",
    };
    render(
        pattern,
        &[
            ("Y", (date_time.year + 1900).to_string()),
            ("m", (date_time.mon + 1).to_string()),
            ("b", translate(I18N_CONTEXT_TIME, MONTH_ABBREVIATIONS[month_index])),
            ("d", date_time.mday.to_string()),
        ],
    )
}

/// Days in a month, for normalising "yesterday" across month/year
/// boundaries (what `mktime` does upstream after decrementing `mday`).
fn days_in_month(year: i32, mon0: i32) -> i32 {
    match mon0 {
        1 => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                29
            } else {
                28
            }
        }
        3 | 5 | 8 | 10 => 30,
        _ => 31,
    }
}

/// The calendar day before `now`, as (year-since-1900, yday) — the only
/// fields the today/yesterday comparison reads.
pub fn yesterday_year_yday(now: &Tm) -> (i32, i32) {
    if now.yday > 0 {
        (now.year, now.yday - 1)
    } else {
        // Jan 1: yesterday is Dec 31 of the previous year.
        let prev_year = now.year + 1900 - 1;
        let leap = (prev_year % 4 == 0 && prev_year % 100 != 0) || prev_year % 400 == 0;
        (now.year - 1, if leap { 365 } else { 364 })
    }
}

#[allow(clippy::too_many_arguments)]
pub fn datetime(
    date_time: &Tm,
    locale_iso: &str,
    date_format: DateFormat,
    time_format: TimeFormat,
    now: Option<&Tm>,
    today: &str,
    yesterday: &str,
    translate: &dyn Fn(&str, &str) -> String,
) -> String {
    let mut is_today = false;
    let mut is_yesterday = false;
    if let Some(now) = now {
        if !today.is_empty() && !yesterday.is_empty() {
            is_today = date_time.yday == now.yday && date_time.year == now.year;
            let (y_year, y_yday) = yesterday_year_yday(now);
            is_yesterday = date_time.yday == y_yday && date_time.year == y_year;
        }
    }
    let time_s = time(date_time, time_format, translate);
    if is_today {
        return format!("{today} {time_s}");
    }
    if is_yesterday {
        return format!("{yesterday} {time_s}");
    }
    format!("{} {time_s}", date(date_time, locale_iso, date_format, translate))
}

/// Sanity helper mirroring the month-length table (used by tests to
/// pin the leap-year rule shared with `yesterday_year_yday`).
pub fn month_length(year: i32, mon0: i32) -> i32 {
    days_in_month(year, mon0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity(_ctx: &str, s: &str) -> String {
        s.to_string()
    }
    fn tm() -> Tm {
        // 2026-12-15 17:05, yday 348 (non-leap).
        Tm { sec: 0, min: 5, hour: 17, mday: 15, mon: 11, year: 126, wday: 2, yday: 348, isdst: 0 }
    }

    #[test]
    fn explicit_date_formats() {
        let t = tm();
        assert_eq!(date(&t, "", DateFormat::LeSlash, &identity), "15/12/2026");
        assert_eq!(date(&t, "", DateFormat::MeSlash, &identity), "12/15/2026");
        assert_eq!(date(&t, "", DateFormat::BeDash, &identity), "2026-12-15");
        assert_eq!(date(&t, "", DateFormat::LeDot, &identity), "15.12.2026");
    }

    #[test]
    fn locale_default_patterns() {
        let t = tm();
        assert_eq!(date(&t, "en_US", DateFormat::Default, &identity), "15 Dec 2026");
        assert_eq!(date(&t, "ja_JP", DateFormat::Default, &identity), "2026年12月15日");
        assert_eq!(date(&t, "ko_KR", DateFormat::Default, &identity), "2026년 12월 15일");
        assert_eq!(date(&t, "hu_HU", DateFormat::Default, &identity), "2026. Dec 15");
        // Unknown locale falls back to pattern 0.
        assert_eq!(date(&t, "xx_YY", DateFormat::Default, &identity), "15 Dec 2026");
        // Month name goes through translation.
        let upper = |_c: &str, s: &str| s.to_uppercase();
        assert_eq!(date(&t, "en_US", DateFormat::Default, &upper), "15 DEC 2026");
    }

    #[test]
    fn time_formats() {
        let t = tm();
        assert_eq!(time(&t, TimeFormat::H24, &identity), "17:05");
        assert_eq!(time(&t, TimeFormat::H12, &identity), "5:05 PM");
        let midnight = Tm { hour: 0, min: 0, ..t };
        assert_eq!(time(&midnight, TimeFormat::H12, &identity), "12:00 AM");
        assert_eq!(time(&midnight, TimeFormat::H24, &identity), "00:00");
        let noon = Tm { hour: 12, ..t };
        assert_eq!(time(&noon, TimeFormat::H12, &identity), "12:05 PM");
    }

    #[test]
    fn today_yesterday_substitution() {
        let t = tm();
        let now = Tm { hour: 23, ..t };
        assert_eq!(
            datetime(&t, "", DateFormat::Default, TimeFormat::H24, Some(&now), "Today", "Yesterday", &identity),
            "Today 17:05"
        );
        let day_before = Tm { mday: 14, yday: 347, ..t };
        assert_eq!(
            datetime(&day_before, "", DateFormat::Default, TimeFormat::H24, Some(&now), "Today", "Yesterday", &identity),
            "Yesterday 17:05"
        );
        // Empty labels disable substitution entirely.
        assert_eq!(
            datetime(&t, "", DateFormat::Default, TimeFormat::H24, Some(&now), "", "", &identity),
            "15 Dec 2026 17:05"
        );
        // Year boundary: Jan 1's yesterday is Dec 31 (yday 364, prev year).
        let jan1 = Tm { mday: 1, mon: 0, yday: 0, year: 127, ..t };
        assert_eq!(yesterday_year_yday(&jan1), (126, 364));
        // 2024 is leap: Jan 1 2025 -> Dec 31 2024 is yday 365.
        let jan1_25 = Tm { year: 125, yday: 0, ..jan1 };
        assert_eq!(yesterday_year_yday(&jan1_25), (124, 365));
        assert_eq!(month_length(2024, 1), 29);
        assert_eq!(month_length(2026, 1), 28);
    }

    #[test]
    fn localtime_fallback() {
        let epoch = Tm::default();
        assert_eq!(localtime_safe(123, |t| (t == 0).then_some(epoch)), epoch);
        assert_eq!(localtime_safe(5, |_| Some(tm())), tm());
    }
}
