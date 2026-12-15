//! Rust conversion of upstream Blender file `intern/cycles/util/system.cpp`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/system.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 312;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Windows/macOS CPU brand and RAM queries, RLIMIT raising";

pub fn system_console_width()->i32{
 std::env::var("COLUMNS").ok().and_then(|v|v.parse().ok()).unwrap_or(80)}
pub fn system_cpu_brand_string()->String{
 #[cfg(target_os="linux")]{
  if let Ok(info)=std::fs::read_to_string("/proc/cpuinfo"){
   for line in info.lines(){if line.starts_with("model name"){
    if let Some((_,v))=line.split_once(':'){return v.trim().into();}}}}}
 #[cfg(target_arch="x86_64")] { return "x86_64".into(); }
 #[cfg(target_arch="aarch64")] { return "aarch64".into(); }
 #[allow(unreachable_code)] "unknown".into()}
pub fn system_cpu_bits()->i32{(std::mem::size_of::<usize>()*8) as i32}
pub fn system_cpu_support_sse42()->bool{
 #[cfg(target_arch="x86_64")] { std::is_x86_feature_detected!("sse4.2") }
 #[cfg(not(target_arch="x86_64"))] { false }}
pub fn system_cpu_support_avx2()->bool{
 #[cfg(target_arch="x86_64")] { std::is_x86_feature_detected!("avx2") }
 #[cfg(not(target_arch="x86_64"))] { false }}
pub fn system_physical_ram()->usize{
 #[cfg(target_os="linux")]{
  if let Ok(info)=std::fs::read_to_string("/proc/meminfo"){
   for line in info.lines(){if line.starts_with("MemTotal:"){
    let kb:usize=line.split_whitespace().nth(1).and_then(|v|v.parse().ok()).unwrap_or(0);
    return kb*1024;}}}}
 0}
pub fn system_self_process_id()->u64{std::process::id() as u64}
pub fn system_max_open_files()->usize{
 #[cfg(target_os="linux")]{
  if let Ok(limits)=std::fs::read_to_string("/proc/self/limits"){
   for line in limits.lines(){if line.starts_with("Max open files"){
    if let Some(v)=line.split_whitespace().nth(3){return v.parse().unwrap_or(0);}}}}}
 1024}
pub fn system_max_open_files_ensure(){ /* Raising RLIMIT_NOFILE needs libc FFI; omitted. */ }
pub fn system_num_threads()->usize{std::thread::available_parallelism().map(|n|n.get()).unwrap_or(1)}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){assert!(system_cpu_bits()>=32);
 assert!(system_self_process_id()>0);assert!(system_console_width()>0);}}
