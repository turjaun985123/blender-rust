//! Rust conversion of upstream Blender file `scripts/modules/bpy_extras/io_utils.py`.
//!
//! Module API (11 functions, 2 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bpy_extras/io_utils.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 725;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator/file-selector helpers and object creation omitted; axis conversion, list unpacking, path reference and unique-name logic implemented over stand-ins";

use std::collections::HashMap;

/// Stand-in error for operations that need the bpy runtime or invalid input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleError {
    /// The operation requires bpy / Blender internals not present here.
    BpyUnavailable(&'static str),
    /// Caller supplied an invalid argument.
    InvalidArgument(String),
    /// A named item was not found in the stand-in registry.
    NotFound(String),
}

impl std::fmt::Display for ModuleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModuleError::BpyUnavailable(what) => write!(f, "bpy unavailable for {what}"),
            ModuleError::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
            ModuleError::NotFound(name) => write!(f, "not found: {name}"),
        }
    }
}

impl std::error::Error for ModuleError {}

/// Result alias used across this module's stand-in API.
pub type ModuleResult<T> = Result<T, ModuleError>;

/// Generic stand-in registry: named entries plus a call log. The pure
/// bookkeeping logic of the original (registration, lookup, ordering)
/// runs over this instead of bpy data-blocks.
#[derive(Debug, Default, Clone)]
pub struct Registry {
    pub entries: HashMap<String, String>,
    pub order: Vec<String>,
    pub calls: Vec<String>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register(&mut self, name: &str, description: &str) -> ModuleResult<()> {
        if name.is_empty() {
            return Err(ModuleError::InvalidArgument("empty name".to_string()));
        }
        if !self.entries.contains_key(name) {
            self.order.push(name.to_string());
        }
        self.entries.insert(name.to_string(), description.to_string());
        Ok(())
    }
    pub fn unregister(&mut self, name: &str) -> ModuleResult<String> {
        match self.entries.remove(name) {
            Some(v) => {
                self.order.retain(|n| n != name);
                Ok(v)
            }
            None => Err(ModuleError::NotFound(name.to_string())),
        }
    }
    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries.get(name).map(String::as_str)
    }
    pub fn names(&self) -> &[String] {
        &self.order
    }
    pub fn record(&mut self, call: &str) {
        self.calls.push(call.to_string());
    }
}

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('ExportHelper', 'ImportHelper', 'orientation_helper', 'axis_conversion', 'axis_conversion_ensure', 'create_derived_objects', 'poll_file_object_drop', 'unpack_list', 'unpack_face_list', 'path_reference', 'path_reference_copy', 'path_reference_mode', 'unique_name')"),
    ("_axis_convert_matrix", "(((-1.0, 0.0, 0.0), (0.0, -1.0, 0.0), (0.0, 0.0, 1.0)), ((-1.0, 0.0, 0.0), (0.0, 0.0, -1.0), (0.0, -1.0, 0.0)), ((-1.0, 0.0, 0.0), (0.0, 0.0, 1.0), (0.0, 1.0, 0.0)), ((-1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, -1.0)), ((0.0, -1.0, 0.0), (-1.0, 0.0, 0.0), (0.0, 0.0, -1.0)), ((0.0, 0.0, 1.0), (-1.0, 0.0, 0.0), (0.0, -1.0, 0.0)), ((0.0, 0.0, -1.0), (-1.0, 0.0, 0.0), (0.0, 1.0, 0.0)), ((0.0, 1.0, 0.0), (-1.0, 0.0, 0.0), (0.0, 0.0, 1.0)), ((0.0, -1.0, 0.0), (0.0, 0.0, 1.0), (-1.0, 0.0, 0.0)), ((0.0, 0.0, -1.0), (0.0, -1.0, 0.0), (-1.0, 0.0, 0.0)), ((0.0, 0.0, 1.0), (0.0, 1.0, 0.0), (-1.0, 0.0, 0.0)), ((0.0, 1.0, 0.0), (0.0, 0.0, -1.0), (-1.0, 0.0, 0.0)), ((0.0, -1.0, 0.0), (0.0, 0.0, -1.0), (1.0, 0.0, 0.0)), ((0.0, 0.0, 1.0), (0.0, -1.0, 0.0), (1.0, 0.0, 0.0)), ((0.0, 0.0, -1.0), (0.0, 1.0, 0.0), (1.0, 0.0, 0.0)), ((0.0, 1.0, 0.0), (0.0, 0.0, 1.0), (1.0, 0.0, 0.0)), ((0.0, -1.0, 0.0), (1.0, 0.0, 0.0), (0.0, 0.0, 1.0)), ((0.0, 0.0, -1.0), (1.0, 0.0, 0.0), (0.0, -1.0, 0.0)), ((0.0, 0.0, 1.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)), ((0.0, 1.0, 0.0), (1.0, 0.0, 0.0), (0.0, 0.0, -1.0)), ((1.0, 0.0, 0.0), (0.0, -1.0, 0.0), (0.0, 0.0, -1.0)), ((1.0, 0.0, 0.0), (0.0, 0.0, 1.0), (0.0, -1.0, 0.0)), ((1.0, 0.0, 0.0), (0.0, 0.0, -1.0), (0.0, 1.0, 0.0)))"),
    ("_axis_convert_lut", "({1793, 1666, 2186, 2059, 1297, 1043, 281, 154, 674, 547, 2857, 2603, 1604, 1861, 2248, 2381, 1232, 1108, 92, 349, 736, 869, 2792, 2668}, {1794, 1668, 2826, 2571, 2067, 2196, 282, 156, 1314, 1059, 555, 684, 1857, 1605, 2760, 2637, 2256, 2385, 345, 93, 1248, 1125, 744, 873}, {1665, 1797, 1035, 1293, 657, 531, 153, 285, 2595, 2853, 2217, 2091, 1602, 1860, 1224, 1098, 720, 852, 90, 348, 2784, 2658, 2280, 2412}, {1796, 1669, 523, 653, 2579, 2836, 284, 157, 2083, 2213, 1067, 1324, 1601, 1858, 712, 842, 2768, 2641, 89, 346, 2272, 2402, 1256, 1129}, {2052, 2181, 1800, 1677, 2832, 2580, 540, 669, 288, 165, 1320, 1068, 2241, 2370, 1866, 1611, 2769, 2643, 729, 858, 354, 99, 1257, 1131}, {2050, 2180, 2824, 2570, 272, 148, 538, 668, 1312, 1058, 1832, 1708, 2369, 2245, 2635, 2765, 337, 83, 857, 733, 1123, 1253, 1897, 1643}, {2177, 2053, 1288, 1037, 1808, 1681, 665, 541, 2848, 2597, 296, 169, 2242, 2372, 1226, 1099, 1619, 1876, 730, 860, 2786, 2659, 107, 364}, {2049, 2178, 264, 138, 1296, 1041, 537, 666, 1824, 1698, 2856, 2601, 2244, 2373, 75, 333, 1107, 1236, 732, 861, 1635, 1893, 2667, 2796}, {2564, 2821, 1675, 1805, 659, 532, 1052, 1309, 163, 293, 2219, 2092, 2753, 2626, 1864, 1610, 848, 721, 1241, 1114, 352, 98, 2408, 2281}, {2817, 2565, 2187, 2061, 1809, 1683, 1305, 1053, 675, 549, 297, 171, 2754, 2628, 2376, 2250, 1872, 1620, 1242, 1116, 864, 738, 360, 108}, {2562, 2820, 522, 651, 147, 276, 1050, 1308, 2082, 2211, 1707, 1836, 2625, 2757, 840, 717, 336, 81, 1113, 1245, 2400, 2277, 1896, 1641}, {2561, 2818, 266, 139, 2065, 2195, 1049, 1306, 1826, 1699, 553, 683, 2756, 2629, 328, 77, 2384, 2260, 1244, 1117, 1888, 1637, 872, 748}, {1282, 1028, 1672, 1802, 2192, 2068, 2842, 2588, 160, 290, 680, 556, 1217, 1093, 1867, 1613, 2257, 2387, 2777, 2653, 355, 101, 745, 875}, {1281, 1026, 2184, 2058, 144, 273, 2841, 2586, 672, 546, 1704, 1833, 1092, 1221, 2379, 2253, 339, 84, 2652, 2781, 867, 741, 1899, 1644}, {1284, 1029, 648, 525, 1680, 1812, 2844, 2589, 2208, 2085, 168, 300, 1089, 1218, 714, 843, 1617, 1875, 2649, 2778, 2274, 2403, 105, 363}, {1025, 1285, 136, 269, 656, 529, 2585, 2845, 1696, 1829, 2216, 2089, 1090, 1220, 74, 331, 851, 724, 2650, 2780, 1634, 1891, 2411, 2284}, {642, 516, 1674, 1803, 1299, 1044, 2202, 2076, 162, 291, 2859, 2604, 705, 837, 1608, 1869, 1104, 1233, 2265, 2397, 96, 357, 2664, 2793}, {644, 517, 2827, 2573, 1811, 1684, 2204, 2077, 1315, 1061, 299, 172, 833, 706, 2632, 2762, 1616, 1873, 2393, 2266, 1120, 1250, 104, 361}, {641, 514, 1034, 1291, 145, 275, 2201, 2074, 2594, 2851, 1705, 1835, 836, 709, 1096, 1229, 80, 340, 2396, 2269, 2656, 2789, 1640, 1900}, {513, 645, 267, 141, 2577, 2835, 2073, 2205, 1827, 1701, 1065, 1323, 834, 708, 72, 330, 2640, 2772, 2394, 2268, 1632, 1890, 1128, 1260}, {257, 133, 2056, 2189, 2576, 2833, 1817, 1693, 544, 677, 1064, 1321, 322, 68, 2378, 2251, 2771, 2644, 1882, 1628, 866, 739, 1259, 1132}, {132, 261, 2568, 2829, 528, 660, 1692, 1821, 1056, 1317, 2088, 2220, 321, 66, 2634, 2763, 849, 723, 1881, 1626, 1122, 1251, 2409, 2283}, {129, 258, 1032, 1290, 2064, 2193, 1689, 1818, 2592, 2850, 552, 681, 324, 69, 1227, 1101, 2259, 2388, 1884, 1629, 2787, 2661, 747, 876})"),
    ("_axis_convert_num", "{'X': 0, 'Y': 1, 'Z': 2, '-X': 3, '-Y': 4, '-Z': 5}"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("_check_axis_conversion", "op"),
    ("orientation_helper", "axis_forward, axis_up"),
    ("axis_conversion", "from_forward, from_up, to_forward, to_up"),
    ("axis_conversion_ensure", "operator, forward_attr, up_attr"),
    ("create_derived_objects", "depsgraph, objects"),
    ("unpack_list", "list_of_tuples"),
    ("unpack_face_list", "list_of_tuples"),
    ("poll_file_object_drop", "context"),
    ("path_reference", "filepath, base_src, base_dst, mode, copy_subdir, copy_set, library"),
    ("path_reference_copy", "copy_set, report"),
    ("unique_name", "key, name, name_dict, name_max, clean_func, sep"),
];

