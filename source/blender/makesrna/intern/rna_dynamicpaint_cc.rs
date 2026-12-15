//! RNA surface for dynamic paint: canvas surfaces, canvas settings and
//! brush settings, with the update callbacks that reset surfaces, keep
//! names unique, coerce incompatible format/type pairs and tag the
//! owner for geometry re-evaluation.
//!
//! Numeric/string/pointer properties live in typed maps keyed by RNA
//! identifier and are range-checked against the property definitions
//! below; flag-backed booleans toggle the real DNA flag bits. The paint
//! simulation, point cache and image-sequence output are the named
//! omissions.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_dynamicpaint.cc";
pub const ORIGINAL_LINES: usize = 1044;
pub const STATUS: &str = "written-partial: dynamic paint simulation/cache baking, output layer existence in evaluated geometry, UV layer name resolution against object data";

pub const MAXFRAMEF: f32 = 1_048_574.0;
pub const ID_RECALC_GEOMETRY: u32 = 1 << 1;

pub const MOD_DYNAMICPAINT_TYPE_CANVAS: i32 = 1 << 0;
pub const MOD_DYNAMICPAINT_TYPE_BRUSH: i32 = 1 << 1;

pub const MOD_DPAINT_SURFACE_F_PTEX: i32 = 0;
pub const MOD_DPAINT_SURFACE_F_VERTEX: i32 = 1;
pub const MOD_DPAINT_SURFACE_F_IMAGESEQ: i32 = 2;
pub const MOD_DPAINT_SURFACE_T_PAINT: i32 = 0;
pub const MOD_DPAINT_SURFACE_T_DISPLACE: i32 = 1;
pub const MOD_DPAINT_SURFACE_T_WEIGHT: i32 = 2;
pub const MOD_DPAINT_SURFACE_T_WAVE: i32 = 3;

pub const MOD_DPAINT_ACTIVE: i32 = 1 << 0;
pub const MOD_DPAINT_ANTIALIAS: i32 = 1 << 1;
pub const MOD_DPAINT_DISSOLVE: i32 = 1 << 2;
pub const MOD_DPAINT_MULALPHA: i32 = 1 << 3;
pub const MOD_DPAINT_DISSOLVE_LOG: i32 = 1 << 4;
pub const MOD_DPAINT_DRY_LOG: i32 = 1 << 5;
pub const MOD_DPAINT_WAVE_OPEN_BORDERS: i32 = 1 << 7;
pub const MOD_DPAINT_DISP_INCREMENTAL: i32 = 1 << 8;
pub const MOD_DPAINT_USE_DRYING: i32 = 1 << 9;
pub const MOD_DPAINT_OUT1: i32 = 1 << 10;
pub const MOD_DPAINT_OUT2: i32 = 1 << 11;

pub const MOD_DPAINT_EFFECT_DO_SPREAD: i32 = 1 << 0;
pub const MOD_DPAINT_EFFECT_DO_DRIP: i32 = 1 << 1;
pub const MOD_DPAINT_EFFECT_DO_SHRINK: i32 = 1 << 2;

pub const MOD_DPAINT_INITIAL_NONE: i32 = 0;
pub const MOD_DPAINT_INITIAL_COLOR: i32 = 1;
pub const MOD_DPAINT_INITIAL_TEXTURE: i32 = 2;
pub const MOD_DPAINT_INITIAL_VERTEXCOLOR: i32 = 3;
pub const MOD_DPAINT_IMGFORMAT_PNG: i32 = 0;
pub const MOD_DPAINT_IMGFORMAT_OPENEXR: i32 = 1;
pub const MOD_DPAINT_DISP_DISPLACE: i32 = 0;
pub const MOD_DPAINT_DISP_DEPTH: i32 = 1;

pub const MOD_DPAINT_PART_RAD: i32 = 1 << 0;
pub const MOD_DPAINT_ABS_ALPHA: i32 = 1 << 2;
pub const MOD_DPAINT_ERASE: i32 = 1 << 3;
pub const MOD_DPAINT_RAMP_ALPHA: i32 = 1 << 4;
pub const MOD_DPAINT_PROX_PROJECT: i32 = 1 << 5;
pub const MOD_DPAINT_INVERSE_PROX: i32 = 1 << 6;
pub const MOD_DPAINT_NEGATE_VOLUME: i32 = 1 << 7;
pub const MOD_DPAINT_DO_SMUDGE: i32 = 1 << 8;
pub const MOD_DPAINT_VELOCITY_ALPHA: i32 = 1 << 9;
pub const MOD_DPAINT_VELOCITY_COLOR: i32 = 1 << 10;
pub const MOD_DPAINT_VELOCITY_DEPTH: i32 = 1 << 11;

