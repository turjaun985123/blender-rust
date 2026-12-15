//! Freestyle package root: re-exports the six submodules that provide
//! view-map data types (0D/1D elements), base classes for line
//! stylization rules (predicates, functions, chaining iterators, stroke
//! shaders) and helper functions for style-module writing.
//! The submodules themselves are converted in their own mirror files;
//! importing them through a Python package (bpy/freestyle bindings) is
//! the named omission.
pub const ORIGINAL_PATH: &str = "scripts/freestyle/modules/freestyle/__init__.py";
pub const ORIGINAL_LINES: u32 = 14;
pub const STATUS: &str = "written-partial: bpy/freestyle Python package import (submodule table is data)";

/// One submodule re-exported by the package, in source order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Submodule {
    pub name: &'static str,
    /// Mirror file (relative to the scripts tree) holding its conversion.
    pub mirror_file: &'static str,
    pub role: &'static str,
}

/// `from . import chainingiterators, functions, predicates, shaders, types, utils`
pub const SUBMODULES: &[Submodule] = &[
    Submodule { name: "chainingiterators", mirror_file: "freestyle/modules/freestyle/chainingiterators_py.rs",
        role: "chaining iterators for concatenating feature edges into strokes" },
    Submodule { name: "functions", mirror_file: "freestyle/modules/freestyle/functions_py.rs",
        role: "functions operating on vertices (0D) and polylines (1D)" },
    Submodule { name: "predicates", mirror_file: "freestyle/modules/freestyle/predicates_py.rs",
        role: "predicates operating on vertices (0D) and polylines (1D)" },
    Submodule { name: "shaders", mirror_file: "freestyle/modules/freestyle/shaders_py.rs",
        role: "stroke shaders for creation of stylized strokes" },
    Submodule { name: "types", mirror_file: "freestyle/modules/freestyle/types_py.rs",
        role: "core data types of the Freestyle API (view map, elements, operators)" },
    Submodule { name: "utils", mirror_file: "freestyle/modules/freestyle/utils_py.rs",
        role: "helper functions for Freestyle style module writing" },
];

pub fn submodule(name: &str) -> Option<&'static Submodule> {
    SUBMODULES.iter().find(|m| m.name == name)
}

pub fn submodule_names() -> Vec<&'static str> {
    SUBMODULES.iter().map(|m| m.name).collect()
}

/// The package docstring's three promised categories, mapped to the
/// submodules that provide each.
pub fn category_modules(category: &str) -> &'static [&'static str] {
    match category {
        "data_types" => &["types"],
        "stylization_base_classes" => &["predicates", "functions", "chainingiterators", "shaders"],
        "helpers" => &["utils"],
        _ => &[],
    }
}

/// Every submodule named by a category must exist, and every submodule
/// must belong to exactly one category.
pub fn validate() -> Result<(), &'static str> {
    let mut seen: Vec<&str> = Vec::new();
    for cat in ["data_types", "stylization_base_classes", "helpers"] {
        for name in category_modules(cat) {
            if submodule(name).is_none() { return Err("category names unknown submodule"); }
            if seen.contains(name) { return Err("submodule in two categories"); }
            seen.push(name);
        }
    }
    if seen.len() != SUBMODULES.len() { return Err("submodule without category"); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn six_submodules_in_source_order() {
        assert_eq!(submodule_names(),
            ["chainingiterators", "functions", "predicates", "shaders", "types", "utils"]);
        assert_eq!(validate(), Ok(()));
        assert!(submodule("types").is_some());
        assert!(submodule("bpy").is_none());
    }
}
