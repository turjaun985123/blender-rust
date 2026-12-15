//! Object add/delete/duplicate/convert/join operators (28 operators).
//! Conversion over a stand-in scene/object model: drop-coordinate and
//! generic add-option resolution (location/rotation alignment/scale,
//! edit-mode and local-view bits), primitive creation dispatch with
//! default names, lattice-to-selected, collection/data instancing,
//! delete, make-instances-real, conversion planning/execution,
//! duplication, add-named, transform-to-mouse, join and shape-key join
//! dispatch, plus the full operator/property definition tables, are
//! reproduced. Real geometry construction (mesh/curve/grease-pencil
//! primitives, evaluated conversion, join merging) is represented by
//! object records and caller-visible result data, not actual datablocks.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_add.cc";
pub const ORIGINAL_LINES: u32 = 5641;
pub const STATUS: &str =
    "written-partial: primitive geometry construction, evaluated object conversion internals, join merging, depsgraph/notifiers and asset/file-select UI are stand-ins";

use std::collections::BTreeSet;

pub const OBJECT_ADD_SIZE_MAXF: f32 = 1.0e6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorStatus(pub u32);
impl OperatorStatus {
    pub const FINISHED: Self = Self(1);
    pub const CANCELLED: Self = Self(2);
    pub const RUNNING_MODAL: Self = Self(4);
    pub const PASS_THROUGH: Self = Self(8);
    pub const INTERFACE: Self = Self(16);
}
impl std::ops::BitOr for OperatorStatus {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReportLevel { Info, Warning, Error }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report { pub level: ReportLevel, pub message: String }
#[derive(Clone, Debug, Default)]
pub struct ReportList(pub Vec<Report>);
impl ReportList {
    pub fn error(&mut self, m: impl Into<String>) {
        self.0.push(Report { level: ReportLevel::Error, message: m.into() });
    }
    pub fn warning(&mut self, m: impl Into<String>) {
        self.0.push(Report { level: ReportLevel::Warning, message: m.into() });
    }
    pub fn info(&mut self, m: impl Into<String>) {
        self.0.push(Report { level: ReportLevel::Info, message: m.into() });
    }
}

/// Object types (`OB_*` subset appearing in this file).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ObjectType {
    Empty, Mesh, Curve, Surface, Font, Metaball, Armature, Lattice,
    Camera, Light, Speaker, LightProbe, Curves, PointCloud, GreasePencil,
    Volume, Other(i32),
}
impl ObjectType {
    pub fn default_name(self) -> &'static str {
        match self {
            Self::Empty => "Empty", Self::Mesh => "Mesh",
            Self::Curve => "Curve", Self::Surface => "Surface",
            Self::Font => "Text", Self::Metaball => "Metaball",
            Self::Armature => "Armature", Self::Lattice => "Lattice",
            Self::Camera => "Camera", Self::Light => "Light",
            Self::Speaker => "Speaker", Self::LightProbe => "Light Probe",
            Self::Curves => "Curves", Self::PointCloud => "Point Cloud",
            Self::GreasePencil => "Grease Pencil", Self::Volume => "Volume",
            Self::Other(_) => "Object",
        }
    }
    /// Types that can carry a lattice modifier.
    pub fn can_have_lattice_modifier(self) -> bool {
        matches!(self, Self::Mesh | Self::Curve | Self::Surface | Self::Font
            | Self::Curves | Self::GreasePencil | Self::Lattice)
    }
    /// Join poll types.
    pub fn can_join(self) -> bool {
        matches!(self, Self::Mesh | Self::Curve | Self::Surface
            | Self::Armature | Self::Curves | Self::GreasePencil
            | Self::PointCloud)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SceneObject {
    pub id: u64,
    pub name: String,
    pub object_type: ObjectType,
    pub location: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
    pub selected: bool,
    pub editable: bool,
    pub indirect_linked: bool,
    pub override_deletable: bool,
    pub data_is_libdata: bool,
    pub has_data: bool,
    pub data_id: u64,
    pub parent_id: Option<u64>,
    pub local_view_bits: u16,
    pub in_edit_mode: bool,
    pub real_users: i32,
    pub extra_users: i32,
    pub instance_collection: Option<String>,
    pub modifiers: Vec<String>,
    pub shape_keys: Vec<String>,
    /// Bounding-box half extents, for lattice fitting.
    pub bounds_half_extents: [f32; 3],
    pub is_volume_lightprobe: bool,
}
impl SceneObject {
    pub fn new(id: u64, name: impl Into<String>, object_type: ObjectType) -> Self {
        Self {
            id, name: name.into(), object_type,
            location: [0.0; 3], rotation: [0.0; 3], scale: [1.0; 3],
            selected: false, editable: true, indirect_linked: false,
            override_deletable: true, data_is_libdata: false,
            has_data: object_type != ObjectType::Empty, data_id: id,
            parent_id: None, local_view_bits: 0, in_edit_mode: false,
            real_users: 1, extra_users: 0, instance_collection: None,
            modifiers: Vec::new(), shape_keys: Vec::new(),
            bounds_half_extents: [1.0; 3], is_volume_lightprobe: false,
        }
    }
    pub fn has_zero_scaled_axis(&self) -> bool {
        self.scale.iter().any(|s| *s == 0.0)
    }
}

/// Stand-in scene: objects, active id, 3D cursor, id allocator.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub objects: Vec<SceneObject>,
    pub active_id: Option<u64>,
    pub cursor_location: [f32; 3],
    pub cursor_rotation: [f32; 3],
    pub next_id: u64,
    pub next_data_id: u64,
}
impl Default for Scene {
    fn default() -> Self {
        Self { objects: Vec::new(), active_id: None,
               cursor_location: [0.0; 3], cursor_rotation: [0.0; 3],
               next_id: 1, next_data_id: 1 }
    }
}
impl Scene {
    pub fn object(&self, id: u64) -> Option<&SceneObject> {
        self.objects.iter().find(|o| o.id == id)
    }
    pub fn object_mut(&mut self, id: u64) -> Option<&mut SceneObject> {
        self.objects.iter_mut().find(|o| o.id == id)
    }
    pub fn active(&self) -> Option<&SceneObject> {
        self.active_id.and_then(|id| self.object(id))
    }
    pub fn selected_ids(&self) -> Vec<u64> {
        self.objects.iter().filter(|o| o.selected).map(|o| o.id).collect()
    }
    fn unique_name(&self, base: &str) -> String {
        if !self.objects.iter().any(|o| o.name == base) {
            return base.to_string();
        }
        for i in 1..1000 {
            let candidate = format!("{base}.{i:03}");
            if !self.objects.iter().any(|o| o.name == candidate) {
                return candidate;
            }
        }
        format!("{base}.999")
    }
}

/* ---------------- math helpers ---------------- */

pub type Quat = [f32; 4]; // w, x, y, z (Blender order)

pub fn axis_angle_to_quat(axis: [f32; 3], angle: f32) -> Quat {
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if len == 0.0 { return [1.0, 0.0, 0.0, 0.0]; }
    let s = (angle * 0.5).sin() / len;
    [(angle * 0.5).cos(), axis[0] * s, axis[1] * s, axis[2] * s]
}
pub fn mul_quat(a: Quat, b: Quat) -> Quat {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}
/// Quaternion to XYZ euler.
pub fn quat_to_euler(q: Quat) -> [f32; 3] {
    let [w, x, y, z] = q;
    let sinr_cosp = 2.0 * (w * x + y * z);
    let cosr_cosp = 1.0 - 2.0 * (x * x + y * y);
    let roll = sinr_cosp.atan2(cosr_cosp);
    let sinp = 2.0 * (w * y - z * x);
    let pitch = if sinp.abs() >= 1.0 {
        std::f32::consts::FRAC_PI_2.copysign(sinp)
    } else {
        sinp.asin()
    };
    let siny_cosp = 2.0 * (w * z + x * y);
    let cosy_cosp = 1.0 - 2.0 * (y * y + z * z);
    [roll, pitch, siny_cosp.atan2(cosy_cosp)]
}

/// `rotation_from_quat`: align the object's axis to the view.
pub fn rotation_from_quat(view_quat: Quat, align_axis: char) -> [f32; 3] {
    match align_axis {
        'X' => {
            let quat_y = axis_angle_to_quat([0.0, 1.0, 0.0],
                                            std::f32::consts::FRAC_PI_2);
            quat_to_euler(mul_quat(view_quat, quat_y))
        }
        'Y' => {
            let mut rot = quat_to_euler(view_quat);
            rot[0] -= std::f32::consts::FRAC_PI_2;
            rot
        }
        _ => quat_to_euler(view_quat), // 'Z'
    }
}

/// `rotation_from_view`: negates viewquat w, zero without a 3D region.
pub fn rotation_from_view(view_quat: Option<Quat>, align_axis: char) -> [f32; 3] {
    match view_quat {
        Some(mut q) => {
            q[0] *= -1.0;
            rotation_from_quat(q, align_axis)
        }
        None => [0.0; 3],
    }
}

