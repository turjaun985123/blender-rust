//! Paint canvas resolution: which image and UV map texture painting
//! targets, and a cache key describing that setup.
//!
//! The canvas is either an explicit image or the active texture-paint slot
//! of the object's material. Neighbour types (object/material/mesh/image)
//! are duplicated in minimal form; image buffers are represented by tile
//! dimensions instead of acquired `ImBuf`s.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/paint_canvas.cc";
pub const ORIGINAL_LINES: u32 = 160;
pub const STATUS: &str = "written-partial: ImBuf acquire/release replaced by tile dimensions \
    carried on Image; material lookup by slot index instead of BKE_object_material_get";

/// Canvas source modes (values verified against `DNA_scene_types.h`).
pub const PAINT_CANVAS_SOURCE_MATERIAL: i32 = 0;
pub const PAINT_CANVAS_SOURCE_IMAGE: i32 = 1;
pub const PAINT_CANVAS_SOURCE_COLOR_ATTRIBUTE: i32 = 2;
/// Mask brush type (verified against `DNA_brush_enums.h`).
pub const IMAGE_PAINT_BRUSH_TYPE_MASK: i32 = 5;
/// Mesh object type (verified against `DNA_object_types.h`).
pub const OB_MESH: i32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageUser {
    pub tile: i32,
    pub frame: i32,
}

#[derive(Clone, Debug)]
pub struct ImageTile {
    pub tile_number: i32,
    /// Buffer size if the tile image is available, else `None`.
    pub size: Option<(i32, i32)>,
}

#[derive(Clone, Debug, Default)]
pub struct Image {
    pub name: String,
    pub seam_margin: i32,
    pub tiles: Vec<ImageTile>,
}

/// One texture-paint slot of a material.
#[derive(Clone, Debug, Default)]
pub struct TexPaintSlot {
    pub image: Option<Image>,
    pub image_user: ImageUser,
    pub uv_name: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Material {
    pub texpaint_slots: Vec<TexPaintSlot>,
    pub paint_active_slot: i32,
}

/// Mesh data relevant to canvas lookup: UV-map attributes present.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub uv_map_names: Vec<String>,
    pub active_uv_map: Option<String>,
}

impl Mesh {
    fn active_uv_map_name(&self) -> Option<&str> {
        self.active_uv_map.as_deref()
    }
    fn has_uv_map_attribute(&self, name: &str) -> bool {
        self.uv_map_names.iter().any(|n| n == name)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Object {
    pub object_type: i32,
    /// Active material slot index (1-based in DNA; 0 = none).
    pub active_material_slot: i32,
    pub materials: Vec<Option<Material>>,
    pub mesh: Option<Mesh>,
}

impl Object {
    fn active_material(&self) -> Option<&Material> {
        if self.active_material_slot <= 0 {
            return None;
        }
        self.materials
            .get((self.active_material_slot - 1) as usize)
            .and_then(|m| m.as_ref())
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Brush {
    pub image_brush_type: i32,
}

/// Image-paint settings relevant to canvas resolution.
#[derive(Clone, Debug)]
pub struct ImagePaintSettings {
    pub mode: i32,
    pub canvas: Option<Image>,
    pub stencil: Option<Image>,
    pub brush: Option<Brush>,
}

impl Default for ImagePaintSettings {
    fn default() -> Self {
        Self {
            mode: PAINT_CANVAS_SOURCE_MATERIAL,
            canvas: None,
            stencil: None,
            brush: None,
        }
    }
}

/// Resolved canvas: image plus the user (tile/frame) to sample it with.
pub struct CanvasImageData<'a> {
    pub image: &'a Image,
    pub image_user: ImageUser,
}

fn get_active_slot(object: &Object) -> Option<&TexPaintSlot> {
    let material = object.active_material()?;
    if material.paint_active_slot < 0
        || material.paint_active_slot as usize >= material.texpaint_slots.len()
    {
        return None;
    }
    material
        .texpaint_slots
        .get(material.paint_active_slot as usize)
}

/// The image texture painting writes to, if any.
pub fn paint_canvas_image_get<'a>(
    settings: &'a ImagePaintSettings,
    object: &'a Object,
) -> Option<CanvasImageData<'a>> {
    match settings.mode {
        PAINT_CANVAS_SOURCE_MATERIAL => {
            let slot = get_active_slot(object)?;
            slot.image.as_ref().map(|image| CanvasImageData {
                image,
                image_user: slot.image_user,
            })
        }
        PAINT_CANVAS_SOURCE_IMAGE => settings.canvas.as_ref().map(|image| CanvasImageData {
            image,
            image_user: ImageUser::default(),
        }),
        _ => None,
    }
}

/// Name of the UV map painting uses, if it exists on the mesh.
pub fn paint_canvas_uvmap_name_get<'a>(
    settings: &ImagePaintSettings,
    object: &'a Object,
) -> Option<&'a str> {
    match settings.mode {
        PAINT_CANVAS_SOURCE_IMAGE => {
            if object.object_type != OB_MESH {
                return None;
            }
            let mesh = object.mesh.as_ref()?;
            let name = mesh.active_uv_map_name()?;
            mesh.has_uv_map_attribute(name).then_some(name)
        }
        PAINT_CANVAS_SOURCE_MATERIAL => {
            let slot = get_active_slot(object)?;
            if object.object_type != OB_MESH {
                return None;
            }
            let uv_name = slot.uv_name.as_deref()?;
            let mesh = object.mesh.as_ref()?;
            mesh.has_uv_map_attribute(uv_name).then_some(uv_name)
        }
        _ => None,
    }
}

