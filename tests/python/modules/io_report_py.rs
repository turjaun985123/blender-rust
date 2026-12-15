//! IO test report: textual dump of imported data diffed against references, HTML report.
pub const ORIGINAL_PATH: &str = "tests/python/modules/io_report.py";
pub const ORIGINAL_LINES: u32 = 1003;
pub const STATUS: &str = "written-partial: bpy data replaced by stand-in records; live import/global-report file IO modelled in memory";
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Tiny magnitudes collapse to "0.000" (never "-0.000").
pub fn fmtf(f: f64) -> String {
    if f.abs() < 0.0005 { "0.000".to_string() } else { format!("{f:.3}") }
}
/// Rotation by -PI and +PI must print identically across platforms.
pub fn fmtrot(f: f64) -> String {
    let s = fmtf(f);
    if s == "-3.142" { "3.142".to_string() } else { s }
}
pub fn is_approx_identity(mat: &[[f64; 4]; 4], tol: f64) -> bool {
    (0..4).all(|i| (0..4).all(|j| {
        let want = if i == j { 1.0 } else { 0.0 };
        (mat[i][j] - want).abs() <= tol
    }))
}

#[derive(Clone, Debug, PartialEq)]
pub enum AttrValue {
    Bool(bool), Int(i64), Float(f64), Float2([f64; 2]), Float3([f64; 3]),
    Float4([f64; 4]), Color([f64; 4]), Quaternion([f64; 4]), Int2([i64; 2]),
    Matrix4x4([[f64; 4]; 4]), Id(String), LoopVertex(usize),
    Edge([usize; 2]), MaterialSlot { name: String, link: String },
    VertexGroup(String), UdimTile(u32),
    Keyframe { co: [f64; 2], handle_left: [f64; 2], handle_left_type: String,
               handle_right: [f64; 2], handle_right_type: String,
               interpolation: String, easing: String },
    SplinePoint { co: [f64; 3], weight: f64 },
    Other(String),
}

#[derive(Clone, Debug, Default)]
pub struct Attribute { pub name: String, pub data_type: String, pub domain: String,
    pub is_internal: bool, pub data: Vec<AttrValue> }

#[derive(Clone, Debug, Default)]
pub struct MeshRec { pub name: String, pub vertices: usize, pub polygons: usize,
    pub loops: Vec<AttrValue>, pub edges: Vec<AttrValue>,
    pub attributes: Vec<Attribute>, pub vertex_groups: Vec<Vec<(usize, f64)>>,
    pub materials: Vec<String>, pub custom_props: Vec<(String, PropValue)> }
#[derive(Clone, Debug, PartialEq)]
pub enum PropValue { Str(String), Int(i64), Float(f64), Vec(Vec<f64>), Other(String) }
#[derive(Clone, Debug, Default)]
pub struct CurveRec { pub name: String, pub splines: Vec<Vec<AttrValue>>,
    pub materials: Vec<String>, pub attributes: Vec<Attribute> }
#[derive(Clone, Debug, Default)]
pub struct PointCloudRec { pub name: String, pub points: usize,
    pub attributes: Vec<Attribute>, pub materials: Vec<String> }
#[derive(Clone, Debug, Default)]
pub struct ObjectRec { pub name: String, pub obj_type: String, pub data_name: Option<String>,
    pub parent: Option<String>, pub parent_type: String, pub parent_bone: Option<String>,
    pub matrix_parent_inverse: Option<[[f64; 4]; 4]>, pub location: [f64; 3],
    pub rotation: [f64; 3], pub scale: [f64; 3], pub vertex_groups: usize,
    pub material_slots: usize, pub modifiers: Vec<(String, String)>,
    pub posed_bones: Vec<String>, pub anim: Option<AnimDataRec> }
#[derive(Clone, Debug, Default)]
pub struct AnimDataRec { pub action: Option<String>, pub action_slot: Option<String>,
    pub action_blend_type: String, pub drivers: usize }
#[derive(Clone, Debug, Default)]
pub struct CameraRec { pub name: String, pub kind: String, pub lens: f64,
    pub clip_start: f64, pub clip_end: f64, pub sensor_width: f64 }
#[derive(Clone, Debug, Default)]
pub struct LightRec { pub name: String, pub kind: String, pub energy: f64,
    pub color: [f64; 3], pub exposure: f64, pub normalize_off: bool,
    pub spot_size: Option<f64>, pub spot_blend: f64 }
#[derive(Clone, Debug, Default)]
pub struct ShaderImageRec { pub image_name: String, pub filepath: String,
    pub use_alpha: bool, pub colorspace_is_data: Option<bool>,
    pub colorspace_name: Option<String>, pub texcoords: String,
    pub uv_map: Option<String>, pub extension: String,
    pub translation: [f64; 3], pub rotation: [f64; 3], pub scale: [f64; 3] }