/// `location_from_view` is the 3D cursor location.
pub fn location_from_view(scene: &Scene) -> [f32; 3] {
    scene.cursor_location
}

/* ---------------- drop coordinates ---------------- */

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DropXy {
    pub drop_x: Option<i32>,
    pub drop_y: Option<i32>,
}
impl DropXy {
    pub fn is_set(&self) -> bool {
        self.drop_x.is_some() && self.drop_y.is_some()
    }
    /// Region-space coordinate, or `(0,0)` + false when unset.
    pub fn get(&self, region_min: [i32; 2]) -> ([i32; 2], bool) {
        if !self.is_set() {
            return ([0, 0], false);
        }
        ([self.drop_x.unwrap() - region_min[0],
          self.drop_y.unwrap() - region_min[1]], true)
    }
    /// Generic invoke: fill from mouse event if unset, then exec runs.
    pub fn generic_invoke(&mut self, event_xy: [i32; 2]) {
        if !self.is_set() {
            self.drop_x = Some(event_xy[0]);
            self.drop_y = Some(event_xy[1]);
        }
    }
}

/* ---------------- generic add options ---------------- */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align { World, View, Cursor }

#[derive(Clone, Debug, PartialEq)]
pub struct GenericAddProps {
    pub enter_editmode: Option<bool>,
    pub align: Option<Align>,
    pub location: Option<[f32; 3]>,
    pub rotation: Option<[f32; 3]>,
    pub scale: Option<[f32; 3]>,
}
impl Default for GenericAddProps {
    fn default() -> Self {
        Self { enter_editmode: None, align: None, location: None,
               rotation: None, scale: None }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UserPrefs {
    pub add_editmode: bool,
    pub add_view_aligned: bool,
    pub add_cursor_aligned: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AddContext {
    pub view_quat: Option<Quat>,
    pub local_view_bits: u16,
    pub prefs: UserPrefs,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GenericAddOpts {
    pub location: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
    pub enter_editmode: bool,
    pub local_view_bits: u16,
    pub is_view_aligned: bool,
    pub align: Align,
}

/// `add_generic_get_opts`: resolves edit-mode (prop > preference),
/// location (prop > cursor), rotation (prop > align prop > preference;
/// world/view/cursor), scale (prop > 1). Writes resolved values back
/// into `props` like RNA property setting on redo. Preserves the
/// upstream quirk that `is_view_aligned` is computed from the default
/// alignment before an explicitly set align property is read.
pub fn add_generic_get_opts(
    scene: &Scene, ctx: &AddContext, props: &mut GenericAddProps,
    view_align_axis: char, want_enter_editmode: bool,
) -> GenericAddOpts {
    let enter_editmode = if want_enter_editmode {
        match props.enter_editmode {
            Some(v) => v,
            None => {
                props.enter_editmode = Some(ctx.prefs.add_editmode);
                ctx.prefs.add_editmode
            }
        }
    } else {
        false
    };
    let location = match props.location {
        Some(loc) => loc,
        None => {
            let loc = location_from_view(scene);
            props.location = Some(loc);
            loc
        }
    };
    let (rotation, is_view_aligned, align) = match props.rotation {
        Some(rot) => (rot, false, props.align.unwrap_or(Align::World)),
        None => {
            let mut alignment = Align::World;
            // Quirk: checked before reading the set align property.
            let mut is_view_aligned = alignment == Align::View;
            if let Some(set_align) = props.align {
                alignment = set_align;
            } else if ctx.prefs.add_view_aligned {
                is_view_aligned = true;
                alignment = Align::View;
                props.align = Some(Align::View);
            } else if ctx.prefs.add_cursor_aligned {
                alignment = Align::Cursor;
                props.align = Some(Align::Cursor);
            } else {
                props.align = Some(Align::World);
            }
            let rot = match alignment {
                Align::World => [0.0; 3],
                Align::View => rotation_from_view(ctx.view_quat, view_align_axis),
                Align::Cursor => scene.cursor_rotation,
            };
            props.rotation = Some(rot);
            (rot, is_view_aligned, alignment)
        }
    };
    let scale = match props.scale {
        Some(s) => s,
        None => {
            props.scale = Some([1.0; 3]);
            [1.0; 3]
        }
    };
    GenericAddOpts {
        location, rotation, scale, enter_editmode,
        local_view_bits: ctx.local_view_bits, is_view_aligned, align,
    }
}

/// `view_align_update`: changing align unsets stored rotation.
pub fn view_align_update(props: &mut GenericAddProps) {
    props.rotation = None;
}

/* ---------------- core add ---------------- */

/// `init_transform_on_add`.
pub fn init_transform_on_add(object: &mut SceneObject,
                             location: Option<[f32; 3]>,
                             rotation: Option<[f32; 3]>) {
    if let Some(loc) = location { object.location = loc; }
    if let Some(rot) = rotation { object.rotation = rot; }
}

/// `add_type_with_obdata` / `add_type`: exits edit mode everywhere,
/// deselects all, creates + activates + selects the new object, applies
/// transform and local-view bits, optionally enters edit mode.
pub fn add_type_with_obdata(
    scene: &mut Scene, object_type: ObjectType, name: Option<&str>,
    location: Option<[f32; 3]>, rotation: Option<[f32; 3]>,
    enter_editmode: bool, local_view_bits: u16, obdata_id: Option<u64>,
) -> u64 {
    for object in &mut scene.objects {
        object.in_edit_mode = false;
        object.selected = false;
    }
    let id = scene.next_id;
    scene.next_id += 1;
    let data_id = match obdata_id {
        Some(d) => d,
        None => {
            let d = scene.next_data_id;
            scene.next_data_id += 1;
            d
        }
    };
    let base_name = name.unwrap_or_else(|| object_type.default_name());
    let unique = scene.unique_name(base_name);
    let mut object = SceneObject::new(id, unique, object_type);
    object.data_id = data_id;
    object.selected = true;
    object.local_view_bits = local_view_bits;
    object.in_edit_mode = enter_editmode;
    init_transform_on_add(&mut object, location, rotation);
    scene.objects.push(object);
    scene.active_id = Some(id);
    id
}

pub fn add_type(
    scene: &mut Scene, object_type: ObjectType, name: Option<&str>,
    location: Option<[f32; 3]>, rotation: Option<[f32; 3]>,
    enter_editmode: bool, local_view_bits: u16,
) -> u64 {
    add_type_with_obdata(scene, object_type, name, location, rotation,
                         enter_editmode, local_view_bits, None)
}

/// `object_add_exec`: radius scales object data, except lattice where it
/// scales the object itself (rest state must not be scaled).
pub fn object_add_exec(
    scene: &mut Scene, ctx: &AddContext, props: &mut GenericAddProps,
    object_type: ObjectType, radius: f32,
) -> (OperatorStatus, u64) {
    let opts = add_generic_get_opts(scene, ctx, props, 'Z', true);
    let id = add_type(scene, object_type, None, Some(opts.location),
                      Some(opts.rotation), opts.enter_editmode,
                      opts.local_view_bits);
    if let Some(object) = scene.object_mut(id) {
        if object_type == ObjectType::Lattice {
            object.scale = [radius; 3];
        } else {
            object.bounds_half_extents = [radius; 3];
        }
    }
    (OperatorStatus::FINISHED, id)
}

/* ---------------- specific add operators ---------------- */

pub fn lightprobe_defname(probe_type: &str) -> &'static str {
    match probe_type {
        "VOLUME" => "Irradiance Volume",
        "PLANE" => "Reflection Plane",
        "SPHERE" => "Reflection Cubemap",
        _ => "Light Probe",
    }
}
pub fn effector_defname(field_type: &str) -> &'static str {
    match field_type {
        "FORCE" => "Force", "VORTEX" => "Vortex", "MAGNET" => "Magnet",
        "WIND" => "Wind", "GUIDE" => "Curve Guide", "TEXTURE" => "Texture",
        "HARMONIC" => "Harmonic", "CHARGE" => "Charge",
        "LENNARDJ" => "Lennard-Jones", "BOID" => "Boid",
        "TURBULENCE" => "Turbulence", "DRAG" => "Drag",
        "FLUIDFLOW" => "Fluid Flow", _ => "Field",
    }
}
pub fn light_defname(light_type: &str) -> &'static str {
    match light_type {
        "POINT" => "Point", "SUN" => "Sun", "SPOT" => "Spot",
        "AREA" => "Area", _ => "Light",
    }
}

/// Shared exec for the many typed add operators: resolves generic opts
/// with the operator's align axis, creates the object with its default
/// name and radius. Returns new object id.
pub fn typed_add_exec(
    scene: &mut Scene, ctx: &AddContext, props: &mut GenericAddProps,
    object_type: ObjectType, name: Option<&str>, radius: f32,
    align_axis: char, want_enter_editmode: bool, force_enter_editmode: bool,
) -> (OperatorStatus, u64) {
    let opts = add_generic_get_opts(scene, ctx, props, align_axis,
                                    want_enter_editmode);
    let id = add_type(scene, object_type, name, Some(opts.location),
                      Some(opts.rotation),
                      force_enter_editmode || opts.enter_editmode,
                      opts.local_view_bits);
    if let Some(object) = scene.object_mut(id) {
        object.bounds_half_extents = [radius; 3];
        object.scale = opts.scale;
    }
    (OperatorStatus::FINISHED, id)
}

/// Effector: GUIDE becomes a curve path, others empties; wind/vortex get
/// directional display (recorded as modifier marker here).
pub fn effector_add_exec(
    scene: &mut Scene, ctx: &AddContext, props: &mut GenericAddProps,
    field_type: &str, radius: f32,
) -> (OperatorStatus, u64) {
    let object_type = if field_type == "GUIDE" {
        ObjectType::Curve
    } else {
        ObjectType::Empty
    };
    let (status, id) = typed_add_exec(
        scene, ctx, props, object_type, Some(effector_defname(field_type)),
        radius, 'Z', true, false);
    if let Some(object) = scene.object_mut(id) {
        object.modifiers.push(format!("Field:{field_type}"));
    }
    (status, id)
}

/// Empty image: empty object carrying image data; invoke opens the file
/// selector when no filepath is set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageAddInvoke { FileSelect, Exec }
pub fn object_image_add_invoke(filepath: &str, drop_set: bool) -> ImageAddInvoke {
    if filepath.is_empty() && !drop_set {
        ImageAddInvoke::FileSelect
    } else {
        ImageAddInvoke::Exec
    }
}
pub fn object_image_add_exec(
    scene: &mut Scene, ctx: &AddContext, props: &mut GenericAddProps,
    filepath: &str, background: bool,
) -> (OperatorStatus, u64) {
    let (status, id) = typed_add_exec(
        scene, ctx, props, ObjectType::Empty, None, 1.0, 'Z', false, false);
    if let Some(object) = scene.object_mut(id) {
        object.modifiers.push(format!(
            "Image:{}:{}", filepath, if background { "background" } else { "foreground" }));
    }
    (status, id)
}

/// Collection instance / external collection drop.
#[derive(Clone, Debug, PartialEq)]
pub struct CollectionAddInfo {
    pub collection_name: String,
    pub location: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
    pub local_view_bits: u16,
}
pub fn collection_instance_add_exec(
    scene: &mut Scene, info: &CollectionAddInfo,
) -> (OperatorStatus, u64) {
    let id = add_type(scene, ObjectType::Empty, Some(&info.collection_name),
                      Some(info.location), Some(info.rotation), false,
                      info.local_view_bits);
    if let Some(object) = scene.object_mut(id) {
        object.instance_collection = Some(info.collection_name.clone());
        object.scale = info.scale;
        object.has_data = false;
    }
    (OperatorStatus::FINISHED, id)
}

/// External collection drop: instance empty or real collection objects
/// (`use_instance` false links the collection's objects directly —
/// represented by one object per member name).
pub fn collection_external_asset_drop_exec(
    scene: &mut Scene, info: &CollectionAddInfo, use_instance: bool,
    member_names: &[String],
) -> (OperatorStatus, Vec<u64>) {
    if use_instance {
        let (status, id) = collection_instance_add_exec(scene, info);
        return (status, vec![id]);
    }
    let mut ids = Vec::new();
    for member in member_names {
        let id = add_type(scene, ObjectType::Mesh, Some(member),
                          Some(info.location), Some(info.rotation), false,
                          info.local_view_bits);
        ids.push(id);
    }
    (OperatorStatus::FINISHED, ids)
}

/// Data instance: new object sharing existing data-block.
pub fn object_data_instance_add_exec(
    scene: &mut Scene, ctx: &AddContext, props: &mut GenericAddProps,
    object_type: ObjectType, data_name: &str, data_id: u64,
) -> (OperatorStatus, u64) {
    let opts = add_generic_get_opts(scene, ctx, props, 'Z', false);
    let id = add_type_with_obdata(
        scene, object_type, Some(data_name), Some(opts.location),
        Some(opts.rotation), false, opts.local_view_bits, Some(data_id));
    (OperatorStatus::FINISHED, id)
}

/// Lattice to selected: bounds of targets (that can carry a lattice
/// modifier), fit + margin + resolution, optional lattice modifiers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LatticeAddProps {
    pub fit_to_selected: bool,
    pub radius: f32,
    pub margin: f32,
    pub add_modifiers: bool,
    pub resolution: [i32; 3],
}
impl Default for LatticeAddProps {
    fn default() -> Self {
        Self { fit_to_selected: true, radius: 1.0, margin: 0.0,
               add_modifiers: true, resolution: [2, 2, 2] }
    }
}
pub fn lattice_add_to_selected_exec(
    scene: &mut Scene, ctx: &AddContext, props: &mut GenericAddProps,
    lattice: &LatticeAddProps,
) -> (OperatorStatus, Option<u64>) {
    let targets: Vec<u64> = scene.objects.iter()
        .filter(|o| o.selected && o.object_type.can_have_lattice_modifier())
        .map(|o| o.id).collect();
    let opts = add_generic_get_opts(scene, ctx, props, 'Z', true);
    let (location, scale) = if lattice.fit_to_selected && !targets.is_empty() {
        let mut min = [f32::MAX; 3];
        let mut max = [f32::MIN; 3];
        for id in &targets {
            if let Some(o) = scene.object(*id) {
                for axis in 0..3 {
                    let half = o.bounds_half_extents[axis] * o.scale[axis].abs();
                    min[axis] = min[axis].min(o.location[axis] - half);
                    max[axis] = max[axis].max(o.location[axis] + half);
                }
            }
        }
        let center = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5,
                      (min[2] + max[2]) * 0.5];
        let size = [(max[0] - min[0]) * 0.5 + lattice.margin,
                    (max[1] - min[1]) * 0.5 + lattice.margin,
                    (max[2] - min[2]) * 0.5 + lattice.margin];
        (center, size)
    } else {
        (opts.location, [lattice.radius; 3])
    };
    let id = add_type(scene, ObjectType::Lattice, None, Some(location),
                      Some(opts.rotation), opts.enter_editmode,
                      opts.local_view_bits);
    if let Some(object) = scene.object_mut(id) {
        object.scale = scale;
        object.modifiers.push(format!(
            "LatticeResolution:{}x{}x{}",
            lattice.resolution[0].clamp(1, 64),
            lattice.resolution[1].clamp(1, 64),
            lattice.resolution[2].clamp(1, 64)));
    }
    if lattice.add_modifiers {
        for target in targets {
            if let Some(object) = scene.object_mut(target) {
                object.modifiers.push("Lattice".to_string());
            }
        }
    }
    (OperatorStatus::FINISHED, Some(id))
}

