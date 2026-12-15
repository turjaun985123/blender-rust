// Rust port of upstream Blender file `source/blender/blenlib/intern/threads.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/threads.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 692;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

// Implementation of the threading primitives declared in
// `BLI_threads.hh` (see that port for the shared body; duplicated here
// so each mirrored file is standalone).

// Threading primitives: global locks, mutex/spin/rw/ticket locks,
// conditions, and the priority thread work queue. Upstream is built on
// pthreads (+ TBB spin mutex); here on `std::sync`.
//
// The C API's manual lock/unlock pairs become guard-returning methods
// where Rust requires it; the global-lock and queue APIs keep their
// shape. Work pointers in the queue are owned boxes (`Box<dyn Any>`),
// replacing `void *`.

use std::any::Any;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock, RwLock};
use std::time::{Duration, Instant};

pub const BLENDER_MAX_THREADS: i32 = 1024;

/// Global lock types.
pub mod lock_type {
    pub const LOCK_IMAGE: i32 = 0;
    pub const LOCK_DRAW_IMAGE: i32 = 1;
    pub const LOCK_VIEWER: i32 = 2;
    pub const LOCK_CUSTOM1: i32 = 3;
    pub const LOCK_NODES: i32 = 4;
    pub const LOCK_MOVIECLIP: i32 = 5;
    pub const LOCK_FFTW: i32 = 6;
    pub const LOCK_VIEW3D: i32 = 7;
    pub const COUNT: usize = 8;
}

pub const THREAD_LOCK_READ: i32 = 1;
pub const THREAD_LOCK_WRITE: i32 = 2;

static MAIN_THREAD: OnceLock<std::thread::ThreadId> = OnceLock::new();
static THREADS_OVERRIDE: AtomicI32 = AtomicI32::new(0);

pub fn bli_threadapi_init() {
    let _ = MAIN_THREAD.set(std::thread::current().id());
}
pub fn bli_threadapi_exit() {}
pub fn bli_thread_is_main() -> i32 {
    match MAIN_THREAD.get() {
        Some(id) => (*id == std::thread::current().id()) as i32,
        None => 0,
    }
}

/// Number of threads the system can use (override wins; clamped 1..=1024).
pub fn bli_system_thread_count() -> i32 {
    let over = THREADS_OVERRIDE.load(Ordering::Relaxed);
    if over != 0 {
        return over;
    }
    static CACHED: AtomicI32 = AtomicI32::new(-1);
    let cached = CACHED.load(Ordering::Relaxed);
    if cached != -1 {
        return cached;
    }
    let t = std::thread::available_parallelism()
        .map(|n| n.get() as i32)
        .unwrap_or(1)
        .clamp(1, BLENDER_MAX_THREADS);
    CACHED.store(t, Ordering::Relaxed);
    t
}
pub fn bli_system_num_threads_override_set(num: i32) {
    THREADS_OVERRIDE.store(num, Ordering::Relaxed);
}
pub fn bli_system_num_threads_override_get() -> i32 {
    THREADS_OVERRIDE.load(Ordering::Relaxed)
}

/* Global mutex locks. Guards are leaked into thread-local storage to keep
 * the lock/unlock pair API; unlock must be called on the same thread. */
fn global_mutexes() -> &'static [Mutex<()>; lock_type::COUNT] {
    static LOCKS: OnceLock<[Mutex<()>; lock_type::COUNT]> = OnceLock::new();
    LOCKS.get_or_init(|| std::array::from_fn(|_| Mutex::new(())))
}
thread_local! {
    static HELD_GLOBAL: std::cell::RefCell<Vec<(i32, MutexGuard<'static, ()>)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}
pub fn bli_thread_lock(lock_type_: i32) {
    let guard = global_mutexes()[lock_type_ as usize]
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    HELD_GLOBAL.with(|held| held.borrow_mut().push((lock_type_, guard)));
}
pub fn bli_thread_unlock(lock_type_: i32) {
    HELD_GLOBAL.with(|held| {
        let mut held = held.borrow_mut();
        if let Some(pos) = held.iter().rposition(|(t, _)| *t == lock_type_) {
            held.remove(pos);
        } else {
            debug_assert!(false, "unlock of global lock not held by this thread");
        }
    });
}

/// Plain mutex (upstream `ThreadMutex` + init/lock/trylock/unlock/end,
/// alloc/free become `new`/drop).
#[derive(Default)]
pub struct ThreadMutex {
    inner: Mutex<()>,
}
impl ThreadMutex {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn lock(&self) -> MutexGuard<'_, ()> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn trylock(&self) -> Option<MutexGuard<'_, ()>> {
        self.inner.try_lock().ok()
    }
}

/// Spin lock (TBB spin_mutex upstream; atomic flag + spin/yield here).
#[derive(Default)]
pub struct SpinLock {
    locked: AtomicBool,
}
impl SpinLock {
    pub const fn new() -> Self {
        Self { locked: AtomicBool::new(false) }
    }
    pub fn lock(&self) -> SpinGuard<'_> {
        let mut spins = 0u32;
        while self
            .locked
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            spins += 1;
            if spins < 128 {
                std::hint::spin_loop();
            } else {
                std::thread::yield_now();
            }
        }
        SpinGuard { spin: self }
    }
}
pub struct SpinGuard<'a> {
    spin: &'a SpinLock,
}
impl Drop for SpinGuard<'_> {
    fn drop(&mut self) {
        self.spin.locked.store(false, Ordering::Release);
    }
}

