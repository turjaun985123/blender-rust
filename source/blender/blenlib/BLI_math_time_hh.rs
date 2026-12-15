//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_time.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_time.hh";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";

pub const SECONDS_IN_MILLISECONDS: f64 = 0.001;
pub const SECONDS_IN_MINUTE: f64 = 60.0;
pub const MINUTES_IN_HOUR: f64 = 60.0;
pub const HOURS_IN_DAY: f64 = 24.0;
pub const MINUTES_IN_DAY: f64 = MINUTES_IN_HOUR * HOURS_IN_DAY;
pub const SECONDS_IN_DAY: f64 = MINUTES_IN_DAY * SECONDS_IN_MINUTE;
pub const SECONDS_IN_HOUR: f64 = MINUTES_IN_HOUR * SECONDS_IN_MINUTE;
/// Decomposition result; `None` fields were not requested. The smallest
/// requested unit carries any fractional remainder.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TimeDecomposition { pub days: Option<f64>, pub hours: Option<f64>,
  pub minutes: Option<f64>, pub seconds: Option<f64>, pub milliseconds: Option<f64> }
pub fn bli_math_time_seconds_decompose(seconds: f64, want_days: bool, want_hours: bool,
    want_minutes: bool, want_seconds: bool, want_milliseconds: bool) -> TimeDecomposition {
  assert!(want_days || want_hours || want_minutes || want_seconds || want_milliseconds);
  let mut r = TimeDecomposition::default(); let mut s = seconds;
  // modf semantics: integer part truncates toward zero, remainder keeps sign.
  let mut take = |s: &mut f64, unit: f64| { let q = (*s / unit).trunc(); *s -= q * unit; q };
  if want_days { r.days = Some(take(&mut s, SECONDS_IN_DAY)); }
  if want_hours { r.hours = Some(take(&mut s, SECONDS_IN_HOUR)); }
  if want_minutes { r.minutes = Some(take(&mut s, SECONDS_IN_MINUTE)); }
  if want_seconds { r.seconds = Some(s.trunc()); s -= s.trunc(); }
  if want_milliseconds { r.milliseconds = Some(s / SECONDS_IN_MILLISECONDS); }
  else if let Some(v) = r.seconds.as_mut() { *v += s; }
  else if let Some(v) = r.minutes.as_mut() { *v += s / SECONDS_IN_MINUTE; }
  else if let Some(v) = r.hours.as_mut() { *v += s / SECONDS_IN_HOUR; }
  else if let Some(v) = r.days.as_mut() { *v += s / SECONDS_IN_DAY; }
  r
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn decomp() { let r=bli_math_time_seconds_decompose(90061.5,true,true,true,true,true);
   assert_eq!((r.days,r.hours,r.minutes,r.seconds,r.milliseconds),(Some(1.0),Some(1.0),Some(1.0),Some(1.0),Some(500.0)));
   assert_eq!(bli_math_time_seconds_decompose(90.0,false,false,true,false,false).minutes,Some(1.5)); } }
