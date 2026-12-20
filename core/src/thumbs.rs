use crate::format::Format;
use image::{DynamicImage, ImageDecoder, ImageReader};
use std::io::{self, BufWriter};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

pub const THUMB_SIZE: u32 = 256;

fn invalid(e: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, e)
}

pub fn thumbnail(cache_dir: &Path, path: &Path) -> io::Result<PathBuf> {
    if !Format::from_path(path).is_some_and(Format::is_library_format) {
        return Err(invalid("not a library format"));
    }
    let meta = std::fs::metadata(path)?;
    let modified = meta
        .modified()?
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let mut hasher = blake3::Hasher::new();
    hasher.update(path.as_os_str().as_encoded_bytes());
    hasher.update(&modified.to_le_bytes());
    hasher.update(&meta.len().to_le_bytes());
    let name = hasher.finalize().to_hex();

    let jpg = cache_dir.join(format!("{name}.jpg"));
    if jpg.exists() {
        return Ok(jpg);
    }
    let png = cache_dir.join(format!("{name}.png"));
    if png.exists() {
        return Ok(png);
    }

    let mut decoder = ImageReader::open(path)?
        .with_guessed_format()?
        .into_decoder()
        .map_err(invalid)?;
    let orientation = decoder.orientation().map_err(invalid)?;
    let mut img = DynamicImage::from_decoder(decoder).map_err(invalid)?;
    img.apply_orientation(orientation);
    let img = img.thumbnail(THUMB_SIZE, THUMB_SIZE);

    std::fs::create_dir_all(cache_dir)?;
    let (target, img) = if img.color().has_alpha() {
        (png, img)
    } else {
        (jpg, DynamicImage::ImageRgb8(img.to_rgb8()))
    };
    let tmp = target.with_extension("tmp");
    let file = std::fs::File::create(&tmp)?;
    let result = img.write_to(
        &mut BufWriter::new(file),
        image::ImageFormat::from_path(&target).map_err(invalid)?,
    );
    if let Err(e) = result {
        let _ = std::fs::remove_file(&tmp);
        return Err(invalid(e));
    }
    std::fs::rename(&tmp, &target)?;
    Ok(target)
}
