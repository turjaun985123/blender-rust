//! Rust equivalent of upstream Blender file `source/blender/io/common/IO_string_utils.hh`.
//! Text parsing utilities used by importers; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/IO_string_utils.hh";
pub const ORIGINAL_LINES: u32 = 118;
pub const STATUS: &str = "written-partial: pointer-pair API expressed as byte-slice offsets (see string_utils.cc)";

// Upstream these take (p, end) pointer pairs and return the new start
// pointer, a hot path in CSV/OBJ parsing. Here the same operations
// work on `&[u8]` and return the remainder slice; parsing functions
// additionally report success and the parsed value or fallback.
//
// Declarations (definitions in string_utils.cc):
// - read_next_line(buffer) -> (line, rest): line without trailing '\n'.
// - drop_whitespace(s) / drop_non_whitespace(s) -> remainder.
// - try_parse_int(s, fallback, skip_space) -> (remainder, success, value)
// - try_parse_float(s, fallback, skip_space) -> (remainder, success, value)
//   The try_ variants fail unless the whole input is consumed.
// - parse_int(s, fallback, skip_space) -> (remainder, value)
// - parse_float(s, fallback, skip_space, require_trailing_space)
// - parse_floats(s, fallback, count, require_trailing_space)
//   The parse_ variants store the fallback on failure and return the
//   remainder after whatever was (or was not) consumed.
pub trait StringUtils {
    fn read_next_line<'a>(&self, buffer: &'a [u8]) -> (&'a [u8], &'a [u8]);
    fn drop_whitespace<'a>(&self, s: &'a [u8]) -> &'a [u8];
    fn drop_non_whitespace<'a>(&self, s: &'a [u8]) -> &'a [u8];
    fn try_parse_int<'a>(&self, s: &'a [u8], fallback: i32, skip_space: bool) -> (&'a [u8], bool, i32);
    fn try_parse_float<'a>(&self, s: &'a [u8], fallback: i32, skip_space: bool) -> (&'a [u8], bool, f32);
    fn parse_int<'a>(&self, s: &'a [u8], fallback: i32, skip_space: bool) -> (&'a [u8], i32);
    fn parse_float<'a>(
        &self, s: &'a [u8], fallback: f32, skip_space: bool, require_trailing_space: bool,
    ) -> (&'a [u8], f32);
    fn parse_floats<'a>(
        &self, s: &'a [u8], fallback: f32, count: usize, require_trailing_space: bool,
    ) -> (&'a [u8], Vec<f32>);
}