/// Empty-hair curves poll: active mesh object (surface) required; a
/// capture-rest-geometry modifier changes setup but not the poll.
pub fn object_curves_empty_hair_add_poll(active: Option<&SceneObject>) -> bool {
    matches!(active, Some(o) if o.object_type == ObjectType::Mesh)
}
pub fn has_capture_rest_geometry_modifier(object: &SceneObject) -> bool {
    object.modifiers.iter().any(|m| m.contains("Capture Rest Geometry")
        || m.contains("capture_rest_geometry"))
}

/* ---------------- delete ---------------- */

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeleteContext {
    pub has_edit_object: bool,
    pub volume_lightprobe_bake_running: bool,
    pub invoked: bool,
}

/// `object_delete_exec`: refuses in edit mode and while a volume
/// light-probe bake runs; indirect/override objects are reported and
/// kept; global delete (or single-user) removes from all scenes,
/// otherwise only unlinks from this scene (user count decremented).
/// Returns (status, deleted count).
pub fn object_delete_exec(
    scene: &mut Scene, ctx: &DeleteContext, use_global: bool,
    reports: &mut ReportList,
) -> (OperatorStatus, usize) {
    if ctx.has_edit_object {
        return (OperatorStatus::CANCELLED, 0);
    }
    let selected: Vec<u64> = scene.selected_ids();
    let has_volume_probe = selected.iter()
        .filter_map(|id| scene.object(*id))
        .any(|o| o.is_volume_lightprobe);
    if has_volume_probe && ctx.volume_lightprobe_bake_running {
        reports.error("Cannot delete volume light probe while baking");
        return (OperatorStatus::CANCELLED, 0);
    }
    let mut changed = 0usize;
    let mut tagged = 0usize;
    let mut remove_ids: BTreeSet<u64> = BTreeSet::new();
    for id in &selected {
        let Some(object) = scene.object(*id) else { continue };
        if object.indirect_linked {
            reports.error(format!(
                "Cannot delete indirectly linked object '{}'", object.name));
            continue;
        }
        if !object.override_deletable {
            reports.error(format!(
                "Cannot delete object '{}' as it is used by override collections",
                object.name));
            continue;
        }
        if use_global || object.real_users <= 1 {
            remove_ids.insert(*id);
            tagged += 1;
        } else {
            changed += 1;
        }
    }
    if changed + tagged == 0 {
        return (OperatorStatus::CANCELLED, 0);
    }
    // Unlink-only objects stay but lose a user and selection.
    for object in &mut scene.objects {
        if selected.contains(&object.id) && !remove_ids.contains(&object.id)
            && !object.indirect_linked && object.override_deletable {
            object.real_users -= 1;
            object.selected = false;
        }
    }
    scene.objects.retain(|o| !remove_ids.contains(&o.id));
    if let Some(active) = scene.active_id {
        if remove_ids.contains(&active) {
            scene.active_id = scene.objects.first().map(|o| o.id);
        }
    }
    if ctx.invoked {
        reports.info(format!("Deleted {} object(s)", changed + tagged));
    }
    (OperatorStatus::FINISHED, changed + tagged)
}

