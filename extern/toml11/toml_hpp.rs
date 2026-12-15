//! Rust port of upstream `extern/toml11/toml.hpp`: the toml11
//! single-header TOML parser/serializer, version 4.4.0.
//!
//! Third-party code: toml11 by Toru Niina, MIT License
//! (Copyright (c) 2017 Toru Niina; see `license_notice()` below and
//! `extern/toml11/LICENSE` upstream). Blender vendors it at commit
//! b32a2fff0d27e1f7522f26a125101500ddb47156 and links it as the
//! header-only `extern_toml` / `bf::extern::toml` target. This file
//! is an independent Rust reimplementation of the same behaviour —
//! no C++ code is copied verbatim.
//!
//! What is ported: the full TOML 1.0.0 data model (boolean, integer,
//! floating, string, offset/local datetime, local date, local time,
//! array, table, plus the empty value), insertion-ordered tables,
//! per-value serialization format info (integer radix/width/spacer,
//! float style/precision, string style, datetime delimiter and
//! sub-second precision, array/table layout, indentation), preserved
//! comments, source spans, a recursive-descent parser (bare/quoted/
//! dotted keys, standard and array-of-tables headers, inline tables,
//! nested arrays, basic/literal and multiline strings with escapes,
//! decimal/hex/octal/binary integers with `_` separators, floats
//! with exponents and `inf`/`nan`, RFC 3339 dates/times), duplicate
//! and redefinition checking, a serializer that honours the format
//! info, TOML 1.1.0 spec flags and the toml11 library extensions
//! (hex float, number suffix, `null`, non-English bare keys, control
//! characters in comments), and error reporting with file/line/column
//! and a caret underline of the offending source line.
//!
//! Named omissions (see `STATUS`): the C++ `type_config` template
//! customization (custom string/container/comment types — this port
//! fixes `String`, `Vec` and the ordered map), `std::chrono` /
//! `std::time_t` conversions and local-timezone offset lookup,
//! the access-check debug feature, and multi-error recovery (the
//! parser reports the first syntax error; upstream collects several
//! `error_info`s). C++-only machinery (SFINAE traits, custom
//! `optional`/`result`/`source_location` polyfills, scanner
//! combinators) is replaced by the Rust equivalents (`Option`,
//! `Result`, spans).

use std::cmp::Ordering;
use std::collections::hash_map::DefaultHasher;
use std::fmt;
use std::hash::{Hash, Hasher};

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/toml11/toml.hpp";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 18429;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: C++ type_config template customization, chrono/time_t conversions and local-timezone lookup, access-check feature, multi-error recovery";

/// toml11 library version (`TOML11_VERSION_MAJOR` etc.).
pub const VERSION_MAJOR: u32 = 4;
/// toml11 library version, minor component.
pub const VERSION_MINOR: u32 = 4;
/// toml11 library version, patch component.
pub const VERSION_PATCH: u32 = 0;

/// The MIT license notice of the upstream toml11 library
/// (`toml::license_notice()`).
pub fn license_notice() -> &'static str {
    "The MIT License (MIT)\n\nCopyright (c) 2017-now Toru Niina\n\n\
     Permission is hereby granted, free of charge, to any person obtaining a copy\n\
     of this software and associated documentation files (the \"Software\"), to deal\n\
     in the Software without restriction, including without limitation the rights\n\
     to use, copy, modify, merge, publish, distribute, sublicense, and/or sell\n\
     copies of the Software, and to permit persons to whom the Software is\n\
     furnished to do so, subject to the following conditions:\n\n\
     The above copyright notice and this permission notice shall be included in\n\
     all copies or substantial portions of the Software.\n\n\
     THE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR\n\
     IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,\n\
     FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE\n\
     AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER\n\
     LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,\n\
     OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN\n\
     THE SOFTWARE."
}

// ============================================================================
// semantic_version / spec
// ============================================================================

/// A `major.minor.patch` version number, ordered lexicographically.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct SemanticVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl SemanticVersion {
    pub const fn new(major: u32, minor: u32, patch: u32) -> Self {
        SemanticVersion { major, minor, patch }
    }
}

impl fmt::Display for SemanticVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Which TOML specification version (and which library extensions)
/// the parser accepts. Mirrors `toml::spec`: the five `v1_1_0_*`
/// flags switch on automatically for version 1.1.0 and later, the
/// `ext_*` flags are opt-in extensions that default to off.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Spec {
    /// TOML version this spec describes.
    pub version: SemanticVersion,
    /// TOML 1.1.0: allow newlines inside inline tables.
    pub v1_1_0_allow_newlines_in_inline_tables: bool,
    /// TOML 1.1.0: allow a trailing comma in inline tables.
    pub v1_1_0_allow_trailing_comma_in_inline_tables: bool,
    /// TOML 1.1.0: `\e` escape sequence (ESC, U+001B).
    pub v1_1_0_add_escape_sequence_e: bool,
    /// TOML 1.1.0: `\xHH` escape sequence.
    pub v1_1_0_add_escape_sequence_x: bool,
    /// TOML 1.1.0: seconds may be omitted in times (`07:32`).
    pub v1_1_0_make_seconds_optional: bool,
    /// Extension: allow control characters (other than tab) in
    /// comments.
    pub ext_allow_control_characters_in_comments: bool,
    /// Extension: allow non-ASCII letters in bare keys.
    pub ext_allow_non_english_in_bare_keys: bool,
    /// Extension: allow C++-style hex floats (`0x1.8p3`).
    pub ext_hex_float: bool,
    /// Extension: allow C++-style number suffixes (`42_i32`,
    /// `1.0_f64`); the suffix is kept in the format info.
    pub ext_num_suffix: bool,
    /// Extension: allow `null` as a value (parsed as the empty
    /// value).
    pub ext_null_value: bool,
}

impl Spec {
    /// The default spec: TOML 1.0.0, no extensions.
    pub const fn default_version() -> Self {
        Self::v(1, 0, 0)
    }

    /// Spec for TOML `major.minor.patch`; 1.1.0 features switch on
    /// when the version reaches 1.1.0.
    pub const fn v(major: u32, minor: u32, patch: u32) -> Self {
        let version = SemanticVersion::new(major, minor, patch);
        // `SemanticVersion::new(1, 1, 0) <= version`, spelled out for
        // const evaluation.
        let v110 = major > 1 || (major == 1 && minor >= 1);
        let _ = patch;
        Spec {
            version,
            v1_1_0_allow_newlines_in_inline_tables: v110,
            v1_1_0_allow_trailing_comma_in_inline_tables: v110,
            v1_1_0_add_escape_sequence_e: v110,
            v1_1_0_add_escape_sequence_x: v110,
            v1_1_0_make_seconds_optional: v110,
            ext_allow_control_characters_in_comments: false,
            ext_allow_non_english_in_bare_keys: false,
            ext_hex_float: false,
            ext_num_suffix: false,
            ext_null_value: false,
        }
    }

    /// Enable every library extension (but keep the version).
    pub fn with_all_extensions(mut self) -> Self {
        self.ext_allow_control_characters_in_comments = true;
        self.ext_allow_non_english_in_bare_keys = true;
        self.ext_hex_float = true;
        self.ext_num_suffix = true;
        self.ext_null_value = true;
        self
    }

    fn flags(&self) -> [bool; 10] {
        [
            self.v1_1_0_allow_newlines_in_inline_tables,
            self.v1_1_0_allow_trailing_comma_in_inline_tables,
            self.v1_1_0_add_escape_sequence_e,
            self.v1_1_0_add_escape_sequence_x,
            self.v1_1_0_make_seconds_optional,
            self.ext_allow_control_characters_in_comments,
            self.ext_allow_non_english_in_bare_keys,
            self.ext_hex_float,
            self.ext_num_suffix,
            self.ext_null_value,
        ]
    }
}

impl Default for Spec {
    fn default() -> Self {
        Self::default_version()
    }
}

impl PartialOrd for Spec {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Spec {
    fn cmp(&self, other: &Self) -> Ordering {
        self.version
            .cmp(&other.version)
            .then_with(|| self.flags().cmp(&other.flags()))
    }
}

// ============================================================================
// ordered_map
// ============================================================================

/// Insertion-ordered map backed by a vector of key/value pairs —
/// the table container of the ordered type config. Lookup is linear,
/// which keeps iteration order exactly the insertion order (the
/// property the serializer relies on to reproduce a document).
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct OrderedMap<K, V> {
    entries: Vec<(K, V)>,
}

impl<K: PartialEq, V> OrderedMap<K, V> {
    pub fn new() -> Self {
        OrderedMap { entries: Vec::new() }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        OrderedMap { entries: Vec::with_capacity(capacity) }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.entries.iter().any(|(k, _)| k == key)
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.entries.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// Insert a pair, replacing any existing value for the key and
    /// returning it. (Upstream `ordered_map::insert` throws on a
    /// duplicate; use [`OrderedMap::try_insert`] for that behaviour.)
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if let Some(slot) = self.get_mut(&key) {
            return Some(std::mem::replace(slot, value));
        }
        self.entries.push((key, value));
        None
    }

    /// Insert only if the key is absent; returns the rejected value
    /// on a duplicate, mirroring upstream's throwing `push_back` /
    /// `emplace_back` / `insert`.
    pub fn try_insert(&mut self, key: K, value: V) -> Result<(), V> {
        if self.contains_key(&key) {
            return Err(value);
        }
        self.entries.push((key, value));
        Ok(())
    }

    /// Append a pair without checking for duplicates (the parser
    /// checks duplicates itself before calling this).
    pub fn push_back(&mut self, key: K, value: V) {
        self.entries.push((key, value));
    }

    /// Get the value for `key`, inserting `default` first if absent.
    /// Returns the value and whether it was newly inserted.
    pub fn get_or_insert_with<F: FnOnce() -> V>(&mut self, key: K, default: F) -> (&mut V, bool) {
        if let Some(pos) = self.entries.iter().position(|(k, _)| *k == key) {
            return (&mut self.entries[pos].1, false);
        }
        self.entries.push((key, default()));
        let last = self.entries.len() - 1;
        (&mut self.entries[last].1, true)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let pos = self.entries.iter().position(|(k, _)| k == key)?;
        Some(self.entries.remove(pos).1)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.entries.iter().map(|(k, v)| (k, v))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        self.entries.iter_mut().map(|(k, v)| (&*k, v))
    }

    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.entries.iter().map(|(k, _)| k)
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.entries.iter().map(|(_, v)| v)
    }

    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut V> {
        self.entries.iter_mut().map(|(_, v)| v)
    }
}

impl<K, V> IntoIterator for OrderedMap<K, V> {
    type Item = (K, V);
    type IntoIter = std::vec::IntoIter<(K, V)>;
    fn into_iter(self) -> Self::IntoIter {
        self.entries.into_iter()
    }
}

impl<'a, K, V> IntoIterator for &'a OrderedMap<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = std::iter::Map<
        std::slice::Iter<'a, (K, V)>,
        fn(&'a (K, V)) -> (&'a K, &'a V),
    >;
    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter().map(|(k, v)| (k, v))
    }
}

impl<K: PartialEq, V> FromIterator<(K, V)> for OrderedMap<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut map = OrderedMap::new();
        for (k, v) in iter {
            map.insert(k, v);
        }
        map
    }
}

// ============================================================================
// Format info (serialization hints carried by every value)
// ============================================================================

/// Character used for one level of indentation when serializing.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum IndentChar {
    #[default]
    Space,
    Tab,
    None,
}

impl fmt::Display for IndentChar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            IndentChar::Space => "space",
            IndentChar::Tab => "tab",
            IndentChar::None => "none",
        })
    }
}

impl IndentChar {
    /// The indentation string for `count` characters of this kind.
    pub fn repeat(&self, count: i32) -> String {
        if count <= 0 {
            return String::new();
        }
        match self {
            IndentChar::Space => " ".repeat(count as usize),
            IndentChar::Tab => "\t".repeat(count as usize),
            IndentChar::None => String::new(),
        }
    }
}

/// Format info for booleans (nothing to configure, for now).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct BooleanFormatInfo;

/// Radix an integer is serialized in.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum IntegerFormat {
    #[default]
    Dec,
    Bin,
    Oct,
    Hex,
}

impl fmt::Display for IntegerFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            IntegerFormat::Dec => "dec",
            IntegerFormat::Bin => "bin",
            IntegerFormat::Oct => "oct",
            IntegerFormat::Hex => "hex",
        })
    }
}

/// Format info for integers.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct IntegerFormatInfo {
    pub fmt: IntegerFormat,
    /// Hex digits in uppercase.
    pub uppercase: bool,
    /// Minimal digit width (may exceed; zero-padded).
    pub width: usize,
    /// Insert `_` every `spacer` digits from the right (0 = none).
    pub spacer: usize,
    /// Number suffix, library extension (`_i32` in `42_i32`).
    pub suffix: String,
}

impl Default for IntegerFormatInfo {
    fn default() -> Self {
        IntegerFormatInfo {
            fmt: IntegerFormat::Dec,
            uppercase: true,
            width: 0,
            spacer: 0,
            suffix: String::new(),
        }
    }
}

/// Style a floating-point value is serialized in.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum FloatingFormat {
    #[default]
    DefaultFloat,
    /// No exponential part.
    Fixed,
    /// Always an exponential part.
    Scientific,
    /// Hex float (library extension).
    Hex,
}

impl fmt::Display for FloatingFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            FloatingFormat::DefaultFloat => "defaultfloat",
            FloatingFormat::Fixed => "fixed",
            FloatingFormat::Scientific => "scientific",
            FloatingFormat::Hex => "hex",
        })
    }
}

/// Format info for floating-point values.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default)]
pub struct FloatingFormatInfo {
    pub fmt: FloatingFormat,
    /// Precision (0 = default).
    pub prec: usize,
    /// Number suffix, library extension (`1.0e+2_f64`).
    pub suffix: String,
}

/// Style a string is serialized in.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum StringFormat {
    #[default]
    Basic,
    Literal,
    MultilineBasic,
    MultilineLiteral,
}

impl fmt::Display for StringFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            StringFormat::Basic => "basic",
            StringFormat::Literal => "literal",
            StringFormat::MultilineBasic => "multiline_basic",
            StringFormat::MultilineLiteral => "multiline_literal",
        })
    }
}

/// Format info for strings.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct StringFormatInfo {
    pub fmt: StringFormat,
    /// Multiline strings: start the content on the line after the
    /// opening delimiter.
    pub start_with_newline: bool,
}

/// Delimiter between date and time in a datetime.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum DatetimeDelimiterKind {
    #[default]
    UpperT,
    LowerT,
    Space,
}

impl fmt::Display for DatetimeDelimiterKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            DatetimeDelimiterKind::UpperT => "upper_T",
            DatetimeDelimiterKind::LowerT => "lower_t",
            DatetimeDelimiterKind::Space => "space",
        })
    }
}

impl DatetimeDelimiterKind {
    pub fn as_char(&self) -> char {
        match self {
            DatetimeDelimiterKind::UpperT => 'T',
            DatetimeDelimiterKind::LowerT => 't',
            DatetimeDelimiterKind::Space => ' ',
        }
    }
}

/// Format info for offset datetimes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OffsetDatetimeFormatInfo {
    pub delimiter: DatetimeDelimiterKind,
    pub has_seconds: bool,
    /// Digits of sub-second precision to emit (microseconds = 6).
    pub subsecond_precision: usize,
}

impl Default for OffsetDatetimeFormatInfo {
    fn default() -> Self {
        OffsetDatetimeFormatInfo {
            delimiter: DatetimeDelimiterKind::UpperT,
            has_seconds: true,
            subsecond_precision: 6,
        }
    }
}

/// Format info for local datetimes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LocalDatetimeFormatInfo {
    pub delimiter: DatetimeDelimiterKind,
    pub has_seconds: bool,
    pub subsecond_precision: usize,
}

impl Default for LocalDatetimeFormatInfo {
    fn default() -> Self {
        LocalDatetimeFormatInfo {
            delimiter: DatetimeDelimiterKind::UpperT,
            has_seconds: true,
            subsecond_precision: 6,
        }
    }
}

/// Format info for local dates (nothing to configure, for now).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct LocalDateFormatInfo;

/// Format info for local times.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LocalTimeFormatInfo {
    pub has_seconds: bool,
    pub subsecond_precision: usize,
}

impl Default for LocalTimeFormatInfo {
    fn default() -> Self {
        LocalTimeFormatInfo { has_seconds: true, subsecond_precision: 6 }
    }
}

/// Layout an array is serialized in.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum ArrayFormat {
    #[default]
    DefaultFormat,
    Oneline,
    Multiline,
    /// `[[array.of.tables]]` — only meaningful for an array of
    /// tables inside a table.
    ArrayOfTables,
}

impl fmt::Display for ArrayFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ArrayFormat::DefaultFormat => "default_format",
            ArrayFormat::Oneline => "oneline",
            ArrayFormat::Multiline => "multiline",
            ArrayFormat::ArrayOfTables => "array_of_tables",
        })
    }
}

