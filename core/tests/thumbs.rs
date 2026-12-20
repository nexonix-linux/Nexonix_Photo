use image::{codecs::jpeg::JpegEncoder, ExtendedColorType, ImageEncoder, RgbImage, RgbaImage};
use nexonix_photos_core::thumbs::thumbnail;
use std::path::{Path, PathBuf};

fn dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nexonix-thumbs-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn half_red_half_blue(w: u32, h: u32) -> RgbImage {
    RgbImage::from_fn(w, h, |x, _| {
        if x < w / 2 {
            image::Rgb([255, 0, 0])
        } else {
            image::Rgb([0, 0, 255])
        }
    })
}

fn jpeg(img: &RgbImage, orientation: Option<u16>) -> Vec<u8> {
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, 95)
        .write_image(
            img.as_raw(),
            img.width(),
            img.height(),
            ExtendedColorType::Rgb8,
        )
        .unwrap();
    let Some(o) = orientation else { return out };
    let mut tiff = b"MM\0\x2A\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01".to_vec();
    tiff.extend(o.to_be_bytes());
    tiff.extend([0u8; 2 + 4]);
    let mut app1 = b"Exif\0\0".to_vec();
    app1.extend(tiff);
    let mut file = out[..2].to_vec();
    file.extend([0xFF, 0xE1]);
    file.extend((app1.len() as u16 + 2).to_be_bytes());
    file.extend(app1);
    file.extend(&out[2..]);
    file
}

fn write(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, bytes).unwrap();
    p
}

#[test]
fn longest_side_is_256_and_ratio_kept() {
    let d = dir("size");
    let src = write(&d, "wide.jpg", &jpeg(&half_red_half_blue(1000, 500), None));
    let thumb = thumbnail(&d.join("cache"), &src).unwrap();
    assert_eq!(thumb.extension().unwrap(), "jpg");
    assert_eq!(image::image_dimensions(&thumb).unwrap(), (256, 128));
}

#[test]
fn exif_orientation_is_applied() {
    let d = dir("orient");
    let src = write(&d, "rot.jpg", &jpeg(&half_red_half_blue(600, 300), Some(6)));
    let thumb = thumbnail(&d.join("cache"), &src).unwrap();
    let img = image::open(&thumb).unwrap().to_rgb8();
    assert_eq!(img.dimensions(), (128, 256));
    let top = img.get_pixel(64, 20);
    let bottom = img.get_pixel(64, 235);
    assert!(
        top[0] > 200 && top[2] < 60,
        "left half must end up on top: {top:?}"
    );
    assert!(
        bottom[2] > 200 && bottom[0] < 60,
        "right half must end up at the bottom: {bottom:?}"
    );
}

#[test]
fn image_with_alpha_gives_png() {
    let d = dir("alpha");
    let src = d.join("a.png");
    RgbaImage::from_pixel(512, 512, image::Rgba([1, 2, 3, 100]))
        .save(&src)
        .unwrap();
    let thumb = thumbnail(&d.join("cache"), &src).unwrap();
    assert_eq!(thumb.extension().unwrap(), "png");
    assert_eq!(image::image_dimensions(&thumb).unwrap(), (256, 256));
    assert!(image::open(&thumb).unwrap().color().has_alpha());
}

#[test]
fn existing_thumbnail_is_reused_not_rewritten() {
    let d = dir("reuse");
    let cache = d.join("cache");
    let src = write(&d, "a.jpg", &jpeg(&half_red_half_blue(300, 300), None));
    let first = thumbnail(&cache, &src).unwrap();
    std::fs::write(&first, b"marker").unwrap();
    let second = thumbnail(&cache, &src).unwrap();
    assert_eq!(first, second);
    assert_eq!(std::fs::read(&second).unwrap(), b"marker");
}

#[test]
fn changed_source_gets_a_new_thumbnail() {
    let d = dir("changed");
    let cache = d.join("cache");
    let src = write(&d, "a.jpg", &jpeg(&half_red_half_blue(300, 300), None));
    let first = thumbnail(&cache, &src).unwrap();
    write(&d, "a.jpg", &jpeg(&half_red_half_blue(400, 400), None));
    let second = thumbnail(&cache, &src).unwrap();
    assert_ne!(first, second);
    assert_eq!(image::image_dimensions(&second).unwrap(), (256, 256));
}

#[test]
fn unreadable_and_non_library_files_are_errors() {
    let d = dir("errors");
    let cache = d.join("cache");
    let broken = write(&d, "broken.jpg", b"not an image");
    let svg = write(&d, "a.svg", b"<svg/>");
    let text = write(&d, "a.txt", b"hello");
    assert!(thumbnail(&cache, &broken).is_err());
    assert!(thumbnail(&cache, &svg).is_err());
    assert!(thumbnail(&cache, &text).is_err());
    assert!(thumbnail(&cache, &d.join("missing.jpg")).is_err());
}
