//! The optional camera module (dede-camera-backup, dede-tv-os): settings
//! without passwords, the service's status and the recordings it keeps.
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub const MAX_CAMERAS: usize = 8;
/// Longest recording that can be fetched from a camera at once.
pub const MAX_MINUTES: u32 = 180;
const LISTED_CLIPS: usize = 200;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Camera {
    pub name: String,
    pub host: String,
    pub password_set: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    pub enabled: bool,
    pub url: String,
    pub user: String,
    pub folder: String,
    pub password_set: bool,
    pub cameras: Vec<Camera>,
}

fn small_json(path: &Path) -> Option<Value> {
    if fs::metadata(path).ok()?.len() > 256 * 1024 {
        return None;
    }
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

/// cameras-public.json, written by the root helper; empty if missing.
pub fn read_settings(path: &Path) -> Settings {
    let Some(v) = small_json(path) else {
        return Settings::default();
    };
    let nc = &v["nextcloud"];
    Settings {
        enabled: v["enabled"].as_bool().unwrap_or(false),
        url: text(&nc["url"]),
        user: text(&nc["user"]),
        folder: text(&nc["folder"]),
        password_set: nc["password_set"].as_bool().unwrap_or(false),
        cameras: v["cameras"]
            .as_array()
            .map(|list| {
                list.iter()
                    .take(MAX_CAMERAS)
                    .map(|c| Camera {
                        name: text(&c["name"]),
                        host: text(&c["host"]),
                        password_set: c["password_set"].as_bool().unwrap_or(false),
                    })
                    .collect()
            })
            .unwrap_or_default(),
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct State {
    pub name: String,
    pub capacity: Option<u64>,
    pub free: Option<u64>,
    pub buffered: u64,
    pub limit: u64,
    pub unsent: u64,
    /// "sd", "fetch", "upload" or "camera".
    pub error: Option<String>,
    pub full: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Status {
    pub at: u64,
    /// This machine's offset from UTC, for showing recording times.
    pub utc_offset: i64,
    pub cameras: Vec<State>,
}

pub fn read_status(path: &Path) -> Option<Status> {
    let v = small_json(path)?;
    Some(Status {
        at: v["at"].as_u64()?,
        utc_offset: v["utc_offset"].as_i64().unwrap_or(0),
        cameras: v["cameras"]
            .as_array()?
            .iter()
            .take(MAX_CAMERAS)
            .map(|c| State {
                name: text(&c["name"]),
                capacity: c["capacity"].as_u64(),
                free: c["free"].as_u64(),
                buffered: c["buffered"].as_u64().unwrap_or(0),
                limit: c["limit"].as_u64().unwrap_or(0),
                unsent: c["unsent"].as_u64().unwrap_or(0),
                error: c["error"].as_str().map(str::to_string),
                full: c["full"].as_bool().unwrap_or(false),
            })
            .collect(),
    })
}

/// The camera's folder name, as dede-camera-backup makes it.
pub fn slug(name: &str) -> String {
    let (mut out, mut replaced) = (String::new(), false);
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
            out.push(c);
            replaced = false;
        } else if !replaced {
            out.push('-');
            replaced = true;
        }
    }
    let out: String = out.trim_matches('-').chars().take(40).collect();
    if out.is_empty() {
        "kamera".into()
    } else {
        out
    }
}

/// `YYYYMMDD-HHMMSSZ-<seconds>s.mp4`, the only names the service writes.
pub fn clip_name_ok(name: &str) -> bool {
    let b = name.as_bytes();
    b.len() > 22
        && b.len() <= 32
        && b[..8].iter().all(u8::is_ascii_digit)
        && b[8] == b'-'
        && b[9..15].iter().all(u8::is_ascii_digit)
        && &b[15..17] == b"Z-"
        && name.ends_with("s.mp4")
        && b[17..b.len() - 5].iter().all(u8::is_ascii_digit)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Clip {
    pub name: String,
    pub bytes: u64,
    /// Fetched because it was asked for in the console.
    pub relay: bool,
}

/// The camera's buffered and asked-for recordings, newest first.
pub fn clips(root: &Path, camera: &str) -> Vec<Clip> {
    let dir = root.join(slug(camera));
    let mut found = Vec::new();
    for (folder, relay) in [(dir.clone(), false), (dir.join("relay"), true)] {
        let Ok(entries) = fs::read_dir(folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_file() && clip_name_ok(&name) {
                found.push(Clip {
                    name,
                    bytes: meta.len(),
                    relay,
                });
            }
        }
    }
    found.sort_by(|a, b| b.name.cmp(&a.name).then(a.relay.cmp(&b.relay)));
    found.truncate(LISTED_CLIPS);
    found
}

/// A recording's file, if the request names an existing one.
pub fn clip_path(root: &Path, camera: &str, name: &str, relay: bool) -> Option<PathBuf> {
    if !clip_name_ok(name) {
        return None;
    }
    let mut path = root.join(slug(camera));
    if relay {
        path.push("relay");
    }
    path.push(name);
    fs::symlink_metadata(&path)
        .ok()
        .filter(|m| m.is_file())
        .map(|_| path)
}

/// `20251206-060000Z-66s.mp4` → (unix start, seconds).
pub fn clip_time(name: &str) -> Option<(i64, u64)> {
    if !clip_name_ok(name) {
        return None;
    }
    let num = |r: std::ops::Range<usize>| name[r].parse::<i64>().ok();
    let days = days_from_civil(num(0..4)?, num(4..6)?, num(6..8)?);
    let start = days * 86_400 + num(9..11)? * 3600 + num(11..13)? * 60 + num(13..15)?;
    Some((start, name[17..name.len() - 5].parse().ok()?))
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// "06.12.2025 07:00" for a unix time shifted by `offset` seconds.
pub fn local_label(unix: i64, offset: i64) -> String {
    let t = unix + offset;
    let (days, secs) = (t.div_euclid(86_400), t.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{day:02}.{month:02}.{year:04} {:02}:{:02}",
        secs / 3600,
        secs % 3600 / 60
    )
}

/// `YYYY-MM-DD` and `HH:MM` from the form, checked; the service reads them
/// in this machine's time.
pub fn relay_start(date: &str, time: &str) -> Option<String> {
    let (d, t) = (date.as_bytes(), time.as_bytes());
    let digits = |s: &[u8]| s.iter().all(u8::is_ascii_digit);
    let ok = d.len() == 10
        && digits(&d[..4])
        && d[4] == b'-'
        && digits(&d[5..7])
        && d[7] == b'-'
        && digits(&d[8..])
        && t.len() == 5
        && digits(&t[..2])
        && t[2] == b':'
        && digits(&t[3..]);
    if !ok {
        return None;
    }
    let (month, day): (u32, u32) = (date[5..7].parse().ok()?, date[8..].parse().ok()?);
    let (hour, minute): (u32, u32) = (time[..2].parse().ok()?, time[3..].parse().ok()?);
    ((1..=12).contains(&month) && (1..=31).contains(&day) && hour < 24 && minute < 60)
        .then(|| format!("{date}T{time}"))
}

/// Asks the service to fetch a recording from the camera now.
pub fn request_relay(root: &Path, camera: &str, local: &str, minutes: u32) -> std::io::Result<()> {
    let dir = root.join("requests");
    let token = crate::auth::random_token();
    let body = serde_json::json!({"camera": camera, "local": local, "minutes": minutes});
    // The service only reads *.json, so it never sees a half-written file.
    let temp = dir.join(format!(".{token}.part"));
    fs::write(&temp, body.to_string())?;
    fs::rename(&temp, dir.join(format!("{}.json", &token[..32])))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dede-cam-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn slug_matches_the_service() {
        assert_eq!(slug("Garten / Hof"), "Garten-Hof");
        assert_eq!(slug("Tür"), "T-r");
        assert_eq!(slug("ÄÖ"), "kamera");
        assert_eq!(slug("a_b-c"), "a_b-c");
        assert_eq!(slug("a- b"), "a--b");
    }

    #[test]
    fn clip_names_and_times() {
        assert!(clip_name_ok("20251206-060000Z-66s.mp4"));
        for bad in [
            "../20251206-060000Z-66s.mp4",
            "20251206-060000Z-s.mp4",
            "x.mp4",
            "20251206-060000Z-66s.mp4.part",
            "20251206-060000-66s.mp4",
        ] {
            assert!(!clip_name_ok(bad), "{bad}");
        }
        assert_eq!(
            clip_time("20251206-060000Z-66s.mp4"),
            Some((1_765_000_800, 66))
        );
        assert_eq!(local_label(1_765_000_800, 3600), "06.12.2025 07:00");
    }

    #[test]
    fn reads_settings_status_and_clips() {
        let dir = temp("read");
        fs::write(
            dir.join("public.json"),
            r#"{"enabled": true, "nextcloud": {"url": "https://nc.example", "user": "opa",
                "folder": "Kameras", "password_set": true},
                "cameras": [{"name": "Hof", "host": "192.168.1.20", "password_set": false}]}"#,
        )
        .unwrap();
        let settings = read_settings(&dir.join("public.json"));
        assert!(settings.enabled && settings.password_set);
        assert_eq!(settings.cameras[0].host, "192.168.1.20");
        assert_eq!(read_settings(&dir.join("missing")), Settings::default());

        fs::write(
            dir.join("status.json"),
            r#"{"at": 5, "utc_offset": 3600, "cameras": [{"name": "Hof", "capacity": 100,
                "free": 10, "buffered": 7, "limit": 15, "unsent": 2, "error": "upload"}]}"#,
        )
        .unwrap();
        let status = read_status(&dir.join("status.json")).unwrap();
        assert_eq!(status.cameras[0].error.as_deref(), Some("upload"));
        assert_eq!(
            (status.cameras[0].free, status.utc_offset),
            (Some(10), 3600)
        );

        fs::create_dir_all(dir.join("Hof/relay")).unwrap();
        fs::write(dir.join("Hof/20251206-060000Z-60s.mp4"), "a").unwrap();
        fs::write(dir.join("Hof/relay/20251207-060000Z-60s.mp4"), "bb").unwrap();
        fs::write(dir.join("Hof/.state.json"), "{}").unwrap();
        let found = clips(&dir, "Hof");
        assert_eq!(found.len(), 2);
        assert!(found[0].relay && found[0].bytes == 2);
        assert!(clip_path(&dir, "Hof", "20251206-060000Z-60s.mp4", false).is_some());
        assert!(clip_path(&dir, "Hof", "20251206-060000Z-60s.mp4", true).is_none());
        assert!(clip_path(&dir, "Hof", ".state.json", false).is_none());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn relay_requests() {
        assert_eq!(
            relay_start("2026-12-10", "07:05").as_deref(),
            Some("2026-12-10T07:05")
        );
        for (d, t) in [
            ("2026-13-10", "07:05"),
            ("2026-12-10", "24:00"),
            ("10.12.2026", "07:05"),
            ("2026-12-10", "7:05"),
            ("", ""),
        ] {
            assert!(relay_start(d, t).is_none(), "{d} {t}");
        }
        let dir = temp("relay");
        fs::create_dir_all(dir.join("requests")).unwrap();
        request_relay(&dir, "Hof", "2026-12-10T07:05", 30).unwrap();
        let files: Vec<_> = fs::read_dir(dir.join("requests"))
            .unwrap()
            .flatten()
            .collect();
        assert_eq!(files.len(), 1);
        let v: Value = serde_json::from_slice(&fs::read(files[0].path()).unwrap()).unwrap();
        assert_eq!(v["minutes"], 30);
        assert_eq!(v["local"], "2026-12-10T07:05");
        fs::remove_dir_all(dir).unwrap();
    }
}
