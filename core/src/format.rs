use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Format {
    Jpeg,
    Png,
    Gif,
    WebP,
    Bmp,
    Tiff,
    Avif,
    Heic,
    Svg,
}

impl Format {
    pub fn from_path(path: &Path) -> Option<Format> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        Some(match ext.as_str() {
            "jpg" | "jpeg" => Format::Jpeg,
            "png" => Format::Png,
            "gif" => Format::Gif,
            "webp" => Format::WebP,
            "bmp" => Format::Bmp,
            "tif" | "tiff" => Format::Tiff,
            "avif" => Format::Avif,
            "heic" | "heif" => Format::Heic,
            "svg" => Format::Svg,
            _ => return None,
        })
    }

    pub fn is_library_format(self) -> bool {
        !matches!(self, Format::Avif | Format::Heic | Format::Svg)
    }

    pub fn is_viewer_format(self) -> bool {
        true
    }
}
