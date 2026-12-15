//! External custom-data file ("BCDF") read/write: a small binary
//! container holding named float layers for an image or a mesh,
//! used for externally stored multires / paint data.
//!
//! Layout is reproduced byte-for-byte (little-endian, C struct
//! sizes including padding): header 20 B, image header 16 B, mesh
//! header 4 B, layer record 88 B, then layer payloads back to back.
//! Readers honour each record's `structbytes` when seeking, exactly
//! like the original, so newer files with larger records still load.
//! Omissions: none.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/customdata_file.cc";
pub const ORIGINAL_LINES: u32 = 439;
pub const STATUS: &str = "written";

pub const CDF_ENDIAN_LITTLE: u8 = 0;
pub const CDF_ENDIAN_BIG: u8 = 1;
pub const CDF_DATA_FLOAT: i32 = 0;
pub const CDF_VERSION: u8 = 0;
pub const CDF_SUBVERSION: u8 = 0;
pub const CDF_TILE_SIZE: i32 = 64;
pub const CDF_TYPE_IMAGE: i32 = 0;
pub const CDF_TYPE_MESH: i32 = 1;
pub const CDF_LAYER_NAME_MAX: usize = 64;

const HEADER_BYTES: usize = 20;
const IMAGE_HEADER_BYTES: usize = 16;
const MESH_HEADER_BYTES: usize = 4;
const LAYER_BYTES: usize = 88;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CDataFileHeader {
    pub id: [u8; 4],
    pub endian: u8,
    pub version: u8,
    pub subversion: u8,
    pub pad: u8,
    pub structbytes: i32,
    pub file_type: i32,
    pub totlayer: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CDataFileImageHeader {
    pub structbytes: i32,
    pub width: i32,
    pub height: i32,
    pub tile_size: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CDataFileMeshHeader {
    pub structbytes: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CDataFileLayer {
    pub structbytes: i32,
    pub datatype: i32,
    pub datasize: u64,
    pub layer_type: i32,
    pub name: String,
}

impl Default for CDataFileLayer {
    fn default() -> Self {
        Self {
            structbytes: LAYER_BYTES as i32,
            datatype: CDF_DATA_FLOAT,
            datasize: 0,
            layer_type: 0,
            name: String::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub enum CDataFileKind {
    Image(CDataFileImageHeader),
    Mesh(CDataFileMeshHeader),
}

pub struct CDataFile {
    pub file_type: i32,
    pub header: CDataFileHeader,
    pub kind: CDataFileKind,
    pub layers: Vec<CDataFileLayer>,
    readf: Option<File>,
    writef: Option<File>,
    pub dataoffset: u64,
}

fn cdf_endian() -> u8 {
    // The original asserts a little-endian host and always writes 0.
    CDF_ENDIAN_LITTLE
}

pub fn cdf_create(file_type: i32) -> Box<CDataFile> {
    let kind = if file_type == CDF_TYPE_IMAGE {
        CDataFileKind::Image(CDataFileImageHeader::default())
    } else {
        CDataFileKind::Mesh(CDataFileMeshHeader::default())
    };
    Box::new(CDataFile {
        file_type,
        header: CDataFileHeader::default(),
        kind,
        layers: Vec::new(),
        readf: None,
        writef: None,
        dataoffset: 0,
    })
}

pub fn cdf_free(mut cdf: Box<CDataFile>) {
    cdf_read_close(&mut cdf);
    cdf_write_close(&mut cdf);
    // Dropping the box releases layers and handles.
}

impl CDataFile {
    pub fn totlayer(&self) -> usize {
        self.layers.len()
    }
    pub fn image_header_mut(&mut self) -> Option<&mut CDataFileImageHeader> {
        match &mut self.kind {
            CDataFileKind::Image(h) => Some(h),
            CDataFileKind::Mesh(_) => None,
        }
    }
}

// ---- little-endian field helpers -------------------------------------------

fn put_i32(buf: &mut [u8], at: usize, v: i32) {
    buf[at..at + 4].copy_from_slice(&v.to_le_bytes());
}
fn get_i32(buf: &[u8], at: usize) -> i32 {
    i32::from_le_bytes([buf[at], buf[at + 1], buf[at + 2], buf[at + 3]])
}
fn get_u64(buf: &[u8], at: usize) -> u64 {
    let mut b = [0u8; 8];
    b.copy_from_slice(&buf[at..at + 8]);
    u64::from_le_bytes(b)
}

fn header_to_bytes(h: &CDataFileHeader) -> [u8; HEADER_BYTES] {
    let mut b = [0u8; HEADER_BYTES];
    b[0..4].copy_from_slice(&h.id);
    b[4] = h.endian;
    b[5] = h.version;
    b[6] = h.subversion;
    b[7] = h.pad;
    put_i32(&mut b, 8, h.structbytes);
    put_i32(&mut b, 12, h.file_type);
    put_i32(&mut b, 16, h.totlayer);
    b
}
fn header_from_bytes(b: &[u8]) -> CDataFileHeader {
    CDataFileHeader {
        id: [b[0], b[1], b[2], b[3]],
        endian: b[4],
        version: b[5],
        subversion: b[6],
        pad: b[7],
        structbytes: get_i32(b, 8),
        file_type: get_i32(b, 12),
        totlayer: get_i32(b, 16),
    }
}
fn layer_to_bytes(l: &CDataFileLayer) -> [u8; LAYER_BYTES] {
    let mut b = [0u8; LAYER_BYTES];
    put_i32(&mut b, 0, l.structbytes);
    put_i32(&mut b, 4, l.datatype);
    b[8..16].copy_from_slice(&l.datasize.to_le_bytes());
    put_i32(&mut b, 16, l.layer_type);
    let name = l.name.as_bytes();
    let n = name.len().min(CDF_LAYER_NAME_MAX - 1);
    b[20..20 + n].copy_from_slice(&name[..n]);
    b
}
fn layer_from_bytes(b: &[u8]) -> CDataFileLayer {
    let raw = &b[20..20 + CDF_LAYER_NAME_MAX];
    let end = raw.iter().position(|&c| c == 0).unwrap_or(raw.len());
    CDataFileLayer {
        structbytes: get_i32(b, 0),
        datatype: get_i32(b, 4),
        datasize: get_u64(b, 8),
        layer_type: get_i32(b, 16),
        name: String::from_utf8_lossy(&raw[..end]).into_owned(),
    }
}

// ---- read -------------------------------------------------------------------

fn cdf_read_header(cdf: &mut CDataFile) -> bool {
    let Some(f) = cdf.readf.as_mut() else { return false };
    let mut buf = [0u8; HEADER_BYTES];
    if f.read_exact(&mut buf).is_err() {
        return false;
    }
    let mut header = header_from_bytes(&buf);
    if &header.id != b"BCDF" || header.version > CDF_VERSION || header.endian != cdf_endian() {
        return false;
    }
    header.endian = cdf_endian();
    if header.file_type != CDF_TYPE_IMAGE && header.file_type != CDF_TYPE_MESH {
        return false;
    }
    if header.totlayer < 0 {
        return false;
    }
    let mut offset = header.structbytes.max(0) as u64;
    header.structbytes = HEADER_BYTES as i32;
    if f.seek(SeekFrom::Start(offset)).is_err() {
        return false;
    }
    if header.file_type == CDF_TYPE_IMAGE {
        let mut b = [0u8; IMAGE_HEADER_BYTES];
        if f.read_exact(&mut b).is_err() {
            return false;
        }
        let mut image = CDataFileImageHeader {
            structbytes: get_i32(&b, 0),
            width: get_i32(&b, 4),
            height: get_i32(&b, 8),
            tile_size: get_i32(&b, 12),
        };
        offset += image.structbytes.max(0) as u64;
        image.structbytes = IMAGE_HEADER_BYTES as i32;
        cdf.kind = CDataFileKind::Image(image);
    } else {
        let mut b = [0u8; MESH_HEADER_BYTES];
        if f.read_exact(&mut b).is_err() {
            return false;
        }
        let mut mesh = CDataFileMeshHeader { structbytes: get_i32(&b, 0) };
        offset += mesh.structbytes.max(0) as u64;
        mesh.structbytes = MESH_HEADER_BYTES as i32;
        cdf.kind = CDataFileKind::Mesh(mesh);
    }
    if f.seek(SeekFrom::Start(offset)).is_err() {
        return false;
    }
    let mut layers = Vec::with_capacity(header.totlayer as usize);
    for _ in 0..header.totlayer {
        let mut b = [0u8; LAYER_BYTES];
        if f.read_exact(&mut b).is_err() {
            return false;
        }
        let mut layer = layer_from_bytes(&b);
        if layer.datatype != CDF_DATA_FLOAT {
            return false;
        }
        offset += layer.structbytes.max(0) as u64;
        layer.structbytes = LAYER_BYTES as i32;
        if f.seek(SeekFrom::Start(offset)).is_err() {
            return false;
        }
        layers.push(layer);
    }
    cdf.header = header;
    cdf.layers = layers;
    cdf.dataoffset = offset;
    true
}

pub fn cdf_read_open(cdf: &mut CDataFile, filepath: &Path) -> bool {
    match File::open(filepath) {
        Ok(f) => cdf.readf = Some(f),
        Err(_) => return false,
    }
    if !cdf_read_header(cdf) {
        cdf_read_close(cdf);
        return false;
    }
    if cdf.header.file_type != cdf.file_type {
        cdf_read_close(cdf);
        return false;
    }
    true
}

/// Seek to the payload of layer `index`.
pub fn cdf_read_layer(cdf: &mut CDataFile, index: usize) -> bool {
    if index >= cdf.layers.len() {
        return false;
    }
    let mut offset = cdf.dataoffset;
    for layer in &cdf.layers[..index] {
        offset += layer.datasize;
    }
    match cdf.readf.as_mut() {
        Some(f) => f.seek(SeekFrom::Start(offset)).is_ok(),
        None => false,
    }
}

pub fn cdf_read_data(cdf: &mut CDataFile, data: &mut [u8]) -> bool {
    match cdf.readf.as_mut() {
        Some(f) => f.read_exact(data).is_ok(),
        None => false,
    }
}

/// Convenience: read a whole layer payload as floats.
pub fn cdf_read_layer_floats(cdf: &mut CDataFile, index: usize) -> Option<Vec<f32>> {
    let size = cdf.layers.get(index)?.datasize as usize;
    if !cdf_read_layer(cdf, index) {
        return None;
    }
    let mut bytes = vec![0u8; size];
    if !cdf_read_data(cdf, &mut bytes) {
        return None;
    }
    Some(
        bytes
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect(),
    )
}

pub fn cdf_read_close(cdf: &mut CDataFile) {
    cdf.readf = None;
}

// ---- write ------------------------------------------------------------------

fn cdf_write_header(cdf: &mut CDataFile) -> bool {
    let Some(f) = cdf.writef.as_mut() else { return false };
    if f.write_all(&header_to_bytes(&cdf.header)).is_err() {
        return false;
    }
    match &cdf.kind {
        CDataFileKind::Image(image) => {
            let mut b = [0u8; IMAGE_HEADER_BYTES];
            put_i32(&mut b, 0, image.structbytes);
            put_i32(&mut b, 4, image.width);
            put_i32(&mut b, 8, image.height);
            put_i32(&mut b, 12, image.tile_size);
            if f.write_all(&b).is_err() {
                return false;
            }
        }
        CDataFileKind::Mesh(mesh) => {
            let mut b = [0u8; MESH_HEADER_BYTES];
            put_i32(&mut b, 0, mesh.structbytes);
            if f.write_all(&b).is_err() {
                return false;
            }
        }
    }
    for layer in &cdf.layers {
        if f.write_all(&layer_to_bytes(layer)).is_err() {
            return false;
        }
    }
    true
}

pub fn cdf_write_open(cdf: &mut CDataFile, filepath: &Path) -> bool {
    match File::create(filepath) {
        Ok(f) => cdf.writef = Some(f),
        Err(_) => return false,
    }
    cdf.header = CDataFileHeader {
        id: *b"BCDF",
        endian: cdf_endian(),
        version: CDF_VERSION,
        subversion: CDF_SUBVERSION,
        pad: 0,
        structbytes: HEADER_BYTES as i32,
        file_type: cdf.file_type,
        totlayer: cdf.layers.len() as i32,
    };
    match &mut cdf.kind {
        CDataFileKind::Image(image) => {
            image.structbytes = IMAGE_HEADER_BYTES as i32;
            image.tile_size = CDF_TILE_SIZE;
        }
        CDataFileKind::Mesh(mesh) => {
            mesh.structbytes = MESH_HEADER_BYTES as i32;
        }
    }
    cdf_write_header(cdf);
    true
}

/// No-op in the original (payload position is implicit); kept for parity.
pub fn cdf_write_layer(_cdf: &mut CDataFile, _index: usize) -> bool {
    true
}

pub fn cdf_write_data(cdf: &mut CDataFile, data: &[u8]) -> bool {
    match cdf.writef.as_mut() {
        Some(f) => f.write_all(data).is_ok(),
        None => false,
    }
}

pub fn cdf_write_floats(cdf: &mut CDataFile, data: &[f32]) -> bool {
    let mut bytes = Vec::with_capacity(data.len() * 4);
    for v in data {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    cdf_write_data(cdf, &bytes)
}

pub fn cdf_write_close(cdf: &mut CDataFile) {
    if let Some(mut f) = cdf.writef.take() {
        let _ = f.flush();
    }
}

pub fn cdf_remove(filepath: &Path) {
    let _ = std::fs::remove_file(filepath);
}

// ---- layers -----------------------------------------------------------------

pub fn cdf_layer_find<'a>(
    cdf: &'a CDataFile,
    layer_type: i32,
    name: &str,
) -> Option<&'a CDataFileLayer> {
    cdf.layers.iter().find(|l| l.layer_type == layer_type && l.name == name)
}

pub fn cdf_layer_find_index(cdf: &CDataFile, layer_type: i32, name: &str) -> Option<usize> {
    cdf.layers.iter().position(|l| l.layer_type == layer_type && l.name == name)
}

/// Append a layer descriptor; returns its index. Name is truncated
/// to fit the fixed 64-byte field (63 chars + terminator).
pub fn cdf_layer_add(
    cdf: &mut CDataFile,
    layer_type: i32,
    name: &str,
    datasize: usize,
) -> usize {
    let truncated: String = name.chars().take(CDF_LAYER_NAME_MAX - 1).collect();
    cdf.layers.push(CDataFileLayer {
        structbytes: LAYER_BYTES as i32,
        datatype: CDF_DATA_FLOAT,
        datasize: datasize as u64,
        layer_type,
        name: truncated,
    });
    cdf.layers.len() - 1
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_mesh_file() {
        let path = std::env::temp_dir().join("blender_rust_cdf_test.bcdf");
        let mut cdf = cdf_create(CDF_TYPE_MESH);
        cdf_layer_add(&mut cdf, 19, "mdisps", 12);
        cdf_layer_add(&mut cdf, 35, "mask", 8);
        assert!(cdf_write_open(&mut cdf, &path));
        assert!(cdf_write_floats(&mut cdf, &[1.0, 2.0, 3.0]));
        assert!(cdf_write_floats(&mut cdf, &[4.0, 5.0]));
        cdf_write_close(&mut cdf);

        let mut back = cdf_create(CDF_TYPE_MESH);
        assert!(cdf_read_open(&mut back, &path));
        assert_eq!(back.totlayer(), 2);
        assert_eq!(cdf_layer_find(&back, 35, "mask").unwrap().datasize, 8);
        assert_eq!(cdf_read_layer_floats(&mut back, 0).unwrap(), vec![1.0, 2.0, 3.0]);
        assert_eq!(cdf_read_layer_floats(&mut back, 1).unwrap(), vec![4.0, 5.0]);
        cdf_free(back);
        cdf_remove(&path);
    }
    #[test]
    fn wrong_type_rejected() {
        let path = std::env::temp_dir().join("blender_rust_cdf_test2.bcdf");
        let mut cdf = cdf_create(CDF_TYPE_IMAGE);
        if let Some(h) = cdf.image_header_mut() {
            h.width = 64;
            h.height = 32;
        }
        assert!(cdf_write_open(&mut cdf, &path));
        cdf_write_close(&mut cdf);
        let mut mesh = cdf_create(CDF_TYPE_MESH);
        assert!(!cdf_read_open(&mut mesh, &path));
        cdf_remove(&path);
    }
}
