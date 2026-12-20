use crate::format::Format;
use std::io;
use std::path::{Path, PathBuf};

pub fn list_folder(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let hidden = entry.file_name().to_string_lossy().starts_with('.');
        let viewable = Format::from_path(&path).is_some_and(Format::is_viewer_format);
        if !hidden && viewable && entry.file_type()?.is_file() {
            files.push(path);
        }
    }
    files.sort_by(|a, b| natord::compare_ignore_case(&name(a), &name(b)));
    Ok(files)
}

pub fn position(list: &[PathBuf], path: &Path) -> Option<usize> {
    list.iter().position(|p| p == path)
}

fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

pub fn step(len: usize, index: usize, forward: bool) -> Option<usize> {
    let next = if forward {
        index.checked_add(1)
    } else {
        index.checked_sub(1)
    };
    next.filter(|&i| i < len)
}
