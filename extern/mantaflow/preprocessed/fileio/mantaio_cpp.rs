//! MantaFlow generic load/save dispatch (`fileio/mantaio.cpp`): routes
//! by file extension to the raw/uni/vol/vdb/npz/txt codecs.
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/fileio/mantaio.cpp";
pub const ORIGINAL_LINES: u32 = 167;
pub const STATUS: &str =
    "written-partial: generated Python wrappers unported; codec bodies \
     live in the iogrids/iovdb ports behind the handler trait";
/// Formats the dispatch understands (by extension).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileFormat { Raw, Uni, Vol, Vdb, Npz, Txt }
impl FileFormat {
    pub fn from_name(name: &str) -> Result<Self, String> {
        let dot = name.rfind('.')
            .ok_or_else(|| format!("file '{name}' does not have an extension"))?;
        match &name[dot..] {
            ".raw" => Ok(Self::Raw),
            ".uni" => Ok(Self::Uni),
            ".vol" => Ok(Self::Vol),
            ".vdb" => Ok(Self::Vdb),
            ".npz" => Ok(Self::Npz),
            ".txt" => Ok(Self::Txt),
            _ => Err(format!("file '{name}' filetype not supported")),
        }
    }
}
pub const COMPRESSION_NONE: i32 = 0;
pub const COMPRESSION_ZIP: i32 = 1;
pub const COMPRESSION_BLOSC: i32 = 2;
pub const PRECISION_FULL: i32 = 0;
pub const PRECISION_HALF: i32 = 1;
/// One object handed to load/save (upstream `PbClass*` list entry).
#[derive(Clone, Debug, PartialEq)]
pub struct IoObject {
    pub type_name: String,
    pub name: String,
}
impl IoObject {
    pub fn new(type_name: &str, name: &str) -> Self {
        Self { type_name: type_name.to_string(), name: name.to_string() }
    }
}
/// Upstream `save` options with upstream defaults.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SaveOptions {
    pub world_size: f32,
    pub skip_deleted_parts: bool,
    pub compression: i32,
    pub precision_half: bool,
    pub precision: i32,
    pub clip: f32,
    pub has_clip_grid: bool,
    pub meta: bool,
}
impl Default for SaveOptions {
    fn default() -> Self {
        Self { world_size: 1.0, skip_deleted_parts: false,
               compression: COMPRESSION_ZIP, precision_half: true,
               precision: PRECISION_HALF, clip: 1e-4,
               has_clip_grid: false, meta: false }
    }
}
impl SaveOptions {
    /// Deprecated `precisionHalf=false` handling from upstream `save`:
    /// warns and forces half precision for backwards compatibility.
    pub fn normalize(&mut self) -> Option<&'static str> {
        if !self.precision_half {
            self.precision = PRECISION_HALF;
            Some("Warning: precisionHalf argument is deprecated. \
                  Please use precision level instead")
        } else {
            None
        }
    }
}
/// Codec handlers the dispatch calls (upstream readGrids*/writeGrids*/
/// readObjectsVDB/writeObjectsVDB). Return 1 on success, 0 on failure.
pub trait IoHandlers {
    fn read_grids_raw(&mut self, name: &str, o: &mut Vec<IoObject>) -> i32;
    fn read_grids_uni(&mut self, name: &str, o: &mut Vec<IoObject>) -> i32;
    fn read_grids_vol(&mut self, name: &str, o: &mut Vec<IoObject>) -> i32;
    fn read_objects_vdb(&mut self, name: &str, o: &mut Vec<IoObject>,
                        world_size: f32) -> i32;
    fn read_grids_numpy(&mut self, name: &str, o: &mut Vec<IoObject>) -> i32;
    fn read_grids_txt(&mut self, name: &str, o: &mut Vec<IoObject>) -> i32;
    fn write_grids_raw(&mut self, name: &str, o: &[IoObject]) -> i32;
    fn write_grids_uni(&mut self, name: &str, o: &[IoObject]) -> i32;
    fn write_grids_vol(&mut self, name: &str, o: &[IoObject]) -> i32;
    fn write_objects_vdb(&mut self, name: &str, o: &[IoObject],
                         opts: &SaveOptions) -> i32;
    fn write_grids_numpy(&mut self, name: &str, o: &[IoObject]) -> i32;
    fn write_grids_txt(&mut self, name: &str, o: &[IoObject]) -> i32;
}
/// Upstream `load(name, objects, worldSize)`.
pub fn load<H: IoHandlers>(name: &str, objects: &mut Vec<IoObject>,
                           world_size: f32, h: &mut H)
    -> Result<i32, String>
{
    Ok(match FileFormat::from_name(name)? {
        FileFormat::Raw => h.read_grids_raw(name, objects),
        FileFormat::Uni => h.read_grids_uni(name, objects),
        FileFormat::Vol => h.read_grids_vol(name, objects),
        FileFormat::Vdb => h.read_objects_vdb(name, objects, world_size),
        FileFormat::Npz => h.read_grids_numpy(name, objects),
        FileFormat::Txt => h.read_grids_txt(name, objects),
    })
}
/// Upstream `save(name, objects, ...)`.
pub fn save<H: IoHandlers>(name: &str, objects: &[IoObject],
                           opts: &mut SaveOptions, h: &mut H)
    -> Result<i32, String>
{
    let _warning = opts.normalize();
    Ok(match FileFormat::from_name(name)? {
        FileFormat::Raw => h.write_grids_raw(name, objects),
        FileFormat::Uni => h.write_grids_uni(name, objects),
        FileFormat::Vol => h.write_grids_vol(name, objects),
        FileFormat::Vdb => h.write_objects_vdb(name, objects, opts),
        FileFormat::Npz => h.write_grids_numpy(name, objects),
        FileFormat::Txt => h.write_grids_txt(name, objects),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Recorder { calls: Vec<&'static str> }
    impl IoHandlers for Recorder {
        fn read_grids_raw(&mut self, _n: &str, _o: &mut Vec<IoObject>) -> i32 {
            self.calls.push("raw"); 1 }
        fn read_grids_uni(&mut self, _n: &str, _o: &mut Vec<IoObject>) -> i32 {
            self.calls.push("uni"); 1 }
        fn read_grids_vol(&mut self, _n: &str, _o: &mut Vec<IoObject>) -> i32 {
            self.calls.push("vol"); 1 }
        fn read_objects_vdb(&mut self, _n: &str, _o: &mut Vec<IoObject>,
                            _w: f32) -> i32 { self.calls.push("vdb"); 1 }
        fn read_grids_numpy(&mut self, _n: &str, _o: &mut Vec<IoObject>) -> i32 {
            self.calls.push("npz"); 1 }
        fn read_grids_txt(&mut self, _n: &str, _o: &mut Vec<IoObject>) -> i32 {
            self.calls.push("txt"); 1 }
        fn write_grids_raw(&mut self, _n: &str, _o: &[IoObject]) -> i32 {
            self.calls.push("wraw"); 1 }
        fn write_grids_uni(&mut self, _n: &str, _o: &[IoObject]) -> i32 {
            self.calls.push("wuni"); 1 }
        fn write_grids_vol(&mut self, _n: &str, _o: &[IoObject]) -> i32 {
            self.calls.push("wvol"); 1 }
        fn write_objects_vdb(&mut self, _n: &str, _o: &[IoObject],
                             _s: &SaveOptions) -> i32 {
            self.calls.push("wvdb"); 1 }
        fn write_grids_numpy(&mut self, _n: &str, _o: &[IoObject]) -> i32 {
            self.calls.push("wnpz"); 1 }
        fn write_grids_txt(&mut self, _n: &str, _o: &[IoObject]) -> i32 {
            self.calls.push("wtxt"); 1 }
    }
    #[test]
    fn dispatch_by_extension() {
        let mut r = Recorder::default();
        let mut objs = vec![IoObject::new("RealGrid", "density")];
        assert_eq!(load("a.uni", &mut objs, 1.0, &mut r).unwrap(), 1);
        assert_eq!(load("a.vdb", &mut objs, 2.0, &mut r).unwrap(), 1);
        let mut opts = SaveOptions::default();
        assert_eq!(save("a.npz", &objs, &mut opts, &mut r).unwrap(), 1);
        assert_eq!(r.calls, vec!["uni", "vdb", "wnpz"]);
        assert!(load("noext", &mut objs, 1.0, &mut r).is_err());
        assert!(load("a.xyz", &mut objs, 1.0, &mut r).is_err());
    }
    #[test]
    fn deprecated_precision_half() {
        let mut opts = SaveOptions { precision_half: false,
                                     precision: PRECISION_FULL,
                                     ..SaveOptions::default() };
        assert!(opts.normalize().is_some());
        assert_eq!(opts.precision, PRECISION_HALF);
    }
}
