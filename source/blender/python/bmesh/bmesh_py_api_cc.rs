//! Conversion of upstream Blender file `source/blender/python/bmesh/bmesh_py_api.cc` (commit 7d892b4e).
//! Python bridge logic over stand-ins; the CPython C-API runtime itself
//! is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/bmesh_py_api.cc";
pub const ORIGINAL_LINES: u32 = 243;
pub const STATUS: &str =
    "written-partial: CPython C-API runtime (PyArg_ParseTupleAndKeywords, PyModule_Create/AddObject, sys.modules registration); BMesh/edit-mesh allocation in bmesh/blenkernel";

pub const MODULE_NAME: &str = "bmesh";
pub const MODULE_DOC: &str =
    "This module provides access to Blender's bmesh data structures.\n\n.. include:: include__bmesh.rst\n";

/// `BPY_BMFLAG_*` values for wrapped meshes.
pub const BMFLAG_NOP: i32 = 0;
pub const BMFLAG_IS_WRAPPED: i32 = 1;

/// Select mode set on a fresh BMesh (`SCE_SELECT_VERTEX`).
pub const SELECT_VERTEX: u8 = 1;

/// BMesh stand-in: identity, tool-flag (operator) support, select mode,
/// and the wrapper flag distinguishing owned from edit-mode meshes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BMesh {
    pub id: u64,
    pub use_toolflags: bool,
    pub selectmode: u8,
    pub flag: i32,
    pub valid: bool,
}
impl BMesh {
    pub fn is_wrapped(&self) -> bool {
        self.flag == BMFLAG_IS_WRAPPED
    }
}

/// Mesh stand-in with optional edit-mesh presence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mesh {
    pub id: u64,
    pub has_edit_mesh: bool,
    pub edit_bmesh_id: u64,
}

/// Error type mirroring the Python exceptions raised upstream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BMeshApiError {
    /// `ValueError`: mesh not in edit mode.
    NotInEditMode,
    /// Type error from RNA pointer conversion (wrong object type).
    WrongType { expected: &'static str, got: String },
}
impl BMeshApiError {
    pub fn message(&self) -> String {
        match self {
            BMeshApiError::NotInEditMode => "The mesh must be in editmode".to_string(),
            BMeshApiError::WrongType { expected, got } => {
                format!("expected {expected}, not {got}")
            }
        }
    }
    pub fn exception_name(&self) -> &'static str {
        match self {
            BMeshApiError::NotInEditMode => "ValueError",
            BMeshApiError::WrongType { .. } => "TypeError",
        }
    }
}

/// Keyword argument specs (`kwlist` + parse format) for each method.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MethodSpec {
    pub name: &'static str,
    pub keywords: &'static [&'static str],
    pub doc: &'static str,
}
pub const METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "new",
        keywords: &["use_operators"],
        doc: ".. function:: new(*, use_operators=True)\n\n   :param use_operators: Support calling operators in :mod:`bmesh.ops` (uses some extra memory per vert/edge/face).\n   :type use_operators: bool\n   :return: Return a new, empty BMesh.\n   :rtype: :class:`bmesh.types.BMesh`\n",
    },
    MethodSpec {
        name: "from_edit_mesh",
        keywords: &[],
        doc: ".. function:: from_edit_mesh(mesh)\n\n   Return a BMesh from this mesh, currently the mesh must already be in editmode.\n\n   :param mesh: The editmode mesh.\n   :type mesh: :class:`bpy.types.Mesh`\n   :return: the BMesh associated with this mesh.\n   :rtype: :class:`bmesh.types.BMesh`\n",
    },
    MethodSpec {
        name: "update_edit_mesh",
        keywords: &["mesh", "loop_triangles", "destructive"],
        doc: ".. function:: update_edit_mesh(mesh, *, loop_triangles=True, destructive=True)\n\n   Update the mesh after changes to the BMesh in editmode, optionally recalculating n-gon tessellation.\n\n   :param mesh: The editmode mesh.\n   :type mesh: :class:`bpy.types.Mesh`\n   :param loop_triangles: Option to recalculate n-gon tessellation.\n   :type loop_triangles: bool\n   :param destructive: Use when geometry has been added or removed.\n   :type destructive: bool\n",
    },
];

/// `bpy_bm_new(*, use_operators=True)`: fresh empty BMesh, vertex
/// select mode, not wrapped. `use_operators` maps to `use_toolflags`.
pub fn bm_new(id: u64, use_operators: Option<bool>) -> BMesh {
    BMesh {
        id,
        use_toolflags: use_operators.unwrap_or(true),
        selectmode: SELECT_VERTEX,
        flag: BMFLAG_NOP,
        valid: true,
    }
}