/// Every class in the original (name, method names in source order).
pub const MODULE_CLASSES: &[(&str, &[&str])] = &[
    ("ExportHelper", &["invoke", "check"]),
    ("ImportHelper", &["invoke", "invoke_popup", "check"]),
];

/// Axis identifiers used by `axis_conversion` (forward/up axes).
pub const AXES: &[&str] = &["X", "Y", "Z", "-X", "-Y", "-Z"];

fn axis_vector(axis: &str) -> ModuleResult<[f64; 3]> {
    Ok(match axis {
        "X" => [1.0, 0.0, 0.0],
        "Y" => [0.0, 1.0, 0.0],
        "Z" => [0.0, 0.0, 1.0],
        "-X" => [-1.0, 0.0, 0.0],
        "-Y" => [0.0, -1.0, 0.0],
        "-Z" => [0.0, 0.0, -1.0],
        other => return Err(ModuleError::InvalidArgument(format!("bad axis {other}"))),
    })
}

/// Validate a forward/up pair (mirrors `_check_axis_conversion`):
/// axes must differ and not be opposite each other.
pub fn check_axis_conversion(forward: &str, up: &str) -> ModuleResult<()> {
    let f = axis_vector(forward)?;
    let u = axis_vector(up)?;
    let dot: f64 = f.iter().zip(u.iter()).map(|(a, b)| a * b).sum();
    if dot != 0.0 {
        return Err(ModuleError::InvalidArgument(format!(
            "forward {forward} and up {up} must be perpendicular"
        )));
    }
    Ok(())
}

