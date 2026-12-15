//! Rust port of upstream Blender file `source/blender/blenlib/BLI_subprocess.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_subprocess.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 157;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Subprocess creation and inter-process communication: spawning another
//! instance of the current executable, POSIX shared memory, and named
//! semaphores. Supported upstream on Windows and Linux only
//! (`BLI_SUBPROCESS_SUPPORT`).
//!
//! Omissions: Windows handles are not implemented (Linux/POSIX only, via
//! direct libc FFI declarations since no crates are available); on other
//! platforms the types exist but creation fails. Shared memory/semaphores
//! have no built-in synchronization, exactly as upstream warns.

/// Whether subprocess support exists on this platform.
pub const BLI_SUBPROCESS_SUPPORT: bool = cfg!(any(windows, target_os = "linux"));

use std::process::{Child, Command};

/// Subprocess of the current executable (`BlenderSubprocess`).
/// Destruction does not kill the child, matching upstream.
pub struct BlenderSubprocess {
    child: Option<Child>,
}

impl Default for BlenderSubprocess {
    fn default() -> Self {
        Self::new()
    }
}

impl BlenderSubprocess {
    pub fn new() -> Self {
        Self { child: None }
    }
    /// Spawn the current executable with `args` (not including argv[0]).
    /// Args may only contain alphanumerics, `_` and `-` (upstream safety
    /// measure). Must not be called again after success.
    pub fn create(&mut self, args: &[&str]) -> bool {
        if self.child.is_some() || !BLI_SUBPROCESS_SUPPORT {
            return false;
        }
        let valid = args
            .iter()
            .all(|a| a.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'));
        if !valid {
            return false;
        }
        let exe = match std::env::current_exe() {
            Ok(p) => p,
            Err(_) => return false,
        };
        match Command::new(exe).args(args).spawn() {
            Ok(child) => {
                self.child = Some(child);
                true
            }
            Err(_) => false,
        }
    }
    /// True while the subprocess runs; false if creation failed/finished.
    pub fn is_running(&mut self) -> bool {
        match self.child.as_mut() {
            Some(child) => matches!(child.try_wait(), Ok(None)),
            None => false,
        }
    }
    pub fn id(&self) -> Option<u32> {
        self.child.as_ref().map(|c| c.id())
    }
}

#[cfg(target_os = "linux")]
mod posix {
    use std::ffi::{c_char, c_int, c_uint, c_void, CString};
    // Minimal libc declarations (no crates in this wave).
    extern "C" {
        fn shm_open(name: *const c_char, oflag: c_int, mode: c_uint) -> c_int;
        fn shm_unlink(name: *const c_char) -> c_int;
        fn ftruncate(fd: c_int, length: i64) -> c_int;
        fn mmap(
            addr: *mut c_void,
            length: usize,
            prot: c_int,
            flags: c_int,
            fd: c_int,
            offset: i64,
        ) -> *mut c_void;
        fn munmap(addr: *mut c_void, length: usize) -> c_int;
        fn close(fd: c_int) -> c_int;
        fn sem_open(name: *const c_char, oflag: c_int, mode: c_uint, value: c_uint) -> *mut c_void;
        fn sem_close(sem: *mut c_void) -> c_int;
        fn sem_unlink(name: *const c_char) -> c_int;
        fn sem_post(sem: *mut c_void) -> c_int;
        fn sem_wait(sem: *mut c_void) -> c_int;
        fn sem_trywait(sem: *mut c_void) -> c_int;
        fn sem_timedwait(sem: *mut c_void, abs_timeout: *const Timespec) -> c_int;
        fn clock_gettime(clk: c_int, ts: *mut Timespec) -> c_int;
    }
    #[repr(C)]
    struct Timespec {
        tv_sec: i64,
        tv_nsec: i64,
    }
    const O_CREAT: c_int = 0o100;
    const O_RDWR: c_int = 0o2;
    const O_EXCL: c_int = 0o200;
    const PROT_READ: c_int = 1;
    const PROT_WRITE: c_int = 2;
    const MAP_SHARED: c_int = 1;
    const CLOCK_REALTIME: c_int = 0;

