//! Rust port of upstream Blender file `source/blender/blenlib/BLI_timeit.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_timeit.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 97;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Scoped timers (implementation in `intern/timeit.cc`).
//! Omissions: `SCOPED_TIMER*` macros become constructors; the averaged
//! variants' hidden statics become an explicit `AveragedStats`.

use std::time::{Duration, Instant};

pub type Clock = Instant;
pub type TimePoint = Instant;
pub type Nanoseconds = Duration;

/// Format like upstream `format_duration`: ns under 100us, ms under 5s,
/// seconds (plus H:m:s over 90s) otherwise.
pub fn format_duration(duration: Nanoseconds) -> String {
    if duration < Duration::from_micros(100) {
        format!("{} ns", duration.as_nanos())
    } else if duration < Duration::from_secs(5) {
        format!("{:.2} ms", duration.as_nanos() as f64 / 1.0e6)
    } else if duration > Duration::from_secs(90) {
        let h = duration.as_secs() / 3600;
        let m = (duration.as_secs() % 3600) / 60;
        let s = duration.as_secs() % 60;
        format!("{:.1} s ({}H:{}m:{}s)", duration.as_nanos() as f64 / 1.0e9, h, m, s)
    } else {
        format!("{:.1} s", duration.as_nanos() as f64 / 1.0e9)
    }
}

pub fn print_duration(duration: Nanoseconds) {
    print!("{}", format_duration(duration));
}

/// Prints `Timer '<name>' took <duration>` on drop.
pub struct ScopedTimer {
    name: String,
    start: TimePoint,
}
impl ScopedTimer {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), start: Instant::now() }
    }
}
impl Drop for ScopedTimer {
    fn drop(&mut self) {
        println!("Timer '{}' took {}", self.name, format_duration(self.start.elapsed()));
    }
}

/// Averaged scoped timer. Upstream keeps totals in caller statics via
/// references; here they live in a shared `AveragedStats` cell.
#[derive(Debug)]
pub struct AveragedStats {
    pub total_count: i64,
    pub total_time: Nanoseconds,
    pub min_time: Nanoseconds,
    rolling_average: Nanoseconds,
}
impl Default for AveragedStats {
    fn default() -> Self {
        Self { total_count: 0, total_time: Duration::ZERO, min_time: Duration::MAX, rolling_average: Duration::ZERO }
    }
}

pub struct ScopedTimerAveraged<'a> {
    name: String,
    start: TimePoint,
    stats: &'a mut AveragedStats,
    window_size: Option<i64>,
    nth_samples_report: Option<i64>,
}
impl<'a> ScopedTimerAveraged<'a> {
    pub fn new(
        name: impl Into<String>,
        stats: &'a mut AveragedStats,
        window_size: Option<i64>,
        nth_samples_report: Option<i64>,
    ) -> Self {
        debug_assert!(window_size.map_or(true, |w| w >= 2), "window_size must be at least 2");
        debug_assert!(nth_samples_report.map_or(true, |n| n >= 1), "nth_samples_report must be at least 1");
        Self { name: name.into(), start: Instant::now(), stats, window_size, nth_samples_report }
    }
}
impl Drop for ScopedTimerAveraged<'_> {
    fn drop(&mut self) {
        let duration = self.start.elapsed();
        let st = &mut *self.stats;
        st.total_count += 1;
        st.total_time += duration;
        match self.window_size {
            Some(w) if st.total_count >= w => {
                st.rolling_average =
                    st.rolling_average * ((w - 1) as u32) / (w as u32) + duration / (w as u32);
            }
            _ => {
                st.rolling_average = st.total_time / (st.total_count as u32);
            }
        }
        st.min_time = st.min_time.min(duration);
        if let Some(nth) = self.nth_samples_report {
            if st.total_count % nth != 0 {
                return;
            }
        }
        let mut msg = format!("Timer '{}': (Average: {}", self.name, format_duration(st.rolling_average));
        if let Some(w) = self.window_size {
            msg += &format!(" of last {} events", w.min(st.total_count));
        }
        msg += &format!(
            ", Min: {}, Last: {}, Samples: {}, Total: {})",
            format_duration(st.min_time),
            format_duration(duration),
            st.total_count,
            format_duration(st.total_time)
        );
        println!("{msg}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formats() {
        assert_eq!(format_duration(Duration::from_nanos(42)), "42 ns");
        assert_eq!(format_duration(Duration::from_millis(1500)), "1500.00 ms");
        assert_eq!(format_duration(Duration::from_secs(3661)), "3661.0 s (1H:1m:1s)");
    }
}