#[derive(Clone, Debug, Default)]
pub struct MaterialRec { pub name: String, pub base_color: [f64; 4], pub metallic: f64,
    pub roughness: f64, pub ior: f64, pub ior_texture: Option<ShaderImageRec>,
    pub alpha_threshold: f64, pub surface_render_method: String,
    pub displacement_method: String, pub anim: Option<AnimDataRec> }
#[derive(Clone, Debug, Default)]
pub struct ActionRec { pub name: String, pub frame_range: [f64; 2],
    pub layers: Vec<(String, Vec<(Option<String>, usize)>)> } // layer -> (slot, curves)
#[derive(Clone, Debug, Default)]
pub struct BoneRec { pub name: String, pub parent: Option<String>, pub connect: bool,
    pub no_deform: bool, pub inherit_scale: String, pub head_radius: f64,
    pub tail_radius: f64, pub matrix: [[f64; 4]; 4] }
#[derive(Clone, Debug, Default)]
pub struct ArmatureRec { pub name: String, pub display_type: String, pub bones: Vec<BoneRec> }
#[derive(Clone, Debug, Default)]
pub struct ImageRec { pub name: String, pub size: [u32; 2], pub depth: u32, pub tiles: Vec<u32> }

/// Stand-in for the whole `bpy.data` main database the dump walks.
#[derive(Clone, Debug, Default)]
pub struct MainData { pub meshes: Vec<MeshRec>, pub curves: Vec<CurveRec>,
    pub pointclouds: Vec<PointCloudRec>, pub objects: Vec<ObjectRec>,
    pub cameras: Vec<CameraRec>, pub lights: Vec<LightRec>,
    pub materials: Vec<MaterialRec>, pub actions: Vec<ActionRec>,
    pub armatures: Vec<ArmatureRec>, pub images: Vec<ImageRec> }

pub struct Report {
    pub title: String, pub output_dir: PathBuf, pub global_dir: PathBuf,
    pub input_dir: PathBuf, pub reference_dir: PathBuf,
    pub tested_count: usize, pub failed_list: Vec<String>,
    pub passed_list: Vec<String>, pub updated_list: Vec<String>,
    pub failed_html: String, pub passed_html: String, pub update_templates: bool,
}
impl Report {
    pub const CONTEXT_LINES: usize = 3;
    pub const SIDE_TO_PRINT_SINGLE_LINE: usize = 5;
    pub const SIDE_TO_PRINT_MULTI_LINE: usize = 3;