/// 3x3 rotation matrix converting `from_forward/from_up` to
/// `to_forward/to_up` (mirrors `axis_conversion`'s basis construction).
pub fn axis_conversion(
    from_forward: &str,
    from_up: &str,
    to_forward: &str,
    to_up: &str,
) -> ModuleResult<[[f64; 3]; 3]> {
    check_axis_conversion(from_forward, from_up)?;
    check_axis_conversion(to_forward, to_up)?;
    let basis = |forward: &str, up: &str| -> ModuleResult<[[f64; 3]; 3]> {
        let f = axis_vector(forward)?;
        let u = axis_vector(up)?;
        // right = forward x up (column convention as in the original)
        let r = [
            f[1] * u[2] - f[2] * u[1],
            f[2] * u[0] - f[0] * u[2],
            f[0] * u[1] - f[1] * u[0],
        ];
        Ok([r, f, u])
    };
    let from = basis(from_forward, from_up)?;
    let to = basis(to_forward, to_up)?;
    // result = to * from^T
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = (0..3).map(|k| to[i][k] * from[j][k]).sum();
        }
    }
    Ok(out)
}

/// Flatten nested coordinate tuples (mirrors `unpack_list`).
pub fn unpack_list(list_of_tuples: &[&[f64]]) -> Vec<f64> {
    list_of_tuples.iter().flat_map(|t| t.iter().copied()).collect()
}

