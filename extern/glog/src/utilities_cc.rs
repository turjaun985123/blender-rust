//! Rust port of upstream `extern/glog/src/utilities.cc` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., glog; see extern/glog/COPYING)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/glog/src/utilities.cc";
pub const ORIGINAL_LINES: u32 = 392;
pub const STATUS: &str = "written-partial: unported C body: gettid/getpid syscalls, CycleClock rdtsc, passwd lookup, signal-safe write, abort in DumpStackTraceAndExit";

use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
pub fn const_basename(path: &str) -> &str {
    match path.rfind('/') { Some(i) => &path[i + 1..], None => path }
}
pub fn program_invocation_short_name(argv0: &str) -> &str { const_basename(argv0) }
pub static GOOGLE_LOGGING_INITIALIZED: AtomicBool = AtomicBool::new(false);
pub static MAIN_THREAD_PID: AtomicI64 = AtomicI64::new(0);
pub fn init_google_logging_utilities(argv0: &str) -> String {
    GOOGLE_LOGGING_INITIALIZED.store(true, Ordering::Relaxed);
    program_invocation_short_name(argv0).to_string()
}
pub fn shutdown_google_logging_utilities() {
    GOOGLE_LOGGING_INITIALIZED.store(false, Ordering::Relaxed);
}
pub fn is_google_logging_initialized() -> bool { GOOGLE_LOGGING_INITIALIZED.load(Ordering::Relaxed) }
pub fn get_main_thread_pid() -> i64 { MAIN_THREAD_PID.load(Ordering::Relaxed) }
pub fn pid_has_changed(current_pid: i64) -> bool {
    let main = get_main_thread_pid();
    main != 0 && main != current_pid
}
pub fn is_default_thread(tid: i64, pid: i64) -> bool { tid == pid }
pub fn wall_time_now(secs: i64, usecs: i64) -> f64 { secs as f64 + usecs as f64 / 1e6 }
pub fn usec_to_cycles(usec: i64, cycles_per_usec: i64) -> i64 { usec.saturating_mul(cycles_per_usec) }
pub fn cycle_clock_now(cycles: i64) -> i64 { cycles } // rdtsc unported; value injected
pub fn debug_write_to_string(message: &str) -> String { message.to_string() }
pub fn dump_pc(pc: u64, symbol: Option<&str>) -> String {
    match symbol { Some(s) => format!("    @ {pc:#x}  {s}\n"),
                   None => format!("    @ {pc:#x}  (unknown)\n") }
}
pub fn dump_pc_and_symbol(pc: u64, symbol: Option<&str>) -> String { dump_pc(pc, symbol) }
pub fn dump_stack_trace(frames: &[(u64, Option<&str>)]) -> String {
    let mut out = String::from("*** Check failure stack trace: ***\n");
    for (pc, sym) in frames { out.push_str(&dump_pc(*pc, *sym)); }
    out
}
pub fn dump_stack_trace_to_string(frames: &[(u64, Option<&str>)]) -> String { dump_stack_trace(frames) }
#[derive(Clone, Debug, Default)]
pub struct CrashReason { pub filename: String, pub line_number: i32, pub message: String }
impl CrashReason {
    pub fn is_set(&self) -> bool { !self.message.is_empty() }
}
pub fn set_crash_reason(slot: &mut CrashReason, filename: &str, line: i32, message: &str) {
    *slot = CrashReason { filename: filename.into(), line_number: line, message: message.into() };
}
pub fn my_user_name(env_user: Option<&str>, passwd_name: Option<&str>) -> String {
    // Upstream: getpwuid(getuid()) with env fallback in some builds.
    passwd_name.or(env_user).unwrap_or("unknown").to_string()
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Timeval { pub sec: i64, pub usec: i64 }
impl Timeval {
    pub fn to_wall_time(&self) -> f64 { wall_time_now(self.sec, self.usec) }
    pub fn normalized(&self) -> Self {
        let mut s = self.sec; let mut u = self.usec;
        s += u.div_euclid(1_000_000); u = u.rem_euclid(1_000_000);
        Self { sec: s, usec: u }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn utilities() {
        assert_eq!(const_basename("/usr/bin/blender"), "blender");
        assert_eq!(const_basename("blender"), "blender");
        assert!(dump_stack_trace(&[(0x10, Some("main"))]).contains("main"));
        assert_eq!(Timeval { sec: 1, usec: 1_500_000 }.normalized().sec, 2);
        let mut r = CrashReason::default();
        set_crash_reason(&mut r, "f.cc", 3, "boom"); assert!(r.is_set());
    }
}