/// Format info for arrays.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ArrayFormatInfo {
    pub fmt: ArrayFormat,
    pub indent_type: IndentChar,
    /// Indent of elements in multiline layout.
    pub body_indent: i32,
    /// Indent of the closing `]`.
    pub closing_indent: i32,
}

impl Default for ArrayFormatInfo {
    fn default() -> Self {
        ArrayFormatInfo {
            fmt: ArrayFormat::DefaultFormat,
            indent_type: IndentChar::Space,
            body_indent: 4,
            closing_indent: 0,
        }
    }
}

/// Layout a table is serialized in.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum TableFormat {
    /// `[foo]` header followed by key/value lines.
    #[default]
    Multiline,
    /// `foo = {bar = "baz"}` inline table.
    Oneline,
    /// `foo.bar = "baz"` dotted keys.
    Dotted,
    /// Inline table spread over several lines (TOML 1.1.0).
    MultilineOneline,
    /// Defined only by a sub-table header (`[x]` implied by
    /// `[x.y.z]`); skipped by the serializer.
    Implicit,
}

impl fmt::Display for TableFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            TableFormat::Multiline => "multiline",
            TableFormat::Oneline => "oneline",
            TableFormat::Dotted => "dotted",
            TableFormat::MultilineOneline => "multiline_oneline",
            TableFormat::Implicit => "implicit",
        })
    }
}

/// Format info for tables.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TableFormatInfo {
    pub fmt: TableFormat,
    pub indent_type: IndentChar,
    /// Indent of the key/value lines.
    pub body_indent: i32,
    /// Indent of the `[table]` header.
    pub name_indent: i32,
    /// Indent of the closing brace of an inline table.
    pub closing_indent: i32,
}

impl Default for TableFormatInfo {
    fn default() -> Self {
        TableFormatInfo {
            fmt: TableFormat::Multiline,
            indent_type: IndentChar::Space,
            body_indent: 0,
            name_indent: 0,
            closing_indent: 0,
        }
    }
}

/// A value paired with its format info (`detail::value_with_format`).
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ValueWithFormat<T, F> {
    pub value: T,
    pub format: F,
}

impl<T, F> ValueWithFormat<T, F> {
    pub fn new(value: T, format: F) -> Self {
        ValueWithFormat { value, format }
    }
}

// ============================================================================
// Datetime types
// ============================================================================

/// Month of the year, numbered from 0 (January) like upstream
/// `month_t` and `std::tm::tm_mon`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u8)]
pub enum Month {
    Jan = 0,
    Feb = 1,
    Mar = 2,
    Apr = 3,
    May = 4,
    Jun = 5,
    Jul = 6,
    Aug = 7,
    Sep = 8,
    Oct = 9,
    Nov = 10,
    Dec = 11,
}

impl Month {
    /// Month from its 0-based number, if in range.
    pub fn from_number(month: u8) -> Option<Month> {
        Some(match month {
            0 => Month::Jan,
            1 => Month::Feb,
            2 => Month::Mar,
            3 => Month::Apr,
            4 => Month::May,
            5 => Month::Jun,
            6 => Month::Jul,
            7 => Month::Aug,
            8 => Month::Sep,
            9 => Month::Oct,
            10 => Month::Nov,
            11 => Month::Dec,
            _ => return None,
        })
    }

    /// Days in this month of `year` (leap years honoured).
    pub fn days_in(self, year: i32) -> u8 {
        match self {
            Month::Jan | Month::Mar | Month::May | Month::Jul | Month::Aug | Month::Oct
            | Month::Dec => 31,
            Month::Apr | Month::Jun | Month::Sep | Month::Nov => 30,
            Month::Feb => {
                if is_leap_year(year) {
                    29
                } else {
                    28
                }
            }
        }
    }
}

/// Gregorian leap-year test.
pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// A calendar date without a time zone. `month` is 0-based
/// (0 = January), `day` is 1-based, matching upstream `local_date`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct LocalDate {
    pub year: i16,
    pub month: u8,
    pub day: u8,
}

impl LocalDate {
    pub fn new(year: i32, month: Month, day: i32) -> Self {
        LocalDate { year: year as i16, month: month as u8, day: day as u8 }
    }

    /// Whether this is a real calendar date in the TOML range
    /// (years 0000-9999).
    pub fn is_valid(&self) -> bool {
        if !(0..=9999).contains(&(self.year as i32)) {
            return false;
        }
        match Month::from_number(self.month) {
            Some(m) => self.day >= 1 && self.day <= m.days_in(self.year as i32),
            None => false,
        }
    }

    /// Days since 1970-01-01 (negative before), proleptic Gregorian.
    pub fn days_since_epoch(&self) -> i64 {
        // Howard Hinnant's days-from-civil algorithm.
        let y = if self.month <= 1 {
            self.year as i64 - 1
        } else {
            self.year as i64
        };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let mp = ((self.month as i64 + 10) % 12) as i64; // Mar=0 .. Feb=11
        let doy = (153 * mp + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    }

    /// Inverse of [`LocalDate::days_since_epoch`].
    pub fn from_days_since_epoch(days: i64) -> Self {
        let z = days + 719468;
        let era = if z >= 0 { z } else { z - 146096 } / 146097;
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month1 = if mp < 10 { mp + 3 } else { mp - 9 }; // 1-based
        let year = if month1 <= 2 { y + 1 } else { y };
        LocalDate { year: year as i16, month: (month1 - 1) as u8, day }
    }
}

impl fmt::Display for LocalDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month as u32 + 1, self.day)
    }
}

/// A wall-clock time without a date or time zone. Sub-second parts
/// are split into milli/micro/nanosecond fields like upstream.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct LocalTime {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub millisecond: u16,
    pub microsecond: u16,
    pub nanosecond: u16,
}

impl LocalTime {
    pub fn new(hour: i32, minute: i32, second: i32) -> Self {
        LocalTime {
            hour: hour as u8,
            minute: minute as u8,
            second: second as u8,
            millisecond: 0,
            microsecond: 0,
            nanosecond: 0,
        }
    }

    pub fn with_subseconds(
        hour: i32,
        minute: i32,
        second: i32,
        millisecond: i32,
        microsecond: i32,
        nanosecond: i32,
    ) -> Self {
        LocalTime {
            hour: hour as u8,
            minute: minute as u8,
            second: second as u8,
            millisecond: millisecond as u16,
            microsecond: microsecond as u16,
            nanosecond: nanosecond as u16,
        }
    }

    /// Build from a total nanosecond count within a day (wrapping
    /// past 24h is the caller's responsibility).
    pub fn from_nanoseconds_of_day(mut ns: u64) -> Self {
        let hour = (ns / 3_600_000_000_000) as u8;
        ns %= 3_600_000_000_000;
        let minute = (ns / 60_000_000_000) as u8;
        ns %= 60_000_000_000;
        let second = (ns / 1_000_000_000) as u8;
        ns %= 1_000_000_000;
        let millisecond = (ns / 1_000_000) as u16;
        ns %= 1_000_000;
        let microsecond = (ns / 1_000) as u16;
        let nanosecond = (ns % 1_000) as u16;
        LocalTime { hour, minute, second, millisecond, microsecond, nanosecond }
    }

    pub fn nanoseconds_of_day(&self) -> u64 {
        ((self.hour as u64 * 60 + self.minute as u64) * 60 + self.second as u64)
            * 1_000_000_000
            + self.millisecond as u64 * 1_000_000
            + self.microsecond as u64 * 1_000
            + self.nanosecond as u64
    }

    /// Total sub-second nanoseconds (0 .. 1_000_000_000).
    pub fn subsecond_nanoseconds(&self) -> u32 {
        self.millisecond as u32 * 1_000_000
            + self.microsecond as u32 * 1_000
            + self.nanosecond as u32
    }

    pub fn is_valid(&self) -> bool {
        self.hour <= 23
            && self.minute <= 59
            && self.second <= 60
            && self.millisecond <= 999
            && self.microsecond <= 999
            && self.nanosecond <= 999
    }

    fn format_with(&self, has_seconds: bool, subsecond_precision: usize) -> String {
        let mut out = format!("{:02}:{:02}", self.hour, self.minute);
        if has_seconds || self.second != 0 || self.subsecond_nanoseconds() != 0 {
            out.push_str(&format!(":{:02}", self.second));
            let sub = self.subsecond_nanoseconds();
            // Emit at least the digits needed to represent the value
            // exactly, even if the format info asks for fewer.
            let needed = if sub == 0 {
                0
            } else if sub % 1_000_000 == 0 {
                3
            } else if sub % 1_000 == 0 {
                6
            } else {
                9
            };
            let prec = subsecond_precision.max(needed).min(9);
            if prec > 0 {
                let digits = format!("{:09}", sub);
                out.push('.');
                out.push_str(&digits[..prec]);
            }
        }
        out
    }
}

impl fmt::Display for LocalTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Upstream prints the fraction with the precision the value
        // needs: none, milli, micro or nano groups.
        let prec = if self.nanosecond != 0 {
            9
        } else if self.microsecond != 0 {
            6
        } else if self.millisecond != 0 {
            3
        } else {
            0
        };
        f.write_str(&self.format_with(true, prec))
    }
}

/// A UTC offset such as `+07:00` or `-08:00`. Both fields carry the
/// sign (`-08:30` is hour -8, minute -30), like upstream.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct TimeOffset {
    pub hour: i8,
    pub minute: i8,
}

impl TimeOffset {
    pub fn new(hour: i32, minute: i32) -> Self {
        TimeOffset { hour: hour as i8, minute: minute as i8 }
    }

    /// Total offset in minutes east of UTC.
    pub fn total_minutes(&self) -> i32 {
        self.hour as i32 * 60 + self.minute as i32
    }

    pub fn is_valid(&self) -> bool {
        (-23..=23).contains(&(self.hour as i32))
            && (-59..=59).contains(&(self.minute as i32))
            && (self.hour == 0 || self.minute == 0 || (self.hour < 0) == (self.minute < 0))
    }
}

impl fmt::Display for TimeOffset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.total_minutes() < 0 { '-' } else { '+' };
        write!(f, "{}{:02}:{:02}", sign, self.hour.unsigned_abs(), self.minute.unsigned_abs())
    }
}

/// A date and time without a time zone.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct LocalDatetime {
    pub date: LocalDate,
    pub time: LocalTime,
}

impl LocalDatetime {
    pub fn new(date: LocalDate, time: LocalTime) -> Self {
        LocalDatetime { date, time }
    }

    pub fn is_valid(&self) -> bool {
        self.date.is_valid() && self.time.is_valid()
    }
}

impl fmt::Display for LocalDatetime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}T{}", self.date, self.time)
    }
}

/// A date and time with a UTC offset (RFC 3339).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct OffsetDatetime {
    pub date: LocalDate,
    pub time: LocalTime,
    pub offset: TimeOffset,
}

impl OffsetDatetime {
    pub fn new(date: LocalDate, time: LocalTime, offset: TimeOffset) -> Self {
        OffsetDatetime { date, time, offset }
    }

    pub fn from_local(datetime: LocalDatetime, offset: TimeOffset) -> Self {
        OffsetDatetime { date: datetime.date, time: datetime.time, offset }
    }

    pub fn is_valid(&self) -> bool {
        self.date.is_valid() && self.time.is_valid() && self.offset.is_valid()
    }

    /// Seconds since the Unix epoch (UTC), ignoring sub-seconds.
    pub fn unix_timestamp(&self) -> i64 {
        self.date.days_since_epoch() * 86_400
            + self.time.hour as i64 * 3_600
            + self.time.minute as i64 * 60
            + self.time.second as i64
            - self.offset.total_minutes() as i64 * 60
    }

    /// The same instant expressed at a different UTC offset.
    pub fn to_offset(&self, offset: TimeOffset) -> OffsetDatetime {
        let utc_seconds = self.unix_timestamp();
        let local = utc_seconds + offset.total_minutes() as i64 * 60;
        let days = local.div_euclid(86_400);
        let secs = local.rem_euclid(86_400);
        let mut time = LocalTime::from_nanoseconds_of_day(secs as u64 * 1_000_000_000);
        time.millisecond = self.time.millisecond;
        time.microsecond = self.time.microsecond;
        time.nanosecond = self.time.nanosecond;
        OffsetDatetime {
            date: LocalDate::from_days_since_epoch(days),
            time,
            offset,
        }
    }
}

impl PartialOrd for OffsetDatetime {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for OffsetDatetime {
    /// Ordered by instant; ties broken by the written offset so the
    /// order is total.
    fn cmp(&self, other: &Self) -> Ordering {
        self.unix_timestamp()
            .cmp(&other.unix_timestamp())
            .then_with(|| {
                self.time
                    .subsecond_nanoseconds()
                    .cmp(&other.time.subsecond_nanoseconds())
            })
            .then_with(|| self.offset.cmp(&other.offset))
    }
}

impl fmt::Display for OffsetDatetime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}T{}{}", self.date, self.time, self.offset)
    }
}

// ============================================================================
// Errors
// ============================================================================

/// A span of source text, as character offsets `[start, end)`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Span { start, end: end.max(start) }
    }

    pub fn len(&self) -> usize {
        self.end - self.start
    }

    pub fn is_empty(&self) -> bool {
        self.start >= self.end
    }
}

/// One reported problem: a title, an explanation, and where in the
/// source it happened (`error_info` upstream).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ErrorInfo {
    pub title: String,
    pub message: String,
    pub span: Option<Span>,
    /// Name of the source (file name or description), if known.
    pub source_name: Option<String>,
    /// The full source text, kept so the error can be rendered with
    /// line/column and a caret underline.
    pub source: Option<String>,
}

impl ErrorInfo {
    pub fn new(title: impl Into<String>, message: impl Into<String>) -> Self {
        ErrorInfo {
            title: title.into(),
            message: message.into(),
            span: None,
            source_name: None,
            source: None,
        }
    }

    /// 1-based (line, column) of the span start within the source.
    pub fn line_column(&self) -> Option<(usize, usize)> {
        let (span, source) = (self.span?, self.source.as_ref()?);
        let mut line = 1usize;
        let mut col = 1usize;
        for (i, c) in source.chars().enumerate() {
            if i >= span.start {
                break;
            }
            if c == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
        }
        Some((line, col))
    }
}

impl fmt::Display for ErrorInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&format_error(self))
    }
}

/// Render an error the way upstream `format_error` does: title,
/// `--> file:line:col`, the offending source line, a caret underline
/// of the span, and the message.
pub fn format_error(err: &ErrorInfo) -> String {
    let mut out = String::new();
    out.push_str(&err.title);
    out.push('\n');
    if let (Some(span), Some(source)) = (err.span, err.source.as_ref()) {
        if let Some((line, col)) = err.line_column() {
            let name = err.source_name.as_deref().unwrap_or("unknown file");
            out.push_str(&format!(" --> {name}:{line}:{col}\n"));
            let line_text = source.lines().nth(line - 1).unwrap_or("");
            let gutter = line.to_string().len();
            out.push_str(&format!("{} |\n", " ".repeat(gutter)));
            out.push_str(&format!("{line} | {line_text}\n"));
            // Caret underline, clipped to the displayed line.
            let line_chars = line_text.chars().count();
            let start_col = col - 1;
            let span_len = span.len().max(1);
            let carets = span_len.min(line_chars.saturating_sub(start_col).max(1));
            out.push_str(&format!(
                "{} | {}{}\n",
                " ".repeat(gutter),
                " ".repeat(start_col),
                "^".repeat(carets)
            ));
            out.push_str(&format!("{} |\n", " ".repeat(gutter)));
        }
    }
    out.push_str(&err.message);
    out.push('\n');
    out
}

/// A parse failure (`syntax_error` upstream): one or more
/// `ErrorInfo`s. This port reports the first error only.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SyntaxError {
    pub errors: Vec<ErrorInfo>,
}

impl SyntaxError {
    pub fn new(error: ErrorInfo) -> Self {
        SyntaxError { errors: vec![error] }
    }
}

impl fmt::Display for SyntaxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for err in &self.errors {
            f.write_str(&format_error(err))?;
        }
        Ok(())
    }
}

impl std::error::Error for SyntaxError {}

/// A value was accessed as the wrong TOML type, or a required key
/// was not found (`type_error` upstream).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TypeError {
    pub message: String,
    pub expected: Option<ValueT>,
    pub actual: Option<ValueT>,
}

impl TypeError {
    pub fn new(message: impl Into<String>) -> Self {
        TypeError { message: message.into(), expected: None, actual: None }
    }

    pub fn bad_cast(context: &str, expected: ValueT, actual: ValueT) -> Self {
        TypeError {
            message: format!("{context}: expected {expected}, but got {actual}"),
            expected: Some(expected),
            actual: Some(actual),
        }
    }
}

impl fmt::Display for TypeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for TypeError {}

