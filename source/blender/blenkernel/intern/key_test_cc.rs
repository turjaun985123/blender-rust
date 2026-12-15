//! Shape-key tests: creation from a mesh, relative and absolute
//! evaluation, and unequal element counts. The key evaluation logic is
//! duplicated locally in miniature so the tests are self-contained.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/key_test.cc";
pub const ORIGINAL_LINES: u32 = 362;
pub const STATUS: &str = "written-partial: Main/Object/Mesh ID plumbing replaced by local types; all upstream test scenarios and expected values ported";

pub const KEY_NORMAL: i8 = 0;
pub const KEY_RELATIVE: i8 = 1;

#[derive(Clone, Debug, Default)]
pub struct KeyBlock {
    pub name: String,
    pub pos: f32,
    pub curval: f32,
    pub relative: usize,
    pub data: Option<Vec<[f32; 3]>>,
    pub totelem: usize,
}

#[derive(Clone, Debug)]
pub struct Key {
    pub blocks: Vec<KeyBlock>,
    pub refkey: usize,
    pub elemsize: usize,
    pub ty: i8,
    pub ctime: f32,
    pub from_mesh: bool,
}

pub fn key_add(from_mesh: bool) -> Key {
    Key {
        blocks: Vec::new(),
        refkey: 0,
        elemsize: if from_mesh { std::mem::size_of::<[f32; 3]>() } else { 0 },
        ty: KEY_NORMAL,
        ctime: 0.0,
        from_mesh,
    }
}

pub fn keyblock_add(key: &mut Key, name: &str) -> usize {
    let pos = key.blocks.last().map_or(0.0, |kb| kb.pos + 0.1);
    key.blocks.push(KeyBlock { name: name.to_string(), pos, ..KeyBlock::default() });
    if key.blocks.len() == 1 {
        key.refkey = 0;
    }
    key.blocks.len() - 1
}

pub fn keyblock_convert_from_mesh(kb: &mut KeyBlock, verts: &[[f32; 3]]) {
    if verts.is_empty() {
        return;
    }
    kb.data = Some(verts.to_vec());
    kb.totelem = verts.len();
}

fn copy_resampled(source: &KeyBlock, vertex_count: usize, out: &mut [[f32; 3]]) {
    let Some(data) = &source.data else { return };
    if vertex_count == 0 || source.totelem == 0 {
        return;
    }
    if vertex_count == source.totelem {
        out.copy_from_slice(&data[..vertex_count]);
    } else {
        let step = source.totelem as f32 / vertex_count as f32;
        for i in 0..vertex_count {
            out[i] = data[(step * i as f32) as usize];
        }
    }
}

/// Evaluate relative (blend from reference) or absolute (time
/// interpolation, linear keys) shape keys for `vertex_count` vertices.
pub fn key_evaluate(key: &Key, vertex_count: usize) -> Option<Vec<[f32; 3]>> {
    if key.blocks.is_empty() || vertex_count == 0 {
        return None;
    }
    let mut out = vec![[0.0; 3]; vertex_count];
    if key.ty == KEY_RELATIVE {
        copy_resampled(&key.blocks[key.refkey], vertex_count, &mut out);
        for (index, kb) in key.blocks.iter().enumerate() {
            if index == key.refkey || kb.totelem != vertex_count || kb.curval == 0.0 {
                continue;
            }
            let (Some(data), Some(reference)) =
                (&kb.data, key.blocks[kb.relative].data.as_ref())
            else {
                continue;
            };
            for i in 0..vertex_count {
                for axis in 0..3 {
                    out[i][axis] += kb.curval * (data[i][axis] - reference[i][axis]);
                }
            }
        }
        Some(out)
    } else {
        let eval_time = (key.ctime / 100.0)
            .clamp(key.blocks.first().unwrap().pos, key.blocks.last().unwrap().pos);
        // Find the segment [i, i+1] containing eval_time.
        let mut segment = None;
        for i in 0..key.blocks.len().saturating_sub(1) {
            if eval_time >= key.blocks[i].pos && eval_time <= key.blocks[i + 1].pos {
                segment = Some(i);
                break;
            }
        }
        match segment {
            None => {
                let last = if eval_time <= key.blocks[0].pos { 0 } else { key.blocks.len() - 1 };
                copy_resampled(&key.blocks[last], vertex_count, &mut out);
                Some(out)
            }
            Some(i) => {
                let (a, b) = (&key.blocks[i], &key.blocks[i + 1]);
                if eval_time >= b.pos {
                    copy_resampled(b, vertex_count, &mut out);
                    return Some(out);
                }
                let t = (eval_time - a.pos) / (b.pos - a.pos);
                let mut from = vec![[0.0; 3]; vertex_count];
                let mut to = vec![[0.0; 3]; vertex_count];
                copy_resampled(a, vertex_count, &mut from);
                copy_resampled(b, vertex_count, &mut to);
                for v in 0..vertex_count {
                    for axis in 0..3 {
                        out[v][axis] = from[v][axis] * (1.0 - t) + to[v][axis] * t;
                    }
                }
                Some(out)
            }
        }
    }
}