/// Cache key capturing UV map, seam margin and per-tile resolutions.
/// A mask brush keys on the stencil image instead of the canvas.
pub fn paint_canvas_key_get(settings: &ImagePaintSettings, object: &Object) -> String {
    let mut key = format!(
        "UV_MAP:{}",
        paint_canvas_uvmap_name_get(settings, object).unwrap_or("")
    );
    let is_mask_brush = settings
        .brush
        .is_some_and(|b| b.image_brush_type == IMAGE_PAINT_BRUSH_TYPE_MASK);
    let image = if is_mask_brush {
        settings.stencil.as_ref()
    } else {
        paint_canvas_image_get(settings, object).map(|data| data.image)
    };
    if let Some(image) = image {
        key.push_str(&format!(",SEAM_MARGIN:{}", image.seam_margin));
        for tile in &image.tiles {
            if let Some((x, y)) = tile.size {
                key.push_str(&format!(",TILE_{}({},{})", tile.tile_number, x, y));
            }
        }
    }
    key
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(name: &str) -> Image {
        Image {
            name: name.into(),
            seam_margin: 4,
            tiles: vec![ImageTile {
                tile_number: 1001,
                size: Some((512, 256)),
            }],
        }
    }

    fn mesh_object() -> Object {
        Object {
            object_type: OB_MESH,
            active_material_slot: 1,
            materials: vec![Some(Material {
                texpaint_slots: vec![TexPaintSlot {
                    image: Some(image("canvas")),
                    image_user: ImageUser::default(),
                    uv_name: Some("UVMap".into()),
                }],
                paint_active_slot: 0,
            })],
            mesh: Some(Mesh {
                uv_map_names: vec!["UVMap".into()],
                active_uv_map: Some("UVMap".into()),
            }),
        }
    }

    #[test]
    fn material_canvas_and_uv() {
        let settings = ImagePaintSettings::default();
        let object = mesh_object();
        let data = paint_canvas_image_get(&settings, &object).expect("canvas");
        assert_eq!(data.image.name, "canvas");
        assert_eq!(paint_canvas_uvmap_name_get(&settings, &object), Some("UVMap"));
        assert_eq!(
            paint_canvas_key_get(&settings, &object),
            "UV_MAP:UVMap,SEAM_MARGIN:4,TILE_1001(512,256)"
        );
    }

    #[test]
    fn image_canvas_and_missing_uv() {
        let mut object = mesh_object();
        object.mesh.as_mut().unwrap().uv_map_names.clear();
        let settings = ImagePaintSettings {
            mode: PAINT_CANVAS_SOURCE_IMAGE,
            canvas: Some(image("direct")),
            ..Default::default()
        };
        assert_eq!(
            paint_canvas_image_get(&settings, &object).map(|d| d.image.name.as_str()),
            Some("direct")
        );
        assert_eq!(paint_canvas_uvmap_name_get(&settings, &object), None);
    }

    #[test]
    fn mask_brush_keys_on_stencil() {
        let object = mesh_object();
        let settings = ImagePaintSettings {
            brush: Some(Brush {
                image_brush_type: IMAGE_PAINT_BRUSH_TYPE_MASK,
            }),
            stencil: Some(image("stencil")),
            ..Default::default()
        };
        assert!(paint_canvas_key_get(&settings, &object).contains("SEAM_MARGIN:4"));
    }

    #[test]
    fn out_of_range_slot_is_none() {
        let mut object = mesh_object();
        object.materials[0].as_mut().unwrap().paint_active_slot = 5;
        let settings = ImagePaintSettings::default();
        assert!(paint_canvas_image_get(&settings, &object).is_none());
    }
}