/// Delete invoke: confirm dialog when `confirm` property set.
pub fn object_delete_invoke(confirm: bool) -> OperatorStatus {
    if confirm { OperatorStatus::INTERFACE } else { OperatorStatus::FINISHED }
}

/* ---------------- make instances real ---------------- */

/// `object_duplicates_make_real_exec`: for each selected instancer,
/// create real objects for its instances (member names supplied),
/// optionally parenting to the instancer and keeping hierarchy
/// (parent links among created objects by index pairs).
pub fn duplicates_make_real_exec(
    scene: &mut Scene, instances: &[(u64, Vec<String>)],
    use_base_parent: bool, use_hierarchy: bool,
    hierarchy_parents: &[(usize, usize)],
) -> (OperatorStatus, Vec<u64>) {
    let mut created = Vec::new();
    for (instancer_id, members) in instances {
        let Some(instancer) = scene.object(*instancer_id).cloned() else {
            continue;
        };
        let mut local_created = Vec::new();
        for member in members {
            let id = scene.next_id;
            scene.next_id += 1;
            let mut object = SceneObject::new(
                id, scene.unique_name(member), ObjectType::Mesh);
            object.location = instancer.location;
            object.rotation = instancer.rotation;
            object.scale = instancer.scale;
            object.selected = true;
            if use_base_parent {
                object.parent_id = Some(*instancer_id);
            }
            scene.objects.push(object);
            local_created.push(id);
            created.push(id);
        }
        if use_hierarchy {
            for &(child, parent) in hierarchy_parents {
                if let (Some(&child_id), Some(&parent_id)) =
                    (local_created.get(child), local_created.get(parent)) {
                    if let Some(object) = scene.object_mut(child_id) {
                        object.parent_id = Some(parent_id);
                    }
                }
            }
        }
    }
    (OperatorStatus::FINISHED, created)
}

/* ---------------- convert ---------------- */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConvertTarget { Curve, Mesh, PointCloud, Curves, GreasePencil }
impl ConvertTarget {
    pub fn object_type(self) -> ObjectType {
        match self {
            Self::Curve => ObjectType::Curve,
            Self::Mesh => ObjectType::Mesh,
            Self::PointCloud => ObjectType::PointCloud,
            Self::Curves => ObjectType::Curves,
            Self::GreasePencil => ObjectType::GreasePencil,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Curve => "Curve", Self::Mesh => "Mesh",
            Self::PointCloud => "Point Cloud", Self::Curves => "Curves",
            Self::GreasePencil => "Grease Pencil",
        }
    }
}
pub const CONVERT_TARGET_ITEMS: &[(ConvertTarget, &str, &str)] = &[
    (ConvertTarget::Curve, "CURVE", "Curve from Mesh or Text objects"),
    (ConvertTarget::Mesh, "MESH",
     "Mesh from Curve, Surface, Metaball, Text, or Point Cloud objects"),
    (ConvertTarget::PointCloud, "POINTCLOUD", "Point Cloud from Mesh objects"),
    (ConvertTarget::Curves, "CURVES", "Curves from evaluated curve data"),
    (ConvertTarget::GreasePencil, "GREASEPENCIL",
     "Grease Pencil from Curve or Mesh objects"),
];

