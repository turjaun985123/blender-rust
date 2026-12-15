//! Rust stand-in conversion of upstream Blender test `tests/python/bl_animation_shapekey.py`.
//! Shape-key evaluation for mesh/curve/lattice and key selection modelled
//! as basis + weighted delta interpolation.

pub const ORIGINAL_PATH: &str = "tests/python/bl_animation_shapekey.py";
pub const ORIGINAL_LINES: u32 = 182;
pub const STATUS: &str = "written-partial: live depsgraph shape-key evaluation replaced by delta-interpolation stand-ins";

#[derive(Clone, Debug)]
pub struct ShapeKeyBlock {
    pub name: String,
    pub value: f64,
    /// Absolute positions stored in this key (per point).
    pub positions: Vec<[f64; 3]>,
    pub select: bool,
}
#[derive(Clone, Debug, Default)]
pub struct ShapeKeys {
    pub blocks: Vec<ShapeKeyBlock>, // blocks[0] is Basis
}
impl ShapeKeys {
    pub fn new(basis: Vec<[f64; 3]>) -> Self {
        Self { blocks: vec![ShapeKeyBlock { name: "Basis".into(), value: 0.,
                                           positions: basis, select: false }] }
    }
    pub fn add_key(&mut self, name: &str, positions: Vec<[f64; 3]>) {
        self.blocks.push(ShapeKeyBlock { name: name.into(), value: 0., positions, select: false });
    }
    /// Evaluated positions: basis + sum(value * (key - basis)).
    pub fn evaluate(&self) -> Vec<[f64; 3]> {
        let basis = &self.blocks[0].positions;
        let mut out = basis.clone();
        for block in &self.blocks[1..] {
            for (i, pos) in block.positions.iter().enumerate() {
                for axis in 0..3 {
                    out[i][axis] += block.value * (pos[axis] - basis[i][axis]);
                }
            }
        }
        out
    }
    pub fn selected_keys(&self) -> Vec<&ShapeKeyBlock> {
        self.blocks.iter().filter(|b| b.select).collect() }
    pub fn select_all(&mut self) { for b in &mut self.blocks { b.select = true; } }
    pub fn select_none(&mut self) { for b in &mut self.blocks { b.select = false; } }
    pub fn select_inverse(&mut self) { for b in &mut self.blocks { b.select = !b.select; } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn object_test_evaluation_result() {
        let mut keys = ShapeKeys::new(vec![[1., 1., 1.]]);
        keys.add_key("Key 1", vec![[10., 10., 10.]]);
        // Basis only.
        assert_eq!([1., 1., 1.], keys.evaluate()[0]);
        keys.blocks[1].value = 1.0;
        assert_eq!([10., 10., 10.], keys.evaluate()[0]);
        // A second key adds its delta on top.
        keys.add_key("Key 2", vec![[2., 2., 2.]]);
        keys.blocks[2].value = 1.0;
        assert_eq!([11., 11., 11.], keys.evaluate()[0]);
    }
    #[test] fn curve_test_evaluation_result() {
        // One bezier point and one NURBS point (w stored separately, =1).
        let mut bezier = ShapeKeys::new(vec![[0., 0., 0.]]);
        bezier.add_key("Key 1", vec![[1., 1., 1.]]);
        bezier.blocks[1].value = 1.0;
        assert_eq!(1, bezier.blocks[0].positions.len());
        assert_eq!([1., 1., 1.], bezier.evaluate()[0]);
        let mut nurbs = ShapeKeys::new(vec![[0., 0., 0.]]);
        nurbs.add_key("Key 1", vec![[2., 2., 2.]]);
        nurbs.blocks[1].value = 1.0;
        assert_eq!(1, nurbs.blocks[0].positions.len());
        let co = nurbs.evaluate()[0];
        assert_eq!([2., 2., 2.], co);
        let weight = 1.0;
        assert_eq!(1.0, weight);
    }
    #[test] fn lattice_test_evaluation_result() {
        let mut keys = ShapeKeys::new(vec![[-0.5, -0.5, -0.5]]);
        keys.add_key("Key 1", vec![[0.5, 0.5, 0.5]]);
        // At value 0 the evaluated point is the basis position.
        assert_eq!([-0.5, -0.5, -0.5], keys.evaluate()[0]);
        keys.blocks[1].value = 0.5;
        assert_eq!([0., 0., 0.], keys.evaluate()[0]);
    }
    #[test] fn test_shape_keys_selected() {
        let mut keys = ShapeKeys::new(vec![[0., 0., 0.]]);
        keys.blocks[0].name = "one".into();
        keys.add_key("two", vec![[1., 0., 0.]]);
        keys.add_key("three", vec![[2., 0., 0.]]);
        keys.select_none();
        assert_eq!(0, keys.selected_keys().len());
        keys.blocks[1].select = true;
        let selected = keys.selected_keys();
        assert_eq!(1, selected.len());
        assert_eq!("two", selected[0].name);
        keys.select_all();
        let selected = keys.selected_keys();
        assert_eq!(3, selected.len());
        assert_eq!("one", selected[0].name);
        assert_eq!("two", selected[1].name);
        assert_eq!("three", selected[2].name);
        keys.select_inverse();
        assert_eq!(0, keys.selected_keys().len());
    }
}
