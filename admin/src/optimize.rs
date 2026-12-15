//! Progress of the film optimiser (dede-media-optimize, dede-tv-os):
//! loudness and graphics-card codec of the own channels' films.
use serde_json::Value;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub struct Status {
    /// "h264" or "hevc".
    pub target: String,
    /// Converted by the graphics card (VAAPI) rather than the processor.
    pub gpu: bool,
    pub films: u64,
    pub ready: u64,
    pub failed: usize,
    /// Film being worked on and its progress (0..1).
    pub current: Option<(String, f64)>,
    pub paused: bool,
    pub saved_bytes: Option<u64>,
    pub pending: bool,
}

pub const REQUEST: &str = ".dede-recompress";

pub fn read(path: &Path) -> Option<Status> {
    if fs::metadata(path).ok()?.len() > 256 * 1024 {
        return None;
    }
    let v: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    let current = v["current"]["name"].as_str().map(|name| {
        let film = name.rsplit('/').next().unwrap_or(name).to_string();
        (
            film,
            v["current"]["progress"]
                .as_f64()
                .unwrap_or(0.0)
                .clamp(0.0, 1.0),
        )
    });
    Some(Status {
        target: v["target"].as_str()?.to_string(),
        gpu: v["encoder"].as_str() == Some("vaapi"),
        films: v["films"].as_u64().unwrap_or(0),
        ready: v["ready"].as_u64().unwrap_or(0),
        failed: v["failed"].as_array().map_or(0, Vec::len),
        saved_bytes: v["legacy_saved_bytes"].as_u64(),
        pending: false,
        current,
        paused: v["paused"].as_bool().unwrap_or(false),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_status() {
        let path = std::env::temp_dir().join(format!("dede-media-{}.json", std::process::id()));
        fs::write(
            &path,
            r#"{"target": "h264", "encoder": "vaapi", "films": 12, "ready": 3, "waiting": 8,
                "failed": ["a/x.mkv"], "current": {"name": "film/Ders.mkv", "progress": 0.42},
                "paused": true}"#,
        )
        .unwrap();
        let status = read(&path).unwrap();
        assert_eq!((status.films, status.ready, status.failed), (12, 3, 1));
        assert_eq!(status.current, Some(("Ders.mkv".into(), 0.42)));
        assert!(status.gpu && status.paused);
        fs::write(&path, "{}").unwrap();
        assert!(read(&path).is_none());
        fs::remove_file(path).unwrap();
    }
}
