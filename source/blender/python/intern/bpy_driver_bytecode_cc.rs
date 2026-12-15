//! Conversion of upstream Blender file `source/blender/python/intern/bpy_driver_bytecode.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_driver_bytecode.cc";
pub const ORIGINAL_LINES: u32 = 248;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); CPython opcode numbering (names checked, values from the interpreter)";

pub const USE_BYTECODE_SECURE: bool = true;
/// Allow-listed opcode names from `is_opcode_secure`. Excluded on purpose:
/// imports, attribute access/stores, dict merge/update, function/class
/// creation, CALL_INTRINSIC_2.
pub const SECURE_OPCODES: &[&str] = &[
    "CACHE", "COPY", "POP_TOP", "PUSH_NULL", "NOP", "NOT_TAKEN", "TO_BOOL",
    "UNARY_NEGATIVE", "UNARY_NOT", "UNARY_INVERT", "BINARY_SUBSCR", "GET_LEN",
    "RETURN_VALUE", "SWAP", "BUILD_TUPLE", "BUILD_LIST", "BUILD_SET", "BUILD_MAP",
    "COMPARE_OP", "JUMP_FORWARD", "LOAD_GLOBAL", "IS_OP", "CONTAINS_OP", "BINARY_OP",
    "LOAD_FAST", "LOAD_FAST_AND_CLEAR", "LOAD_FAST_LOAD_FAST", "LOAD_FAST_BORROW",
    "LOAD_FAST_BORROW_LOAD_FAST_BORROW", "STORE_FAST", "STORE_FAST_LOAD_FAST",
    "STORE_FAST_STORE_FAST", "DELETE_FAST", "BUILD_SLICE", "LOAD_DEREF", "STORE_DEREF",
    "RESUME", "LIST_EXTEND", "SET_UPDATE", "RETURN_CONST", "POP_JUMP_IF_FALSE",
    "POP_JUMP_IF_TRUE", "POP_JUMP_IF_NONE", "POP_JUMP_IF_NOT_NONE", "CALL_INTRINSIC_1",
    "LOAD_CONST", "LOAD_NAME", "LOAD_SMALL_INT", "CALL", "CALL_KW", "CALL_FUNCTION_EX",
    "CALL_ALLOC_AND_ENTER_INIT", "CALL_BOUND_METHOD_EXACT_ARGS",
    "CALL_BOUND_METHOD_GENERAL", "CALL_BUILTIN_CLASS", "CALL_BUILTIN_FAST",
    "CALL_BUILTIN_FAST_WITH_KEYWORDS", "CALL_BUILTIN_O", "CALL_ISINSTANCE", "CALL_LEN",
    "CALL_LIST_APPEND", "CALL_METHOD_DESCRIPTOR_FAST",
    "CALL_METHOD_DESCRIPTOR_FAST_WITH_KEYWORDS", "CALL_METHOD_DESCRIPTOR_NOARGS",
    "CALL_METHOD_DESCRIPTOR_O", "CALL_NON_PY_GENERAL", "CALL_PY_EXACT_ARGS",
    "CALL_PY_GENERAL", "CALL_STR_1", "CALL_TUPLE_1", "CALL_TYPE_1",
];
pub const EXCLUDED_OPCODES: &[&str] = &[
    "CALL_INTRINSIC_2", "MAKE_FUNCTION", "LOAD_BUILD_CLASS", "DICT_MERGE", "DICT_UPDATE",
    "IMPORT_NAME", "IMPORT_FROM", "STORE_NAME", "STORE_GLOBAL", "STORE_ATTR", "LOAD_ATTR",
];
pub fn is_opcode_secure(opcode_name: &str) -> bool { SECURE_OPCODES.contains(&opcode_name) }
/// `BPY_driver_secure_bytecode_test_ex`: every name must exist in one of the
/// namespaces and not start with '_'; every opcode must be allow-listed.
/// Verbose failures use the upstream message shape.
pub fn secure_bytecode_test(
    names: &[&str], namespaces: &[&[&str]], opcodes: &[&str],
    verbose: bool, error_prefix: &str,
) -> Result<(), String> {
    for name in names {
        let contained = namespaces.iter().any(|ns| ns.contains(name));
        if !contained || name.starts_with('_') {
            return Err(if verbose {
                format!("\t{}: restricted access disallows name '{}', \
                         enable auto-execution to support", error_prefix, name)
            } else { String::new() });
        }
    }
    for opcode in opcodes {
        if !is_opcode_secure(opcode) {
            return Err(if verbose {
                format!("\t{}: restricted access disallows opcode '{}', \
                         enable auto-execution to support", error_prefix, opcode)
            } else { String::new() });
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn allow_list() {
        assert!(is_opcode_secure("LOAD_CONST"));
        assert!(!is_opcode_secure("IMPORT_NAME"));
        assert!(secure_bytecode_test(&["sin"], &[&["sin"]], &["CALL"], false, "f").is_ok());
        assert!(secure_bytecode_test(&["_x"], &[&["_x"]], &[], true, "f").is_err());
        assert!(secure_bytecode_test(&["os"], &[&["sin"]], &[], false, "f").is_err());
    }
}
