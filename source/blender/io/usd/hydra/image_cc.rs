//! Hydra image caching: generated/packed/unsupported images are written or unpacked into the image cache; supported files pass through.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/hydra/image.cc";
pub const ORIGINAL_LINES: u32 = 109;
pub const STATUS: &str = "written-partial: imbuf save/unpack and Hio registry modeled as callbacks and an extension list";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageSource { Generated, Packed, File }

#[derive(Debug, Clone, Default)]
pub struct Image {
    pub id_name: String,
    pub source: ImageSource,
    pub filepath: String,
    pub packed_filepaths: Vec<String>,
}
impl Default for ImageSource { fn default() -> Self { Self::File } }

pub const SUPPORTED_IMAGE_EXTENSIONS: &[&str] = &[
    ".png", ".jpg", ".jpeg", ".exr", ".hdr", ".tif", ".tiff", ".bmp", ".tga",
];

pub fn is_supported_image_file(path: &str) -> bool {
    let lower = path.to_lowercase();
    SUPPORTED_IMAGE_EXTENSIONS.iter().any(|ext| lower.ends_with(ext))
}

fn path_extension(name: &str) -> String {
    match name.rfind('.') {
        Some(dot) => name[dot..].to_string(),
        None => String::new(),
    }
}

pub struct ImageCache<'a> {
    pub cache_dir: String,
    pub exists: &'a dyn Fn(&str) -> bool,
    pub save_image: &'a dyn Fn(&Image, &str) -> bool,
    pub unpack_packed: &'a dyn Fn(&str, &str) -> Option<String>,
    pub log: Vec<String>,
}

impl ImageCache<'_> {
    fn cache_image_file(&mut self, image: &Image, check_exist: bool) -> String {
        let mut extension = path_extension(&image.id_name);
        if !is_supported_image_file(&image.id_name) {
            extension = ".png".to_string();
        }
        let file_name = format!("img_{:p}{}", image as *const Image, extension);
        let file_path = format!("{}/{file_name}", self.cache_dir);
        if check_exist && (self.exists)(&file_path) {
            return file_path;
        }
        if (self.save_image)(image, &file_path) {
            self.log.push(format!("{} -> {file_path}", image.id_name));
            file_path
        } else {
            self.log.push(format!("Can't save {file_path}"));
            String::new()
        }
    }

    pub fn cache_or_get_image_file(&mut self, image: &Image) -> String {
        let mut file_path = String::new();
        let mut do_check_extension = false;
        match image.source {
            ImageSource::Generated => {
                file_path = self.cache_image_file(image, false);
            }
            ImageSource::Packed if !image.packed_filepaths.is_empty() => {
                do_check_extension = true;
                let subfolder = format!("unpack_{:p}", image as *const Image);
                for packed in &image.packed_filepaths {
                    let base = packed.rsplit('/').next().unwrap_or(packed);
                    let path = format!("{}/{subfolder}/{base}", self.cache_dir);
                    if let Some(cached) = (self.unpack_packed)(packed, &path) {
                        // Take the first successfully unpacked image.
                        if file_path.is_empty() {
                            file_path = cached;
                        }
                    }
                }
            }
            _ => {
                do_check_extension = true;
                file_path = image.filepath.clone();
            }
        }
        if do_check_extension && !is_supported_image_file(&file_path) {
            file_path = self.cache_image_file(image, true);
        }
        self.log.push(format!("{} -> {file_path}", image.id_name));
        file_path
    }
}
