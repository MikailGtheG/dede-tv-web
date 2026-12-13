//! Prayer times (dede-prayer, dede-tv-os): the chosen place and the Ezan
//! switches, the stored times, the place lists of ezanvakti.emushaf.net and
//! the uploaded Ezan file.
use serde_json::Value;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const PRAYERS: [&str; 5] = ["imsak", "ogle", "ikindi", "aksam", "yatsi"];
pub const NAMES: [(&str, &str); 6] = [
    ("imsak", "İmsak"),
    ("gunes", "Güneş"),
    ("ogle", "Öğle"),
    ("ikindi", "İkindi"),
    ("aksam", "Akşam"),
    ("yatsi", "Yatsı"),
];
pub const MAX_EZAN_BYTES: u64 = 20 * 1024 * 1024;
const MAX_FILE: u64 = 2 * 1024 * 1024;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Config {
    pub place_id: String,
    pub place_name: String,
    pub ezan: [bool; 5],
}

fn read_json(path: &Path) -> Option<Value> {
    if fs::metadata(path).ok()?.len() > MAX_FILE {
        return None;
    }
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

pub fn read_config(path: &Path) -> Config {
    let Some(v) = read_json(path) else {
        return Config {
            ezan: [false, true, true, true, true],
            ..Config::default()
        };
    };
    let mut ezan = [false; 5];
    for (i, key) in PRAYERS.iter().enumerate() {
        ezan[i] = v["ezan"][key].as_bool().unwrap_or(false);
    }
    Config {
        place_id: v["place_id"].as_str().unwrap_or_default().to_string(),
        place_name: v["place_name"].as_str().unwrap_or_default().to_string(),
        ezan,
    }
}

pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 6 && id.bytes().all(|b| b.is_ascii_digit())
}

/// (id, name) of countries, states or places.
pub type Places = Vec<(String, String)>;

/// One day's times in the order of `NAMES`.
pub type Day = (String, Vec<String>);

/// Stored days from `from` (YYYY-MM-DD) on, for the place, and the last day.
pub fn days(dir: &Path, place: &str, from: &str, count: usize) -> (Vec<Day>, Option<String>) {
    let Some(v) = read_json(&dir.join("times.json")) else {
        return (Vec::new(), None);
    };
    if v["place_id"].as_str() != Some(place) {
        return (Vec::new(), None);
    }
    let Some(map) = v["days"].as_object() else {
        return (Vec::new(), None);
    };
    let mut dates: Vec<&String> = map.keys().collect();
    dates.sort();
    let last = dates.last().map(|d| d.to_string());
    let shown = dates
        .into_iter()
        .filter(|d| d.as_str() >= from)
        .take(count)
        .map(|d| {
            let times = NAMES
                .iter()
                .map(|(key, _)| map[d][key].as_str().unwrap_or("").chars().take(5).collect())
                .collect();
            (d.clone(), times)
        })
        .collect();
    (shown, last)
}

/// A place list (`ulkeler`, `sehirler-13`, `ilceler-859`): Some(list) once
/// fetched, Some(empty) if the service could not get it, None if missing.
pub fn list(dir: &Path, name: &str) -> Option<Places> {
    let v = read_json(&dir.join("places").join(format!("{name}.json")))?;
    Some(
        v.as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(|e| {
                        let id = e["id"].as_str()?;
                        valid_id(id)
                            .then(|| (id.to_string(), e["name"].as_str().unwrap_or("").to_string()))
                    })
                    .collect()
            })
            .unwrap_or_default(),
    )
}

/// The list, asking dede-prayer for it and waiting up to `wait` if needed.
pub fn list_or_fetch(dir: &Path, name: &str, wait: Duration) -> Option<Places> {
    if let Some(found) = list(dir, name) {
        return Some(found);
    }
    let _ = fs::write(dir.join("places").join(format!("want-{name}")), b"");
    let until = Instant::now() + wait;
    while Instant::now() < until {
        std::thread::sleep(Duration::from_millis(200));
        if let Some(found) = list(dir, name) {
            return Some(found);
        }
    }
    None
}

