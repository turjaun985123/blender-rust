// BSL class layout: flattened member enumeration, base-class access paths
// and conversion indices, and std140/std430 size/alignment computation
// with implicit-padding diagnostics. Member/class graphs are stand-in
// records keyed by identifier.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/symbol_class.cc";
pub const ORIGINAL_LINES: u32 = 280;
pub const STATUS: &str = "written";

/// Member variable stand-in.
#[derive(Clone, Debug, Default)]
pub struct MemberVar {
    pub identifier: String,
    pub original: String,
    pub type_id: String,
    pub offset: i32,
    pub bit_offset: i32,
    pub array_dimensions: i32,
    /// -1 = unknown size, 0 = not an array.
    pub array_elements: i32,
    pub is_static: bool,
    pub loc: String,
}

/// Class stand-in with the fields layout computation reads/writes.
#[derive(Clone, Debug)]
pub struct ClassInfo {
    pub identifier: String,
    pub original: String,
    pub loc: String,
    pub base_classes: Vec<String>,
    pub members: Vec<MemberVar>,
    pub size: i32,
    pub align: i32,
    pub is_builtin: bool,
    pub is_enum: bool,
    pub is_union: bool,
    pub is_std140_compatible: bool,
    pub is_std430_compatible: bool,
}

impl Default for ClassInfo {
    fn default() -> Self {
        Self {
            identifier: String::new(),
            original: String::new(),
            loc: String::new(),
            base_classes: Vec::new(),
            members: Vec::new(),
            size: -1,
            align: -1,
            is_builtin: false,
            is_enum: false,
            is_union: false,
            is_std140_compatible: false,
            is_std430_compatible: false,
        }
    }
}

impl ClassInfo {
    pub fn builtin(identifier: &str, size: i32, align: i32) -> Self {
        Self {
            identifier: identifier.to_string(),
            original: identifier.to_string(),
            size,
            align,
            is_builtin: true,
            is_std140_compatible: true,
            is_std430_compatible: true,
            ..Self::default()
        }
    }
    pub fn has_inheritance(&self) -> bool {
        !self.base_classes.is_empty()
    }
    /// Non-static members in declaration order (input order here).
    pub fn non_static_members(&self) -> Vec<&MemberVar> {
        self.members.iter().filter(|m| !m.is_static).collect()
    }
}

/// Flattened leaf member: type, access path, absolute offset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemberNode {
    pub type_id: String,
    pub path: String,
    pub absolute_offset: i32,
}

/// Deferred diagnostic stand-in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutError {
    pub loc: String,
    pub diag: &'static str,
    pub param: String,
}

pub type ClassTable = HashMap<String, ClassInfo>;

fn get_flat_members_recursive(
    table: &ClassTable,
    cls: &ClassInfo,
    current_path: &str,
    current_offset: i32,
    out: &mut Vec<MemberNode>,
) -> Option<LayoutError> {
    for var in cls.non_static_members() {
        if var.bit_offset != 0 {
            continue;
        }
        let mut next_path = current_path.to_string();
        if !var.identifier.is_empty() {
            if !next_path.is_empty() {
                next_path.push('.');
            }
            next_path.push_str(&var.original);
        }
        let mut offset = current_offset + var.offset;
        if var.array_dimensions > 1 {
            return Some(LayoutError {
                loc: var.loc.clone(),
                diag: "ArrayMultidimensionalNotSupported",
                param: String::new(),
            });
        }
        let elements = if var.array_dimensions == 0 { 1 } else { var.array_elements };
        if elements == -1 {
            return Some(LayoutError {
                loc: var.loc.clone(),
                diag: "ArraySizeNotConstantExpression",
                param: String::new(),
            });
        }
        let member_type = table.get(&var.type_id);
        for i in 0..elements {
            let accessor = if var.array_dimensions > 0 {
                format!("[{i}]")
            } else {
                String::new()
            };
            match member_type {
                Some(ty) if ty.is_builtin => {
                    out.push(MemberNode {
                        type_id: ty.identifier.clone(),
                        path: format!("{next_path}{accessor}"),
                        absolute_offset: offset,
                    });
                    offset += ty.size;
                }
                Some(ty) => {
                    let err = get_flat_members_recursive(
                        table,
                        ty,
                        &format!("{next_path}{accessor}"),
                        offset,
                        out,
                    );
                    offset += ty.size;
                    if err.is_some() {
                        return err;
                    }
                }
                None => {
                    out.push(MemberNode {
                        type_id: var.type_id.clone(),
                        path: format!("{next_path}{accessor}"),
                        absolute_offset: offset,
                    });
                }
            }
        }
    }
    None
}

