use crate::format::Format;
use chrono::{DateTime, Local, NaiveDateTime};
use exif::{In, Reader, Tag, Value};
use image::ImageReader;
use std::fs::File;
use std::io::{self, BufReader};
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Details {
    pub date_taken: NaiveDateTime,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub file_size: u64,
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
}

pub fn read(path: &Path) -> io::Result<Details> {
    let meta = std::fs::metadata(path)?;
    let exif = File::open(path).ok().and_then(|f| {
        Reader::new()
            .read_from_container(&mut BufReader::new(f))
            .ok()
    });

    let text = |tag| {
        let field = exif.as_ref()?.get_field(tag, In::PRIMARY)?;
        match &field.value {
            Value::Ascii(parts) => {
                let s = String::from_utf8_lossy(parts.first()?).trim().to_string();
                (!s.is_empty()).then_some(s)
            }
            _ => None,
        }
    };

    let date_taken = text(Tag::DateTimeOriginal)
        .and_then(|s| NaiveDateTime::parse_from_str(&s, "%Y:%m:%d %H:%M:%S").ok())
        .or_else(|| {
            let modified = meta.modified().ok()?;
            Some(DateTime::<Local>::from(modified).naive_local())
        })
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "no date for the file"))?;

    let (mut width, mut height) = match ImageReader::open(path)?
        .with_guessed_format()?
        .into_dimensions()
    {
        Ok((w, h)) => (Some(w), Some(h)),
        Err(_) if Format::from_path(path).is_some_and(|f| !f.is_library_format()) => (None, None),
        Err(e) => return Err(io::Error::new(io::ErrorKind::InvalidData, e)),
    };

    let orientation = exif.as_ref().and_then(|e| {
        e.get_field(Tag::Orientation, In::PRIMARY)?
            .value
            .get_uint(0)
    });
    if matches!(orientation, Some(5..=8)) {
        std::mem::swap(&mut width, &mut height);
    }

    Ok(Details {
        date_taken,
        width,
        height,
        file_size: meta.len(),
        camera_make: text(Tag::Make),
        camera_model: text(Tag::Model),
    })
}

impl Details {
    pub fn rows(&self) -> Vec<(&'static str, String)> {
        let camera = match (&self.camera_make, &self.camera_model) {
            (Some(make), Some(model)) if model.starts_with(make.as_str()) => Some(model.clone()),
            (Some(make), Some(model)) => Some(format!("{make} {model}")),
            (Some(one), None) | (None, Some(one)) => Some(one.clone()),
            (None, None) => None,
        };
        let resolution = self
            .width
            .zip(self.height)
            .map(|(w, h)| format!("{w} × {h}"));
        [
            Some((
                "Date taken",
                self.date_taken.format("%Y-%m-%d %H:%M").to_string(),
            )),
            Some(("Size", file_size(self.file_size))),
            resolution.map(|r| ("Resolution", r)),
            camera.map(|c| ("Camera", c)),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

fn file_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if bytes < 1000 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64 / 1000.0;
    let mut unit = 0;
    while value >= 1000.0 && unit < UNITS.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}