/// Hash of a value's data, for callers that need a stable digest
/// (floats hash by bit pattern, so `0.0` and `-0.0` differ).
pub fn value_hash(value: &Value) -> u64 {
    fn hash_data(data: &ValueData, state: &mut DefaultHasher) {
        match data {
            ValueData::Empty => 0u8.hash(state),
            ValueData::Boolean { value, .. } => {
                1u8.hash(state);
                value.hash(state);
            }
            ValueData::Integer { value, .. } => {
                2u8.hash(state);
                value.hash(state);
            }
            ValueData::Floating { value, .. } => {
                3u8.hash(state);
                value.to_bits().hash(state);
            }
            ValueData::String { value, .. } => {
                4u8.hash(state);
                value.hash(state);
            }
            ValueData::OffsetDatetime { value, .. } => {
                5u8.hash(state);
                value.hash(state);
            }
            ValueData::LocalDatetime { value, .. } => {
                6u8.hash(state);
                value.hash(state);
            }
            ValueData::LocalDate { value, .. } => {
                7u8.hash(state);
                value.hash(state);
            }
            ValueData::LocalTime { value, .. } => {
                8u8.hash(state);
                value.hash(state);
            }
            ValueData::Array { values, .. } => {
                9u8.hash(state);
                values.len().hash(state);
                for v in values {
                    hash_data(&v.data, state);
                }
            }
            ValueData::Table { values, .. } => {
                10u8.hash(state);
                values.len().hash(state);
                for (k, v) in values.iter() {
                    k.hash(state);
                    hash_data(&v.data, state);
                }
            }
        }
    }
    let mut hasher = DefaultHasher::new();
    hash_data(&value.data, &mut hasher);
    hasher.finish()
}

// ============================================================================
// Value
// ============================================================================

/// The TOML type of a value (`value_t` upstream), with the same
/// numeric discriminants.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[repr(u8)]
pub enum ValueT {
    #[default]
    Empty = 0,
    Boolean = 1,
    Integer = 2,
    Floating = 3,
    String = 4,
    OffsetDatetime = 5,
    LocalDatetime = 6,
    LocalDate = 7,
    LocalTime = 8,
    Array = 9,
    Table = 10,
}

impl fmt::Display for ValueT {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ValueT::Empty => "empty",
            ValueT::Boolean => "boolean",
            ValueT::Integer => "integer",
            ValueT::Floating => "floating",
            ValueT::String => "string",
            ValueT::OffsetDatetime => "offset_datetime",
            ValueT::LocalDatetime => "local_datetime",
            ValueT::LocalDate => "local_date",
            ValueT::LocalTime => "local_time",
            ValueT::Array => "array",
            ValueT::Table => "table",
        })
    }
}

/// How a table came to exist; drives the parser's redefinition
/// rules (an inline or dotted-key table may not be extended later,
/// an implicit table may still be defined by its own header).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum TableState {
    /// Created as a parent of a header; may still be defined.
    Implicit,
    /// Defined by a `[table]` header or an array-of-tables element.
    #[default]
    Explicit,
    /// Created by dotted keys; may gain more dotted keys but no
    /// header.
    Dotted,
    /// An inline table `{...}`; completely frozen.
    Inline,
}

/// The payload of a [`Value`], with its serialization format info.
#[derive(Clone, Debug)]
pub enum ValueData {
    Empty,
    Boolean { value: bool, format: BooleanFormatInfo },
    Integer { value: i64, format: IntegerFormatInfo },
    Floating { value: f64, format: FloatingFormatInfo },
    String { value: String, format: StringFormatInfo },
    OffsetDatetime { value: OffsetDatetime, format: OffsetDatetimeFormatInfo },
    LocalDatetime { value: LocalDatetime, format: LocalDatetimeFormatInfo },
    LocalDate { value: LocalDate, format: LocalDateFormatInfo },
    LocalTime { value: LocalTime, format: LocalTimeFormatInfo },
    Array { values: Vec<Value>, format: ArrayFormatInfo },
    Table { values: OrderedMap<String, Value>, format: TableFormatInfo },
}

impl ValueData {
    pub fn type_of(&self) -> ValueT {
        match self {
            ValueData::Empty => ValueT::Empty,
            ValueData::Boolean { .. } => ValueT::Boolean,
            ValueData::Integer { .. } => ValueT::Integer,
            ValueData::Floating { .. } => ValueT::Floating,
            ValueData::String { .. } => ValueT::String,
            ValueData::OffsetDatetime { .. } => ValueT::OffsetDatetime,
            ValueData::LocalDatetime { .. } => ValueT::LocalDatetime,
            ValueData::LocalDate { .. } => ValueT::LocalDate,
            ValueData::LocalTime { .. } => ValueT::LocalTime,
            ValueData::Array { .. } => ValueT::Array,
            ValueData::Table { .. } => ValueT::Table,
        }
    }
}

impl PartialEq for ValueData {
    /// Data equality: format info is ignored, floats compare with
    /// `==` (so `nan != nan`, as upstream).
    fn eq(&self, other: &Self) -> bool {
        use ValueData::*;
        match (self, other) {
            (Empty, Empty) => true,
            (Boolean { value: a, .. }, Boolean { value: b, .. }) => a == b,
            (Integer { value: a, .. }, Integer { value: b, .. }) => a == b,
            (Floating { value: a, .. }, Floating { value: b, .. }) => a == b,
            (String { value: a, .. }, String { value: b, .. }) => a == b,
            (OffsetDatetime { value: a, .. }, OffsetDatetime { value: b, .. }) => a == b,
            (LocalDatetime { value: a, .. }, LocalDatetime { value: b, .. }) => a == b,
            (LocalDate { value: a, .. }, LocalDate { value: b, .. }) => a == b,
            (LocalTime { value: a, .. }, LocalTime { value: b, .. }) => a == b,
            (Array { values: a, .. }, Array { values: b, .. }) => a == b,
            (Table { values: a, .. }, Table { values: b, .. }) => {
                a.len() == b.len()
                    && a.iter().all(|(k, v)| b.get(k).map_or(false, |w| v == w))
            }
            _ => false,
        }
    }
}

/// A TOML value (`basic_value` with the default/ordered type
/// config): payload plus preserved comments and, for parsed values,
/// the source span it came from.
#[derive(Clone, Debug)]
pub struct Value {
    pub data: ValueData,
    /// Comments attached to this value, without the leading `#`
    /// (the text after it, as written).
    pub comments: Vec<String>,
    /// Character span in the parsed source, if it was parsed.
    pub span: Option<Span>,
    /// Parser bookkeeping for tables; `Explicit` for other values.
    pub table_state: TableState,
}

/// The array type of the default type config.
pub type Array = Vec<Value>;
/// The table type of the default type config (insertion-ordered).
pub type Table = OrderedMap<String, Value>;

impl Default for Value {
    fn default() -> Self {
        Value::empty()
    }
}

impl PartialEq for Value {
    /// Upstream equality also compares comments; spans, format info
    /// and table state are not part of a value's identity.
    fn eq(&self, other: &Self) -> bool {
        self.data == other.data && self.comments == other.comments
    }
}

impl Value {
    fn from_data(data: ValueData) -> Self {
        Value { data, comments: Vec::new(), span: None, table_state: TableState::Explicit }
    }

    pub fn empty() -> Self {
        Self::from_data(ValueData::Empty)
    }

    pub fn boolean(value: bool) -> Self {
        Self::from_data(ValueData::Boolean { value, format: BooleanFormatInfo })
    }

    pub fn integer(value: i64) -> Self {
        Self::from_data(ValueData::Integer { value, format: IntegerFormatInfo::default() })
    }

    pub fn floating(value: f64) -> Self {
        Self::from_data(ValueData::Floating { value, format: FloatingFormatInfo::default() })
    }

    pub fn string(value: impl Into<String>) -> Self {
        Self::from_data(ValueData::String {
            value: value.into(),
            format: StringFormatInfo::default(),
        })
    }

    pub fn offset_datetime(value: OffsetDatetime) -> Self {
        Self::from_data(ValueData::OffsetDatetime {
            value,
            format: OffsetDatetimeFormatInfo::default(),
        })
    }

    pub fn local_datetime(value: LocalDatetime) -> Self {
        Self::from_data(ValueData::LocalDatetime {
            value,
            format: LocalDatetimeFormatInfo::default(),
        })
    }

    pub fn local_date(value: LocalDate) -> Self {
        Self::from_data(ValueData::LocalDate { value, format: LocalDateFormatInfo })
    }

    pub fn local_time(value: LocalTime) -> Self {
        Self::from_data(ValueData::LocalTime {
            value,
            format: LocalTimeFormatInfo::default(),
        })
    }

    pub fn array(values: Vec<Value>) -> Self {
        Self::from_data(ValueData::Array { values, format: ArrayFormatInfo::default() })
    }

    pub fn table(values: Table) -> Self {
        Self::from_data(ValueData::Table { values, format: TableFormatInfo::default() })
    }

    /// Attach comments (builder style).
    pub fn with_comments(mut self, comments: Vec<String>) -> Self {
        self.comments = comments;
        self
    }

    pub fn type_of(&self) -> ValueT {
        self.data.type_of()
    }

    pub fn is_empty(&self) -> bool {
        matches!(self.data, ValueData::Empty)
    }
    pub fn is_boolean(&self) -> bool {
        matches!(self.data, ValueData::Boolean { .. })
    }
    pub fn is_integer(&self) -> bool {
        matches!(self.data, ValueData::Integer { .. })
    }
    pub fn is_floating(&self) -> bool {
        matches!(self.data, ValueData::Floating { .. })
    }
    pub fn is_string(&self) -> bool {
        matches!(self.data, ValueData::String { .. })
    }
    pub fn is_offset_datetime(&self) -> bool {
        matches!(self.data, ValueData::OffsetDatetime { .. })
    }
    pub fn is_local_datetime(&self) -> bool {
        matches!(self.data, ValueData::LocalDatetime { .. })
    }
    pub fn is_local_date(&self) -> bool {
        matches!(self.data, ValueData::LocalDate { .. })
    }
    pub fn is_local_time(&self) -> bool {
        matches!(self.data, ValueData::LocalTime { .. })
    }
    pub fn is_array(&self) -> bool {
        matches!(self.data, ValueData::Array { .. })
    }
    pub fn is_table(&self) -> bool {
        matches!(self.data, ValueData::Table { .. })
    }

    fn bad_cast(&self, context: &str, expected: ValueT) -> TypeError {
        TypeError::bad_cast(context, expected, self.type_of())
    }

    pub fn as_boolean(&self) -> Result<bool, TypeError> {
        match &self.data {
            ValueData::Boolean { value, .. } => Ok(*value),
            _ => Err(self.bad_cast("toml::value::as_boolean", ValueT::Boolean)),
        }
    }

    pub fn as_integer(&self) -> Result<i64, TypeError> {
        match &self.data {
            ValueData::Integer { value, .. } => Ok(*value),
            _ => Err(self.bad_cast("toml::value::as_integer", ValueT::Integer)),
        }
    }

    pub fn as_floating(&self) -> Result<f64, TypeError> {
        match &self.data {
            ValueData::Floating { value, .. } => Ok(*value),
            _ => Err(self.bad_cast("toml::value::as_floating", ValueT::Floating)),
        }
    }

    pub fn as_string(&self) -> Result<&str, TypeError> {
        match &self.data {
            ValueData::String { value, .. } => Ok(value),
            _ => Err(self.bad_cast("toml::value::as_string", ValueT::String)),
        }
    }

    pub fn as_offset_datetime(&self) -> Result<OffsetDatetime, TypeError> {
        match &self.data {
            ValueData::OffsetDatetime { value, .. } => Ok(*value),
            _ => Err(self.bad_cast("toml::value::as_offset_datetime", ValueT::OffsetDatetime)),
        }
    }

    pub fn as_local_datetime(&self) -> Result<LocalDatetime, TypeError> {
        match &self.data {
            ValueData::LocalDatetime { value, .. } => Ok(*value),
            _ => Err(self.bad_cast("toml::value::as_local_datetime", ValueT::LocalDatetime)),
        }
    }

    pub fn as_local_date(&self) -> Result<LocalDate, TypeError> {
        match &self.data {
            ValueData::LocalDate { value, .. } => Ok(*value),
            _ => Err(self.bad_cast("toml::value::as_local_date", ValueT::LocalDate)),
        }
    }

    pub fn as_local_time(&self) -> Result<LocalTime, TypeError> {
        match &self.data {
            ValueData::LocalTime { value, .. } => Ok(*value),
            _ => Err(self.bad_cast("toml::value::as_local_time", ValueT::LocalTime)),
        }
    }

    pub fn as_array(&self) -> Result<&Array, TypeError> {
        match &self.data {
            ValueData::Array { values, .. } => Ok(values),
            _ => Err(self.bad_cast("toml::value::as_array", ValueT::Array)),
        }
    }

    pub fn as_array_mut(&mut self) -> Result<&mut Array, TypeError> {
        let actual = self.type_of();
        match &mut self.data {
            ValueData::Array { values, .. } => Ok(values),
            _ => Err(TypeError::bad_cast("toml::value::as_array", ValueT::Array, actual)),
        }
    }

    pub fn as_table(&self) -> Result<&Table, TypeError> {
        match &self.data {
            ValueData::Table { values, .. } => Ok(values),
            _ => Err(self.bad_cast("toml::value::as_table", ValueT::Table)),
        }
    }

    pub fn as_table_mut(&mut self) -> Result<&mut Table, TypeError> {
        let actual = self.type_of();
        match &mut self.data {
            ValueData::Table { values, .. } => Ok(values),
            _ => Err(TypeError::bad_cast("toml::value::as_table", ValueT::Table, actual)),
        }
    }

    /// Number of elements (array) or entries (table).
    pub fn len(&self) -> Result<usize, TypeError> {
        match &self.data {
            ValueData::Array { values, .. } => Ok(values.len()),
            ValueData::Table { values, .. } => Ok(values.len()),
            _ => Err(TypeError::new(format!(
                "toml::value::size: expected array or table, but got {}",
                self.type_of()
            ))),
        }
    }

    /// Whether a table contains `key` (error if not a table).
    pub fn contains(&self, key: &str) -> Result<bool, TypeError> {
        Ok(self.as_table()?.contains_key(&key.to_string()))
    }

    /// Table lookup returning `None` for a missing key or a
    /// non-table value.
    pub fn get(&self, key: &str) -> Option<&Value> {
        match &self.data {
            ValueData::Table { values, .. } => values.get(&key.to_string()),
            _ => None,
        }
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        match &mut self.data {
            ValueData::Table { values, .. } => values.get_mut(&key.to_string()),
            _ => None,
        }
    }

    /// Table lookup that errors on a missing key or non-table
    /// (`value::at` upstream).
    pub fn at(&self, key: &str) -> Result<&Value, TypeError> {
        let table = self.as_table()?;
        table.get(&key.to_string()).ok_or_else(|| {
            TypeError::new(format!("toml::value::at: key \"{key}\" not found"))
        })
    }

    /// Follow a path of table keys (`toml::find` upstream).
    pub fn get_path(&self, keys: &[&str]) -> Option<&Value> {
        let mut current = self;
        for key in keys {
            current = current.get(key)?;
        }
        Some(current)
    }

    /// Append to an array value.
    pub fn push_back(&mut self, value: Value) -> Result<(), TypeError> {
        self.as_array_mut()?.push(value);
        Ok(())
    }

    /// Insert into a table value, replacing any existing entry and
    /// returning it.
    pub fn insert(&mut self, key: impl Into<String>, value: Value) -> Result<Option<Value>, TypeError> {
        Ok(self.as_table_mut()?.insert(key.into(), value))
    }
}

impl fmt::Display for Value {
    /// Serialize as a TOML document (tables) or value (everything
    /// else), honouring format info and comments. See [`format`].
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&format(self))
    }
}

impl From<bool> for Value {
    fn from(v: bool) -> Self {
        Value::boolean(v)
    }
}
impl From<i64> for Value {
    fn from(v: i64) -> Self {
        Value::integer(v)
    }
}
impl From<i32> for Value {
    fn from(v: i32) -> Self {
        Value::integer(v as i64)
    }
}
impl From<f64> for Value {
    fn from(v: f64) -> Self {
        Value::floating(v)
    }
}
impl From<&str> for Value {
    fn from(v: &str) -> Self {
        Value::string(v)
    }
}
impl From<String> for Value {
    fn from(v: String) -> Self {
        Value::string(v)
    }
}
impl From<LocalDate> for Value {
    fn from(v: LocalDate) -> Self {
        Value::local_date(v)
    }
}
impl From<LocalTime> for Value {
    fn from(v: LocalTime) -> Self {
        Value::local_time(v)
    }
}
impl From<LocalDatetime> for Value {
    fn from(v: LocalDatetime) -> Self {
        Value::local_datetime(v)
    }
}
impl From<OffsetDatetime> for Value {
    fn from(v: OffsetDatetime) -> Self {
        Value::offset_datetime(v)
    }
}
impl From<Vec<Value>> for Value {
    fn from(v: Vec<Value>) -> Self {
        Value::array(v)
    }
}
impl From<Table> for Value {
    fn from(v: Table) -> Self {
        Value::table(v)
    }
}

