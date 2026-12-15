//! Rust model of upstream Blender file `intern/openvdb/openvdb_fwd.hh`.
//!
//! The original is a forward-declaration header: it includes only
//! OpenVDB's `Types.h` and `version.h` (explicitly *not* `openvdb.h`,
//! to avoid affecting other translation units) and forward-declares
//! the basic OpenVDB types inside the versioned namespace
//! (`openvdb::OPENVDB_VERSION_NAME`), then spells out the common
//! tree and grid type aliases built from them. Other Blender code
//! can then name e.g. `openvdb::FloatGrid` in declarations without
//! paying for the full OpenVDB headers.
//!
//! The Rust analogue is a set of opaque stand-in types with the same
//! generic structure: node types parameterised by value type and
//! `Log2Dim`, a four-level tree composed root → internal → internal
//! → leaf, grids parameterised by tree type, and every common alias
//! from the original, with the verified default dimensions
//! `N1 = 5, N2 = 4, N3 = 3`. The stand-ins carry no storage or
//! behaviour — like a forward declaration, they exist so signatures
//! can name the types; the real tree/grid implementations live in
//! the OpenVDB library itself.
//!
//! Note the original's deliberate quirk, preserved here: `Vec3S`
//! trees/grids hold `Vec3f` (single-precision) values while `Vec2S`
//! holds `Vec2s` and `Vec4S` holds `Vec4f` — the `S` suffix is
//! historical OpenVDB naming, not a uniform scalar type.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/openvdb/openvdb_fwd.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 111;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OpenVDB library types behind the forward declarations (Grid/GridBase/MetaMap/Transform/tree nodes/point arrays) are opaque stand-ins with no storage or behaviour";

/// Headers the original includes — and, by its own note, the only
/// OpenVDB headers includers of this file should see.
pub const INCLUDED_HEADERS: [&str; 2] = ["openvdb/Types.h", "openvdb/version.h"];

/// Default `Log2Dim` of the outer internal node in a `Tree4`
/// (`N1 = 5`: 32³ child slots).
pub const TREE4_N1: u32 = 5;
/// Default `Log2Dim` of the inner internal node (`N2 = 4`: 16³).
pub const TREE4_N2: u32 = 4;
/// Default `Log2Dim` of the leaf node (`N3 = 3`: 8³ voxels).
pub const TREE4_N3: u32 = 3;

/// Voxels along one axis of a node with the given `Log2Dim`.
pub const fn node_axis_len(log2_dim: u32) -> u32 {
    1 << log2_dim
}

/// Total voxel/child slots in a cubic node with the given `Log2Dim`.
pub const fn node_slot_count(log2_dim: u32) -> u32 {
    let axis = node_axis_len(log2_dim);
    axis * axis * axis
}

/// Index-space extent covered by one root child of a default
/// `Tree4`: `2^(N1+N2+N3)` voxels per axis (4096 for 5/4/3).
pub const fn tree4_root_child_extent() -> u32 {
    node_axis_len(TREE4_N1 + TREE4_N2 + TREE4_N3)
}

// ---------------------------------------------------------------------
// Value types named by the aliases (from `openvdb/Types.h`).
// Minimal stand-ins: fixed-size vectors and masks with the component
// types their names state (`d` = f64, `f`/`s` = f32, `i` = i32).
// ---------------------------------------------------------------------

/// `openvdb::Vec2d` — two f64 components.
pub type Vec2d = [f64; 2];
/// `openvdb::Vec2i` — two i32 components.
pub type Vec2i = [i32; 2];
/// `openvdb::Vec2s` — two f32 components.
pub type Vec2s = [f32; 2];
/// `openvdb::Vec3d` — three f64 components.
pub type Vec3d = [f64; 3];
/// `openvdb::Vec3i` — three i32 components.
pub type Vec3i = [i32; 3];
/// `openvdb::Vec3f` — three f32 components.
pub type Vec3f = [f32; 3];
/// `openvdb::Vec4f` — four f32 components.
pub type Vec4f = [f32; 4];