    pub fn new(title: &str, output_dir: PathBuf, input_dir: PathBuf,
               reference_dir: PathBuf, update_templates: bool) -> Self {
        let global_dir = output_dir.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        Self { title: title.to_string(), output_dir, global_dir, input_dir, reference_dir,
            tested_count: 0, failed_list: Vec::new(), passed_list: Vec::new(),
            updated_list: Vec::new(), failed_html: String::new(),
            passed_html: String::new(), update_templates }
    }
    /// Dummy page written up-front so a crash mid-run is visible.
    pub fn placeholder_html() -> &'static str {
        "<html><body>Report not generated yet. Crashed during tests?</body></html>"
    }
    pub fn navigation_item(title: &str, href: &str, active: bool) -> String {
        if active {
            format!("<li class=\"breadcrumb-item active\" aria-current=\"page\">{title}</li>")
        } else {
            format!("<li class=\"breadcrumb-item\"><a href=\"{href}\">{title}</a></li>")
        }
    }
    pub fn navigation_html(&self) -> String {
        let mut html = String::from("<nav aria-label=\"breadcrumb\"><ol class=\"breadcrumb\">");
        html += &Self::navigation_item("Test Reports", "../report.html", false);
        html += &Self::navigation_item(&self.title, "report.html", true);
        html += "</ol></nav>";
        html
    }
    pub fn finish_summary(&self) -> String {
        let mut out = String::from("\n============");
        if self.update_templates {
            out += &format!("\n{} input files tested, {} references updated to new results",
                self.tested_count, self.updated_list.len());
            for t in &self.updated_list { out += &format!("\nUPDATED {t}"); }
        } else {
            out += &format!("\n{} input files tested, {} passed",
                self.tested_count, self.passed_list.len());
            if !self.failed_list.is_empty() {
                out += &format!("\nFAILED {} tests:", self.failed_list.len());
                for t in &self.failed_list { out += &format!("\nFAILED {t}"); }
            }
        }
        out
    }
    pub fn write_html(&self, test_suite_name: &str) -> String {
        let tests_html = format!("{}{}", self.failed_html, self.passed_html);
        let failed = !self.failed_html.is_empty();
        let message = if failed {
            format!("<div class=\"alert alert-danger\" role=\"alert\">\
                <p>Run this command to regenerate reference (ground truth) output:</p>\
                <p><tt>BLENDER_TEST_UPDATE=1 ctest -R {test_suite_name}</tt></p>\
                <p>The reference output of new and failing tests will be updated. \
                Be sure to commit the new reference files under the tests/files folder afterwards.</p></div>\
                Tested files: {}, <b>failed: {}</b>", self.tested_count, self.failed_list.len())
        } else { format!("Tested files: {}", self.tested_count) };
        let title = format!("{} Test Report", self.title);
        format!("<html>\n<head>\n<title>{title}</title>\n<style>\n\
            .text_cell {{ max-width: 22.5em; max-height: 8em; overflow: auto; \
            font-family: monospace; white-space: pre; font-size: 10pt; border: 1px solid gray; }}\n\
            .text_cell_larger {{ max-height: 14em; }}\n.text_cell_wider {{ max-width: 44em; }}\n\
            .added {{ background-color: #d4edda; }}\n.removed {{ background-color: #f8d7da; }}\n\
            .place {{ color: #808080; font-style: italic; }}\n</style>\n</head>\n<body>\n\
            <h1>{title}</h1>\n{}\n{message}\n<table class=\"table table-striped\">\n\
            <thead class=\"thead-dark\"><tr><th>Name</th><th>New</th><th>Reference</th><th>Diff</th></thead>\n\
            {tests_html}\n</table>\n</body>\n</html>\n", self.navigation_html())
    }
    pub fn relative_url(&self, filepath: &Path) -> String {
        filepath.strip_prefix(&self.output_dir).unwrap_or(filepath)
            .to_string_lossy().replace('\\', "/")
    }
    /// Unified diff (context 3) with added/removed/place spans; ---/+++ headers dropped.
    pub fn colored_diff(a: &str, b: &str) -> String {
        let a_lines: Vec<&str> = a.lines().collect();
        let b_lines: Vec<&str> = b.lines().collect();
        // LCS table keeps the diff honest for the small dumps used here.
        let (n, m) = (a_lines.len(), b_lines.len());
        let mut lcs = vec![vec![0usize; m + 1]; n + 1];
        for i in (0..n).rev() { for j in (0..m).rev() {
            lcs[i][j] = if a_lines[i] == b_lines[j] { lcs[i + 1][j + 1] + 1 }
                        else { lcs[i + 1][j].max(lcs[i][j + 1]) };
        } }
        let mut ops: Vec<(char, &str)> = Vec::new();
        let (mut i, mut j) = (0, 0);
        while i < n && j < m {
            if a_lines[i] == b_lines[j] { ops.push((' ', a_lines[i])); i += 1; j += 1; }
            else if lcs[i + 1][j] >= lcs[i][j + 1] { ops.push(('-', a_lines[i])); i += 1; }
            else { ops.push(('+', b_lines[j])); j += 1; }
        }
        while i < n { ops.push(('-', a_lines[i])); i += 1; }
        while j < m { ops.push(('+', b_lines[j])); j += 1; }
        // Keep only CONTEXT_LINES of context around each change, @@ marks the cut.
        let changed: Vec<bool> = ops.iter().map(|(c, _)| *c != ' ').collect();
        let mut html = Vec::new();
        let mut skipped = false;
        for (idx, (c, line)) in ops.iter().enumerate() {
            let near = (idx.saturating_sub(Self::CONTEXT_LINES)
                ..=(idx + Self::CONTEXT_LINES).min(ops.len().saturating_sub(1)))
                .any(|k| changed[k]);
            if !near { skipped = true; continue; }
            if skipped { html.push("<span class=\"place\">@@</span>".to_string()); skipped = false; }
            html.push(match c {
                '-' => format!("<span class=\"removed\">-{line}</span>"),
                '+' => format!("<span class=\"added\">+{line}</span>"),
                _ => format!(" {line}"),
            });
        }
        html.join("\n")
    }
    pub fn add_test_result(&mut self, testname: &str, got_desc: &str, ref_desc: &str) -> bool {
        let error = got_desc != ref_desc;
        let status = if error { "FAILED" } else { "" };
        let table_style = if error { " class=\"table-danger\" " } else { "" };
        let cell_class = if error { "text_cell text_cell_larger" } else { "text_cell" };
        let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        let (got, refr) = (esc(got_desc), esc(ref_desc));
        let diff_text = if error { Self::colored_diff(&refr, &got) } else { "&nbsp;".to_string() };
        let test_html = format!("<tr>\n<td{table_style}><b>{testname}</b><br/>{status}</td>\n\
            <td><div class=\"{cell_class}\">{got}</div></td>\n\
            <td><div class=\"{cell_class}\">{refr}</div></td>\n\
            <td><div class=\"{cell_class} text_cell_wider\">{diff_text}</div></td>\n</tr>");
        if error { self.failed_html += &test_html; self.failed_list.push(testname.to_string()); }
        else { self.passed_html += &test_html; self.passed_list.push(testname.to_string()); }
        !error
    }
    pub fn val_to_str(val: &AttrValue) -> String {
        match val {
            AttrValue::Bool(v) => if *v { "1".into() } else { "0".into() },
            AttrValue::Int(v) => v.to_string(),
            AttrValue::Float(v) => fmtf(*v),
            AttrValue::Float2(v) => format!("({}, {})", fmtf(v[0]), fmtf(v[1])),
            AttrValue::Float3(v) => format!("({}, {}, {})", fmtf(v[0]), fmtf(v[1]), fmtf(v[2])),
            AttrValue::Float4(v) | AttrValue::Color(v) | AttrValue::Quaternion(v) =>
                format!("({:.3}, {:.3}, {:.3}, {:.3})", v[0], v[1], v[2], v[3]),
            AttrValue::Int2(v) => format!("({}, {})", v[0], v[1]),
            AttrValue::Matrix4x4(mat) => {
                let mut res = String::from("(");
                for row in mat {
                    res += &format!(" ({}, {}, {}, {})",
                        fmtf(row[0]), fmtf(row[1]), fmtf(row[2]), fmtf(row[3]));
                }
                res + " )"
            }
            AttrValue::Id(name) | AttrValue::VertexGroup(name) => format!("'{name}'"),
            AttrValue::LoopVertex(v) => v.to_string(),
            AttrValue::Edge(v) => format!("{}/{}", v[0].min(v[1]), v[0].max(v[1])),
            AttrValue::MaterialSlot { name, link } => format!("('{name}', {link})"),
            AttrValue::UdimTile(n) => n.to_string(),
            AttrValue::Keyframe { co, handle_left, handle_left_type, handle_right,
                    handle_right_type, interpolation, easing } => {
                let mut res = format!("({}, {}) lh:({} {} {}) rh:({} {} {})",
                    fmtf(co[0]), fmtf(co[1]), fmtf(handle_left[0]), fmtf(handle_left[1]),
                    handle_left_type, fmtf(handle_right[0]), fmtf(handle_right[1]),
                    handle_right_type);
                if interpolation != "LINEAR" { res += &format!(" int:{interpolation}"); }
                if easing != "AUTO" { res += &format!(" ease:{easing}"); }
                res
            }
            AttrValue::SplinePoint { co, weight } =>
                format!("({}, {}, {}) w:{}", fmtf(co[0]), fmtf(co[1]), fmtf(co[2]), fmtf(*weight)),
            AttrValue::Other(s) => s.clone(),
        }
    }
    /// Head/tail single-line dump: at most 2*5 values, "..." in the middle.
    pub fn write_collection_single(col: &[AttrValue], desc: &mut String, line_prefix: &str) {
        desc.push_str(line_prefix);
        let side = Self::SIDE_TO_PRINT_SINGLE_LINE;
        if col.len() <= side * 2 {
            for val in col { desc.push_str(&format!("{} ", Self::val_to_str(val))); }
        } else {
            for val in &col[..side] { desc.push_str(&format!("{} ", Self::val_to_str(val))); }
            desc.push_str("... ");
            for val in &col[col.len() - side..] {
                desc.push_str(&format!("{} ", Self::val_to_str(val)));
            }
        }
        desc.push('\n');
    }
    pub fn write_collection_multi(col: &[AttrValue], desc: &mut String) {
        let side = Self::SIDE_TO_PRINT_MULTI_LINE;
        if col.len() <= side * 2 {
            for val in col { desc.push_str(&format!("    - {}\n", Self::val_to_str(val))); }
        } else {
            for val in &col[..side] { desc.push_str(&format!("    - {}\n", Self::val_to_str(val))); }
            desc.push_str("      ...\n");
            for val in &col[col.len() - side..] {
                desc.push_str(&format!("    - {}\n", Self::val_to_str(val)));
            }
        }
    }
    pub fn write_attr(attr: &Attribute, desc: &mut String) {
        if attr.data.is_empty() { return; }
        desc.push_str(&format!("  - attr '{}' {} {}\n", attr.name, attr.data_type, attr.domain));
        if matches!(attr.data_type.as_str(), "BOOLEAN" | "INT" | "BYTE_INT" | "FLOAT") {
            Self::write_collection_single(&attr.data, desc, "    - ");
        } else {
            Self::write_collection_multi(&attr.data, desc);
        }
    }
    pub fn write_custom_props(props: &[(String, PropValue)], rna_runtime: &[&str],
                              desc: &mut String, prefix: &str) {
        let mut sorted: Vec<_> = props.iter()
            .filter(|(k, _)| !rna_runtime.contains(&k.as_str())).collect();
        sorted.sort_by(|a, b| a.0.cmp(&b.0));
        if sorted.is_empty() { return; }
        desc.push_str(&format!("{prefix}  - props:"));
        for (k, v) in sorted {
            match v {
                PropValue::Str(s) if k != "cycles" => desc.push_str(&format!(" str:{k}='{s}'")),
                PropValue::Str(_) => desc.push_str(&format!(" str:{k}=<cyclesval>")),
                PropValue::Int(i) => desc.push_str(&format!(" int:{k}={i}")),
                PropValue::Float(f) => desc.push_str(&format!(" fl:{k}={}", fmtf(*f))),
                PropValue::Vec(v) if v.len() == 2 =>
                    desc.push_str(&format!(" f2:{k}=({}, {})", fmtf(v[0]), fmtf(v[1]))),
                PropValue::Vec(v) if v.len() == 3 => desc.push_str(&format!(
                    " f3:{k}=({}, {}, {})", fmtf(v[0]), fmtf(v[1]), fmtf(v[2]))),
                PropValue::Vec(v) if v.len() == 4 => desc.push_str(&format!(
                    " f4:{k}=({}, {}, {}, {})", fmtf(v[0]), fmtf(v[1]), fmtf(v[2]), fmtf(v[3]))),
                PropValue::Vec(v) => desc.push_str(&format!(" o:{k}={v:?}")),
                PropValue::Other(s) => desc.push_str(&format!(" o:{k}={s}")),
            }
        }
        desc.push('\n');
    }
    pub fn node_shader_image_desc(&self, tex: &ShaderImageRec) -> String {
        if tex.image_name.is_empty() { return String::new(); }
        let rel_path = if let Some(rest) = tex.filepath.strip_prefix("//") {
            format!("//{}", rest.replace('\\', "/"))
        } else if !Path::new(&tex.filepath).is_absolute() {
            tex.filepath.replace('\\', "/")
        } else {
            // Absolute path: relativize against the input dir when possible.
            match Path::new(&tex.filepath).strip_prefix(&self.input_dir) {
                Ok(p) => p.to_string_lossy().replace('\\', "/"),
                Err(_) => "<outside of test folder>".to_string(),
            }
        };
        let rel_path = if rel_path.starts_with("../../..") {
            Path::new(&tex.filepath).file_name()
                .map(|n| n.to_string_lossy().into_owned()).unwrap_or(rel_path)
        } else { rel_path };
        let mut desc = format!(" tex:'{}' ({}) a:{}", tex.image_name, rel_path,
            if tex.use_alpha { "True" } else { "False" });
        if tex.colorspace_is_data == Some(true) { desc += " data"; }
        if let Some(name) = &tex.colorspace_name { desc += &format!(" {name}"); }
        if tex.texcoords != "UV" { desc += &format!(" uv:{}", tex.texcoords); }
        if let Some(uv) = &tex.uv_map { desc += &format!(" uv_map:{uv:?}"); }
        if tex.extension != "REPEAT" { desc += &format!(" ext:{}", tex.extension); }
        if tex.translation != [0.0; 3] {
            desc += &format!(" tr:({:.3}, {:.3}, {:.3})",
                tex.translation[0], tex.translation[1], tex.translation[2]);
        }
        if tex.rotation != [0.0; 3] {
            desc += &format!(" rot:({:.3}, {:.3}, {:.3})",
                tex.rotation[0], tex.rotation[1], tex.rotation[2]);
        }
        if tex.scale != [1.0; 3] {
            desc += &format!(" scl:({:.3}, {:.3}, {:.3})",
                tex.scale[0], tex.scale[1], tex.scale[2]);
        }
        desc
    }
    pub fn write_animdata_desc(adt: &AnimDataRec, desc: &mut String) {
        if let Some(action) = &adt.action {
            desc.push_str(&format!("  - anim act:{action}"));
            if let Some(slot) = &adt.action_slot { desc.push_str(&format!(" slot:{slot}")); }
            desc.push_str(&format!(" blend:{} drivers:{}\n", adt.action_blend_type, adt.drivers));
        }
    }
    fn write_matrix3(mat: &[[f64; 4]; 4], desc: &mut String) {
        for row in &mat[..3] {
            desc.push_str(&format!("      {} {} {} {}\n",
                fmtf(row[0]), fmtf(row[1]), fmtf(row[2]), fmtf(row[3])));
        }
    }
    /// Textual description of the whole main database, section by section.
    pub fn generate_generic_data_desc(&self, data: &MainData) -> String {
        let mut desc = String::new();
        if !data.meshes.is_empty() {
            desc += &format!("==== Meshes: {}\n", data.meshes.len());
            for mesh in &data.meshes {
                desc += &format!("- Mesh '{}' vtx:{} face:{} loop:{} edge:{}\n",
                    mesh.name, mesh.vertices, mesh.polygons, mesh.loops.len(), mesh.edges.len());
                if !mesh.loops.is_empty() {
                    Self::write_collection_single(&mesh.loops, &mut desc, "    - ");
                }
                if !mesh.edges.is_empty() {
                    Self::write_collection_single(&mesh.edges, &mut desc, "    - ");
                }
                let mut attrs: Vec<&Attribute> = mesh.attributes.iter()
                    .filter(|a| !a.is_internal).collect();
                attrs.sort_by(|a, b| a.name.cmp(&b.name));
                for attr in attrs { Self::write_attr(attr, &mut desc); }
                if mesh.vertex_groups.iter().any(|g| !g.is_empty()) {
                    desc += "  - vertex groups:\n";
                    for groups in mesh.vertex_groups.iter().take(5) {
                        let mut sorted = groups.clone();
                        sorted.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
                        desc += "    -";
                        for (group, weight) in sorted {
                            desc += &format!(" {group}={weight:.3}");
                        }
                        desc += "\n";
                    }
                }
                if !mesh.materials.is_empty() {
                    desc += &format!("  - {} materials\n", mesh.materials.len());
                }
                Self::write_custom_props(&mesh.custom_props, &[], &mut desc, "");
                desc += "\n";
            }
        }
        if !data.curves.is_empty() {
            desc += &format!("==== Curves: {}\n", data.curves.len());
            for curve in &data.curves {
                desc += &format!("- Curve '{}' splines:{}\n", curve.name, curve.splines.len());
                for spline in &curve.splines { Self::write_collection_multi(spline, &mut desc); }
                for attr in curve.attributes.iter().filter(|a| !a.is_internal) {
                    Self::write_attr(attr, &mut desc);
                }
                if !curve.materials.is_empty() {
                    desc += &format!("  - {} materials\n", curve.materials.len());
                }
                desc += "\n";
            }
        }
        if !data.pointclouds.is_empty() {
            desc += &format!("==== Point Clouds: {}\n", data.pointclouds.len());
            for pc in &data.pointclouds {
                desc += &format!("- PointCloud '{}' points:{}\n", pc.name, pc.points);
                for attr in pc.attributes.iter().filter(|a| !a.is_internal) {
                    Self::write_attr(attr, &mut desc);
                }
                if !pc.materials.is_empty() {
                    desc += &format!("  - {} materials\n", pc.materials.len());
                }
                desc += "\n";
            }
        }
        if !data.objects.is_empty() {
            desc += &format!("==== Objects: {}\n", data.objects.len());
            for obj in &data.objects {
                desc += &format!("- Obj '{}' {}", obj.name, obj.obj_type);
                if let Some(d) = &obj.data_name { desc += &format!(" data:'{d}'"); }
                if let Some(p) = &obj.parent {
                    desc += &format!(" par:'{p}' par_type:{}", obj.parent_type);
                    if let Some(bone) = &obj.parent_bone { desc += &format!(" par_bone:'{bone}'"); }
                }
                desc += "\n";
                if let Some(mtx) = &obj.matrix_parent_inverse {
                    if !is_approx_identity(mtx, 0.001) {
                        desc += "  - matrix_parent_inverse:\n";
                        Self::write_matrix3(mtx, &mut desc);
                    }
                }
                desc += &format!("  - pos {}, {}, {}\n",
                    fmtf(obj.location[0]), fmtf(obj.location[1]), fmtf(obj.location[2]));
                desc += &format!("  - rot {}, {}, {}\n",
                    fmtrot(obj.rotation[0]), fmtrot(obj.rotation[1]), fmtrot(obj.rotation[2]));
                desc += &format!("  - scl {:.3}, {:.3}, {:.3}\n",
                    obj.scale[0], obj.scale[1], obj.scale[2]);
                if obj.vertex_groups > 0 {
                    desc += &format!("  - {} vertex groups\n", obj.vertex_groups);
                }
                if obj.material_slots > 0 {
                    desc += &format!("  - {} object materials\n", obj.material_slots);
                }
                if !obj.modifiers.is_empty() {
                    desc += &format!("  - {} modifiers\n", obj.modifiers.len());
                    for (ty, name) in &obj.modifiers { desc += &format!("    - {ty} '{name}'\n"); }
                }
                for bone in &obj.posed_bones { desc += &format!("  - posed bone '{bone}'\n"); }
                if let Some(adt) = &obj.anim { Self::write_animdata_desc(adt, &mut desc); }
            }
            desc += "\n";
        }
        if !data.cameras.is_empty() {
            desc += &format!("==== Cameras: {}\n", data.cameras.len());
            for cam in &data.cameras {
                desc += &format!("- Camera '{}' {} lens:{} clip:{}..{} sensor:{}\n",
                    cam.name, cam.kind, fmtf(cam.lens), fmtf(cam.clip_start),
                    fmtf(cam.clip_end), fmtf(cam.sensor_width));
            }
            desc += "\n";
        }
        if !data.lights.is_empty() {
            desc += &format!("==== Lights: {}\n", data.lights.len());
            for light in &data.lights {
                desc += &format!("- Light '{}' {} energy:{} color:({:.3}, {:.3}, {:.3})",
                    light.name, light.kind, fmtf(light.energy),
                    light.color[0], light.color[1], light.color[2]);
                if light.exposure != 0.0 { desc += &format!(" exposure:{}", fmtf(light.exposure)); }
                if light.normalize_off { desc += " normalize_off"; }
                desc += "\n";
                if let Some(spot) = light.spot_size {
                    desc += &format!("  - spot {spot:.3} blend {:.3}\n", light.spot_blend);
                }
            }
            desc += "\n";
        }
        if !data.materials.is_empty() {
            desc += &format!("==== Materials: {}\n", data.materials.len());
            for mat in &data.materials {
                desc += &format!("- Mat '{}'\n", mat.name);
                desc += &format!("  - base_color ({:.3}, {:.3}, {:.3}, {:.3})\n",
                    mat.base_color[0], mat.base_color[1], mat.base_color[2], mat.base_color[3]);
                desc += &format!("  - metallic {:.3}\n  - roughness {:.3}\n",
                    mat.metallic, mat.roughness);
                let tex = mat.ior_texture.as_ref()
                    .map(|t| self.node_shader_image_desc(t)).unwrap_or_default();
                desc += &format!("  - ior {:.3}{tex}\n", mat.ior);
                desc += &format!("  - alpha_threshold {}\n", fmtf(mat.alpha_threshold));
                desc += &format!("  - surface_render_method {}\n", mat.surface_render_method);
                desc += &format!("  - displacement {}\n", mat.displacement_method);
                if let Some(adt) = &mat.anim { Self::write_animdata_desc(adt, &mut desc); }
                desc += "\n";
            }
        }
        if !data.actions.is_empty() {
            desc += &format!("==== Actions: {}\n", data.actions.len());
            for act in &data.actions {
                desc += &format!("- Action '{}' framerange:({:.1} .. {:.1}) layers:{}\n",
                    act.name, act.frame_range[0], act.frame_range[1], act.layers.len());
                for (layer, strips) in &act.layers {
                    desc += &format!("- ActionLayer {layer} strips:{}\n", strips.len());
                    for (slot, curves) in strips {
                        desc += " - Keyframe strip channelbags:1\n - Channelbag ";
                        if let Some(slot) = slot { desc += &format!("slot '{slot}' "); }
                        desc += &format!("curves:{curves}\n");
                    }
                }
            }
            desc += "\n";
        }
        if !data.armatures.is_empty() {
            desc += &format!("==== Armatures: {}\n", data.armatures.len());
            for arm in &data.armatures {
                desc += &format!("- Armature '{}' {} bones display:{}\n",
                    arm.name, arm.bones.len(), arm.display_type);
                for bone in &arm.bones {
                    desc += &format!("  - bone '{}'", bone.name);
                    if let Some(p) = &bone.parent { desc += &format!(" parent:'{p}'"); }
                    if bone.connect { desc += " connect"; }
                    if bone.no_deform { desc += " no-deform"; }
                    desc += &format!(" inh_scale:{} radius h:{:.3} t:{:.3}\n",
                        bone.inherit_scale, bone.head_radius, bone.tail_radius);
                    Self::write_matrix3(&bone.matrix, &mut desc);
                }
            }
            desc += "\n";
        }
        if !data.images.is_empty() {
            desc += &format!("==== Images: {}\n", data.images.len());
            for img in &data.images {
                desc += &format!("- Image '{}' {}x{} {}bpp\n",
                    img.name, img.size[0], img.size[1], img.depth);
                if img.tiles.len() > 1 {
                    desc += &format!("  - {} tiles: {:?}\n", img.tiles.len(), img.tiles);
                }
            }
            desc += "\n";
        }
        desc
    }
    /// Compare one generated description against its reference text.
    /// In update mode the reference is (re)written and the test counts as updated.
    pub fn generate_and_check(&mut self, testname: &str, got_desc: &str,
                              references: &mut BTreeMap<String, String>) -> bool {
        self.tested_count += 1;
        if self.update_templates {
            references.insert(testname.to_string(), got_desc.to_string());
            self.updated_list.push(testname.to_string());
            return true;
        }
        let ref_desc = references.get(testname).cloned().unwrap_or_default();
        self.add_test_result(testname, got_desc, &ref_desc)
    }
    pub fn import_and_check(&mut self, testname: &str, data: &MainData,
                            references: &mut BTreeMap<String, String>) -> bool {
        let desc = self.generate_generic_data_desc(data);
        self.generate_and_check(testname, &desc, references)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn report() -> Report {
        Report::new("IO", PathBuf::from("/tmp/out/io"), PathBuf::from("/tmp/in"),
                    PathBuf::from("/tmp/ref"), false)
    }
    #[test] fn fmtf_and_fmtrot_normalize() {
        assert_eq!(fmtf(-0.0001), "0.000");
        assert_eq!(fmtf(1.23456), "1.235");
        assert_eq!(fmtrot(-std::f64::consts::PI), "3.142");
        assert_eq!(fmtrot(std::f64::consts::PI), "3.142");
    }
    #[test] fn identity_tolerance() {
        let mut m = [[0.0; 4]; 4];
        for i in 0..4 { m[i][i] = 1.0; }
        assert!(is_approx_identity(&m, 0.001));
        m[0][3] = 0.5;
        assert!(!is_approx_identity(&m, 0.001));
    }
    #[test] fn val_formats() {
        assert_eq!(Report::val_to_str(&AttrValue::Bool(true)), "1");
        assert_eq!(Report::val_to_str(&AttrValue::Edge([3, 1])), "1/3");
        assert_eq!(Report::val_to_str(&AttrValue::Float3([1.0, 0.0, -0.0])), "(1.000, 0.000, 0.000)");
        let kf = AttrValue::Keyframe { co: [1.0, 2.0], handle_left: [0.0, 0.0],
            handle_left_type: "AUTO".into(), handle_right: [3.0, 3.0],
            handle_right_type: "VECTOR".into(), interpolation: "BEZIER".into(),
            easing: "AUTO".into() };
        assert!(Report::val_to_str(&kf).contains("int:BEZIER"));
    }
    #[test] fn collection_head_tail_elision() {
        let col: Vec<AttrValue> = (0..20).map(AttrValue::Int).collect();
        let mut s = String::new();
        Report::write_collection_single(&col, &mut s, "    - ");
        assert!(s.contains("...") && s.contains("19") && !s.contains(" 10 "));
        let mut m = String::new();
        Report::write_collection_multi(&col, &mut m);
        assert!(m.contains("      ...\n"));
    }
    #[test] fn diff_marks_added_removed() {
        let d = Report::colored_diff("a\nb\nc", "a\nx\nc");
        assert!(d.contains("class=\"removed\"") && d.contains("class=\"added\""));
    }
    #[test] fn result_bookkeeping_and_html() {
        let mut r = report();
        let mut refs = BTreeMap::new();
        refs.insert("cube".to_string(), "desc".to_string());
        assert!(r.generate_and_check("cube", "desc", &mut refs));
        assert!(!r.generate_and_check("bad", "got", &mut refs));
        assert_eq!(r.tested_count, 2);
        let html = r.write_html("io_cube");
        assert!(html.contains("BLENDER_TEST_UPDATE=1 ctest -R io_cube"));
        assert!(html.contains("failed: 1"));
        assert!(r.finish_summary().contains("FAILED bad"));
    }
    #[test] fn update_mode_rewrites_reference() {
        let mut r = report();
        r.update_templates = true;
        let mut refs = BTreeMap::new();
        assert!(r.generate_and_check("new", "fresh", &mut refs));
        assert_eq!(refs["new"], "fresh");
        assert!(r.finish_summary().contains("UPDATED new"));
    }
    #[test] fn generic_desc_sections() {
        let r = report();
        let mut data = MainData::default();
        data.meshes.push(MeshRec { name: "Cube".into(), vertices: 8, polygons: 6,
            loops: vec![AttrValue::LoopVertex(0)], edges: vec![AttrValue::Edge([1, 0])],
            ..Default::default() });
        data.objects.push(ObjectRec { name: "Cube".into(), obj_type: "MESH".into(),
            data_name: Some("Cube".into()), scale: [1.0; 3], ..Default::default() });
        data.images.push(ImageRec { name: "tex.png".into(), size: [4, 4], depth: 32,
            tiles: vec![1001, 1002] });
        let desc = r.generate_generic_data_desc(&data);
        assert!(desc.contains("==== Meshes: 1"));
        assert!(desc.contains("- Mesh 'Cube' vtx:8 face:6"));
        assert!(desc.contains("- Obj 'Cube' MESH data:'Cube'"));
        assert!(desc.contains("- Image 'tex.png' 4x4 32bpp"));
        assert!(!desc.contains("==== Cameras"));
    }
    #[test] fn custom_props_sorted_and_cycles_masked() {
        let props = vec![("cycles".to_string(), PropValue::Str("secret".into())),
                         ("b".to_string(), PropValue::Int(2)),
                         ("a".to_string(), PropValue::Float(0.5))];
        let mut s = String::new();
        Report::write_custom_props(&props, &[], &mut s, "");
        assert!(s.find("fl:a=").unwrap() < s.find("int:b=").unwrap());
        assert!(s.contains("str:cycles=<cyclesval>") && !s.contains("secret"));
    }
}