/// Convert a Rust value into a TOML [`Value`] (`toml::into` /
/// `into_toml` upstream).
pub trait IntoToml {
    fn into_toml(self) -> Value;
}

/// Extract a Rust value from a TOML [`Value`] (`toml::from` /
/// `from_toml` upstream).
pub trait FromToml: Sized {
    fn from_toml(value: &Value) -> Result<Self, TypeError>;
}

macro_rules! into_from_via_value {
    ($ty:ty, $make:expr, $get:ident) => {
        impl IntoToml for $ty {
            fn into_toml(self) -> Value {
                ($make)(self)
            }
        }
        impl FromToml for $ty {
            fn from_toml(value: &Value) -> Result<Self, TypeError> {
                value.$get()
            }
        }
    };
}

into_from_via_value!(bool, Value::boolean, as_boolean);
into_from_via_value!(i64, Value::integer, as_integer);
into_from_via_value!(f64, Value::floating, as_floating);
into_from_via_value!(LocalDate, Value::local_date, as_local_date);
into_from_via_value!(LocalTime, Value::local_time, as_local_time);
into_from_via_value!(LocalDatetime, Value::local_datetime, as_local_datetime);
into_from_via_value!(OffsetDatetime, Value::offset_datetime, as_offset_datetime);

impl IntoToml for String {
    fn into_toml(self) -> Value {
        Value::string(self)
    }
}
impl FromToml for String {
    fn from_toml(value: &Value) -> Result<Self, TypeError> {
        Ok(value.as_string()?.to_string())
    }
}
impl IntoToml for &str {
    fn into_toml(self) -> Value {
        Value::string(self)
    }
}
impl IntoToml for i32 {
    fn into_toml(self) -> Value {
        Value::integer(self as i64)
    }
}
impl FromToml for i32 {
    fn from_toml(value: &Value) -> Result<Self, TypeError> {
        let v = value.as_integer()?;
        i32::try_from(v).map_err(|_| {
            TypeError::new(format!("toml::from: integer {v} does not fit in i32"))
        })
    }
}
impl IntoToml for Value {
    fn into_toml(self) -> Value {
        self
    }
}
impl FromToml for Value {
    fn from_toml(value: &Value) -> Result<Self, TypeError> {
        Ok(value.clone())
    }
}
impl<T: IntoToml> IntoToml for Vec<T> {
    fn into_toml(self) -> Value {
        Value::array(self.into_iter().map(|v| v.into_toml()).collect())
    }
}
impl<T: FromToml> FromToml for Vec<T> {
    fn from_toml(value: &Value) -> Result<Self, TypeError> {
        value.as_array()?.iter().map(|v| T::from_toml(v)).collect()
    }
}
impl<T: IntoToml> IntoToml for Option<T> {
    fn into_toml(self) -> Value {
        match self {
            Some(v) => v.into_toml(),
            None => Value::empty(),
        }
    }
}
impl<T: FromToml> FromToml for Option<T> {
    fn from_toml(value: &Value) -> Result<Self, TypeError> {
        if value.is_empty() {
            Ok(None)
        } else {
            Ok(Some(T::from_toml(value)?))
        }
    }
}
impl<T: IntoToml> IntoToml for OrderedMap<String, T> {
    fn into_toml(self) -> Value {
        let mut table = Table::new();
        for (k, v) in self {
            table.push_back(k, v.into_toml());
        }
        Value::table(table)
    }
}
impl<T: FromToml> FromToml for OrderedMap<String, T> {
    fn from_toml(value: &Value) -> Result<Self, TypeError> {
        let mut out = OrderedMap::new();
        for (k, v) in value.as_table()?.iter() {
            out.push_back(k.clone(), T::from_toml(v)?);
        }
        Ok(out)
    }
}

/// Find the value at a path of table keys, erroring if any step is
/// missing or not a table (`toml::find` upstream).
pub fn find<'a>(value: &'a Value, keys: &[&str]) -> Result<&'a Value, TypeError> {
    let mut current = value;
    for key in keys {
        current = current.at(key)?;
    }
    Ok(current)
}

/// Find the value at a path, or return `default` if it is absent
/// (`toml::find_or` upstream).
pub fn find_or<'a>(value: &'a Value, keys: &[&str], default: &'a Value) -> &'a Value {
    value.get_path(keys).unwrap_or(default)
}

// ============================================================================
// Parser
// ============================================================================

type ParseResult<T> = Result<T, SyntaxError>;

struct Parser {
    chars: Vec<char>,
    pos: usize,
    spec: Spec,
    source_name: String,
    source: String,
}

impl Parser {
    fn new(content: &str, spec: Spec, source_name: &str) -> Self {
        Parser {
            chars: content.chars().collect(),
            pos: 0,
            spec,
            source_name: source_name.to_string(),
            source: content.to_string(),
        }
    }

    fn error(&self, title: &str, message: impl Into<String>, span: Span) -> SyntaxError {
        SyntaxError::new(ErrorInfo {
            title: title.to_string(),
            message: message.into(),
            span: Some(span),
            source_name: Some(self.source_name.clone()),
            source: Some(self.source.clone()),
        })
    }

    fn error_at(&self, title: &str, message: impl Into<String>, start: usize) -> SyntaxError {
        self.error(title, message, Span::new(start, (start + 1).min(self.chars.len().max(start))))
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        Some(c)
    }

    fn eof(&self) -> bool {
        self.pos >= self.chars.len()
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(' ') | Some('\t')) {
            self.pos += 1;
        }
    }

    /// Consume one newline (`\n` or `\r\n`); false if not at one.
    fn consume_newline(&mut self) -> bool {
        match self.peek() {
            Some('\n') => {
                self.pos += 1;
                true
            }
            Some('\r') if self.peek_at(1) == Some('\n') => {
                self.pos += 2;
                true
            }
            _ => false,
        }
    }

    fn at_newline(&self) -> bool {
        self.peek() == Some('\n')
            || (self.peek() == Some('\r') && self.peek_at(1) == Some('\n'))
    }

    /// Parse a `# ...` comment; returns the text after `#`.
    fn parse_comment(&mut self) -> ParseResult<String> {
        let start = self.pos;
        debug_assert_eq!(self.peek(), Some('#'));
        self.pos += 1;
        let mut text = String::new();
        while let Some(c) = self.peek() {
            if c == '\n' || (c == '\r' && self.peek_at(1) == Some('\n')) {
                break;
            }
            if (c as u32) < 0x20 && c != '\t' || c as u32 == 0x7f {
                if !self.spec.ext_allow_control_characters_in_comments {
                    return Err(self.error_at(
                        "toml::parse_comment: control character in comment",
                        "control characters other than tab are not allowed in comments",
                        self.pos,
                    ));
                }
            }
            text.push(c);
            self.pos += 1;
        }
        let _ = start;
        Ok(text)
    }

    /// After a key/value pair or header: optional comment, then a
    /// newline or EOF must follow. Returns the trailing comment.
    fn end_of_line(&mut self) -> ParseResult<Option<String>> {
        self.skip_ws();
        let comment = if self.peek() == Some('#') {
            Some(self.parse_comment()?)
        } else {
            None
        };
        self.skip_ws();
        if self.eof() || self.consume_newline() {
            Ok(comment)
        } else {
            Err(self.error_at(
                "toml::parse: expected newline",
                "expected a newline or end of file after the value",
                self.pos,
            ))
        }
    }

    fn parse_document(&mut self) -> ParseResult<Value> {
        let mut root = Value::table(Table::new());
        let mut current_path: Vec<String> = Vec::new();
        let mut pending_comments: Vec<String> = Vec::new();
        loop {
            self.skip_ws();
            if self.eof() {
                break;
            }
            if self.consume_newline() {
                continue;
            }
            if self.peek() == Some('#') {
                let comment = self.parse_comment()?;
                pending_comments.push(comment);
                self.consume_newline();
                continue;
            }
            if self.peek() == Some('[') {
                let header_start = self.pos;
                let (path, array_of_tables) = self.parse_header()?;
                let header_span = Span::new(header_start, self.pos);
                let trailing = self.end_of_line()?;
                let mut comments = std::mem::take(&mut pending_comments);
                if let Some(c) = trailing {
                    comments.push(c);
                }
                self.apply_header(&mut root, &path, array_of_tables, comments, header_span)?;
                current_path = path;
            } else {
                let start = self.pos;
                let keys = self.parse_key()?;
                self.skip_ws();
                if self.bump() != Some('=') {
                    return Err(self.error_at(
                        "toml::parse_key_value_pair: expected '='",
                        "expected '=' after the key",
                        self.pos.saturating_sub(1).max(start),
                    ));
                }
                self.skip_ws();
                let mut value = self.parse_value()?;
                let trailing = self.end_of_line()?;
                let mut comments = std::mem::take(&mut pending_comments);
                comments.extend(value.comments.drain(..));
                if let Some(c) = trailing {
                    comments.push(c);
                }
                value.comments = comments;
                let span = value.span.unwrap_or(Span::new(start, self.pos));
                let table = navigate_existing(&mut root, &current_path).ok_or_else(|| {
                    self.error("toml::parse: internal error", "current table vanished", span)
                })?;
                insert_dotted(self, table, &keys, value, span)?;
            }
        }
        root.comments = pending_comments;
        Ok(root)
    }

    /// `[a.b.c]` or `[[a.b]]`; returns the key path and whether it
    /// is an array-of-tables header.
    fn parse_header(&mut self) -> ParseResult<(Vec<String>, bool)> {
        let start = self.pos;
        self.pos += 1; // '['
        let array_of_tables = if self.peek() == Some('[') {
            self.pos += 1;
            true
        } else {
            false
        };
        self.skip_ws();
        let keys = self.parse_key()?;
        self.skip_ws();
        if self.bump() != Some(']') {
            return Err(self.error_at(
                "toml::parse_table_key: invalid table key",
                "expected ']' to close the table header",
                self.pos.saturating_sub(1).max(start),
            ));
        }
        if array_of_tables && self.bump() != Some(']') {
            return Err(self.error_at(
                "toml::parse_array_table_key: invalid array-of-tables key",
                "expected ']]' to close the array-of-tables header",
                self.pos.saturating_sub(1).max(start),
            ));
        }
        Ok((keys, array_of_tables))
    }

    /// Create/define the table (or append the array element) named
    /// by a header, enforcing the redefinition rules.
    fn apply_header(
        &self,
        root: &mut Value,
        path: &[String],
        array_of_tables: bool,
        comments: Vec<String>,
        span: Span,
    ) -> ParseResult<()> {
        let mut current: &mut Value = root;
        for (index, key) in path.iter().enumerate() {
            let last = index + 1 == path.len();
            // Descend into the newest element of an array of tables.
            if is_array_of_tables(current) {
                current = match &mut current.data {
                    ValueData::Array { values, .. } => match values.last_mut() {
                        Some(v) => v,
                        None => {
                            return Err(self.error(
                                "toml::parse: empty array of tables",
                                "array of tables has no element to extend",
                                span,
                            ))
                        }
                    },
                    _ => unreachable!(),
                };
            }
            let table = match &mut current.data {
                ValueData::Table { values, .. } => values,
                _ => {
                    return Err(self.error(
                        "toml::parse: cannot redefine value as table",
                        format!(
                            "key \"{}\" is already defined as a {}",
                            path[..index].join("."),
                            current.type_of()
                        ),
                        span,
                    ))
                }
            };
            let (entry, created) = table.get_or_insert_with(key.clone(), || {
                let mut v = Value::table(Table::new());
                v.table_state = TableState::Implicit;
                if let ValueData::Table { format, .. } = &mut v.data {
                    format.fmt = TableFormat::Implicit;
                }
                v
            });
            if !last {
                match &entry.data {
                    ValueData::Table { .. } => {
                        if matches!(entry.table_state, TableState::Dotted | TableState::Inline) {
                            return Err(self.error(
                                "toml::parse: cannot redefine table",
                                format!(
                                    "table \"{}\" was defined by dotted keys or as an \
                                     inline table and cannot be extended",
                                    path[..=index].join(".")
                                ),
                                span,
                            ));
                        }
                    }
                    ValueData::Array { format, .. }
                        if format.fmt == ArrayFormat::ArrayOfTables => {}
                    _ => {
                        return Err(self.error(
                            "toml::parse: cannot redefine value as table",
                            format!(
                                "key \"{}\" is already defined as a {}",
                                path[..=index].join("."),
                                entry.type_of()
                            ),
                            span,
                        ))
                    }
                }
                current = entry;
                continue;
            }
            // Last key: define the table or append an element.
            if array_of_tables {
                if created {
                    let mut element = Value::table(Table::new());
                    element.comments = comments;
                    *entry = Value::from_data(ValueData::Array {
                        values: vec![element],
                        format: ArrayFormatInfo {
                            fmt: ArrayFormat::ArrayOfTables,
                            ..ArrayFormatInfo::default()
                        },
                    });
                } else {
                    match &mut entry.data {
                        ValueData::Array { values, format }
                            if format.fmt == ArrayFormat::ArrayOfTables =>
                        {
                            let mut element = Value::table(Table::new());
                            element.comments = comments;
                            values.push(element);
                        }
                        _ => {
                            return Err(self.error(
                                "toml::parse: cannot redefine value as array of tables",
                                format!(
                                    "key \"{}\" is already defined as a {}",
                                    path.join("."),
                                    entry.type_of()
                                ),
                                span,
                            ))
                        }
                    }
                }
            } else if created {
                entry.table_state = TableState::Explicit;
                if let ValueData::Table { format, .. } = &mut entry.data {
                    format.fmt = TableFormat::Multiline;
                }
                entry.comments = comments;
            } else {
                match &entry.data {
                    ValueData::Table { .. } if entry.table_state == TableState::Implicit => {
                        entry.table_state = TableState::Explicit;
                        if let ValueData::Table { format, .. } = &mut entry.data {
                            format.fmt = TableFormat::Multiline;
                        }
                        entry.comments = comments;
                    }
                    _ => {
                        return Err(self.error(
                            "toml::parse: duplicate table",
                            format!("table \"{}\" is already defined", path.join(".")),
                            span,
                        ))
                    }
                }
            }
            return Ok(());
        }
        Ok(())
    }

    /// A dotted key: one or more simple keys separated by `.`.
    fn parse_key(&mut self) -> ParseResult<Vec<String>> {
        let mut keys = Vec::new();
        loop {
            self.skip_ws();
            keys.push(self.parse_simple_key()?);
            self.skip_ws();
            if self.peek() == Some('.') {
                self.pos += 1;
            } else {
                return Ok(keys);
            }
        }
    }

    fn parse_simple_key(&mut self) -> ParseResult<String> {
        match self.peek() {
            Some('"') => {
                if self.peek_at(1) == Some('"') && self.peek_at(2) == Some('"') {
                    Err(self.error_at(
                        "toml::parse_simple_key: invalid key",
                        "multiline strings cannot be used as keys",
                        self.pos,
                    ))
                } else {
                    Ok(self.parse_basic_string()?.0)
                }
            }
            Some('\'') => {
                if self.peek_at(1) == Some('\'') && self.peek_at(2) == Some('\'') {
                    Err(self.error_at(
                        "toml::parse_simple_key: invalid key",
                        "multiline strings cannot be used as keys",
                        self.pos,
                    ))
                } else {
                    Ok(self.parse_literal_string()?.0)
                }
            }
            _ => {
                let start = self.pos;
                while let Some(c) = self.peek() {
                    let bare = c.is_ascii_alphanumeric()
                        || c == '_'
                        || c == '-'
                        || (self.spec.ext_allow_non_english_in_bare_keys && c.is_alphabetic());
                    if !bare {
                        break;
                    }
                    self.pos += 1;
                }
                if self.pos == start {
                    return Err(self.error_at(
                        "toml::parse_simple_key: invalid key",
                        "expected a bare key or a quoted key",
                        start,
                    ));
                }
                Ok(self.chars[start..self.pos].iter().collect())
            }
        }
    }

    fn parse_value(&mut self) -> ParseResult<Value> {
        let start = self.pos;
        let mut value = match self.peek() {
            Some('"') | Some('\'') => {
                let (text, format) = self.parse_string()?;
                Value::from_data(ValueData::String { value: text, format })
            }
            Some('[') => self.parse_array()?,
            Some('{') => self.parse_inline_table()?,
            Some('t') | Some('f') => self.parse_boolean()?,
            Some('n') if self.spec.ext_null_value && self.word_ahead("null") => {
                self.pos += 4;
                Value::empty()
            }
            Some(c) if c.is_ascii_digit() || c == '+' || c == '-' || c == 'i' || c == 'n' => {
                self.parse_number_or_datetime()?
            }
            _ => {
                return Err(self.error_at(
                    "toml::parse_value: invalid value",
                    "expected a string, number, boolean, datetime, array or inline table",
                    start,
                ))
            }
        };
        if value.span.is_none() {
            value.span = Some(Span::new(start, self.pos));
        }
        Ok(value)
    }

    fn word_ahead(&self, word: &str) -> bool {
        let word_chars: Vec<char> = word.chars().collect();
        if self.chars.len() < self.pos + word_chars.len() {
            return false;
        }
        if self.chars[self.pos..self.pos + word_chars.len()] != word_chars[..] {
            return false;
        }
        // The word must not continue as a longer bare token.
        match self.peek_at(word_chars.len()) {
            None => true,
            Some(c) => !(c.is_ascii_alphanumeric() || c == '_' || c == '-'),
        }
    }

    fn parse_boolean(&mut self) -> ParseResult<Value> {
        if self.word_ahead("true") {
            self.pos += 4;
            Ok(Value::boolean(true))
        } else if self.word_ahead("false") {
            self.pos += 5;
            Ok(Value::boolean(false))
        } else {
            Err(self.error_at(
                "toml::parse_boolean: invalid boolean",
                "expected `true` or `false`",
                self.pos,
            ))
        }
    }

    /// Skip whitespace, newlines and comments inside an array,
    /// collecting the comments. Returns whether a newline was seen.
    fn skip_array_spacer(&mut self, comments: &mut Vec<String>) -> ParseResult<bool> {
        let mut saw_newline = false;
        loop {
            self.skip_ws();
            if self.consume_newline() {
                saw_newline = true;
                continue;
            }
            if self.peek() == Some('#') {
                comments.push(self.parse_comment()?);
                continue;
            }
            return Ok(saw_newline);
        }
    }

    fn parse_array(&mut self) -> ParseResult<Value> {
        let start = self.pos;
        self.pos += 1; // '['
        let mut values = Vec::new();
        let mut multiline = false;
        loop {
            let mut comments = Vec::new();
            multiline |= self.skip_array_spacer(&mut comments)?;
            if self.peek() == Some(']') {
                self.pos += 1;
                break;
            }
            if self.eof() {
                return Err(self.error_at(
                    "toml::parse_array: unterminated array",
                    "expected a value or ']'",
                    start,
                ));
            }
            let mut value = self.parse_value()?;
            let mut merged = comments;
            merged.extend(value.comments.drain(..));
            value.comments = merged;
            values.push(value);
            let mut trailing = Vec::new();
            multiline |= self.skip_array_spacer(&mut trailing)?;
            if let Some(last) = values.last_mut() {
                last.comments.extend(trailing);
            }
            match self.peek() {
                Some(',') => {
                    self.pos += 1;
                }
                Some(']') => {
                    self.pos += 1;
                    break;
                }
                _ => {
                    return Err(self.error_at(
                        "toml::parse_array: expected ',' or ']'",
                        "array values must be separated by commas",
                        self.pos,
                    ))
                }
            }
        }
        let format = ArrayFormatInfo {
            fmt: if multiline {
                ArrayFormat::Multiline
            } else {
                ArrayFormat::DefaultFormat
            },
            ..ArrayFormatInfo::default()
        };
        Ok(Value::from_data(ValueData::Array { values, format }))
    }

    fn parse_inline_table(&mut self) -> ParseResult<Value> {
        let start = self.pos;
        self.pos += 1; // '{'
        let mut table = Value::table(Table::new());
        table.table_state = TableState::Inline;
        if let ValueData::Table { format, .. } = &mut table.data {
            format.fmt = TableFormat::Oneline;
        }
        let allow_newlines = self.spec.v1_1_0_allow_newlines_in_inline_tables;
        let mut multiline = false;
        self.skip_ws();
        if allow_newlines {
            while self.consume_newline() {
                multiline = true;
                self.skip_ws();
            }
        }
        if self.peek() == Some('}') {
            self.pos += 1;
            return Ok(table);
        }
        loop {
            if self.at_newline() && !allow_newlines {
                return Err(self.error_at(
                    "toml::parse_inline_table: newline in inline table",
                    "newlines are not allowed in inline tables in TOML 1.0.0",
                    self.pos,
                ));
            }
            let keys = self.parse_key()?;
            self.skip_ws();
            if self.bump() != Some('=') {
                return Err(self.error_at(
                    "toml::parse_inline_table: expected '='",
                    "expected '=' after the key",
                    self.pos.saturating_sub(1).max(start),
                ));
            }
            self.skip_ws();
            let value = self.parse_value()?;
            let span = value.span.unwrap_or(Span::new(start, self.pos));
            insert_dotted(self, &mut table, &keys, value, span)?;
            self.skip_ws();
            if allow_newlines {
                while self.consume_newline() {
                    multiline = true;
                    self.skip_ws();
                }
            }
            match self.peek() {
                Some(',') => {
                    self.pos += 1;
                    self.skip_ws();
                    if allow_newlines {
                        while self.consume_newline() {
                            multiline = true;
                            self.skip_ws();
                        }
                    }
                    if self.peek() == Some('}') {
                        if self.spec.v1_1_0_allow_trailing_comma_in_inline_tables {
                            self.pos += 1;
                            break;
                        }
                        return Err(self.error_at(
                            "toml::parse_inline_table: trailing comma",
                            "a trailing comma is not allowed in inline tables \
                             in TOML 1.0.0",
                            self.pos,
                        ));
                    }
                }
                Some('}') => {
                    self.pos += 1;
                    break;
                }
                _ => {
                    return Err(self.error_at(
                        "toml::parse_inline_table: expected ',' or '}'",
                        "inline table entries must be separated by commas",
                        self.pos,
                    ))
                }
            }
        }
        if multiline {
            if let ValueData::Table { format, .. } = &mut table.data {
                format.fmt = TableFormat::MultilineOneline;
            }
        }
        Ok(table)
    }
}