    fn posix_name(name: &str) -> Option<CString> {
        // POSIX names must start with '/' and contain no other '/'.
        let cleaned: String = name.chars().map(|c| if c == '/' { '_' } else { c }).collect();
        CString::new(format!("/{cleaned}")).ok()
    }

    pub struct SharedMemoryImpl {
        name: CString,
        fd: c_int,
        data: *mut u8,
        size: usize,
        is_owner: bool,
    }
    // SAFETY: the mapping is process-wide; synchronization between
    // processes/threads is the caller's job, as upstream documents.
    unsafe impl Send for SharedMemoryImpl {}
    unsafe impl Sync for SharedMemoryImpl {}

    impl SharedMemoryImpl {
        pub fn new(name: &str, size: usize, is_owner: bool) -> Option<Self> {
            let cname = posix_name(name)?;
            // SAFETY: cname is a valid NUL-terminated POSIX name.
            let fd = unsafe {
                shm_open(
                    cname.as_ptr(),
                    O_RDWR | if is_owner { O_CREAT } else { 0 },
                    0o600,
                )
            };
            if fd < 0 {
                return None;
            }
            // SAFETY: fd is a fresh shm object.
            unsafe {
                if is_owner {
                    ftruncate(fd, size as i64);
                }
                let ptr = mmap(
                    std::ptr::null_mut(),
                    size,
                    PROT_READ | PROT_WRITE,
                    MAP_SHARED,
                    fd,
                    0,
                );
                if ptr as isize == -1 {
                    close(fd);
                    return None;
                }
                Some(Self { name: cname, fd, data: ptr as *mut u8, size, is_owner })
            }
        }
        pub fn data(&self) -> *mut u8 {
            self.data
        }
        pub fn size(&self) -> usize {
            self.size
        }
    }
    impl Drop for SharedMemoryImpl {
        fn drop(&mut self) {
            // SAFETY: data/size/fd came from mmap/shm_open above.
            unsafe {
                munmap(self.data as *mut c_void, self.size);
                close(self.fd);
                if self.is_owner {
                    shm_unlink(self.name.as_ptr());
                }
            }
        }
    }

    pub struct SharedSemaphoreImpl {
        name: CString,
        sem: *mut c_void,
        is_owner: bool,
    }
    // SAFETY: POSIX semaphores are thread/process safe by design.
    unsafe impl Send for SharedSemaphoreImpl {}
    unsafe impl Sync for SharedSemaphoreImpl {}

