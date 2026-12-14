//! Channel line-up of the whole TV (internet and own channels), as the TV
//! lists it in channels.json (dede-lineup-apply), and the channels the guard
//! noted as dead (dead.json). The page edits a draft (positions into that
//! list) until it is saved.
use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

const MAX_FILE: u64 = 4 * 1024 * 1024;
pub const MAX_CHANNELS: usize = 2000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub key: String,
    pub name: String,
    pub own: bool,
    /// None while blocked.
    pub number: Option<u32>,
}

fn read_json(path: &Path) -> Option<Value> {
    if fs::metadata(path).ok()?.len() > MAX_FILE {
        return None;
    }
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

/// Every channel the TV knows, in the TV's order (blocked ones included).
pub fn read(dir: &Path) -> Vec<Entry> {
    let Some(value) = read_json(&dir.join("channels.json")) else {
        return Vec::new();
    };
    value["channels"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|c| {
                    let key = c["key"].as_str()?;
                    if !(key.starts_with("iptv:") || key.starts_with("own:")) {
                        return None;
                    }
                    Some(Entry {
                        key: key.to_string(),
                        name: c["name"].as_str().unwrap_or("").to_string(),
                        own: key.starts_with("own:"),
                        number: c["number"].as_u64().and_then(|n| u32::try_from(n).ok()),
                    })
                })
                .take(MAX_CHANNELS)
                .collect()
        })
        .unwrap_or_default()
}

pub fn dead(dir: &Path) -> HashSet<String> {
    read_json(&dir.join("dead.json"))
        .and_then(|v| v.as_object().map(|o| o.keys().cloned().collect()))
        .unwrap_or_default()
}

/// Positions "3,0,1,2" into a list of `len`: each exactly once.
pub fn parse_order(raw: &str, len: usize) -> Option<Vec<usize>> {
    if raw.is_empty() {
        return (len == 0).then(Vec::new);
    }
    let order: Vec<usize> = raw
        .split(',')
        .map(|p| p.parse().ok().filter(|&i| i < len))
        .collect::<Option<_>>()?;
    let unique: HashSet<_> = order.iter().collect();
    (order.len() == len && unique.len() == len).then_some(order)
}

/// Positions of blocked channels; unknown or repeated ones are refused.
pub fn parse_set(raw: &str, len: usize) -> Option<HashSet<usize>> {
    if raw.is_empty() {
        return Some(HashSet::new());
    }
    let list: Vec<usize> = raw
        .split(',')
        .map(|p| p.parse().ok().filter(|&i| i < len))
        .collect::<Option<_>>()?;
    let set: HashSet<usize> = list.iter().copied().collect();
    (set.len() == list.len()).then_some(set)
}

pub fn join(list: impl IntoIterator<Item = usize>) -> String {
    list.into_iter()
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

/// The draft after one button: "up:<row>", "down:<row>" or "toggle:<row>"
/// (rows count in the draft's order). None for anything else.
pub fn edit(order: &mut [usize], blocked: &mut HashSet<usize>, action: &str) -> Option<()> {
    let (what, row) = action.split_once(':')?;
    let row: usize = row.parse().ok().filter(|&r| r < order.len())?;
    match what {
        "up" if row > 0 => order.swap(row, row - 1),
        "down" if row + 1 < order.len() => order.swap(row, row + 1),
        "up" | "down" => {}
        "toggle" => {
            let channel = order[row];
            if !blocked.remove(&channel) {
                blocked.insert(channel);
            }
        }
        _ => return None,
    }
    Some(())
}

/// Numbers the draft would give: visible channels 1, 2, 3 ... in order.
pub fn numbers(order: &[usize], blocked: &HashSet<usize>) -> Vec<Option<u32>> {
    let mut next = 0;
    order
        .iter()
        .map(|i| {
            if blocked.contains(i) {
                None
            } else {
                next += 1;
                Some(next)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_tv_list_and_dead_channels() {
        let dir = std::env::temp_dir().join(format!("dede-lineup-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("channels.json"),
            r#"{"channels": [{"key": "iptv:trt1", "name": "TRT 1", "kind": "iptv", "number": 1},
                {"key": "own:Film", "name": "Film", "kind": "own", "number": null},
                {"key": "evil", "name": "x", "number": 3}]}"#,
        )
        .unwrap();
        fs::write(dir.join("dead.json"), r#"{"iptv:trt1": 1765000000}"#).unwrap();
        let list = read(&dir);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].number, Some(1));
        assert!(list[1].own && list[1].number.is_none());
        assert!(dead(&dir).contains("iptv:trt1"));
        assert!(read(&dir.join("missing")).is_empty());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn order_and_blocked_positions_are_checked() {
        assert_eq!(parse_order("2,0,1", 3), Some(vec![2, 0, 1]));
        for bad in ["0,1", "0,0,1", "0,1,3", "a,b,c", "0,1,2,"] {
            assert_eq!(parse_order(bad, 3), None, "{bad}");
        }
        assert_eq!(parse_order("", 0), Some(vec![]));
        assert_eq!(parse_set("", 3), Some(HashSet::new()));
        assert_eq!(parse_set("2", 3), Some(HashSet::from([2])));
        assert_eq!(parse_set("2,2", 3), None);
        assert_eq!(parse_set("5", 3), None);
    }

    #[test]
    fn buttons_move_and_block() {
        let (mut order, mut blocked) = (vec![0, 1, 2], HashSet::new());
        edit(&mut order, &mut blocked, "up:2").unwrap();
        assert_eq!(order, [0, 2, 1]);
        edit(&mut order, &mut blocked, "up:0").unwrap();
        edit(&mut order, &mut blocked, "down:2").unwrap();
        assert_eq!(order, [0, 2, 1]);
        edit(&mut order, &mut blocked, "toggle:1").unwrap();
        assert_eq!(blocked, HashSet::from([2]));
        assert_eq!(numbers(&order, &blocked), [Some(1), None, Some(2)]);
        edit(&mut order, &mut blocked, "toggle:1").unwrap();
        assert!(blocked.is_empty());
        for bad in ["up:3", "left:0", "toggle", "up:-1"] {
            assert!(edit(&mut order, &mut blocked, bad).is_none(), "{bad}");
        }
    }
}