/// The place's name from the district lists fetched so far.
pub fn name_for(dir: &Path, id: &str) -> Option<String> {
    let entries = fs::read_dir(dir.join("places")).ok()?;
    for entry in entries.flatten() {
        let file = entry.file_name().to_string_lossy().into_owned();
        let Some(name) = file
            .strip_prefix("ilceler-")
            .and_then(|f| f.strip_suffix(".json"))
        else {
            continue;
        };
        if let Some(found) =
            list(dir, &format!("ilceler-{name}")).and_then(|l| l.into_iter().find(|(i, _)| i == id))
        {
            return Some(found.1);
        }
    }
    None
}

/// This machine's local date as YYYY-MM-DD.
pub fn local_today() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs()) as libc::time_t;
    // SAFETY: localtime_r only writes into the zeroed tm we pass.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { libc::localtime_r(&now, &mut tm) }.is_null() {
        return String::new();
    }
    format!(
        "{:04}-{:02}-{:02}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday
    )
}

pub fn ezan_file(dir: &Path) -> PathBuf {
    dir.join("ezan.mp3")
}

/// MP3 with an ID3 tag or an MPEG audio frame at the start.
pub fn looks_like_mp3(head: &[u8]) -> bool {
    head.starts_with(b"ID3") || (head.len() >= 2 && head[0] == 0xFF && head[1] & 0xE0 == 0xE0)
}

/// Writes at most `MAX_EZAN_BYTES`, then fails.
pub struct Limited<W: Write> {
    pub inner: W,
    pub written: u64,
}

impl<W: Write> Write for Limited<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.written += buf.len() as u64;
        if self.written > MAX_EZAN_BYTES {
            return Err(io::Error::other("Ezan file too large"));
        }
        self.inner.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dede-prayer-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("places")).unwrap();
        dir
    }

    #[test]
    fn config_days_and_lists() {
        let dir = temp("read");
        fs::write(
            dir.join("prayer.json"),
            r#"{"place_id": "11007", "place_name": "DUISBURG", "ezan": {"imsak": true, "ogle": false}}"#,
        )
        .unwrap();
        let config = read_config(&dir.join("prayer.json"));
        assert_eq!(
            (config.place_id.as_str(), config.ezan),
            ("11007", [true, false, false, false, false])
        );
        assert_eq!(
            read_config(&dir.join("missing")).ezan,
            [false, true, true, true, true]
        );
        fs::write(
            dir.join("times.json"),
            r#"{"place_id": "11007", "days": {"2026-12-14": {"imsak": "06:25", "gunes": "08:21",
               "ogle": "12:31", "ikindi": "14:12", "aksam": "16:31", "yatsi": "18:14"},
               "2026-12-13": {"imsak": "06:24"}, "2026-12-12": {}}}"#,
        )
        .unwrap();
        let (shown, last) = days(&dir, "11007", "2026-12-13", 2);
        assert_eq!(last.as_deref(), Some("2026-12-14"));
        assert_eq!(shown.len(), 2);
        assert_eq!(shown[1].1[3], "14:12");
        assert!(days(&dir, "1", "2026-12-13", 2).0.is_empty());
        fs::write(
            dir.join("places/ilceler-859.json"),
            r#"[{"id": "11007", "name": "DUISBURG"}, {"id": "../x", "name": "bad"}]"#,
        )
        .unwrap();
        fs::write(dir.join("places/sehirler-1.json"), r#"{"error": true}"#).unwrap();
        assert_eq!(list(&dir, "ilceler-859").unwrap().len(), 1);
        assert_eq!(list(&dir, "sehirler-1"), Some(Vec::new()));
        assert_eq!(list(&dir, "ulkeler"), None);
        assert_eq!(name_for(&dir, "11007").as_deref(), Some("DUISBURG"));
        assert_eq!(name_for(&dir, "1"), None);
        assert_eq!(
            list_or_fetch(&dir, "ulkeler", Duration::from_millis(300)),
            None
        );
        assert!(dir.join("places/want-ulkeler").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn ids_and_files() {
        assert!(valid_id("11007") && !valid_id("") && !valid_id("1234567") && !valid_id("1a"));
        assert!(looks_like_mp3(b"ID3\x04") && looks_like_mp3(&[0xFF, 0xFB, 0x90]));
        assert!(!looks_like_mp3(b"<html>"));
        assert_eq!(local_today().len(), 10);
        let mut sink = Limited {
            inner: Vec::new(),
            written: 0,
        };
        assert!(sink.write_all(&vec![0; 1024]).is_ok());
        sink.written = MAX_EZAN_BYTES;
        assert!(sink.write_all(b"x").is_err());
    }
}
