//! Rust port of upstream Blender file `intern/libmv/libmv/threading/threading.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Threading aliases: upstream maps mutex/scoped_lock/
//! condition_variable to std:: equivalents (C++11 required).

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/threading/threading.h";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written";

pub type Mutex<T> = std::sync::Mutex<T>;
pub type ScopedLock<'a, T> = std::sync::MutexGuard<'a, T>;
pub type ConditionVariable = std::sync::Condvar;
/// Lock helper mirroring `scoped_lock lock(mutex);`.
pub fn scoped_lock<T>(mutex: &Mutex<T>) -> ScopedLock<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mutex_and_condvar_aliases_work() {
        let m = Mutex::new(41);
        { let mut g = scoped_lock(&m); *g += 1; }
        assert_eq!(*scoped_lock(&m), 42);
        let _cv = ConditionVariable::new();
    }
}
