// Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/union.cc`.
//
// Self-contained; not module-wired. Written, not run (write-only
// program). The size/accessor text generation is mirrored over an
// explicit member model; the token-stream mutation plumbing that
// feeds it upstream lives in sibling files outside this batch.

use std::collections::HashMap;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/union.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 518;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: member model, builtin sizes, placeholder/accessor generation and setter/accessor-template rewrites mirrored; parser scope iteration and mutation application omitted";

/// One member of a union or host-shared struct.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Member {
    pub type_name: String,
    pub name: String,
    pub offset: usize,
    pub size: usize,
    pub is_enum: bool,
}

impl Member {
    pub fn new(
        type_name: impl Into<String>,
        name: impl Into<String>,
        offset: usize,
        size: usize,
        is_enum: bool,
    ) -> Self {
        Self {
            type_name: type_name.into(),
            name: name.into(),
            offset,
            size,
            is_enum,
        }
    }

    /// Builtin trivial types carry an empty type name in the table.
    pub fn is_trivial(&self) -> bool {
        self.type_name.is_empty()
    }
}

/// A named union declaration inside a struct.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UnionDecl {
    pub struct_name: String,
    pub union_index: usize,
    pub members: Vec<Member>,
    pub host_shared: bool,
}

impl UnionDecl {
    pub fn union_name(&self) -> String {
        format!("union{}", self.union_index)
    }
    pub fn union_type(&self) -> String {
        format!("{}_{}", self.struct_name, self.union_name())
    }
    /// Member declaration inserted in place of the anonymous union.
    pub fn member_declaration(&self) -> String {
        let decl = format!("{} {};", self.union_type(), self.union_name());
        if self.host_shared {
            format!("struct {decl}")
        } else {
            decl
        }
    }
    /// Placeholder struct emitted before the containing struct; storage
    /// is fixed up once the union size is known.
    pub fn placeholder_declaration(&self) -> Result<String, String> {
        let first = self.members.first().ok_or_else(|| "Empty union".to_string())?;
        Ok(format!(
            "struct [[host_shared]] {} {{\n  {} {};\n}};\n",
            self.union_type(),
            first.type_name,
            first.name
        ))
    }
}

/// Whether a struct's size is known: only host-shared structs qualify.
pub fn is_struct_size_known(attributes: &[&str]) -> bool {
    attributes.contains(&"host_shared")
}

fn trivial(size: usize) -> Vec<Member> {
    vec![Member::new("", "", 0, size, false)]
}

fn vec_members(elem: &str, count: usize) -> Vec<Member> {
    (0..count)
        .map(|i| Member::new(elem, format!("[{i}]"), i * 16, 16, false))
        .collect()
}

/// Builtin type member table, exactly the upstream seed entries.
pub fn builtin_struct_members() -> HashMap<String, Vec<Member>> {
    let mut map: HashMap<String, Vec<Member>> = HashMap::new();
    for (name, size) in [
        ("float", 4usize),
        ("float2", 8),
        ("float4", 16),
        ("bool32_t", 4),
        ("int", 4),
        ("int2", 8),
        ("int4", 16),
        ("uint", 4),
        ("uint2", 8),
        ("uint4", 16),
        ("string_t", 4),
        ("packed_float3", 12),
        ("packed_int3", 12),
        ("packed_uint3", 12),
    ] {
        map.insert(name.to_string(), trivial(size));
    }
    map.insert("float2x4".to_string(), vec_members("float4", 2));
    map.insert("float3x4".to_string(), vec_members("float4", 3));
    map.insert("float4x4".to_string(), vec_members("float4", 4));
    map
}

/// Total byte size of a known type, or 0 when unknown.
pub fn type_size(
    struct_members: &HashMap<String, Vec<Member>>,
    type_name: &str,
) -> usize {
    match struct_members.get(type_name) {
        None => 0,
        Some(members) => members.iter().map(|m| m.size).sum(),
    }
}

/// One declared field of a host-shared struct, before sizing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldDecl {
    pub type_name: String,
    pub name: String,
    pub array_size: Option<usize>,
    pub is_enum: bool,
}

/// Populate the member list of one host-shared struct, expanding
/// arrays element by element. Unknown non-enum types contribute no
/// member but still advance the offset by the default scalar size,
/// matching the upstream bookkeeping.
pub fn populate_struct_members(
    struct_members: &HashMap<String, Vec<Member>>,
    fields: &[FieldDecl],
) -> Vec<Member> {
    let mut members = Vec::new();
    let mut offset = 0usize;
    for field in fields {
        let mut size = 4usize;
        let array_size = field.array_size.unwrap_or(1);
        for i in 0..array_size {
            let mut name = field.name.clone();
            if field.array_size.is_some() {
                name += &format!("[{i}]");
            }
            if !field.is_enum {
                size = type_size(struct_members, &field.type_name);
                if size != 0 {
                    members.push(Member::new(
                        field.type_name.clone(),
                        format!(".{name}"),
                        offset,
                        size,
                        false,
                    ));
                }
            } else {
                members.push(Member::new(
                    field.type_name.clone(),
                    format!(".{name}"),
                    offset,
                    size,
                    true,
                ));
            }
            offset += size;
        }
    }
    members
}