/// Test fixture mirroring the upstream SetUp: a 4-vertex quad mesh.
pub struct ShapekeyFixture {
    pub verts: Vec<[f32; 3]>,
    pub key: Key,
}

impl ShapekeyFixture {
    pub fn new() -> Self {
        Self {
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            key: key_add(true),
        }
    }
    pub fn add_block_from_mesh(&mut self, name: &str) -> usize {
        let index = keyblock_add(&mut self.key, name);
        let verts = self.verts.clone();
        keyblock_convert_from_mesh(&mut self.key.blocks[index], &verts);
        index
    }
    pub fn evaluate(&self) -> Vec<[f32; 3]> {
        key_evaluate(&self.key, self.verts.len()).expect("evaluation succeeds")
    }
}

impl Default for ShapekeyFixture {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesh_key_creation() {
        let mut fx = ShapekeyFixture::new();
        assert!(fx.key.from_mesh);
        let base = keyblock_add(&mut fx.key, "base");
        assert_eq!(fx.key.refkey, base);
        assert_eq!(fx.key.elemsize, std::mem::size_of::<[f32; 3]>());
        assert!(fx.key.blocks[base].data.is_none());
        let verts = fx.verts.clone();
        keyblock_convert_from_mesh(&mut fx.key.blocks[base], &verts);
        assert_eq!(fx.key.blocks[base].totelem, 4);
        assert_eq!(fx.key.blocks[base].data.as_deref(), Some(verts.as_slice()));
    }

