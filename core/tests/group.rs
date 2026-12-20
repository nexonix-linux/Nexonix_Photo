use chrono::{NaiveDate, NaiveDateTime};
use nexonix_photos_core::group::{group_by_day, DayGroup};
use nexonix_photos_core::index::Photo;
use std::path::PathBuf;

fn photo(taken: &str) -> Photo {
    Photo {
        path: PathBuf::from(taken),
        folder: PathBuf::new(),
        modified: 0,
        size: 0,
        date_taken: NaiveDateTime::parse_from_str(taken, "%Y-%m-%d %H:%M:%S").unwrap(),
        width: 100,
        height: 100,
    }
}

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

#[test]
fn empty_input_gives_no_groups() {
    assert!(group_by_day(&[]).is_empty());
}

#[test]
fn one_day_is_one_group() {
    let photos = [
        photo("2024-05-02 18:00:00"),
        photo("2024-05-02 09:30:00"),
        photo("2024-05-02 00:00:00"),
    ];
    assert_eq!(
        group_by_day(&photos),
        vec![DayGroup {
            date: day(2024, 5, 2),
            range: 0..3
        }]
    );
}

#[test]
fn several_days_split_in_order() {
    let photos = [
        photo("2024-05-03 10:00:00"),
        photo("2024-05-02 20:00:00"),
        photo("2024-05-02 08:00:00"),
        photo("2024-04-30 12:00:00"),
    ];
    assert_eq!(
        group_by_day(&photos),
        vec![
            DayGroup {
                date: day(2024, 5, 3),
                range: 0..1
            },
            DayGroup {
                date: day(2024, 5, 2),
                range: 1..3
            },
            DayGroup {
                date: day(2024, 4, 30),
                range: 3..4
            },
        ]
    );
}

#[test]
fn midnight_splits_days() {
    let photos = [
        photo("2024-12-31 23:59:59"),
        photo("2024-12-31 00:00:00"),
        photo("2024-12-30 23:59:59"),
        photo("2024-12-30 00:00:00"),
    ];
    assert_eq!(
        group_by_day(&photos),
        vec![
            DayGroup {
                date: day(2024, 12, 31),
                range: 0..2
            },
            DayGroup {
                date: day(2024, 12, 30),
                range: 2..4
            },
        ]
    );
}

#[test]
fn same_day_of_another_year_is_a_separate_group() {
    let photos = [photo("2024-05-02 10:00:00"), photo("2023-05-02 10:00:00")];
    assert_eq!(group_by_day(&photos).len(), 2);
}
