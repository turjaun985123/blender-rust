//! Proxy rebuild / enable operators over strip stand-ins.
//! Proxy size and build-flag values verified against DNA_sequence_types.h.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_proxy.cc";
pub const ORIGINAL_LINES: u32 = 251;
pub const STATUS: &str = "written-partial: background proxy build job, file IO and invoke dialogs omitted; size selection and strip flag logic complete";

pub const SEQ_PROXY_IMAGE_SIZE_NONE: u32 = 0;
pub const SEQ_PROXY_IMAGE_SIZE_25: u32 = 1 << 0;
pub const SEQ_PROXY_IMAGE_SIZE_50: u32 = 1 << 1;
pub const SEQ_PROXY_IMAGE_SIZE_75: u32 = 1 << 2;
pub const SEQ_PROXY_IMAGE_SIZE_100: u32 = 1 << 3;
pub const SEQ_PROXY_BUILD_FLAG_NONE: u32 = 0;
pub const SEQ_PROXY_SKIP_EXISTING: u32 = 1;
// DNA strip types relevant here.
pub const STRIP_TYPE_IMAGE: i32 = 0;
pub const STRIP_TYPE_MOVIE: i32 = 3;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Strip {
    pub name: String, pub strip_type: i32, pub selected: bool,
    pub proxy_sizes: u32, pub use_proxy: bool, pub has_proxy_data: bool,
}
impl Strip {
    pub fn supports_proxy(&self) -> bool {
        matches!(self.strip_type, STRIP_TYPE_IMAGE | STRIP_TYPE_MOVIE)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProxyOptions {
    pub proxy_25: bool, pub proxy_50: bool, pub proxy_75: bool,
    pub proxy_100: bool, pub overwrite: bool,
}
impl ProxyOptions {
    pub fn size_mask(&self) -> u32 {
        let mut m = SEQ_PROXY_IMAGE_SIZE_NONE;
        if self.proxy_25 { m |= SEQ_PROXY_IMAGE_SIZE_25; }
        if self.proxy_50 { m |= SEQ_PROXY_IMAGE_SIZE_50; }
        if self.proxy_75 { m |= SEQ_PROXY_IMAGE_SIZE_75; }
        if self.proxy_100 { m |= SEQ_PROXY_IMAGE_SIZE_100; }
        m
    }
    pub fn build_flags(&self) -> u32 {
        if self.overwrite { SEQ_PROXY_BUILD_FLAG_NONE } else { SEQ_PROXY_SKIP_EXISTING }
    }
    pub fn any_size(&self) -> bool { self.size_mask() != 0 }
}
/// Strips that would be queued for a proxy build.
pub fn proxy_build_queue(strips: &[Strip]) -> Vec<usize> {
    strips.iter().enumerate()
        .filter(|(_, s)| s.selected && s.supports_proxy())
        .map(|(i, _)| i).collect()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled }
/// Enable chosen proxy sizes on selected movie/image strips.
pub fn sequencer_enable_proxies_exec(strips: &mut [Strip], opts: ProxyOptions) -> OpStatus {
    let mask = opts.size_mask();
    let mut changed = false;
    for s in strips.iter_mut().filter(|s| s.selected && s.supports_proxy()) {
        s.proxy_sizes |= mask;
        s.use_proxy = mask != 0;
        s.has_proxy_data = true;
        changed = true;
    }
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
/// Rebuild requests the same selection; returns queued strip indices.
pub fn sequencer_rebuild_proxy_exec(strips: &[Strip]) -> (OpStatus, Vec<usize>) {
    let q = proxy_build_queue(strips);
    if q.is_empty() { (OpStatus::Cancelled, q) } else { (OpStatus::Finished, q) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str, pub description: &'static str,
    pub poll: &'static str, pub flag: &'static str, pub properties: &'static [&'static str],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "SEQUENCER_OT_rebuild_proxy", name: "Rebuild Proxy",
        description: "Rebuild all selected proxies", poll: "sequencer_edit_poll",
        flag: "OPTYPE_REGISTER", properties: &[] },
    OperatorDef { idname: "SEQUENCER_OT_enable_proxies", name: "Set Selected Strip Proxies",
        description: "Enable selected proxies on all selected Movie and Image strips",
        poll: "sequencer_edit_poll", flag: "OPTYPE_REGISTER",
        properties: &["proxy_25:bool", "proxy_50:bool", "proxy_75:bool", "proxy_100:bool", "overwrite:bool"] },
];
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enable_and_queue() {
        let mut strips = vec![
            Strip { strip_type: STRIP_TYPE_MOVIE, selected: true, ..Default::default() },
            Strip { strip_type: 4, selected: true, ..Default::default() },
        ];
        let opts = ProxyOptions { proxy_25: true, proxy_100: true, ..Default::default() };
        assert_eq!(opts.size_mask(), 0b1001);
        assert_eq!(sequencer_enable_proxies_exec(&mut strips, opts), OpStatus::Finished);
        assert!(strips[0].use_proxy && !strips[1].use_proxy);
        assert_eq!(proxy_build_queue(&strips), vec![0]);
    }
}