/// Whether a source type has a conversion path to the target (dispatch
/// table of `object_convert_exec`).
pub fn conversion_supported(source: ObjectType, target: ConvertTarget) -> bool {
    if source == target.object_type() {
        // Same-type still goes through convert for mesh/curves (apply
        // modifiers); other same types are no-ops upstream.
        return matches!(source, ObjectType::Mesh | ObjectType::Curves);
    }
    match target {
        ConvertTarget::Mesh => matches!(source,
            ObjectType::Curve | ObjectType::Surface | ObjectType::Font
            | ObjectType::Metaball | ObjectType::PointCloud
            | ObjectType::Curves | ObjectType::GreasePencil
            | ObjectType::Empty),
        ConvertTarget::Curve => matches!(source,
            ObjectType::Mesh | ObjectType::Font | ObjectType::Surface),
        ConvertTarget::PointCloud => source == ObjectType::Mesh,
        ConvertTarget::Curves => matches!(source,
            ObjectType::Curve | ObjectType::Mesh | ObjectType::Surface),
        ConvertTarget::GreasePencil => matches!(source,
            ObjectType::Mesh | ObjectType::Curve | ObjectType::Font),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConvertProps {
    pub target: ConvertTarget,
    pub keep_original: bool,
    pub merge_customdata: bool,
    pub thickness: i32,
    pub faces: bool,
    pub offset: f32,
}
impl Default for ConvertProps {
    fn default() -> Self {
        Self { target: ConvertTarget::Mesh, keep_original: false,
               merge_customdata: true, thickness: 5, faces: true,
               offset: 0.01 }
    }
}

/// UI property visibility (`object_convert_ui`): mesh target shows
/// merge-UVs, grease-pencil target shows thickness/faces/offset.
pub fn convert_ui_props(target: ConvertTarget) -> &'static [&'static str] {
    match target {
        ConvertTarget::Mesh => &["target", "keep_original", "merge_customdata"],
        ConvertTarget::GreasePencil =>
            &["target", "keep_original", "thickness", "faces", "offset"],
        _ => &["target", "keep_original"],
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConvertResult {
    pub converted_ids: Vec<u64>,
    pub incompatible_count: usize,
    pub keep_original_forced: bool,
}

/// `object_convert_exec` planning/execution over the stand-in scene:
/// edit-mode objects cancel; non-editable originals force keep-original;
/// shared data converts once; incompatible objects are counted and
/// reported (all vs some wording).
pub fn object_convert_exec(
    scene: &mut Scene, props: &ConvertProps, reports: &mut ReportList,
) -> (OperatorStatus, ConvertResult) {
    let selected: Vec<SceneObject> = scene.objects.iter()
        .filter(|o| o.selected && o.editable).cloned().collect();
    if selected.is_empty() {
        reports.info("No editable objects to convert");
        return (OperatorStatus::CANCELLED, ConvertResult::default());
    }
    if selected.iter().any(|o| o.in_edit_mode) {
        reports.error("Cannot convert object in edit mode");
        return (OperatorStatus::CANCELLED, ConvertResult::default());
    }
    let mut result = ConvertResult::default();
    let mut keep_original = props.keep_original;
    if selected.iter().any(|o| !o.editable || o.data_is_libdata) && !keep_original {
        keep_original = true;
        result.keep_original_forced = true;
        reports.warning("Keeping original objects: linked data cannot be replaced");
    }
    let mut converted_data: BTreeSet<u64> = BTreeSet::new();
    let mut remove_ids: BTreeSet<u64> = BTreeSet::new();
    for source in &selected {
        if !conversion_supported(source.object_type, props.target) {
            result.incompatible_count += 1;
            continue;
        }
        if !converted_data.insert(source.data_id)
            && source.object_type == props.target.object_type() {
            continue; // shared data already converted
        }
        let id = scene.next_id;
        scene.next_id += 1;
        let data_id = scene.next_data_id;
        scene.next_data_id += 1;
        let mut object = SceneObject::new(
            id, scene.unique_name(&source.name), props.target.object_type());
        object.location = source.location;
        object.rotation = source.rotation;
        object.scale = source.scale;
        object.parent_id = source.parent_id;
        object.local_view_bits = source.local_view_bits;
        object.selected = true;
        object.data_id = data_id;
        object.bounds_half_extents = source.bounds_half_extents;
        scene.objects.push(object);
        result.converted_ids.push(id);
        if !keep_original {
            remove_ids.insert(source.id);
        }
    }
    if result.incompatible_count > 0 {
        if result.incompatible_count == selected.len() {
            reports.warning(format!(
                "No selected objects could be converted to {}",
                props.target.label()));
        } else {
            reports.warning(format!(
                "{} selected object(s) could not be converted to {}",
                result.incompatible_count, props.target.label()));
        }
    }
    scene.objects.retain(|o| !remove_ids.contains(&o.id));
    if let Some(&first) = result.converted_ids.first() {
        scene.active_id = Some(first);
    }
    (OperatorStatus::FINISHED, result)
}

/* ---------------- duplicate / add named / transform to mouse ---------------- */

/// Duplicate flags derived from `linked` + user dupflag preference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DuplicateOptions {
    pub linked: bool,
    pub duplicate_data: bool,
    pub duplicate_materials: bool,
    pub duplicate_animation: bool,
}
pub fn duplicate_options(linked: bool, user_dupflag: u32) -> DuplicateOptions {
    // USER_DUP_* bits: 1 data/mesh, 2 materials, 4 animation (subset).
    if linked {
        DuplicateOptions { linked, duplicate_data: false,
                           duplicate_materials: false,
                           duplicate_animation: false }
    } else {
        DuplicateOptions {
            linked,
            duplicate_data: user_dupflag & 1 != 0,
            duplicate_materials: user_dupflag & 2 != 0,
            duplicate_animation: user_dupflag & 4 != 0,
        }
    }
}

/// Duplicate one object (internal): copies transform/selection/local
/// view; data shared when linked or dupflag says so; parent remapped
/// through `parent_map` when the parent was also duplicated.
pub fn duplicate_object(
    scene: &mut Scene, source_id: u64, options: &DuplicateOptions,
    parent_map: &std::collections::BTreeMap<u64, u64>,
) -> Option<u64> {
    let source = scene.object(source_id)?.clone();
    let id = scene.next_id;
    scene.next_id += 1;
    let mut object = source.clone();
    object.id = id;
    object.name = scene.unique_name(&source.name);
    if options.duplicate_data {
        object.data_id = scene.next_data_id;
        scene.next_data_id += 1;
    }
    if let Some(parent) = source.parent_id {
        if let Some(&new_parent) = parent_map.get(&parent) {
            object.parent_id = Some(new_parent);
        }
    }
    scene.objects.push(object);
    Some(id)
}

/// `duplicate_exec`: duplicates selected, deselects originals, selects
/// copies, active follows the duplicated active object.
pub fn duplicate_exec(
    scene: &mut Scene, linked: bool, user_dupflag: u32,
) -> (OperatorStatus, Vec<u64>) {
    let options = duplicate_options(linked, user_dupflag);
    let selected = scene.selected_ids();
    if selected.is_empty() {
        return (OperatorStatus::CANCELLED, Vec::new());
    }
    let mut parent_map = std::collections::BTreeMap::new();
    let mut created = Vec::new();
    for id in &selected {
        if let Some(new_id) = duplicate_object(scene, *id, &options, &parent_map) {
            parent_map.insert(*id, new_id);
            created.push(new_id);
        }
    }
    // Second pass parent remap (parents duplicated after children).
    for (&old, &new) in &parent_map {
        let parent = scene.object(old).and_then(|o| o.parent_id);
        if let Some(parent) = parent {
            if let Some(&new_parent) = parent_map.get(&parent) {
                if let Some(object) = scene.object_mut(new) {
                    object.parent_id = Some(new_parent);
                }
            }
        }
    }
    for object in &mut scene.objects {
        object.selected = created.contains(&object.id);
    }
    if let Some(active) = scene.active_id {
        if let Some(&new_active) = parent_map.get(&active) {
            scene.active_id = Some(new_active);
        }
    }
    if created.is_empty() {
        (OperatorStatus::CANCELLED, created)
    } else {
        (OperatorStatus::FINISHED, created)
    }
}

/// `object_add_named_exec`: duplicate the named object (optionally at a
/// drop location / matrix), deselect others, make it active.
pub fn object_add_named_exec(
    scene: &mut Scene, name: &str, linked: bool, user_dupflag: u32,
    location: Option<[f32; 3]>, reports: &mut ReportList,
) -> (OperatorStatus, Option<u64>) {
    let Some(source_id) = scene.objects.iter()
        .find(|o| o.name == name).map(|o| o.id) else {
        reports.error("Object not found");
        return (OperatorStatus::CANCELLED, None);
    };
    let options = duplicate_options(linked, user_dupflag);
    let Some(new_id) = duplicate_object(
        scene, source_id, &options, &std::collections::BTreeMap::new())
    else {
        reports.error("Object could not be duplicated");
        return (OperatorStatus::CANCELLED, None);
    };
    for object in &mut scene.objects {
        object.selected = object.id == new_id;
    }
    if let Some(loc) = location {
        if let Some(object) = scene.object_mut(new_id) {
            object.location = loc;
        }
    }
    scene.active_id = Some(new_id);
    (OperatorStatus::FINISHED, Some(new_id))
}

/// `object_transform_to_mouse_exec`: move selected (or named/session-uid
/// object) to the mouse location; matrix property overrides when set.
pub fn object_transform_to_mouse_exec(
    scene: &mut Scene, name: &str, session_uid: Option<u64>,
    mouse_location: [f32; 3], matrix_location: Option<[f32; 3]>,
    reports: &mut ReportList,
) -> OperatorStatus {
    let target_location = matrix_location.unwrap_or(mouse_location);
    let ids: Vec<u64> = if !name.is_empty() || session_uid.is_some() {
        scene.objects.iter()
            .filter(|o| (!name.is_empty() && o.name == name)
                || session_uid == Some(o.id))
            .map(|o| o.id).collect()
    } else {
        scene.selected_ids()
    };
    if ids.is_empty() {
        reports.error("No object to place");
        return OperatorStatus::CANCELLED;
    }
    for id in ids {
        if let Some(object) = scene.object_mut(id) {
            object.location = target_location;
        }
    }
    OperatorStatus::FINISHED
}

/* ---------------- join / shape keys ---------------- */

pub fn object_join_poll(active: Option<&SceneObject>) -> bool {
    match active {
        Some(o) => o.has_data && o.editable && !o.data_is_libdata
            && o.object_type.can_join(),
        None => false,
    }
}

/// Join dispatch name per active type.
pub fn join_dispatch(object_type: ObjectType) -> Option<&'static str> {
    match object_type {
        ObjectType::Mesh => Some("mesh::join_objects_exec"),
        ObjectType::Curve | ObjectType::Surface =>
            Some("ED_curve_join_objects_exec"),
        ObjectType::Armature => Some("ED_armature_join_objects_exec"),
        ObjectType::PointCloud => Some("pointcloud::join_objects_exec"),
        ObjectType::Curves => Some("curves::join_objects_exec"),
        ObjectType::GreasePencil =>
            Some("ED_grease_pencil_join_objects_exec"),
        _ => None,
    }
}

/// `object_join_exec`: edit-mode/libdata/override guards, dispatch to
/// type join (stand-in: same-type selected objects are merged away),
/// zero-scale warning after success.
pub fn object_join_exec(
    scene: &mut Scene, reports: &mut ReportList,
) -> OperatorStatus {
    let Some(active) = scene.active().cloned() else {
        return OperatorStatus::CANCELLED;
    };
    if active.in_edit_mode {
        reports.error("This data does not support joining in edit mode");
        return OperatorStatus::CANCELLED;
    }
    if active.data_is_libdata {
        reports.error("Cannot edit external library data");
        return OperatorStatus::CANCELLED;
    }
    if !active.override_deletable {
        reports.warning(format!(
            "Cannot edit object '{}' as it is used by override collections",
            active.name));
        return OperatorStatus::CANCELLED;
    }
    if join_dispatch(active.object_type).is_none() {
        return OperatorStatus::CANCELLED;
    }
    let merged: Vec<u64> = scene.objects.iter()
        .filter(|o| o.selected && o.id != active.id
            && o.object_type == active.object_type)
        .map(|o| o.id).collect();
    if merged.is_empty() {
        return OperatorStatus::CANCELLED;
    }
    scene.objects.retain(|o| !merged.contains(&o.id));
    if active.has_zero_scaled_axis() {
        reports.warning(
            "Active object final transform has one or more zero scaled axes");
    }
    OperatorStatus::FINISHED
}

/// `active_shape_key_editable_poll` with poll message.
pub fn active_shape_key_editable_poll(active: Option<&SceneObject>)
    -> (bool, Option<&'static str>) {
    let Some(object) = active else { return (false, None) };
    if object.object_type != ObjectType::Mesh {
        return (false, None);
    }
    if object.in_edit_mode {
        return (false, Some("This operation is not supported in edit mode"));
    }
    if object.data_is_libdata {
        return (false, Some("Cannot edit external library data"));
    }
    if !object.override_deletable {
        return (false,
                Some("Cannot edit object used by override collections"));
    }
    (true, None)
}

/// `object_update_shapes_poll`: additionally needs shape keys.
pub fn object_update_shapes_poll(active: Option<&SceneObject>) -> bool {
    active_shape_key_editable_poll(active).0
        && active.map(|o| !o.shape_keys.is_empty()).unwrap_or(false)
}

/// Join-as-shapes / update-shapes exec: selected mesh objects become (or
/// update) shape keys on the active object by name; mirror flag noted.
pub fn join_shapes_exec(
    scene: &mut Scene, create_new: bool, use_mirror: bool,
    reports: &mut ReportList,
) -> OperatorStatus {
    let Some(active) = scene.active().cloned() else {
        return OperatorStatus::CANCELLED;
    };
    let sources: Vec<String> = scene.objects.iter()
        .filter(|o| o.selected && o.id != active.id
            && o.object_type == ObjectType::Mesh)
        .map(|o| o.name.clone()).collect();
    if sources.is_empty() {
        reports.error("No selected mesh objects to join as shapes");
        return OperatorStatus::CANCELLED;
    }
    let mut changed = 0usize;
    if let Some(object) = scene.object_mut(active.id) {
        for name in &sources {
            if object.shape_keys.contains(name) {
                changed += 1; // update existing
            } else if create_new {
                object.shape_keys.push(name.clone());
                changed += 1;
            }
        }
        if use_mirror {
            object.modifiers.push("ShapeKeyMirror".to_string());
        }
    }
    if changed == 0 {
        OperatorStatus::CANCELLED
    } else {
        OperatorStatus::FINISHED
    }
}

/* ---------------- operator / property tables ---------------- */

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub default: &'static str,
    pub range: Option<(f64, f64)>,
    pub soft_range: Option<(f64, f64)>,
    pub enum_items: Option<&'static str>,
    pub hidden: bool,
    pub skip_save: bool,
}
const fn prop(name: &'static str, kind: &'static str, label: &'static str,
              description: &'static str, default: &'static str) -> PropDef {
    PropDef { name, kind, label, description, default, range: None,
              soft_range: None, enum_items: None, hidden: false,
              skip_save: false }
}
const fn enum_prop(name: &'static str, label: &'static str,
                   items: &'static str, default: &'static str) -> PropDef {
    PropDef { enum_items: Some(items),
              ..prop(name, "enum", label, "", default) }
}

