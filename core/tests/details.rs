use chrono::NaiveDate;
use image::{codecs::jpeg::JpegEncoder, ExtendedColorType, ImageEncoder};
use nexonix_photos_core::details::read;
use std::path::PathBuf;

fn tmp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nexonix-details-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

fn jpeg(w: u32, h: u32) -> Vec<u8> {
    let mut out = Vec::new();
    JpegEncoder::new(&mut out)
        .write_image(
            &vec![128u8; (w * h * 3) as usize],
            w,
            h,
            ExtendedColorType::Rgb8,
        )
        .unwrap();
    out
}

fn ascii_entry(tag: u16, value: &str, data_offset: u32, data: &mut Vec<u8>) -> [u8; 12] {
    let mut bytes = value.as_bytes().to_vec();
    bytes.push(0);
    let mut e = [0u8; 12];
    e[0..2].copy_from_slice(&tag.to_be_bytes());
    e[2..4].copy_from_slice(&2u16.to_be_bytes());
    e[4..8].copy_from_slice(&(bytes.len() as u32).to_be_bytes());
    e[8..12].copy_from_slice(&(data_offset + data.len() as u32).to_be_bytes());
    data.extend(bytes);
    e
}

fn with_exif(jpeg: Vec<u8>, orientation: Option<u16>, date: Option<&str>, make: &str) -> Vec<u8> {
    // Big-endian TIFF: IFD0 (Make, Orientation, ExifIFD pointer) and the Exif IFD (DateTimeOriginal).
    let ifd0_count = 2 + u16::from(orientation.is_some()) + u16::from(date.is_some());
    let ifd0_len = 2 + ifd0_count as u32 * 12 + 4;
    let exif_ifd_off = 8 + ifd0_len;
    let exif_ifd_len = if date.is_some() { 2 + 12 + 4 } else { 0 };
    let data_off = exif_ifd_off + exif_ifd_len;
    let mut data = Vec::new();

    let mut entries: Vec<[u8; 12]> = vec![ascii_entry(0x010F, make, data_off, &mut data)];
    entries.push(ascii_entry(0x0110, "Model 1", data_off, &mut data));
    if let Some(o) = orientation {
        let mut e = [0u8; 12];
        e[0..2].copy_from_slice(&0x0112u16.to_be_bytes());
        e[2..4].copy_from_slice(&3u16.to_be_bytes());
        e[4..8].copy_from_slice(&1u32.to_be_bytes());
        e[8..10].copy_from_slice(&o.to_be_bytes());
        entries.push(e);
    }
    if date.is_some() {
        let mut e = [0u8; 12];
        e[0..2].copy_from_slice(&0x8769u16.to_be_bytes());
        e[2..4].copy_from_slice(&4u16.to_be_bytes());
        e[4..8].copy_from_slice(&1u32.to_be_bytes());
        e[8..12].copy_from_slice(&exif_ifd_off.to_be_bytes());
        entries.push(e);
    }
    entries.sort_by_key(|e| u16::from_be_bytes([e[0], e[1]]));
    let ifd0_entries = entries.len() as u16;

    let mut tiff = b"MM\0\x2A\0\0\0\x08".to_vec();
    tiff.extend(ifd0_entries.to_be_bytes());
    entries.iter().for_each(|e| tiff.extend(e));
    tiff.extend([0u8; 4]);
    if let Some(d) = date {
        let e = ascii_entry(0x9003, d, data_off, &mut data);
        tiff.extend(1u16.to_be_bytes());
        tiff.extend(e);
        tiff.extend([0u8; 4]);
    }
    tiff.extend(data);

    let mut app1 = b"Exif\0\0".to_vec();
    app1.extend(tiff);
    let mut out = jpeg[..2].to_vec();
    out.extend([0xFF, 0xE1]);
    out.extend((app1.len() as u16 + 2).to_be_bytes());
    out.extend(app1);
    out.extend(&jpeg[2..]);
    out
}

#[test]
fn jpeg_with_exif_date() {
    let p = tmp("exif.jpg");
    std::fs::write(
        &p,
        with_exif(jpeg(8, 4), None, Some("2021:03:04 05:06:07"), "Acme"),
    )
    .unwrap();
    let d = read(&p).unwrap();
    assert_eq!(
        d.date_taken,
        NaiveDate::from_ymd_opt(2021, 3, 4)
            .unwrap()
            .and_hms_opt(5, 6, 7)
            .unwrap()
    );
    assert_eq!((d.width, d.height), (Some(8), Some(4)));
    assert_eq!(d.camera_make.as_deref(), Some("Acme"));
    assert_eq!(d.camera_model.as_deref(), Some("Model 1"));
    assert_eq!(d.file_size, std::fs::metadata(&p).unwrap().len());
}

#[test]
fn rotated_orientation_swaps_size() {
    let p = tmp("rot.jpg");
    std::fs::write(&p, with_exif(jpeg(8, 4), Some(6), None, "Acme")).unwrap();
    let d = read(&p).unwrap();
    assert_eq!((d.width, d.height), (Some(4), Some(8)));
}

#[test]
fn jpeg_without_exif_uses_modification_time() {
    let p = tmp("plain.jpg");
    std::fs::write(&p, jpeg(8, 4)).unwrap();
    let d = read(&p).unwrap();
    let modified =
        chrono::DateTime::<chrono::Local>::from(std::fs::metadata(&p).unwrap().modified().unwrap());
    assert_eq!(d.date_taken, modified.naive_local());
    assert_eq!(d.camera_make, None);
}

#[test]
fn exif_without_date_uses_modification_time() {
    let p = tmp("nodate.jpg");
    std::fs::write(&p, with_exif(jpeg(8, 4), None, None, "Acme")).unwrap();
    let d = read(&p).unwrap();
    let modified =
        chrono::DateTime::<chrono::Local>::from(std::fs::metadata(&p).unwrap().modified().unwrap());
    assert_eq!(d.date_taken, modified.naive_local());
}

#[test]
fn png_returns_size() {
    let p = tmp("a.png");
    image::RgbImage::new(5, 3).save(&p).unwrap();
    let d = read(&p).unwrap();
    assert_eq!((d.width, d.height), (Some(5), Some(3)));
}

#[test]
fn text_file_named_jpg_is_an_error() {
    let p = tmp("fake.jpg");
    std::fs::write(&p, "just some text").unwrap();
    assert!(read(&p).is_err());
}

#[test]
fn rows_leave_out_missing_values() {
    use nexonix_photos_core::details::Details;
    let date = NaiveDate::from_ymd_opt(2024, 5, 6)
        .unwrap()
        .and_hms_opt(7, 8, 9)
        .unwrap();
    let mut d = Details {
        date_taken: date,
        width: Some(4000),
        height: Some(3000),
        file_size: 2_500_000,
        camera_make: Some("Canon".into()),
        camera_model: Some("Canon EOS 5D".into()),
    };
    let rows = d.rows();
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0], ("Date taken", "2024-05-06 07:08".to_string()));
    assert_eq!(rows[1], ("Size", "2.5 MB".to_string()));
    assert_eq!(rows[2], ("Resolution", "4000 × 3000".to_string()));
    assert_eq!(rows[3], ("Camera", "Canon EOS 5D".to_string()));

    d.camera_make = None;
    d.camera_model = None;
    d.width = None;
    d.file_size = 512;
    let rows = d.rows();
    assert_eq!(
        rows.iter().map(|r| r.0).collect::<Vec<_>>(),
        ["Date taken", "Size"]
    );
    assert_eq!(rows[1].1, "512 B");
}