/// `openvdb::ValueMask` stand-in: the bitmask type stored in
/// topology/mask trees. Opaque; real bit operations are the
/// library's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ValueMask(pub u64);

/// `openvdb::PointIndex32` stand-in: 32-bit point index stored in
/// point-index trees.
pub type PointIndex32 = u32;

/// `openvdb::PointDataIndex32` stand-in: 32-bit index stored in
/// point-data trees.
pub type PointDataIndex32 = u32;

/// `openvdb::Index` stand-in: the unsigned index type used for
/// `Log2Dim` template parameters.
pub type Index = u32;

// ---------------------------------------------------------------------
// Forward-declared classes, as opaque stand-ins.
// ---------------------------------------------------------------------

/// `openvdb::GridBase` — type-erased base of all grids.
#[derive(Debug, Default)]
pub struct GridBase {
    _private: (),
}

/// `openvdb::MetaMap` — metadata map attached to grids.
#[derive(Debug, Default)]
pub struct MetaMap {
    _private: (),
}

/// `openvdb::Grid<TreeType>` — a grid over a tree type. Opaque:
/// naming the type is the whole point of the forward declaration.
#[derive(Debug)]
pub struct Grid<TreeType> {
    _marker: core::marker::PhantomData<fn() -> TreeType>,
}

/// `openvdb::math::Transform` — index/world space transform.
pub mod math {
    /// Opaque stand-in for `openvdb::math::Transform`.
    #[derive(Debug, Default)]
    pub struct Transform {
        _private: (),
    }
}

/// `openvdb::tree` — the tree node hierarchy.
pub mod tree {
    use core::marker::PhantomData;

    /// `tree::TreeBase` — type-erased base of all trees.
    #[derive(Debug, Default)]
    pub struct TreeBase {
        _private: (),
    }

    /// `tree::LeafNode<T, Log2Dim>` — leaf holding `2^Log2Dim`³
    /// values of type `T`.
    #[derive(Debug)]
    pub struct LeafNode<T, const LOG2_DIM: u32> {
        _marker: PhantomData<fn() -> T>,
    }

    /// `tree::InternalNode<ChildNodeType, Log2Dim>` — internal node
    /// with `2^Log2Dim`³ child slots.
    #[derive(Debug)]
    pub struct InternalNode<ChildNodeType, const LOG2_DIM: u32> {
        _marker: PhantomData<fn() -> ChildNodeType>,
    }

    /// `tree::RootNode<ChildNodeType>` — sparse root level.
    #[derive(Debug)]
    pub struct RootNode<ChildNodeType> {
        _marker: PhantomData<fn() -> ChildNodeType>,
    }

    /// `tree::Tree<RootNodeType>` — a whole tree.
    #[derive(Debug)]
    pub struct Tree<RootNodeType> {
        _marker: PhantomData<fn() -> RootNodeType>,
    }

    /// Forward-declared `Tree4` shape with explicit dimensions:
    /// root → internal(`N1`) → internal(`N2`) → leaf(`N3`). The
    /// original wraps this in a struct because the real `Tree4`
    /// alias cannot be forward-declared; here it is a plain alias
    /// since Rust aliases need no forward declaration.
    pub type Tree4Fwd<T, const N1: u32, const N2: u32, const N3: u32> =
        Tree<RootNode<InternalNode<InternalNode<LeafNode<T, N3>, N2>, N1>>>;

    /// `Tree4Fwd` with the original's default dimensions 5/4/3.
    pub type Tree4<T> = Tree4Fwd<T, 5, 4, 3>;
}

/// `openvdb::tools` — point-index tree/grid forward declarations.
pub mod tools {
    use super::{Grid, PointIndex32};
    use super::tree::{InternalNode, RootNode, Tree};
    use core::marker::PhantomData;

    /// `tools::PointIndexLeafNode<T, Log2Dim>`.
    #[derive(Debug)]
    pub struct PointIndexLeafNode<T, const LOG2_DIM: u32> {
        _marker: PhantomData<fn() -> T>,
    }

