//! The TV's time zone: offered choices, the stored one and the local time.
use std::fs;
use std::path::Path;

pub const DEFAULT: &str = "Europe/Berlin";

/// (IANA zone, city shown in the console).
pub const CHOICES: &[(&str, &str)] = &[
    ("Europe/Berlin", "Berlin"),
    ("Europe/Istanbul", "İstanbul"),
    ("Europe/Vienna", "Wien / Viyana / Vienna"),
    ("Europe/Zurich", "Zürich"),
    ("Europe/Amsterdam", "Amsterdam"),
    ("Europe/Brussels", "Brüssel / Brüksel / Brussels"),
    ("Europe/Paris", "Paris"),
    ("Europe/Copenhagen", "Kopenhagen / Kopenhag / Copenhagen"),
    ("Europe/Stockholm", "Stockholm"),
    ("Europe/London", "London"),
    ("Europe/Athens", "Athen / Atina / Athens"),
    ("Asia/Baku", "Bakü / Baku"),
    ("UTC", "UTC"),
];

/// Only the offered zones; the root helper checks the zone file again.
pub fn valid(zone: &str) -> bool {
    CHOICES.iter().any(|(z, _)| *z == zone)
}

/// The stored zone, else the default (as dede-timezone does).
pub fn current(path: &Path) -> String {
    fs::read_to_string(path)
        .ok()
        .map(|text| text.lines().next().unwrap_or("").trim().to_string())
        .filter(|zone| valid(zone))
        .unwrap_or_else(|| DEFAULT.to_string())
}

/// "HH:MM" in the device's local time.
pub fn local_clock() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs()) as libc::time_t;
    // SAFETY: localtime_r only writes into the zeroed tm we pass.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { libc::localtime_r(&now, &mut tm) }.is_null() {
        return String::new();
    }
    format!("{:02}:{:02}", tm.tm_hour, tm.tm_min)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_offered_zones_and_berlin_by_default() {
        assert!(valid("Europe/Istanbul") && valid("UTC"));
        for bad in ["", "Europe/../etc", "europe/berlin", "Europe/Nowhere"] {
            assert!(!valid(bad), "{bad}");
        }
        let dir = std::env::temp_dir().join(format!("dede-tz-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("timezone");
        assert_eq!(current(&path), DEFAULT);
        fs::write(&path, "Europe/Istanbul\n").unwrap();
        assert_eq!(current(&path), "Europe/Istanbul");
        fs::write(&path, "Mars/Olympus\n").unwrap();
        assert_eq!(current(&path), DEFAULT);
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(local_clock().len(), 5);
    }
}
