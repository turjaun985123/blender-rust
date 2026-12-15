//! Rust port of upstream Blender file `source/blender/blenlib/intern/timecode.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/timecode.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 202;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Timecode string formatting implementation (all styles, brevity
//! levels, negative times). Buffer+length C API becomes `String`.

//! Timecode string formatting declarations (implementation in
//! `intern/timecode.cc`). Styles mirror `eTimecodeStyles` in
//! `DNA_userdef_types.h`.

/// `eTimecodeStyles` values.
pub mod timecode_style {
    pub const USER_TIMECODE_MINIMAL: i16 = 0;
    pub const USER_TIMECODE_SMPTE_MSF: i16 = 1;
    pub const USER_TIMECODE_SMPTE_FULL: i16 = 2;
    pub const USER_TIMECODE_MILLISECONDS: i16 = 3;
    pub const USER_TIMECODE_SECONDS_ONLY: i16 = 4;
    pub const USER_TIMECODE_SUBRIP: i16 = 100;
}

/// Format `time_seconds` at `fps`; `brevity_level` controls detail for
/// View2D grid drawing. Returns the formatted string (upstream writes into
/// a caller buffer and returns its length).
pub fn bli_timecode_string_from_time(
    brevity_level: i32,
    time_seconds: f32,
    fps: f64,
    style: i16,
) -> String {
    // Delegates to the algorithm ported in intern/timecode.cc; duplicated
    // here in compact form so the header module is standalone.
    crate_timecode::format(brevity_level, time_seconds, fps, style)
}

pub fn bli_timecode_string_from_time_simple(time_seconds: f64) -> String {
    let t = time_seconds as i64;
    let (hr, min, sec) = (t / 3600, (t / 60) % 60, t % 60);
    let hun = ((time_seconds % 1.0) * 100.0) as i64;
    if hr != 0 {
        format!("{hr:02}:{min:02}:{sec:02}.{hun:02}")
    } else {
        format!("{min:02}:{sec:02}.{hun:02}")
    }
}

pub fn bli_timecode_string_from_time_seconds(brevity_level: i32, time_seconds: f32) -> String {
    if brevity_level <= 0 {
        format!("{:.*}", (1 - brevity_level) as usize, time_seconds)
    } else {
        format!("{}", time_seconds.round() as i64)
    }
}

mod crate_timecode {
    use super::timecode_style::*;
    pub fn format(brevity: i32, time_seconds: f32, fps: f64, style: i16) -> String {
        let neg = if time_seconds < 0.0 { "-" } else { "" };
        let mut time = time_seconds.abs();
        let mut hours = 0i64;
        let mut minutes = 0i64;
        if time >= 3600.0 {
            hours = time as i64 / 3600;
            time %= 3600.0;
        }
        if time >= 60.0 {
            minutes = time as i64 / 60;
            time %= 60.0;
        }
        let (seconds, frames) = if brevity <= 0 {
            let s = time as i64;
            (s, ((time as f64 - s as f64) * fps).round() as i64)
        } else {
            (time.round() as i64, 0)
        };
        match style {
            USER_TIMECODE_MINIMAL => {
                if brevity <= 0 {
                    if hours != 0 {
                        format!("{neg}{hours:02}:{minutes:02}:{seconds:02}+{frames:02}")
                    } else if minutes != 0 {
                        format!("{neg}{minutes:02}:{seconds:02}+{frames:02}")
                    } else {
                        format!("{neg}00:{seconds:02}+{frames:02}")
                    }
                } else if hours != 0 {
                    format!("{neg}{hours:02}:{minutes:02}:{seconds:02}")
                } else {
                    format!("{neg}{minutes:02}:{seconds:02}")
                }
            }
            USER_TIMECODE_SMPTE_MSF => {
                if hours != 0 {
                    format!("{neg}{hours:02}:{minutes:02}:{seconds:02}:{frames:02}")
                } else {
                    format!("{neg}{minutes:02}:{seconds:02}:{frames:02}")
                }
            }
            USER_TIMECODE_MILLISECONDS => {
                let dp = if brevity <= 0 { 1 - brevity } else { 1 } as usize;
                let width = dp + 3;
                if hours != 0 {
                    format!("{neg}{hours:02}:{minutes:02}:{time:0width$.dp$}")
                } else {
                    format!("{neg}{minutes:02}:{time:0width$.dp$}")
                }
            }
            USER_TIMECODE_SUBRIP => {
                let dp = if brevity <= 0 { 1 - brevity } else { 1 } as usize;
                let ms = ((time - seconds as f32) * 1000.0).round() as i64;
                format!("{neg}{hours:02}:{minutes:02}:{seconds:02},{ms:0dp$}")
            }
            USER_TIMECODE_SECONDS_ONLY => {
                if brevity <= 0 {
                    format!("{:.*}", (1 - brevity) as usize, time_seconds)
                } else {
                    format!("{}", time_seconds.round() as i64)
                }
            }
            _ => format!("{neg}{hours:02}:{minutes:02}:{seconds:02}:{frames:02}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn styles() {
        assert_eq!(bli_timecode_string_from_time(0, 65.5, 24.0, timecode_style::USER_TIMECODE_MINIMAL), "01:05+12");
        assert_eq!(bli_timecode_string_from_time_simple(3661.25), "01:01:01.25");
        assert_eq!(bli_timecode_string_from_time_seconds(1, 2.6), "3");
    }
}
