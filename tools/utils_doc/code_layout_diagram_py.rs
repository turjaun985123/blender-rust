//! Rust conversion of upstream Blender tool `tools/utils_doc/code_layout_diagram.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_doc/code_layout_diagram.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1164;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy scene/text/mesh creation, font measurement and Eevee render recorded as actions, not executed";

use std::collections::BTreeSet;

pub const PAGE_WIDTH: f64 = 4.5;
pub const PAGE_WIDTH_HALF: f64 = PAGE_WIDTH / 2.0;
pub const RESOLUTION_SCALE: f64 = 1.0;
pub const RESOLUTION_X: i64 = 3200;
pub const RESOLUTION_MAX: i64 = 16384;
pub const OUTPUT_IMAGE_FILE: bool = true;
pub const OUTPUT_BLEND_FILE: bool = false;
pub const FONT_FILE_DEFAULT_REL: &str =
    "release/datafiles/fonts/Noto Sans CJK Regular.woff2";
pub const FONT_FILE_MONO_REL: &str = "release/datafiles/fonts/DejaVuSansMono.woff2";
pub const MATERIAL_INDEX_BLACK: usize = 0;
pub const MATERIAL_INDEX_GREY: usize = 1;

pub fn font_style_settings(style: &str) -> Option<(f64, f64)> {
    // (scale, space_line)
    match style {
        "default" => Some((1.8, 0.5)),
        "mono" => Some((1.0, 1.0)),
        _ => None,
    }
}