fn is_array_of_tables(value: &Value) -> bool {
    matches!(
        &value.data,
        ValueData::Array { format, .. } if format.fmt == ArrayFormat::ArrayOfTables
    )
}

/// Follow `path` from the root, descending into the newest element
/// of each array of tables. The path must already exist.
fn navigate_existing<'a>(root: &'a mut Value, path: &[String]) -> Option<&'a mut Value> {
    let mut current = root;
    for key in path {
        if is_array_of_tables(current) {
            current = match &mut current.data {
                ValueData::Array { values, .. } => values.last_mut()?,
                _ => return None,
            };
        }
        current = match &mut current.data {
            ValueData::Table { values, .. } => values.get_mut(key)?,
            _ => return None,
        };
    }
    if is_array_of_tables(current) {
        current = match &mut current.data {
            ValueData::Array { values, .. } => values.last_mut()?,
            _ => return None,
        };
    }
    Some(current)
}

/// Insert `value` into `table` following dotted `keys`, creating
/// dotted sub-tables as needed and rejecting duplicates and
/// extensions of inline tables / arrays / scalars.
fn insert_dotted(
    parser: &Parser,
    table: &mut Value,
    keys: &[String],
    value: Value,
    span: Span,
) -> ParseResult<()> {
    let mut current = table;
    for (index, key) in keys.iter().enumerate() {
        let last = index + 1 == keys.len();
        let entries = match &mut current.data {
            ValueData::Table { values, .. } => values,
            _ => {
                return Err(parser.error(
                    "toml::parse: cannot add key to non-table",
                    format!("\"{}\" is not a table", keys[..index].join(".")),
                    span,
                ))
            }
        };
        if last {
            if entries.contains_key(key) {
                return Err(parser.error(
                    "toml::parse: duplicate key",
                    format!("key \"{}\" is already defined", keys.join(".")),
                    span,
                ));
            }
            entries.push_back(key.clone(), value);
            return Ok(());
        }
        let (entry, created) = entries.get_or_insert_with(key.clone(), || {
            let mut v = Value::table(Table::new());
            v.table_state = TableState::Dotted;
            if let ValueData::Table { format, .. } = &mut v.data {
                format.fmt = TableFormat::Dotted;
            }
            v
        });
        if !created {
            match &entry.data {
                ValueData::Table { .. } if entry.table_state != TableState::Inline => {}
                _ => {
                    return Err(parser.error(
                        "toml::parse: cannot redefine value",
                        format!(
                            "key \"{}\" is already defined as a {} and cannot be extended",
                            keys[..=index].join("."),
                            entry.type_of()
                        ),
                        span,
                    ))
                }
            }
        }
        current = entry;
    }
    Ok(())
}

impl Parser {
    // ------------------------------------------------------------------
    // Strings
    // ------------------------------------------------------------------

    fn parse_string(&mut self) -> ParseResult<(String, StringFormatInfo)> {
        match self.peek() {
            Some('"') => {
                if self.peek_at(1) == Some('"') && self.peek_at(2) == Some('"') {
                    self.parse_ml_basic_string()
                } else {
                    self.parse_basic_string()
                }
            }
            Some('\'') => {
                if self.peek_at(1) == Some('\'') && self.peek_at(2) == Some('\'') {
                    self.parse_ml_literal_string()
                } else {
                    self.parse_literal_string()
                }
            }
            _ => Err(self.error_at(
                "toml::parse_string: invalid string",
                "expected a basic or literal string",
                self.pos,
            )),
        }
    }

    fn check_string_char(&self, c: char, multiline: bool) -> ParseResult<()> {
        let bad = ((c as u32) < 0x20 && c != '\t' && !(multiline && (c == '\n' || c == '\r')))
            || c as u32 == 0x7f;
        if bad {
            Err(self.error_at(
                "toml::parse_string: control character in string",
                "control characters other than tab must be escaped",
                self.pos,
            ))
        } else {
            Ok(())
        }
    }

    fn parse_basic_string(&mut self) -> ParseResult<(String, StringFormatInfo)> {
        let start = self.pos;
        self.pos += 1; // opening quote
        let mut out = String::new();
        loop {
            match self.peek() {
                None | Some('\n') => {
                    return Err(self.error_at(
                        "toml::parse_basic_string: unterminated string",
                        "expected a closing '\"' on the same line",
                        start,
                    ))
                }
                Some('"') => {
                    self.pos += 1;
                    return Ok((
                        out,
                        StringFormatInfo { fmt: StringFormat::Basic, start_with_newline: false },
                    ));
                }
                Some('\\') => {
                    self.pos += 1;
                    out.push(self.parse_escape()?);
                }
                Some(c) => {
                    self.check_string_char(c, false)?;
                    out.push(c);
                    self.pos += 1;
                }
            }
        }
    }

    fn parse_literal_string(&mut self) -> ParseResult<(String, StringFormatInfo)> {
        let start = self.pos;
        self.pos += 1; // opening quote
        let mut out = String::new();
        loop {
            match self.peek() {
                None | Some('\n') => {
                    return Err(self.error_at(
                        "toml::parse_literal_string: unterminated string",
                        "expected a closing '\\'' on the same line",
                        start,
                    ))
                }
                Some('\'') => {
                    self.pos += 1;
                    return Ok((
                        out,
                        StringFormatInfo {
                            fmt: StringFormat::Literal,
                            start_with_newline: false,
                        },
                    ));
                }
                Some(c) => {
                    self.check_string_char(c, false)?;
                    out.push(c);
                    self.pos += 1;
                }
            }
        }
    }

    /// Count consecutive `quote` chars at the cursor.
    fn quote_run(&self, quote: char) -> usize {
        let mut n = 0;
        while self.peek_at(n) == Some(quote) {
            n += 1;
        }
        n
    }

    fn parse_ml_basic_string(&mut self) -> ParseResult<(String, StringFormatInfo)> {
        let start = self.pos;
        self.pos += 3; // opening """
        let start_with_newline = self.consume_newline();
        let mut out = String::new();
        loop {
            match self.peek() {
                None => {
                    return Err(self.error_at(
                        "toml::parse_ml_basic_string: unterminated string",
                        "expected a closing '\"\"\"'",
                        start,
                    ))
                }
                Some('"') => {
                    let run = self.quote_run('"');
                    if run >= 3 {
                        // Up to two quotes may precede the closing
                        // delimiter as content.
                        let extra = (run - 3).min(2);
                        for _ in 0..extra {
                            out.push('"');
                        }
                        self.pos += extra + 3;
                        return Ok((
                            out,
                            StringFormatInfo {
                                fmt: StringFormat::MultilineBasic,
                                start_with_newline,
                            },
                        ));
                    }
                    for _ in 0..run {
                        out.push('"');
                    }
                    self.pos += run;
                }
                Some('\\') => {
                    // Line-ending backslash trims following
                    // whitespace, including newlines.
                    let mut look = self.pos + 1;
                    while matches!(self.chars.get(look), Some(' ') | Some('\t')) {
                        look += 1;
                    }
                    let is_line_ending = self.chars.get(look) == Some(&'\n')
                        || (self.chars.get(look) == Some(&'\r')
                            && self.chars.get(look + 1) == Some(&'\n'));
                    if is_line_ending {
                        self.pos = look;
                        while self.consume_newline()
                            || matches!(self.peek(), Some(' ') | Some('\t'))
                        {
                            if matches!(self.peek(), Some(' ') | Some('\t')) {
                                self.pos += 1;
                            }
                        }
                    } else {
                        self.pos += 1;
                        out.push(self.parse_escape()?);
                    }
                }
                Some('\r') if self.peek_at(1) == Some('\n') => {
                    out.push('\n');
                    self.pos += 2;
                }
                Some(c) => {
                    self.check_string_char(c, true)?;
                    out.push(c);
                    self.pos += 1;
                }
            }
        }
    }

    fn parse_ml_literal_string(&mut self) -> ParseResult<(String, StringFormatInfo)> {
        let start = self.pos;
        self.pos += 3; // opening '''
        let start_with_newline = self.consume_newline();
        let mut out = String::new();
        loop {
            match self.peek() {
                None => {
                    return Err(self.error_at(
                        "toml::parse_ml_literal_string: unterminated string",
                        "expected a closing \"'''\"",
                        start,
                    ))
                }
                Some('\'') => {
                    let run = self.quote_run('\'');
                    if run >= 3 {
                        let extra = (run - 3).min(2);
                        for _ in 0..extra {
                            out.push('\'');
                        }
                        self.pos += extra + 3;
                        return Ok((
                            out,
                            StringFormatInfo {
                                fmt: StringFormat::MultilineLiteral,
                                start_with_newline,
                            },
                        ));
                    }
                    for _ in 0..run {
                        out.push('\'');
                    }
                    self.pos += run;
                }
                Some('\r') if self.peek_at(1) == Some('\n') => {
                    out.push('\n');
                    self.pos += 2;
                }
                Some(c) => {
                    self.check_string_char(c, true)?;
                    out.push(c);
                    self.pos += 1;
                }
            }
        }
    }

    /// Parse one escape sequence; the backslash is already consumed.
    fn parse_escape(&mut self) -> ParseResult<char> {
        let start = self.pos.saturating_sub(1);
        let c = self.bump().ok_or_else(|| {
            self.error_at("toml::parse_string: invalid escape", "dangling '\\'", start)
        })?;
        let simple = match c {
            'b' => Some('\u{0008}'),
            't' => Some('\t'),
            'n' => Some('\n'),
            'f' => Some('\u{000c}'),
            'r' => Some('\r'),
            '"' => Some('"'),
            '\\' => Some('\\'),
            'e' if self.spec.v1_1_0_add_escape_sequence_e => Some('\u{001b}'),
            _ => None,
        };
        if let Some(ch) = simple {
            return Ok(ch);
        }
        let digits = match c {
            'x' if self.spec.v1_1_0_add_escape_sequence_x => 2,
            'u' => 4,
            'U' => 8,
            _ => {
                return Err(self.error_at(
                    "toml::parse_string: invalid escape sequence",
                    format!("'\\{c}' is not a valid escape sequence"),
                    start,
                ))
            }
        };
        let mut code: u32 = 0;
        for _ in 0..digits {
            let d = self.bump().and_then(|ch| ch.to_digit(16)).ok_or_else(|| {
                self.error_at(
                    "toml::parse_string: invalid unicode escape",
                    format!("expected {digits} hexadecimal digits after '\\{c}'"),
                    start,
                )
            })?;
            code = code * 16 + d;
        }
        char::from_u32(code).ok_or_else(|| {
            self.error_at(
                "toml::parse_string: invalid unicode scalar",
                format!("U+{code:04X} is not a valid Unicode scalar value"),
                start,
            )
        })
    }

    // ------------------------------------------------------------------
    // Numbers and datetimes
    // ------------------------------------------------------------------

    fn digits_ahead(&self, offset: usize, count: usize) -> bool {
        (0..count).all(|i| {
            self.peek_at(offset + i).map_or(false, |c| c.is_ascii_digit())
        })
    }

    fn take_digits(&mut self, count: usize) -> Option<u32> {
        if !self.digits_ahead(0, count) {
            return None;
        }
        let mut value: u32 = 0;
        for _ in 0..count {
            value = value * 10 + self.bump()?.to_digit(10)?;
        }
        Some(value)
    }

