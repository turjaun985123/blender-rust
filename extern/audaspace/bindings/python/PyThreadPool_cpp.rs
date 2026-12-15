//! Python ThreadPool: worker count argument and job submission accounting.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/PyThreadPool.cpp` (137 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/PyThreadPool.cpp";
pub const ORIGINAL_LINES: u32 = 137;
pub const STATUS: &str = "written-partial: CPython object glue (argument parsing, refcounting, NumPy arrays) and underlying audaspace engine object not ported; state and validation logic implemented";

use std::sync::{mpsc, Arc, Mutex};
type Job = Box<dyn FnOnce() + Send + 'static>;
/// `aud.ThreadPool(nThreads)` — defaults to the hardware thread count.
pub struct PyThreadPool {
    sender: Option<mpsc::Sender<Job>>,
    workers: Vec<std::thread::JoinHandle<()>>,
    completed: Arc<Mutex<u64>>,
}
impl PyThreadPool {
    pub fn new(n_threads: Option<i32>) -> Result<Self, String> {
        let n = match n_threads {
            Some(n) if n < 1 => return Err("nThreads must be >= 1".into()),
            Some(n) => (n as usize).min(256),
            None => std::thread::available_parallelism().map(|v| v.get()).unwrap_or(1),
        };
        let (tx, rx) = mpsc::channel::<Job>();
        let rx = Arc::new(Mutex::new(rx));
        let completed = Arc::new(Mutex::new(0u64));
        let workers = (0..n).map(|_| {
            let rx = Arc::clone(&rx); let completed = Arc::clone(&completed);
            std::thread::spawn(move || loop {
                let job = { rx.lock().unwrap().recv() };
                match job { Ok(job) => { job(); *completed.lock().unwrap() += 1; } Err(_) => break }
            })
        }).collect();
        Ok(Self { sender: Some(tx), workers, completed })
    }
    pub fn thread_count(&self) -> usize { self.workers.len() }
    pub fn submit<F: FnOnce() + Send + 'static>(&self, job: F) -> bool {
        self.sender.as_ref().map(|tx| tx.send(Box::new(job)).is_ok()).unwrap_or(false)
    }
    pub fn completed(&self) -> u64 { *self.completed.lock().unwrap() }
}
impl Drop for PyThreadPool {
    fn drop(&mut self) {
        self.sender.take();
        for w in self.workers.drain(..) { let _ = w.join(); }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn pool_runs() {
        assert!(PyThreadPool::new(Some(0)).is_err());
        let pool = PyThreadPool::new(Some(2)).unwrap();
        assert_eq!(pool.thread_count(), 2);
        let (tx, rx) = mpsc::channel();
        assert!(pool.submit(move || { let _ = tx.send(1); }));
        assert_eq!(rx.recv().unwrap(), 1);
    }
}
