//! Installing the running image onto a disk (dede-install in dede-tv-os).
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disk {
    pub name: String,
    pub bytes: u64,
    pub model: String,
}

/// Same names dede-admin-apply accepts.
pub fn valid_disk_name(name: &str) -> bool {
    let rest = |prefix: &str| name.strip_prefix(prefix).unwrap_or("");
    let letters = |s: &str| (1..=2).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase());
    if name.starts_with("sd") {
        return letters(rest("sd"));
    }
    if name.starts_with("vd") {
        return letters(rest("vd"));
    }
    if let Some((controller, namespace)) = rest("nvme").split_once('n') {
        let digits = |s: &str| (1..=2).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
        return digits(controller) && digits(namespace);
    }
    let card = rest("mmcblk");
    (1..=2).contains(&card.len()) && card.bytes().all(|b| b.is_ascii_digit())
}

/// Disks that could take the image: not in use (no mounted partition, which
/// also leaves out the disk the TV started from) and at least 8 GB.
pub fn disks(sys_block: &Path, mounts: &str) -> Vec<Disk> {
    let mut found = Vec::new();
    let Ok(entries) = fs::read_dir(sys_block) else {
        return found;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !valid_disk_name(&name) {
            continue;
        }
        let read = |file: &str| fs::read_to_string(entry.path().join(file)).unwrap_or_default();
        let bytes = read("size").trim().parse::<u64>().unwrap_or(0) * 512;
        let used = mounts
            .lines()
            .filter_map(|l| l.split_whitespace().next())
            .any(|device| {
                device
                    .strip_prefix("/dev/")
                    .is_some_and(|d| d.starts_with(&name))
            });
        if bytes < 8_000_000_000 || used {
            continue;
        }
        let model: String = read("device/model")
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .take(40)
            .collect();
        found.push(Disk { name, bytes, model });
    }
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct State {
    pub state: String,
    pub progress: Option<u8>,
    pub message: Option<String>,
}

pub fn read_state(path: &Path) -> State {
    let mut state = State::default();
    for line in fs::read_to_string(path).unwrap_or_default().lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if value.is_empty()
            || value.len() > 32
            || !value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            continue;
        }
        match key {
            "INSTALL_STATE" => state.state = value.to_string(),
            "INSTALL_PROGRESS" => state.progress = value.parse().ok().filter(|p| *p <= 100),
            "INSTALL_MESSAGE" => state.message = Some(value.to_string()),
            _ => {}
        }
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_match_the_root_helper() {
        for good in ["sda", "sdab", "vdb", "nvme0n1", "nvme10n2", "mmcblk0"] {
            assert!(valid_disk_name(good), "{good}");
        }
        for bad in [
            "sda1",
            "sd",
            "loop0",
            "sr0",
            "nvme0n1p1",
            "mmcblk0p1",
            "dm-0",
            "../sda",
            "sdA",
        ] {
            assert!(!valid_disk_name(bad), "{bad}");
        }
    }

    #[test]
    fn lists_free_disks_only() {
        let dir = std::env::temp_dir().join(format!("dede-install-{}", std::process::id()));
        for (name, sectors, model) in [
            ("sda", 62_914_560u64, "VBOX HARDDISK\n"),
            ("sdb", 31_250_000, "USB Stick"),
            ("sdc", 4_000_000, "Tiny"),
            ("sr0", 2_300_000, "CD"),
            ("loop0", 90_000_000, ""),
        ] {
            fs::create_dir_all(dir.join(name).join("device")).unwrap();
            fs::write(dir.join(name).join("size"), format!("{sectors}\n")).unwrap();
            fs::write(dir.join(name).join("device/model"), model).unwrap();
        }
        let mounts = "/dev/sdb1 /run/live/medium iso9660 ro 0 0\n/dev/sr0 /cdrom iso9660 ro 0 0\n";
        let found = disks(&dir, mounts);
        assert_eq!(
            found,
            [Disk {
                name: "sda".into(),
                bytes: 62_914_560 * 512,
                model: "VBOX HARDDISK".into()
            }]
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn reads_progress_and_ignores_odd_values() {
        let file = std::env::temp_dir().join(format!("dede-install-state-{}", std::process::id()));
        fs::write(
            &file,
            "INSTALL_STATE=copying\nINSTALL_PROGRESS=45\nINSTALL_MESSAGE=<b>\n",
        )
        .unwrap();
        let state = read_state(&file);
        assert_eq!(
            (state.state.as_str(), state.progress, state.message),
            ("copying", Some(45), None)
        );
        fs::remove_file(file).unwrap();
    }
}
