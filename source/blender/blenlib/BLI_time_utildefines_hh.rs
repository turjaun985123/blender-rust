//! Rust port of upstream Blender file `source/blender/blenlib/BLI_time_utildefines.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_time_utildefines.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 115;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! Timing/benchmark utility macros, as Rust macros + a small accumulator
//! type. Omissions: `AT` (file:line) printing is approximated with
//! `file!():line!()` at the macro call site; averaged statics are explicit; macros assume this module is
//! reachable as `crate::bli_time_utildefines_hh`.

use std::sync::OnceLock;
use std::time::Instant;

fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(Instant::now)
}
/// `BLI_time_now_seconds` equivalent used by the macros.
pub fn now_seconds() -> f64 {
    epoch().elapsed().as_secs_f64()
}

/// Accumulator for `TIMEIT_BLOCK_*` / averaged variants.
#[derive(Debug, Default, Clone, Copy)]
pub struct TimeitBlock {
    pub total_seconds: f64,
    pub runs: u64,
}
impl TimeitBlock {
    pub fn add(&mut self, delta: f64) {
        self.total_seconds += delta;
        self.runs += 1;
    }
    pub fn averaged_value(&self) -> f32 {
        if self.runs == 0 { 0.0 } else { (self.total_seconds / self.runs as f64) as f32 }
    }
    pub fn value(&self) -> f32 {
        self.total_seconds as f32
    }
    pub fn print_stats(&self, id: &str) {
        println!("{id} time (in seconds): {}", self.total_seconds);
    }
}

/// `TIMEIT_BENCH(expr, id)`: time an expression, print start/end.
#[macro_export]
macro_rules! timeit_bench {
    ($expr:expr, $id:ident) => {{
        println!("time start ({}):  {}:{}", stringify!($id), file!(), line!());
        let _t0 = $crate::bli_time_utildefines_hh::now_seconds();
        let _r = $expr;
        println!("time end   ({}): {:.6}  {}:{}", stringify!($id), $crate::bli_time_utildefines_hh::now_seconds() - _t0, file!(), line!());
        _r
    }};
}

/// Time a block expression, returning `(result, elapsed_seconds_f32)`
/// (`TIMEIT_START`/`TIMEIT_END`/`TIMEIT_VALUE` in expression form).
#[macro_export]
macro_rules! timeit_block {
    ($id:ident, $body:block) => {{
        println!("time start ({}):  {}:{}", stringify!($id), file!(), line!());
        let _t0 = $crate::bli_time_utildefines_hh::now_seconds();
        let _r = $body;
        let _elapsed = ($crate::bli_time_utildefines_hh::now_seconds() - _t0) as f32;
        println!("time end   ({}): {:.6}  {}:{}", stringify!($id), _elapsed, file!(), line!());
        (_r, _elapsed)
    }};
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accumulator() {
        let mut b = TimeitBlock::default();
        assert_eq!(b.averaged_value(), 0.0);
        b.add(0.5);
        b.add(1.5);
        assert_eq!(b.value(), 2.0);
        assert_eq!(b.averaged_value(), 1.0);
    }
}
