//! MantaFlow file-IO interface (`fileio/mantaio.h`): declarations for
//! mesh/grid/particle/VDB/NumPy readers and writers, modelled here as
//! format kinds, object descriptors, and a dispatch trait.
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/fileio/mantaio.h";
pub const ORIGINAL_LINES: u32 = 131;
pub const STATUS: &str = "written";
pub type Real = f32;
/// File formats selected by extension in upstream `load`/`save`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileFormat { Raw, Uni, Vol, Vdb, Npz, Txt, Obj, Bobj }
impl FileFormat {
    pub fn from_name(name: &str) -> Option<Self> {
        let ext = name.rsplit('.').next()?;
        if ext.len() == name.len() { return None; }
        match ext.to_ascii_lowercase().as_str() {
            "raw" => Some(Self::Raw),
            "uni" => Some(Self::Uni),
            "vol" => Some(Self::Vol),
            "vdb" => Some(Self::Vdb),
            "npz" => Some(Self::Npz),
            "txt" => Some(Self::Txt),
            "obj" => Some(Self::Obj),
            "bobj" => Some(Self::Bobj),
            _ => None,
        }
    }
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Raw => ".raw", Self::Uni => ".uni", Self::Vol => ".vol",
            Self::Vdb => ".vdb", Self::Npz => ".npz", Self::Txt => ".txt",
            Self::Obj => ".obj", Self::Bobj => ".bobj",
        }
    }
    /// Formats the generic grid load/save dispatch accepts.
    pub fn is_grid_format(&self) -> bool {
        matches!(self, Self::Raw | Self::Uni | Self::Vol | Self::Vdb
            | Self::Npz | Self::Txt)
    }
}
/// Object categories the IO layer moves (upstream forward declarations:
/// Mesh, FlagGrid, GridBase/Grid<T>, Grid4d<T>, BasicParticleSystem,
/// ParticleDataImpl<T>, MeshDataImpl<T>).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IoObjectKind {
    Mesh, FlagGrid, Grid, Grid4d, ParticleSystem, ParticleData, MeshData,
}
#[derive(Clone, Debug, PartialEq)]
pub struct IoObject {
    pub kind: IoObjectKind,
    pub name: String,
    pub size: [i32; 4],
}
impl IoObject {
    pub fn new(kind: IoObjectKind, name: &str, size: [i32; 4]) -> Self {
        Self { kind, name: name.to_string(), size }
    }
    pub fn cell_count(&self) -> usize {
        self.size.iter().map(|&v| v.max(0) as usize).product()
    }
}
/// VDB write options (upstream `writeObjectsVDB` parameters/defaults).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VdbWriteOptions {
    pub scale: f32,
    pub skip_deleted_parts: bool,
    pub compression: i32,
    pub precision: i32,
    pub clip: f32,
    pub meta: bool,
}
pub const COMPRESSION_NONE: i32 = 0;
pub const COMPRESSION_ZIP: i32 = 1;
pub const COMPRESSION_BLOSC: i32 = 2;
pub const PRECISION_FULL: i32 = 0;
pub const PRECISION_HALF: i32 = 1;
impl Default for VdbWriteOptions {
    fn default() -> Self {
        Self { scale: 1.0, skip_deleted_parts: false,
               compression: COMPRESSION_ZIP, precision: PRECISION_HALF,
               clip: 1e-4, meta: false }
    }
}
/// Result convention of upstream IO functions: 1 success, 0 failure.
pub type IoStatus = i32;
pub const IO_OK: IoStatus = 1;
pub const IO_FAIL: IoStatus = 0;
/// Dispatch surface mirroring the header's free functions. Concrete
/// codecs live in the iogrids/iomeshes/ioparticles/iovdb ports.
pub trait MantaIo {
    fn write_obj_file(&mut self, name: &str, mesh: &IoObject) -> IoStatus;
    fn write_bobj_file(&mut self, name: &str, mesh: &IoObject) -> IoStatus;
    fn read_obj_file(&mut self, name: &str, mesh: &mut IoObject,
                     append: bool) -> IoStatus;
    fn read_bobj_file(&mut self, name: &str, mesh: &mut IoObject,
                      append: bool) -> IoStatus;
    fn read_grids(&mut self, name: &str, fmt: FileFormat,
                  grids: &mut Vec<IoObject>) -> IoStatus;
    fn write_grids(&mut self, name: &str, fmt: FileFormat,
                   grids: &[IoObject]) -> IoStatus;
    fn write_objects_vdb(&mut self, filename: &str,
                         objects: &[IoObject],
                         opts: &VdbWriteOptions) -> IoStatus;
    fn read_objects_vdb(&mut self, filename: &str,
                        objects: &mut Vec<IoObject>,
                        scale: f32) -> IoStatus;
    fn write_particles_uni(&mut self, name: &str,
                           parts: &IoObject) -> IoStatus;
    fn read_particles_uni(&mut self, name: &str,
                          parts: &mut IoObject) -> IoStatus;
    /// Upstream `getUniFileSize`: (x, y, z, t, info).
    fn get_uni_file_size(&self, name: &str)
        -> Option<(i32, i32, i32, i32, String)>;
}
/// Route a filename to its format or produce upstream's error text.
pub fn format_or_error(name: &str) -> Result<FileFormat, String> {
    if !name.contains('.') {
        return Err(format!("file '{name}' does not have an extension"));
    }
    FileFormat::from_name(name)
        .ok_or_else(|| format!("file '{name}' filetype not supported"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formats() {
        assert_eq!(FileFormat::from_name("a.uni"), Some(FileFormat::Uni));
        assert_eq!(FileFormat::from_name("a.VDB"), Some(FileFormat::Vdb));
        assert_eq!(FileFormat::from_name("noext"), None);
        assert!(format_or_error("noext").is_err());
        assert!(format_or_error("a.xyz").is_err());
        assert!(FileFormat::Uni.is_grid_format());
        assert!(!FileFormat::Obj.is_grid_format());
    }
    #[test]
    fn objects_and_options() {
        let o = IoObject::new(IoObjectKind::Grid4d, "g", [4, 4, 4, 2]);
        assert_eq!(o.cell_count(), 128);
        let v = VdbWriteOptions::default();
        assert_eq!(v.compression, COMPRESSION_ZIP);
        assert_eq!(v.precision, PRECISION_HALF);
    }
}
