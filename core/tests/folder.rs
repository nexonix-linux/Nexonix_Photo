use nexonix_photos_core::folder::{list_folder, position, step};
use std::path::PathBuf;

fn dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nexonix-folder-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn names(list: &[PathBuf]) -> Vec<String> {
    list.iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn sorts_naturally_ignoring_case() {
    let d = dir("order");
    for n in ["img10.jpg", "img2.jpg", "IMG1.png", "b.PNG"] {
        std::fs::write(d.join(n), b"x").unwrap();
    }
    assert_eq!(
        names(&list_folder(&d).unwrap()),
        ["b.PNG", "IMG1.png", "img2.jpg", "img10.jpg"]
    );
}

#[test]
fn skips_hidden_other_formats_and_subfolders() {
    let d = dir("filter");
    for n in [".hidden.jpg", "notes.txt", "a.jpg"] {
        std::fs::write(d.join(n), b"x").unwrap();
    }
    std::fs::create_dir(d.join("sub.jpg")).unwrap();
    std::fs::write(d.join("sub.jpg").join("deep.jpg"), b"x").unwrap();
    assert_eq!(names(&list_folder(&d).unwrap()), ["a.jpg"]);
}

#[test]
fn missing_folder_is_an_error() {
    let d = dir("missing").join("nope");
    assert!(list_folder(&d).is_err());
}

#[test]
fn finds_the_position() {
    let d = dir("pos");
    for n in ["a.jpg", "b.jpg"] {
        std::fs::write(d.join(n), b"x").unwrap();
    }
    let list = list_folder(&d).unwrap();
    assert_eq!(position(&list, &d.join("b.jpg")), Some(1));
    assert_eq!(position(&list, &d.join("c.jpg")), None);
}

#[test]
fn steps_stop_at_both_ends() {
    let d = dir("step");
    for n in ["a.jpg", "b.jpg", "c.jpg"] {
        std::fs::write(d.join(n), b"x").unwrap();
    }
    let len = list_folder(&d).unwrap().len();
    assert_eq!(step(len, 0, false), None);
    assert_eq!(step(len, 0, true), Some(1));
    assert_eq!(step(len, 1, true), Some(2));
    assert_eq!(step(len, 2, true), None);
    assert_eq!(step(len, 2, false), Some(1));
    assert_eq!(step(0, 0, true), None);
}
