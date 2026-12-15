//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_anim_visualization.h` (commit 7d892b4e).
//! Animation visualization settings and motion paths.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_anim_visualization.h";
pub const ORIGINAL_LINES: u32 = 90;
pub const STATUS: &str = "written-partial: bAnimVizSettings/bMotionPath reduced to settings+points; GPU batch/vbo handles opaque, blend IO is byte-level placeholder";

/// Animation visualization settings (DNA `bAnimVizSettings`, reduced).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BAnimVizSettings {
    pub ghost_sf: i32, pub ghost_ef: i32, pub ghost_bc: i32, pub ghost_ac: i32,
    pub path_sf: i32, pub path_ef: i32, pub path_bc: i32, pub path_ac: i32,
    pub path_step: i32, pub recalc: i32,
}
impl Default for BAnimVizSettings {
    fn default() -> Self {
        Self { ghost_sf: 1, ghost_ef: 250, ghost_bc: 10, ghost_ac: 10,
               path_sf: 1, path_ef: 250, path_bc: 10, path_ac: 10, path_step: 1, recalc: 0 }
    }
}
pub mod animviz {
    use super::BAnimVizSettings;
    pub fn settings_init(avs: &mut BAnimVizSettings) { *avs = BAnimVizSettings::default(); }
}

/// Opaque GPU handles (upstream `gpu::Batch` / `gpu::VertBuf`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuBatch(pub usize);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuVertBuf(pub usize);

pub mod motionpath {
    use super::{GpuBatch, GpuVertBuf};
    /// Motion-path runtime data.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct Runtime {
        /// World-space point shown during transforming so the user sees
        /// their transform delta; also shown for pose bones when a
        /// parent bone is transformed.
        pub preview_location: [f32; 3],
        pub show_preview: bool,
        pub batch_preview: Option<GpuBatch>,
        pub vbo_preview: Option<GpuVertBuf>,
    }
    /// One cached motion-path point.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct BMotionPathVert { pub co: [f32; 3], pub frame: i32 }
    /// Cached motion path for an object or pose bone.
    #[derive(Clone, Debug, Default)]
    pub struct BMotionPath {
        pub points: Vec<BMotionPathVert>,
        pub start_frame: i32,
        pub end_frame: i32,
        pub runtime: Runtime,
    }
    #[derive(Clone, Debug, Default)]
    pub struct ReportList { pub messages: Vec<String> }
    #[derive(Clone, Debug, Default)]
    pub struct Scene { pub frame_current: i32 }
    #[derive(Clone, Debug, Default)]
    pub struct Object { pub name: String, pub mpath: Option<Box<BMotionPath>> }
    #[derive(Clone, Debug, Default)]
    pub struct BPoseChannel { pub name: String, pub mpath: Option<Box<BMotionPath>> }

    pub fn copy(mpath_src: &BMotionPath) -> BMotionPath {
        let mut out = mpath_src.clone();
        out.runtime.batch_preview = None;
        out.runtime.vbo_preview = None;
        out
    }
    pub fn free_cache(mpath: &mut BMotionPath) {
        mpath.runtime.batch_preview = None;
        mpath.runtime.vbo_preview = None;
        mpath.runtime.show_preview = false;
    }
    pub fn free(_mpath: BMotionPath) {}
    /// Ensure a motion path exists on the pose channel (or object when
    /// no channel), creating an empty one spanning the scene frame.
    pub fn ensure<'a>(_reports: &mut ReportList, scene: &Scene, ob: &'a mut Object,
                      pchan: Option<&'a mut BPoseChannel>) -> &'a mut BMotionPath {
        let slot = match pchan { Some(p) => &mut p.mpath, None => &mut ob.mpath };
        slot.get_or_insert_with(|| Box::new(BMotionPath {
            start_frame: scene.frame_current, end_frame: scene.frame_current, ..Default::default()
        }))
    }
    /// Serialize points as little-endian f32 triples + frame (placeholder
    /// for BlendWriter struct writing).
    pub fn blend_write(mpath: &BMotionPath) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&mpath.start_frame.to_le_bytes());
        out.extend_from_slice(&mpath.end_frame.to_le_bytes());
        for p in &mpath.points {
            for c in p.co { out.extend_from_slice(&c.to_le_bytes()); }
            out.extend_from_slice(&p.frame.to_le_bytes());
        }
        out
    }
    pub fn blend_read_data(data: &[u8], mpath: &mut BMotionPath) {
        let rd = |o: usize| i32::from_le_bytes(data[o..o + 4].try_into().unwrap_or([0; 4]));
        if data.len() < 8 { return; }
        mpath.start_frame = rd(0);
        mpath.end_frame = rd(4);
        mpath.points.clear();
        let mut o = 8;
        while o + 16 <= data.len() {
            let co = [0, 1, 2].map(|i| f32::from_le_bytes(data[o + i * 4..o + i * 4 + 4].try_into().unwrap()));
            mpath.points.push(BMotionPathVert { co, frame: rd(o + 12) });
            o += 16;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::motionpath::*;
    use super::*;
    #[test]
    fn settings_and_path_io() {
        let mut avs = BAnimVizSettings { path_step: 9, ..Default::default() };
        animviz::settings_init(&mut avs);
        assert_eq!(avs.path_step, 1);
        let mut reports = ReportList::default();
        let scene = Scene { frame_current: 12 };
        let mut ob = Object::default();
        let mp = ensure(&mut reports, &scene, &mut ob, None);
        mp.points.push(BMotionPathVert { co: [1.0, 2.0, 3.0], frame: 12 });
        let bytes = blend_write(mp);
        let mut back = BMotionPath::default();
        blend_read_data(&bytes, &mut back);
        assert_eq!(back.points.len(), 1);
        assert_eq!(back.start_frame, 12);
    }
}
