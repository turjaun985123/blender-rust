//! Rust port of `extern/bullet2/src/LinearMath/btThreads.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ body is not copied verbatim;
//! this is an independent safe-Rust reimplementation of its public
//! types/signatures and substantive logic (see STATUS for omissions).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btThreads.cpp";
pub const ORIGINAL_LINES: u32 = 792;
pub const STATUS: &str = "written-partial: OpenMP/TBB/PPL scheduler backends replaced by a std::thread scheduler; platform thread-index TLS details";

use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering};
use std::sync::Mutex;
/// ThreadsafeCounter: atomic work-stealing index source.
#[derive(Debug, Default)]
pub struct ThreadsafeCounter { next: AtomicUsize }
impl ThreadsafeCounter {
    pub fn new(start: usize) -> Self { Self { next: AtomicUsize::new(start) } }
    pub fn get_next(&self) -> usize { self.next.fetch_add(1, Ordering::SeqCst) }
    pub fn get_next_chunk(&self, grain: usize) -> usize {
        self.next.fetch_add(grain.max(1), Ordering::SeqCst) }
    pub fn reset(&self, start: usize) { self.next.store(start, Ordering::SeqCst); }
}
#[derive(Debug, Default)]
pub struct BtSpinMutex { locked: std::sync::atomic::AtomicBool }
impl BtSpinMutex {
    pub fn try_lock(&self) -> bool {
        self.locked.compare_exchange(false,true,Ordering::Acquire,Ordering::Relaxed).is_ok() }
    pub fn lock(&self) { while !self.try_lock() { std::thread::yield_now(); } }
    pub fn unlock(&self) { self.locked.store(false, Ordering::Release); }
}
static THREADS_RUNNING: AtomicI32 = AtomicI32::new(0);
pub fn bt_push_threads_are_running() { THREADS_RUNNING.fetch_add(1, Ordering::SeqCst); }
pub fn bt_pop_threads_are_running() { THREADS_RUNNING.fetch_sub(1, Ordering::SeqCst); }
pub fn bt_threads_are_running() -> bool { THREADS_RUNNING.load(Ordering::SeqCst) > 0 }
pub trait ParallelForBody: Sync { fn for_loop(&self, begin: usize, end: usize); }
impl<F: Fn(usize,usize)+Sync> ParallelForBody for F {
    fn for_loop(&self, b: usize, e: usize) { self(b,e) } }
