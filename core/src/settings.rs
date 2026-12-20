use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub sources: Vec<PathBuf>,
    pub exclusions: Vec<PathBuf>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            sources: dirs::picture_dir().into_iter().collect(),
            exclusions: Vec::new(),
        }
    }
}

fn settings_file(base: &Path) -> PathBuf {
    base.join("nexonix").join("photos").join("settings.json")
}

impl Settings {
    pub fn load(base: &Path) -> Settings {
        fs::read(settings_file(base))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, base: &Path) -> io::Result<()> {
        let file = settings_file(base);
        fs::create_dir_all(file.parent().expect("settings file has a parent"))?;
        let temporary = file.with_extension("json.tmp");
        fs::write(&temporary, serde_json::to_vec_pretty(self)?)?;
        fs::rename(&temporary, &file)
    }
}
