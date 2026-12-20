use nexonix_photos_core::format::Format;
use std::path::Path;

fn classify(p: &str) -> Option<Format> {
    Format::from_path(Path::new(p))
}

#[test]
fn extensions_are_case_insensitive() {
    assert_eq!(classify("A.JPG"), Some(Format::Jpeg));
    assert_eq!(classify("a.jpeg"), Some(Format::Jpeg));
    assert_eq!(classify("b.webp"), Some(Format::WebP));
    assert_eq!(classify("x.TIF"), Some(Format::Tiff));
    assert_eq!(classify("x.tiff"), Some(Format::Tiff));
    assert_eq!(classify("c.heic"), Some(Format::Heic));
    assert_eq!(classify("c.HEIF"), Some(Format::Heic));
    assert_eq!(classify("d/e.avif"), Some(Format::Avif));
    assert_eq!(classify("v.svg"), Some(Format::Svg));
}

#[test]
fn unknown_files_are_not_photos() {
    assert_eq!(classify("d.txt"), None);
    assert_eq!(classify("e"), None);
    assert_eq!(classify("f.cr2"), None);
    assert_eq!(classify(".jpg"), None);
}

#[test]
fn library_excludes_heic_avif_svg() {
    for p in ["a.jpg", "a.png", "a.gif", "a.webp", "a.bmp", "a.tiff"] {
        assert!(classify(p).unwrap().is_library_format(), "{p}");
    }
    for p in ["a.heic", "a.avif", "a.svg"] {
        assert!(!classify(p).unwrap().is_library_format(), "{p}");
    }
}

#[test]
fn viewer_accepts_all() {
    for p in ["a.jpg", "a.heic", "a.avif", "a.svg", "a.tif"] {
        assert!(classify(p).unwrap().is_viewer_format(), "{p}");
    }
}