/// Read/write mutex; mode is `THREAD_LOCK_READ`/`THREAD_LOCK_WRITE`.
#[derive(Default)]
pub struct ThreadRwMutex {
    inner: RwLock<()>,
}
pub enum RwGuard<'a> {
    Read(std::sync::RwLockReadGuard<'a, ()>),
    Write(std::sync::RwLockWriteGuard<'a, ()>),
}
impl ThreadRwMutex {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn lock(&self, mode: i32) -> RwGuard<'_> {
        if mode == THREAD_LOCK_READ {
            RwGuard::Read(self.inner.read().unwrap_or_else(|e| e.into_inner()))
        } else {
            RwGuard::Write(self.inner.write().unwrap_or_else(|e| e.into_inner()))
        }
    }
}

/// Fair (ticket) mutex: granted in request order.
pub struct TicketMutex {
    state: Mutex<TicketState>,
    cond: Condvar,
}
#[derive(Default)]
struct TicketState {
    queue_head: u32,
    queue_tail: u32,
    owner: Option<std::thread::ThreadId>,
}
impl Default for TicketMutex {
    fn default() -> Self {
        Self::new()
    }
}
impl TicketMutex {
    pub fn new() -> Self {
        Self { state: Mutex::new(TicketState::default()), cond: Condvar::new() }
    }
    fn lock_inner(&self, check_recursive: bool) -> Option<TicketGuard<'_>> {
        let mut state = self.state.lock().unwrap();
        if check_recursive && state.owner == Some(std::thread::current().id()) {
            return None;
        }
        let queue_me = state.queue_tail;
        state.queue_tail = state.queue_tail.wrapping_add(1);
        while queue_me != state.queue_head {
            state = self.cond.wait(state).unwrap();
        }
        state.owner = Some(std::thread::current().id());
        Some(TicketGuard { ticket: self })
    }
    pub fn lock(&self) -> TicketGuard<'_> {
        self.lock_inner(false).expect("non-recursive check cannot fail")
    }
    /// Returns `None` if the current thread already owns the lock.
    pub fn lock_check_recursive(&self) -> Option<TicketGuard<'_>> {
        self.lock_inner(true)
    }
}
pub struct TicketGuard<'a> {
    ticket: &'a TicketMutex,
}
impl Drop for TicketGuard<'_> {
    fn drop(&mut self) {
        let mut state = self.ticket.state.lock().unwrap();
        state.queue_head = state.queue_head.wrapping_add(1);
        state.owner = None;
        self.ticket.cond.notify_all();
    }
}

/// Condition variable. Upstream waits on a caller mutex / global mutex;
/// here the wait takes the guard it releases, as `std` requires.
#[derive(Default)]
pub struct ThreadCondition {
    cond: Condvar,
}
impl ThreadCondition {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn wait<'a, T>(&self, guard: MutexGuard<'a, T>) -> MutexGuard<'a, T> {
        self.cond.wait(guard).unwrap_or_else(|e| e.into_inner())
    }
    pub fn notify_one(&self) {
        self.cond.notify_one();
    }
    pub fn notify_all(&self) {
        self.cond.notify_all();
    }
}

/* Thread work queue: priority (high > normal > low), FIFO within a
 * priority, cancellable by work id, blocking pop with nowait/timeout. */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThreadQueueWorkPriority {
    Low,
    Normal,
    High,
}
pub const BLI_THREAD_QUEUE_WORK_PRIORITY_LOW: ThreadQueueWorkPriority =
    ThreadQueueWorkPriority::Low;
pub const BLI_THREAD_QUEUE_WORK_PRIORITY_NORMAL: ThreadQueueWorkPriority =
    ThreadQueueWorkPriority::Normal;
pub const BLI_THREAD_QUEUE_WORK_PRIORITY_HIGH: ThreadQueueWorkPriority =
    ThreadQueueWorkPriority::High;

pub type WorkItem = Box<dyn Any + Send>;

struct QueueState {
    current_id: u64,
    low: VecDeque<(u64, WorkItem)>,
    normal: VecDeque<(u64, WorkItem)>,
    high: VecDeque<(u64, WorkItem)>,
    nowait: bool,
}
impl QueueState {
    fn is_empty(&self) -> bool {
        self.low.is_empty() && self.normal.is_empty() && self.high.is_empty()
    }
    fn pop(&mut self) -> Option<WorkItem> {
        for queue in [&mut self.high, &mut self.normal, &mut self.low] {
            if let Some((_, work)) = queue.pop_front() {
                return Some(work);
            }
        }
        None
    }
}