    impl SharedSemaphoreImpl {
        pub fn new(name: &str, is_owner: bool) -> Option<Self> {
            let cname = posix_name(name)?;
            // SAFETY: valid name; initial value 0 when creating.
            let sem = unsafe { sem_open(cname.as_ptr(), O_CREAT, 0o600, 0) };
            if sem as isize == -1 || sem.is_null() {
                return None;
            }
            let _ = O_EXCL;
            Some(Self { name: cname, sem, is_owner })
        }
        pub fn increment(&self) {
            // SAFETY: sem is a live semaphore handle.
            unsafe { sem_post(self.sem) };
        }
        pub fn decrement(&self) {
            // SAFETY: as above; blocks until value > 0.
            unsafe { sem_wait(self.sem) };
        }
        pub fn try_decrement(&self, wait_ms: i32) -> bool {
            // SAFETY: as above.
            unsafe {
                if wait_ms <= 0 {
                    sem_trywait(self.sem) == 0
                } else {
                    let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
                    clock_gettime(CLOCK_REALTIME, &mut ts);
                    ts.tv_sec += (wait_ms / 1000) as i64;
                    ts.tv_nsec += (wait_ms % 1000) as i64 * 1_000_000;
                    if ts.tv_nsec >= 1_000_000_000 {
                        ts.tv_sec += 1;
                        ts.tv_nsec -= 1_000_000_000;
                    }
                    sem_timedwait(self.sem, &ts) == 0
                }
            }
        }
    }
    impl Drop for SharedSemaphoreImpl {
        fn drop(&mut self) {
            // SAFETY: handle from sem_open; owner unlinks the name.
            unsafe {
                sem_close(self.sem);
                if self.is_owner {
                    sem_unlink(self.name.as_ptr());
                }
            }
        }
    }
}

/// Shared memory block readable/writable by multiple processes.
/// `name` should be unique across processes (include the owner PID);
/// only the first creator passes `is_owner = true`. On Linux the memory
/// becomes invalid for everyone after the owner is dropped.
pub struct SharedMemory {
    #[cfg(target_os = "linux")]
    inner: Option<posix::SharedMemoryImpl>,
    size: usize,
}

impl SharedMemory {
    pub fn new(name: String, size: usize, is_owner: bool) -> Self {
        #[cfg(target_os = "linux")]
        {
            let inner = posix::SharedMemoryImpl::new(&name, size, is_owner);
            Self { size: if inner.is_some() { size } else { 0 }, inner }
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (name, is_owner);
            Self { size: 0 }
        }
    }
    /// Pointer to the block; null when creation failed. No synchronization
    /// is provided — use [`SharedSemaphore`].
    pub fn get_data(&mut self) -> *mut u8 {
        #[cfg(target_os = "linux")]
        {
            self.inner.as_ref().map(|i| i.data()).unwrap_or(std::ptr::null_mut())
        }
        #[cfg(not(target_os = "linux"))]
        {
            std::ptr::null_mut()
        }
    }
    pub fn get_size(&self) -> usize {
        self.size
    }
    pub fn is_valid(&self) -> bool {
        self.size > 0
    }
}

/// Named semaphore usable across processes. `is_owner` should be true
/// only for the last process that needs it.
pub struct SharedSemaphore {
    #[cfg(target_os = "linux")]
    inner: Option<posix::SharedSemaphoreImpl>,
}

impl SharedSemaphore {
    pub fn new(name: String, is_owner: bool) -> Self {
        #[cfg(target_os = "linux")]
        {
            Self { inner: posix::SharedSemaphoreImpl::new(&name, is_owner) }
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (name, is_owner);
            Self {}
        }
    }
    pub fn increment(&self) {
        #[cfg(target_os = "linux")]
        if let Some(inner) = &self.inner {
            inner.increment();
        }
    }
    /// Blocks until the value is greater than 0.
    pub fn decrement(&self) {
        #[cfg(target_os = "linux")]
        if let Some(inner) = &self.inner {
            inner.decrement();
        }
    }
    /// Try to decrement, waiting up to `wait_ms` milliseconds.
    pub fn try_decrement(&self, wait_ms: i32) -> bool {
        #[cfg(target_os = "linux")]
        {
            self.inner.as_ref().map(|i| i.try_decrement(wait_ms)).unwrap_or(false)
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = wait_ms;
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arg_validation() {
        let mut sub = BlenderSubprocess::new();
        assert!(!sub.is_running());
        // Invalid characters are rejected without spawning.
        assert!(!sub.create(&["bad;arg"]));
        assert!(!sub.create(&["has space"]));
        assert!(!sub.is_running());
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn shared_memory_and_semaphore() {
        let name = format!("blender-rust-test-{}", std::process::id());
        let mut mem = SharedMemory::new(name.clone(), 64, true);
        assert!(mem.is_valid());
        assert_eq!(mem.get_size(), 64);
        let ptr = mem.get_data();
        assert!(!ptr.is_null());
        // SAFETY: 64-byte mapping owned by `mem`.
        unsafe { ptr.write(0xAB) };
        let mut mem2 = SharedMemory::new(name, 64, false);
        // SAFETY: same mapping.
        assert_eq!(unsafe { mem2.get_data().read() }, 0xAB);
        let sem_name = format!("blender-rust-sem-{}", std::process::id());
        let sem = SharedSemaphore::new(sem_name, true);
        assert!(!sem.try_decrement(0));
        sem.increment();
        assert!(sem.try_decrement(0));
        assert!(!sem.try_decrement(10));
    }
}