    #[test]
    fn mesh_key_evaluation_relative() {
        let mut fx = ShapekeyFixture::new();
        fx.key.ty = KEY_RELATIVE;
        fx.add_block_from_mesh("base");
        let one = fx.add_block_from_mesh("one");
        fx.key.blocks[one].data.as_mut().unwrap()[0] = [1.0, 1.0, 1.0];
        fx.key.blocks[one].curval = 1.0;
        assert_eq!(
            fx.evaluate(),
            vec![[1.0, 1.0, 1.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]
        );
        let two = fx.add_block_from_mesh("two");
        fx.key.blocks[two].data.as_mut().unwrap()[0] = [2.0, 2.0, 2.0];
        fx.key.blocks[two].data.as_mut().unwrap()[1] = [-1.0, -1.0, -1.0];
        fx.key.blocks[two].curval = 1.0;
        assert_eq!(
            fx.evaluate(),
            vec![[3.0, 3.0, 3.0], [-1.0, -1.0, -1.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]
        );
        fx.key.blocks[two].curval = 0.5;
        assert_eq!(
            fx.evaluate(),
            vec![[2.0, 2.0, 2.0], [0.0, -0.5, -0.5], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]
        );
        fx.key.blocks[two].curval = 2.0;
        assert_eq!(
            fx.evaluate(),
            vec![[5.0, 5.0, 5.0], [-3.0, -2.0, -2.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]
        );
    }

    #[test]
    fn mesh_key_evaluation_absolute() {
        let mut fx = ShapekeyFixture::new();
        fx.key.ty = KEY_NORMAL;
        let base = fx.add_block_from_mesh("base");
        fx.key.blocks[base].pos = 0.0;
        let one = fx.add_block_from_mesh("one");
        fx.key.blocks[one].pos = 1.0;
        fx.key.blocks[one].data.as_mut().unwrap()[1] = [1.0, 1.0, 1.0];
        let two = fx.add_block_from_mesh("two");
        fx.key.blocks[two].pos = 2.0;
        fx.key.blocks[two].data.as_mut().unwrap()[1] = [0.0, 0.0, 0.0];
        fx.key.blocks[two].data.as_mut().unwrap()[2] = [5.0, 5.0, 5.0];

        fx.key.ctime = 0.0;
        assert_eq!(fx.evaluate(), fx.verts);
        fx.key.ctime = 100.0;
        assert_eq!(fx.evaluate()[1], [1.0, 1.0, 1.0]);
        fx.key.ctime = 200.0;
        assert_eq!(
            fx.evaluate(),
            vec![[0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [5.0, 5.0, 5.0], [0.0, 1.0, 0.0]]
        );
        fx.key.ctime = 150.0;
        assert_eq!(
            fx.evaluate(),
            vec![[0.0, 0.0, 0.0], [0.5, 0.5, 0.5], [3.0, 3.0, 2.5], [0.0, 1.0, 0.0]]
        );
    }

    #[test]
    fn relative_unequal_element_count_is_ignored() {
        let mut fx = ShapekeyFixture::new();
        fx.key.ty = KEY_RELATIVE;
        fx.add_block_from_mesh("base");
        let one = keyblock_add(&mut fx.key, "one");
        fx.key.blocks[one].data = Some(vec![[0.0; 3], [5.0, 5.0, 5.0], [0.0; 3]]);
        fx.key.blocks[one].totelem = 3;
        fx.key.blocks[one].curval = 1.0;
        assert_eq!(fx.evaluate(), fx.verts);
    }

    #[test]
    fn absolute_unequal_element_count_resamples() {
        let mut fx = ShapekeyFixture::new();
        fx.key.ty = KEY_NORMAL;
        let base = fx.add_block_from_mesh("base");
        fx.key.blocks[base].pos = 0.0;
        let one = keyblock_add(&mut fx.key, "one");
        fx.key.blocks[one].pos = 1.0;
        fx.key.blocks[one].data = Some(vec![[1.0, 0.0, 0.0], [2.0, 0.0, 0.0]]);
        fx.key.blocks[one].totelem = 2;

        fx.key.ctime = 100.0;
        assert_eq!(
            fx.evaluate(),
            vec![[1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 0.0, 0.0]]
        );
        fx.key.ctime = 95.0;
        let expected = [[0.95, 0.0, 0.0], [1.0, 0.0, 0.0], [1.95, 0.05, 0.0], [1.9, 0.05, 0.0]];
        for (got, want) in fx.evaluate().iter().zip(expected) {
            for axis in 0..3 {
                assert!((got[axis] - want[axis]).abs() < 0.001);
            }
        }
        // More elements than vertices: extras are skipped by stepping.
        fx.key.blocks[one].data =
            Some((1..=8).map(|i| [i as f32, 0.0, 0.0]).collect());
        fx.key.blocks[one].totelem = 8;
        fx.key.ctime = 100.0;
        assert_eq!(
            fx.evaluate(),
            vec![[1.0, 0.0, 0.0], [3.0, 0.0, 0.0], [5.0, 0.0, 0.0], [7.0, 0.0, 0.0]]
        );
        fx.key.ctime = 95.0;
        let expected = [[0.95, 0.0, 0.0], [2.9, 0.0, 0.0], [4.8, 0.05, 0.0], [6.65, 0.05, 0.0]];
        for (got, want) in fx.evaluate().iter().zip(expected) {
            for axis in 0..3 {
                assert!((got[axis] - want[axis]).abs() < 0.001);
            }
        }
    }
}
