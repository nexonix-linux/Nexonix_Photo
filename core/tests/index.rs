use image::{codecs::jpeg::JpegEncoder, ExtendedColorType, ImageEncoder};
use nexonix_photos_core::index::Index;
use nexonix_photos_core::settings::Settings;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

struct Tree(PathBuf);

impl Tree {
    fn new(name: &str) -> Tree {
        let dir =
            std::env::temp_dir().join(format!("nexonix-index-{}-{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Tree(dir)
    }

    fn settings(&self, exclusions: &[&str]) -> Settings {
        Settings {
            sources: vec![self.0.join("photos")],
            exclusions: exclusions
                .iter()
                .map(|e| self.0.join("photos").join(e))
                .collect(),
        }
    }

    fn image(&self, rel: &str, side: u32, shade: u8, age_secs: u64) -> PathBuf {
        let path = self.0.join("photos").join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut out = Vec::new();
        JpegEncoder::new(&mut out)
            .write_image(
                &vec![shade; (side * side * 3) as usize],
                side,
                side,
                ExtendedColorType::Rgb8,
            )
            .unwrap();
        fs::write(&path, out).unwrap();
        let time = SystemTime::now() - Duration::from_secs(age_secs);
        fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(time)
            .unwrap();
        path
    }

    fn index(&self) -> Index {
        Index::open(&self.0.join("cache").join("index.db")).unwrap()
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn names(index: &Index) -> Vec<String> {
    index
        .photos()
        .unwrap()
        .iter()
        .map(|p| p.path.file_name().unwrap().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn first_scan_lists_newest_first_and_second_reads_nothing() {
    let tree = Tree::new("first");
    tree.image("old.jpg", 80, 10, 5000);
    tree.image("new.jpg", 80, 20, 100);
    tree.image("sub/mid.jpg", 80, 30, 2000);
    let mut index = tree.index();
    let mut progress = Vec::new();
    assert_eq!(
        index
            .scan(&tree.settings(&[]), |n| progress.push(n))
            .unwrap(),
        3
    );
    assert_eq!(progress, vec![1, 2, 3]);
    assert_eq!(names(&index), ["new.jpg", "mid.jpg", "old.jpg"]);
    let photo = &index.photos().unwrap()[2];
    assert_eq!(
        (photo.width, photo.height, photo.folder.clone()),
        (80, 80, tree.0.join("photos"))
    );
    assert_eq!(index.scan(&tree.settings(&[]), |_| {}).unwrap(), 0);
}

#[test]
fn ties_are_ordered_by_path() {
    let tree = Tree::new("ties");
    let a = tree.image("b.jpg", 80, 10, 100);
    let b = tree.image("a.jpg", 80, 10, 100);
    let time = fs::metadata(&a).unwrap().modified().unwrap();
    fs::File::options()
        .write(true)
        .open(&b)
        .unwrap()
        .set_modified(time)
        .unwrap();
    let mut index = tree.index();
    index.scan(&tree.settings(&[]), |_| {}).unwrap();
    assert_eq!(names(&index), ["a.jpg", "b.jpg"]);
}

#[test]
fn added_changed_and_deleted_files_are_picked_up() {
    let tree = Tree::new("changes");
    let keep = tree.image("keep.jpg", 80, 10, 3000);
    let gone = tree.image("gone.jpg", 80, 20, 2000);
    let mut index = tree.index();
    let settings = tree.settings(&[]);
    index.scan(&settings, |_| {}).unwrap();

    tree.image("added.jpg", 80, 30, 100);
    fs::remove_file(&gone).unwrap();
    tree.image("keep.jpg", 100, 99, 1000);
    assert_eq!(index.scan(&settings, |_| {}).unwrap(), 2);
    assert_eq!(names(&index), ["added.jpg", "keep.jpg"]);
    let kept = index
        .photos()
        .unwrap()
        .into_iter()
        .find(|p| p.path == keep)
        .unwrap();
    assert_eq!(kept.width, 100);
}

#[test]
fn exclusions_hidden_folders_and_other_files_are_skipped() {
    let tree = Tree::new("skips");
    tree.image("shown.jpg", 80, 10, 100);
    tree.image("skip/excluded.jpg", 80, 10, 100);
    tree.image(".hidden/secret.jpg", 80, 10, 100);
    tree.image("a/.cache/thumb.jpg", 80, 10, 100);
    fs::write(tree.0.join("photos").join("notes.txt"), "text").unwrap();
    let mut index = tree.index();
    index.scan(&tree.settings(&["skip"]), |_| {}).unwrap();
    assert_eq!(names(&index), ["shown.jpg"]);

    index.scan(&tree.settings(&[]), |_| {}).unwrap();
    assert_eq!(names(&index), ["shown.jpg", "excluded.jpg"]);
    index.scan(&tree.settings(&["skip"]), |_| {}).unwrap();
    assert_eq!(names(&index), ["shown.jpg"]);
}

#[test]
fn tiny_images_are_left_out() {
    let tree = Tree::new("tiny");
    tree.image("icon.jpg", 32, 10, 100);
    tree.image("edge.jpg", 64, 10, 200);
    let mut index = tree.index();
    index.scan(&tree.settings(&[]), |_| {}).unwrap();
    assert_eq!(names(&index), ["edge.jpg"]);
}

#[test]
fn remove_deletes_one_row() {
    let tree = Tree::new("remove");
    let a = tree.image("a.jpg", 80, 10, 100);
    tree.image("b.jpg", 80, 10, 200);
    let mut index = tree.index();
    index.scan(&tree.settings(&[]), |_| {}).unwrap();
    index.remove(&a).unwrap();
    assert_eq!(names(&index), ["b.jpg"]);
}

#[test]
fn a_broken_or_foreign_database_is_recreated() {
    let tree = Tree::new("broken");
    tree.image("a.jpg", 80, 10, 100);
    let db: &Path = &tree.0.join("cache").join("index.db");
    fs::create_dir_all(db.parent().unwrap()).unwrap();
    fs::write(db, "this is not a database, just text").unwrap();
    let mut index = Index::open(db).unwrap();
    assert!(index.photos().unwrap().is_empty());
    index.scan(&tree.settings(&[]), |_| {}).unwrap();
    drop(index);

    rusqlite_set_version(db, 99);
    let index = Index::open(db).unwrap();
    assert!(index.photos().unwrap().is_empty());
}

fn rusqlite_set_version(db: &Path, version: i32) {
    let conn = rusqlite::Connection::open(db).unwrap();
    conn.execute_batch(&format!("PRAGMA user_version = {version}"))
        .unwrap();
}
