use crate::details;
use crate::format::Format;
use crate::settings::Settings;
use chrono::NaiveDateTime;
use rusqlite::{params, Connection};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use walkdir::WalkDir;

const SCHEMA_VERSION: i32 = 1;
const MIN_SIDE: u32 = 64;
const DATE_FORMAT: &str = "%Y-%m-%d %H:%M:%S";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Photo {
    pub path: PathBuf,
    pub folder: PathBuf,
    pub modified: i64,
    pub size: u64,
    pub date_taken: NaiveDateTime,
    pub width: u32,
    pub height: u32,
}

pub struct Index {
    db: Connection,
}

fn open_checked(path: &Path) -> rusqlite::Result<Connection> {
    let db = Connection::open(path)?;
    let version: i32 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version == 0 {
        db.execute_batch(&format!(
            "CREATE TABLE photos (
                path TEXT PRIMARY KEY,
                folder TEXT NOT NULL,
                modified INTEGER NOT NULL,
                size INTEGER NOT NULL,
                date_taken TEXT NOT NULL,
                width INTEGER NOT NULL,
                height INTEGER NOT NULL
            );
            PRAGMA user_version = {SCHEMA_VERSION};"
        ))?;
    } else if version != SCHEMA_VERSION {
        return Err(rusqlite::Error::InvalidQuery);
    }
    db.query_row("SELECT COUNT(*) FROM photos", [], |r| r.get::<_, i64>(0))?;
    Ok(db)
}

fn modified_nanos(meta: &std::fs::Metadata) -> i64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos() as i64)
}

impl Index {
    pub fn open(path: &Path) -> rusqlite::Result<Index> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let db = match open_checked(path) {
            Ok(db) => db,
            Err(_) => {
                let _ = std::fs::remove_file(path);
                open_checked(path)?
            }
        };
        Ok(Index { db })
    }

    /// Returns how many files were read (new or changed). `on_progress` gets the number of files looked at so far.
    pub fn scan(
        &mut self,
        settings: &Settings,
        mut on_progress: impl FnMut(usize),
    ) -> rusqlite::Result<usize> {
        let known: HashMap<String, (i64, u64)> = {
            let mut stmt = self.db.prepare("SELECT path, modified, size FROM photos")?;
            let rows = stmt.query_map([], |r| {
                Ok((r.get(0)?, (r.get(1)?, r.get::<_, i64>(2)? as u64)))
            })?;
            rows.collect::<rusqlite::Result<_>>()?
        };

        let tx = self.db.transaction()?;
        let mut seen = HashSet::new();
        let mut looked_at = 0;
        let mut read = 0;
        for source in &settings.sources {
            let walker = WalkDir::new(source)
                .follow_links(false)
                .into_iter()
                .filter_entry(|e| {
                    let hidden = e.depth() > 0
                        && e.file_type().is_dir()
                        && e.file_name().to_string_lossy().starts_with('.');
                    !hidden && !settings.exclusions.iter().any(|x| e.path().starts_with(x))
                });
            for entry in walker.flatten() {
                let path = entry.path();
                if !entry.file_type().is_file()
                    || !Format::from_path(path).is_some_and(Format::is_library_format)
                {
                    continue;
                }
                let key = path.to_string_lossy().into_owned();
                if !seen.insert(key.clone()) {
                    continue;
                }
                looked_at += 1;
                on_progress(looked_at);
                let Ok(meta) = entry.metadata() else { continue };
                let (modified, size) = (modified_nanos(&meta), meta.len());
                if known.get(&key) == Some(&(modified, size)) {
                    continue;
                }
                read += 1;
                let readable = details::read(path)
                    .ok()
                    .and_then(|d| Some((d.date_taken, d.width?, d.height?)))
                    .filter(|&(_, w, h)| w >= MIN_SIDE && h >= MIN_SIDE);
                match readable {
                    Some((date, width, height)) => {
                        tx.execute(
                            "INSERT OR REPLACE INTO photos VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                            params![
                                key,
                                path.parent().unwrap_or(Path::new("")).to_string_lossy(),
                                modified,
                                size as i64,
                                date.format(DATE_FORMAT).to_string(),
                                width,
                                height
                            ],
                        )?;
                    }
                    None => {
                        tx.execute("DELETE FROM photos WHERE path = ?1", [&key])?;
                    }
                }
            }
        }
        for path in known.keys().filter(|p| !seen.contains(*p)) {
            tx.execute("DELETE FROM photos WHERE path = ?1", [path])?;
        }
        tx.commit()?;
        Ok(read)
    }

    pub fn remove(&self, path: &Path) -> rusqlite::Result<()> {
        self.db.execute(
            "DELETE FROM photos WHERE path = ?1",
            [path.to_string_lossy()],
        )?;
        Ok(())
    }

    pub fn photos(&self) -> rusqlite::Result<Vec<Photo>> {
        let mut stmt = self.db.prepare(
            "SELECT path, folder, modified, size, date_taken, width, height FROM photos ORDER BY date_taken DESC, path ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            let date: String = r.get(4)?;
            Ok(Photo {
                path: PathBuf::from(r.get::<_, String>(0)?),
                folder: PathBuf::from(r.get::<_, String>(1)?),
                modified: r.get(2)?,
                size: r.get::<_, i64>(3)? as u64,
                date_taken: NaiveDateTime::parse_from_str(&date, DATE_FORMAT).unwrap_or_default(),
                width: r.get(5)?,
                height: r.get(6)?,
            })
        })?;
        rows.collect()
    }
}
