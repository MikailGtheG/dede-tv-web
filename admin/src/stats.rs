//! Viewing statistics: the guard's log (viewing-YYYY-MM.csv, one line per
//! channel and at most 5 minutes with a picture) summed per channel.
use std::collections::HashMap;
use std::fs;
use std::path::Path;

const MAX_BYTES: u64 = 32 * 1024 * 1024;
pub const WINDOWS: [u64; 3] = [24 * 3600, 7 * 24 * 3600, 30 * 24 * 3600];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub start: u64,
    pub seconds: u64,
    pub key: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    /// Seconds in the last 24 h, 7 days, 30 days, and in the whole log.
    pub seconds: [u64; 4],
}

/// The log files, oldest first; together at most MAX_BYTES.
fn files(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut found: Vec<_> = fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| {
                    p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                        n.starts_with("viewing-") && n.ends_with(".csv") && n.len() == 19
                    }) && p.is_file()
                })
                .collect()
        })
        .unwrap_or_default();
    found.sort();
    let mut total = 0;
    let mut kept = Vec::new();
    for path in found.into_iter().rev() {
        total += fs::metadata(&path).map_or(0, |m| m.len());
        if total > MAX_BYTES {
            break;
        }
        kept.push(path);
    }
    kept.reverse();
    kept
}

/// One CSV line (RFC 4180 quoting) into its fields.
pub fn fields(line: &str) -> Vec<String> {
    let (mut out, mut field, mut quoted, mut chars) =
        (Vec::new(), String::new(), false, line.chars().peekable());
    while let Some(c) = chars.next() {
        match (c, quoted) {
            ('"', true) if chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            ('"', _) => quoted = !quoted,
            (',', false) => out.push(std::mem::take(&mut field)),
            _ => field.push(c),
        }
    }
    out.push(field);
    out
}

pub fn read(dir: &Path) -> Vec<Record> {
    let mut records = Vec::new();
    for path in files(dir) {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        for line in text.lines().skip(1) {
            let f = fields(line);
            if f.len() != 6 {
                continue;
            }
            let (Ok(start), Ok(seconds)) = (f[0].parse(), f[2].parse()) else {
                continue;
            };
            records.push(Record {
                start,
                seconds,
                key: f[4].clone(),
                name: f[5].clone(),
            });
        }
    }
    records
}

/// Per channel (by line-up key, else name), most watched in 30 days first.
pub fn summary(records: &[Record], now: u64) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for r in records {
        let id = if r.key.is_empty() {
            format!("name:{}", r.name)
        } else {
            r.key.clone()
        };
        let i = *index.entry(id).or_insert_with(|| {
            rows.push(Row {
                name: r.name.clone(),
                seconds: [0; 4],
            });
            rows.len() - 1
        });
        // The latest name wins (a renamed channel).
        rows[i].name.clone_from(&r.name);
        let end = r.start + r.seconds;
        for (w, window) in WINDOWS.iter().enumerate() {
            let from = now.saturating_sub(*window);
            let counted = end.min(now).saturating_sub(r.start.max(from));
            rows[i].seconds[w] += counted;
        }
        rows[i].seconds[3] += r.seconds;
    }
    rows.sort_by(|a, b| {
        b.seconds[2]
            .cmp(&a.seconds[2])
            .then(b.seconds[3].cmp(&a.seconds[3]))
            .then(a.name.cmp(&b.name))
    });
    rows
}

/// "2:05" (hours:minutes), "0:00" for under a minute.
pub fn hours(seconds: u64) -> String {
    format!("{}:{:02}", seconds / 3600, seconds / 60 % 60)
}

/// All log files as one CSV (one header).
pub fn export(dir: &Path) -> Vec<u8> {
    let mut out = b"start,start_utc,seconds,number,key,name\n".to_vec();
    for path in files(dir) {
        if let Ok(text) = fs::read(&path) {
            let body = text.splitn(2, |b| *b == b'\n').nth(1).unwrap_or_default();
            out.extend_from_slice(body);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(start: u64, seconds: u64, key: &str, name: &str) -> Record {
        Record {
            start,
            seconds,
            key: key.into(),
            name: name.into(),
        }
    }

    #[test]
    fn csv_fields_with_quotes() {
        assert_eq!(
            fields(r#"1,a,"Film, ""neu""",x"#),
            ["1", "a", r#"Film, "neu""#, "x"]
        );
        assert_eq!(fields(""), [""]);
    }

    #[test]
    fn sums_per_channel_and_window() {
        let now = 100 * 86400;
        let records = [
            record(now - 3600, 1800, "iptv:trt1", "TRT 1"),
            record(now - 3 * 86400, 600, "iptv:trt1", "TRT 1"),
            record(now - 40 * 86400, 7200, "iptv:trt1", "TRT 1"),
            // Started before the 24 h window: only its last 100 s count.
            record(now - 86400 - 200, 300, "own:Film", "Film"),
            record(now - 86400 - 200, 300, "", "Ohne Schlüssel"),
        ];
        let rows = summary(&records, now);
        assert_eq!(rows[0].name, "TRT 1");
        assert_eq!(rows[0].seconds, [1800, 2400, 2400, 9600]);
        assert_eq!(rows[1].seconds, [100, 300, 300, 300]);
        assert_eq!(hours(9600), "2:40");
        assert_eq!(hours(59), "0:00");
    }

    #[test]
    fn reads_and_exports_the_month_files() {
        let dir = std::env::temp_dir().join(format!("dede-stats-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let head = "start,start_utc,seconds,number,key,name\n";
        fs::write(
            dir.join("viewing-2026-11.csv"),
            format!("{head}1,x,60,1,iptv:a,A\n"),
        )
        .unwrap();
        fs::write(
            dir.join("viewing-2026-12.csv"),
            format!("{head}2,x,120,5,own:F,\"F, 2\"\nbroken\n"),
        )
        .unwrap();
        fs::write(dir.join("notes.csv"), "1,x,999,1,iptv:a,A\n").unwrap();
        let records = read(&dir);
        assert_eq!(records.len(), 2);
        assert_eq!(records[1].name, "F, 2");
        let csv = String::from_utf8(export(&dir)).unwrap();
        assert_eq!(csv.matches("start,start_utc").count(), 1);
        assert!(csv.contains("1,x,60,1,iptv:a,A\n") && !csv.contains("999"));
        fs::remove_dir_all(dir).unwrap();
    }
}
