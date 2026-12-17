//! Ad spots for own channels: the shared folder, priorities and settings
//! (/etc/dede-tv/ads.json, written by dede-admin-apply).
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Media folder of the spots (dede-virtual-sync reads the same name).
pub const FOLDER: &str = "werbung";
pub const DEFAULT_INTERVAL: u32 = 15;
pub const DEFAULT_PRIORITY: u8 = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub interval_min: u32,
    pub channels: Vec<String>,
    /// By file name without extension.
    pub priorities: BTreeMap<String, u8>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            interval_min: DEFAULT_INTERVAL,
            channels: Vec::new(),
            priorities: BTreeMap::new(),
        }
    }
}

pub fn read(path: &Path) -> Settings {
    let Ok(text) = fs::read_to_string(path) else {
        return Settings::default();
    };
    let Ok(v) = serde_json::from_str::<Value>(&text) else {
        return Settings::default();
    };
    Settings {
        interval_min: v["interval_min"]
            .as_u64()
            .filter(|n| (1..=360).contains(n))
            .map_or(DEFAULT_INTERVAL, |n| n as u32),
        channels: v["channels"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|c| c.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default(),
        priorities: v["priorities"]
            .as_object()
            .map(|o| {
                o.iter()
                    .filter_map(|(k, p)| {
                        p.as_u64()
                            .filter(|n| (1..=10).contains(n))
                            .map(|n| (k.clone(), n as u8))
                    })
                    .collect()
            })
            .unwrap_or_default(),
    }
}

/// The spots folder, created on first use (owned by the console).
pub fn dir(media_root: &Path) -> std::io::Result<PathBuf> {
    let dir = media_root.join(FOLDER);
    match fs::symlink_metadata(&dir) {
        Ok(meta) if meta.is_dir() => Ok(dir),
        Ok(_) => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "not a directory",
        )),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(&dir)?;
            Ok(dir)
        }
        Err(e) => Err(e),
    }
}

/// File name without its extension, as the priorities are keyed.
pub fn stem(name: &str) -> &str {
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_with_defaults_and_bounds() {
        let dir = std::env::temp_dir().join(format!("dede-ads-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ads.json");
        assert_eq!(read(&path), Settings::default());
        fs::write(
            &path,
            r#"{"interval_min":20,"channels":["Kino",3],"priorities":{"a":9,"b":11}}"#,
        )
        .unwrap();
        let s = read(&path);
        assert_eq!(
            (s.interval_min, s.channels.clone()),
            (20, vec!["Kino".to_string()])
        );
        assert_eq!(s.priorities.get("a"), Some(&9));
        assert_eq!(s.priorities.get("b"), None);
        assert_eq!(stem("Bäcker.final.mp4"), "Bäcker.final");
        let media = dir.join("media");
        fs::create_dir_all(&media).unwrap();
        assert_eq!(super::dir(&media).unwrap(), media.join(FOLDER));
        assert!(media.join(FOLDER).is_dir());
        fs::remove_dir_all(&dir).unwrap();
    }
}