pub const MOD_DPAINT_COL_VOLUME: i32 = 0;
pub const MOD_DPAINT_COL_DIST: i32 = 1;
pub const MOD_DPAINT_COL_VOLDIST: i32 = 2;
pub const MOD_DPAINT_COL_PSYS: i32 = 3;
pub const MOD_DPAINT_COL_POINT: i32 = 4;
pub const MOD_DPAINT_PRFALL_CONSTANT: i32 = 0;
pub const MOD_DPAINT_PRFALL_SMOOTH: i32 = 1;
pub const MOD_DPAINT_PRFALL_RAMP: i32 = 2;
pub const MOD_DPAINT_WAVEB_DEPTH: i32 = 0;
pub const MOD_DPAINT_WAVEB_FORCE: i32 = 1;
pub const MOD_DPAINT_WAVEB_REFLECT: i32 = 2;
pub const MOD_DPAINT_WAVEB_CHANGE: i32 = 3;
pub const MOD_DPAINT_RAY_CANVAS: i32 = 0;
pub const MOD_DPAINT_RAY_BRUSH_AVG: i32 = 1;
pub const MOD_DPAINT_RAY_ZPLUS: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str, pub kind: &'static str, pub subtype: &'static str,
    pub label: &'static str, pub description: &'static str, pub sdna: &'static str,
    pub sdna_flag: &'static str, pub struct_type: &'static str,
    pub hard_min: f64, pub hard_max: f64, pub soft_min: f64, pub soft_max: f64,
    pub step: f64, pub precision: i32, pub animatable: bool, pub editable: bool,
    pub update: &'static str, pub items: &'static str, pub default_value: &'static str,
}
#[allow(clippy::too_many_arguments)]
pub const fn p(identifier: &'static str, kind: &'static str, subtype: &'static str, label: &'static str, description: &'static str, sdna: &'static str, sdna_flag: &'static str, struct_type: &'static str, hard_min: f64, hard_max: f64, soft_min: f64, soft_max: f64, step: f64, precision: i32, animatable: bool, editable: bool, update: &'static str, items: &'static str, default_value: &'static str) -> PropDef {
    PropDef { identifier, kind, subtype, label, description, sdna, sdna_flag, struct_type, hard_min, hard_max, soft_min, soft_max, step, precision, animatable, editable, update, items, default_value }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem { pub value: i32, pub identifier: &'static str, pub icon: &'static str, pub name: &'static str, pub description: &'static str }
const fn e(value: i32, identifier: &'static str, icon: &'static str, name: &'static str) -> EnumItem {
    EnumItem { value, identifier, icon, name, description: "" }
}

pub const RNA_ENUM_PROP_DYNAMICPAINT_TYPE_ITEMS: &[EnumItem] = &[
    e(MOD_DYNAMICPAINT_TYPE_CANVAS, "CANVAS", "", "Canvas"),
    e(MOD_DYNAMICPAINT_TYPE_BRUSH, "BRUSH", "", "Brush"),
];
pub const PROP_DYNAMICPAINT_SURFACE_FORMAT: &[EnumItem] = &[
    e(MOD_DPAINT_SURFACE_F_VERTEX, "VERTEX", "ICON_OUTLINER_DATA_MESH", "Vertex"),
    e(MOD_DPAINT_SURFACE_F_IMAGESEQ, "IMAGE", "ICON_FILE_IMAGE", "Image Sequence"),
];
pub const PROP_DYNAMICPAINT_SURFACE_TYPE: &[EnumItem] = &[
    e(MOD_DPAINT_SURFACE_T_PAINT, "PAINT", "", "Paint"),
];
pub const PROP_DYNAMICPAINT_INIT_COLOR_TYPE: &[EnumItem] = &[
    e(MOD_DPAINT_INITIAL_NONE, "NONE", "", "None"),
    e(MOD_DPAINT_INITIAL_COLOR, "COLOR", "ICON_COLOR", "Color"),
    e(MOD_DPAINT_INITIAL_TEXTURE, "TEXTURE", "ICON_TEXTURE", "UV Texture"),
    e(MOD_DPAINT_INITIAL_VERTEXCOLOR, "VERTEX_COLOR", "ICON_GROUP_VCOL", "Vertex Color"),
];
pub const PROP_DYNAMICPAINT_EFFECTTYPE: &[EnumItem] = &[
    e(1, "SPREAD", "", "Spread"), e(2, "DRIP", "", "Drip"), e(3, "SHRINK", "", "Shrink"),
];
pub const PROP_DYNAMICPAINT_IMAGE_FILEFORMAT: &[EnumItem] = &[
    e(MOD_DPAINT_IMGFORMAT_PNG, "PNG", "", "PNG"),
    e(MOD_DPAINT_IMGFORMAT_OPENEXR, "OPENEXR", "", "OpenEXR"),
];
pub const PROP_DYNAMICPAINT_DISPLACE_TYPE: &[EnumItem] = &[
    e(MOD_DPAINT_DISP_DISPLACE, "DISPLACE", "", "Displacement"),
    e(MOD_DPAINT_DISP_DEPTH, "DEPTH", "", "Depth"),
];
pub const PROP_DYNAMICPAINT_COLLISIONTYPE: &[EnumItem] = &[
    e(MOD_DPAINT_COL_PSYS, "PARTICLE_SYSTEM", "ICON_PARTICLES", "Particle System"),
    e(MOD_DPAINT_COL_POINT, "POINT", "ICON_EMPTY_AXIS", "Object Center"),
    e(MOD_DPAINT_COL_DIST, "DISTANCE", "ICON_DRIVER_DISTANCE", "Proximity"),
    e(MOD_DPAINT_COL_VOLDIST, "VOLUME_DISTANCE", "ICON_META_CUBE", "Mesh Volume + Proximity"),
    e(MOD_DPAINT_COL_VOLUME, "VOLUME", "ICON_MESH_CUBE", "Mesh Volume"),
];
pub const PROP_DYNAMICPAINT_PROX_FALLOFF: &[EnumItem] = &[
    e(MOD_DPAINT_PRFALL_SMOOTH, "SMOOTH", "ICON_SPHERECURVE", "Smooth"),
    e(MOD_DPAINT_PRFALL_CONSTANT, "CONSTANT", "ICON_NOCURVE", "Constant"),
    e(MOD_DPAINT_PRFALL_RAMP, "RAMP", "ICON_COLOR", "Color Ramp"),
];
pub const PROP_DYNAMICPAINT_BRUSH_WAVE_TYPE: &[EnumItem] = &[
    e(MOD_DPAINT_WAVEB_CHANGE, "CHANGE", "", "Depth Change"),
    e(MOD_DPAINT_WAVEB_DEPTH, "DEPTH", "", "Obstacle"),
    e(MOD_DPAINT_WAVEB_FORCE, "FORCE", "", "Force"),
    e(MOD_DPAINT_WAVEB_REFLECT, "REFLECT", "", "Reflect Only"),
];
pub const PROP_DYNAMICPAINT_BRUSH_RAY_DIR: &[EnumItem] = &[
    e(MOD_DPAINT_RAY_CANVAS, "CANVAS", "", "Canvas Normal"),
    e(MOD_DPAINT_RAY_BRUSH_AVG, "BRUSH", "", "Brush Normal"),
    e(MOD_DPAINT_RAY_ZPLUS, "Z_AXIS", "", "Z-Axis"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructDef { pub identifier: &'static str, pub label: &'static str, pub description: &'static str, pub sdna: &'static str }
pub const STRUCTS: &[StructDef] = &[
    StructDef { identifier: "DynamicPaintSurfaces", label: "Canvas Surfaces", description: "Collection of Dynamic Paint Canvas surfaces", sdna: "DynamicPaintCanvasSettings" },
    StructDef { identifier: "DynamicPaintSurface", label: "Paint Surface", description: "A canvas surface layer", sdna: "DynamicPaintSurface" },
    StructDef { identifier: "DynamicPaintCanvasSettings", label: "Canvas Settings", description: "Dynamic Paint canvas settings", sdna: "DynamicPaintCanvasSettings" },
    StructDef { identifier: "DynamicPaintBrushSettings", label: "Brush Settings", description: "Brush settings", sdna: "DynamicPaintBrushSettings" },
];

pub const DYNAMIC_PAINT_PROPERTIES: &[PropDef] = &[
    p("active_index","int","PROP_UNSIGNED","Active Point Cache Index","","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,false,true,"","",""),
    p("active","pointer","PROP_NONE","Active Surface","Active Dynamic Paint surface being displayed","","","DynamicPaintSurface",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("surface_format","enum","PROP_NONE","Format","Surface Format","format","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,false,true,"rna_DynamicPaintSurfaces_changeFormat","prop_dynamicpaint_surface_format",""),
    p("surface_type","enum","PROP_NONE","Surface Type","Surface Type","type","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,false,true,"rna_DynamicPaintSurface_changeType","prop_dynamicpaint_surface_type",""),
    p("is_active","bool","PROP_NONE","Is Active","Toggle whether surface is processed or ignored","flags","MOD_DPAINT_ACTIVE","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("name","string","PROP_NONE","Name","Surface name","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaintSurface_uniqueName","",""),
    p("brush_collection","pointer","PROP_NONE","Brush Collection","Only use brush objects from this collection","brush_group","","Collection",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaintSurface_reset_dependency","",""),
    p("use_dissolve","bool","PROP_NONE","Dissolve","Enable to make surface changes disappear over time","flags","MOD_DPAINT_DISSOLVE","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("dissolve_speed","int","PROP_TIME","Dissolve Time","Approximately in how many frames should dissolve happen","diss_speed","","",1.0,10000.0,f64::NAN,f64::NAN,5.0,0,true,true,"","",""),
    p("use_drying","bool","PROP_NONE","Dry","Enable to make surface wetness dry over time","flags","MOD_DPAINT_USE_DRYING","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("dry_speed","int","PROP_TIME","Dry Time","Approximately in how many frames should drying happen","","","",1.0,10000.0,f64::NAN,f64::NAN,5.0,0,true,true,"","",""),
    p("image_resolution","int","PROP_NONE","Resolution","Output image resolution","","","",16.0,4096.0,f64::NAN,f64::NAN,0.0,0,false,true,"","",""),
    p("uv_layer","string","PROP_NONE","UV Map","UV map name","uvlayer_name","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("frame_start","int","PROP_NONE","Start Frame","Simulation start frame","start_frame","","",1.0,1048574.0,1.0,9999.0,0.0,0,false,true,"rna_DynamicPaintSurfaces_updateFrames","",""),
    p("frame_end","int","PROP_NONE","End Frame","Simulation end frame","end_frame","","",1.0,1048574.0,1.0,9999.0,0.0,0,false,true,"rna_DynamicPaintSurfaces_updateFrames","",""),
    p("frame_substeps","int","PROP_NONE","Sub-Steps","Do extra frames between scene frames to ensure smooth motion","substeps","","",0.0,20.0,0.0,10.0,0.0,0,true,true,"","",""),
    p("use_antialiasing","bool","PROP_NONE","Anti-Aliasing","Use 5  multisampling to smooth paint edges","flags","MOD_DPAINT_ANTIALIAS","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,false,true,"rna_DynamicPaintSurface_reset","",""),
    p("brush_influence_scale","float","PROP_FACTOR","Influence Scale","Adjust influence brush objects have on this surface","influence_scale","","",0.0,1.0,f64::NAN,f64::NAN,1.0,2,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("brush_radius_scale","float","PROP_FACTOR","Radius Scale","Adjust radius of proximity brushes or particles for this surface","radius_scale","","",0.0,10.0,0.0,1.0,1.0,2,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("init_color_type","enum","PROP_NONE","Initial Color","","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,false,true,"rna_DynamicPaintSurface_initialcolortype","prop_dynamicpaint_init_color_type",""),
    p("init_color","float_array","PROP_COLOR_GAMMA","Color","Initial color of the surface","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,false,true,"rna_DynamicPaintSurface_reset","",""),
    p("init_texture","pointer","PROP_NONE","Texture","","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaintSurface_reset","",""),
    p("init_layername","string","PROP_NONE","Data Layer","","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaintSurface_reset","",""),
    p("effect_ui","enum","PROP_NONE","Effect Type","","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,false,true,"","prop_dynamicpaint_effecttype",""),
    p("use_dry_log","bool","PROP_NONE","Slow","Use logarithmic drying (makes high values to dry faster than low values)","flags","MOD_DPAINT_DRY_LOG","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("use_dissolve_log","bool","PROP_NONE","Slow","Use logarithmic dissolve (makes high values to fade faster than low values)","flags","MOD_DPAINT_DISSOLVE_LOG","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("use_spread","bool","PROP_NONE","Use Spread","Process spread effect (spread wet paint around surface)","effect","MOD_DPAINT_EFFECT_DO_SPREAD","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,false,true,"rna_DynamicPaintSurface_reset","",""),
    p("spread_speed","float","PROP_NONE","Spread Speed","How fast spread effect moves on the canvas surface","spread_speed","","",0.001,10.0,0.01,5.0,1.0,2,true,true,"","",""),
    p("color_dry_threshold","float","PROP_FACTOR","Color Dry","The wetness level when colors start to shift to the background","color_dry_threshold","","",0.0,1.0,f64::NAN,f64::NAN,1.0,2,true,true,"","",""),
    p("color_spread_speed","float","PROP_NONE","Color Spread","How fast colors get mixed within wet paint","color_spread_speed","","",0.0,2.0,f64::NAN,f64::NAN,1.0,2,true,true,"","",""),
    p("use_drip","bool","PROP_NONE","Use Drip","Process drip effect (drip wet paint to gravity direction)","effect","MOD_DPAINT_EFFECT_DO_DRIP","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,false,true,"rna_DynamicPaintSurface_reset","",""),
    p("use_shrink","bool","PROP_NONE","Use Shrink","Process shrink effect (shrink paint areas)","effect","MOD_DPAINT_EFFECT_DO_SHRINK","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,false,true,"rna_DynamicPaintSurface_reset","",""),
    p("shrink_speed","float","PROP_NONE","Shrink Speed","How fast shrink effect moves on the canvas surface","shrink_speed","","",0.001,10.0,0.01,5.0,1.0,2,true,true,"","",""),
    p("effector_weights","pointer","PROP_NONE","Effector Weights","","","","EffectorWeights",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,false,"","",""),
    p("drip_velocity","float","PROP_NONE","Velocity","How much surface velocity affects dripping","drip_vel","","",-200.0,200.0,0.0,1.0,0.1,0,true,true,"","",""),
    p("drip_acceleration","float","PROP_NONE","Acceleration","How much surface acceleration affects dripping","drip_acc","","",-200.0,200.0,0.0,1.0,0.1,0,true,true,"","",""),
    p("use_premultiply","bool","PROP_NONE","Premultiply Alpha","Multiply color by alpha (recommended for Blender input)","flags","MOD_DPAINT_MULALPHA","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,false,true,"","",""),
    p("image_output_path","string","PROP_DIRPATH","Output Path","Directory to save the textures","image_output_path","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("output_name_a","string","PROP_NONE","Output Name","Name used to save output from this surface","output_name","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("use_output_a","bool","PROP_NONE","Use Output","Save this output layer","flags","MOD_DPAINT_OUT1","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("output_name_b","string","PROP_NONE","Output Name","Name used to save output from this surface","output_name2","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("use_output_b","bool","PROP_NONE","Use Output","Save this output layer","flags","MOD_DPAINT_OUT2","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("output_exists","function","PROP_NONE","","","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("depth_clamp","float","PROP_NONE","Max Displace","Maximum level of depth intersection in object space (use 0.0 to disable)","","","",0.0,50.0,0.0,5.0,1.0,2,false,true,"rna_DynamicPaint_redoModifier","",""),
    p("displace_factor","float","PROP_NONE","Displace Factor","Strength of displace when applied to the mesh","disp_factor","","",-50.0,50.0,-5.0,5.0,1.0,2,false,true,"rna_DynamicPaint_redoModifier","",""),
    p("image_fileformat","enum","PROP_NONE","File Format","","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,false,true,"","prop_dynamicpaint_image_fileformat",""),
    p("displace_type","enum","PROP_NONE","Data Type","","disp_type","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,false,true,"","prop_dynamicpaint_displace_type",""),
    p("use_incremental_displace","bool","PROP_NONE","Incremental","New displace is added cumulatively on top of existing","flags","MOD_DPAINT_DISP_INCREMENTAL","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,false,true,"rna_DynamicPaintSurface_reset","",""),
    p("wave_damping","float","PROP_NONE","Damping","Wave damping factor","","","",0.0,1.0,0.01,1.0,1.0,2,true,true,"","",""),
    p("wave_speed","float","PROP_NONE","Speed","Wave propagation speed","","","",0.01,5.0,0.2,4.0,1.0,2,true,true,"","",""),
    p("wave_timescale","float","PROP_NONE","Timescale","Wave time scaling factor","","","",0.01,3.0,0.01,1.5,1.0,2,true,true,"","",""),
    p("wave_spring","float","PROP_NONE","Spring","Spring force that pulls water level back to zero","","","",0.0,1.0,0.01,1.0,1.0,2,true,true,"","",""),
    p("wave_smoothness","float","PROP_NONE","Smoothness","Limit maximum steepness of wave slope between simulation points  (use higher values for smoother waves at expense of reduced detail)","","","",0.0,10.0,0.1,5.0,1.0,2,true,true,"","",""),
    p("use_wave_open_border","bool","PROP_NONE","Open Borders","Pass waves through mesh edges","flags","MOD_DPAINT_WAVE_OPEN_BORDERS","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("point_cache","pointer","PROP_NONE","Point Cache","","pointcache","","PointCache",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("is_cache_user","bool","PROP_NONE","Use Cache","","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,false,false,"","",""),
    p("canvas_surfaces","collection","PROP_NONE","Paint Surface List","Paint surface list","","","DynamicPaintSurface",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("paint_color","float_array","PROP_COLOR_GAMMA","Paint Color","Color of the paint","r","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("paint_alpha","float","PROP_NONE","Paint Alpha","Paint alpha","alpha","","",0.0,1.0,f64::NAN,f64::NAN,5.0,2,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("use_absolute_alpha","bool","PROP_NONE","Absolute Alpha","Only increase alpha value if paint alpha is higher than existing","flags","MOD_DPAINT_ABS_ALPHA","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("paint_wetness","float","PROP_NONE","Paint Wetness","Paint wetness, visible in wetmap (some effects only affect wet paint)","wetness","","",0.0,1.0,f64::NAN,f64::NAN,5.0,2,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("use_paint_erase","bool","PROP_NONE","Erase Paint","Erase / remove paint instead of adding it","flags","MOD_DPAINT_ERASE","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("wave_type","enum","PROP_NONE","Wave Type","","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,false,true,"","prop_dynamicpaint_brush_wave_type",""),
    p("wave_factor","float","PROP_NONE","Factor","Multiplier for wave influence of this brush","","","",-2.0,2.0,-1.0,1.0,5.0,2,true,true,"","",""),
    p("wave_clamp","float","PROP_NONE","Clamp Waves","Maximum level of surface intersection used to influence waves (use 0.0 to disable)","","","",0.0,50.0,0.0,5.0,1.0,2,true,true,"","",""),
    p("use_smudge","bool","PROP_NONE","Do Smudge","Make this brush to smudge existing paint as it moves","flags","MOD_DPAINT_DO_SMUDGE","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("smudge_strength","float","PROP_NONE","Smudge Strength","Smudge effect strength","","","",0.0,1.0,f64::NAN,f64::NAN,5.0,2,true,true,"","",""),
    p("velocity_max","float","PROP_NONE","Max Velocity","Velocity considered as maximum influence (Blender units per frame)","max_velocity","","",0.0001,10.0,0.1,2.0,5.0,2,true,true,"","",""),
    p("use_velocity_alpha","bool","PROP_NONE","Multiply Alpha","Multiply brush influence by velocity color ramp alpha","flags","MOD_DPAINT_VELOCITY_ALPHA","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("use_velocity_depth","bool","PROP_NONE","Multiply Depth","Multiply brush intersection depth (displace, waves) by velocity ramp alpha","flags","MOD_DPAINT_VELOCITY_DEPTH","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("use_velocity_color","bool","PROP_NONE","Replace Color","Replace brush color by velocity color ramp","flags","MOD_DPAINT_VELOCITY_COLOR","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("paint_source","enum","PROP_NONE","Paint Source","","collision","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,false,true,"rna_DynamicPaint_redoModifier","prop_dynamicpaint_collisiontype",""),
    p("paint_distance","float","PROP_NONE","Proximity Distance","Maximum distance from brush to mesh surface to affect paint","paint_distance","","",0.0,500.0,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("use_proximity_ramp_alpha","bool","PROP_NONE","Only Use Alpha","Only read color ramp alpha","flags","MOD_DPAINT_RAMP_ALPHA","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("proximity_falloff","enum","PROP_NONE","Falloff","Proximity falloff type","proximity_falloff","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,false,true,"rna_DynamicPaint_redoModifier","prop_dynamicpaint_prox_falloff",""),
    p("use_proximity_project","bool","PROP_NONE","Project","Brush is projected to canvas from defined direction within brush proximity","flags","MOD_DPAINT_PROX_PROJECT","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("ray_direction","enum","PROP_NONE","Ray Direction","Ray direction to use for projection (if brush object is located in that direction  it's painted)","ray_dir","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaint_redoModifier","prop_dynamicpaint_brush_ray_dir",""),
    p("invert_proximity","bool","PROP_NONE","Inner Proximity","Proximity falloff is applied inside the volume","flags","MOD_DPAINT_INVERSE_PROX","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("use_negative_volume","bool","PROP_NONE","Negate Volume","Negate influence inside the volume","flags","MOD_DPAINT_NEGATE_VOLUME","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("particle_system","pointer","PROP_NONE","Particle Systems","The particle system to paint with","psys","","ParticleSystem",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaint_reset_dependency","",""),
    p("use_particle_radius","bool","PROP_NONE","Use Particle Radius","Use radius from particle settings","flags","MOD_DPAINT_PART_RAD","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("solid_radius","float","PROP_NONE","Solid Radius","Radius that will be painted solid","particle_radius","","",0.01,10.0,0.01,2.0,5.0,0,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("smooth_radius","float","PROP_NONE","Smooth Radius","Smooth falloff added after solid radius","particle_smooth","","",0.0,10.0,0.0,1.0,5.0,-1,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("paint_ramp","pointer","PROP_NONE","Paint Color Ramp","Color ramp used to define proximity falloff","paint_ramp","","ColorRamp",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaint_redoModifier","",""),
    p("velocity_ramp","pointer","PROP_NONE","Velocity Color Ramp","Color ramp used to define brush velocity effect","vel_ramp","","ColorRamp",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicPaint_redoModifier","",""),
];
pub const DYNAMIC_PAINT_FUNCTION_PARAMETERS: &[PropDef] = &[
    p("object","pointer","PROP_NONE","","","","","Object",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("index","int","PROP_NONE","Index","","","","",0.0,1.0,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("exists","bool","PROP_NONE","","","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
];

use std::collections::BTreeMap;

pub fn escape(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c == '"' || c == '\\' { out.push('\\'); }
        out.push(c);
    }
    out
}

pub fn canvas_settings_path(modifier_name: &str) -> String {
    format!("modifiers[\"{}\"].canvas_settings", escape(modifier_name))
}
pub fn brush_settings_path(modifier_name: &str) -> String {
    format!("modifiers[\"{}\"].brush_settings", escape(modifier_name))
}
pub fn surface_path(modifier_name: &str, surface_name: &str) -> String {
    format!("modifiers[\"{}\"].canvas_settings.canvas_surfaces[\"{}\"]",
            escape(modifier_name), escape(surface_name))
}

/// Flag bit for a DNA flag name used by a boolean property, if known.
pub fn flag_bit(name: &str) -> Option<i32> {
    Some(match name {
        "MOD_DPAINT_ACTIVE" => MOD_DPAINT_ACTIVE,
        "MOD_DPAINT_ANTIALIAS" => MOD_DPAINT_ANTIALIAS,
        "MOD_DPAINT_DISSOLVE" => MOD_DPAINT_DISSOLVE,
        "MOD_DPAINT_MULALPHA" => MOD_DPAINT_MULALPHA,
        "MOD_DPAINT_DISSOLVE_LOG" => MOD_DPAINT_DISSOLVE_LOG,
        "MOD_DPAINT_DRY_LOG" => MOD_DPAINT_DRY_LOG,
        "MOD_DPAINT_WAVE_OPEN_BORDERS" => MOD_DPAINT_WAVE_OPEN_BORDERS,
        "MOD_DPAINT_DISP_INCREMENTAL" => MOD_DPAINT_DISP_INCREMENTAL,
        "MOD_DPAINT_USE_DRYING" => MOD_DPAINT_USE_DRYING,
        "MOD_DPAINT_OUT1" => MOD_DPAINT_OUT1,
        "MOD_DPAINT_OUT2" => MOD_DPAINT_OUT2,
        "MOD_DPAINT_EFFECT_DO_SPREAD" => MOD_DPAINT_EFFECT_DO_SPREAD,
        "MOD_DPAINT_EFFECT_DO_DRIP" => MOD_DPAINT_EFFECT_DO_DRIP,
        "MOD_DPAINT_EFFECT_DO_SHRINK" => MOD_DPAINT_EFFECT_DO_SHRINK,
        "MOD_DPAINT_PART_RAD" => MOD_DPAINT_PART_RAD,
        "MOD_DPAINT_ABS_ALPHA" => MOD_DPAINT_ABS_ALPHA,
        "MOD_DPAINT_ERASE" => MOD_DPAINT_ERASE,
        "MOD_DPAINT_RAMP_ALPHA" => MOD_DPAINT_RAMP_ALPHA,
        "MOD_DPAINT_PROX_PROJECT" => MOD_DPAINT_PROX_PROJECT,
        "MOD_DPAINT_INVERSE_PROX" => MOD_DPAINT_INVERSE_PROX,
        "MOD_DPAINT_NEGATE_VOLUME" => MOD_DPAINT_NEGATE_VOLUME,
        "MOD_DPAINT_DO_SMUDGE" => MOD_DPAINT_DO_SMUDGE,
        "MOD_DPAINT_VELOCITY_ALPHA" => MOD_DPAINT_VELOCITY_ALPHA,
        "MOD_DPAINT_VELOCITY_COLOR" => MOD_DPAINT_VELOCITY_COLOR,
        "MOD_DPAINT_VELOCITY_DEPTH" => MOD_DPAINT_VELOCITY_DEPTH,
        _ => return None,
    })
}

pub fn find_prop(identifier: &str) -> Option<&'static PropDef> {
    DYNAMIC_PAINT_PROPERTIES.iter().find(|p| p.identifier == identifier)
}

fn clamp_to_prop(prop: &PropDef, value: f64) -> f64 {
    let mut v = value;
    if prop.hard_min.is_finite() { v = v.max(prop.hard_min); }
    if prop.hard_max.is_finite() { v = v.min(prop.hard_max); }
    v
}

/// Shared property storage for surface and brush settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    pub flags: i32,
    pub effect: i32,
    pub ints: BTreeMap<String, i64>,
    pub floats: BTreeMap<String, f64>,
    pub float_arrays: BTreeMap<String, Vec<f64>>,
    pub strings: BTreeMap<String, String>,
    pub pointers: BTreeMap<String, Option<String>>,
    /// Recorded update-callback names, in firing order.
    pub updates: Vec<String>,
    pub geometry_tags: usize,
    pub relations_tags: usize,
    pub reset_count: usize,
    pub cache_frame_updates: usize,
}

impl Settings {
    pub fn redo_modifier(&mut self) { self.geometry_tags += 1; }
    pub fn reset_dependency(&mut self) { self.relations_tags += 1; }

    pub fn get_bool(&self, identifier: &str) -> Option<bool> {
        let prop = find_prop(identifier)?;
        let bit = flag_bit(prop.sdna_flag)?;
        let field = if prop.sdna == "effect" { self.effect } else { self.flags };
        Some(field & bit != 0)
    }
    pub fn set_bool(&mut self, identifier: &str, value: bool) -> bool {
        let Some(prop) = find_prop(identifier) else { return false };
        let Some(bit) = flag_bit(prop.sdna_flag) else { return false };
        let field = if prop.sdna == "effect" { &mut self.effect } else { &mut self.flags };
        if value { *field |= bit; } else { *field &= !bit; }
        self.fire_update(prop);
        true
    }
    pub fn get_int(&self, identifier: &str) -> Option<i64> { self.ints.get(identifier).copied() }
    pub fn set_int(&mut self, identifier: &str, value: i64) -> Option<i64> {
        let prop = find_prop(identifier)?;
        let clamped = clamp_to_prop(prop, value as f64) as i64;
        self.ints.insert(identifier.into(), clamped);
        self.fire_update(prop);
        Some(clamped)
    }
    pub fn get_float(&self, identifier: &str) -> Option<f64> { self.floats.get(identifier).copied() }
    pub fn set_float(&mut self, identifier: &str, value: f64) -> Option<f64> {
        let prop = find_prop(identifier)?;
        let clamped = clamp_to_prop(prop, value);
        self.floats.insert(identifier.into(), clamped);
        self.fire_update(prop);
        Some(clamped)
    }
    pub fn set_string(&mut self, identifier: &str, value: &str) -> bool {
        let Some(prop) = find_prop(identifier) else { return false };
        self.strings.insert(identifier.into(), value.into());
        self.fire_update(prop);
        true
    }
    pub fn set_pointer(&mut self, identifier: &str, value: Option<String>) -> bool {
        let Some(prop) = find_prop(identifier) else { return false };
        self.pointers.insert(identifier.into(), value);
        self.fire_update(prop);
        true
    }
    fn fire_update(&mut self, prop: &PropDef) {
        if !prop.update.is_empty() {
            self.updates.push(prop.update.into());
        }
        match prop.update {
            "rna_DynamicPaint_redoModifier" => self.redo_modifier(),
            "rna_DynamicPaintSurface_reset" | "rna_DynamicPaintSurface_changeType"
            | "rna_DynamicPaintSurfaces_changeFormat"
            | "rna_DynamicPaintSurface_initialcolortype" => {
                self.reset_count += 1;
                self.redo_modifier();
            }
            "rna_DynamicPaintSurface_reset_dependency" | "rna_DynamicPaint_reset_dependency" => {
                self.reset_count += 1;
                self.redo_modifier();
                self.reset_dependency();
            }
            "rna_DynamicPaintSurfaces_updateFrames" => self.cache_frame_updates += 1,
            _ => {}
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Surface {
    pub name: String,
    pub format: i32,
    pub surface_type: i32,
    pub init_color_type: i32,
    pub settings: Settings,
    /// Output layer names known to exist on the evaluated object.
    pub existing_outputs: Vec<String>,
}

impl Default for Surface {
    fn default() -> Self {
        let mut settings = Settings::default();
        settings.flags = MOD_DPAINT_ANTIALIAS | MOD_DPAINT_MULALPHA | MOD_DPAINT_DRY_LOG
            | MOD_DPAINT_DISSOLVE_LOG | MOD_DPAINT_ACTIVE | MOD_DPAINT_OUT1 | MOD_DPAINT_USE_DRYING;
        Self { name: "Surface".into(), format: MOD_DPAINT_SURFACE_F_VERTEX,
               surface_type: MOD_DPAINT_SURFACE_T_PAINT,
               init_color_type: MOD_DPAINT_INITIAL_NONE, settings, existing_outputs: Vec::new() }
    }
}

impl Surface {
    /// Dynamic enum items for `surface_type`, depending on format.
    pub fn surface_type_items(&self) -> Vec<EnumItem> {
        let mut items = vec![e(MOD_DPAINT_SURFACE_T_PAINT, "PAINT", "ICON_TPAINT_HLT", "Paint")];
        if self.format == MOD_DPAINT_SURFACE_F_VERTEX
            || self.format == MOD_DPAINT_SURFACE_F_IMAGESEQ {
            items.push(e(MOD_DPAINT_SURFACE_T_DISPLACE, "DISPLACE", "ICON_MOD_DISPLACE", "Displace"));
        }
        if self.format == MOD_DPAINT_SURFACE_F_VERTEX {
            items.push(e(MOD_DPAINT_SURFACE_T_WEIGHT, "WEIGHT", "ICON_MOD_VERTEX_WEIGHT", "Weight"));
        }
        items.push(e(MOD_DPAINT_SURFACE_T_WAVE, "WAVE", "ICON_MOD_WAVE", "Waves"));
        items
    }

    pub fn is_cache_user(&self) -> bool { self.format != MOD_DPAINT_SURFACE_F_IMAGESEQ }

    pub fn output_exists(&self, _object: &str, index: i32) -> bool {
        if !(0..=1).contains(&index) {
            return false;
        }
        let key = if index == 0 { "output_name_a" } else { "output_name_b" };
        match self.settings.strings.get(key) {
            Some(name) => self.existing_outputs.iter().any(|o| o == name),
            None => false,
        }
    }

    pub fn reset(&mut self) {
        self.settings.reset_count += 1;
        self.settings.redo_modifier();
    }
    /// Changing the initial-color type clears the layer name and surface.
    pub fn set_init_color_type(&mut self, value: i32) {
        self.init_color_type = value;
        self.settings.strings.insert("init_layername".into(), String::new());
        self.reset();
    }
    pub fn change_type(&mut self, value: i32) {
        self.surface_type = value;
        self.reset();
        self.reset();
    }
    /// Image-sequence format cannot hold weight surfaces; coerce to paint.
    pub fn change_format(&mut self, value: i32) {
        self.format = value;
        if self.format == MOD_DPAINT_SURFACE_F_IMAGESEQ
            && self.surface_type == MOD_DPAINT_SURFACE_T_WEIGHT {
            self.surface_type = MOD_DPAINT_SURFACE_T_PAINT;
        }
        self.reset();
    }
    pub fn update_frames(&mut self) { self.settings.cache_frame_updates += 1; }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CanvasSettings {
    pub modifier_name: String,
    pub surfaces: Vec<Surface>,
    pub active_sur: i32,
}

impl CanvasSettings {
    pub fn path(&self) -> String { canvas_settings_path(&self.modifier_name) }
    pub fn active(&self) -> Option<&Surface> {
        self.surfaces.iter().enumerate()
            .find(|(i, _)| *i as i32 == self.active_sur).map(|(_, s)| s)
    }
    pub fn active_mut(&mut self) -> Option<&mut Surface> {
        let idx = self.active_sur;
        self.surfaces.iter_mut().enumerate()
            .find(|(i, _)| *i as i32 == idx).map(|(_, s)| s)
    }
    pub fn active_index(&self) -> i32 { self.active_sur }
    pub fn set_active_index(&mut self, value: i32) { self.active_sur = value; }
    pub fn active_index_range(&self) -> (i32, i32) {
        (0, self.surfaces.len() as i32 - 1)
    }
    /// The `uv_layer` setter writes through to the active surface only.
    pub fn set_uv_layer(&mut self, value: &str) {
        if let Some(surface) = self.active_mut() {
            surface.settings.strings.insert("uv_layer".into(), value.into());
        }
    }
    /// Make `surfaces[index]`'s name unique among its siblings.
    pub fn make_name_unique(&mut self, index: usize) {
        if index >= self.surfaces.len() {
            return;
        }
        let base = self.surfaces[index].name.clone();
        let mut candidate = base.clone();
        let mut suffix = 1;
        while self.surfaces.iter().enumerate()
            .any(|(i, s)| i != index && s.name == candidate) {
            suffix += 1;
            candidate = format!("{base}.{suffix:03}");
        }
        self.surfaces[index].name = candidate;
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BrushSettings {
    pub modifier_name: String,
    pub settings: Settings,
}

impl BrushSettings {
    pub fn path(&self) -> String { brush_settings_path(&self.modifier_name) }
    pub fn paint_color(&self) -> [f64; 3] {
        match self.settings.float_arrays.get("paint_color") {
            Some(v) if v.len() >= 3 => [v[0], v[1], v[2]],
            _ => [0.0; 3],
        }
    }
    pub fn set_paint_color(&mut self, color: [f64; 3]) {
        self.settings.float_arrays.insert("paint_color".into(), color.to_vec());
        self.settings.redo_modifier();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_and_active_surface() {
        let mut canvas = CanvasSettings { modifier_name: "Dynamic Paint".into(), ..Default::default() };
        canvas.surfaces.push(Surface::default());
        canvas.surfaces.push(Surface { name: "Surface".into(), ..Default::default() });
        canvas.make_name_unique(1);
        assert_eq!(canvas.surfaces[1].name, "Surface.002");
        assert_eq!(canvas.active_index_range(), (0, 1));
        canvas.set_active_index(1);
        canvas.set_uv_layer("UVMap");
        assert_eq!(canvas.surfaces[1].settings.strings["uv_layer"], "UVMap");
        assert!(!canvas.surfaces[0].settings.strings.contains_key("uv_layer"));
        assert_eq!(surface_path("Mod", "S"), "modifiers[\"Mod\"].canvas_settings.canvas_surfaces[\"S\"]");
    }

    #[test]
    fn format_coercion_and_type_items() {
        let mut surface = Surface::default();
        surface.surface_type = MOD_DPAINT_SURFACE_T_WEIGHT;
        assert_eq!(surface.surface_type_items().len(), 4);
        surface.change_format(MOD_DPAINT_SURFACE_F_IMAGESEQ);
        assert_eq!(surface.surface_type, MOD_DPAINT_SURFACE_T_PAINT);
        assert!(!surface.is_cache_user());
        let ids: Vec<&str> = surface.surface_type_items().iter().map(|i| i.identifier).collect();
        assert_eq!(ids, vec!["PAINT", "DISPLACE", "WAVE"]);
    }

    #[test]
    fn flag_bools_and_clamped_numbers() {
        let mut surface = Surface::default();
        assert_eq!(surface.settings.get_bool("is_active"), Some(true));
        assert!(surface.settings.set_bool("use_spread", true));
        assert_eq!(surface.settings.effect & MOD_DPAINT_EFFECT_DO_SPREAD, MOD_DPAINT_EFFECT_DO_SPREAD);
        assert_eq!(surface.settings.set_int("image_resolution", 99999), Some(4096));
        assert_eq!(surface.settings.set_float("brush_influence_scale", 2.0), Some(1.0));
        assert!(surface.settings.geometry_tags > 0);
        assert_eq!(PROP_DYNAMICPAINT_COLLISIONTYPE[0].value, MOD_DPAINT_COL_PSYS);
        assert!(DYNAMIC_PAINT_PROPERTIES.len() >= 80);
    }

    #[test]
    fn init_color_clears_layer_and_output_check() {
        let mut surface = Surface::default();
        surface.settings.strings.insert("init_layername".into(), "Col".into());
        surface.set_init_color_type(MOD_DPAINT_INITIAL_COLOR);
        assert_eq!(surface.settings.strings["init_layername"], "");
        surface.settings.strings.insert("output_name_a".into(), "dp_paint".into());
        surface.existing_outputs.push("dp_paint".into());
        assert!(surface.output_exists("Cube", 0));
        assert!(!surface.output_exists("Cube", 2));
    }
}