/// Storage member declarations replacing a placeholder union struct:
/// float4 chunks, with float/float2/float3 tails.
pub fn placeholder_storage_members(size: usize) -> Result<Vec<String>, String> {
    if size == 0 {
        return Err(
            "Can't infer size of member. Type must be defined in this file and have \
             the [[host_shared]] attribute."
                .to_string(),
        );
    }
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < size {
        let member_size = size - i;
        let data_type = match member_size {
            4 => "float",
            8 => "float2",
            12 => "float3",
            _ => "float4",
        };
        out.push(format!("{data_type} data{};", i / 16));
        i += 16;
    }
    Ok(out)
}

fn effective_type<'a>(union_member: &'a Member, struct_member: &'a Member) -> &'a str {
    if struct_member.is_trivial() {
        &union_member.type_name
    } else {
        &struct_member.type_name
    }
}

fn effective_is_enum(union_member: &Member, struct_member: &Member) -> bool {
    if struct_member.is_trivial() {
        union_member.is_enum
    } else {
        struct_member.is_enum
    }
}

/// Bit-cast expression reading a member out of float storage.
pub fn member_from_float(
    union_member: &Member,
    struct_member: &Member,
    access: &str,
) -> String {
    let type_name = effective_type(union_member, struct_member);
    if effective_is_enum(union_member, struct_member) {
        return format!("{}(floatBitsToUint({access}))", struct_member.type_name);
    }
    if type_name.starts_with("uint") {
        return format!("floatBitsToUint({access})");
    }
    if type_name.starts_with("int") {
        return format!("floatBitsToInt({access})");
    }
    if type_name == "bool" {
        return format!("floatBitsToInt({access}) != 0");
    }
    access.to_string()
}

/// Bit-cast expression writing a member into float storage.
pub fn member_to_float(
    union_member: &Member,
    struct_member: &Member,
    access: &str,
) -> String {
    let type_name = effective_type(union_member, struct_member);
    if effective_is_enum(union_member, struct_member) {
        return format!("uintBitsToFloat(uint({access}))");
    }
    if type_name.starts_with("uint") {
        return format!("uintBitsToFloat({access})");
    }
    if type_name.starts_with("int") {
        return format!("intBitsToFloat({access})");
    }
    if type_name == "bool" {
        return format!("intBitsToFloat(int({access}))");
    }
    access.to_string()
}

/// Swizzle access into the float4 storage chunks for one member.
pub fn union_data_access(struct_member: &Member, union_size: usize) -> String {
    let offset = struct_member.offset;
    let mut access = format!(".data{}", offset / 16);
    match struct_member.size {
        12 => access += ".xyz",
        8 => access += if offset % 16 == 0 { ".xy" } else { ".zw" },
        4 => match offset % 16 {
            0 => {
                // Special case if the last member is a scalar.
                if union_size - offset != 4 {
                    access += ".x";
                }
            }
            4 => access += ".y",
            8 => access += ".z",
            12 => access += ".w",
            _ => {}
        },
        _ => {}
    }
    access
}

fn member_data_access(struct_member: &Member) -> &str {
    if struct_member.is_trivial() {
        ""
    } else {
        &struct_member.name
    }
}

fn check_union_size(
    struct_members: &HashMap<String, Vec<Member>>,
    union_type: &str,
    members: &[Member],
) -> Result<usize, String> {
    let union_size = type_size(struct_members, union_type);
    if union_size == 0 {
        return Err(
            "Can't infer size of member. Type must be defined in this file and have \
             the [[host_shared]] attribute."
                .to_string(),
        );
    }
    let last = members
        .last()
        .ok_or_else(|| "union has members of different sizes".to_string())?;
    if last.offset + last.size != union_size {
        return Err("union has members of different sizes".to_string());
    }
    Ok(union_size)
}

