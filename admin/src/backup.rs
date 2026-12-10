//! Backup and restore: one tar file with `dede-backup.json` (settings) and,
//! if wanted, the films under `films/<folder>/<name>` (PAX path records, so
//! any tar program shows the real names).
//!
//! Restoring streams the upload through [`Restore`] into a staging folder
//! next to the channel folders; nothing changes until the owner confirms.
use crate::channels::{self, Channel};
use crate::controls;
use crate::media;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

pub const MANIFEST: &str = "dede-backup.json";
const FORMAT: &str = "dede-tv-backup";
const MAX_MANIFEST: u64 = 256 * 1024;
const MAX_PAX: u64 = 4096;
const MAX_URL: usize = 2048;
pub const STAGE_PREFIX: &str = ".restore-";

/// Settings in a backup; every part may be missing.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Settings {
    pub language: Option<String>,
    pub channels: Vec<Channel>,
    /// Play order per folder.
    pub order: BTreeMap<String, Vec<String>>,
    pub iptv: Option<(String, String)>,
    pub remote: Option<controls::State>,
    pub ipv6: Option<(String, String)>,
}

impl Settings {
    pub fn to_json(&self) -> Value {
        json!({
            "format": FORMAT,
            "version": 1,
            "language": self.language,
            "channels": self.channels.iter().map(|c| json!({
                "name": c.name, "number": c.number, "folder": c.folder,
                "order": self.order.get(&c.folder).cloned().unwrap_or_default(),
            })).collect::<Vec<_>>(),
            "iptv": self.iptv.as_ref().map(|(m3u, epg)| json!({"m3u_url": m3u, "epg_url": epg})),
            "remote": self.remote.as_ref().map(|r| json!({
                "device": r.device, "keys": r.keys, "start": r.start, "max": r.max,
            })),
            "ipv6": self.ipv6.as_ref().map(|(router, name)| json!({"router": router, "name": name})),
        })
    }

    /// Strict reading: anything unexpected makes the whole backup invalid.
    pub fn from_json(value: &Value) -> Option<Settings> {
        if value["format"] != FORMAT || value["version"] != 1 {
            return None;
        }
        let mut settings = Settings {
            language: match &value["language"] {
                Value::Null => None,
                Value::String(code) if crate::i18n::Lang::parse(code).is_some() => {
                    Some(code.clone())
                }
                _ => return None,
            },
            ..Settings::default()
        };
        for channel in value["channels"].as_array()? {
            let name = channel["name"].as_str()?.to_string();
            let number = u32::try_from(channel["number"].as_u64()?).ok()?;
            let folder = channel["folder"].as_str()?.to_string();
            let taken = settings
                .channels
                .iter()
                .any(|c| c.name == name || c.number == number || c.folder == folder);
            if !channels::valid_name(&name)
                || !(1..=9999).contains(&number)
                || !channels::valid_folder(&folder)
                || taken
                || settings.channels.len() >= channels::MAX_CHANNELS
            {
                return None;
            }
            let order: Option<Vec<String>> = channel["order"]
                .as_array()?
                .iter()
                .map(|n| {
                    n.as_str()
                        .filter(|n| media::valid_film_name(n))
                        .map(String::from)
                })
                .collect();
            settings.order.insert(folder.clone(), order?);
            settings.channels.push(Channel {
                name,
                number,
                folder,
            });
        }
        let text = |v: &Value| {
            v.as_str()
                .filter(|s| s.len() <= MAX_URL && !s.chars().any(char::is_control))
                .map(String::from)
        };
        settings.iptv = match &value["iptv"] {
            Value::Null => None,
            v => Some((text(&v["m3u_url"])?, text(&v["epg_url"])?)),
        };
        settings.remote = match &value["remote"] {
            Value::Null => None,
            v => {
                let device = match &v["device"] {
                    Value::Null => None,
                    Value::String(d) if valid_device(d) => Some(d.clone()),
                    _ => return None,
                };
                let mut keys = BTreeMap::new();
                for (action, code) in v["keys"].as_object()? {
                    let code = u16::try_from(code.as_u64()?).ok()?;
                    if !controls::ACTIONS.contains(&action.as_str()) || !(1..0x2ff).contains(&code)
                    {
                        return None;
                    }
                    keys.insert(action.clone(), code);
                }
                let level = |v: &Value| v.as_u64().filter(|n| *n <= 100).map(|n| n as u8);
                let (start, max) = (level(&v["start"])?, level(&v["max"])?);
                if max < 10 || start > max {
                    return None;
                }
                Some(controls::State {
                    device,
                    keys,
                    start,
                    max,
                })
            }
        };
        settings.ipv6 = match &value["ipv6"] {
            Value::Null => None,
            v => {
                let router = v["router"].as_str()?;
                let name = v["name"].as_str()?;
                if crate::ipv6::Router::parse(router).is_none()
                    || !(name.is_empty() || crate::ipv6::valid_hostname(name))
                {
                    return None;
                }
                Some((router.to_string(), name.to_string()))
            }
        };
        Some(settings)
    }
}