pub trait ParallelSumBody: Sync { fn sum_loop(&self, begin: usize, end: usize) -> f32; }
pub trait BtITaskScheduler: Send + Sync {
    fn name(&self) -> &'static str;
    fn max_num_threads(&self) -> usize;
    fn num_threads(&self) -> usize { self.max_num_threads() }
    fn parallel_for(&self, begin: usize, end: usize, grain: usize, body: &dyn ParallelForBody);
    fn parallel_sum(&self, begin: usize, end: usize, grain: usize, body: &dyn ParallelSumBody) -> f32;
}
fn chunks(begin: usize, end: usize, grain: usize) -> Vec<(usize,usize)> {
    let g=grain.max(1); let mut v=Vec::new(); let mut i=begin;
    while i<end { let j=(i+g).min(end); v.push((i,j)); i=j; } v
}
/// btTaskSchedulerSequential: everything on the calling thread.
#[derive(Debug, Default)]
pub struct BtTaskSchedulerSequential { active: bool }
impl BtTaskSchedulerSequential {
    pub fn activate(&mut self) { self.active = true; }
    pub fn deactivate(&mut self) { self.active = false; }
    pub fn is_active(&self) -> bool { self.active }
}
impl BtITaskScheduler for BtTaskSchedulerSequential {
    fn name(&self) -> &'static str { "Sequential" }
    fn max_num_threads(&self) -> usize { 1 }
    fn parallel_for(&self, b: usize, e: usize, grain: usize, body: &dyn ParallelForBody) {
        for (x,y) in chunks(b,e,grain) { body.for_loop(x,y); } }
    fn parallel_sum(&self, b: usize, e: usize, grain: usize, body: &dyn ParallelSumBody) -> f32 {
        chunks(b,e,grain).iter().map(|&(x,y)| body.sum_loop(x,y)).sum() }
}
/// Thread-pool scheduler standing in for the OpenMP/TBB/PPL backends:
/// scoped threads pull grain chunks from a ThreadsafeCounter.
#[derive(Debug)]
pub struct BtTaskSchedulerThreads { threads: usize }
impl BtTaskSchedulerThreads {
    pub fn new(threads: usize) -> Self {
        let hw = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
        Self { threads: if threads==0 { hw } else { threads.min(hw.max(1)) } } }
}
impl BtITaskScheduler for BtTaskSchedulerThreads {
    fn name(&self) -> &'static str { "Threads" }
    fn max_num_threads(&self) -> usize { self.threads }
    fn parallel_for(&self, b: usize, e: usize, grain: usize, body: &dyn ParallelForBody) {
        if e <= b { return; }
        let counter = ThreadsafeCounter::new(b);
        let grain = grain.max(1);
        bt_push_threads_are_running();
        std::thread::scope(|scope| {
            for _ in 0..self.threads.min((e-b+grain-1)/grain) {
                let counter = &counter;
                scope.spawn(move || loop {
                    let start = counter.get_next_chunk(grain);
                    if start >= e { break; }
                    body.for_loop(start, (start+grain).min(e));
                });
            }
        });
        bt_pop_threads_are_running();
    }
    fn parallel_sum(&self, b: usize, e: usize, grain: usize, body: &dyn ParallelSumBody) -> f32 {
        let partials: Mutex<Vec<f32>> = Mutex::new(Vec::new());
        let counter = ThreadsafeCounter::new(b); let grain = grain.max(1);
        std::thread::scope(|scope| {
            for _ in 0..self.threads {
                let (counter, partials) = (&counter, &partials);
                scope.spawn(move || loop {
                    let start = counter.get_next_chunk(grain);
                    if start >= e { break; }
                    let s = body.sum_loop(start, (start+grain).min(e));
                    partials.lock().unwrap().push(s);
                });
            }
        });
        partials.into_inner().unwrap().iter().sum()
    }
}
pub fn bt_get_sequential_task_scheduler() -> BtTaskSchedulerSequential {
    BtTaskSchedulerSequential::default() }
pub fn bt_create_default_task_scheduler() -> BtTaskSchedulerThreads {
    BtTaskSchedulerThreads::new(0) }
/// Names of upstream backends and whether this port provides them.
pub fn scheduler_backend_available(name: &str) -> bool {
    matches!(name, "Sequential" | "Threads") }
pub fn bt_parallel_for(sched: &dyn BtITaskScheduler, b: usize, e: usize, grain: usize,
                       body: &dyn ParallelForBody) { sched.parallel_for(b,e,grain,body); }
pub fn bt_parallel_sum(sched: &dyn BtITaskScheduler, b: usize, e: usize, grain: usize,
                       body: &dyn ParallelSumBody) -> f32 { sched.parallel_sum(b,e,grain,body) }
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    struct Sum;
    impl ParallelSumBody for Sum {
        fn sum_loop(&self, b: usize, e: usize) -> f32 { (b..e).map(|i| i as f32).sum() } }
    #[test] fn sequential_and_threaded_agree() {
        let seq = bt_get_sequential_task_scheduler();
        let thr = BtTaskSchedulerThreads::new(4);
        assert_eq!(bt_parallel_sum(&seq,0,100,7,&Sum), bt_parallel_sum(&thr,0,100,7,&Sum));
        let hits = AtomicUsize::new(0);
        bt_parallel_for(&thr, 0, 50, 3, &|b: usize, e: usize| {
            hits.fetch_add(e-b, Ordering::SeqCst); });
        assert_eq!(hits.load(Ordering::SeqCst), 50);
        assert!(!bt_threads_are_running());
    }
}