/// Getter method text for one union member.
pub fn create_getter(
    struct_members: &HashMap<String, Vec<Member>>,
    union_type: &str,
    union_var: &str,
    union_member: &Member,
    members: &[Member],
) -> Result<String, String> {
    let union_size = check_union_size(struct_members, union_type, members)?;
    let mut body = String::from("{\n");
    body += &format!("  {} val;\n", union_member.type_name);
    for member in members {
        let to_var = format!("val{}", member_data_access(member));
        let access = format!(
            "this_.{union_var}{}",
            union_data_access(member, union_size)
        );
        body += &format!(
            "  {to_var} = {};\n",
            member_from_float(union_member, member, &access)
        );
    }
    body += "  return val;\n}\n";
    Ok(format!(
        "\n{} {}() const {body}",
        union_member.type_name, union_member.name
    ))
}

/// Setter method text for one union member.
pub fn create_setter(
    struct_members: &HashMap<String, Vec<Member>>,
    union_type: &str,
    union_var: &str,
    union_member: &Member,
    members: &[Member],
) -> Result<String, String> {
    let union_size = check_union_size(struct_members, union_type, members)?;
    let mut body = String::from("{\n");
    for member in members {
        let to_var = format!(
            "this->{union_var}{}",
            union_data_access(member, union_size)
        );
        let access = format!("value{}", member_data_access(member));
        body += &format!(
            "  {to_var} = {};\n",
            member_to_float(union_member, member, &access)
        );
    }
    body += "}\n";
    Ok(format!(
        "\nvoid {}_set_({} value) {body}",
        union_member.name, union_member.type_name
    ))
}

/// Expand nested struct members one level; returns true when an
/// expansion happened and flattening should run again.
pub fn flatten_members(
    struct_members: &HashMap<String, Vec<Member>>,
    members: &mut Vec<Member>,
) -> Result<bool, String> {
    let mut dst: Vec<Member> = Vec::with_capacity(members.len());
    let mut expanded = false;
    for member in members.iter() {
        if member.is_trivial() || member.is_enum {
            dst.push(member.clone());
            continue;
        }
        let nested = struct_members.get(&member.type_name).ok_or_else(|| {
            "Unknown type encountered while unwrapping union. Contained types must be \
             defined in this file and decorated with [[host_shared]] attribute."
                .to_string()
        })?;
        for nested_member in nested {
            if nested_member.is_trivial() || nested_member.is_enum {
                dst.push(member.clone());
            } else {
                expanded = true;
                let mut expanded_member = nested_member.clone();
                expanded_member.name = format!("{}{}", member.name, nested_member.name);
                expanded_member.offset = member.offset + nested_member.offset;
                dst.push(expanded_member);
            }
        }
    }
    *members = dst;
    Ok(expanded)
}

/// Generate getter+setter text for every member of one union type.
/// Mirrors the final lowering pass over a containing struct.
pub fn lower_union_accessors(
    struct_members: &HashMap<String, Vec<Member>>,
    union_type: &str,
    union_var: &str,
    union_members: &[Member],
) -> Result<String, String> {
    let mut out = String::new();
    for member in union_members {
        let structure = struct_members.get(&member.type_name).ok_or_else(|| {
            "Unknown union member type. Type must be defined in this file and decorated \
             with [[host_shared]] attribute."
                .to_string()
        })?;
        let mut structure = structure.clone();
        while flatten_members(struct_members, &mut structure)? {}
        out += &create_getter(struct_members, union_type, union_var, member, &structure)?;
        out += &create_setter(struct_members, union_type, union_var, member, &structure)?;
    }
    Ok(out)
}

/// Rewrite `a.b() = c;` assignments into `a.b_set_(c);` calls.
/// Text-level mirror of the token-pattern rewrite: an identifier call
/// with empty arguments immediately followed by `=` (not `==`).
pub fn lower_union_setters(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut out = String::with_capacity(source.len());
    let mut i = 0usize;
    while i < bytes.len() {
        // Identifier start?
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let ident = &source[start..i];
            // Empty call then assignment?
            if source[i..].starts_with("()") {
                let mut j = i + 2;
                while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t') {
                    j += 1;
                }
                if j < bytes.len()
                    && bytes[j] == b'='
                    && bytes.get(j + 1) != Some(&b'=')
                {
                    // Value runs to the terminating semicolon.
                    if let Some(semi_rel) = source[j..].find(';') {
                        let value = source[j + 1..j + semi_rel].trim();
                        out += ident;
                        out += "_set_(";
                        out += value;
                        out += ");";
                        i = j + semi_rel + 1;
                        continue;
                    }
                }
            }
            out += ident;
            continue;
        }
        // Copy one UTF-8 char.
        let ch_len = source[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        out += &source[i..i + ch_len];
        i += ch_len;
    }
    out
}