pub const RADIUS_PROP: PropDef = PropDef {
    range: Some((0.0, OBJECT_ADD_SIZE_MAXF as f64)),
    soft_range: Some((0.001, 100.0)),
    ..prop("radius", "float_distance", "Radius", "", "1")
};
pub const RADIUS2_PROP: PropDef = PropDef { default: "2", ..RADIUS_PROP };
pub const SIZE_PROP: PropDef = PropDef {
    range: Some((0.0, OBJECT_ADD_SIZE_MAXF as f64)),
    soft_range: Some((0.001, 100.0)),
    ..prop("size", "float_distance", "Size", "", "1")
};
pub const ENTER_EDITMODE_PROP: PropDef = PropDef {
    hidden: true, skip_save: true,
    ..prop("enter_editmode", "bool", "Enter Edit Mode",
           "Enter edit mode when adding this object", "false")
};
pub const ALIGN_PROP: PropDef = PropDef {
    enum_items: Some("align_options"),
    ..prop("align", "enum", "Align", "The alignment of the new object", "WORLD")
};
pub const LOCATION_PROP: PropDef = PropDef {
    range: Some((-(OBJECT_ADD_SIZE_MAXF as f64), OBJECT_ADD_SIZE_MAXF as f64)),
    soft_range: Some((-1000.0, 1000.0)), skip_save: true,
    ..prop("location", "float_array3", "Location",
           "Location for the newly added object", "0,0,0")
};
pub const ROTATION_PROP: PropDef = PropDef {
    range: Some((-(OBJECT_ADD_SIZE_MAXF as f64), OBJECT_ADD_SIZE_MAXF as f64)),
    soft_range: Some((-6.2831855, 6.2831855)), skip_save: true,
    ..prop("rotation", "float_array3_euler", "Rotation",
           "Rotation for the newly added object", "0,0,0")
};
pub const SCALE_PROP: PropDef = PropDef {
    range: Some((-(OBJECT_ADD_SIZE_MAXF as f64), OBJECT_ADD_SIZE_MAXF as f64)),
    soft_range: Some((-1000.0, 1000.0)), hidden: true, skip_save: true,
    ..prop("scale", "float_array3", "Scale",
           "Scale for the newly added object", "1,1,1")
};
pub const CALC_UVS_PROP: PropDef =
    prop("calc_uvs", "bool", "Generate UVs", "Generate a default UV map", "true");
pub const DROP_X_PROP: PropDef = PropDef {
    range: Some((i32::MIN as f64, i32::MAX as f64)),
    hidden: true, skip_save: true,
    ..prop("drop_x", "int", "Drop X",
           "X-coordinate (screen space) to place the new object under", "0")
};
pub const DROP_Y_PROP: PropDef = PropDef {
    range: Some((i32::MIN as f64, i32::MAX as f64)),
    hidden: true, skip_save: true,
    ..prop("drop_y", "int", "Drop Y",
           "Y-coordinate (screen space) to place the new object under", "0")
};