fn valid_device(device: &str) -> bool {
    let b = device.as_bytes();
    b.len() == 9
        && b[4] == b':'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || c.is_ascii_digit() || (b'a'..=b'f').contains(c))
}

/// A film to put into the backup.
pub struct Film {
    pub folder: String,
    pub name: String,
    pub path: PathBuf,
    pub bytes: u64,
}

fn padded(n: u64) -> u64 {
    n.div_ceil(512) * 512
}

fn pax_record(path: &str) -> Vec<u8> {
    let body = format!(" path={path}\n");
    let mut length = body.len() + 1;
    while format!("{length}{body}").len() != length {
        length += 1;
    }
    format!("{length}{body}").into_bytes()
}

/// Exact size of the tar written by [`write`], for Content-Length.
pub fn size(manifest: &[u8], films: &[Film]) -> u64 {
    let mut total = 512 + padded(manifest.len() as u64) + 1024;
    for film in films {
        let pax = pax_record(&format!("films/{}/{}", film.folder, film.name)).len() as u64;
        total += 512 + padded(pax) + 512 + padded(film.bytes);
    }
    total
}

fn header(name: &str, size: u64, kind: u8) -> [u8; 512] {
    let mut h = [0u8; 512];
    let name = name.as_bytes();
    h[..name.len().min(100)].copy_from_slice(&name[..name.len().min(100)]);
    h[100..107].copy_from_slice(b"0000640");
    h[108..115].copy_from_slice(b"0000000");
    h[116..123].copy_from_slice(b"0000000");
    h[124..135].copy_from_slice(format!("{size:011o}").as_bytes());
    h[136..147].copy_from_slice(b"00000000000");
    h[156] = kind;
    h[257..263].copy_from_slice(b"ustar\0");
    h[263..265].copy_from_slice(b"00");
    h[148..156].copy_from_slice(b"        ");
    let sum: u32 = h.iter().map(|&b| b as u32).sum();
    h[148..155].copy_from_slice(format!("{sum:06o}\0").as_bytes());
    h
}

fn pad(out: &mut impl Write, n: u64) -> io::Result<()> {
    out.write_all(&vec![0u8; (padded(n) - n) as usize])
}

/// Write the backup; a film that changes size meanwhile aborts it.
pub fn write(out: &mut impl Write, manifest: &[u8], films: &[Film]) -> io::Result<()> {
    out.write_all(&header(MANIFEST, manifest.len() as u64, b'0'))?;
    out.write_all(manifest)?;
    pad(out, manifest.len() as u64)?;
    for (i, film) in films.iter().enumerate() {
        let record = pax_record(&format!("films/{}/{}", film.folder, film.name));
        out.write_all(&header(
            &format!("PaxHeaders/{i}"),
            record.len() as u64,
            b'x',
        ))?;
        out.write_all(&record)?;
        pad(out, record.len() as u64)?;
        // The real name is in the PAX record; this one is a short stand-in.
        out.write_all(&header(&format!("films/{i}"), film.bytes, b'0'))?;
        let copied = io::copy(&mut fs::File::open(&film.path)?.take(film.bytes), out)?;
        if copied != film.bytes {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "film changed"));
        }
        pad(out, film.bytes)?;
    }
    out.write_all(&[0u8; 1024])
}