    /// `tools::PointIndexTree`: leaf `Log2Dim` 3, internal 4, then 5
    /// — the same 5/4/3 shape as `Tree4`, over `PointIndex32`.
    pub type PointIndexTree = Tree<
        RootNode<InternalNode<InternalNode<PointIndexLeafNode<PointIndex32, 3>, 4>, 5>>,
    >;

    /// `tools::PointIndexGrid`.
    pub type PointIndexGrid = Grid<PointIndexTree>;
}

/// `openvdb::points` — point-data tree/grid forward declarations.
pub mod points {
    use super::{Grid, PointDataIndex32};
    use super::tree::{InternalNode, RootNode, Tree};
    use core::marker::PhantomData;

    /// `points::PointDataLeafNode<T, Log2Dim>`.
    #[derive(Debug)]
    pub struct PointDataLeafNode<T, const LOG2_DIM: u32> {
        _marker: PhantomData<fn() -> T>,
    }

    /// `points::PointDataTree`: leaf `Log2Dim` 3, internal 4, then
    /// 5, over `PointDataIndex32`.
    pub type PointDataTree = Tree<
        RootNode<InternalNode<InternalNode<PointDataLeafNode<PointDataIndex32, 3>, 4>, 5>>,
    >;

    /// `points::PointDataGrid`.
    pub type PointDataGrid = Grid<PointDataTree>;

    /// `points::NullCodec` — no-op attribute compression codec.
    #[derive(Debug, Default)]
    pub struct NullCodec {
        _private: (),
    }

    /// `points::TypedAttributeArray<ValueType, Codec>`.
    #[derive(Debug)]
    pub struct TypedAttributeArray<ValueType, Codec> {
        _marker: PhantomData<fn() -> (ValueType, Codec)>,
    }
}

// ---------------------------------------------------------------------
// Common tree types (all `Tree4Fwd<T, 5, 4, 3>` in the original).
// ---------------------------------------------------------------------

/// `BoolTree`.
pub type BoolTree = tree::Tree4<bool>;
/// `DoubleTree`.
pub type DoubleTree = tree::Tree4<f64>;
/// `FloatTree`.
pub type FloatTree = tree::Tree4<f32>;
/// `Int8Tree`.
pub type Int8Tree = tree::Tree4<i8>;
/// `Int32Tree`.
pub type Int32Tree = tree::Tree4<i32>;
/// `Int64Tree`.
pub type Int64Tree = tree::Tree4<i64>;
/// `MaskTree`.
pub type MaskTree = tree::Tree4<ValueMask>;
/// `UInt32Tree`.
pub type UInt32Tree = tree::Tree4<u32>;
/// `Vec2DTree`.
pub type Vec2DTree = tree::Tree4<Vec2d>;
/// `Vec2ITree`.
pub type Vec2ITree = tree::Tree4<Vec2i>;
/// `Vec2STree`.
pub type Vec2STree = tree::Tree4<Vec2s>;
/// `Vec3DTree`.
pub type Vec3DTree = tree::Tree4<Vec3d>;
/// `Vec3ITree`.
pub type Vec3ITree = tree::Tree4<Vec3i>;
/// `Vec3STree` — holds `Vec3f`, per the original.
pub type Vec3STree = tree::Tree4<Vec3f>;
/// `Vec4STree` — holds `Vec4f`, per the original.
pub type Vec4STree = tree::Tree4<Vec4f>;
/// `ScalarTree` = `FloatTree`.
pub type ScalarTree = FloatTree;
/// `TopologyTree` = `MaskTree`.
pub type TopologyTree = MaskTree;
/// `Vec3dTree` = `Vec3DTree`.
pub type Vec3dTree = Vec3DTree;
/// `Vec3fTree` = `Vec3STree`.
pub type Vec3fTree = Vec3STree;
/// `Vec4fTree` = `Vec4STree`.
pub type Vec4fTree = Vec4STree;
/// `VectorTree` = `Vec3fTree`.
pub type VectorTree = Vec3fTree;

