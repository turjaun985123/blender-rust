//! Rust port of upstream Blender file `source/blender/bmesh/tests/bmesh_core_test.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! The single upstream gtest (`BMeshCoreTest.BMVertCreate`) ported against a
//! minimal local mesh model: vertex creation with/without coordinates, zero
//! normal, element type/flags, custom float layer copied from an example
//! vertex while the select flag is not, and element counting.
//! Omissions: gtest fixture/`BlenderGTestBase`, tool-flag allocation, full
//! CustomData layer system (one float layer stands in for it).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tests/bmesh_core_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 52;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub const BM_ELEM_SELECT: u8 = 1 << 0;
pub const HTYPE_VERT: u8 = 1;

#[derive(Clone, Debug)]
pub struct BmVert {
    pub co: [f32; 3],
    pub no: [f32; 3],
    pub htype: u8,
    pub hflag: u8,
    pub api_flag: u8,
    /// The `CD_PROP_FLOAT` custom layer value for this vertex.
    pub float_data: f32,
}

#[derive(Clone, Debug, Default)]
pub struct BMesh {
    pub verts: Vec<BmVert>,
    pub use_toolflags: bool,
    pub has_float_layer: bool,
}

impl BMesh {
    pub fn new(use_toolflags: bool) -> Self {
        Self { verts: Vec::new(), use_toolflags, has_float_layer: false }
    }
    pub fn totvert(&self) -> usize {
        self.verts.len()
    }
    pub fn data_layer_add_float(&mut self) {
        self.has_float_layer = true;
    }
    /// `BM_vert_create`: `co: None` means origin; `example` copies custom
    /// data but not the select flag. Returns the new vertex index.
    pub fn vert_create(&mut self, co: Option<[f32; 3]>, example: Option<usize>) -> usize {
        let float_data = example.map_or(0.0, |i| self.verts[i].float_data);
        self.verts.push(BmVert {
            co: co.unwrap_or([0.0; 3]),
            no: [0.0; 3],
            htype: HTYPE_VERT,
            hflag: 0,
            api_flag: 0,
            float_data,
        });
        self.verts.len() - 1
    }
    pub fn vert_select_set(&mut self, v: usize, select: bool) {
        if select {
            self.verts[v].hflag |= BM_ELEM_SELECT;
        } else {
            self.verts[v].hflag &= !BM_ELEM_SELECT;
        }
    }
    pub fn elem_flag_test(&self, v: usize, flag: u8) -> bool {
        self.verts[v].hflag & flag != 0
    }
    pub fn elem_float_data_set(&mut self, v: usize, value: f32) {
        debug_assert!(self.has_float_layer);
        self.verts[v].float_data = value;
    }
    pub fn elem_float_data_get(&self, v: usize) -> f32 {
        self.verts[v].float_data
    }
    pub fn mesh_elem_count_verts(&self) -> usize {
        self.verts.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Port of `TEST_F(BMeshCoreTest, BMVertCreate)`.
    #[test]
    fn bm_vert_create() {
        let co1 = [1.0f32, 2.0, 0.0];
        let mut bm = BMesh::new(true);
        assert_eq!(bm.totvert(), 0);
        bm.data_layer_add_float();

        let bv1 = bm.vert_create(Some(co1), None);
        assert_eq!(bm.verts[bv1].co, [1.0, 2.0, 0.0]);
        assert_eq!(bm.verts[bv1].no, [0.0; 3]);
        assert_eq!(bm.verts[bv1].htype, HTYPE_VERT);
        assert_eq!(bm.verts[bv1].hflag, 0);
        assert_eq!(bm.verts[bv1].api_flag, 0);

        let bv2 = bm.vert_create(None, None);
        assert_eq!(bm.verts[bv2].co, [0.0; 3]);

        // Create with example: copies custom data, not the select flag.
        bm.vert_select_set(bv2, true);
        bm.elem_float_data_set(bv2, 1.5);
        let bv3 = bm.vert_create(Some(co1), Some(bv2));
        assert!(!bm.elem_flag_test(bv3, BM_ELEM_SELECT));
        assert_eq!(bm.elem_float_data_get(bv3), 1.5);
        assert_eq!(bm.mesh_elem_count_verts(), 3);
        // BM_mesh_free: dropping `bm` is the port.
    }
}
