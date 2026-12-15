//! Rust port of `extern/audaspace/plugins/pipewire/PipeWireSymbols.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/pipewire/PipeWireSymbols.h";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";

/// Symbol table for dynamically loaded library functions (PIPEWIRE_SYMBOL list).
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct Symbol{pub name:&'static str,pub group:&'static str}
pub const SYMBOLS:&[Symbol]=&[
 Symbol{name:"pw_init",group:"core"},
 Symbol{name:"pw_deinit",group:"core"},
 Symbol{name:"pw_properties_new",group:"properties"},
 Symbol{name:"pw_properties_setf",group:"properties"},
 Symbol{name:"pw_stream_connect",group:"stream"},
 Symbol{name:"pw_stream_destroy",group:"stream"},
 Symbol{name:"pw_stream_get_nsec",group:"stream"},
 Symbol{name:"pw_stream_get_time_n",group:"stream"},
 Symbol{name:"pw_stream_new_simple",group:"stream"},
 Symbol{name:"pw_stream_queue_buffer",group:"stream"},
 Symbol{name:"pw_stream_dequeue_buffer",group:"stream"},
 Symbol{name:"pw_stream_set_active",group:"stream"},
 Symbol{name:"pw_stream_flush",group:"stream"},
 Symbol{name:"pw_thread_loop_destroy",group:"loop"},
 Symbol{name:"pw_thread_loop_get_loop",group:"loop"},
 Symbol{name:"pw_thread_loop_lock",group:"loop"},
 Symbol{name:"pw_thread_loop_unlock",group:"loop"},
 Symbol{name:"pw_thread_loop_new",group:"loop"},
 Symbol{name:"pw_thread_loop_start",group:"loop"},
 Symbol{name:"pw_thread_loop_stop",group:"loop"},
 Symbol{name:"pw_check_library_version",group:"core"},
];
pub fn symbol_names()->Vec<&'static str>{SYMBOLS.iter().map(|s|s.name).collect()}
pub fn find(name:&str)->Option<&'static Symbol>{SYMBOLS.iter().find(|s|s.name==name)}
pub fn in_group(group:&str)->Vec<&'static str>{SYMBOLS.iter().filter(|s|s.group==group).map(|s|s.name).collect()}
/// Names missing from a resolved set; loader fails if any required symbol is absent.
pub fn missing<'a>(resolved:&[&'a str])->Vec<&'static str>{SYMBOLS.iter()
 .filter(|s|!resolved.contains(&s.name)).map(|s|s.name).collect()}
#[cfg(test)] mod tests{use super::*;#[test] fn table(){assert!(!SYMBOLS.is_empty());
 assert!(find(SYMBOLS[0].name).is_some());assert_eq!(missing(&symbol_names()).len(),0);
 assert_eq!(missing(&[]).len(),SYMBOLS.len());}}
