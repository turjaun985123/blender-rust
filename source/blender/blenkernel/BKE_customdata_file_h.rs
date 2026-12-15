// Rust port of upstream Blender file `source/blender/blenkernel/BKE_customdata_file.h`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// External custom-data files (`CDataFile`): named typed layers stored
// outside the .blend (paint masks, sculpt data) with a simple binary
// container format implemented here over byte buffers / files.
/// Omission: byte-compatibility with upstream's on-disk layout.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_customdata_file.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 47;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::io::{Read, Write};

pub const CDF_TYPE_IMAGE: i32 = 0;
pub const CDF_TYPE_MESH: i32 = 1;
pub const CDF_LAYER_NAME_MAX: usize = 64;
const MAGIC: &[u8; 8] = b"CDFILE01";

#[derive(Clone, Debug, PartialEq)]
pub struct CDataFileLayer {
    pub layer_type: i32,
    pub name: String,
    pub data: Vec<u8>,
}
impl CDataFileLayer {
    pub fn datasize(&self) -> usize { self.data.len() }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CDataFile {
    pub file_type: i32,
    pub layers: Vec<CDataFileLayer>,
}
impl CDataFile {
    pub fn create(file_type: i32) -> Self { Self { file_type, layers: Vec::new() } }
    pub fn layer_find(&self, layer_type: i32, name: &str) -> Option<&CDataFileLayer> {
        self.layers.iter().find(|l| l.layer_type == layer_type && l.name == name)
    }
    pub fn layer_find_mut(&mut self, layer_type: i32, name: &str)
        -> Option<&mut CDataFileLayer> {
        self.layers.iter_mut().find(|l| l.layer_type == layer_type && l.name == name)
    }
    /// Add (or replace) a layer; names truncate to the upstream limit.
    pub fn layer_add(&mut self, layer_type: i32, name: &str, datasize: usize)
        -> &mut CDataFileLayer {
        let name: String = name.chars().take(CDF_LAYER_NAME_MAX - 1).collect();
        if let Some(index) = self.layers.iter()
            .position(|l| l.layer_type == layer_type && l.name == name)
        {
            let existing = &mut self.layers[index];
            existing.data = vec![0; datasize];
            return existing;
        }
        self.layers.push(CDataFileLayer { layer_type, name, data: vec![0; datasize] });
        self.layers.last_mut().unwrap()
    }
    pub fn write_to(&self, out: &mut impl Write) -> std::io::Result<()> {
        out.write_all(MAGIC)?;
        out.write_all(&self.file_type.to_le_bytes())?;
        out.write_all(&(self.layers.len() as u32).to_le_bytes())?;
        for layer in &self.layers {
            out.write_all(&layer.layer_type.to_le_bytes())?;
            out.write_all(&(layer.name.len() as u32).to_le_bytes())?;
            out.write_all(layer.name.as_bytes())?;
            out.write_all(&(layer.data.len() as u64).to_le_bytes())?;
            out.write_all(&layer.data)?;
        }
        Ok(())
    }
    pub fn read_from(input: &mut impl Read) -> std::io::Result<Self> {
        let mut magic = [0u8; 8];
        input.read_exact(&mut magic)?;
        if &magic != MAGIC {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "bad magic"));
        }
        let read_i32 = |input: &mut dyn Read| -> std::io::Result<i32> {
            let mut b = [0u8; 4]; input.read_exact(&mut b)?; Ok(i32::from_le_bytes(b))
        };
        let file_type = read_i32(input)?;
        let count = read_i32(input)? as usize;
        let mut layers = Vec::new();
        for _ in 0..count {
            let layer_type = read_i32(input)?;
            let name_len = read_i32(input)? as usize;
            let mut name_bytes = vec![0u8; name_len];
            input.read_exact(&mut name_bytes)?;
            let mut size_bytes = [0u8; 8];
            input.read_exact(&mut size_bytes)?;
            let mut data = vec![0u8; u64::from_le_bytes(size_bytes) as usize];
            input.read_exact(&mut data)?;
            layers.push(CDataFileLayer {
                layer_type,
                name: String::from_utf8_lossy(&name_bytes).into_owned(),
                data,
            });
        }
        Ok(Self { file_type, layers })
    }
    pub fn write_open(&self, filepath: &std::path::Path) -> bool {
        std::fs::File::create(filepath)
            .and_then(|mut f| self.write_to(&mut f)).is_ok()
    }
    pub fn read_open(filepath: &std::path::Path) -> Option<Self> {
        let mut file = std::fs::File::open(filepath).ok()?;
        Self::read_from(&mut file).ok()
    }
}
pub fn cdf_remove(filepath: &std::path::Path) {
    let _ = std::fs::remove_file(filepath);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let mut cdf = CDataFile::create(CDF_TYPE_MESH);
        cdf.layer_add(34, "paint_mask", 4).data = vec![1, 2, 3, 4];
        cdf.layer_add(34, "paint_mask", 2);
        assert_eq!(cdf.layers.len(), 1);
        cdf.layer_add(30, "crease", 3).data = vec![9, 9, 9];
        let mut bytes = Vec::new();
        cdf.write_to(&mut bytes).unwrap();
        let back = CDataFile::read_from(&mut &bytes[..]).unwrap();
        assert_eq!(back, cdf);
        assert_eq!(back.layer_find(30, "crease").unwrap().datasize(), 3);
    }
}