/// All leaf members flattened with access paths and absolute offsets.
pub fn get_all_members_flat(
    table: &ClassTable,
    cls: &ClassInfo,
) -> (Vec<MemberNode>, Option<LayoutError>) {
    let mut flat = Vec::new();
    let err = get_flat_members_recursive(table, cls, "", 0, &mut flat);
    (flat, err)
}

/// Access path to the first occurrence of `base` in the inheritance DAG
/// (e.g. `._B._A`), empty when `base` is not a base class. Recursive.
pub fn get_path_to_base_class(table: &ClassTable, cls: &ClassInfo, base: &str) -> String {
    for base_id in &cls.base_classes {
        if base_id == base {
            return format!("._ {base_id}").replace(' ', "");
        }
        if let Some(base_cls) = table.get(base_id) {
            let path = get_path_to_base_class(table, base_cls, base);
            if !path.is_empty() {
                return format!("._ {base_id}{path}").replace(' ', "");
            }
        }
    }
    String::new()
}

/// 1-based index of the first path to `base` in the hierarchy DAG, 0 when
/// `base` is not a base class. Ambiguous conversions are left for the C++
/// linting stage to detect. Recursive.
pub fn get_conversion_index(table: &ClassTable, cls: &ClassInfo, base: &str) -> i32 {
    // Upstream keeps the index at 1 for every direct base (depth measure).
    let conversion_index = 1;
    for base_id in &cls.base_classes {
        if base_id == base {
            return conversion_index;
        }
        if let Some(base_cls) = table.get(base_id) {
            let base_index = get_conversion_index(table, base_cls, base);
            if base_index != 0 {
                return conversion_index + base_index;
            }
        }
    }
    0
}

fn pad(size: i32, align: i32) -> i32 {
    if align <= 1 {
        return size;
    }
    (size + align - 1).div_euclid(align) * align
}