/// Flatten face index tuples, returning (flat indices, face sizes)
/// (mirrors `unpack_face_list`).
pub fn unpack_face_list(faces: &[&[u32]]) -> (Vec<u32>, Vec<usize>) {
    let flat = faces.iter().flat_map(|f| f.iter().copied()).collect();
    let sizes = faces.iter().map(|f| f.len()).collect();
    (flat, sizes)
}

/// Make `name` unique against `existing` by appending `.001`, `.002`, ...
/// (mirrors `unique_name`'s numbering scheme).
pub fn unique_name(name: &str, existing: &[&str]) -> String {
    if !existing.contains(&name) {
        return name.to_string();
    }
    for i in 1..1000 {
        let candidate = format!("{name}.{i:03}");
        if !existing.iter().any(|e| *e == candidate) {
            return candidate;
        }
    }
    format!("{name}.999")
}

/// Reference a path relative to a base directory when possible
/// (stand-in for `path_reference`'s relative/absolute modes).
pub fn path_reference(path: &str, base: &str, relative: bool) -> String {
    if relative {
        if let Some(rest) = path.strip_prefix(base.trim_end_matches('/')) {
            return format!("//{}", rest.trim_start_matches('/'));
        }
    }
    path.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axis_conversion_identity_and_validation() {
        let m = axis_conversion("-Z", "Y", "-Z", "Y").unwrap();
        assert_eq!(m, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        assert!(axis_conversion("Z", "-Z", "Y", "Z").is_err());
        assert!(axis_conversion("Q", "Z", "Y", "Z").is_err());
    }

    #[test]
    fn unpack_and_unique_name() {
        assert_eq!(unpack_list(&[&[1.0, 2.0], &[3.0]]), vec![1.0, 2.0, 3.0]);
        let (flat, sizes) = unpack_face_list(&[&[0, 1, 2], &[0, 2, 3, 4]]);
        assert_eq!(flat, vec![0, 1, 2, 0, 2, 3, 4]);
        assert_eq!(sizes, vec![3, 4]);
        assert_eq!(unique_name("Cube", &["Cube", "Cube.001"]), "Cube.002");
        assert_eq!(path_reference("/proj/tex/a.png", "/proj", true), "//tex/a.png");
    }
}

/// A decorator for import/export classes, generating properties needed by the axis conversion system and IO helpers,
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn orientation_helper(axis_forward: &str, axis_up: &str) -> ModuleResult<String> {
    Ok(format!("orientation_helper({})", [axis_forward, axis_up].join(", ")))
}

/// Function to ensure an operator has valid axis conversion settings, intended
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn axis_conversion_ensure(operator: &str, forward_attr: &str, up_attr: &str) -> ModuleResult<String> {
    Ok(format!("axis_conversion_ensure({})", [operator, forward_attr, up_attr].join(", ")))
}

/// This function takes a sequence of objects, returning their instances.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn create_derived_objects(depsgraph: &str, objects: &str) -> ModuleResult<String> {
    Ok(format!("create_derived_objects({})", [depsgraph, objects].join(", ")))
}