/// Rewrite `a.bitfieldExtract(1, 2) = c;` into
/// `a.bitfieldInsertAssign(c, 1, 2);` (statement-level mirror).
pub fn lower_bitfield_setters(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(pos) = rest.find("bitfieldExtract(") {
        let args_start = pos + "bitfieldExtract(".len();
        let Some(close_rel) = rest[args_start..].find(')') else { break };
        let args = &rest[args_start..args_start + close_rel];
        let after = &rest[args_start + close_rel + 1..];
        let trimmed = after.trim_start();
        if trimmed.starts_with('=') && !trimmed.starts_with("==") {
            if let Some(semi) = trimmed.find(';') {
                let value = trimmed[1..semi].trim();
                out += &rest[..pos];
                out += &format!("bitfieldInsertAssign({value}, {args});");
                rest = &trimmed[semi + 1..];
                continue;
            }
        }
        out += &rest[..args_start];
        rest = &rest[args_start..];
    }
    out += rest;
    out
}

/// Strip `union_t<...>` wrappers from union member declarations,
/// reporting members that lack the wrapper. Returns the rewritten
/// declaration list plus one error string per offending member.
pub fn lower_union_accessor_templates(
    declarations: &[(String, String)],
) -> (Vec<(String, String)>, Vec<String>) {
    let mut out = Vec::new();
    let mut errors = Vec::new();
    for (type_name, name) in declarations {
        if let Some(inner) = type_name
            .strip_prefix("union_t<")
            .and_then(|s| s.strip_suffix('>'))
        {
            out.push((inner.trim().to_string(), name.clone()));
        } else if type_name == "union_t" {
            errors.push(format!(
                "All union members must have their type wrapped using the union_t<T> template. ({name})"
            ));
        } else {
            errors.push(format!(
                "All union members must have their type wrapped using the union_t<T> template. ({name})"
            ));
        }
    }
    (out, errors)
}

/// AST-flavored variant: same unwrapping, but members without the
/// wrapper are left untouched instead of reported.
pub fn lower_union_accessor_templates_ast(
    declarations: &[(String, String)],
) -> Vec<(String, String)> {
    declarations
        .iter()
        .map(|(type_name, name)| {
            if let Some(inner) = type_name
                .strip_prefix("union_t<")
                .and_then(|s| s.strip_suffix('>'))
            {
                (inner.trim().to_string(), name.clone())
            } else {
                (type_name.clone(), name.clone())
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_sizes() {
        let table = builtin_struct_members();
        assert_eq!(type_size(&table, "float"), 4);
        assert_eq!(type_size(&table, "float4x4"), 64);
        assert_eq!(type_size(&table, "packed_float3"), 12);
        assert_eq!(type_size(&table, "nope"), 0);
    }

    #[test]
    fn placeholder_storage_chunks() {
        assert_eq!(
            placeholder_storage_members(20).unwrap(),
            vec!["float4 data0;".to_string(), "float data1;".to_string()]
        );
        assert!(placeholder_storage_members(0).is_err());
    }

    #[test]
    fn accessor_generation() {
        let mut table = builtin_struct_members();
        table.insert(
            "U".to_string(),
            vec![Member::new("", "", 0, 4, false)],
        );
        let member = Member::new("uint", "a", 0, 4, false);
        let getter = create_getter(
            &table,
            "U",
            "u",
            &member,
            &table["uint"].clone(),
        )
        .unwrap();
        assert!(getter.contains("uint a() const"));
        // Upstream access is `this_.<var>` + union_data_access, i.e. the
        // `.data0` storage chunk (no swizzle for a lone 4-byte member).
        assert!(getter.contains("floatBitsToUint(this_.u.data0)"), "{getter}");
        let setter = create_setter(
            &table,
            "U",
            "u",
            &member,
            &table["uint"].clone(),
        )
        .unwrap();
        assert!(setter.contains("void a_set_(uint value)"));
        assert!(setter.contains("this->u.data0 = uintBitsToFloat(value);"), "{setter}");
    }

    #[test]
    fn setter_rewrites() {
        assert_eq!(lower_union_setters("x.a() = c;"), "x.a_set_(c);");
        assert_eq!(lower_union_setters("x.a() == c;"), "x.a() == c;");
        assert_eq!(
            lower_bitfield_setters("a.bitfieldExtract(1,2) = c;"),
            "a.bitfieldInsertAssign(c, 1,2);"
        );
    }

    #[test]
    fn template_unwrap() {
        let decls = vec![
            ("union_t<float>".to_string(), "a".to_string()),
            ("uint".to_string(), "b".to_string()),
        ];
        let (out, errors) = lower_union_accessor_templates(&decls);
        assert_eq!(out, vec![("float".to_string(), "a".to_string())]);
        assert_eq!(errors.len(), 1);
        let ast = lower_union_accessor_templates_ast(&decls);
        assert_eq!(ast.len(), 2);
        assert_eq!(ast[1].0, "uint");
    }
}