/// Compute size/alignment and std140/std430 compatibility for `cls_id`,
/// recursing into member types. When `report` is true, implicit padding
/// and incompatible member types produce diagnostics (the upstream error
/// handler); `check_std430` suppresses std140-only complaints.
pub fn ensure_size_and_align(
    table: &mut ClassTable,
    cls_id: &str,
    report: bool,
    check_std430: bool,
    errors: &mut Vec<LayoutError>,
) {
    let Some(cls) = table.get(cls_id) else { return };
    if cls.size != -1 && (!report || cls.is_builtin) {
        return;
    }
    let members: Vec<MemberVar> = cls.non_static_members().into_iter().cloned().collect();
    let is_union = cls.is_union;
    let has_inheritance = cls.has_inheritance();
    let cls_original = cls.original.clone();
    let cls_loc = cls.loc.clone();

    let mut size = 0i32;
    let mut align = 1i32;
    let mut std140 = !has_inheritance;
    let mut std430 = !has_inheritance;

    for var in &members {
        if var.bit_offset != 0 {
            // Aliased to the first bitfield member, which owns the storage.
            continue;
        }
        if report {
            let is_enum = table.get(&var.type_id).map(|c| c.is_enum).unwrap_or(false);
            if !is_enum {
                ensure_size_and_align(table, &var.type_id.clone(), true, check_std430, errors);
            } else {
                ensure_size_and_align(table, &var.type_id.clone(), false, check_std430, errors);
            }
        } else {
            ensure_size_and_align(table, &var.type_id.clone(), false, check_std430, errors);
        }
        let Some(member_cls) = table.get(&var.type_id).cloned() else { continue };

        let mut member_size = member_cls.size;
        if var.array_elements == 0 {
            // Not an array.
        } else if var.array_elements == -1 {
            std140 = false;
            std430 = false;
            if report {
                errors.push(LayoutError {
                    loc: var.loc.clone(),
                    diag: "ArraySizeNotConstantExpression",
                    param: String::new(),
                });
            }
        } else {
            if member_cls.size == 12 {
                // Arrays of float3 are padded to 16 bytes per element.
                std140 = false;
                if report {
                    errors.push(LayoutError {
                        loc: var.loc.clone(),
                        diag: "ImplicitPadding12BytesArrayElement",
                        param: String::new(),
                    });
                }
            } else if member_cls.size % 16 != 0 {
                std140 = false;
                if report && !check_std430 {
                    errors.push(LayoutError {
                        loc: var.loc.clone(),
                        diag: "ImplicitPaddingArrayElementStd140",
                        param: (16 - member_cls.size % 16).to_string(),
                    });
                }
            }
            member_size *= var.array_elements;
        }

        std140 &= member_cls.is_std140_compatible;
        std430 &= member_cls.is_std430_compatible;

        if report {
            let hint = if member_cls.is_enum {
                " because its underlying type is not 'uint' or 'int'"
            } else {
                match member_cls.identifier.as_str() {
                    "float3" => "; use 'packed_float3' instead",
                    "int3" => "; use 'packed_int3' instead",
                    "uint3" => "; use 'packed_uint3' instead",
                    "bool" => "; use 'bool32_t' instead",
                    "float3x3" => "; use 'float3x4' instead",
                    _ => "",
                }
            };
            if !std140 && !check_std430 {
                errors.push(LayoutError {
                    loc: var.loc.clone(),
                    diag: "TypeNotAllowedInUniformAndStorageBuffer",
                    param: format!("{}{}", member_cls.original, hint),
                });
            } else if !std430 {
                errors.push(LayoutError {
                    loc: var.loc.clone(),
                    diag: "TypeNotAllowedInStorageBuffer",
                    param: format!("{}{}", member_cls.original, hint),
                });
            }
        }

        if is_union {
            size = size.max(member_size);
        } else {
            // Structs and arrays align like float4; scalar builtins/enums
            // keep their own alignment.
            let member_align = if (member_cls.is_builtin || member_cls.is_enum)
                && var.array_dimensions == 0
            {
                member_cls.align
            } else {
                16
            };
            let padded = pad(size, member_align);
            std140 &= padded == size;
            std430 &= padded == size;
            if report && padded != size {
                errors.push(LayoutError {
                    loc: var.loc.clone(),
                    diag: "ImplicitPaddingBeforeMember",
                    param: format!("{} {}", padded - size, var.original),
                });
            }
            size = padded + member_size;
        }
        align = align.max(member_cls.align);

        if !member_cls.is_builtin && !member_cls.is_enum && member_cls.size % 16 != 0 {
            std140 = false;
            if report && !check_std430 {
                errors.push(LayoutError {
                    loc: var.loc.clone(),
                    diag: "TypeNotAllowedInUniformBufferImplicitPadding",
                    param: member_cls.original.clone(),
                });
            }
        }
    }

    if align > 0 {
        let padded = pad(size, align);
        if padded != size {
            std140 = false;
            std430 = false;
            if report {
                errors.push(LayoutError {
                    loc: cls_loc.clone(),
                    diag: "ImplicitPaddingAtEndOfStruct",
                    param: format!("{} {}", padded - size, cls_original),
                });
            }
        }
        size = padded;
    }

    if size == 0 {
        std140 = false;
        std430 = false;
        if report {
            errors.push(LayoutError {
                loc: cls_loc.clone(),
                diag: "EmptyClassNotSupportedInBuffer",
                param: String::new(),
            });
        }
    }
    // std140 struct size rounds up to a vec4 (16 bytes).
    if size % 16 != 0 {
        std140 = false;
        if report && !check_std430 {
            errors.push(LayoutError {
                loc: cls_loc,
                diag: "ImplicitPaddingAtEndOfStruct",
                param: format!("{} {}", 16 - size % 16, cls_original),
            });
        }
    }

    if let Some(cls) = table.get_mut(cls_id) {
        cls.size = size;
        cls.align = align;
        cls.is_std140_compatible = std140;
        cls.is_std430_compatible = std430;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(name: &str, ty: &str, offset: i32) -> MemberVar {
        MemberVar {
            identifier: name.into(),
            original: name.into(),
            type_id: ty.into(),
            offset,
            ..Default::default()
        }
    }

    fn table() -> ClassTable {
        let mut t = ClassTable::new();
        t.insert("float".into(), ClassInfo::builtin("float", 4, 4));
        t.insert("float4".into(), ClassInfo::builtin("float4", 16, 16));
        let mut inner = ClassInfo { identifier: "Inner".into(), original: "Inner".into(), ..Default::default() };
        inner.members = vec![member("x", "float", 0), member("y", "float4", 16)];
        t.insert("Inner".into(), inner);
        t
    }

    #[test]
    fn flat_members_paths_and_offsets() {
        let mut t = table();
        let mut outer = ClassInfo { identifier: "Outer".into(), ..Default::default() };
        let mut arr = member("items", "Inner", 32);
        arr.array_dimensions = 1;
        arr.array_elements = 2;
        outer.members = vec![member("head", "float", 0), arr];
        t.insert("Outer".into(), outer);
        // Inner size must be known for stride offsets.
        t.get_mut("Inner").unwrap().size = 32;
        let outer = t["Outer"].clone();
        let (flat, err) = get_all_members_flat(&t, &outer);
        assert!(err.is_none());
        let paths: Vec<&str> = flat.iter().map(|m| m.path.as_str()).collect();
        assert_eq!(paths, ["head", "items[0].x", "items[0].y", "items[1].x", "items[1].y"]);
        assert_eq!(flat[3].absolute_offset, 32 + 32);
    }

    #[test]
    fn base_path_and_conversion_index() {
        let mut t = ClassTable::new();
        let mk = |id: &str, bases: &[&str]| ClassInfo {
            identifier: id.into(),
            base_classes: bases.iter().map(|b| b.to_string()).collect(),
            ..Default::default()
        };
        t.insert("A".into(), mk("A", &[]));
        t.insert("B".into(), mk("B", &["A"]));
        t.insert("C".into(), mk("C", &["B"]));
        let c = t["C"].clone();
        assert_eq!(get_path_to_base_class(&t, &c, "A"), "._B._A");
        assert_eq!(get_path_to_base_class(&t, &c, "C"), "");
        assert_eq!(get_conversion_index(&t, &c, "B"), 1);
        assert_eq!(get_conversion_index(&t, &c, "A"), 2);
        assert_eq!(get_conversion_index(&t, &c, "Z"), 0);
    }

    #[test]
    fn size_align_and_padding_diagnostics() {
        let mut t = table();
        let mut errors = Vec::new();
        ensure_size_and_align(&mut t, "Inner", true, false, &mut errors);
        // float (4) padded to float4 alignment (16), + 16 = 32.
        assert_eq!(t["Inner"].size, 32);
        assert_eq!(t["Inner"].align, 16);
        assert!(!t["Inner"].is_std140_compatible);
        assert!(errors.iter().any(|e| e.diag == "ImplicitPaddingBeforeMember"));
    }

    #[test]
    fn union_size_is_max_member() {
        let mut t = table();
        let mut u = ClassInfo { identifier: "U".into(), is_union: true, ..Default::default() };
        u.members = vec![member("a", "float", 0), member("b", "float4", 0)];
        t.insert("U".into(), u);
        let mut errors = Vec::new();
        ensure_size_and_align(&mut t, "U", false, false, &mut errors);
        assert_eq!(t["U"].size, 16);
        assert!(errors.is_empty());
    }
}