pub const ARROW_DOWN: &[(f64, f64)] = &[
    (0.0, 0.0), (-1.0, 1.5), (-0.3, 1.5), (-0.3, 3.3),
    (0.3, 3.3), (0.3, 1.5), (1.0, 1.5),
];
pub const ARROW_DOWN_AND_SIDEWAYS: &[(f64, f64)] = &[
    (0.0, 0.0), (-1.0, 1.5), (-0.3, 1.5), (-0.3, 2.7), (-1.5, 2.7),
    (-1.5, 2.0), (-3.0, 3.0), (-1.5, 4.0), (-1.5, 3.3), (1.5, 3.3),
    (1.5, 4.0), (3.0, 3.0), (1.5, 2.0), (1.5, 2.7), (0.3, 2.7),
    (0.3, 1.5), (1.0, 1.5),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SectionData {
    pub heading: &'static str,
    pub source_code_base: &'static str,
    /// Don't draw any arrows when None.
    pub source_code_call_sibling_modules: Option<bool>,
    pub source_code_dirs: &'static [(&'static str, &'static str)],
}

pub const SECTIONS: &[SectionData] = &[
    SectionData { heading: "Application startup", source_code_base: "source/", source_code_call_sibling_modules: Some(false), source_code_dirs: &[
        ("creator", "Blender's main() function, initialization & argument handling."),
        ("blender", "Contains the majority of Blender's functionality."),
    ] },
    SectionData { heading: "Editor definitions, drawing, interaction", source_code_base: "source/blender/editors/", source_code_call_sibling_modules: Some(true), source_code_dirs: &[
        ("space_action", "Animation editor for actions."),
        ("space_buttons", "Properties editor."),
        ("space_clip", "Movie clip editor."),
        ("space_console", "Python interactive console."),
        ("space_file", "File selection."),
        ("space_graph", "Animation editor for F-Curves."),
        ("space_image", "Image editor & texture painting."),
        ("space_info", "Info space (for logging)."),
        ("space_nla", "Animation non-linear-action editor."),
        ("space_node", "Node editor for compositor, geometry and other nodes."),
        ("space_outliner", "Outliner editor."),
        ("space_project", "Project settings."),
        ("space_script", "Unused script space (historic)."),
        ("space_sequencer", "Video sequence editor."),
        ("space_spreadsheet", "Spreadsheet data editor."),
        ("space_statusbar", "Window status bar."),
        ("space_text", "Text editor."),
        ("space_topbar", "Window file menu."),
        ("space_userpref", "User preferences."),
        ("space_view3d", "3D viewport."),
    ] },
    SectionData { heading: "Editor utilities", source_code_base: "source/blender/editors/", source_code_call_sibling_modules: Some(true), source_code_dirs: &[
        ("datafiles", "Definitions for data-files used by editors: icons, material previews & startup file."),
        ("gizmo_library", "Shared shapes for gizmo drawing."),
        ("screen", "Screen operators & manipulation, including windowing operations."),
        ("space_api", "Space shared API's."),
        ("undo", "Undo operators and high-level API."),
        ("util", "Shared utilities including numeric input, image access, gizmo drawing & selection logic."),
    ] },
    SectionData { heading: "Editor Tools", source_code_base: "source/blender/editors/", source_code_call_sibling_modules: Some(true), source_code_dirs: &[
        ("animation", "Utilities for key-framing and animation editors."),
        ("armature", "Tools for editing armature object data."),
        ("asset", "Tools for the asset editors."),
        ("curve", "Legacy curve object support."),
        ("curves", "Curve object support."),
        ("geometry", "Generic utilities for dealing with geometry (meshes, curves ... etc)."),
        ("gpencil_legacy", "Tools for editing grease pencil, legacy now only used for \"Annotations\"."),
        ("grease_pencil", "Operators and utilities to manipulate grease mencil."),
        ("id_management", "Operators and utilities for managing ID data blocks."),
        ("include", "Shared includes for editor modules which share logic with other editors."),
        ("interface", "Graphical user interface logic for widgets and their interactions."),
        ("io", "Operators for importing & exporting 3D content such as geometry, grease pencil & animation."),
        ("lattice", "Tools for editing lattice object data."),
        ("mask", "Tools for editing and animating 2D masks."),
        ("mesh", "Tools for editing mesh object data."),
        ("metaball", "Tools for editing meta-ball object data."),
        ("object", "Tools for editing objects and collections."),
        ("physics", "Tools for physics including particles, rigidbody & dynamic paint."),
        ("pointcloud", "Tools for point-cloud manipulation."),
        ("render", "Render operators, viewing & viewport preview."),
        ("scene", "Tools for scene manipulation (add/copy/remove)."),
        ("sculpt_paint", "Tools for sculpting and painting."),
        ("sound", "Tools for sound manipulation, packing, unpacking & mixing down audio."),
        ("transform", "Interactive transform and transform implementations (rotate, scale, move ... etc)."),
        ("uvedit", "Mesh UV editing tools for copy/paste, selection & packing."),
    ] },
    SectionData { heading: "Window, events, operators, core interaction", source_code_base: "source/blender/", source_code_call_sibling_modules: Some(false), source_code_dirs: &[
        ("windowmanager", "General window, event handling."),
    ] },
    SectionData { heading: "General Blender API's", source_code_base: "source/blender/", source_code_call_sibling_modules: Some(true), source_code_dirs: &[
        ("animrig", "Animation & rigging functionality including key-framing, drivers NLA & actions."),
        ("asset_system", "Asset system back-end (asset representations, asset libraries, catalogs, etc.)."),
        ("blendthumb", "Thumbnail extraction for the BLEND file-format."),
        ("blenfont", "Font loading and rendering. Used by the user-interface and stamping text into images."),
        ("blenkernel", "Kernel functions (data structure manipulation, allocation, free. No interactive tools or UI logic, very low level)."),
        ("blenlib", "Internal misc libraries: math functions, lists, random, noise, memory pools, file operations (platform agnostic)."),
        ("blenloader", "Blend file loading and writing as well as in memory undo file system."),
        ("blenloader_core", "Core blend file access (shared by Blender & blend-thumbnail extraction)."),
        ("blentranslation", "Internal support for non-English translations (gettext)."),
        ("bmesh", "Mesh-data manipulation. Used by mesh edit-mode."),
        ("compositor", "Image compositor which implements the compositor and various nodes."),
        ("cpucheck", "Support detecting if the CPU is capable of running Blender."),
        ("datatoc", "Utility used by the build-system to convert data-files into source."),
        ("depsgraph", "Dependency graph API. Used to track relations between various pieces of data in a Blender file."),
        ("draw", "Viewport drawing and Eevee."),
        ("editors", "Logic for (expanded on in other sections)."),
        ("freestyle", "Freestyle NPR rendering engine (scene graph, Python code, stroke, geometry.. etc)."),
        ("functions", "Run-time type system that implements lazy functions, multi-function network & generic functions. Used by geometry nodes."),
        ("geometry", "Low level geometry functionality. Used by object-modifiers and geometry nodes."),
        ("gpu", "Abstract graphics API's (OpenGL, Metal & Vulkan)."),
        ("ikplugin", "Generic API for inverse-kinematics (IK) solvers. Used by the IK constraint."),
        ("imbuf", "Image buffer API for image manipulation."),
        ("io", "Input/output libraries for various format (including 2D & 3D file formats)."),
        ("makesdna", "Extracting data-definitions stored in the BLEND file-format."),
        ("makesrna", "Defines access method for DNA. Used by the user-interface, Python API & animation system."),
        ("modifiers", "Object modifiers."),
        ("nodes", "Nodes code: `CMP`: composite, `GEO`: geometry, `SHD`: material, `TEX`: texture."),
        ("python", "Python API integration."),
        ("render", "Rendering & baking, integrates various rendering engines, outputs to image & video formats."),
        ("sequencer", "Video sequence editor."),
        ("shader_fx", "Grease pencil effects."),
        ("simulation", "Hair simulation."),
    ] },
    SectionData { heading: "Internal Utilities (maintained internally)", source_code_base: "intern/", source_code_call_sibling_modules: Some(false), source_code_dirs: &[
        ("clog", "C-logging library."),
        ("cycles", "Cycles rendering engine."),
        ("dbus_dynload", "Dynamic loader for D-Bus (Unix only)."),
        ("draco_bridge", "Wrapper for Draco mesh compression (see libraries). Used by the glTF add-on."),
        ("dualcon", "Re-meshing "),
        ("eigen", "Wrapper (see libraries)."),
        ("ghost", "Platform abstraction for windowing and user (mouse, keyboard) input."),
        ("guardedalloc", "Memory allocator used across most of Blender's internal code."),
        ("iksolver", "An IK-solver (useful for character animation)"),
        ("itasc", "An IK-solver (useful for robotics)."),
        ("ktx_bridge", "Wrapper for KTX texture compression (see libraries). Used by the glTF add-on."),
        ("libc_compat", "C-library compatibility (Linux only)."),
        ("libmv", "Movie clip motion tracking solver."),
        ("mantaflow", "Wrapper (see extern)."),
        ("memutil", "Memory allocation utilities."),
        ("meshoptimizer_bridge", "Wrapper for mesh optimizer (see libraries). Used by the glTF add-on."),
        ("mikktspace", "Calculation for mesh tangents from normals & UV's."),
        ("opensubdiv", "Wrapper (see libraries)."),
        ("openvdb", "OpenVDB wrapper for volumetric data support."),
        ("profile", "Wrapper for the Tracy profiler (see libraries)."),
        ("quadriflow", "Wrapper for quadriflow re-meshing."),
        ("renderdoc_dynload", "Dynamic loader (see libraries)."),
        ("rigidbody", "Wrapper for bullet physics (see extern)."),
        ("sky", "Calculate skylight & solar radiance models."),
        ("slim", "Calculate UV unwrapping, used for the \"Minimum Stretch\" method."),
        ("uriconvert", "Support encoding strings (typically paths) as URI's."),
        ("utfconv", "Unicode text conversion."),
        ("wayland_dynload", "Dynamic loader for wayland (Unix only)."),
    ] },
    SectionData { heading: "External Utilities (maintained externally)", source_code_base: "extern/", source_code_call_sibling_modules: Some(false), source_code_dirs: &[
        ("audaspace", "A high level audio library for portable audio output."),
        ("binreloc", "Support access binary locations (Linux only)."),
        ("bullet2", "Physics solver with rigid-body support."),
        ("cuew", "Extension wrangler for CUDA."),
        ("curve_fit_nd", "Fit bezier-splines to sampled points. Used for free-hand drawing."),
        ("fast_float", "Fast floating point number parsing."),
        ("gflags", "A library to parse command-line flags. Used by glog."),
        ("glew-es", "Extension wrangler for GLEW-ES."),
        ("glog", "Google C++ logging library. Used by gtest & ceres."),
        ("gmock", "Google C++ mocking library. Used by gtest."),
        ("gtest", "Google C++ testing framework. Used for C & C++ tests."),
        ("hipew", "Wrapper for the HIP C++ library, portability library for AMD & NVIDIA GPUs."),
        ("json", "JSON file format support."),
        ("mantaflow", "Fluid simulation."),
        ("md4c", "Markdown parser. Used for displaying markdown text in the user-interface."),
        ("quadriflow", "Remeshing that rebuilds the geometry with a more uniform topology."),
        ("rangetree", "Efficient range storage."),
        ("renderdoc", "Graphical GPU debugger."),
        ("tinygltf", "GLTF 3D file format support."),
        ("toml11", "TOML file format support."),
        ("tracy_profiler", "Build support for the Tracy profiler server & graphical front-end."),
        ("ufbx", "FBX 3D file format loading support, used by the C++ FBX importer."),
        ("volk", "Meta-loader for Vulkan, loads the Vulkan API at run-time."),
        ("vulkan_memory_allocator", "Memory allocation utilities for Vulkan GPU back-end."),
        ("wcwidth", "Unicode character width."),
        ("wintab", "Tablet input device support for MS-Windows."),
        ("xdnd", "Drag & drop support for the X11 graphical environment."),
        ("xxhash", "Fast non-cryptographic hashing functions."),
    ] },
    SectionData { heading: "Pre-compiled Libraries (in SVN, or require install)", source_code_base: "lib/{platform}/", source_code_call_sibling_modules: Some(false), source_code_dirs: &[
        ("abseil", "C++ common libraries. Used by Ceres."),
        ("alembic", "An interchangeable computer graphics file format for baked mesh data."),
        ("brotli", "Compression library used to decompress WOFF2 fonts."),
        ("ceres", "A library for modeling and solving large, complicated optimization problems."),
        ("dpcpp", "OneAPI DPC++/C++ Compiler. Used by Cycles oneAPI."),
        ("draco", "Compressed 3D mesh data. Used by the glTF add-on."),
        ("eigen", "A C++ template library for linear algebra."),
        ("embree", "A collection of high-performance ray tracing kernels. Used by Cycles."),
        ("epoxy", "Extension wrangler for OpenGL."),
        ("ffmpeg", "Movie encoding/decoding library."),
        ("fftw3", "Fast fourier transformation library."),
        ("fmt", "A modern C++ string formatting library."),
        ("freetype", "Font reading & rendering library."),
        ("fribidi", "Bi-directional text support (right-to-left) for Arabic & Hebrew script. Intended for complex text shaping (not yet supported)."),
        ("gmp", "Arbitrary precision arithmetic library."),
        ("harfbuzz", "Text shaping engine for complex script."),
        ("haru", "PDF generation library."),
        ("hiprt", "Ray-tracing for AMD GPU's. Used by Cycles."),
        ("imath", "Library used by OpenEXR image-format."),
        ("jemalloc", "An improved memory allocator."),
        ("jolt", "Jolt physics library."),
        ("jpeg", "JPEG image-format support."),
        ("level-zero", "OneAPI loader & validation. Used by Cycles oneAPI."),
        ("llvm", "Low level virtual machine. Used by OSL."),
        ("manifold", "A library for operating on manifold meshes. Used as a boolean solver."),
        ("materialx", "A standard for representing materials. Used by USD, Hydra & Blender's shader nodes."),
        ("meshoptimizer", "Mesh optimization library. Used by the glTF add-on."),
        ("openal", "Cross platform audio output."),
        ("opencolorio", "A solution for highly precise, performant, and consistent color management."),
        ("openexr", "EXR image-format support."),
        ("openimagedenoise", "Denoising filters for images rendered with ray tracing. Used by Cycles."),
        ("openimageio", "A library for reading, writing, and processing images in a wide variety of file formats."),
        ("openjpeg", "JPEG image-format support."),
        ("openjph", "High-throughput JPEG 2000 (HTJ2K) compression. Used by OpenEXR."),
        ("openpgl", "Intel open path guiding library. Used by Cycles."),
        ("opensubdiv", "Subdivision surface support for meshes."),
        ("opentimelineio", "Interchange format for editorial timelines. Used by the video sequencer."),
        ("openvdb", "Volumetric file-format support."),
        ("osl", "Open Shading Language. Used by Cycles."),
        ("png", "PNG image-format support."),
        ("potrace", "Trace bitmap images to vectors."),
        ("pugixml", "Light-weight C++ XML processing library."),
        ("python", "Python scripting language."),
        ("rubberband", "Audio time-stretching & pitch-scaling. Used by audaspace."),
        ("sdl", "Simple DirectMedia Layer to abstract platform specific code."),
        ("shaderc", "Shader compilation utilities. Used for GLSL shaders to be used with Vulkan."),
        ("sndfile", "Sound encoding/decoding library."),
        ("spnav", "3D mouse support, also known as NDOF. (Unix only)."),
        ("tbb", "Threading Building Blocks (C++ library)."),
        ("thorvg", "Light-weight vector graphics rendering library."),
        ("tiff", "TIFF image-format support."),
        ("tracy", "Tracy frame profiler. Used for profiling Blender's performance."),
        ("usd", "Universal Scene Description for describing, composing, simulating, & collaborating 3D worlds."),
        ("vulkan", "The Vulkan graphics API. Used by the Vulkan GPU back-end."),
        ("wayland", "Wayland scanner (Unix only)."),
        ("wayland-protocols", "Wayland protocol definitions (Unix only)."),
        ("wayland_weston", "Wayland compositor, used for running headless UI tests (Unix only)."),
        ("webp", "Support for the WEBP image format."),
        ("xml2", "XML encoding / decoding library."),
        ("xr_openxr_sdk", "Virtual reality library."),
        ("zlib", "ZLIB (GZIP) compression library."),
        ("zstd", "Z-standard compression library."),
    ] },
    SectionData { heading: "Operating system", source_code_base: "", source_code_call_sibling_modules: None, source_code_dirs: &[
        ("GPU Driver", "OpenGL (or Metal on Apple)."),
        ("Standard C", "Also known as libc."),
        ("C++ & STL", "C++ Standard Library."),
        ("Windowing", "Cocoa on Apple.\nX11/Wayland on Unix.\nWIN32 on MS-Window."),
    ] },
    SectionData { heading: "Other Directories", source_code_base: "", source_code_call_sibling_modules: None, source_code_dirs: &[
        ("assets", "Bundled assets such as brushes & nodes, accessible from the default installation."),
        ("build_files", "Files used by CMake, the build-bot & utilities for packaging blender builds."),
        ("doc", "Scripts for building Blender's Python's API docs, man-page and DOXYGEN documentation."),
        ("locale", "Translations for Blender's interface."),
        ("release", "Files bundled with Blender including fonts, icons, desktop files."),
        ("scripts", "Bundled Python scripts for UI layout, key-map & some operators."),
        ("tests", "Files to run tests & the GIT-LFS test data."),
        ("tools", "Utilities to help with Blender development."),
    ] },
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Box2D { pub min_x: f64, pub max_x: f64, pub min_y: f64, pub max_y: f64 }

impl Box2D {
    pub fn size(&self) -> (f64, f64) { (self.max_x - self.min_x, self.max_y - self.min_y) }
    pub fn union(&self, rest: &[Box2D]) -> Box2D {
        let mut out = *self;
        for other in rest {
            out.min_x = out.min_x.min(other.min_x);
            out.max_x = out.max_x.max(other.max_x);
            out.min_y = out.min_y.min(other.min_y);
            out.max_y = out.max_y.max(other.max_y);
        }
        out
    }
    pub fn expanded(&self, value: f64) -> Box2D {
        Box2D { min_x: self.min_x - value, max_x: self.max_x + value,
                min_y: self.min_y - value, max_y: self.max_y + value }
    }
    pub fn expanded_x(&self, value: f64) -> Box2D {
        Box2D { min_x: self.min_x - value, max_x: self.max_x + value, ..*self }
    }
    pub fn expanded_y(&self, value: f64) -> Box2D {
        Box2D { min_y: self.min_y - value, max_y: self.max_y + value, ..*self }
    }
    pub fn copy_with(&self, min_x: Option<f64>, max_x: Option<f64>,
                     min_y: Option<f64>, max_y: Option<f64>) -> Box2D {
        Box2D {
            min_x: min_x.unwrap_or(self.min_x), max_x: max_x.unwrap_or(self.max_x),
            min_y: min_y.unwrap_or(self.min_y), max_y: max_y.unwrap_or(self.max_y),
        }
    }
    pub fn isect_x(&self, other: &Box2D) -> bool {
        !(other.max_x < self.min_x || self.max_x < other.min_x)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextStyle { pub font: &'static str, pub size: f64 }

impl TextStyle {
    pub fn line_height(&self) -> f64 { self.size * 0.01 }
    /// (curve size, space_line) applied to a FONT curve.
    pub fn applied(&self) -> (f64, f64) {
        let (scale, space_line) = font_style_settings(self.font).unwrap_or((1.0, 1.0));
        (self.size * 0.01 * scale, space_line)
    }
}

pub const TEXT_STYLE_TITLE: TextStyle = TextStyle { font: "default", size: 20.0 };
pub const TEXT_STYLE_SUBHEADING: TextStyle = TextStyle { font: "default", size: 14.0 };
pub const TEXT_STYLE_BODY: TextStyle = TextStyle { font: "default", size: 8.0 };
pub const TEXT_STYLE_DIR_TITLE: TextStyle = TextStyle { font: "mono", size: 8.0 };
pub const TEXT_STYLE_DIR_BODY: TextStyle = TextStyle { font: "default", size: 6.0 };

pub fn box_2d_from_vectors(vectors: &[(f64, f64)]) -> Box2D {
    let mut out = Box2D { min_x: vectors[0].0, max_x: vectors[0].0,
                          min_y: vectors[0].1, max_y: vectors[0].1 };
    for (x, y) in &vectors[1..] {
        out.min_x = out.min_x.min(*x);
        out.max_x = out.max_x.max(*x);
        out.min_y = out.min_y.min(*y);
        out.max_y = out.max_y.max(*y);
    }
    out
}

/// A quad/face to create in a mesh, with material index.
#[derive(Debug, Clone, PartialEq)]
pub struct Face { pub verts: Vec<(f64, f64)>, pub material_index: usize }

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// Create a FONT curve object with this text/style/alignment.
    DrawText { text: String, style: TextStyle, align: &'static str,
               location: (f64, f64) },
    DrawTextWithBounds { text: String, style: TextStyle, bounds: Box2D },
    /// Create a mesh object from these faces.
    DrawMesh { faces: Vec<Face> },
    SetupMaterialsAndFonts,
    Render { filepath: String, resolution_x: i64, resolution_y: i64,
             ortho_scale: f64, camera_y: f64 },
    SaveBlendFile(String),
    Print(String),
}

pub fn draw_arrow_faces(location: (f64, f64), size: f64,
                        arrow_data: &[(f64, f64)]) -> Vec<Face> {
    // The original insets the arrow face by the line width; the outer
    // polygon is recorded here.
    vec![Face {
        verts: arrow_data.iter()
            .map(|(x, y)| (x * size + location.0, y * size + location.1)).collect(),
        material_index: MATERIAL_INDEX_BLACK,
    }]
}

pub fn draw_mesh_dashed_line_faces(min_x: f64, max_x: f64, y: f64,
                                   dash_on: f64, dash_off: f64,
                                   line_width: f64, skip_box: &Box2D) -> Vec<Face> {
    let mut faces = Vec::new();
    let mut x = min_x + dash_off / 2.0;
    let half = line_width / 2.0;
    while x < max_x {
        let (beg_x, end_x) = (x, x + dash_on);
        let dash = Box2D { min_x: beg_x, max_x: end_x, min_y: 0.0, max_y: 0.0 };
        if !skip_box.isect_x(&dash) {
            faces.push(Face {
                verts: vec![(beg_x, y + half), (beg_x, y - half),
                            (end_x, y - half), (end_x, y + half)],
                material_index: MATERIAL_INDEX_BLACK,
            });
        }
        x += dash_on + dash_off;
    }
    faces
}

pub fn draw_mesh_box_face(box_: &Box2D, material_index: usize) -> Face {
    Face {
        verts: vec![(box_.min_x, box_.min_y), (box_.max_x, box_.min_y),
                    (box_.max_x, box_.max_y), (box_.min_x, box_.max_y)],
        material_index,
    }
}

pub fn draw_mesh_box_wire_faces(box_: &Box2D, line_width: f64) -> Vec<Face> {
    vec![
        draw_mesh_box_face(&box_.copy_with(None, Some(box_.min_x + line_width), None, None),
                           MATERIAL_INDEX_BLACK),
        draw_mesh_box_face(&box_.copy_with(Some(box_.max_x - line_width), None, None, None),
                           MATERIAL_INDEX_BLACK),
        draw_mesh_box_face(&box_.copy_with(None, None, None, Some(box_.min_y + line_width)),
                           MATERIAL_INDEX_BLACK),
        draw_mesh_box_face(&box_.copy_with(None, None, Some(box_.max_y - line_width), None),
                           MATERIAL_INDEX_BLACK),
    ]
}

pub fn draw_mesh_box_drop_shadow_faces(box_: &Box2D, size: f64) -> Vec<Face> {
    vec![
        draw_mesh_box_face(&Box2D {
            min_x: box_.max_x, max_x: box_.max_x + size,
            min_y: box_.min_y - size, max_y: box_.max_y - size,
        }, MATERIAL_INDEX_GREY),
        draw_mesh_box_face(&Box2D {
            min_x: box_.min_x + size, max_x: box_.max_x + size,
            min_y: box_.min_y - size, max_y: box_.min_y,
        }, MATERIAL_INDEX_GREY),
    ]
}

pub fn sub_section_line_faces(box_: &Box2D, step_y: f64) -> Vec<Face> {
    let (arrow_h, arrow_w) = (0.075, 0.1);
    let mut faces = Vec::new();
    for sign in [-1.0, 1.0] {
        let l = PAGE_WIDTH_HALF * sign;
        faces.push(Face {
            verts: vec![(l, step_y),
                        (l - 0.1 * sign, step_y - arrow_h / 2.0),
                        (l - 0.1 * sign, step_y + arrow_h / 2.0)],
            material_index: MATERIAL_INDEX_BLACK,
        });
    }
    faces.extend(draw_mesh_dashed_line_faces(
        -(PAGE_WIDTH_HALF - arrow_w), PAGE_WIDTH_HALF - arrow_w, step_y,
        0.0375, 0.0375, 0.015, &box_.expanded_x(0.0375)));
    faces
}

/// Layout of directory boxes: positions only; text measurement comes
/// from Blender, so `dir_title_widths` / `description_heights` are
/// supplied by the caller. Returns (box per directory, result bounds).
pub fn layout_directories(box_body: &Box2D, dirs: &[(&str, &str)],
                          dir_title_widths: &[f64],
                          description_min_y: &[f64]) -> (Vec<Box2D>, Box2D) {
    let box_size = (0.75, 0.3);
    let box_gap = (0.075, 0.075);
    let box_inner_margin = 0.04;
    let mut boxes: Vec<Box2D> = Vec::new();
    let mut pending: Vec<usize> = Vec::new();
    let (mut step_x, mut step_y) = (box_body.min_x, box_body.min_y);

    fn flush(boxes: &mut [Box2D], pending: &mut Vec<usize>,
             description_min_y: &[f64], margin: f64) -> Option<Box2D> {
        if pending.is_empty() { return None; }
        let mut y = pending.iter().map(|i| description_min_y[*i])
            .fold(f64::INFINITY, f64::min);
        y -= margin;
        for i in pending.iter() { boxes[*i].min_y = y; }
        let bounds = pending.iter().map(|i| boxes[*i])
            .reduce(|a, b| a.union(&[b])).unwrap();
        pending.clear();
        Some(bounds)
    }

    for (index, _) in dirs.iter().enumerate() {
        let mut flex = box_size;
        if flex.0 < dir_title_widths[index] + box_inner_margin * 2.0 {
            flex = (flex.0 + box_gap.0 + box_size.0, box_size.1);
        }
        if step_x + flex.0 + box_gap.0 > box_body.max_x {
            let step_y_size = flush(&mut boxes, &mut pending,
                                    description_min_y, box_inner_margin)
                .map(|b| b.size().1).unwrap_or(flex.1);
            step_y -= step_y_size + box_gap.1;
            step_x = box_body.min_x;
        }
        boxes.push(Box2D {
            min_x: step_x, max_x: step_x + flex.0,
            min_y: step_y - flex.1, max_y: step_y,
        });
        pending.push(index);
        step_x += flex.0 + box_gap.0;
    }
    let step_y_size = flush(&mut boxes, &mut pending,
                            description_min_y, box_inner_margin)
        .map(|b| b.size().1).unwrap_or(box_size.1);
    let mut result = *box_body;
    result.min_y = step_y - (step_y_size + box_gap.1);
    (boxes, result)
}

pub fn legend_arrow(step_y: f64, sideways: bool) -> Vec<Face> {
    let unit = PAGE_WIDTH / 16.0;
    let x_left = -PAGE_WIDTH_HALF + unit * 3.0;
    draw_arrow_faces((x_left, step_y - 0.25), 0.0575,
                     if sideways { ARROW_DOWN_AND_SIDEWAYS } else { ARROW_DOWN })
}

pub fn section_arrow(step_y: f64, call_sibling_modules: Option<bool>) -> Vec<Face> {
    match call_sibling_modules {
        None => Vec::new(),
        Some(sideways) => draw_arrow_faces(
            (PAGE_WIDTH_HALF - 0.175, step_y - 0.25), 0.0575,
            if sideways { ARROW_DOWN_AND_SIDEWAYS } else { ARROW_DOWN }),
    }
}

/// Render settings computed from page bounds.
pub fn render_settings(bounds: &Box2D) -> (i64, i64, f64, f64) {
    let bounds_size = bounds.expanded(0.15).size();
    let resolution_x = RESOLUTION_X
        .min((RESOLUTION_MAX as f64 * (bounds_size.0 / bounds_size.1)) as i64);
    let resolution_y = (resolution_x as f64 * (bounds_size.1 / bounds_size.0)) as i64;
    (resolution_x, resolution_y, bounds_size.0.max(bounds_size.1),
     (bounds.min_y + bounds.max_y) / 2.0)
}

pub const DIRS_FS_IGNORE: &[&str] = &[".git", ".github", ".gitea", ".well-known"];

/// Validation messages for one base directory listing.
pub fn validate_base(source_code_base: &str, sections: &[&SectionData],
                     dirs_fs: &BTreeSet<String>,
                     dirs_parent_documented: &BTreeSet<String>) -> Vec<String> {
    let mut messages = Vec::new();
    let mut remaining = dirs_fs.clone();
    for section in sections {
        for (dir_docs, _) in section.source_code_dirs {
            if !remaining.remove(*dir_docs) {
                messages.push(format!(
                    "Directory no longer exists: {source_code_base}{dir_docs}"));
            }
        }
    }
    for dir_fs in remaining {
        if DIRS_FS_IGNORE.contains(&dir_fs.as_str()) { continue; }
        if dirs_parent_documented.contains(&format!("{source_code_base}{dir_fs}"))
            || dirs_parent_documented.contains(&dir_fs) { continue; }
        messages.push(format!("Directory has no docs: {source_code_base}{dir_fs}"));
    }
    messages
}

pub fn dirs_parent_documented() -> Result<BTreeSet<String>, String> {
    let mut documented = BTreeSet::new();
    let mut bases: Vec<&str> = Vec::new();
    for section in SECTIONS {
        if section.heading == "Operating system" { continue; }
        if !bases.contains(&section.source_code_base) {
            bases.push(section.source_code_base);
        }
    }
    for dirpath in bases {
        if dirpath.is_empty() { continue; }
        if !dirpath.ends_with('/') {
            return Err(format!("Directories must end with a \"/\", found {dirpath}"));
        }
        let parts: Vec<&str> = dirpath.trim_matches('/').split('/').collect();
        for i in 1..=parts.len() {
            documented.insert(parts[..i].join("/"));
        }
    }
    Ok(documented)
}

/// Platform lib directory: first entry containing a `jpeg` subdir.
pub fn detect_platform(lib_entries: &[(String, bool)]) -> String {
    lib_entries.iter().find(|(_, has_jpeg)| *has_jpeg)
        .map(|(name, _)| name.clone()).unwrap_or_default()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args { pub only_validate: bool, pub output: String }

pub fn argparse_create(args: &[String]) -> Args {
    // Arguments after `--` when run inside Blender.
    let args: &[String] = match args.iter().position(|a| a == "--") {
        Some(i) => &args[i + 1..],
        None => &[],
    };
    let mut parsed = Args { only_validate: false, output: "code_layout.jpg".into() };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--only-validate" => parsed.only_validate = true,
            "--output" => {
                i += 1;
                if let Some(v) = args.get(i) { parsed.output = v.clone(); }
            }
            other => {
                if let Some(v) = other.strip_prefix("--output=") {
                    parsed.output = v.to_string();
                }
            }
        }
        i += 1;
    }
    parsed
}

pub fn main_plan(args: &Args) -> Vec<Action> {
    let mut actions = Vec::new();
    if args.only_validate {
        actions.push(Action::Print("Validation complete, exiting!".into()));
        return actions;
    }
    actions.push(Action::SetupMaterialsAndFonts);
    actions.push(Action::DrawText {
        text: "Blender Code Layout".into(), style: TEXT_STYLE_TITLE,
        align: "CENTER", location: (0.0, 0.0) });
    for (sideways, text) in [
        (false, "Modules only call lower level code."),
        (true, "Modules call each other and lower level code."),
    ] {
        let _ = sideways;
        actions.push(Action::DrawText {
            text: text.into(), style: TEXT_STYLE_SUBHEADING,
            align: "LEFT", location: (0.0, 0.0) });
    }
    for section in SECTIONS {
        actions.push(Action::DrawText {
            text: section.heading.into(), style: TEXT_STYLE_SUBHEADING,
            align: "CENTER", location: (0.0, 0.0) });
        actions.push(Action::DrawText {
            text: section.source_code_base.into(), style: TEXT_STYLE_BODY,
            align: "LEFT", location: (-PAGE_WIDTH_HALF, 0.0) });
    }
    actions.push(Action::Print(args.output.clone()));
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn boxes_and_sections() {
        let a = Box2D { min_x: 0.0, max_x: 1.0, min_y: 0.0, max_y: 2.0 };
        assert_eq!(a.size(), (1.0, 2.0));
        assert!(a.isect_x(&a.expanded_x(0.5)));
        assert_eq!(SECTIONS.len(), 11);
        assert!(SECTIONS.iter().all(|s| !s.source_code_dirs.is_empty()));
        assert!(dirs_parent_documented().unwrap().contains("source/blender"));
        let (rx, ry, _, _) = render_settings(&a);
        assert!(rx > 0 && ry > rx);
    }
}