// ---------------------------------------------------------------------
// Common grid types (each `Grid<corresponding tree>`).
// ---------------------------------------------------------------------

/// `BoolGrid`.
pub type BoolGrid = Grid<BoolTree>;
/// `DoubleGrid`.
pub type DoubleGrid = Grid<DoubleTree>;
/// `FloatGrid`.
pub type FloatGrid = Grid<FloatTree>;
/// `Int8Grid`.
pub type Int8Grid = Grid<Int8Tree>;
/// `Int32Grid`.
pub type Int32Grid = Grid<Int32Tree>;
/// `Int64Grid`.
pub type Int64Grid = Grid<Int64Tree>;
/// `UInt32Grid`.
pub type UInt32Grid = Grid<UInt32Tree>;
/// `MaskGrid`.
pub type MaskGrid = Grid<MaskTree>;
/// `Vec3DGrid`.
pub type Vec3DGrid = Grid<Vec3DTree>;
/// `Vec2IGrid`.
pub type Vec2IGrid = Grid<Vec2ITree>;
/// `Vec3IGrid`.
pub type Vec3IGrid = Grid<Vec3ITree>;
/// `Vec2SGrid`.
pub type Vec2SGrid = Grid<Vec2STree>;
/// `Vec3SGrid`.
pub type Vec3SGrid = Grid<Vec3STree>;
/// `Vec4SGrid`.
pub type Vec4SGrid = Grid<Vec4STree>;
/// `ScalarGrid` = `FloatGrid`.
pub type ScalarGrid = FloatGrid;
/// `TopologyGrid` = `MaskGrid`.
pub type TopologyGrid = MaskGrid;
/// `Vec3dGrid` = `Vec3DGrid`.
pub type Vec3dGrid = Vec3DGrid;
/// `Vec2fGrid` = `Vec2SGrid`.
pub type Vec2fGrid = Vec2SGrid;
/// `Vec3fGrid` = `Vec3SGrid`.
pub type Vec3fGrid = Vec3SGrid;
/// `Vec4fGrid` = `Vec4SGrid`.
pub type Vec4fGrid = Vec4SGrid;
/// `VectorGrid` = `Vec3fGrid`.
pub type VectorGrid = Vec3fGrid;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_dimensions_are_5_4_3() {
        assert_eq!((TREE4_N1, TREE4_N2, TREE4_N3), (5, 4, 3));
        assert_eq!(node_axis_len(TREE4_N3), 8);
        assert_eq!(node_slot_count(TREE4_N3), 512);
        assert_eq!(node_slot_count(TREE4_N2), 4096);
        assert_eq!(node_slot_count(TREE4_N1), 32768);
        assert_eq!(tree4_root_child_extent(), 4096);
    }

    #[test]
    fn only_types_and_version_headers_included() {
        assert_eq!(INCLUDED_HEADERS, ["openvdb/Types.h", "openvdb/version.h"]);
    }

    #[test]
    fn aliases_name_the_same_types() {
        // Type-identity checks: these only compile if the alias
        // chains match the original exactly.
        fn same<T>(_: &T, _: &T) {}
        let scalar: Option<ScalarTree> = None;
        let float: Option<FloatTree> = None;
        same(&scalar, &float);
        let vector: Option<VectorGrid> = None;
        let vec3s: Option<Vec3SGrid> = None;
        same(&vector, &vec3s);
        let topology: Option<TopologyGrid> = None;
        let mask: Option<MaskGrid> = None;
        same(&topology, &mask);
    }

    #[test]
    fn point_trees_are_nameable() {
        let _: Option<tools::PointIndexGrid> = None;
        let _: Option<points::PointDataGrid> = None;
        let _: Option<points::TypedAttributeArray<f32, points::NullCodec>> = None;
        let _ = points::NullCodec::default();
        let _ = math::Transform::default();
        let _ = GridBase::default();
        let _ = MetaMap::default();
        let _ = tree::TreeBase::default();
    }
}
