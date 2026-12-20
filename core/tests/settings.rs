use nexonix_photos_core::settings::Settings;
use std::path::PathBuf;

fn dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nexonix-settings-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn file(base: &std::path::Path) -> PathBuf {
    base.join("nexonix/photos/settings.json")
}

#[test]
fn missing_file_gives_defaults() {
    let d = dir("missing");
    let s = Settings::load(&d);
    assert_eq!(s, Settings::default());
    assert_eq!(
        s.sources,
        dirs::picture_dir().into_iter().collect::<Vec<_>>()
    );
    assert!(s.exclusions.is_empty());
}

#[test]
fn round_trip() {
    let d = dir("round");
    let s = Settings {
        sources: vec![PathBuf::from("/a"), PathBuf::from("/b")],
        exclusions: vec![PathBuf::from("/a/skip")],
    };
    s.save(&d).unwrap();
    assert_eq!(Settings::load(&d), s);
    assert!(!file(&d).with_extension("json.tmp").exists());
    s.save(&d).unwrap();
    assert_eq!(Settings::load(&d), s);
}

#[test]
fn corrupt_file_gives_defaults() {
    let d = dir("corrupt");
    std::fs::create_dir_all(file(&d).parent().unwrap()).unwrap();
    std::fs::write(file(&d), b"{ not json").unwrap();
    assert_eq!(Settings::load(&d), Settings::default());
}

#[test]
fn missing_field_uses_default() {
    let d = dir("partial");
    std::fs::create_dir_all(file(&d).parent().unwrap()).unwrap();
    std::fs::write(file(&d), br#"{"exclusions":["/x"]}"#).unwrap();
    let s = Settings::load(&d);
    assert_eq!(s.exclusions, vec![PathBuf::from("/x")]);
    assert_eq!(s.sources, Settings::default().sources);
}