/// Generic props with edit-mode toggle.
pub const GENERIC_PROPS_EDIT: &[PropDef] = &[
    ENTER_EDITMODE_PROP, ALIGN_PROP, LOCATION_PROP, ROTATION_PROP, SCALE_PROP,
];
/// Generic props without edit-mode toggle.
pub const GENERIC_PROPS: &[PropDef] = &[
    ALIGN_PROP, LOCATION_PROP, ROTATION_PROP, SCALE_PROP,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub description: &'static str,
    pub idname: &'static str,
    pub exec: &'static str,
    pub invoke: Option<&'static str>,
    pub poll: &'static str,
    pub flags: u32,
    /// Operator-specific props (generic add props appended per `generic`).
    pub props: &'static [PropDef],
    pub generic: GenericKind,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenericKind { None, WithEditMode, WithoutEditMode }
pub const OPTYPE_REGISTER: u32 = 1;
pub const OPTYPE_UNDO: u32 = 2;
pub const OPTYPE_INTERNAL: u32 = 4;
const REG_UNDO: u32 = OPTYPE_REGISTER | OPTYPE_UNDO;

const fn op(name: &'static str, description: &'static str,
            idname: &'static str, exec: &'static str,
            invoke: Option<&'static str>, poll: &'static str, flags: u32,
            props: &'static [PropDef], generic: GenericKind) -> OperatorDef {
    OperatorDef { name, description, idname, exec, invoke, poll, flags,
                  props, generic }
}

pub const OPERATOR_DEFS: &[OperatorDef] = &[
    op("Add Object", "Add an object to the scene", "OBJECT_OT_add",
       "object_add_exec", None, "ED_operator_objectmode", REG_UNDO,
       &[RADIUS_PROP, enum_prop("type", "Type", "rna_enum_object_type_items", "MESH")],
       GenericKind::WithEditMode),
    op("Add Lattice Deformer", "Add a lattice and use it to deform selected objects",
       "OBJECT_OT_lattice_add_to_selected", "lattice_add_to_selected_exec",
       None, "ED_operator_objectmode", REG_UNDO,
       &[prop("fit_to_selected", "bool", "Fit to Selected", "", "true"),
         RADIUS_PROP,
         PropDef { range: Some((0.0, f32::MAX as f64)),
                   soft_range: Some((0.0, 10.0)),
                   ..prop("margin", "float", "Margin", "", "0") },
         prop("add_modifiers", "bool", "Add Modifiers", "", "true"),
         PropDef { range: Some((1.0, 64.0)),
                   ..prop("resolution_u", "int", "Resolution U", "", "2") },
         PropDef { range: Some((1.0, 64.0)),
                   ..prop("resolution_v", "int", "Resolution V", "", "2") },
         PropDef { range: Some((1.0, 64.0)),
                   ..prop("resolution_w", "int", "Resolution W", "", "2") }],
       GenericKind::WithEditMode),
    op("Add Light Probe", "Add a light probe object", "OBJECT_OT_lightprobe_add",
       "lightprobe_add_exec", None, "ED_operator_objectmode", REG_UNDO,
       &[enum_prop("type", "Type", "lightprobe_type_items", "SPHERE"), RADIUS_PROP],
       GenericKind::WithEditMode),
    op("Add Effector", "Add an empty object with a physics effector to the scene",
       "OBJECT_OT_effector_add", "effector_add_exec", None,
       "ED_operator_objectmode", REG_UNDO,
       &[enum_prop("type", "Type", "field_type_items", "FORCE"), RADIUS_PROP],
       GenericKind::WithEditMode),
    op("Add Camera", "Add a camera object to the scene", "OBJECT_OT_camera_add",
       "object_camera_add_exec", None, "ED_operator_objectmode", REG_UNDO,
       &[], GenericKind::WithEditMode),
    op("Add Metaball", "Add a metaball object to the scene",
       "OBJECT_OT_metaball_add", "object_metaball_add_exec",
       Some("WM_menu_invoke"), "ED_operator_scene_editable", REG_UNDO,
       &[enum_prop("type", "Primitive", "rna_enum_metaelem_type_items", "BALL"),
         RADIUS2_PROP],
       GenericKind::WithEditMode),
    op("Add Text", "Add a text object to the scene", "OBJECT_OT_text_add",
       "object_add_text_exec", None, "ED_operator_objectmode", REG_UNDO,
       &[SIZE_PROP], GenericKind::WithEditMode),
    op("Add Armature", "Add an armature object to the scene",
       "OBJECT_OT_armature_add", "object_armature_add_exec", None,
       "ED_operator_objectmode", REG_UNDO, &[RADIUS_PROP],
       GenericKind::WithEditMode),
    op("Add Empty", "Add an empty object to the scene", "OBJECT_OT_empty_add",
       "object_empty_add_exec", Some("WM_menu_invoke"),
       "ED_operator_objectmode", REG_UNDO,
       &[enum_prop("type", "Type", "rna_enum_object_empty_drawtype_items", "PLAIN_AXES"),
         RADIUS_PROP],
       GenericKind::WithoutEditMode),
    op("Add Empty Image/Drop Image to Empty",
       "Add an empty image type to scene with data",
       "OBJECT_OT_empty_image_add", "object_image_add_exec",
       Some("object_image_add_invoke"), "object_image_add_poll", REG_UNDO,
       &[prop("background", "bool", "Background", "", "false"),
         prop("filepath", "string_filepath", "File Path", "", ""),
         prop("relative_path", "bool", "Relative Path", "", "true")],
       GenericKind::WithoutEditMode),
    op("Add Grease Pencil", "Add a Grease Pencil object to the scene",
       "OBJECT_OT_grease_pencil_add", "object_grease_pencil_add_exec",
       Some("object_grease_pencil_add_invoke"), "ED_operator_objectmode",
       REG_UNDO,
       &[enum_prop("type", "Type", "rna_enum_object_gpencil_type_items", "EMPTY"),
         prop("use_in_front", "bool", "In Front", "", "true"),
         PropDef { range: Some((0.0, f32::MAX as f64)),
                   soft_range: Some((0.0, 0.5)),
                   ..prop("stroke_depth_offset", "float_distance",
                          "Stroke Depth Offset", "", "0.05") },
         prop("use_lights", "bool", "Use Lights", "", "true"),
         enum_prop("stroke_depth_order", "Stroke Depth Order",
                   "rna_enum_gpencil_add_stroke_depth_order_items", "3D"),
         RADIUS_PROP],
       GenericKind::WithoutEditMode),
    op("Add Light", "Add a light object to the scene", "OBJECT_OT_light_add",
       "object_light_add_exec", Some("WM_menu_invoke"),
       "ED_operator_objectmode", REG_UNDO,
       &[enum_prop("type", "Type", "rna_enum_light_type_items", "POINT"),
         RADIUS_PROP],
       GenericKind::WithoutEditMode),
    op("Add Collection Instance", "Add a collection instance",
       "OBJECT_OT_collection_instance_add", "collection_instance_add_exec",
       Some("object_instance_add_invoke"), "ED_operator_objectmode", REG_UNDO,
       &[prop("name", "string", "Name", "", "Collection"),
         enum_prop("collection", "Collection", "rna_enum_dummy_NULL_items", ""),
         DROP_X_PROP, DROP_Y_PROP],
       GenericKind::WithoutEditMode),
    op("Add Collection", "Add the dragged collection to the scene",
       "OBJECT_OT_collection_external_asset_drop", "collection_drop_exec",
       Some("object_instance_add_invoke"), "ED_operator_objectmode",
       REG_UNDO | OPTYPE_INTERNAL,
       &[prop("use_instance", "bool", "Instance", "", "true"),
         enum_prop("collection", "Collection", "rna_enum_dummy_NULL_items", ""),
         DROP_X_PROP, DROP_Y_PROP],
       GenericKind::WithoutEditMode),
    op("Add Object Data Instance", "Add an object data instance",
       "OBJECT_OT_data_instance_add", "object_data_instance_add_exec",
       Some("object_add_drop_xy_generic_invoke"), "ED_operator_objectmode",
       REG_UNDO,
       &[enum_prop("type", "Type", "rna_enum_id_type_items", ""),
         DROP_X_PROP, DROP_Y_PROP],
       GenericKind::WithoutEditMode),
    op("Add Speaker", "Add a speaker object to the scene",
       "OBJECT_OT_speaker_add", "object_speaker_add_exec", None,
       "ED_operator_objectmode", REG_UNDO, &[], GenericKind::WithEditMode),
    op("Add Random Curves", "Add a curves object with random curves to the scene",
       "OBJECT_OT_curves_random_add", "object_curves_random_add_exec", None,
       "ED_operator_objectmode", REG_UNDO, &[], GenericKind::WithoutEditMode),
    op("Add Empty Curves",
       "Add an empty curve object to the scene with the selected mesh as surface",
       "OBJECT_OT_curves_empty_hair_add", "object_curves_empty_hair_add_exec",
       None, "object_curves_empty_hair_add_poll", REG_UNDO, &[],
       GenericKind::WithoutEditMode),
    op("Add Point Cloud", "Add a point cloud object to the scene",
       "OBJECT_OT_pointcloud_random_add", "object_pointcloud_add_exec", None,
       "ED_operator_objectmode", REG_UNDO, &[], GenericKind::WithoutEditMode),
    op("Delete", "Delete selected objects", "OBJECT_OT_delete",
       "object_delete_exec", Some("object_delete_invoke"),
       "ED_operator_objectmode", REG_UNDO,
       &[prop("use_global", "bool", "Delete Globally",
              "Remove object from all scenes", "false"),
         prop("confirm", "bool", "Confirm", "", "true")],
       GenericKind::None),
    op("Make Instances Real",
       "Make instanced objects attached to this object real",
       "OBJECT_OT_duplicates_make_real", "object_duplicates_make_real_exec",
       None, "ED_operator_objectmode", REG_UNDO,
       &[prop("use_base_parent", "bool", "Parent",
              "Parent newly created objects to the original instancer", "false"),
         prop("use_hierarchy", "bool", "Keep Hierarchy",
              "Maintain parent child relationships", "false")],
       GenericKind::None),
    op("Convert To", "Convert selected objects to another type",
       "OBJECT_OT_convert", "object_convert_exec", Some("WM_menu_invoke"),
       "object_convert_poll", REG_UNDO,
       &[enum_prop("target", "Target", "convert_target_items", "MESH"),
         prop("keep_original", "bool", "Keep Original",
              "Keep original objects instead of replacing them", "false"),
         prop("merge_customdata", "bool", "Merge UVs", "", "true"),
         PropDef { range: Some((1.0, 100.0)),
                   ..prop("thickness", "int", "Thickness", "", "5") },
         prop("faces", "bool", "Export Faces",
              "Export faces as filled strokes", "true"),
         PropDef { range: Some((0.0, OBJECT_ADD_SIZE_MAXF as f64)),
                   soft_range: Some((0.0, 100.0)),
                   ..prop("offset", "float_distance", "Stroke Offset", "", "0.01") }],
       GenericKind::None),
    op("Duplicate Objects", "Duplicate selected objects",
       "OBJECT_OT_duplicate", "duplicate_exec", None,
       "ED_operator_objectmode", REG_UNDO,
       &[prop("linked", "bool", "Linked",
              "Duplicate object but not object data, linking to the original data",
              "false"),
         enum_prop("mode", "Mode", "rna_enum_transform_mode_type_items",
                   "TRANSLATION")],
       GenericKind::None),
    op("Add Object", "Add named object", "OBJECT_OT_add_named",
       "object_add_named_exec", Some("object_add_drop_xy_generic_invoke"),
       "ED_operator_objectmode_poll_msg", REG_UNDO,
       &[prop("name", "string", "Name", "", ""),
         prop("linked", "bool", "Linked", "", "false"),
         prop("matrix", "float_array4x4", "Matrix", "", ""),
         DROP_X_PROP, DROP_Y_PROP],
       GenericKind::None),
    op("Place Object Under Mouse",
       "Snap selected item(s) to the mouse location",
       "OBJECT_OT_transform_to_mouse", "object_transform_to_mouse_exec",
       Some("object_add_drop_xy_generic_invoke"),
       "ED_operator_objectmode_poll_msg", REG_UNDO,
       &[prop("name", "string", "Name", "", ""),
         PropDef { range: Some((i32::MIN as f64, i32::MAX as f64)),
                   ..prop("session_uid", "int", "Session UID", "", "0") },
         prop("matrix", "float_array4x4", "Matrix", "", ""),
         DROP_X_PROP, DROP_Y_PROP],
       GenericKind::None),
    op("Join", "Join selected objects into active object", "OBJECT_OT_join",
       "object_join_exec", None, "object_join_poll", REG_UNDO, &[],
       GenericKind::None),
    op("Join as Shapes",
       "Add the vertex positions of selected objects as shape keys or update existing shape keys with matching names",
       "OBJECT_OT_join_shapes", "join_shapes_exec", None,
       "active_shape_key_editable_poll", REG_UNDO,
       &[PropDef { skip_save: true,
                   ..prop("use_mirror", "bool", "Mirror",
                          "Mirror the new shape key values", "false") }],
       GenericKind::None),
    op("Update from Objects",
       "Update existing shape keys with the vertex positions of selected objects with matching names",
       "OBJECT_OT_update_shapes", "update_all_shape_keys_exec", None,
       "object_update_shapes_poll", REG_UNDO,
       &[PropDef { skip_save: true,
                   ..prop("use_mirror", "bool", "Mirror",
                          "Mirror the new shape key values", "false") }],
       GenericKind::None),
];

/// All properties of an operator, generic add props included.
pub fn operator_all_props(def: &OperatorDef) -> Vec<PropDef> {
    let mut props = def.props.to_vec();
    match def.generic {
        GenericKind::WithEditMode => props.extend_from_slice(GENERIC_PROPS_EDIT),
        GenericKind::WithoutEditMode => props.extend_from_slice(GENERIC_PROPS),
        GenericKind::None => {}
    }
    props
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ctx() -> AddContext {
        AddContext { view_quat: None, local_view_bits: 0,
                     prefs: UserPrefs::default() }
    }
    #[test]
    fn generic_opts_defaults_from_cursor_and_prefs() {
        let mut scene = Scene::default();
        scene.cursor_location = [1.0, 2.0, 3.0];
        let mut props = GenericAddProps::default();
        let opts = add_generic_get_opts(&scene, &ctx(), &mut props, 'Z', true);
        assert_eq!(opts.location, [1.0, 2.0, 3.0]);
        assert_eq!(opts.rotation, [0.0; 3]);
        assert_eq!(opts.scale, [1.0; 3]);
        assert!(!opts.enter_editmode);
        // Preference-driven view alignment.
        let mut c = ctx();
        c.prefs.add_view_aligned = true;
        c.prefs.add_editmode = true;
        let mut props = GenericAddProps::default();
        let opts = add_generic_get_opts(&scene, &c, &mut props, 'Z', true);
        assert_eq!(opts.align, Align::View);
        assert!(opts.is_view_aligned);
        assert!(opts.enter_editmode);
        // Explicit rotation wins over alignment.
        let mut props = GenericAddProps {
            rotation: Some([0.1, 0.0, 0.0]), align: Some(Align::View),
            ..Default::default() };
        let opts = add_generic_get_opts(&scene, &c, &mut props, 'Z', true);
        assert_eq!(opts.rotation, [0.1, 0.0, 0.0]);
        assert!(!opts.is_view_aligned);
    }
    #[test]
    fn rotation_from_quat_axes() {
        let identity = [1.0, 0.0, 0.0, 0.0];
        assert_eq!(rotation_from_quat(identity, 'Z'), [0.0; 3]);
        let y = rotation_from_quat(identity, 'Y');
        assert!((y[0] + std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert_eq!(rotation_from_view(None, 'Z'), [0.0; 3]);
    }
    #[test]
    fn add_type_activates_and_lattice_radius_scales_object() {
        let mut scene = Scene::default();
        let mut props = GenericAddProps::default();
        let (status, id) = object_add_exec(
            &mut scene, &ctx(), &mut props, ObjectType::Lattice, 2.5);
        assert_eq!(status, OperatorStatus::FINISHED);
        assert_eq!(scene.active_id, Some(id));
        assert_eq!(scene.object(id).unwrap().scale, [2.5; 3]);
        let mut props = GenericAddProps::default();
        let (_, mesh_id) = object_add_exec(
            &mut scene, &ctx(), &mut props, ObjectType::Mesh, 3.0);
        assert_eq!(scene.object(mesh_id).unwrap().bounds_half_extents, [3.0; 3]);
        assert!(!scene.object(id).unwrap().selected);
    }
    #[test]
    fn drop_xy_round_trip() {
        let mut drop = DropXy::default();
        assert_eq!(drop.get([10, 20]), ([0, 0], false));
        drop.generic_invoke([110, 220]);
        assert_eq!(drop.get([10, 20]), ([100, 200], true));
        drop.generic_invoke([1, 1]); // already set: unchanged
        assert_eq!(drop.drop_x, Some(110));
    }
    #[test]
    fn delete_global_vs_unlink_and_guards() {
        let mut scene = Scene::default();
        let a = add_type(&mut scene, ObjectType::Mesh, None, None, None, false, 0);
        let b = add_type(&mut scene, ObjectType::Mesh, None, None, None, false, 0);
        scene.object_mut(b).unwrap().real_users = 2;
        for o in &mut scene.objects { o.selected = true; }
        let mut reports = ReportList::default();
        let (status, count) = object_delete_exec(
            &mut scene, &DeleteContext::default(), false, &mut reports);
        assert_eq!(status, OperatorStatus::FINISHED);
        assert_eq!(count, 2);
        assert!(scene.object(a).is_none()); // single user removed
        assert_eq!(scene.object(b).unwrap().real_users, 1); // unlinked only
        // Edit-mode guard.
        let (status, _) = object_delete_exec(
            &mut scene,
            &DeleteContext { has_edit_object: true, ..Default::default() },
            true, &mut reports);
        assert_eq!(status, OperatorStatus::CANCELLED);
    }
    #[test]
    fn duplicate_linked_shares_data_and_remaps_parent() {
        let mut scene = Scene::default();
        let parent = add_type(&mut scene, ObjectType::Empty, Some("Parent"),
                              None, None, false, 0);
        let child = add_type(&mut scene, ObjectType::Mesh, Some("Child"),
                             None, None, false, 0);
        scene.object_mut(child).unwrap().parent_id = Some(parent);
        for o in &mut scene.objects { o.selected = true; }
        scene.active_id = Some(child);
        let child_data = scene.object(child).unwrap().data_id;
        let (status, created) = duplicate_exec(&mut scene, true, 0);
        assert_eq!(status, OperatorStatus::FINISHED);
        assert_eq!(created.len(), 2);
        let new_child = scene.active().unwrap();
        assert_eq!(new_child.data_id, child_data); // linked
        assert!(created.contains(&new_child.parent_id.unwrap()));
        assert_ne!(new_child.parent_id.unwrap(), parent);
    }
    #[test]
    fn convert_counts_incompatible() {
        let mut scene = Scene::default();
        add_type(&mut scene, ObjectType::Font, None, None, None, false, 0);
        add_type(&mut scene, ObjectType::Camera, None, None, None, false, 0);
        for o in &mut scene.objects { o.selected = true; }
        let mut reports = ReportList::default();
        let (status, result) = object_convert_exec(
            &mut scene, &ConvertProps::default(), &mut reports);
        assert_eq!(status, OperatorStatus::FINISHED);
        assert_eq!(result.converted_ids.len(), 1);
        assert_eq!(result.incompatible_count, 1);
        assert!(conversion_supported(ObjectType::Mesh, ConvertTarget::GreasePencil));
        assert!(!conversion_supported(ObjectType::Camera, ConvertTarget::Mesh));
    }
    #[test]
    fn join_and_shape_keys() {
        let mut scene = Scene::default();
        let a = add_type(&mut scene, ObjectType::Mesh, Some("A"),
                         None, None, false, 0);
        let b = add_type(&mut scene, ObjectType::Mesh, Some("B"),
                         None, None, false, 0);
        scene.active_id = Some(a);
        for o in &mut scene.objects { o.selected = true; }
        assert!(object_join_poll(scene.active()));
        let mut reports = ReportList::default();
        assert_eq!(join_shapes_exec(&mut scene, true, false, &mut reports),
                   OperatorStatus::FINISHED);
        assert_eq!(scene.object(a).unwrap().shape_keys, vec!["B".to_string()]);
        assert!(object_update_shapes_poll(scene.object(a)));
        assert_eq!(object_join_exec(&mut scene, &mut reports),
                   OperatorStatus::FINISHED);
        assert!(scene.object(b).is_none());
    }
    #[test]
    fn lattice_fit_bounds() {
        let mut scene = Scene::default();
        let a = add_type(&mut scene, ObjectType::Mesh, None,
                         Some([2.0, 0.0, 0.0]), None, false, 0);
        scene.object_mut(a).unwrap().selected = true;
        let mut props = GenericAddProps::default();
        let lattice = LatticeAddProps { margin: 0.5, ..Default::default() };
        let (status, id) = lattice_add_to_selected_exec(
            &mut scene, &ctx(), &mut props, &lattice);
        assert_eq!(status, OperatorStatus::FINISHED);
        let object = scene.object(id.unwrap()).unwrap();
        assert_eq!(object.location, [2.0, 0.0, 0.0]);
        assert_eq!(object.scale, [1.5, 1.5, 1.5]);
        assert!(scene.object(a).unwrap().modifiers.contains(&"Lattice".to_string()));
    }
    #[test]
    fn operator_table_complete() {
        assert_eq!(OPERATOR_DEFS.len(), 28);
        let ids: BTreeSet<&str> =
            OPERATOR_DEFS.iter().map(|d| d.idname).collect();
        assert_eq!(ids.len(), 28);
        assert!(ids.contains("OBJECT_OT_add"));
        assert!(ids.contains("OBJECT_OT_update_shapes"));
        let add = &OPERATOR_DEFS[0];
        assert_eq!(operator_all_props(add).len(), 2 + 5);
        let external = OPERATOR_DEFS.iter()
            .find(|d| d.idname == "OBJECT_OT_collection_external_asset_drop")
            .unwrap();
        assert_eq!(external.flags, REG_UNDO | OPTYPE_INTERNAL);
    }
}
