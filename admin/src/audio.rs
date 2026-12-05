//! Sound output: the HDMI/DisplayPort outputs ALSA knows (with the name the
//! TV reports) and the choice in /etc/dede-tv/audio.conf. Kodi's setup
//! service (dede-tv-os) follows the choice.
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    /// `hdmi:<card>:<pin>`, as stored in audio.conf.
    pub key: String,
    /// Name the TV reports while it is connected and on.
    pub name: Option<String>,
}

fn card_id_ok(id: &str) -> bool {
    !id.is_empty() && id.len() <= 16 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Every HDMI/DisplayPort output under `asound` (/proc/asound).
pub fn outputs(asound: &Path) -> Vec<Output> {
    let mut found = Vec::new();
    let Ok(entries) = fs::read_dir(asound) else {
        return found;
    };
    let mut cards: Vec<_> = entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| {
            n.strip_prefix("card")
                .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
        })
        .collect();
    cards.sort();
    for card in cards {
        let dir = asound.join(&card);
        let Ok(id) = fs::read_to_string(dir.join("id")) else {
            continue;
        };
        let id = id.trim();
        if !card_id_ok(id) {
            continue;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut elds: Vec<String> = entries
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| {
                n.strip_prefix("eld#").is_some_and(|rest| {
                    rest.split_once('.').is_some_and(|(a, b)| {
                        !a.is_empty()
                            && !b.is_empty()
                            && b.len() <= 2
                            && (a.to_owned() + b).bytes().all(|c| c.is_ascii_digit())
                    })
                })
            })
            .collect();
        elds.sort();
        for eld in elds {
            let pin = eld.rsplit('.').next().unwrap_or_default();
            let text = fs::read_to_string(dir.join(&eld)).unwrap_or_default();
            let field = |name: &str| {
                text.lines().find_map(|l| {
                    let (key, value) = l.split_once('\t')?;
                    (key.trim() == name).then(|| value.trim().to_string())
                })
            };
            let present = field("monitor_present").as_deref() == Some("1")
                && field("eld_valid").as_deref() == Some("1");
            let name = present.then(|| {
                field("monitor_name")
                    .unwrap_or_default()
                    .chars()
                    .filter(|c| c.is_alphanumeric() || " .+-_".contains(*c))
                    .take(32)
                    .collect::<String>()
            });
            found.push(Output {
                key: format!("hdmi:{id}:{pin}"),
                name,
            });
        }
    }
    found
}

/// `auto`, `internal` or `hdmi:<card>:<pin>`.
pub fn valid(output: &str) -> bool {
    if output == "auto" || output == "internal" {
        return true;
    }
    let mut parts = output.split(':');
    matches!(
        (parts.next(), parts.next(), parts.next(), parts.next()),
        (Some("hdmi"), Some(id), Some(pin), None)
            if card_id_ok(id) && !pin.is_empty() && pin.len() <= 2 && pin.bytes().all(|b| b.is_ascii_digit())
    )
}

/// The stored choice; `auto` when none (or a broken one) is stored.
pub fn choice(config: &Path) -> String {
    fs::read_to_string(config)
        .ok()
        .and_then(|text| {
            text.lines()
                .find_map(|l| l.trim().strip_prefix("AUDIO_OUTPUT=").map(String::from))
        })
        .filter(|c| valid(c))
        .unwrap_or_else(|| "auto".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outputs_choice_and_validation() {
        let dir = std::env::temp_dir().join(format!("dede-audio-{}", crate::auth::random_token()));
        let card = dir.join("card0");
        fs::create_dir_all(&card).unwrap();
        fs::write(card.join("id"), "PCH\n").unwrap();
        fs::write(
            card.join("eld#3.0"),
            "monitor_present\t\t1\neld_valid\t\t1\nmonitor_name\t\tBeyond TV<b>\n",
        )
        .unwrap();
        fs::write(
            card.join("eld#3.1"),
            "monitor_present\t\t0\neld_valid\t\t0\n",
        )
        .unwrap();
        fs::write(card.join("eld#x.1"), "").unwrap();
        assert_eq!(
            outputs(&dir),
            vec![
                Output {
                    key: "hdmi:PCH:0".into(),
                    name: Some("Beyond TVb".into())
                },
                Output {
                    key: "hdmi:PCH:1".into(),
                    name: None
                },
            ]
        );
        let config = dir.join("audio.conf");
        assert_eq!(choice(&config), "auto");
        fs::write(&config, "# x\nAUDIO_OUTPUT=hdmi:PCH:0\n").unwrap();
        assert_eq!(choice(&config), "hdmi:PCH:0");
        fs::write(&config, "AUDIO_OUTPUT=hdmi:../x:0\n").unwrap();
        assert_eq!(choice(&config), "auto");
        for bad in [
            "",
            "hdmi",
            "hdmi:PCH",
            "hdmi:PCH:0:1",
            "hdmi:PCH:123",
            "speaker",
        ] {
            assert!(!valid(bad), "{bad}");
        }
        fs::remove_dir_all(dir).unwrap();
    }
}
