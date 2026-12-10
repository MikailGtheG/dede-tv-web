//! IPv6 remote access behind DS-Lite: the router at the device's place, the
//! name remote devices use (DynDNS or MyFRITZ!), the device's own address and
//! the DynDNS status (`/etc/dede-tv/ipv6.conf`, `/run/dede-dyndns/status.json`).
use std::fs;
use std::net::Ipv6Addr;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Router {
    Vodafone,
    Fritzbox,
}

impl Router {
    pub fn key(self) -> &'static str {
        match self {
            Router::Vodafone => "vodafone",
            Router::Fritzbox => "fritzbox",
        }
    }

    pub fn parse(value: &str) -> Option<Router> {
        match value {
            "vodafone" => Some(Router::Vodafone),
            "fritzbox" => Some(Router::Fritzbox),
            _ => None,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct State {
    pub router: Router,
    pub name: Option<String>,
    pub dyndns: bool,
    /// The device's stable public IPv6 address.
    pub address: Option<Ipv6Addr>,
    /// DynDNS: "ok", "failed" or "no-ipv6", with the provider's answer.
    pub dyndns_state: Option<(String, String)>,
}

pub fn read(config: &Path, if_inet6: &Path, status: &Path) -> State {
    let mut state = State {
        router: Router::Vodafone,
        name: None,
        dyndns: false,
        address: stable_address(&fs::read_to_string(if_inet6).unwrap_or_default()),
        dyndns_state: None,
    };
    for line in fs::read_to_string(config).unwrap_or_default().lines() {
        match line.split_once('=') {
            Some(("ROUTER", value)) => state.router = Router::parse(value).unwrap_or(state.router),
            Some(("NAME", value)) if valid_hostname(value) => state.name = Some(value.to_string()),
            Some(("DYNDNS", value)) => state.dyndns = value == "on",
            _ => {}
        }
    }
    if state.dyndns {
        let status: serde_json::Value = fs::read_to_string(status)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        if let Some(kind) = status["state"].as_str() {
            let answer = status["answer"].as_str().unwrap_or("");
            state.dyndns_state = Some((kind.to_string(), answer.chars().take(60).collect()));
        }
    }
    state
}

/// Same choice as dede-dyndns: global unicast, not temporary, deprecated or
/// tentative, not on a tunnel interface.
pub fn stable_address(if_inet6: &str) -> Option<Ipv6Addr> {
    for line in if_inet6.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let [raw, _, _, scope, flags, name] = fields.as_slice() else {
            continue;
        };
        let (Ok(raw), Ok(flags)) = (
            u128::from_str_radix(raw, 16),
            u32::from_str_radix(flags, 16),
        ) else {
            continue;
        };
        if *scope != "00"
            || ["lo", "wg", "tailscale"]
                .iter()
                .any(|p| name.starts_with(p))
            || flags & (0x01 | 0x08 | 0x20 | 0x40) != 0
        {
            continue;
        }
        let address = Ipv6Addr::from(raw);
        if address.segments()[0] & 0xe000 == 0x2000 {
            return Some(address);
        }
    }
    None
}

pub fn valid_hostname(name: &str) -> bool {
    let labels: Vec<&str> = name.split('.').collect();
    (4..=253).contains(&name.len())
        && labels.len() >= 2
        && labels.iter().all(|l| {
            (1..=63).contains(&l.len())
                && l.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
                && !l.starts_with('-')
                && !l.ends_with('-')
        })
}

/// An https update URL with the `<ipv6>` placeholder (checked again by the helper).
pub fn valid_update_url(url: &str) -> bool {
    url.len() <= 512
        && url.starts_with("https://")
        && url.contains("<ipv6>")
        && !url.contains('#')
        && url.chars().all(|c| c.is_ascii_graphic())
}

#[cfg(test)]
mod tests {
    use super::*;

    const IF_INET6: &str = "\
00000000000000000000000000000001 01 80 10 80       lo
fe80000000000000021122fffe334455 02 40 20 80   enp0s3
2a0212340000000011aabbccddeeff00 02 40 00 01   enp0s3
2a0212340000000002112233fe445566 02 40 00 00   enp0s3
";

    #[test]
    fn picks_the_stable_address() {
        assert_eq!(
            stable_address(IF_INET6),
            Some("2a02:1234::211:2233:fe44:5566".parse().unwrap())
        );
        assert_eq!(stable_address(""), None);
    }

    #[test]
    fn reads_settings_and_status() {
        let dir = std::env::temp_dir().join(format!("dede-ipv6-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("ipv6.conf"),
            "ROUTER=fritzbox\nNAME=opa.dedyn.io\nDYNDNS=on\n",
        )
        .unwrap();
        fs::write(dir.join("if_inet6"), IF_INET6).unwrap();
        fs::write(
            dir.join("status.json"),
            r#"{"state":"failed","answer":"badauth"}"#,
        )
        .unwrap();
        let state = read(
            &dir.join("ipv6.conf"),
            &dir.join("if_inet6"),
            &dir.join("status.json"),
        );
        assert_eq!(state.router, Router::Fritzbox);
        assert_eq!(state.name.as_deref(), Some("opa.dedyn.io"));
        assert_eq!(
            state.dyndns_state,
            Some(("failed".into(), "badauth".into()))
        );
        let empty = read(&dir.join("x"), &dir.join("x"), &dir.join("x"));
        assert_eq!(
            (empty.router, empty.name, empty.address),
            (Router::Vodafone, None, None)
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn checks_names_and_urls() {
        assert!(valid_hostname("dede-tv.abc123.myfritz.net"));
        assert!(
            !valid_hostname("localhost") && !valid_hostname("-a.de") && !valid_hostname("A.de")
        );
        assert!(valid_update_url(
            "https://opa.dedyn.io:t0k%21@update.dedyn.io/?myipv6=<ipv6>&myipv4=preserve"
        ));
        assert!(!valid_update_url("http://x.de/<ipv6>") && !valid_update_url("https://x.de/?ip=1"));
        assert!(!valid_update_url("https://x.de/<ipv6> x"));
    }
}