pub struct ThreadQueue {
    state: Mutex<QueueState>,
    push_cond: Condvar,
    finish_cond: Condvar,
}
impl Default for ThreadQueue {
    fn default() -> Self {
        Self::new()
    }
}
impl ThreadQueue {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(QueueState {
                current_id: 0,
                low: VecDeque::new(),
                normal: VecDeque::new(),
                high: VecDeque::new(),
                nowait: false,
            }),
            push_cond: Condvar::new(),
            finish_cond: Condvar::new(),
        }
    }
    /// Push work; returns a unique id usable for cancellation.
    pub fn push(&self, work: WorkItem, priority: ThreadQueueWorkPriority) -> u64 {
        let mut state = self.state.lock().unwrap();
        state.current_id += 1;
        let id = state.current_id;
        match priority {
            ThreadQueueWorkPriority::Low => state.low.push_back((id, work)),
            ThreadQueueWorkPriority::Normal => state.normal.push_back((id, work)),
            ThreadQueueWorkPriority::High => state.high.push_back((id, work)),
        }
        self.push_cond.notify_one();
        id
    }
    pub fn cancel_work(&self, work_id: u64) -> bool {
        let mut state = self.state.lock().unwrap();
        let mut found = false;
        // Destructure through the guard first: disjoint field borrows
        // do not split through `MutexGuard`'s `DerefMut`.
        let QueueState { low, normal, high, .. } = &mut *state;
        for queue in [low, normal, high] {
            let before = queue.len();
            queue.retain(|(id, _)| *id != work_id);
            found |= queue.len() != before;
        }
        if found && state.is_empty() {
            self.finish_cond.notify_all();
        }
        found
    }
    /// Highest-priority oldest work; blocks unless `nowait` was called.
    pub fn pop(&self) -> Option<WorkItem> {
        let mut state = self.state.lock().unwrap();
        while !state.nowait && state.is_empty() {
            state = self.push_cond.wait(state).unwrap();
        }
        let work = state.pop();
        if work.is_some() && state.is_empty() {
            self.finish_cond.notify_all();
        }
        work
    }
    pub fn pop_timeout(&self, ms: i32) -> Option<WorkItem> {
        let deadline = Instant::now() + Duration::from_millis(ms.max(0) as u64);
        let mut state = self.state.lock().unwrap();
        while !state.nowait && state.is_empty() {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            let (guard, timeout) = self.push_cond.wait_timeout(state, remaining).unwrap();
            state = guard;
            if timeout.timed_out() {
                break;
            }
        }
        let work = state.pop();
        if work.is_some() && state.is_empty() {
            self.finish_cond.notify_all();
        }
        work
    }
    pub fn len(&self) -> i32 {
        let state = self.state.lock().unwrap();
        (state.low.len() + state.normal.len() + state.high.len()) as i32
    }
    pub fn is_empty(&self) -> bool {
        self.state.lock().unwrap().is_empty()
    }
    /// Block until the queue is empty.
    pub fn wait_finish(&self) {
        let mut state = self.state.lock().unwrap();
        while !state.is_empty() {
            state = self.finish_cond.wait(state).unwrap();
        }
    }
    /// After this, pops no longer block on an empty queue.
    pub fn nowait(&self) {
        let mut state = self.state.lock().unwrap();
        state.nowait = true;
        self.push_cond.notify_all();
    }
}

/// Unique id for the calling thread (thread-local storage helper,
/// replacing the `ThreadLocal` macros).
pub fn thread_local_id() -> usize {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    thread_local! {
        static ID: usize = NEXT.fetch_add(1, Ordering::Relaxed);
    }
    ID.with(|id| *id)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn queue_priority_and_cancel() {
        let q = ThreadQueue::new();
        q.push(Box::new(1i32), ThreadQueueWorkPriority::Low);
        let cancel_id = q.push(Box::new(2i32), ThreadQueueWorkPriority::High);
        q.push(Box::new(3i32), ThreadQueueWorkPriority::Normal);
        assert_eq!(q.len(), 3);
        assert!(q.cancel_work(cancel_id));
        assert_eq!(*q.pop().unwrap().downcast::<i32>().unwrap(), 3);
        assert_eq!(*q.pop().unwrap().downcast::<i32>().unwrap(), 1);
        q.nowait();
        assert!(q.pop().is_none());
        assert!(q.is_empty());
    }
    #[test]
    fn ticket_fair_and_recursive_check() {
        let t = TicketMutex::new();
        let guard = t.lock();
        assert!(t.lock_check_recursive().is_none());
        drop(guard);
        assert!(t.lock_check_recursive().is_some());
    }
    #[test]
    fn counts() {
        assert!((1..=BLENDER_MAX_THREADS).contains(&bli_system_thread_count()));
        bli_threadapi_init();
        assert_eq!(bli_thread_is_main(), 1);
    }
}
