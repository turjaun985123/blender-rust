//! Rust port of upstream `extern/glog/src/signalhandler.cc` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., glog; see extern/glog/COPYING)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/glog/src/signalhandler.cc";
pub const ORIGINAL_LINES: u32 = 403;
pub const STATUS: &str = "written-partial: unported C body: sigaction installation, ucontext PC extraction (GetPC), re-raising default handler, async-signal-safe stderr writes";

// Failure signal handler: dumps signal, PC, stack trace, then invokes
// the default handler so the process dies with the original signal.
pub const FAILURE_SIGNALS: [i32; 6] = [4, 6, 7, 8, 11, 31]; // ILL ABRT BUS FPE SEGV SYS (Linux)
pub fn signal_name(sig: i32) -> &'static str {
    match sig { 4 => "SIGILL", 6 => "SIGABRT", 7 => "SIGBUS", 8 => "SIGFPE",
                11 => "SIGSEGV", 31 => "SIGSYS", _ => "SIG?" }
}
pub fn is_failure_signal(sig: i32) -> bool { FAILURE_SIGNALS.contains(&sig) }
#[derive(Clone, Copy, Debug, Default)]
pub struct SignalInfo { pub signo: i32, pub errno: i32, pub code: i32, pub fault_addr: u64 }
/// MinimalFormatter: append-only fixed buffer, no allocation (signal-safe).
pub struct MinimalFormatter<const N: usize> { buf: [u8; N], len: usize }
impl<const N: usize> MinimalFormatter<N> {
    pub fn new() -> Self { Self { buf: [0; N], len: 0 } }
    pub fn append_str(&mut self, s: &str) -> &mut Self {
        let n = s.len().min(N - self.len);
        self.buf[self.len..self.len + n].copy_from_slice(&s.as_bytes()[..n]);
        self.len += n; self
    }
    pub fn append_hex(&mut self, mut v: u64) -> &mut Self {
        self.append_str("0x");
        if v == 0 { return self.append_str("0"); }
        let mut tmp = [0u8; 16]; let mut i = 0;
        while v > 0 { tmp[i] = b"0123456789abcdef"[(v & 0xf) as usize]; v >>= 4; i += 1; }
        while i > 0 { i -= 1; let c = tmp[i] as char; let mut b = [0u8; 4];
            self.append_str(c.encode_utf8(&mut b)); }
        self
    }
    pub fn append_int(&mut self, v: i64) -> &mut Self {
        if v < 0 { self.append_str("-"); }
        let mut v = v.unsigned_abs(); let mut tmp = [0u8; 20]; let mut i = 0;
        if v == 0 { return self.append_str("0"); }
        while v > 0 { tmp[i] = b'0' + (v % 10) as u8; v /= 10; i += 1; }
        while i > 0 { i -= 1; let c = tmp[i] as char; let mut b = [0u8; 4];
            self.append_str(c.encode_utf8(&mut b)); }
        self
    }
    pub fn as_str(&self) -> &str { std::str::from_utf8(&self.buf[..self.len]).unwrap_or("") }
    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
}
impl<const N: usize> Default for MinimalFormatter<N> { fn default() -> Self { Self::new() } }
pub fn dump_signal_info(info: &SignalInfo) -> String {
    let mut f = MinimalFormatter::<256>::new();
    f.append_str("*** Check failure stack trace: ***\n");
    f.append_str(signal_name(info.signo)).append_str(" (").append_int(i64::from(info.signo))
     .append_str(") fault addr ").append_hex(info.fault_addr).append_str("\n");
    f.as_str().to_string()
}
pub fn dump_stack_frame_info(pc: u64, symbol: Option<&str>) -> String {
    let mut f = MinimalFormatter::<512>::new();
    f.append_str("    @ ").append_hex(pc).append_str("  ")
     .append_str(symbol.unwrap_or("(unknown)")).append_str("\n");
    f.as_str().to_string()
}
pub fn dump_time_info(unix_secs: i64) -> String {
    format!("*** time: {unix_secs} ***\n")
}
pub type FailureWriter = fn(&str);
#[derive(Default)]
pub struct SignalHandlerState {
    pub installed: bool,
    pub writer: Option<FailureWriter>,
    pub previous: Vec<(i32, i64)>, // (signal, saved handler id)
}
impl SignalHandlerState {
    pub fn install_failure_signal_handler(&mut self) -> bool {
        if self.installed { return false; }
        self.previous = FAILURE_SIGNALS.iter().map(|&s| (s, 0)).collect();
        self.installed = true; true
    }
    pub fn is_failure_signal_handler_installed(&self) -> bool { self.installed }
    pub fn install_failure_writer(&mut self, w: FailureWriter) { self.writer = Some(w); }
    /// Returns report text; real handler then restores default + re-raises.
    pub fn failure_signal_handler(&self, info: &SignalInfo, pc: u64, frames: &[(u64, Option<&str>)]) -> String {
        let mut out = dump_signal_info(info);
        out.push_str(&dump_stack_frame_info(pc, None));
        for (fpc, sym) in frames { out.push_str(&dump_stack_frame_info(*fpc, *sym)); }
        if let Some(w) = self.writer { w(&out); }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn formatter_and_handler() {
        let mut f = MinimalFormatter::<64>::new();
        f.append_str("pc=").append_hex(0xdead).append_str(" n=").append_int(-42);
        assert_eq!(f.as_str(), "pc=0xdead n=-42");
        let mut st = SignalHandlerState::default();
        assert!(st.install_failure_signal_handler());
        assert!(!st.install_failure_signal_handler());
        let info = SignalInfo { signo: 11, fault_addr: 0, ..Default::default() };
        assert!(st.failure_signal_handler(&info, 0x1000, &[]).contains("SIGSEGV"));
    }
}