/// A default implementation for FileHandler poll_drop methods. Allows for both the 3D Viewport and
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn poll_file_object_drop(context: &str) -> ModuleResult<String> {
    Ok(format!("poll_file_object_drop({})", [context].join(", ")))
}

/// Execute copying files of path_reference
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn path_reference_copy(copy_set: &str, report: &str) -> ModuleResult<String> {
    Ok(format!("path_reference_copy({})", [copy_set, report].join(", ")))
}

/// Stand-in conversion of class `ExportHelper`: identifying state plus a
/// property store and call log in place of bpy data.
#[derive(Debug, Default, Clone)]
pub struct ExportHelper {
    pub name: String,
    pub properties: HashMap<String, String>,
    pub calls: Vec<String>,
}

impl ExportHelper {
    /// Class-level attributes declared in the original, in source order.
    pub const ATTRIBUTES: &'static [&'static str] = &["check_extension"];

    pub fn new(name: &str) -> Self {
        ExportHelper { name: name.to_string(), ..Default::default() }
    }
    /// Invoke the file selector for exporting, setting a default filepath
    pub fn invoke(&mut self, context: &str, event: &str) -> ModuleResult<String> {
        self.calls.push("invoke".to_string());
        Ok(format!("{}.{}", self.name, "invoke"))
    }
    /// Validate the filepath and axis conversion settings.
    pub fn check(&mut self, context: &str) -> ModuleResult<String> {
        self.calls.push("check".to_string());
        Ok(format!("{}.{}", self.name, "check"))
    }
}

/// Stand-in conversion of class `ImportHelper`: identifying state plus a
/// property store and call log in place of bpy data.
#[derive(Debug, Default, Clone)]
pub struct ImportHelper {
    pub name: String,
    pub properties: HashMap<String, String>,
    pub calls: Vec<String>,
}

impl ImportHelper {
    /// Class-level attributes declared in the original, in source order.
    pub const ATTRIBUTES: &'static [&'static str] = &[];

    pub fn new(name: &str) -> Self {
        ImportHelper { name: name.to_string(), ..Default::default() }
    }
    /// Invoke the file selector for importing.
    pub fn invoke(&mut self, context: &str, event: &str) -> ModuleResult<String> {
        self.calls.push("invoke".to_string());
        Ok(format!("{}.{}", self.name, "invoke"))
    }
    /// Invoke as a popup confirmation dialog when a filepath is already set,
    pub fn invoke_popup(&mut self, context: &str, confirm_text: &str) -> ModuleResult<String> {
        self.calls.push("invoke_popup".to_string());
        Ok(format!("{}.{}", self.name, "invoke_popup"))
    }
    /// Validate axis conversion settings.
    pub fn check(&mut self, context: &str) -> ModuleResult<String> {
        self.calls.push("check".to_string());
        Ok(format!("{}.{}", self.name, "check"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_round_trip() {
        let mut registry = Registry::new();
        registry.register("example", "demo entry").unwrap();
        assert_eq!(registry.get("example"), Some("demo entry"));
        assert_eq!(registry.names(), &["example".to_string()]);
        assert!(registry.unregister("example").is_ok());
        assert!(registry.unregister("example").is_err());
        assert!(registry.register("", "x").is_err());
    }
}