enum Target {
    Manifest(Vec<u8>),
    Pax(Vec<u8>),
    Film(fs::File),
}

/// Receives the tar of a restore upload and unpacks it into `stage`:
/// `manifest.json` and `films/<folder>/<name>`.
pub struct Restore {
    stage: PathBuf,
    header: Vec<u8>,
    target: Option<Target>,
    remaining: u64,
    skip: u64,
    next_path: Option<String>,
    manifest_seen: bool,
    ended: bool,
    pub films: usize,
}

fn invalid(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what.to_string())
}

fn octal(field: &[u8]) -> io::Result<u64> {
    let text = std::str::from_utf8(field).map_err(|_| invalid("size"))?;
    let text = text.trim_matches(|c: char| c == '\0' || c == ' ');
    u64::from_str_radix(text, 8).map_err(|_| invalid("size"))
}

impl Restore {
    pub fn new(stage: PathBuf) -> Self {
        Self {
            stage,
            header: Vec::with_capacity(512),
            target: None,
            remaining: 0,
            skip: 0,
            next_path: None,
            manifest_seen: false,
            ended: false,
            films: 0,
        }
    }

    fn start_entry(&mut self) -> io::Result<()> {
        let h = std::mem::take(&mut self.header);
        if h.iter().all(|&b| b == 0) {
            self.ended = true;
            return Ok(());
        }
        let stored: u32 = octal(&h[148..156])? as u32;
        let mut copy = h.clone();
        copy[148..156].copy_from_slice(b"        ");
        if copy.iter().map(|&b| b as u32).sum::<u32>() != stored {
            return Err(invalid("checksum"));
        }
        let size = octal(&h[124..136])?;
        let kind = h[156];
        self.remaining = size;
        self.skip = padded(size) - size;
        let path = self.next_path.take();
        self.target = match kind {
            b'x' if size <= MAX_PAX => Some(Target::Pax(Vec::new())),
            b'0' | 0 if !self.manifest_seen => {
                let name = String::from_utf8_lossy(&h[..100])
                    .trim_end_matches('\0')
                    .to_string();
                if name != MANIFEST || size > MAX_MANIFEST {
                    return Err(invalid("manifest first"));
                }
                self.manifest_seen = true;
                Some(Target::Manifest(Vec::new()))
            }
            b'0' | 0 => {
                let path = path.ok_or_else(|| invalid("film without name"))?;
                Some(Target::Film(self.film_file(&path)?))
            }
            _ => return Err(invalid("entry type")),
        };
        if size == 0 {
            self.finish_entry()?;
        }
        Ok(())
    }

    fn film_file(&mut self, path: &str) -> io::Result<fs::File> {
        let rest = path.strip_prefix("films/").ok_or_else(|| invalid("path"))?;
        let (folder, name) = rest.split_once('/').ok_or_else(|| invalid("path"))?;
        if !channels::valid_folder(folder) || !media::valid_film_name(name) {
            return Err(invalid("path"));
        }
        let dir = self.stage.join("films").join(folder);
        fs::create_dir_all(&dir)?;
        self.films += 1;
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o640)
            .open(dir.join(name))
    }

    fn finish_entry(&mut self) -> io::Result<()> {
        match self.target.take() {
            Some(Target::Manifest(data)) => {
                fs::write(self.stage.join("manifest.json"), data)?;
            }
            Some(Target::Pax(data)) => {
                let text = String::from_utf8(data).map_err(|_| invalid("pax"))?;
                for record in text.split_inclusive('\n') {
                    let (_, rest) = record.split_once(' ').ok_or_else(|| invalid("pax"))?;
                    if let Some(path) = rest.strip_prefix("path=") {
                        self.next_path = Some(path.trim_end_matches('\n').to_string());
                    }
                }
            }
            Some(Target::Film(file)) => file.sync_all()?,
            None => {}
        }
        Ok(())
    }

    /// Settings of a complete upload; None for anything but a whole backup.
    pub fn finish(self) -> Option<Settings> {
        if !self.ended || self.target.is_some() {
            return None;
        }
        read_stage(&self.stage)
    }
}

