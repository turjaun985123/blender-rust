//! Basic sound playback with aud Device/Sound/Handle.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/aud.0.py";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written-partial: aud Device/Sound/Handle audio playback (sequence over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct Sound{ pub path:String, pub buffered:bool }
impl Sound{ pub fn new(path:&str)->Self{Self{path:path.into(),buffered:false}}
    pub fn cache(&self)->Self{Self{path:self.path.clone(),buffered:true}} }
#[derive(Clone,Debug,PartialEq)] pub struct Handle{ pub sound:Sound, pub playing:bool }
impl Handle{ pub fn stop(&mut self){self.playing=false;} }
#[derive(Clone,Debug,Default)] pub struct Device;
impl Device{ pub fn play(&self,sound:&Sound)->Handle{
    Handle{sound:sound.clone(),playing:true} } }
pub fn example()->(Handle,Handle){
    let device=Device; let sound=Sound::new("music.ogg");
    let mut handle=device.play(&sound);
    let sound_buffered=sound.cache();
    let mut handle_buffered=device.play(&sound_buffered);
    handle.stop(); handle_buffered.stop(); (handle,handle_buffered) }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn plays_then_stops(){ let (a,b)=example();
        assert!(!a.playing && !b.playing); assert!(b.sound.buffered); } }
