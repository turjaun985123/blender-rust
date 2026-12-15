//! Rust port of upstream Blender file `intern/cycles/test/util_time_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_time_test.cpp";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";

//! Human-readable time conversion (util/time.cpp).
pub fn time_human_readable_from_seconds(seconds: f64) -> String {
    let h = (seconds as i64) / 3600;
    let m = ((seconds as i64) / 60) % 60;
    let s = (seconds as i64) % 60;
    let r = ((seconds * 100.0) as i64) % 100;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}.{r:02}")
    } else {
        format!("{m:02}:{s:02}.{r:02}")
    }
}
fn split_keep_empty(s: &str, sep: char) -> Vec<&str> { s.split(sep).collect() }
pub fn time_human_readable_to_seconds(time_string: &str) -> f64 {
    let multipliers = [1i64, 60, 3600, 86400];
    if time_string.is_empty() { return 0.0; }
    let fraction_tokens = split_keep_empty(time_string, '.');
    if fraction_tokens.is_empty() { return 0.0; }
    let mut result = 0.0f64;
    if fraction_tokens.len() == 2 {
        result = fraction_tokens[1].parse::<f64>().unwrap_or(0.0)
            * 0.1f64.powi(fraction_tokens[1].len() as i32);
    } else if fraction_tokens.len() != 1 {
        return 0.0;
    }
    let tokens = split_keep_empty(fraction_tokens[0], ':');
    if tokens.len() > multipliers.len() { return 0.0; }
    // Tokens are most-significant first; multiplier index from the right.
    for (i, tok) in tokens.iter().enumerate() {
        let mult = multipliers[tokens.len() - 1 - i];
        result += tok.parse::<f64>().unwrap_or(0.0) * mult as f64;
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: f64, b: f64) { assert!((a - b).abs() <= 1e-8, "{a} {b}"); }
    #[test] fn empty() {
        assert_eq!(time_human_readable_to_seconds(""), 0.0);
        assert_eq!(time_human_readable_from_seconds(0.0), "00:00.00");
    }
    #[test] fn fraction() {
        near(time_human_readable_to_seconds(".1"), 0.1);
        near(time_human_readable_to_seconds(".10"), 0.1);
        assert_eq!(time_human_readable_from_seconds(0.1), "00:00.10");
    }
    #[test] fn seconds() {
        near(time_human_readable_to_seconds("2.1"), 2.1);
        near(time_human_readable_to_seconds("02.10"), 2.1);
        assert_eq!(time_human_readable_from_seconds(2.1), "00:02.10");
        near(time_human_readable_to_seconds("12.1"), 12.1);
        assert_eq!(time_human_readable_from_seconds(12.1), "00:12.10");
    }
    #[test] fn minutes_seconds() {
        near(time_human_readable_to_seconds("3:2.1"), 182.1);
        near(time_human_readable_to_seconds("03:02.10"), 182.1);
        assert_eq!(time_human_readable_from_seconds(182.1), "03:02.10");
        near(time_human_readable_to_seconds("34:12.1"), 2052.1);
        assert_eq!(time_human_readable_from_seconds(2052.1), "34:12.10");
    }
    #[test] fn hours_minutes_seconds() {
        near(time_human_readable_to_seconds("4:3:2.1"), 14582.1);
        near(time_human_readable_to_seconds("04:03:02.10"), 14582.1);
        assert_eq!(time_human_readable_from_seconds(14582.1), "04:03:02.10");
        near(time_human_readable_to_seconds("56:34:12.1"), 203652.1);
        assert_eq!(time_human_readable_from_seconds(203652.1), "56:34:12.10");
    }
}
