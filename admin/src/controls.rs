//! Remote control keys and volume (`/etc/dede-tv/remote-control.conf`,
//! written by dede-admin-apply, used by dede-remote).
//!
//! ```text
//! VOLUME_START=40
//! VOLUME_MAX=80
//! DEVICE=1d57:ad03
//! KEY_115=volume-up
//! ```
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Actions in the order the page lists them; the same names as dede-remote.
pub const ACTIONS: &[&str] = &[
    "volume-up",
    "volume-down",
    "mute",
    "channel-up",
    "channel-down",
    "up",
    "down",
    "left",
    "right",
    "ok",
    "back",
    "digit-1",
    "digit-2",
    "digit-3",
    "digit-4",
    "digit-5",
    "digit-6",
    "digit-7",
    "digit-8",
    "digit-9",
    "digit-0",
];

#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub device: Option<String>,
    /// Action -> Linux key code.
    pub keys: BTreeMap<String, u16>,
    pub start: u8,
    pub max: u8,
}

pub fn read(path: &Path) -> State {
    let mut state = State {
        device: None,
        keys: BTreeMap::new(),
        start: 40,
        max: 80,
    };
    let text = fs::read_to_string(path).unwrap_or_default();
    for line in text.lines() {
        let Some((key, value)) = line.trim().split_once('=') else {
            continue;
        };
        if key == "DEVICE" && value.len() == 9 {
            state.device = Some(value.to_string());
        } else if key == "VOLUME_START" || key == "VOLUME_MAX" {
            if let Ok(v) = value.parse::<u8>() {
                if v <= 100 {
                    *(if key == "VOLUME_START" {
                        &mut state.start
                    } else {
                        &mut state.max
                    }) = v;
                }
            }
        } else if let Some(code) = key.strip_prefix("KEY_").and_then(|c| c.parse::<u16>().ok()) {
            if ACTIONS.contains(&value) {
                state.keys.insert(value.to_string(), code);
            }
        }
    }
    state.start = state.start.min(state.max);
    state
}

/// Readable name of a Linux key code (common remote keys), else its number.
pub fn key_name(code: u16) -> String {
    let name = match code {
        1 => "Esc",
        2..=10 => return format!("{}", code - 1),
        11 => "0",
        14 => "Backspace",
        28 => "OK/Enter",
        102 => "Home",
        103 => "↑",
        104 => "Bild ↑",
        105 => "←",
        106 => "→",
        108 => "↓",
        109 => "Bild ↓",
        113 => "Mute",
        114 => "Vol −",
        115 => "Vol +",
        116 => "Power",
        127 | 139 => "Menu",
        158 => "Back",
        164 => "Play/Pause",
        172 => "Home",
        217 => "Search",
        402 => "CH +",
        403 => "CH −",
        582 => "Mic",
        _ => return format!("#{code}"),
    };
    name.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_keys_and_volume() {
        let dir = std::env::temp_dir().join(format!("dede-controls-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("remote-control.conf");
        fs::write(
            &path,
            "VOLUME_START=90\nVOLUME_MAX=60\nDEVICE=1d57:ad03\nKEY_115=volume-up\nKEY_28=ok\nKEY_1=reboot\n",
        )
        .unwrap();
        let state = read(&path);
        assert_eq!(state.device.as_deref(), Some("1d57:ad03"));
        assert_eq!(state.keys.get("volume-up"), Some(&115));
        assert_eq!(state.keys.len(), 2);
        assert_eq!((state.start, state.max), (60, 60));
        assert_eq!(read(&dir.join("missing")).keys.len(), 0);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn key_names() {
        assert_eq!(key_name(115), "Vol +");
        assert_eq!(key_name(2), "1");
        assert_eq!(key_name(11), "0");
        assert_eq!(key_name(300), "#300");
    }
}