    fn parse_number_or_datetime(&mut self) -> ParseResult<Value> {
        let start = self.pos;
        // Local date / datetime: YYYY-MM-DD ...
        if self.digits_ahead(0, 4)
            && self.peek_at(4) == Some('-')
            && self.digits_ahead(5, 2)
            && self.peek_at(7) == Some('-')
            && self.digits_ahead(8, 2)
        {
            return self.parse_date_or_datetime(start);
        }
        // Local time: HH:MM ...
        if self.digits_ahead(0, 2) && self.peek_at(2) == Some(':') && self.digits_ahead(3, 2) {
            let (time, format) = self.parse_time(start)?;
            return Ok(Value::from_data(ValueData::LocalTime { value: time, format }));
        }
        // Otherwise a number token: consume its characters. A colon
        // or stray letter ends up in the token and fails validation
        // there, which gives a better error than stopping early.
        let token_start = self.pos;
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '-' | '.' | ':') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let token: String = self.chars[token_start..self.pos].iter().collect();
        self.number_from_token(&token, start)
    }

    fn parse_date_or_datetime(&mut self, start: usize) -> ParseResult<Value> {
        let year = self.take_digits(4).unwrap_or(0) as i32;
        self.pos += 1; // '-'
        let month = self.take_digits(2).unwrap_or(0);
        self.pos += 1; // '-'
        let day = self.take_digits(2).unwrap_or(0);
        let date = LocalDate {
            year: year as i16,
            month: month.saturating_sub(1) as u8,
            day: day as u8,
        };
        if !(1..=12).contains(&month) || !date.is_valid() {
            return Err(self.error(
                "toml::parse_local_date: invalid date",
                format!("{year:04}-{month:02}-{day:02} is not a valid calendar date"),
                Span::new(start, self.pos),
            ));
        }
        // Optional time part.
        let delimiter = match self.peek() {
            Some('T') => Some(DatetimeDelimiterKind::UpperT),
            Some('t') => Some(DatetimeDelimiterKind::LowerT),
            Some(' ')
                if self.digits_ahead(1, 2)
                    && self.peek_at(3) == Some(':')
                    && self.digits_ahead(4, 2) =>
            {
                Some(DatetimeDelimiterKind::Space)
            }
            _ => None,
        };
        let Some(delimiter) = delimiter else {
            return Ok(Value::from_data(ValueData::LocalDate {
                value: date,
                format: LocalDateFormatInfo,
            }));
        };
        self.pos += 1; // delimiter
        let (time, time_format) = self.parse_time(start)?;
        // Optional UTC offset.
        match self.peek() {
            Some('Z') | Some('z') => {
                self.pos += 1;
                Ok(Value::from_data(ValueData::OffsetDatetime {
                    value: OffsetDatetime { date, time, offset: TimeOffset::new(0, 0) },
                    format: OffsetDatetimeFormatInfo {
                        delimiter,
                        has_seconds: time_format.has_seconds,
                        subsecond_precision: time_format.subsecond_precision,
                    },
                }))
            }
            Some('+') | Some('-') => {
                let sign = if self.bump() == Some('-') { -1 } else { 1 };
                let oh = self.take_digits(2);
                let colon = self.bump();
                let om = self.take_digits(2);
                match (oh, colon, om) {
                    (Some(oh), Some(':'), Some(om)) if oh <= 23 && om <= 59 => {
                        Ok(Value::from_data(ValueData::OffsetDatetime {
                            value: OffsetDatetime {
                                date,
                                time,
                                offset: TimeOffset::new(
                                    sign * oh as i32,
                                    sign * om as i32,
                                ),
                            },
                            format: OffsetDatetimeFormatInfo {
                                delimiter,
                                has_seconds: time_format.has_seconds,
                                subsecond_precision: time_format.subsecond_precision,
                            },
                        }))
                    }
                    _ => Err(self.error(
                        "toml::parse_offset_datetime: invalid offset",
                        "offset must be 'Z' or [+-]HH:MM",
                        Span::new(start, self.pos),
                    )),
                }
            }
            _ => Ok(Value::from_data(ValueData::LocalDatetime {
                value: LocalDatetime { date, time },
                format: LocalDatetimeFormatInfo {
                    delimiter,
                    has_seconds: time_format.has_seconds,
                    subsecond_precision: time_format.subsecond_precision,
                },
            })),
        }
    }

    /// `HH:MM[:SS[.fraction]]` at the cursor.
    fn parse_time(&mut self, start: usize) -> ParseResult<(LocalTime, LocalTimeFormatInfo)> {
        let hour = self.take_digits(2).unwrap_or(0);
        if self.bump() != Some(':') {
            return Err(self.error(
                "toml::parse_local_time: invalid time",
                "time must be HH:MM:SS",
                Span::new(start, self.pos),
            ));
        }
        let minute = self.take_digits(2).unwrap_or(0);
        let mut second = 0u32;
        let mut has_seconds = false;
        let mut fraction_digits = 0usize;
        let mut sub_ns: u32 = 0;
        if self.peek() == Some(':') {
            self.pos += 1;
            second = self.take_digits(2).ok_or_else(|| {
                self.error(
                    "toml::parse_local_time: invalid time",
                    "seconds must be two digits",
                    Span::new(start, self.pos),
                )
            })?;
            has_seconds = true;
            if self.peek() == Some('.') {
                self.pos += 1;
                let frac_start = self.pos;
                let mut scale: u32 = 100_000_000;
                while let Some(c) = self.peek() {
                    match c.to_digit(10) {
                        Some(d) => {
                            if fraction_digits < 9 {
                                sub_ns += d * scale;
                                scale /= 10;
                            }
                            fraction_digits += 1;
                            self.pos += 1;
                        }
                        None => break,
                    }
                }
                if self.pos == frac_start {
                    return Err(self.error(
                        "toml::parse_local_time: invalid time",
                        "expected digits after the decimal point",
                        Span::new(start, self.pos),
                    ));
                }
            }
        } else if !self.spec.v1_1_0_make_seconds_optional {
            return Err(self.error(
                "toml::parse_local_time: invalid time",
                "seconds are required in TOML 1.0.0 (HH:MM:SS)",
                Span::new(start, self.pos),
            ));
        }
        let time = LocalTime {
            hour: hour as u8,
            minute: minute as u8,
            second: second as u8,
            millisecond: (sub_ns / 1_000_000) as u16,
            microsecond: ((sub_ns / 1_000) % 1_000) as u16,
            nanosecond: (sub_ns % 1_000) as u16,
        };
        if hour > 23 || minute > 59 || second > 60 {
            return Err(self.error(
                "toml::parse_local_time: invalid time",
                format!("{hour:02}:{minute:02}:{second:02} is not a valid time of day"),
                Span::new(start, self.pos),
            ));
        }
        Ok((
            time,
            LocalTimeFormatInfo {
                has_seconds,
                subsecond_precision: fraction_digits.min(9),
            },
        ))
    }

    fn number_from_token(&self, token: &str, start: usize) -> ParseResult<Value> {
        let span = Span::new(start, start + token.chars().count());
        let invalid = |what: &str| {
            self.error(
                format!("toml::parse_{what}: invalid {what}").as_str(),
                format!("\"{token}\" is not a valid {what}"),
                span,
            )
        };
        // Split off a number suffix (extension, decimal numbers
        // only): `_` followed by a non-digit.
        let (body, suffix) = if self.spec.ext_num_suffix {
            match split_num_suffix(token) {
                Some((b, s)) => (b, s.to_string()),
                None => (token, String::new()),
            }
        } else {
            (token, String::new())
        };
        let (sign, unsigned) = match body.strip_prefix('-') {
            Some(rest) => (-1i64, rest),
            None => (1i64, body.strip_prefix('+').unwrap_or(body)),
        };
        // inf / nan
        if unsigned == "inf" || unsigned == "nan" {
            let value = if unsigned == "inf" {
                sign as f64 * f64::INFINITY
            } else if sign < 0 {
                -f64::NAN
            } else {
                f64::NAN
            };
            return Ok(Value::from_data(ValueData::Floating {
                value,
                format: FloatingFormatInfo { suffix, ..FloatingFormatInfo::default() },
            }));
        }
        // Radix integers (no sign allowed by TOML).
        for (prefix, radix, fmt) in [
            ("0x", 16u32, IntegerFormat::Hex),
            ("0o", 8, IntegerFormat::Oct),
            ("0b", 2, IntegerFormat::Bin),
        ] {
            if let Some(digits) = body.strip_prefix(prefix) {
                if fmt == IntegerFormat::Hex
                    && self.spec.ext_hex_float
                    && (digits.contains('.') || digits.contains('p') || digits.contains('P'))
                {
                    let value = parse_hex_float(digits).ok_or_else(|| invalid("floating"))?;
                    return Ok(Value::from_data(ValueData::Floating {
                        value,
                        format: FloatingFormatInfo {
                            fmt: FloatingFormat::Hex,
                            prec: 0,
                            suffix,
                        },
                    }));
                }
                if !valid_digit_groups(digits, radix) {
                    return Err(invalid("integer"));
                }
                let cleaned: String = digits.chars().filter(|c| *c != '_').collect();
                let magnitude = u64::from_str_radix(&cleaned, radix)
                    .map_err(|_| invalid("integer"))?;
                if magnitude > i64::MAX as u64 {
                    return Err(self.error(
                        "toml::parse_integer: out of range",
                        format!("\"{token}\" does not fit in a 64-bit signed integer"),
                        span,
                    ));
                }
                return Ok(Value::from_data(ValueData::Integer {
                    value: magnitude as i64,
                    format: IntegerFormatInfo {
                        fmt,
                        uppercase: !digits.chars().any(|c| c.is_ascii_lowercase()),
                        width: cleaned.len(),
                        spacer: detect_spacer(digits),
                        suffix: String::new(),
                    },
                }));
            }
        }
        if body.starts_with("0x") || body.starts_with("0o") || body.starts_with("0b") {
            return Err(invalid("integer"));
        }
        // Decimal integer or float.
        let is_float = unsigned.contains('.')
            || unsigned.contains('e')
            || unsigned.contains('E');
        if is_float {
            if !valid_float_token(unsigned) {
                return Err(invalid("floating"));
            }
            let cleaned: String = body.chars().filter(|c| *c != '_').collect();
            let value: f64 = cleaned.parse().map_err(|_| invalid("floating"))?;
            let scientific = unsigned.contains('e') || unsigned.contains('E');
            let prec = unsigned
                .split(['e', 'E'])
                .next()
                .and_then(|mantissa| mantissa.split('.').nth(1))
                .map(|frac| frac.chars().filter(|c| *c != '_').count())
                .unwrap_or(0);
            return Ok(Value::from_data(ValueData::Floating {
                value,
                format: FloatingFormatInfo {
                    fmt: if scientific {
                        FloatingFormat::Scientific
                    } else {
                        FloatingFormat::DefaultFloat
                    },
                    prec,
                    suffix,
                },
            }));
        }
        if !valid_digit_groups(unsigned, 10) || has_leading_zero(unsigned) {
            return Err(invalid("integer"));
        }
        let cleaned: String = unsigned.chars().filter(|c| *c != '_').collect();
        let magnitude: u64 = cleaned.parse().map_err(|_| invalid("integer"))?;
        let limit = if sign < 0 { i64::MAX as u64 + 1 } else { i64::MAX as u64 };
        if magnitude > limit {
            return Err(self.error(
                "toml::parse_integer: out of range",
                format!("\"{token}\" does not fit in a 64-bit signed integer"),
                span,
            ));
        }
        let value = if sign < 0 {
            (magnitude as i128 * -1) as i64
        } else {
            magnitude as i64
        };
        Ok(Value::from_data(ValueData::Integer {
            value,
            format: IntegerFormatInfo {
                fmt: IntegerFormat::Dec,
                uppercase: true,
                width: 0,
                spacer: detect_spacer(unsigned),
                suffix,
            },
        }))
    }
}

/// Split `42_i32` into (`42`, `i32`): an underscore followed by a
/// non-digit starts the suffix (decimal numbers only, so radix
/// literals with letter digits are never split).
fn split_num_suffix(token: &str) -> Option<(&str, &str)> {
    if token.starts_with("0x") || token.starts_with("0o") || token.starts_with("0b") {
        return None;
    }
    let bytes = token.as_bytes();
    for i in 1..bytes.len() {
        if bytes[i] == b'_' && !bytes[i - 1].is_ascii_digit() {
            continue;
        }
        if bytes[i] == b'_'
            && i + 1 < bytes.len()
            && !bytes[i + 1].is_ascii_digit()
            && bytes[i + 1] != b'_'
        {
            return Some((&token[..i], &token[i + 1..]));
        }
    }
    None
}

/// Digits with `_` separators: non-empty, every character a digit in
/// `radix` or `_`, and each `_` between two digits.
fn valid_digit_groups(s: &str, radix: u32) -> bool {
    if s.is_empty() || s.starts_with('_') || s.ends_with('_') {
        return false;
    }
    let mut prev_underscore = false;
    for c in s.chars() {
        if c == '_' {
            if prev_underscore {
                return false;
            }
            prev_underscore = true;
        } else if c.to_digit(radix).is_some() {
            prev_underscore = false;
        } else {
            return false;
        }
    }
    true
}

fn has_leading_zero(unsigned: &str) -> bool {
    let digits: String = unsigned.chars().filter(|c| *c != '_').collect();
    digits.len() > 1 && digits.starts_with('0')
}

/// If underscores group the digits regularly from the right, the
/// group size; otherwise 0.
fn detect_spacer(digits: &str) -> usize {
    if !digits.contains('_') {
        return 0;
    }
    let groups: Vec<&str> = digits.split('_').collect();
    let last = groups[groups.len() - 1].len();
    if last == 0 {
        return 0;
    }
    if groups[1..].iter().all(|g| g.len() == last) && groups[0].len() <= last {
        last
    } else {
        0
    }
}

/// Validate a decimal float token (sign already stripped):
/// `int [. frac] [e [+-] exp]`, with at least one of frac/exp,
/// digits on both sides of the point, no leading zeros.
fn valid_float_token(unsigned: &str) -> bool {
    let (mantissa, exponent) = match unsigned.find(['e', 'E']) {
        Some(i) => (&unsigned[..i], Some(&unsigned[i + 1..])),
        None => (unsigned, None),
    };
    if let Some(exp) = exponent {
        let exp_digits = exp
            .strip_prefix('+')
            .or_else(|| exp.strip_prefix('-'))
            .unwrap_or(exp);
        if !valid_digit_groups(exp_digits, 10) {
            return false;
        }
    }
    let (int_part, frac_part) = match mantissa.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (mantissa, None),
    };
    if exponent.is_none() && frac_part.is_none() {
        return false;
    }
    if !valid_digit_groups(int_part, 10) || has_leading_zero(int_part) {
        return false;
    }
    if let Some(frac) = frac_part {
        if !valid_digit_groups(frac, 10) {
            return false;
        }
    }
    true
}

/// Parse the digits of a C++-style hex float after `0x`:
/// `hexdigits [. hexdigits] p [+-] decimal`.
fn parse_hex_float(digits: &str) -> Option<f64> {
    let (mantissa, exponent) = digits.split_once(['p', 'P'])?;
    let exponent: i32 = exponent
        .chars()
        .filter(|c| *c != '_')
        .collect::<String>()
        .parse()
        .ok()?;
    let (int_part, frac_part) = match mantissa.split_once('.') {
        Some((i, f)) => (i, f),
        None => (mantissa, ""),
    };
    if int_part.is_empty() && frac_part.is_empty() {
        return None;
    }
    let mut value = 0.0f64;
    for c in int_part.chars().filter(|c| *c != '_') {
        value = value * 16.0 + c.to_digit(16)? as f64;
    }
    let mut scale = 1.0 / 16.0;
    for c in frac_part.chars().filter(|c| *c != '_') {
        value += c.to_digit(16)? as f64 * scale;
        scale /= 16.0;
    }
    Some(value * 2f64.powi(exponent))
}

// ============================================================================
// Serializer
// ============================================================================

/// Serialize a value as TOML text (`toml::format` upstream). A table
/// becomes a document (key/value lines, then `[table]` and
/// `[[array.of.tables]]` sections); any other value becomes its
/// inline representation. Format info and comments are honoured.
pub fn format(value: &Value) -> String {
    format_with_spec(value, &Spec::default_version())
}

/// [`format`] with an explicit spec (controls whether number
/// suffixes and hex floats are emitted).
pub fn format_with_spec(value: &Value, spec: &Spec) -> String {
    let mut out = String::new();
    match &value.data {
        ValueData::Table { values, .. } => {
            write_comments(&mut out, &value.comments, "");
            write_table_body(&mut out, values, &[], spec);
        }
        _ => {
            out.push_str(&format_value(value, spec));
            out.push('\n');
        }
    }
    out
}

fn write_comments(out: &mut String, comments: &[String], indent: &str) {
    for comment in comments {
        out.push_str(indent);
        out.push('#');
        out.push_str(comment);
        out.push('\n');
    }
}

fn is_section(value: &Value) -> bool {
    match &value.data {
        ValueData::Table { format, .. } => matches!(
            format.fmt,
            TableFormat::Multiline | TableFormat::Implicit | TableFormat::MultilineOneline
        ),
        ValueData::Array { format, .. } => format.fmt == ArrayFormat::ArrayOfTables,
        _ => false,
    }
}