/// Settings of a staged backup; its films must belong to its channels.
pub fn read_stage(stage: &Path) -> Option<Settings> {
    let text = fs::read(stage.join("manifest.json")).ok()?;
    let settings = Settings::from_json(&serde_json::from_slice(&text).ok()?)?;
    if let Ok(folders) = fs::read_dir(stage.join("films")) {
        for folder in folders.flatten() {
            let name = folder.file_name();
            if !settings
                .channels
                .iter()
                .any(|c| std::ffi::OsStr::new(&c.folder) == name)
            {
                return None;
            }
        }
    }
    Some(settings)
}

/// Staged films per folder: (count, bytes).
pub fn staged_films(stage: &Path) -> (usize, u64) {
    let mut count = (0, 0);
    if let Ok(folders) = fs::read_dir(stage.join("films")) {
        for folder in folders.flatten() {
            for film in media::list(&folder.path()).unwrap_or_default() {
                count.0 += 1;
                count.1 += film.bytes;
            }
        }
    }
    count
}

impl Write for Restore {
    fn write(&mut self, mut buf: &[u8]) -> io::Result<usize> {
        let total = buf.len();
        while !buf.is_empty() {
            if self.ended {
                return Ok(total); // zero blocks after the end marker
            }
            if self.remaining > 0 {
                let n = buf.len().min(self.remaining as usize);
                match &mut self.target {
                    Some(Target::Manifest(data)) | Some(Target::Pax(data)) => {
                        data.extend_from_slice(&buf[..n])
                    }
                    Some(Target::Film(file)) => file.write_all(&buf[..n])?,
                    None => {}
                }
                self.remaining -= n as u64;
                buf = &buf[n..];
                if self.remaining == 0 {
                    self.finish_entry()?;
                }
            } else if self.skip > 0 {
                let n = buf.len().min(self.skip as usize);
                self.skip -= n as u64;
                buf = &buf[n..];
            } else {
                let n = buf.len().min(512 - self.header.len());
                self.header.extend_from_slice(&buf[..n]);
                buf = &buf[n..];
                if self.header.len() == 512 {
                    self.start_entry()?;
                }
            }
        }
        Ok(total)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Move staged films into the channel folders (existing films stay) and
/// write the play orders. Returns how many films were added.
pub fn place_films(stage: &Path, media_root: &Path, settings: &Settings) -> io::Result<usize> {
    let mut added = 0;
    for channel in &settings.channels {
        let target = media_root.join(&channel.folder);
        if fs::symlink_metadata(&target).is_err() {
            fs::create_dir(&target)?;
        }
        let dir = media::channel_dir(media_root, &channel.folder)?;
        for film in media::list(&stage.join("films").join(&channel.folder)).unwrap_or_default() {
            let to = dir.join(&film.name);
            if fs::symlink_metadata(&to).is_err() {
                fs::rename(
                    stage.join("films").join(&channel.folder).join(&film.name),
                    to,
                )?;
                added += 1;
            }
        }
        // The order only matters where it differs from the folder's; a folder
        // the console may not write to (made by the system) keeps its own.
        let current: Vec<String> = media::list(&dir)?.into_iter().map(|f| f.name).collect();
        if let Some(order) = settings
            .order
            .get(&channel.folder)
            .filter(|o| **o != current)
        {
            if let Err(e) = media::write_order(&dir, order) {
                eprintln!(
                    "dede-tv-admin: play order of {} not restored: {e}",
                    channel.folder
                );
            }
        }
    }
    Ok(added)
}

/// Old staging folders (cancelled or abandoned restores).
pub fn remove_stages(media_root: &Path) {
    if let Ok(entries) = fs::read_dir(media_root) {
        for entry in entries.flatten() {
            if entry
                .file_name()
                .to_string_lossy()
                .starts_with(STAGE_PREFIX)
            {
                let _ = fs::remove_dir_all(entry.path());
            }
        }
    }
}

/// Stage folder of restore `token` (64 hex characters).
pub fn stage_dir(media_root: &Path, token: &str) -> Option<PathBuf> {
    (token.len() == 64 && token.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| media_root.join(format!("{STAGE_PREFIX}{token}")))
        .filter(|p| fs::symlink_metadata(p).is_ok_and(|m| m.is_dir()))
}

/// Body of a restore upload: the `backup` file part after the csrf field.
pub fn receive(
    body: impl Read,
    boundary: &str,
    csrf: &str,
    sink: &mut Restore,
) -> Result<(), media::UploadError> {
    media::receive_part(body, boundary, csrf, "backup", sink)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tempdir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dede-backup-{}", crate::auth::random_token()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn sample() -> Settings {
        let mut keys = BTreeMap::new();
        keys.insert("volume-up".to_string(), 115);
        let mut order = BTreeMap::new();
        order.insert(
            "film".to_string(),
            vec!["b.mp4".to_string(), "a.mp4".to_string()],
        );
        Settings {
            language: Some("tr".into()),
            channels: vec![Channel {
                name: "Dede Film".into(),
                number: 5,
                folder: "film".into(),
            }],
            order,
            iptv: Some(("https://iptv.example/list.m3u?t=1".into(), String::new())),
            remote: Some(controls::State {
                device: Some("1d57:ad03".into()),
                keys,
                start: 40,
                max: 80,
            }),
            ipv6: Some(("fritzbox".into(), "opa.myfritz.net".into())),
        }
    }

    #[test]
    fn settings_round_trip_and_strict_reading() {
        let settings = sample();
        assert_eq!(
            Settings::from_json(&settings.to_json()),
            Some(settings.clone())
        );
        let empty = Settings::default();
        assert_eq!(Settings::from_json(&empty.to_json()), Some(empty));
        for (path, bad) in [
            ("/language", json!("xx")),
            ("/channels/0/folder", json!("../etc")),
            ("/channels/0/order/0", json!("../x.mp4")),
            ("/remote/keys/reboot", json!(1)),
            ("/remote/max", json!(5)),
            ("/ipv6/router", json!("other")),
            ("/version", json!(2)),
        ] {
            let mut value = settings.to_json();
            let (parent, key) = path.rsplit_once('/').unwrap();
            let target = if parent.is_empty() {
                &mut value
            } else {
                value.pointer_mut(parent).unwrap()
            };
            match target {
                Value::Object(map) => {
                    map.insert(key.to_string(), bad);
                }
                Value::Array(list) => list[key.parse::<usize>().unwrap()] = bad,
                _ => unreachable!(),
            }
            assert_eq!(Settings::from_json(&value), None, "{path}");
        }
    }

    #[test]
    fn backup_restores_through_any_chunking() {
        let dir = tempdir();
        let media_dir = dir.join("media/film");
        fs::create_dir_all(&media_dir).unwrap();
        let long = format!("{}.mp4", "Ü".repeat(60));
        fs::write(media_dir.join("a.mp4"), vec![7u8; 1000]).unwrap();
        fs::write(media_dir.join(&long), b"long name").unwrap();
        let films: Vec<Film> = ["a.mp4", long.as_str()]
            .iter()
            .map(|name| Film {
                folder: "film".into(),
                name: name.to_string(),
                path: media_dir.join(name),
                bytes: fs::metadata(media_dir.join(name)).unwrap().len(),
            })
            .collect();
        let manifest = serde_json::to_vec(&sample().to_json()).unwrap();
        let mut tar = Vec::new();
        write(&mut tar, &manifest, &films).unwrap();
        assert_eq!(tar.len() as u64, size(&manifest, &films));

        for chunk in [1, 7, 512, 100_000] {
            let stage = dir.join(format!("stage-{chunk}"));
            fs::create_dir_all(&stage).unwrap();
            let mut restore = Restore::new(stage.clone());
            for part in tar.chunks(chunk) {
                restore.write_all(part).unwrap();
            }
            assert_eq!(restore.films, 2);
            assert_eq!(restore.finish(), Some(sample()));
            assert_eq!(
                fs::read(stage.join("films/film").join(&long)).unwrap(),
                b"long name"
            );
            assert_eq!(staged_films(&stage), (2, 1009));
        }

        // Into an empty media folder: films land, order is written once.
        let root = dir.join("restored");
        fs::create_dir_all(root.join("film")).unwrap();
        fs::write(root.join("film/a.mp4"), b"kept").unwrap();
        let stage = dir.join("stage-512");
        assert_eq!(place_films(&stage, &root, &sample()).unwrap(), 1);
        assert_eq!(fs::read(root.join("film/a.mp4")).unwrap(), b"kept");
        assert_eq!(
            fs::read(root.join("film").join(&long)).unwrap(),
            b"long name"
        );
        assert_eq!(media::read_order(&root.join("film")), ["b.mp4", "a.mp4"]);
        // A folder that cannot take the order file does not stop the restore.
        use std::os::unix::fs::PermissionsExt;
        fs::remove_file(root.join("film").join(media::ORDER_FILE)).unwrap();
        fs::set_permissions(root.join("film"), fs::Permissions::from_mode(0o555)).unwrap();
        assert_eq!(
            place_films(&dir.join("stage-7"), &root, &sample()).unwrap(),
            0
        );
        fs::set_permissions(root.join("film"), fs::Permissions::from_mode(0o755)).unwrap();
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn restore_refuses_other_files() {
        let dir = tempdir();
        let manifest = serde_json::to_vec(&sample().to_json()).unwrap();
        // A film before the manifest, a bad path, a stray entry type.
        let mut wrong_first = Vec::new();
        wrong_first.extend_from_slice(&header("films/0", 1, b'0'));
        let mut stray = Vec::new();
        stray.extend_from_slice(&header(MANIFEST, manifest.len() as u64, b'0'));
        stray.extend_from_slice(&manifest);
        stray.resize(padded(stray.len() as u64) as usize, 0);
        let mut bad_path = stray.clone();
        stray.extend_from_slice(&header("link", 0, b'2'));
        let record = pax_record("films/../../etc/passwd.mp4");
        bad_path.extend_from_slice(&header("PaxHeaders/0", record.len() as u64, b'x'));
        bad_path.extend_from_slice(&record);
        bad_path.resize(padded(bad_path.len() as u64) as usize, 0);
        bad_path.extend_from_slice(&header("films/0", 1, b'0'));
        for tar in [wrong_first, stray, bad_path] {
            let stage = dir.join(crate::auth::random_token());
            fs::create_dir_all(&stage).unwrap();
            assert!(Restore::new(stage).write_all(&tar).is_err());
        }
        // Cut off: no settings.
        let mut cut = Vec::new();
        write(&mut cut, &manifest, &[]).unwrap();
        cut.truncate(700);
        let stage = dir.join("cut");
        fs::create_dir_all(&stage).unwrap();
        let mut restore = Restore::new(stage);
        restore.write_all(&cut).unwrap();
        assert_eq!(restore.finish(), None);
        fs::remove_dir_all(dir).unwrap();
    }
}
