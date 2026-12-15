//! Rust port of upstream `extern/glog/src/stacktrace_x86_64-inl.h` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., glog; see extern/glog/COPYING)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/glog/src/stacktrace_x86_64-inl.h";
pub const ORIGINAL_LINES: u32 = 105;
pub const STATUS: &str = "written-partial: unported C body: x86-64 RBP read, StackTraceInit self-test frames";

// Frame-pointer chain walk over an abstract memory image: each frame
// stores {saved_fp, return_addr}. Upstream dereferences raw pointers;
// here memory is a slice so the walk is safe and testable.
pub const MAX_STACK_DEPTH: usize = 64;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame { pub fp: u64, pub return_addr: u64 }
pub fn read_word(mem: &[u8], addr: u64, base: u64) -> Option<u64> {
    let off = usize::try_from(addr.checked_sub(base)?).ok()?;
    let bytes = mem.get(off..off + 8)?;
    Some(u64::from_le_bytes(bytes.try_into().ok()?))
}
pub fn next_stack_frame(mem: &[u8], base: u64, fp: u64) -> Option<Frame> {
    if fp == 0 || fp % 8 != 0 { return None; }
    let saved = read_word(mem, fp, base)?;
    let ret = read_word(mem, fp.checked_add(8)?, base)?;
    if ret == 0 { return None; }
    Some(Frame { fp: saved, return_addr: ret })
}
/// GetStackTrace(result, max_depth, skip_count) -> depth written.
pub fn get_stack_trace(mem: &[u8], base: u64, start_fp: u64,
                       result: &mut [u64], skip_count: usize) -> usize {
    let mut fp = start_fp; let mut written = 0; let mut skipped = 0;
    while written < result.len() && written < MAX_STACK_DEPTH {
        let Some(frame) = next_stack_frame(mem, base, fp) else { break };
        if skipped < skip_count { skipped += 1; }
        else { result[written] = frame.return_addr; written += 1; }
        if frame.fp <= fp { break; } // stack grows down: fp must increase
        fp = frame.fp;
    }
    written
}
pub const ARCH: &str = "x86_64";
pub fn stack_trace_init() -> bool { true } // upstream: probes frame-pointer validity once
pub fn nop_backtrace(result: &mut [u64]) -> usize { result.len().min(0) }
pub fn get_one_frame(mem: &[u8], base: u64, fp: u64) -> Option<Frame> { next_stack_frame(mem, base, fp) }

#[cfg(test)]
mod tests {
    use super::*;
    fn image() -> Vec<u8> {
        let mut m = vec![0u8; 0x100];
        let put = |m: &mut Vec<u8>, off: usize, v: u64| m[off..off+8].copy_from_slice(&v.to_le_bytes());
        put(&mut m, 0x00, 0x1010); put(&mut m, 0x08, 0xaaaa);
        put(&mut m, 0x10, 0x1020); put(&mut m, 0x18, 0xbbbb);
        put(&mut m, 0x20, 0);      put(&mut m, 0x28, 0xcccc);
        m
    }
    #[test] fn walks_chain() {
        let m = image(); let mut out = [0u64; 8];
        assert_eq!(get_stack_trace(&m, 0x1000, 0x1000, &mut out, 0), 3);
        assert_eq!(&out[..3], &[0xaaaa, 0xbbbb, 0xcccc]);
        assert_eq!(get_stack_trace(&m, 0x1000, 0x1000, &mut out, 1), 2);
        assert_eq!(out[0], 0xbbbb);
    }
}