/// Write the body of a table at `path`: plain entries first (in
/// insertion order), then sub-table / array-of-tables sections.
fn write_table_body(
    out: &mut String,
    table: &Table,
    path: &[String],
    spec: &Spec,
) {
    for (key, value) in table.iter() {
        if is_section(value) {
            continue;
        }
        write_comments(out, &value.comments, "");
        match &value.data {
            // Dotted tables flatten into dotted key/value lines.
            ValueData::Table { format, .. } if format.fmt == TableFormat::Dotted => {
                write_dotted(out, &[key.clone()], value, spec);
            }
            _ => {
                out.push_str(&format_key(key));
                out.push_str(" = ");
                out.push_str(&format_value(value, spec));
                out.push('\n');
            }
        }
    }
    for (key, value) in table.iter() {
        if !is_section(value) {
            continue;
        }
        let mut child_path = path.to_vec();
        child_path.push(key.clone());
        match &value.data {
            ValueData::Table { values, format } => {
                write_comments(out, &value.comments, "");
                if format.fmt != TableFormat::Implicit {
                    out.push_str(&format!("[{}]\n", format_key_path(&child_path)));
                }
                write_table_body(out, values, &child_path, spec);
            }
            ValueData::Array { values, .. } => {
                for element in values {
                    write_comments(out, &element.comments, "");
                    out.push_str(&format!("[[{}]]\n", format_key_path(&child_path)));
                    if let ValueData::Table { values: inner, .. } = &element.data {
                        write_table_body(out, inner, &child_path, spec);
                    }
                }
            }
            _ => unreachable!(),
        }
    }
}

fn write_dotted(out: &mut String, prefix: &[String], table_value: &Value, spec: &Spec) {
    if let ValueData::Table { values, .. } = &table_value.data {
        if values.is_empty() {
            out.push_str(&format_key_path(prefix));
            out.push_str(" = {}\n");
            return;
        }
        for (key, value) in values.iter() {
            let mut path = prefix.to_vec();
            path.push(key.clone());
            match &value.data {
                ValueData::Table { format, .. } if format.fmt == TableFormat::Dotted => {
                    write_dotted(out, &path, value, spec);
                }
                _ => {
                    write_comments(out, &value.comments, "");
                    out.push_str(&format_key_path(&path));
                    out.push_str(" = ");
                    out.push_str(&format_value(value, spec));
                    out.push('\n');
                }
            }
        }
    }
}

/// A key as written in a document: bare when possible, otherwise a
/// basic quoted string.
pub fn format_key(key: &str) -> String {
    if !key.is_empty()
        && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        key.to_string()
    } else {
        escape_basic_string(key)
    }
}

fn format_key_path(path: &[String]) -> String {
    path.iter().map(|k| format_key(k)).collect::<Vec<_>>().join(".")
}

/// Serialize one value inline (the right-hand side of `key = ...`).
pub fn format_value(value: &Value, spec: &Spec) -> String {
    match &value.data {
        ValueData::Empty => {
            if spec.ext_null_value {
                "null".to_string()
            } else {
                String::new()
            }
        }
        ValueData::Boolean { value, .. } => value.to_string(),
        ValueData::Integer { value, format } => format_integer(*value, format, spec),
        ValueData::Floating { value, format } => format_floating(*value, format, spec),
        ValueData::String { value, format } => format_string(value, format),
        ValueData::OffsetDatetime { value, format } => {
            format!(
                "{}{}{}{}",
                value.date,
                format.delimiter.as_char(),
                value.time.format_with(format.has_seconds, format.subsecond_precision),
                value.offset
            )
        }
        ValueData::LocalDatetime { value, format } => {
            format!(
                "{}{}{}",
                value.date,
                format.delimiter.as_char(),
                value.time.format_with(format.has_seconds, format.subsecond_precision)
            )
        }
        ValueData::LocalDate { value, .. } => value.to_string(),
        ValueData::LocalTime { value, format } => {
            value.format_with(format.has_seconds, format.subsecond_precision)
        }
        ValueData::Array { values, format } => format_array(values, format, spec),
        ValueData::Table { values, format } => format_inline_table(values, format, spec),
    }
}

fn format_array(values: &[Value], format: &ArrayFormatInfo, spec: &Spec) -> String {
    let multiline = match format.fmt {
        ArrayFormat::Multiline => true,
        ArrayFormat::Oneline | ArrayFormat::ArrayOfTables => false,
        // Default: one line, unless elements are tables/arrays that
        // would be unreadable inline... upstream keeps the default
        // on one line; multiline is opt-in via format info.
        ArrayFormat::DefaultFormat => false,
    };
    if values.is_empty() {
        return "[]".to_string();
    }
    if !multiline {
        let items: Vec<String> = values.iter().map(|v| format_value(v, spec)).collect();
        return format!("[{}]", items.join(", "));
    }
    let body_indent = format.indent_type.repeat(format.body_indent);
    let closing_indent = format.indent_type.repeat(format.closing_indent);
    let mut out = String::from("[\n");
    for value in values {
        write_comments(&mut out, &value.comments, &body_indent);
        out.push_str(&body_indent);
        out.push_str(&format_value(value, spec));
        out.push_str(",\n");
    }
    out.push_str(&closing_indent);
    out.push(']');
    out
}

fn format_inline_table(table: &Table, format: &TableFormatInfo, spec: &Spec) -> String {
    if table.is_empty() {
        return "{}".to_string();
    }
    if format.fmt == TableFormat::MultilineOneline {
        let body_indent = format.indent_type.repeat(format.body_indent.max(4));
        let closing_indent = format.indent_type.repeat(format.closing_indent);
        let mut out = String::from("{\n");
        let entries: Vec<String> = table
            .iter()
            .map(|(k, v)| {
                format!("{}{} = {}", body_indent, format_key(k), format_value(v, spec))
            })
            .collect();
        out.push_str(&entries.join(",\n"));
        out.push('\n');
        out.push_str(&closing_indent);
        out.push('}');
        return out;
    }
    let entries: Vec<String> = table
        .iter()
        .map(|(k, v)| format!("{} = {}", format_key(k), format_value(v, spec)))
        .collect();
    format!("{{{}}}", entries.join(", "))
}

fn insert_spacers(digits: &str, spacer: usize) -> String {
    if spacer == 0 || digits.len() <= spacer {
        return digits.to_string();
    }
    let mut out = String::new();
    let first = digits.len() % spacer;
    if first > 0 {
        out.push_str(&digits[..first]);
    }
    let mut i = first;
    while i < digits.len() {
        if !out.is_empty() {
            out.push('_');
        }
        out.push_str(&digits[i..i + spacer]);
        i += spacer;
    }
    out
}

fn format_integer(value: i64, format: &IntegerFormatInfo, spec: &Spec) -> String {
    let suffix = if spec.ext_num_suffix && !format.suffix.is_empty() {
        format!("_{}", format.suffix)
    } else {
        String::new()
    };
    let (prefix, mut digits) = match format.fmt {
        IntegerFormat::Dec => {
            let digits = value.unsigned_abs().to_string();
            (if value < 0 { "-" } else { "" }, digits)
        }
        IntegerFormat::Hex => {
            let digits = if format.uppercase {
                format!("{:X}", value.unsigned_abs())
            } else {
                format!("{:x}", value.unsigned_abs())
            };
            (if value < 0 { "-0x" } else { "0x" }, digits)
        }
        IntegerFormat::Oct => (
            if value < 0 { "-0o" } else { "0o" },
            format!("{:o}", value.unsigned_abs()),
        ),
        IntegerFormat::Bin => (
            if value < 0 { "-0b" } else { "0b" },
            format!("{:b}", value.unsigned_abs()),
        ),
    };
    if digits.len() < format.width {
        digits = format!("{}{}", "0".repeat(format.width - digits.len()), digits);
    }
    let digits = insert_spacers(&digits, format.spacer);
    format!("{prefix}{digits}{suffix}")
}

fn format_floating(value: f64, format: &FloatingFormatInfo, spec: &Spec) -> String {
    let suffix = if spec.ext_num_suffix && !format.suffix.is_empty() {
        format!("_{}", format.suffix)
    } else {
        String::new()
    };
    if value.is_nan() {
        let sign = if value.is_sign_negative() { "-" } else { "" };
        return format!("{sign}nan{suffix}");
    }
    if value.is_infinite() {
        let sign = if value < 0.0 { "-" } else { "" };
        return format!("{sign}inf{suffix}");
    }
    let body = match format.fmt {
        FloatingFormat::Hex if spec.ext_hex_float => format_hex_float(value),
        FloatingFormat::Fixed => {
            let prec = if format.prec == 0 { 6 } else { format.prec };
            format!("{:.*}", prec, value)
        }
        FloatingFormat::Scientific => {
            let prec = format.prec;
            let raw = format!("{:.*e}", prec, value);
            normalize_exponent(&raw)
        }
        _ => {
            if format.prec > 0 {
                // Precision = digits after the decimal point,
                // trailing zeros trimmed but one kept.
                let raw = format!("{:.*}", format.prec, value);
                trim_float_zeros(&raw)
            } else {
                let raw = format!("{value}");
                if raw.contains('.') || raw.contains('e') || raw.contains("inf") {
                    normalize_exponent(&raw)
                } else {
                    format!("{raw}.0")
                }
            }
        }
    };
    format!("{body}{suffix}")
}

/// `1e6` -> `1e+06`, `1.5e-7` -> `1.5e-07`; a mantissa without a
/// point gains `.0` so the result stays a float.
fn normalize_exponent(raw: &str) -> String {
    match raw.split_once('e') {
        Some((mantissa, exp)) => {
            let mantissa = if mantissa.contains('.') {
                mantissa.to_string()
            } else {
                format!("{mantissa}.0")
            };
            let exp: i32 = exp.parse().unwrap_or(0);
            format!("{mantissa}e{exp:+03}")
        }
        None => raw.to_string(),
    }
}

fn trim_float_zeros(raw: &str) -> String {
    if !raw.contains('.') {
        return format!("{raw}.0");
    }
    let trimmed = raw.trim_end_matches('0');
    if trimmed.ends_with('.') {
        format!("{trimmed}0")
    } else {
        trimmed.to_string()
    }
}

/// C++-style hex float: `0x1.8p+3` (extension).
fn format_hex_float(value: f64) -> String {
    if value == 0.0 {
        return if value.is_sign_negative() {
            "-0x0p+0".to_string()
        } else {
            "0x0p+0".to_string()
        };
    }
    let sign = if value < 0.0 { "-" } else { "" };
    let bits = value.abs().to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32 - 1023;
    let fraction = bits & ((1u64 << 52) - 1);
    if fraction == 0 {
        return format!("{sign}0x1p{exponent:+}");
    }
    // 13 hex digits of fraction, trailing zeros trimmed.
    let frac_hex = format!("{fraction:013x}");
    let frac_hex = frac_hex.trim_end_matches('0');
    format!("{sign}0x1.{frac_hex}p{exponent:+}")
}

