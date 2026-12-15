//! Rust port of `extern/audaspace/plugins/jack/JackSymbols.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/jack/JackSymbols.h";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written";

/// Symbol table for dynamically loaded library functions (JACK_SYMBOL list).
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct Symbol{pub name:&'static str,pub group:&'static str}
pub const SYMBOLS:&[Symbol]=&[
 Symbol{name:"jack_frames_since_cycle_start",group:"transport"},
 Symbol{name:"jack_transport_query",group:"transport"},
 Symbol{name:"jack_transport_locate",group:"transport"},
 Symbol{name:"jack_transport_start",group:"transport"},
 Symbol{name:"jack_transport_stop",group:"transport"},
 Symbol{name:"jack_ringbuffer_reset",group:"ringbuffer"},
 Symbol{name:"jack_ringbuffer_write",group:"ringbuffer"},
 Symbol{name:"jack_ringbuffer_write_space",group:"ringbuffer"},
 Symbol{name:"jack_ringbuffer_write_advance",group:"ringbuffer"},
 Symbol{name:"jack_ringbuffer_read",group:"ringbuffer"},
 Symbol{name:"jack_ringbuffer_create",group:"ringbuffer"},
 Symbol{name:"jack_ringbuffer_free",group:"ringbuffer"},
 Symbol{name:"jack_ringbuffer_read_space",group:"ringbuffer"},
 Symbol{name:"jack_set_sync_callback",group:"client"},
 Symbol{name:"jack_port_get_buffer",group:"port"},
 Symbol{name:"jack_client_open",group:"client"},
 Symbol{name:"jack_set_process_callback",group:"client"},
 Symbol{name:"jack_on_shutdown",group:"client"},
 Symbol{name:"jack_port_register",group:"port"},
 Symbol{name:"jack_client_close",group:"client"},
 Symbol{name:"jack_get_sample_rate",group:"client"},
 Symbol{name:"jack_get_buffer_size",group:"client"},
 Symbol{name:"jack_activate",group:"client"},
 Symbol{name:"jack_get_ports",group:"port"},
 Symbol{name:"jack_port_name",group:"port"},
 Symbol{name:"jack_connect",group:"port"},
 Symbol{name:"jack_free",group:"util"},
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
