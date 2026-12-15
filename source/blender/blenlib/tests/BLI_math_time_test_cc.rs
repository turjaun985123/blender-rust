//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_math_time_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (seconds decomposition, ported from
//! `intern/math_time.cc`; null out-parameters are `None`) below the header consts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_math_time_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 41;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

pub const SECONDS_IN_MILLISECONDS: f64 = 0.001;
pub const SECONDS_IN_MINUTE: f64 = 60.0;
pub const MINUTES_IN_HOUR: f64 = 60.0;
pub const HOURS_IN_DAY: f64 = 24.0;
pub const MINUTES_IN_DAY: f64 = MINUTES_IN_HOUR * HOURS_IN_DAY;
pub const SECONDS_IN_DAY: f64 = MINUTES_IN_DAY * SECONDS_IN_MINUTE;
pub const SECONDS_IN_HOUR: f64 = MINUTES_IN_HOUR * SECONDS_IN_MINUTE;

/// Explodes seconds into days/hours/minutes/seconds/milliseconds for each
/// provided out-parameter; the smallest provided one keeps the remainder.
pub fn bli_math_time_seconds_decompose(
    mut seconds: f64,
    mut r_days: Option<&mut f64>,
    mut r_hours: Option<&mut f64>,
    mut r_minutes: Option<&mut f64>,
    mut r_seconds: Option<&mut f64>,
    mut r_milliseconds: Option<&mut f64>,
) {
    assert!(
        r_days.is_some()
            || r_hours.is_some()
            || r_minutes.is_some()
            || r_seconds.is_some()
            || r_milliseconds.is_some()
    );
    if let Some(days) = r_days.as_deref_mut() {
        let quotient = (seconds / SECONDS_IN_DAY).trunc();
        *days = quotient;
        seconds = (seconds / SECONDS_IN_DAY - quotient) * SECONDS_IN_DAY;
    }
    if let Some(hours) = r_hours.as_deref_mut() {
        let quotient = (seconds / SECONDS_IN_HOUR).trunc();
        *hours = quotient;
        seconds = (seconds / SECONDS_IN_HOUR - quotient) * SECONDS_IN_HOUR;
    }
    if let Some(minutes) = r_minutes.as_deref_mut() {
        let quotient = (seconds / SECONDS_IN_MINUTE).trunc();
        *minutes = quotient;
        seconds = (seconds / SECONDS_IN_MINUTE - quotient) * SECONDS_IN_MINUTE;
    }
    if let Some(secs) = r_seconds.as_deref_mut() {
        let quotient = seconds.trunc();
        *secs = quotient;
        seconds -= quotient;
    }
    if let Some(milliseconds) = r_milliseconds.as_deref_mut() {
        *milliseconds = seconds / SECONDS_IN_MILLISECONDS;
    } else if let Some(secs) = r_seconds.as_deref_mut() {
        *secs += seconds;
    } else if let Some(minutes) = r_minutes.as_deref_mut() {
        *minutes += seconds / SECONDS_IN_MINUTE;
    } else if let Some(hours) = r_hours.as_deref_mut() {
        *hours += seconds / SECONDS_IN_HOUR;
    } else if let Some(days) = r_days.as_deref_mut() {
        *days = seconds / SECONDS_IN_DAY;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expect_near(expected: f64, actual: f64, epsilon: f64) {
        assert!(
            (expected - actual).abs() <= epsilon,
            "{actual} not within {epsilon} of {expected}"
        );
    }

    #[test]
    fn seconds_explode() {
        let seconds = 2.0 * SECONDS_IN_DAY
            + 13.0 * SECONDS_IN_HOUR
            + 33.0 * SECONDS_IN_MINUTE
            + 9.0
            + 369.0 * SECONDS_IN_MILLISECONDS;
        let epsilon = 1e-8;

        let (mut r_days, mut r_hours, mut r_minutes, mut r_seconds, mut r_milliseconds) =
            (0.0, 0.0, 0.0, 0.0, 0.0);

        bli_math_time_seconds_decompose(
            seconds,
            Some(&mut r_days),
            Some(&mut r_hours),
            Some(&mut r_minutes),
            Some(&mut r_seconds),
            Some(&mut r_milliseconds),
        );
        expect_near(2.0, r_days, epsilon);
        expect_near(13.0, r_hours, epsilon);
        expect_near(33.0, r_minutes, epsilon);
        expect_near(9.0, r_seconds, epsilon);
        expect_near(369.0, r_milliseconds, epsilon);

        bli_math_time_seconds_decompose(
            seconds,
            None,
            Some(&mut r_hours),
            Some(&mut r_minutes),
            Some(&mut r_seconds),
            None,
        );
        expect_near(61.0, r_hours, epsilon);
        expect_near(33.0, r_minutes, epsilon);
        expect_near(9.369, r_seconds, epsilon);

        bli_math_time_seconds_decompose(seconds, None, None, None, Some(&mut r_seconds), None);
        expect_near(seconds, r_seconds, epsilon);

        bli_math_time_seconds_decompose(
            seconds,
            Some(&mut r_days),
            None,
            Some(&mut r_minutes),
            None,
            Some(&mut r_milliseconds),
        );
        expect_near(2.0, r_days, epsilon);
        expect_near(813.0, r_minutes, epsilon);
        expect_near(9369.0, r_milliseconds, epsilon);
    }
}