fn escape_basic_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\u{000c}' => out.push_str("\\f"),
            '\r' => out.push_str("\\r"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                out.push_str(&format!("\\u{:04X}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn format_string(text: &str, format: &StringFormatInfo) -> String {
    match format.fmt {
        StringFormat::Basic => escape_basic_string(text),
        StringFormat::Literal => {
            if text.contains('\'')
                || text.chars().any(|c| ((c as u32) < 0x20 && c != '\t') || c as u32 == 0x7f)
            {
                escape_basic_string(text)
            } else {
                format!("'{text}'")
            }
        }
        StringFormat::MultilineLiteral => {
            if text.contains("'''")
                || text.chars().any(|c| {
                    ((c as u32) < 0x20 && c != '\t' && c != '\n') || c as u32 == 0x7f
                })
            {
                escape_basic_string(text)
            } else {
                let newline = if format.start_with_newline { "\n" } else { "" };
                format!("'''{newline}{text}'''")
            }
        }
        StringFormat::MultilineBasic => {
            let newline = if format.start_with_newline { "\n" } else { "" };
            let mut out = format!("\"\"\"{newline}");
            for c in text.chars() {
                match c {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\u{0008}' => out.push_str("\\b"),
                    '\t' => out.push('\t'),
                    '\n' => out.push('\n'),
                    '\u{000c}' => out.push_str("\\f"),
                    '\r' => out.push_str("\\r"),
                    c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                        out.push_str(&format!("\\u{:04X}", c as u32));
                    }
                    c => out.push(c),
                }
            }
            out.push_str("\"\"\"");
            out
        }
    }
}

// ============================================================================
// Public parse entry points
// ============================================================================

/// Parse a TOML document from a string (`toml::try_parse_str`).
pub fn try_parse_str(content: &str, spec: Spec) -> Result<Value, SyntaxError> {
    Parser::new(content, spec, "unknown file").parse_document()
}

/// Parse a TOML document from a string with a source name used in
/// error messages.
pub fn try_parse_str_named(
    content: &str,
    spec: Spec,
    source_name: &str,
) -> Result<Value, SyntaxError> {
    Parser::new(content, spec, source_name).parse_document()
}

/// Parse a TOML document from a string with the default spec
/// (`toml::parse_str`); errors are returned, not thrown.
pub fn parse_str(content: &str) -> Result<Value, SyntaxError> {
    try_parse_str(content, Spec::default_version())
}

/// Parse a TOML file by path (`toml::try_parse` on a filename).
pub fn try_parse_file(path: &std::path::Path, spec: Spec) -> Result<Value, SyntaxError> {
    let name = path.display().to_string();
    let content = std::fs::read_to_string(path).map_err(|e| {
        SyntaxError::new(ErrorInfo::new(
            "toml::parse_file: failed to open file",
            format!("{name}: {e}"),
        ))
    })?;
    Parser::new(&content, spec, &name).parse_document()
}

/// Parse a TOML file by path with the default spec.
pub fn parse_file(path: &std::path::Path) -> Result<Value, SyntaxError> {
    try_parse_file(path, Spec::default_version())
}

/// Parse TOML from any reader (`toml::try_parse` on a stream).
pub fn try_parse_reader<R: std::io::Read>(
    mut reader: R,
    source_name: &str,
    spec: Spec,
) -> Result<Value, SyntaxError> {
    let mut content = String::new();
    reader.read_to_string(&mut content).map_err(|e| {
        SyntaxError::new(ErrorInfo::new(
            "toml::parse: failed to read input",
            format!("{source_name}: {e}"),
        ))
    })?;
    Parser::new(&content, spec, source_name).parse_document()
}

/// Parse a bare TOML value or document the way the upstream
/// `""_toml` literal does: a table/array-of-tables header or
/// key/value document if it looks like one, otherwise a single
/// value (so `[1, 2, 3]` is an array, `[table]` is a table).
pub fn parse_literal(content: &str) -> Result<Value, SyntaxError> {
    let spec = Spec::default_version();
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return Ok(Value::empty());
    }
    // A document parse succeeds for headers and key/value pairs; a
    // bare value fails it (no '=' / header), so fall back to
    // parsing a single value and requiring full consumption.
    match try_parse_str(content, spec) {
        Ok(doc) => {
            if doc.as_table().map(|t| t.is_empty()).unwrap_or(false)
                && !trimmed.starts_with('[')
            {
                // Only comments/blank lines: the empty value.
                Ok(Value::empty().with_comments(doc.comments.clone()))
            } else {
                Ok(doc)
            }
        }
        Err(doc_err) => {
            let mut parser = Parser::new(content, spec, "literal");
            parser.skip_ws();
            while parser.consume_newline() {
                parser.skip_ws();
            }
            match parser.parse_value() {
                Ok(value) => {
                    let _ = parser.end_of_line();
                    parser.skip_ws();
                    if parser.eof() {
                        Ok(value)
                    } else {
                        Err(doc_err)
                    }
                }
                Err(_) => Err(doc_err),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_ok(text: &str) -> Value {
        parse_str(text).unwrap_or_else(|e| panic!("parse failed: {e}\ninput:\n{text}"))
    }

    #[test]
    fn spec_versions_and_flags() {
        let v100 = Spec::default_version();
        assert_eq!(v100.version, SemanticVersion::new(1, 0, 0));
        assert!(!v100.v1_1_0_allow_newlines_in_inline_tables);
        assert!(!v100.ext_null_value);
        let v110 = Spec::v(1, 1, 0);
        assert!(v110.v1_1_0_allow_newlines_in_inline_tables);
        assert!(v110.v1_1_0_add_escape_sequence_e);
        assert!(v110.v1_1_0_make_seconds_optional);
        assert!(v100 < v110);
        assert_eq!(SemanticVersion::new(4, 4, 0).to_string(), "4.4.0");
        assert!(license_notice().contains("Toru Niina"));
    }

    #[test]
    fn ordered_map_keeps_insertion_order() {
        let mut map: OrderedMap<String, i64> = OrderedMap::new();
        map.push_back("b".into(), 2);
        map.push_back("a".into(), 1);
        assert_eq!(map.insert("b".into(), 20), Some(2));
        assert_eq!(map.try_insert("a".into(), 9), Err(9));
        assert_eq!(map.keys().cloned().collect::<Vec<_>>(), vec!["b", "a"]);
        assert_eq!(map.remove(&"b".to_string()), Some(20));
        assert_eq!(map.len(), 1);
    }

    #[test]
    fn parse_scalars() {
        let doc = parse_ok(
            "title = \"TOML Example\"\n\
             count = 42\n\
             neg = -17\n\
             big = 1_000_000\n\
             hex = 0xDEADBEEF\n\
             oct = 0o755\n\
             bin = 0b1010\n\
             pi = 3.1415\n\
             exp = 1e6\n\
             exp2 = -2.5E-3\n\
             yes = true\n\
             no = false\n\
             lit = 'C:\\path\\file'\n",
        );
        assert_eq!(doc.at("title").unwrap().as_string().unwrap(), "TOML Example");
        assert_eq!(doc.at("count").unwrap().as_integer().unwrap(), 42);
        assert_eq!(doc.at("neg").unwrap().as_integer().unwrap(), -17);
        assert_eq!(doc.at("big").unwrap().as_integer().unwrap(), 1_000_000);
        assert_eq!(doc.at("hex").unwrap().as_integer().unwrap(), 0xDEAD_BEEF);
        assert_eq!(doc.at("oct").unwrap().as_integer().unwrap(), 0o755);
        assert_eq!(doc.at("bin").unwrap().as_integer().unwrap(), 0b1010);
        assert_eq!(doc.at("pi").unwrap().as_floating().unwrap(), 3.1415);
        assert_eq!(doc.at("exp").unwrap().as_floating().unwrap(), 1e6);
        assert_eq!(doc.at("exp2").unwrap().as_floating().unwrap(), -2.5e-3);
        assert!(doc.at("yes").unwrap().as_boolean().unwrap());
        assert!(!doc.at("no").unwrap().as_boolean().unwrap());
        assert_eq!(doc.at("lit").unwrap().as_string().unwrap(), "C:\\path\\file");
        assert_eq!(doc.at("count").unwrap().type_of(), ValueT::Integer);
    }

    #[test]
    fn parse_special_floats() {
        let doc = parse_ok("a = inf\nb = +inf\nc = -inf\nd = nan\ne = -nan\n");
        assert_eq!(doc.at("a").unwrap().as_floating().unwrap(), f64::INFINITY);
        assert_eq!(doc.at("c").unwrap().as_floating().unwrap(), f64::NEG_INFINITY);
        assert!(doc.at("d").unwrap().as_floating().unwrap().is_nan());
        assert!(doc.at("e").unwrap().as_floating().unwrap().is_sign_negative());
    }

    #[test]
    fn parse_strings_and_escapes() {
        let doc = parse_ok(
            "esc = \"tab\\tnl\\nquote\\\" uni\\u00e9 \\U0001F600\"\n\
             ml = \"\"\"\nline one\nline two\"\"\"\n\
             ml2 = \"\"\"abc \\\n   def\"\"\"\n\
             mll = '''raw \\n text'''\n\
             quoted = \"\"\"she said \"hi\"\"\"\"\n",
        );
        assert_eq!(
            doc.at("esc").unwrap().as_string().unwrap(),
            "tab\tnl\nquote\" uni\u{e9} \u{1F600}"
        );
        assert_eq!(doc.at("ml").unwrap().as_string().unwrap(), "line one\nline two");
        assert_eq!(doc.at("ml2").unwrap().as_string().unwrap(), "abc def");
        assert_eq!(doc.at("mll").unwrap().as_string().unwrap(), "raw \\n text");
        assert_eq!(doc.at("quoted").unwrap().as_string().unwrap(), "she said \"hi\"");
    }

    #[test]
    fn parse_datetimes() {
        let doc = parse_ok(
            "odt = 1979-05-27T07:32:00Z\n\
             odt2 = 1979-05-27 00:32:00.999999-07:00\n\
             ldt = 1979-05-27T07:32:00\n\
             ld = 1979-05-27\n\
             lt = 07:32:00.5\n",
        );
        let odt = doc.at("odt").unwrap().as_offset_datetime().unwrap();
        assert_eq!(odt.date, LocalDate::new(1979, Month::May, 27));
        assert_eq!(odt.offset, TimeOffset::new(0, 0));
        let odt2 = doc.at("odt2").unwrap().as_offset_datetime().unwrap();
        assert_eq!(odt2.offset, TimeOffset::new(-7, 0));
        assert_eq!(odt2.time.millisecond, 999);
        assert_eq!(odt2.time.microsecond, 999);
        assert!(doc.at("ldt").unwrap().is_local_datetime());
        assert_eq!(
            doc.at("ld").unwrap().as_local_date().unwrap(),
            LocalDate::new(1979, Month::May, 27)
        );
        let lt = doc.at("lt").unwrap().as_local_time().unwrap();
        assert_eq!((lt.hour, lt.minute, lt.millisecond), (7, 32, 500));
        // Same instant at another offset.
        let shifted = odt.to_offset(TimeOffset::new(2, 0));
        assert_eq!(shifted.time.hour, 9);
        assert_eq!(shifted.unix_timestamp(), odt.unix_timestamp());
    }

    #[test]
    fn datetime_epoch_roundtrip() {
        let epoch = LocalDate::new(1970, Month::Jan, 1);
        assert_eq!(epoch.days_since_epoch(), 0);
        assert_eq!(LocalDate::from_days_since_epoch(0), epoch);
        let leap = LocalDate::new(2000, Month::Feb, 29);
        assert!(leap.is_valid());
        assert_eq!(LocalDate::from_days_since_epoch(leap.days_since_epoch()), leap);
        assert!(!LocalDate::new(1900, Month::Feb, 29).is_valid());
        assert_eq!(LocalTime::new(7, 32, 0).to_string(), "07:32:00");
        assert_eq!(TimeOffset::new(-8, -30).to_string(), "-08:30");
    }

    #[test]
    fn parse_tables_dotted_and_quoted_keys() {
        let doc = parse_ok(
            "\"quoted key\" = 1\n\
             'literal key' = 2\n\
             [owner]\n\
             name = \"Tom\"\n\
             [owner.address]\n\
             city = \"Nara\"\n\
             [point]\n\
             x.y.z = 3\n\
             x.w = 4\n",
        );
        assert_eq!(doc.at("quoted key").unwrap().as_integer().unwrap(), 1);
        assert_eq!(doc.at("literal key").unwrap().as_integer().unwrap(), 2);
        assert_eq!(
            find(&doc, &["owner", "address", "city"]).unwrap().as_string().unwrap(),
            "Nara"
        );
        assert_eq!(find(&doc, &["point", "x", "y", "z"]).unwrap().as_integer().unwrap(), 3);
        assert_eq!(find(&doc, &["point", "x", "w"]).unwrap().as_integer().unwrap(), 4);
        assert!(find(&doc, &["missing"]).is_err());
        let fallback = Value::integer(9);
        assert_eq!(find_or(&doc, &["missing"], &fallback), &fallback);
    }

    #[test]
    fn implicit_table_can_be_defined_later() {
        let doc = parse_ok("[x.y.z]\na = 1\n[x]\nb = 2\n");
        assert_eq!(find(&doc, &["x", "b"]).unwrap().as_integer().unwrap(), 2);
        assert_eq!(find(&doc, &["x", "y", "z", "a"]).unwrap().as_integer().unwrap(), 1);
    }

    #[test]
    fn parse_arrays_and_inline_tables() {
        let doc = parse_ok(
            "ints = [1, 2, 3]\n\
             nested = [[1, 2], [\"a\", \"b\"]]\n\
             multi = [\n  1,\n  2, # two\n]\n\
             point = {x = 1, y = 2}\n\
             deep = {a.b = 1, a.c = 2}\n\
             empty_arr = []\n\
             empty_tab = {}\n",
        );
        assert_eq!(doc.at("ints").unwrap().as_array().unwrap().len(), 3);
        assert_eq!(
            doc.at("nested").unwrap().as_array().unwrap()[1].as_array().unwrap()[0]
                .as_string()
                .unwrap(),
            "a"
        );
        assert_eq!(doc.at("multi").unwrap().as_array().unwrap().len(), 2);
        assert_eq!(find(&doc, &["point", "y"]).unwrap().as_integer().unwrap(), 2);
        assert_eq!(find(&doc, &["deep", "a", "c"]).unwrap().as_integer().unwrap(), 2);
        assert!(doc.at("empty_arr").unwrap().as_array().unwrap().is_empty());
        assert!(doc.at("empty_tab").unwrap().as_table().unwrap().is_empty());
    }

    #[test]
    fn parse_array_of_tables() {
        let doc = parse_ok(
            "[[products]]\nname = \"Hammer\"\n\
             [[products]]\nname = \"Nail\"\nsku = 738594937\n\
             [[fruits]]\nname = \"apple\"\n[fruits.physical]\ncolor = \"red\"\n\
             [[fruits]]\nname = \"banana\"\n[fruits.physical]\ncolor = \"yellow\"\n",
        );
        let products = doc.at("products").unwrap().as_array().unwrap();
        assert_eq!(products.len(), 2);
        assert_eq!(products[1].at("name").unwrap().as_string().unwrap(), "Nail");
        let fruits = doc.at("fruits").unwrap().as_array().unwrap();
        assert_eq!(
            find(&fruits[0], &["physical", "color"]).unwrap().as_string().unwrap(),
            "red"
        );
        assert_eq!(
            find(&fruits[1], &["physical", "color"]).unwrap().as_string().unwrap(),
            "yellow"
        );
    }

    #[test]
    fn comments_are_preserved() {
        let doc = parse_ok("# leading comment\nkey = 1 # trailing\n\n[table] # about table\nx = 2\n");
        assert_eq!(
            doc.at("key").unwrap().comments,
            vec![" leading comment".to_string(), " trailing".to_string()]
        );
        assert_eq!(doc.at("table").unwrap().comments, vec![" about table".to_string()]);
        let text = format(&doc);
        assert!(text.contains("# leading comment"));
        assert!(text.contains("[table]"));
    }

    #[test]
    fn roundtrip_document() {
        let text = "title = \"Example\"\ncount = 42\nratio = 1.5\ntags = [\"a\", \"b\"]\n\
                    [owner]\nname = \"Tom\"\ndob = 1979-05-27T07:32:00Z\n\
                    [[items]]\nname = \"one\"\n[[items]]\nname = \"two\"\n";
        let doc = parse_ok(text);
        let rendered = format(&doc);
        let reparsed = parse_ok(&rendered);
        assert_eq!(doc, reparsed, "rendered:\n{rendered}");
    }

    #[test]
    fn serializer_format_info() {
        let mut hex = Value::integer(255);
        if let ValueData::Integer { format, .. } = &mut hex.data {
            format.fmt = IntegerFormat::Hex;
            format.width = 4;
        }
        assert_eq!(format_value(&hex, &Spec::default_version()), "0x00FF");
        let mut grouped = Value::integer(1_000_000);
        if let ValueData::Integer { format, .. } = &mut grouped.data {
            format.spacer = 3;
        }
        assert_eq!(format_value(&grouped, &Spec::default_version()), "1_000_000");
        assert_eq!(format_value(&Value::floating(1.0), &Spec::default_version()), "1.0");
        assert_eq!(format_value(&Value::floating(f64::INFINITY), &Spec::default_version()), "inf");
        let mut sci = Value::floating(12345.678);
        if let ValueData::Floating { format, .. } = &mut sci.data {
            format.fmt = FloatingFormat::Scientific;
            format.prec = 2;
        }
        assert_eq!(format_value(&sci, &Spec::default_version()), "1.23e+04");
        let mut lit = Value::string("a\\b");
        if let ValueData::String { format, .. } = &mut lit.data {
            format.fmt = StringFormat::Literal;
        }
        assert_eq!(format_value(&lit, &Spec::default_version()), "'a\\b'");
        // Parsed radix / grouping survive a round trip.
        let doc = parse_ok("h = 0xFF\ng = 1_000_000\n");
        let rendered = format(&doc);
        assert!(rendered.contains("0xFF"), "{rendered}");
        assert!(rendered.contains("1_000_000"), "{rendered}");
    }

    #[test]
    fn duplicate_and_redefinition_errors() {
        assert!(parse_str("a = 1\na = 2\n").is_err());
        assert!(parse_str("[t]\na = 1\n[t]\nb = 2\n").is_err());
        assert!(parse_str("a = {b = 1}\na.c = 2\n").is_err());
        assert!(parse_str("a.b = 1\n[a]\nc = 2\n").is_err());
        assert!(parse_str("a = [1]\n[[a]]\nb = 2\n").is_err());
        assert!(parse_str("a = 1\n[a]\nb = 2\n").is_err());
        assert!(parse_str("[t]\na = 1\na.b = 2\n").is_err());
    }

    #[test]
    fn invalid_input_errors() {
        for bad in [
            "a = \n",
            "a = 01\n",
            "a = 1__2\n",
            "a = _1\n",
            "a = 1.\n",
            "a = .5\n",
            "a = 1979-13-01\n",
            "a = 1979-02-30\n",
            "a = 25:00:00\n",
            "a = \"unterminated\n",
            "a = [1 2]\n",
            "a = {b = 1,}\n",
            "a = {b = 1\n}\n",
            "bare\n",
            "[table\na = 1\n",
            "a = tru\n",
            "a = 0x\n",
            "a = 9223372036854775808\n",
        ] {
            assert!(parse_str(bad).is_err(), "should reject: {bad:?}");
        }
    }

    #[test]
    fn error_report_has_location_and_caret() {
        let err = parse_str("ok = 1\nbad = 01\n").unwrap_err();
        let rendered = err.to_string();
        assert!(rendered.contains(":2:"), "{rendered}");
        assert!(rendered.contains("bad = 01"), "{rendered}");
        assert!(rendered.contains('^'), "{rendered}");
        assert_eq!(err.errors[0].line_column().map(|(l, _)| l), Some(2));
    }

    #[test]
    fn spec_1_1_features() {
        let spec = Spec::v(1, 1, 0);
        let doc = try_parse_str("a = {b = 1,\n c = 2,}\nt = 07:32\ns = \"\\e\\x41\"\n", spec)
            .unwrap();
        assert_eq!(find(&doc, &["a", "c"]).unwrap().as_integer().unwrap(), 2);
        assert_eq!(doc.at("t").unwrap().as_local_time().unwrap().hour, 7);
        assert_eq!(doc.at("s").unwrap().as_string().unwrap(), "\u{1b}A");
        // The same input is invalid under TOML 1.0.0.
        assert!(parse_str("t = 07:32\n").is_err());
    }

    #[test]
    fn extensions() {
        let spec = Spec::default_version().with_all_extensions();
        let doc = try_parse_str(
            "a = null\nb = 42_i32\nc = 1.5_f64\nd = 0x1.8p3\n",
            spec,
        )
        .unwrap();
        assert!(doc.at("a").unwrap().is_empty());
        assert_eq!(doc.at("b").unwrap().as_integer().unwrap(), 42);
        assert_eq!(doc.at("c").unwrap().as_floating().unwrap(), 1.5);
        assert_eq!(doc.at("d").unwrap().as_floating().unwrap(), 12.0);
        let rendered = format_with_spec(&doc, &spec);
        assert!(rendered.contains("42_i32"), "{rendered}");
        assert!(rendered.contains("null"), "{rendered}");
        // Without the extensions these are errors.
        assert!(parse_str("a = null\n").is_err());
        assert!(parse_str("b = 42_i32\n").is_err());
    }

    #[test]
    fn into_from_conversions() {
        let value: Value = vec![1i64, 2, 3].into_toml();
        assert_eq!(Vec::<i64>::from_toml(&value).unwrap(), vec![1, 2, 3]);
        assert_eq!(Option::<i64>::from_toml(&Value::empty()).unwrap(), None);
        assert_eq!(String::from_toml(&Value::string("x")).unwrap(), "x");
        assert!(i64::from_toml(&Value::string("x")).is_err());
        let mut map: OrderedMap<String, i64> = OrderedMap::new();
        map.push_back("a".into(), 1);
        let table = map.into_toml();
        assert_eq!(table.at("a").unwrap().as_integer().unwrap(), 1);
    }

    #[test]
    fn literal_entry_point() {
        assert_eq!(parse_literal("[1, 2, 3]").unwrap().as_array().unwrap().len(), 3);
        assert!(parse_literal("[table]").unwrap().at("table").unwrap().is_table());
        assert_eq!(parse_literal("42").unwrap().as_integer().unwrap(), 42);
        assert!(parse_literal("").unwrap().is_empty());
        let doc = parse_literal("a = 1\n").unwrap();
        assert_eq!(doc.at("a").unwrap().as_integer().unwrap(), 1);
    }

    #[test]
    fn value_access_errors() {
        let doc = parse_ok("a = 1\n");
        let err = doc.at("a").unwrap().as_string().unwrap_err();
        assert_eq!(err.expected, Some(ValueT::String));
        assert_eq!(err.actual, Some(ValueT::Integer));
        assert!(doc.at("missing").is_err());
        assert_eq!(doc.contains("a").unwrap(), true);
        assert_eq!(doc.len().unwrap(), 1);
    }
}
