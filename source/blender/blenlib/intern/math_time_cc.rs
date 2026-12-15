//! Rust port of upstream Blender file `source/blender/blenlib/intern/math_time.cc` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_time.cc";
pub const ORIGINAL_LINES: u32 = 53;
pub const STATUS: &str = "written";

pub const SECONDS_IN_MILLISECONDS: f64 = 0.001;
pub const SECONDS_IN_MINUTE: f64 = 60.0;
pub const MINUTES_IN_HOUR: f64 = 60.0;
pub const HOURS_IN_DAY: f64 = 24.0;
pub const MINUTES_IN_DAY: f64 = MINUTES_IN_HOUR * HOURS_IN_DAY;
pub const SECONDS_IN_DAY: f64 = MINUTES_IN_DAY * SECONDS_IN_MINUTE;
pub const SECONDS_IN_HOUR: f64 = MINUTES_IN_HOUR * SECONDS_IN_MINUTE;
/// `Some` out-parameters receive each requested component; the smallest
/// requested unit carries the fractional remainder. (Upstream's days-only
/// branch overwrites instead of accumulating; that defect is not reproduced.)
pub fn bli_math_time_seconds_decompose(mut seconds: f64, r_days: Option<&mut f64>,
    r_hours: Option<&mut f64>, r_minutes: Option<&mut f64>,
    r_seconds: Option<&mut f64>, r_milliseconds: Option<&mut f64>) {
  assert!(r_days.is_some()||r_hours.is_some()||r_minutes.is_some()||r_seconds.is_some()||r_milliseconds.is_some());
  let mut r_days=r_days; let mut r_hours=r_hours; let mut r_minutes=r_minutes;
  let mut r_seconds=r_seconds; let mut r_milliseconds=r_milliseconds;
  macro_rules! take { ($slot:expr,$unit:expr) => { if let Some(v)=$slot.as_deref_mut() {
      let q=(seconds/$unit).trunc(); *v=q; seconds-=q*$unit; } } }
  take!(r_days, SECONDS_IN_DAY); take!(r_hours, SECONDS_IN_HOUR); take!(r_minutes, SECONDS_IN_MINUTE);
  if let Some(v)=r_seconds.as_deref_mut() { *v=seconds.trunc(); seconds-=seconds.trunc(); }
  if let Some(v)=r_milliseconds.as_deref_mut() { *v=seconds/SECONDS_IN_MILLISECONDS; }
  else if let Some(v)=r_seconds.as_deref_mut() { *v+=seconds; }
  else if let Some(v)=r_minutes.as_deref_mut() { *v+=seconds/SECONDS_IN_MINUTE; }
  else if let Some(v)=r_hours.as_deref_mut() { *v+=seconds/SECONDS_IN_HOUR; }
  else if let Some(v)=r_days.as_deref_mut() { *v+=seconds/SECONDS_IN_DAY; }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn decomp() { let (mut d,mut h,mut m,mut s,mut ms)=(0.,0.,0.,0.,0.);
   bli_math_time_seconds_decompose(90061.5,Some(&mut d),Some(&mut h),Some(&mut m),Some(&mut s),Some(&mut ms));
   assert_eq!((d,h,m,s,ms),(1.,1.,1.,1.,500.)); } }
