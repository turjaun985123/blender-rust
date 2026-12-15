//! Asset catalog (.cats.txt) writing test.
//! Rust conversion of upstream Blender `tests/python/assets/remote_library/listing_asset_catalogs_test.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/python/assets/remote_library/listing_asset_catalogs_test.py";
pub const ORIGINAL_LINES: u32 = 98;
pub const STATUS: &str = "written-partial: catalog writer module is a stand-in; sanitization and ordering modeled";


#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogV1 { pub path: String, pub uuids: Vec<String>, pub simple_name: String }
#[derive(Clone, Debug, Default)]
pub struct AssetLibraryMeta { pub name: String, pub contact_name: String }
pub const ASSET_CATS_HEADER: &str = "# Asset Catalogs\n#\n# This is an Asset Catalog Definition file for Blender.\n#\n# Empty lines and lines starting with `#` will be ignored.\n# The first non-ignored line should be the version indicator.\n# Other lines are of the format \"UUID:catalog/path/for/assets:simple catalog name\"\n#\nVERSION 1\n";
/// Newlines/colons in catalog paths and names become single spaces.
pub fn sanitize(value: &str) -> String {
    value.split(|c: char| c == ':' || c == '\n' || c == '\r')
        .flat_map(|part| part.split_whitespace()).collect::<Vec<_>>().join(" ")
        // Path separators keep their surrounding segments intact:
        .replace(" / ", "/")
}
pub fn sanitize_path(path: &str) -> String {
    path.split('/').map(sanitize).collect::<Vec<_>>().join("/")
}
pub fn write_catalogs(catalogs: &[CatalogV1], meta: &AssetLibraryMeta) -> String {
    let mut sorted: Vec<&CatalogV1> = catalogs.iter().collect();
    sorted.sort_by(|a, b| sanitize_path(&a.path).cmp(&sanitize_path(&b.path)));
    let mut out = String::new();
    out.push_str(ASSET_CATS_HEADER);
    out.push_str(&format!("# Library: {}\n", sanitize(&meta.name)));
    out.push_str(&format!("# Contact: {}\n\n", sanitize(&meta.contact_name)));
    for c in sorted {
        for uuid in &c.uuids {
            out.push_str(&format!("{}:{}:{}\n", uuid, sanitize_path(&c.path), sanitize(&c.simple_name)));
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    fn cats() -> Vec<CatalogV1> {
        vec![
            CatalogV1{ path:"Cats/Laksa".into(), uuids:vec!["cdf49402-6814-5c20-a026-9f3211d8a615".into()], simple_name:"cats-laksa".into() },
            CatalogV1{ path:"Cats/Quercus\nwith\nnewlines".into(), uuids:vec!["2143dfac-9e81-5a31-99f2-befa8ff26ac2".into()], simple_name:"cats-quercus".into() },
            CatalogV1{ path:"Cats/Raymond\n: Pawducer".into(), uuids:vec!["db847984-cb61-5197-87b5-39134a2e758c".into()], simple_name:"cats-raymond".into() },
            CatalogV1{ path:"Cats/Muesli: Huntress".into(), uuids:vec!["d7ce44c8-d1df-5055-bae4-8a6ed03b8329".into()], simple_name:"cats-muesli".into() },
        ]
    }
    #[test]
    fn test_write_sanitized_cats() {
        let meta = AssetLibraryMeta { name: "Cats of\nAmsterdam".into(), contact_name: "Unit the Tester".into() };
        let text = write_catalogs(&cats(), &meta);
        let lines: Vec<&str> = text.lines().collect();
        let header = ASSET_CATS_HEADER.lines().count();
        assert!(lines[header].contains("Cats of Amsterdam"));
        let written: Vec<&str> = lines[header+3..].to_vec();
        assert_eq!(written, vec![
            "cdf49402-6814-5c20-a026-9f3211d8a615:Cats/Laksa:cats-laksa",
            "d7ce44c8-d1df-5055-bae4-8a6ed03b8329:Cats/Muesli Huntress:cats-muesli",
            "2143dfac-9e81-5a31-99f2-befa8ff26ac2:Cats/Quercus with newlines:cats-quercus",
            "db847984-cb61-5197-87b5-39134a2e758c:Cats/Raymond Pawducer:cats-raymond",
        ]);
    }
}