/// `bpy_bm_from_edit_mesh(mesh)`: wrapped BMesh owned by edit mode;
/// `ValueError` when the mesh is not in edit mode.
pub fn bm_from_edit_mesh(mesh: &Mesh) -> Result<BMesh, BMeshApiError> {
    if !mesh.has_edit_mesh {
        return Err(BMeshApiError::NotInEditMode);
    }
    Ok(BMesh {
        id: mesh.edit_bmesh_id,
        use_toolflags: true,
        selectmode: SELECT_VERTEX,
        flag: BMFLAG_IS_WRAPPED,
        valid: true,
    })
}

/// Record of an `EDBM_update_extern` call made by `update_edit_mesh`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditMeshUpdate {
    pub mesh_id: u64,
    pub loop_triangles: bool,
    pub destructive: bool,
}

/// `bpy_bm_update_edit_mesh(mesh, *, loop_triangles=True,
/// destructive=True)`: validates edit mode, then records the update
/// (returns `None` in Python).
pub fn bm_update_edit_mesh(
    mesh: &Mesh,
    loop_triangles: Option<bool>,
    destructive: Option<bool>,
) -> Result<EditMeshUpdate, BMeshApiError> {
    if !mesh.has_edit_mesh {
        return Err(BMeshApiError::NotInEditMode);
    }
    Ok(EditMeshUpdate {
        mesh_id: mesh.id,
        loop_triangles: loop_triangles.unwrap_or(true),
        destructive: destructive.unwrap_or(true),
    })
}

/// Type-initialisation order in `BPyInit_bmesh`, before module creation.
pub const TYPE_INIT_ORDER: &[&str] = &[
    "BPy_BM_init_types",
    "BPy_BM_init_types_select",
    "BPy_BM_init_types_customdata",
    "BPy_BM_init_types_meshdata",
];

/// Submodule registration order; each is also added to `sys.modules`
/// under its qualified name.
pub const SUBMODULE_INIT_ORDER: &[(&str, &str)] = &[
    ("types", "BPyInit_bmesh_types"),
    ("ops", "BPyInit_bmesh_ops"),
    ("utils", "BPyInit_bmesh_utils"),
    ("geometry", "BPyInit_bmesh_geometry"),
];

/// Stand-in result of `BPyInit_bmesh`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BMeshModule {
    pub name: &'static str,
    pub methods: Vec<&'static str>,
    pub submodules: Vec<String>,
    pub sys_modules_entries: Vec<String>,
}
pub fn init_bmesh() -> BMeshModule {
    let submodules: Vec<String> = SUBMODULE_INIT_ORDER
        .iter()
        .map(|(name, _)| name.to_string())
        .collect();
    let sys_modules_entries = submodules
        .iter()
        .map(|name| format!("{MODULE_NAME}.{name}"))
        .collect();
    BMeshModule {
        name: MODULE_NAME,
        methods: METHODS.iter().map(|m| m.name).collect(),
        submodules,
        sys_modules_entries,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_defaults() {
        let bm = bm_new(1, None);
        assert!(bm.use_toolflags && !bm.is_wrapped());
        assert_eq!(bm.selectmode, SELECT_VERTEX);
        assert!(!bm_new(2, Some(false)).use_toolflags);
    }
    #[test]
    fn edit_mesh_paths() {
        let object_mode = Mesh { id: 5, has_edit_mesh: false, edit_bmesh_id: 0 };
        assert_eq!(bm_from_edit_mesh(&object_mode), Err(BMeshApiError::NotInEditMode));
        assert_eq!(
            bm_update_edit_mesh(&object_mode, None, None),
            Err(BMeshApiError::NotInEditMode)
        );
        let edit = Mesh { id: 5, has_edit_mesh: true, edit_bmesh_id: 9 };
        let wrapped = bm_from_edit_mesh(&edit).unwrap();
        assert!(wrapped.is_wrapped() && wrapped.id == 9);
        let update = bm_update_edit_mesh(&edit, Some(false), None).unwrap();
        assert_eq!(
            update,
            EditMeshUpdate { mesh_id: 5, loop_triangles: false, destructive: true }
        );
    }
    #[test]
    fn module_shape() {
        let module = init_bmesh();
        assert_eq!(module.methods, vec!["new", "from_edit_mesh", "update_edit_mesh"]);
        assert_eq!(module.sys_modules_entries[1], "bmesh.ops");
        assert_eq!(TYPE_INIT_ORDER.len(), 4);
    }
}
