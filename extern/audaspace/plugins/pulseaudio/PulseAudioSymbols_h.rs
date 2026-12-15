//! Rust port of `extern/audaspace/plugins/pulseaudio/PulseAudioSymbols.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/pulseaudio/PulseAudioSymbols.h";
pub const ORIGINAL_LINES: u32 = 53;
pub const STATUS: &str = "written";

/// Symbol table for dynamically loaded library functions (PULSEAUDIO_SYMBOL list).
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct Symbol{pub name:&'static str,pub group:&'static str}
pub const SYMBOLS:&[Symbol]=&[
 Symbol{name:"pa_context_connect",group:"context"},
 Symbol{name:"pa_context_disconnect",group:"context"},
 Symbol{name:"pa_context_get_state",group:"context"},
 Symbol{name:"pa_context_new",group:"context"},
 Symbol{name:"pa_context_set_state_callback",group:"context"},
 Symbol{name:"pa_context_unref",group:"context"},
 Symbol{name:"pa_stream_begin_write",group:"stream"},
 Symbol{name:"pa_stream_connect_playback",group:"stream"},
 Symbol{name:"pa_stream_cork",group:"stream"},
 Symbol{name:"pa_stream_flush",group:"stream"},
 Symbol{name:"pa_stream_get_state",group:"stream"},
 Symbol{name:"pa_stream_get_time",group:"stream"},
 Symbol{name:"pa_stream_is_corked",group:"stream"},
 Symbol{name:"pa_stream_new",group:"stream"},
 Symbol{name:"pa_stream_set_buffer_attr",group:"stream"},
 Symbol{name:"pa_stream_set_underflow_callback",group:"stream"},
 Symbol{name:"pa_stream_set_write_callback",group:"stream"},
 Symbol{name:"pa_stream_write",group:"stream"},
 Symbol{name:"pa_mainloop_free",group:"mainloop"},
 Symbol{name:"pa_mainloop_get_api",group:"mainloop"},
 Symbol{name:"pa_mainloop_new",group:"mainloop"},
 Symbol{name:"pa_mainloop_iterate",group:"mainloop"},
 Symbol{name:"pa_mainloop_prepare",group:"mainloop"},
 Symbol{name:"pa_mainloop_poll",group:"mainloop"},
 Symbol{name:"pa_mainloop_dispatch",group:"mainloop"},
 Symbol{name:"pa_threaded_mainloop_free",group:"threaded"},
 Symbol{name:"pa_threaded_mainloop_get_api",group:"threaded"},
 Symbol{name:"pa_threaded_mainloop_lock",group:"threaded"},
 Symbol{name:"pa_threaded_mainloop_new",group:"threaded"},
 Symbol{name:"pa_threaded_mainloop_signal",group:"threaded"},
 Symbol{name:"pa_threaded_mainloop_start",group:"threaded"},
 Symbol{name:"pa_threaded_mainloop_stop",group:"threaded"},
 Symbol{name:"pa_threaded_mainloop_unlock",group:"threaded"},
 Symbol{name:"pa_threaded_mainloop_wait",group:"threaded"},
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
