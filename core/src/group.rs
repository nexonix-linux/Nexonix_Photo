use crate::index::Photo;
use chrono::NaiveDate;
use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayGroup {
    pub date: NaiveDate,
    pub range: Range<usize>,
}

pub fn group_by_day(photos: &[Photo]) -> Vec<DayGroup> {
    let mut groups: Vec<DayGroup> = Vec::new();
    for (i, photo) in photos.iter().enumerate() {
        let date = photo.date_taken.date();
        match groups.last_mut() {
            Some(group) if group.date == date => group.range.end = i + 1,
            _ => groups.push(DayGroup {
                date,
                range: i..i + 1,
            }),
        }
    }
    groups
}
