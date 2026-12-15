//! C API thread pool: a real std::thread worker pool behind create/free.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/C/AUD_ThreadPool.cpp` (42 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_ThreadPool.cpp";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";

use std::sync::{mpsc, Arc, Mutex};
type Job = Box<dyn FnOnce() + Send + 'static>;
/// Fixed-size pool; dropping it (the C `AUD_ThreadPool_free`) joins workers.
pub struct AudThreadPool {
    sender: Option<mpsc::Sender<Job>>,
    workers: Vec<std::thread::JoinHandle<()>>,
    submitted: Arc<Mutex<u64>>,
}
impl AudThreadPool {
    pub fn create(n_threads: i32) -> Self {
        let n = n_threads.clamp(1, 256) as usize;
        let (tx, rx) = mpsc::channel::<Job>();
        let rx = Arc::new(Mutex::new(rx));
        let workers = (0..n).map(|_| {
            let rx = Arc::clone(&rx);
            std::thread::spawn(move || loop {
                let job = { let guard = rx.lock().unwrap(); guard.recv() };
                match job { Ok(job) => job(), Err(_) => break }
            })
        }).collect();
        Self { sender: Some(tx), workers, submitted: Arc::new(Mutex::new(0)) }
    }
    pub fn thread_count(&self) -> usize { self.workers.len() }
    pub fn submit<F: FnOnce() + Send + 'static>(&self, job: F) -> bool {
        match &self.sender {
            Some(tx) if tx.send(Box::new(job)).is_ok() => { *self.submitted.lock().unwrap() += 1; true }
            _ => false,
        }
    }
    pub fn submitted(&self) -> u64 { *self.submitted.lock().unwrap() }
    pub fn free(mut self) { self.shutdown(); }
    fn shutdown(&mut self) {
        self.sender.take();
        for w in self.workers.drain(..) { let _ = w.join(); }
    }
}
impl Drop for AudThreadPool { fn drop(&mut self) { self.shutdown(); } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn runs_jobs_and_clamps() {
        let pool = AudThreadPool::create(0);
        assert_eq!(pool.thread_count(), 1);
        let (tx, rx) = mpsc::channel();
        assert!(pool.submit(move || { let _ = tx.send(42); }));
        assert_eq!(rx.recv().unwrap(), 42);
        pool.free();
    }
}
