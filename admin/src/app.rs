//! Request handling, independent of the HTTP server library.
use crate::ads;
use crate::apply;
use crate::audio;
use crate::auth::{
    check_new_password, constant_time_eq, random_token, PasswordProblem, PasswordStore, Sessions,
    SetupCode, Throttle,
};
use crate::backup;
use crate::cameras;
use crate::channels::{self, Channel};
use crate::controls;
use crate::html::{self, Notice};
use crate::i18n::{Lang, Text};
use crate::install;
use crate::ipv6;
use crate::lineup;
use crate::media;
use crate::optimize;
use crate::prayer;
use crate::remote;
use crate::stats;
use crate::timezone;
use crate::tv;
use crate::update;
use std::fs;
use std::net::IpAddr;
use std::path::PathBuf;
use std::time::Instant;

pub const MAX_FORM_BYTES: usize = 8 * 1024;
/// Without a data partition films live in memory, which the console's 128 MB
/// memory limit also counts: only short films then.
pub const LIVE_UPLOAD_MAX: u64 = 60 * 1024 * 1024;
const SESSION_COOKIE: &str = "dede_session";
const FORM_COOKIE: &str = "dede_form";
const STYLE: &str = include_str!("../static/style.css");
const LOGO: &str = include_str!("../static/logo.svg");
const TV_JS: &str = include_str!("../static/tv.js");
const CHANNELS_JS: &str = include_str!("../static/channels.js");

pub struct Config {
    pub state_dir: PathBuf,
    pub runtime_dir: PathBuf,
    pub ui_config: PathBuf,
    /// The TV's time zone (dede-admin-apply, read by dede-timezone).
    pub timezone_config: PathBuf,
    /// Ad breaks on own channels (dede-admin-apply, read by dede-virtual-sync).
    pub ads_config: PathBuf,
    pub channels_config: PathBuf,
    pub iptv_config: PathBuf,
    pub remote_config: PathBuf,
    pub remote_control_config: PathBuf,
    pub ipv6_config: PathBuf,
    pub if_inet6: PathBuf,
    pub dyndns_status: PathBuf,
    pub tailscale_config: PathBuf,
    pub update_state: PathBuf,
    pub version_file: PathBuf,
    pub install_state: PathBuf,
    pub sys_block: PathBuf,
    pub mounts: PathBuf,
    pub media_root: PathBuf,
    /// dede-remote's socket for key presses from the browser.
    pub press_socket: PathBuf,
    /// dede-live's socket for the live picture.
    pub live_socket: PathBuf,
    /// End of the developer mode (unix time), written by the root helper.
    pub devmode_until: PathBuf,
    /// ALSA's view of the sound outputs (/proc/asound).
    pub asound: PathBuf,
    pub audio_config: PathBuf,
    /// Channel start measurement, written by dede-measure.
    pub measure_report: PathBuf,
    /// The TV's channel list and dead channels (dede_lineup).
    pub lineup_dir: PathBuf,
    /// The guard's viewing log (stats).
    pub stats_dir: PathBuf,
    /// Progress of the film optimiser.
    pub media_status: PathBuf,
    /// Camera module settings without passwords (dede-admin-apply).
    pub camera_public: PathBuf,
    /// The camera service's report and its recordings.
    pub camera_status: PathBuf,
    pub camera_root: PathBuf,
    /// Prayer times: settings (dede-admin-apply) and dede-prayer's folder.
    pub prayer_config: PathBuf,
    pub prayer_dir: PathBuf,
}

pub struct Request {
    pub method: String,
    pub path: String,
    pub query: String,
    pub host: Option<String>,
    pub origin: Option<String>,
    pub cookie: Option<String>,
    pub remote: IpAddr,
    pub body: Vec<u8>,
}

#[derive(Debug)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
}

impl Response {
    fn html(status: u16, body: String) -> Self {
        Self {
            status,
            headers: vec![("Content-Type", "text/html; charset=utf-8".into())],
            body: body.into_bytes(),
        }
    }

    pub fn empty(status: u16) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    pub fn forbidden(body: String) -> Self {
        Self::html(403, body)
    }

    fn redirect(to: &str) -> Self {
        Self {
            status: 303,
            headers: vec![("Location", to.into())],
            body: Vec::new(),
        }
    }

    fn cookie(mut self, name: &str, value: &str, max_age: u64) -> Self {
        self.headers.push((
            "Set-Cookie",
            format!("{name}={value}; Path=/; HttpOnly; SameSite=Strict; Max-Age={max_age}"),
        ));
        self
    }

    pub fn with_security_headers(mut self) -> Self {
        for (name, value) in [
            (
                "Content-Security-Policy",
                "default-src 'none'; script-src 'self'; connect-src 'self'; style-src 'self'; img-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'",
            ),
            ("X-Content-Type-Options", "nosniff"),
            ("X-Frame-Options", "DENY"),
            // Not "no-referrer": browsers then send `Origin: null` on form
            // POSTs and same_origin() refuses every form.
            ("Referrer-Policy", "same-origin"),
            ("Cache-Control", "no-store"),
        ] {
            self.headers.push((name, value.into()));
        }
        self
    }
}

pub struct App {
    config: Config,
    passwords: PasswordStore,
    setup_code: Option<SetupCode>,
    sessions: Sessions,
    throttle: Throttle,
}

impl App {
    pub fn new(config: Config) -> Self {
        let passwords = PasswordStore::new(config.state_dir.join("password"));
        let mut app = Self {
            config,
            passwords,
            setup_code: None,
            sessions: Sessions::default(),
            throttle: Throttle::default(),
        };
        app.refresh_setup_code(Instant::now());
        app
    }

    fn code_path(&self) -> PathBuf {
        self.config.runtime_dir.join("setup-code")
    }

    /// Keep a valid code published for the TV while no password exists.
    fn refresh_setup_code(&mut self, now: Instant) {
        if self.passwords.is_set() {
            self.setup_code = None;
            let _ = fs::remove_file(self.code_path());
            return;
        }
        if self.setup_code.as_ref().is_none_or(|c| c.expired(now)) {
            let code = SetupCode::generate();
            if let Err(error) = code.publish(&self.code_path()) {
                eprintln!("dede-tv-admin: cannot publish setup code: {error}");
            }
            self.setup_code = Some(code);
        }
    }

    #[cfg(test)]
    pub fn current_setup_code(&self) -> Option<String> {
        self.setup_code.as_ref().map(|c| c.code().to_string())
    }

    fn lang(&self) -> Lang {
        Lang::from_config(&self.config.ui_config)
    }

    pub fn handle(&mut self, request: &Request) -> Response {
        let now = Instant::now();
        let lang = self.lang();
        if request.method == "POST" && !same_origin(request) {
            return Response::html(403, html::rejected(lang));
        }
        let session =
            cookie(request, SESSION_COOKIE).filter(|token| self.sessions.get(token, now).is_some());
        match (request.method.as_str(), request.path.as_str()) {
            ("GET", "/style.css") => Response {
                status: 200,
                headers: vec![("Content-Type", "text/css; charset=utf-8".into())],
                body: STYLE.as_bytes().to_vec(),
            },
            ("GET", "/tv.js") => Response {
                status: 200,
                headers: vec![("Content-Type", "text/javascript; charset=utf-8".into())],
                body: TV_JS.as_bytes().to_vec(),
            },
            ("GET", "/channels.js") => Response {
                status: 200,
                headers: vec![("Content-Type", "text/javascript; charset=utf-8".into())],
                body: CHANNELS_JS.as_bytes().to_vec(),
            },
            ("GET", "/logo.svg") => Response {
                status: 200,
                headers: vec![("Content-Type", "image/svg+xml".into())],
                body: LOGO.as_bytes().to_vec(),
            },
            // The tab icon cannot follow the page colours: the tint of light mode.
            ("GET", "/favicon.svg") => Response {
                status: 200,
                headers: vec![("Content-Type", "image/svg+xml".into())],
                body: LOGO.replace("currentColor", "#a8650a").into_bytes(),
            },
            ("GET", "/") => {
                if !self.passwords.is_set() {
                    Response::redirect("/setup")
                } else if let Some(token) = session {
                    let csrf = self.sessions.get(&token, now).unwrap().csrf.clone();
                    self.with_devmode(lang, Response::html(200, html::home(lang, &csrf, None)))
                } else {
                    Response::redirect("/login")
                }
            }
            ("GET", "/setup") => {
                if self.passwords.is_set() {
                    return Response::redirect("/");
                }
                self.refresh_setup_code(now);
                let token = reusable_form_token(request);
                Response::html(200, html::setup(lang, &token, None)).cookie(
                    FORM_COOKIE,
                    &token,
                    3600,
                )
            }
            ("POST", "/setup") => self.post_setup(request, lang, now),
            ("GET", "/login") => {
                if !self.passwords.is_set() {
                    return Response::redirect("/setup");
                }
                let token = reusable_form_token(request);
                Response::html(200, html::login(lang, &token, None)).cookie(
                    FORM_COOKIE,
                    &token,
                    3600,
                )
            }
            ("POST", "/login") => self.post_login(request, lang, now),
            ("POST", "/logout") => {
                if let Some(token) = session {
                    let form = parse_form(&request.body);
                    let csrf = &self.sessions.get(&token, now).unwrap().csrf;
                    if !constant_time_eq(field(&form, "csrf").as_bytes(), csrf.as_bytes()) {
                        return Response::html(403, html::rejected(lang));
                    }
                    self.sessions.remove(&token);
                }
                Response::redirect("/login").cookie(SESSION_COOKIE, "", 0)
            }
            _ => match session {
                Some(token) => {
                    let csrf = self.sessions.get(&token, now).unwrap().csrf.clone();
                    let reply = self.signed_in(request, lang, &csrf);
                    self.with_devmode(lang, reply)
                }
                None if self.passwords.is_set() => Response::redirect("/login"),
                None => Response::redirect("/setup"),
            },
        }
    }

    fn devmode_left(&self) -> Option<u64> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        apply::devmode_left(&self.config.devmode_until, now)
    }

    /// While the developer mode is on, every signed-in page says so.
    fn with_devmode(&self, lang: Lang, mut reply: Response) -> Response {
        let Some(left) = self.devmode_left() else {
            return reply;
        };
        let page = reply
            .headers
            .iter()
            .any(|(name, value)| *name == "Content-Type" && value.starts_with("text/html"));
        if page {
            let banner = format!("<body>\n{}", html::devmode_banner(lang, left));
            reply.body = String::from_utf8_lossy(&reply.body)
                .replacen("<body>\n", &banner, 1)
                .into_bytes();
        }
        reply
    }

    fn language_page(&self, lang: Lang, csrf: &str) -> String {
        let zone = timezone::current(&self.config.timezone_config);
        html::language(lang, csrf, &zone, &timezone::local_clock())
    }

    fn controls_page(
        &self,
        lang: Lang,
        csrf: &str,
        state: &controls::State,
        notice: Option<Notice>,
    ) -> String {
        let outputs = audio::outputs(&self.config.asound);
        let chosen = audio::choice(&self.config.audio_config);
        html::controls(lang, csrf, state, (&outputs, &chosen), notice)
    }

    fn system_page(
        &self,
        request: &Request,
        lang: Lang,
        csrf: &str,
        notice: Option<Notice>,
    ) -> Response {
        let devmode = self
            .devmode_left()
            .map(|left| (left, ssh_host(request.host.as_deref())));
        Response::html(
            200,
            html::system(
                lang,
                csrf,
                self.film_bytes(),
                measure_report(&self.config.measure_report).is_some(),
                devmode,
                notice,
            ),
        )
    }

    /// Session token's CSRF value if the request carries a valid session.
    pub fn session_csrf(&self, cookie_header: Option<&str>) -> Option<String> {
        let request = Request {
            method: String::new(),
            path: String::new(),
            query: String::new(),
            host: None,
            origin: None,
            cookie: cookie_header.map(String::from),
            remote: IpAddr::from([0, 0, 0, 0]),
            body: Vec::new(),
        };
        let token = cookie(&request, SESSION_COOKIE)?;
        self.sessions
            .get(&token, Instant::now())
            .map(|s| s.csrf.clone())
    }

    fn channel_list(&self) -> Result<Vec<Channel>, ()> {
        channels::read(&self.config.channels_config).map_err(|e| {
            eprintln!("dede-tv-admin: {e}");
        })
    }

    /// Folder of channel `number`, for streaming uploads outside the lock.
    pub fn upload_target(&self, number: u32) -> Option<PathBuf> {
        let list = self.channel_list().ok()?;
        let channel = list.iter().find(|c| c.number == number)?;
        media::channel_dir(&self.config.media_root, &channel.folder).ok()
    }

    /// Everything a backup holds; with `films` also every film.
    pub fn backup_plan(&self, films: bool) -> Option<(Vec<u8>, Vec<backup::Film>)> {
        let list = self.channel_list().ok()?;
        let mut settings = backup::Settings {
            language: Some(self.lang().code().to_string()),
            ..backup::Settings::default()
        };
        let mut items = Vec::new();
        for channel in &list {
            let dir = media::channel_dir(&self.config.media_root, &channel.folder);
            let found = dir
                .as_ref()
                .ok()
                .and_then(|d| media::list(d).ok())
                .unwrap_or_default();
            settings.order.insert(
                channel.folder.clone(),
                found.iter().map(|f| f.name.clone()).collect(),
            );
            if let (true, Ok(dir)) = (films, &dir) {
                items.extend(found.into_iter().map(|f| backup::Film {
                    folder: channel.folder.clone(),
                    path: dir.join(&f.name),
                    name: f.name,
                    bytes: f.bytes,
                }));
            }
        }
        settings.channels = list;
        let iptv = fs::read_to_string(&self.config.iptv_config).unwrap_or_default();
        let value = |key: &str| {
            iptv.lines()
                .find_map(|l| l.trim().strip_prefix(key))
                .map(str::to_string)
        };
        settings.iptv = value("M3U_URL=").map(|m3u| (m3u, value("EPG_URL=").unwrap_or_default()));
        if self.config.remote_control_config.exists() {
            settings.remote = Some(controls::read(&self.config.remote_control_config));
        }
        if self.config.ipv6_config.exists() {
            let state = self.ipv6_state();
            settings.ipv6 = Some((
                state.router.key().to_string(),
                state.name.unwrap_or_default(),
            ));
        }
        // Only what a restore accepts goes into the file.
        backup::Settings::from_json(&settings.to_json())?;
        Some((serde_json::to_vec_pretty(&settings.to_json()).ok()?, items))
    }

    /// Where a restore upload is staged; older stages are removed.
    pub fn new_stage(&self) -> Option<(String, PathBuf)> {
        backup::remove_stages(&self.config.media_root);
        let token = random_token();
        let dir = self
            .config
            .media_root
            .join(format!("{}{token}", backup::STAGE_PREFIX));
        fs::create_dir(&dir).ok()?;
        Some((token, dir))
    }

    fn film_bytes(&self) -> u64 {
        self.backup_plan(true)
            .map(|(_, films)| films.iter().map(|f| f.bytes).sum())
            .unwrap_or(0)
    }

    /// Free and total bytes for films.
    fn space(&self) -> Option<(u64, u64)> {
        media::space(&self.config.media_root)
    }

    /// The recording a download link names, for a signed-in session.
    pub fn camera_clip(&self, cookie: Option<&str>, query: &str) -> Option<PathBuf> {
        self.session_csrf(cookie)?;
        cameras::clip_path(
            &self.config.camera_root,
            &query_value(query, "camera")?,
            &query_value(query, "name")?,
            query_value(query, "relay").as_deref() == Some("1"),
        )
    }

    pub fn prayer_dir(&self) -> PathBuf {
        self.config.prayer_dir.clone()
    }

    pub fn live_socket(&self) -> PathBuf {
        self.config.live_socket.clone()
    }

    pub fn lang_now(&self) -> Lang {
        self.lang()
    }

    fn signed_in(&mut self, request: &Request, lang: Lang, csrf: &str) -> Response {
        if request.method == "POST" {
            let form = parse_form(&request.body);
            if !constant_time_eq(field(&form, "csrf").as_bytes(), csrf.as_bytes()) {
                return Response::html(403, html::rejected(lang));
            }
            return self.signed_in_post(request, lang, csrf, &form);
        }
        if request.method != "GET" {
            return Response::html(405, html::rejected(lang));
        }
        let notice = notice_from_query(&request.query);
        let parts: Vec<&str> = request.path.trim_matches('/').split('/').collect();
        match parts.as_slice() {
            ["stats"] => {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| d.as_secs());
                let rows = stats::summary(&stats::read(&self.config.stats_dir), now);
                Response::html(200, html::stats(lang, csrf, &rows))
            }
            ["ads"] => {
                let settings = ads::read(&self.config.ads_config);
                let channels: Vec<String> = self
                    .channel_list()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|c| c.name)
                    .collect();
                let spots = ads::dir(&self.config.media_root)
                    .and_then(|d| media::list(&d))
                    .unwrap_or_default();
                Response::html(
                    200,
                    html::ads(lang, csrf, &settings, &channels, &spots, notice),
                )
            }
            ["prayer"] => {
                let config = prayer::read_config(&self.config.prayer_config);
                let dir = &self.config.prayer_dir;
                let wait = std::time::Duration::from_secs(4);
                let ulke = query_value(&request.query, "ulke").filter(|v| prayer::valid_id(v));
                let sehir = query_value(&request.query, "sehir").filter(|v| prayer::valid_id(v));
                let mut lists = vec![("ulke", prayer::list_or_fetch(dir, "ulkeler", wait))];
                if let Some(ulke) = &ulke {
                    lists.push((
                        "sehir",
                        prayer::list_or_fetch(dir, &format!("sehirler-{ulke}"), wait),
                    ));
                }
                if let (Some(_), Some(sehir)) = (&ulke, &sehir) {
                    lists.push((
                        "ilce",
                        prayer::list_or_fetch(dir, &format!("ilceler-{sehir}"), wait),
                    ));
                }
                let today = prayer::local_today();
                let (days, last) = prayer::days(dir, &config.place_id, &today, 2);
                let ezan = fs::metadata(prayer::ezan_file(dir)).map(|m| m.len()).ok();
                Response::html(
                    200,
                    html::prayer(
                        lang,
                        csrf,
                        &config,
                        (ulke.as_deref(), sehir.as_deref()),
                        &lists,
                        &days,
                        last.as_deref(),
                        ezan,
                        notice,
                    ),
                )
            }
            ["cameras"] => {
                let settings = cameras::read_settings(&self.config.camera_public);
                let status = cameras::read_status(&self.config.camera_status);
                let clips: Vec<_> = settings
                    .cameras
                    .iter()
                    .map(|c| {
                        (
                            c.name.clone(),
                            cameras::clips(&self.config.camera_root, &c.name),
                        )
                    })
                    .collect();
                Response::html(
                    200,
                    html::cameras(lang, csrf, &settings, status.as_ref(), &clips, notice),
                )
            }
            ["stats", "viewing.csv"] => Response {
                status: 200,
                headers: vec![
                    ("Content-Type", "text/csv; charset=utf-8".into()),
                    (
                        "Content-Disposition",
                        r#"attachment; filename="dede-tv-sehstatistik.csv""#.into(),
                    ),
                    ("Cache-Control", "no-store".into()),
                ],
                body: stats::export(&self.config.stats_dir),
            },
            ["lineup"] => {
                let list = lineup::read(&self.config.lineup_dir);
                let order: Vec<usize> = (0..list.len()).collect();
                let blocked = (0..list.len())
                    .filter(|&i| list[i].number.is_none())
                    .collect();
                let dead = lineup::dead(&self.config.lineup_dir);
                Response::html(
                    200,
                    html::lineup(lang, csrf, &list, &order, &blocked, &dead, false, notice),
                )
            }
            ["channels"] => match self.channel_list() {
                Ok(list) => {
                    let films: Vec<usize> = list
                        .iter()
                        .map(|c| {
                            media::channel_dir(&self.config.media_root, &c.folder)
                                .and_then(|d| media::list(&d))
                                .map_or(0, |f| f.len())
                        })
                        .collect();
                    Response::html(
                        200,
                        html::channels(
                            lang,
                            csrf,
                            &list,
                            &films,
                            optimize::read(&self.config.media_status)
                                .map(|mut status| {
                                    status.pending =
                                        self.config.media_root.join(optimize::REQUEST).exists();
                                    status
                                })
                                .as_ref(),
                            notice,
                        ),
                    )
                }
                Err(()) => Response::html(
                    500,
                    html::channels(
                        lang,
                        csrf,
                        &[],
                        &[],
                        None,
                        Some(Notice::Error(Text::ConfigUnreadable)),
                    ),
                ),
            },
            ["channels", "new"] => {
                let list = self.channel_list().unwrap_or_default();
                let number = channels::suggest_number(&list).to_string();
                Response::html(200, html::new_channel(lang, csrf, "", &number, notice))
            }
            ["channels", n] => {
                let Some((channel, films)) = self.channel_with_films(n) else {
                    return Response::html(404, html::rejected(lang));
                };
                let notice = notice.or_else(|| {
                    (!self.media_kept()).then_some(Notice::Error(Text::UploadNeedsInstall))
                });
                Response::html(
                    200,
                    html::channel(lang, csrf, &channel, &films, self.space(), notice),
                )
            }
            ["tv"] => Response::html(200, html::tv(lang, csrf, notice)),
            ["language"] => Response::html(200, self.language_page(lang, csrf)),
            ["controls"] => {
                let state = controls::read(&self.config.remote_control_config);
                Response::html(200, self.controls_page(lang, csrf, &state, notice))
            }
            ["iptv"] => {
                let host = apply::iptv_host(&self.config.iptv_config);
                Response::html(200, html::iptv(lang, csrf, host.as_deref(), None))
            }
            ["system"] => self.system_page(request, lang, csrf, notice),
            ["system", "measure.txt"] => match measure_report(&self.config.measure_report) {
                Some(report) => Response {
                    status: 200,
                    headers: vec![
                        ("Content-Type", "text/plain; charset=utf-8".into()),
                        (
                            "Content-Disposition",
                            r#"attachment; filename="dede-tv-messung.txt""#.into(),
                        ),
                        ("Cache-Control", "no-store".into()),
                    ],
                    body: report,
                },
                None => Response::redirect("/system"),
            },
            ["system", "restore", token] => {
                let Some(stage) = backup::stage_dir(&self.config.media_root, token) else {
                    return Response::redirect("/system");
                };
                match backup::read_stage(&stage) {
                    Some(settings) => Response::html(
                        200,
                        html::restore_preview(
                            lang,
                            csrf,
                            token,
                            &settings,
                            backup::staged_films(&stage),
                        ),
                    ),
                    None => Response::redirect("/system?n=restore-bad"),
                }
            }
            ["install"] => {
                let started = query_value(&request.query, "n").as_deref() == Some("started");
                Response::html(200, self.install_page(lang, csrf, started, notice))
            }
            ["updates"] => {
                let state = update::read(&self.config.update_state, &self.config.version_file);
                let started = query_value(&request.query, "n").as_deref() == Some("started");
                Response::html(200, html::updates(lang, csrf, &state, started))
            }
            ["remote", "ipv6"] => {
                Response::html(200, html::ipv6(lang, csrf, &self.ipv6_state(), notice))
            }
            ["remote"] => {
                let mut state = remote::read(&self.config.remote_config);
                // New devices use the IPv6 name (DynDNS or MyFRITZ!) once one
                // is set: with DS-Lite an older address no longer reaches home.
                if let Some(name) = self.ipv6_state().name {
                    state.endpoint = Some(format!("{name}:51820"));
                }
                let home = request
                    .host
                    .as_deref()
                    .filter(|h| !h.starts_with("10.77.0.1:") && *h != "10.77.0.1");
                let tailscale = remote::read_tailscale(&self.config.tailscale_config);
                Response::html(
                    200,
                    html::remote(lang, csrf, home, &state, &tailscale, notice),
                )
            }
            ["apply", id] => {
                let back = query_value(&request.query, "back")
                    .filter(|b| {
                        b.starts_with("/channels")
                            || b == "/language"
                            || b == "/iptv"
                            || b == "/remote"
                            || b == "/controls"
                            || b == "/remote/ipv6"
                            || b == "/system"
                    })
                    .unwrap_or("/channels".into());
                let state = match apply::outcome(&self.config.state_dir, id) {
                    apply::Outcome::Pending => html::ApplyState::Pending,
                    apply::Outcome::Done => {
                        if let Some(report) = apply::report(&self.config.state_dir, id) {
                            return Response::html(200, html::diagnostics(lang, csrf, &report));
                        }
                        if let Some(link) = apply::login_link(&self.config.state_dir, id) {
                            return Response::html(200, html::tailscale_login(lang, csrf, &link));
                        }
                        if let Some((key, device)) = apply::learned_key(&self.config.state_dir, id)
                        {
                            return Response::html(
                                200,
                                html::control_learned(lang, csrf, &key, &device),
                            );
                        }
                        if apply::dev_key(&self.config.state_dir, id).is_some() {
                            return Response::html(200, html::devmode_key(lang, csrf, id));
                        }
                        if let Some(peer) = apply::peer_config(&self.config.state_dir, id) {
                            return Response::html(
                                200,
                                html::wireguard_peer(lang, csrf, id, &peer),
                            );
                        }
                        html::ApplyState::Done
                    }
                    apply::Outcome::Failed(code) => html::ApplyState::Failed(code),
                };
                Response::html(200, html::applying(lang, csrf, state, &back))
            }
            _ => Response::html(404, html::rejected(lang)),
        }
    }

    fn channel_with_films(&self, n: &str) -> Option<(Channel, Vec<media::Film>)> {
        let number = channels::parse_number(n)?;
        let channel = self
            .channel_list()
            .ok()?
            .into_iter()
            .find(|c| c.number == number)?;
        let films = media::channel_dir(&self.config.media_root, &channel.folder)
            .and_then(|dir| media::list(&dir))
            .unwrap_or_default();
        Some((channel, films))
    }

    fn submit(&self, list: &[Channel], back: &str, refresh: bool) -> Response {
        match apply::submit_channels(&self.config.state_dir, list, refresh) {
            Ok(id) => {
                eprintln!("dede-tv-admin: channel change requested ({id})");
                Response::redirect(&format!("/apply/{id}?back={back}"))
            }
            Err(e) => {
                eprintln!("dede-tv-admin: cannot queue change: {e}");
                Response::redirect(&format!("{back}?n=failed"))
            }
        }
    }

    /// New or removed films reach the TV right away: the owner should not have
    /// to know about "send to TV" after an upload.
    pub fn send_films(&self, number: u32) -> Response {
        let back = format!("/channels/{number}");
        match self.channel_list() {
            Ok(list) => self.submit(&list, &back, true),
            Err(_) => Response::redirect(&format!("{back}?n=failed")),
        }
    }

    /// Films are kept on the dede-data partition (live-boot bind mount);
    /// otherwise the TV runs from a CD or stick and they live in memory.
    ///
    /// The console's own sandbox bind-mounts the media folder, so a mount at
    /// that path alone proves nothing: the filesystem of the closest mount
    /// above it decides (overlay or tmpfs = memory).
    pub fn media_kept(&self) -> bool {
        const MEDIA: &str = "/srv/dede-tv/media";
        let mounts = fs::read_to_string(&self.config.mounts).unwrap_or_default();
        let mut closest: Option<(&str, &str)> = None;
        for line in mounts.lines() {
            let mut fields = line.split_whitespace().skip(1);
            let (Some(target), Some(fstype)) = (fields.next(), fields.next()) else {
                continue;
            };
            let covers = target == "/"
                || MEDIA == target
                || MEDIA
                    .strip_prefix(target)
                    .is_some_and(|r| r.starts_with('/'));
            if covers && closest.is_none_or(|(t, _)| target.len() >= t.len()) {
                closest = Some((target, fstype));
            }
        }
        closest.is_some_and(|(_, fstype)| {
            !matches!(
                fstype,
                "overlay" | "tmpfs" | "ramfs" | "squashfs" | "iso9660"
            )
        })
    }

    fn install_disks(&self) -> Vec<install::Disk> {
        let mounts = fs::read_to_string(&self.config.mounts).unwrap_or_default();
        install::disks(&self.config.sys_block, &mounts)
    }

    fn install_page(
        &self,
        lang: Lang,
        csrf: &str,
        started: bool,
        notice: Option<Notice>,
    ) -> String {
        let state = install::read_state(&self.config.install_state);
        html::install(lang, csrf, &self.install_disks(), &state, started, notice)
    }

    fn ipv6_state(&self) -> ipv6::State {
        ipv6::read(
            &self.config.ipv6_config,
            &self.config.if_inet6,
            &self.config.dyndns_status,
        )
    }

    fn queued(
        &self,
        queued: std::io::Result<String>,
        back: &str,
        request: &Request,
        what: &str,
    ) -> Response {
        match queued {
            Ok(id) => {
                eprintln!("dede-tv-admin: {what} requested from {}", request.remote);
                Response::redirect(&format!("/apply/{id}?back={back}"))
            }
            Err(e) => {
                eprintln!("dede-tv-admin: cannot queue change: {e}");
                Response::redirect(&format!("{back}?n=save-failed"))
            }
        }
    }

    /// Interval, the switched-on channels and a priority per spot.
    fn ads_post(&self, request: &Request, form: &[(String, String)]) -> Response {
        let Some(interval) = field(form, "interval")
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|n| (1..=360).contains(n))
        else {
            return Response::redirect("/ads?n=ads-invalid");
        };
        let channels: Vec<String> = form
            .iter()
            .filter(|(k, _)| k == "channel")
            .map(|(_, v)| v.clone())
            .collect();
        let spots = ads::dir(&self.config.media_root)
            .and_then(|d| media::list(&d))
            .unwrap_or_default();
        let mut priorities = std::collections::BTreeMap::new();
        for (i, spot) in spots.iter().enumerate() {
            let value = field(form, &format!("prio_{i}"));
            let Some(p) = value.parse::<u8>().ok().filter(|p| (1..=10).contains(p)) else {
                continue;
            };
            if field(form, &format!("spot_{i}")) == spot.name {
                priorities.insert(ads::stem(&spot.name).to_string(), p);
            }
        }
        self.queued(
            apply::submit_ads(&self.config.state_dir, interval, &channels, &priorities),
            "/ads",
            request,
            "ad breaks",
        )
    }

    /// Apply the saved ad settings again, so the TV picks up the spots as
    /// they are now in the folder (after an upload or a removal).
    pub fn send_ads(&self, request: &Request, what: &str) -> Response {
        let s = ads::read(&self.config.ads_config);
        self.queued(
            apply::submit_ads(
                &self.config.state_dir,
                s.interval_min,
                &s.channels,
                &s.priorities,
            ),
            "/ads",
            request,
            what,
        )
    }

    /// Folder of the ad spots, for streaming uploads outside the lock.
    pub fn ads_target(&self) -> Option<PathBuf> {
        ads::dir(&self.config.media_root).ok()
    }

    /// The place comes as an id (typed, or chosen from the lists); its name
    /// from the chosen list or the lists fetched so far.
    fn prayer_post(&self, request: &Request, form: &[(String, String)]) -> Response {
        let id = field(form, "place_id").trim();
        if !id.is_empty() && !prayer::valid_id(id) {
            return Response::redirect("/prayer?n=place-invalid");
        }
        let name = if id.is_empty() {
            String::new()
        } else {
            prayer::name_for(&self.config.prayer_dir, id).unwrap_or_default()
        };
        let mut ezan = [false; 5];
        for (i, key) in prayer::PRAYERS.iter().enumerate() {
            ezan[i] = field(form, &format!("ezan_{key}")) == "1";
        }
        self.queued(
            apply::submit_prayer(&self.config.state_dir, id, &name, ezan),
            "/prayer",
            request,
            "prayer times",
        )
    }

    /// Rows with an empty name are dropped; the root helper checks again.
    fn cameras_post(&self, request: &Request, form: &[(String, String)]) -> Response {
        let url = field(form, "nc_url").trim();
        let mut rows = Vec::new();
        for i in 0..cameras::MAX_CAMERAS {
            let name = field(form, &format!("cam_name_{i}")).trim();
            if name.is_empty() {
                continue;
            }
            let host = field(form, &format!("cam_host_{i}")).trim();
            rows.push([name, host, field(form, &format!("cam_password_{i}"))]);
        }
        let names_ok = rows.iter().enumerate().all(|(i, [name, host, _])| {
            name.chars().count() <= 40
                && !host.is_empty()
                && host.len() <= 253
                && host
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || ".-:[]".contains(c))
                && rows[..i].iter().all(|other| other[0] != *name)
        });
        if !names_ok
            || !(url.is_empty() || url.starts_with("https://") && apply::plausible_url(url))
        {
            return Response::redirect("/cameras?n=cam-invalid");
        }
        let nextcloud = [
            url,
            field(form, "nc_user").trim(),
            field(form, "nc_password"),
            field(form, "nc_folder").trim(),
        ];
        self.queued(
            apply::submit_cameras(
                &self.config.state_dir,
                field(form, "enabled") == "1",
                nextcloud,
                &rows,
            ),
            "/cameras",
            request,
            "camera settings",
        )
    }

    fn lineup_post(
        &self,
        request: &Request,
        lang: Lang,
        csrf: &str,
        form: &[(String, String)],
    ) -> Response {
        let list = lineup::read(&self.config.lineup_dir);
        let dead = lineup::dead(&self.config.lineup_dir);
        let draft = lineup::parse_order(field(form, "order"), list.len())
            .zip(lineup::parse_set(field(form, "blocked"), list.len()));
        let Some((mut order, mut blocked)) = draft.filter(|_| !list.is_empty()) else {
            let order: Vec<usize> = (0..list.len()).collect();
            let blocked = (0..list.len())
                .filter(|&i| list[i].number.is_none())
                .collect();
            return Response::html(
                200,
                html::lineup(
                    lang,
                    csrf,
                    &list,
                    &order,
                    &blocked,
                    &dead,
                    false,
                    Some(Notice::Error(Text::LineupChanged)),
                ),
            );
        };
        let release = field(form, "release");
        if !release.is_empty() {
            // A playlist refresh can move rows while the form is open.
            let Some(entry) = list.iter().find(|e| e.key == release && !e.own) else {
                return Response::html(400, html::rejected(lang));
            };
            return self.queued(
                apply::submit_dead_release(&self.config.state_dir, &entry.key),
                "/lineup",
                request,
                "dead channel release",
            );
        }
        let act = field(form, "act");
        if act == "save" {
            let keys: Vec<&str> = order.iter().map(|&i| list[i].key.as_str()).collect();
            let mut off: Vec<usize> = blocked.iter().copied().collect();
            off.sort_unstable();
            let off: Vec<&str> = off.iter().map(|&i| list[i].key.as_str()).collect();
            return self.queued(
                apply::submit_lineup(&self.config.state_dir, &keys, &off),
                "/lineup",
                request,
                "channel line-up",
            );
        }
        if lineup::edit(&mut order, &mut blocked, act).is_none() {
            return Response::html(400, html::rejected(lang));
        }
        Response::html(
            200,
            html::lineup(lang, csrf, &list, &order, &blocked, &dead, true, None),
        )
    }

    fn signed_in_post(
        &mut self,
        request: &Request,
        lang: Lang,
        csrf: &str,
        form: &[(String, String)],
    ) -> Response {
        let parts: Vec<&str> = request.path.trim_matches('/').split('/').collect();
        if parts == ["channels", "recompress"] {
            if field(form, "confirm") != "yes"
                || optimize::read(&self.config.media_status)
                    .and_then(|s| s.saved_bytes)
                    .is_none()
            {
                return Response::html(
                    400,
                    html::home(lang, csrf, Some(Notice::Error(Text::ConfigUnreadable))),
                );
            }
            let request = self.config.media_root.join(optimize::REQUEST);
            if let Err(e) = fs::File::create_new(request) {
                if e.kind() != std::io::ErrorKind::AlreadyExists {
                    return Response::html(
                        500,
                        html::home(lang, csrf, Some(Notice::Error(Text::ConfigUnreadable))),
                    );
                }
            }
            return Response::redirect("/channels");
        }
        if let ["apply", id, "forget"] = parts.as_slice() {
            if let Err(e) = apply::forget_peer(&self.config.state_dir, id) {
                eprintln!("dede-tv-admin: cannot clear device access: {e}");
            }
            return Response::redirect("/remote");
        }
        if let ["remote", "ipv6", what @ ..] = parts.as_slice() {
            let queued = match what {
                [] => {
                    let router = ipv6::Router::parse(field(form, "router"));
                    let name = field(form, "name").trim().to_ascii_lowercase();
                    match router {
                        Some(router) if name.is_empty() || ipv6::valid_hostname(&name) => {
                            apply::submit_ipv6(&self.config.state_dir, router.key(), &name)
                        }
                        _ => {
                            return Response::html(
                                200,
                                html::ipv6(
                                    lang,
                                    csrf,
                                    &self.ipv6_state(),
                                    Some(Notice::Error(Text::V6NameInvalid)),
                                ),
                            )
                        }
                    }
                }
                ["dyndns"] => {
                    let url = field(form, "url").trim();
                    if !ipv6::valid_update_url(url) {
                        return Response::html(
                            200,
                            html::ipv6(
                                lang,
                                csrf,
                                &self.ipv6_state(),
                                Some(Notice::Error(Text::V6UrlInvalid)),
                            ),
                        );
                    }
                    apply::submit_dyndns(&self.config.state_dir, url)
                }
                ["dyndns-off"] => apply::submit_dyndns(&self.config.state_dir, ""),
                _ => return Response::redirect("/remote/ipv6"),
            };
            return self.queued(queued, "/remote/ipv6", request, "IPv6 setting");
        }
        if parts.as_slice() == ["remote", "add"] {
            let (name, endpoint) = (field(form, "name").trim(), field(form, "endpoint").trim());
            if !remote::valid_name(name) || !remote::valid_endpoint(endpoint) {
                let state = remote::read(&self.config.remote_config);
                let tailscale = remote::read_tailscale(&self.config.tailscale_config);
                return Response::html(
                    200,
                    html::remote(
                        lang,
                        csrf,
                        None,
                        &state,
                        &tailscale,
                        Some(Notice::Error(Text::WgInvalid)),
                    ),
                );
            }
            return self.queued(
                apply::submit_wireguard_add(&self.config.state_dir, name, endpoint),
                "/remote",
                request,
                "WireGuard device",
            );
        }
        if parts.as_slice() == ["tv", "key"] {
            // The page's script asks for "js=1" and gets no page back.
            let script = field(form, "js") == "1";
            return match tv::press(&self.config.press_socket, field(form, "action")) {
                Ok(()) if script => Response::empty(204),
                Ok(()) => Response::redirect("/tv"),
                Err(e) if e.kind() == std::io::ErrorKind::InvalidInput => {
                    Response::html(400, html::rejected(lang))
                }
                Err(_) if script => Response::empty(503),
                Err(_) => Response::redirect("/tv?n=tv-offline"),
            };
        }
        if let ["controls", "audio", what @ ..] = parts.as_slice() {
            return match what {
                [] => {
                    let output = field(form, "output");
                    if !audio::valid(output) {
                        return Response::redirect("/controls");
                    }
                    self.queued(
                        apply::submit_audio(&self.config.state_dir, output),
                        "/controls",
                        request,
                        "sound output",
                    )
                }
                ["test"] => {
                    // Kodi's setup service plays the tone (group dede reads it).
                    match fs::write(self.config.runtime_dir.join("audio-test"), b"test\n") {
                        Ok(()) => Response::redirect("/controls?n=audio-test"),
                        Err(e) => {
                            eprintln!("dede-tv-admin: cannot ask for the test tone: {e}");
                            Response::redirect("/controls?n=save-failed")
                        }
                    }
                }
                _ => Response::html(404, html::rejected(lang)),
            };
        }
        if let ["controls", what] = parts.as_slice() {
            let action = field(form, "action");
            let known = controls::ACTIONS.contains(&action);
            let queued = match *what {
                "learn" if known => {
                    apply::submit_control(&self.config.state_dir, "remote-learn", Some(action))
                }
                "clear" if known => {
                    apply::submit_control(&self.config.state_dir, "remote-clear", Some(action))
                }
                "clear-all" => apply::submit_control(&self.config.state_dir, "remote-clear", None),
                "volume" => {
                    let start = field(form, "start").trim().parse::<u8>();
                    let max = field(form, "max").trim().parse::<u8>();
                    match (start, max) {
                        (Ok(start), Ok(max)) if (10..=100).contains(&max) && start <= max => {
                            apply::submit_volume(&self.config.state_dir, start, max)
                        }
                        _ => {
                            let state = controls::read(&self.config.remote_control_config);
                            return Response::html(
                                200,
                                self.controls_page(
                                    lang,
                                    csrf,
                                    &state,
                                    Some(Notice::Error(Text::CtlVolumeInvalid)),
                                ),
                            );
                        }
                    }
                }
                _ => return Response::redirect("/controls"),
            };
            return self.queued(queued, "/controls", request, "remote control change");
        }
        if parts.as_slice() == ["install"] {
            let disk = field(form, "disk");
            let offered = self.install_disks().iter().any(|d| d.name == disk);
            if !offered || field(form, "confirm") != "1" {
                return Response::html(
                    200,
                    self.install_page(
                        lang,
                        csrf,
                        false,
                        Some(Notice::Error(Text::InstNeedConfirm)),
                    ),
                );
            }
            return match apply::submit_install(&self.config.state_dir, disk) {
                Ok(_) => {
                    eprintln!(
                        "dede-tv-admin: installation to {disk} requested from {}",
                        request.remote
                    );
                    Response::redirect("/install?n=started")
                }
                Err(e) => {
                    eprintln!("dede-tv-admin: cannot queue change: {e}");
                    Response::redirect("/install?n=save-failed")
                }
            };
        }
        if let ["updates", action] = parts.as_slice() {
            let kind = match *action {
                "check" => "update-check",
                "install" => "update-install",
                _ => return Response::html(404, html::rejected(lang)),
            };
            return match apply::submit_maintenance(&self.config.state_dir, kind) {
                Ok(_) => {
                    eprintln!("dede-tv-admin: {kind} requested from {}", request.remote);
                    // The page refreshes itself until dede-update has an answer.
                    Response::redirect("/updates?n=started")
                }
                Err(e) => {
                    eprintln!("dede-tv-admin: cannot queue change: {e}");
                    Response::redirect("/updates?n=save-failed")
                }
            };
        }
        if let ["system", "restore", token, rest @ ..] = parts.as_slice() {
            let Some(stage) = backup::stage_dir(&self.config.media_root, token) else {
                return Response::redirect("/system");
            };
            let settings = backup::read_stage(&stage);
            let cancel = rest == ["cancel"];
            let Some(settings) = settings.filter(|_| !cancel && rest.is_empty()) else {
                let _ = fs::remove_dir_all(&stage);
                return Response::redirect(if cancel {
                    "/system"
                } else {
                    "/system?n=restore-bad"
                });
            };
            let placed = backup::place_films(&stage, &self.config.media_root, &settings);
            let _ = fs::remove_dir_all(&stage);
            if let Err(e) = placed {
                eprintln!("dede-tv-admin: restoring films failed: {e}");
                return Response::redirect("/system?n=save-failed");
            }
            return self.queued(
                apply::submit_restore(&self.config.state_dir, &settings),
                "/system",
                request,
                "restore",
            );
        }
        if let ["system", "devmode", what @ ..] = parts.as_slice() {
            return self.post_devmode(request, lang, csrf, form, what);
        }
        if let ["system", action] = parts.as_slice() {
            let kind = match *action {
                "diagnostics" => "diagnostics",
                "measure" => "measure",
                "restart-tv" => "restart-tv",
                "reboot" => "reboot",
                _ => return Response::html(404, html::rejected(lang)),
            };
            return self.queued(
                apply::submit_maintenance(&self.config.state_dir, kind),
                "/system",
                request,
                kind,
            );
        }
        if let ["remote", "tailscale", action] = parts.as_slice() {
            let kind = match *action {
                "login" => "tailscale-login",
                "status" => "tailscale-status",
                "logout" => "tailscale-logout",
                _ => return Response::html(404, html::rejected(lang)),
            };
            return self.queued(
                apply::submit_tailscale(&self.config.state_dir, kind),
                "/remote",
                request,
                kind,
            );
        }
        if parts.as_slice() == ["remote", "remove"] {
            let address = field(form, "address");
            let known = remote::read(&self.config.remote_config)
                .devices
                .iter()
                .any(|d| d.address == address);
            if !known {
                return Response::redirect("/remote");
            }
            return self.queued(
                apply::submit_wireguard_remove(&self.config.state_dir, address),
                "/remote",
                request,
                "WireGuard removal",
            );
        }
        if parts.as_slice() == ["lineup"] {
            return self.lineup_post(request, lang, csrf, form);
        }
        if parts.as_slice() == ["cameras"] {
            return self.cameras_post(request, form);
        }
        if parts.as_slice() == ["prayer"] {
            return self.prayer_post(request, form);
        }
        if parts.as_slice() == ["ads"] {
            return self.ads_post(request, form);
        }
        if parts.as_slice() == ["ads", "delete"] {
            let deleted = ads::dir(&self.config.media_root)
                .and_then(|d| media::delete(&d, field(form, "name")));
            if deleted.is_err() {
                return Response::redirect("/ads?n=save-failed");
            }
            // The TV must stop scheduling the spot: apply the settings again.
            return self.send_ads(request, "ad spot removal");
        }
        if parts.as_slice() == ["prayer", "test"] {
            return match fs::write(self.config.runtime_dir.join("ezan-test"), b"test\n") {
                Ok(()) => Response::redirect("/prayer?n=ezan-test"),
                Err(_) => Response::redirect("/prayer?n=save-failed"),
            };
        }
        if parts.as_slice() == ["cameras", "fetch"] {
            let settings = cameras::read_settings(&self.config.camera_public);
            let camera = field(form, "camera");
            let minutes = field(form, "minutes").parse::<u32>().unwrap_or(0);
            let start = cameras::relay_start(field(form, "date"), field(form, "time"));
            let (Some(start), true, true) = (
                start,
                (1..=cameras::MAX_MINUTES).contains(&minutes),
                settings.enabled && settings.cameras.iter().any(|c| c.name == camera),
            ) else {
                return Response::redirect("/cameras?n=fetch-invalid");
            };
            return match cameras::request_relay(&self.config.camera_root, camera, &start, minutes) {
                Ok(()) => {
                    eprintln!(
                        "dede-tv-admin: camera recording asked for from {}",
                        request.remote
                    );
                    Response::redirect("/cameras?n=fetch-queued")
                }
                Err(e) => {
                    eprintln!("dede-tv-admin: cannot ask for the recording: {e}");
                    Response::redirect("/cameras?n=save-failed")
                }
            };
        }
        if parts.as_slice() == ["iptv"] {
            let (m3u, epg) = (field(form, "m3u_url").trim(), field(form, "epg_url").trim());
            if !apply::plausible_url(m3u) || !(epg.is_empty() || apply::plausible_url(epg)) {
                let host = apply::iptv_host(&self.config.iptv_config);
                return Response::html(
                    200,
                    html::iptv(
                        lang,
                        csrf,
                        host.as_deref(),
                        Some(Notice::Error(Text::IptvInvalid)),
                    ),
                );
            }
            return match apply::submit_iptv(&self.config.state_dir, m3u, epg) {
                Ok(id) => {
                    eprintln!(
                        "dede-tv-admin: IPTV source change requested from {}",
                        request.remote
                    );
                    Response::redirect(&format!("/apply/{id}?back=/iptv"))
                }
                Err(e) => {
                    eprintln!("dede-tv-admin: cannot queue change: {e}");
                    Response::html(500, html::rejected(lang))
                }
            };
        }
        if parts.as_slice() == ["timezone"] {
            let zone = field(form, "zone");
            if !timezone::valid(zone) {
                return Response::html(400, self.language_page(lang, csrf));
            }
            return match apply::submit_timezone(&self.config.state_dir, zone) {
                Ok(id) => {
                    eprintln!(
                        "dede-tv-admin: time zone {zone} requested from {}",
                        request.remote
                    );
                    Response::redirect(&format!("/apply/{id}?back=/language"))
                }
                Err(e) => {
                    eprintln!("dede-tv-admin: cannot queue change: {e}");
                    Response::html(500, self.language_page(lang, csrf))
                }
            };
        }
        if parts.as_slice() == ["language"] {
            let Some(choice) = Lang::parse(field(form, "language")) else {
                return Response::html(400, self.language_page(lang, csrf));
            };
            return match apply::submit_language(&self.config.state_dir, choice) {
                Ok(id) => {
                    eprintln!(
                        "dede-tv-admin: language {} requested from {}",
                        choice.code(),
                        request.remote
                    );
                    Response::redirect(&format!("/apply/{id}?back=/language"))
                }
                Err(e) => {
                    eprintln!("dede-tv-admin: cannot queue change: {e}");
                    Response::html(500, self.language_page(lang, csrf))
                }
            };
        }
        let Ok(mut list) = self.channel_list() else {
            return Response::html(
                500,
                html::channels(
                    lang,
                    csrf,
                    &[],
                    &[],
                    None,
                    Some(Notice::Error(Text::ConfigUnreadable)),
                ),
            );
        };
        match parts.as_slice() {
            ["channels", "new"] => {
                let name = field(form, "name").trim().to_string();
                let raw_number = field(form, "number");
                let again = |text| {
                    Response::html(
                        200,
                        html::new_channel(lang, csrf, &name, raw_number, Some(Notice::Error(text))),
                    )
                };
                let number =
                    match channels::check_new(&list, &name, channels::parse_number(raw_number)) {
                        Ok(n) => n,
                        Err(channels::Problem::Name) => return again(Text::NameInvalid),
                        Err(channels::Problem::Number) => return again(Text::NumberInvalid),
                        Err(channels::Problem::NumberTaken) => return again(Text::NumberTaken),
                        Err(channels::Problem::TooMany) => return again(Text::TooManyChannels),
                    };
                let folder = channels::unique_folder(&name, &self.config.media_root, &list);
                if let Err(e) = fs::create_dir(self.config.media_root.join(&folder)) {
                    eprintln!("dede-tv-admin: cannot create channel folder: {e}");
                    return again(Text::FolderFailed);
                }
                list.push(Channel {
                    name,
                    number,
                    folder,
                });
                eprintln!(
                    "dede-tv-admin: channel {number} created from {}",
                    request.remote
                );
                self.submit(&list, &format!("/channels/{number}"), false)
            }
            ["apply"] => {
                let back = field(form, "back");
                let back = if back.starts_with("/channels/")
                    && back[10..].bytes().all(|b| b.is_ascii_digit())
                {
                    back.to_string()
                } else {
                    "/channels".to_string()
                };
                self.submit(&list, &back, true)
            }
            ["channels", n, "delete"] => {
                let Some(number) = channels::parse_number(n) else {
                    return Response::html(404, html::rejected(lang));
                };
                let before = list.len();
                list.retain(|c| c.number != number);
                if list.len() == before {
                    return Response::html(404, html::rejected(lang));
                }
                eprintln!(
                    "dede-tv-admin: channel {number} deleted from {}",
                    request.remote
                );
                self.submit(&list, "/channels", false)
            }
            ["channels", n, "edit"] => {
                let Some((channel, films)) = self.channel_with_films(n) else {
                    return Response::html(404, html::rejected(lang));
                };
                let name = field(form, "name").trim().to_string();
                let problem = |text| {
                    let mut shown = channel.clone();
                    shown.name = name.clone();
                    Response::html(
                        200,
                        html::channel(
                            lang,
                            csrf,
                            &shown,
                            &films,
                            self.space(),
                            Some(Notice::Error(text)),
                        ),
                    )
                };
                let number = match channels::check_edit(
                    &list,
                    channel.number,
                    &name,
                    channels::parse_number(field(form, "number")),
                ) {
                    Ok(n) => n,
                    Err(channels::Problem::Name) => return problem(Text::NameInvalid),
                    Err(channels::Problem::NumberTaken) => return problem(Text::NumberTaken),
                    Err(_) => return problem(Text::NumberInvalid),
                };
                for c in list.iter_mut().filter(|c| c.number == channel.number) {
                    c.name = name.clone();
                    c.number = number;
                }
                eprintln!(
                    "dede-tv-admin: channel {} renamed or renumbered from {}",
                    channel.number, request.remote
                );
                self.submit(&list, &format!("/channels/{number}"), false)
            }
            ["channels", n, "films", "move"] => {
                let Some((channel, _)) = self.channel_with_films(n) else {
                    return Response::html(404, html::rejected(lang));
                };
                let up = field(form, "to") == "up";
                let back = format!("/channels/{}", channel.number);
                match media::channel_dir(&self.config.media_root, &channel.folder)
                    .and_then(|dir| media::move_film(&dir, field(form, "film"), up))
                {
                    Ok(()) => Response::redirect(&format!("{back}?n=order-saved")),
                    Err(e) => {
                        eprintln!("dede-tv-admin: cannot change the film order: {e}");
                        Response::redirect(&format!("{back}?n=failed"))
                    }
                }
            }
            ["channels", n, "films", "delete"] => {
                let Some((channel, _)) = self.channel_with_films(n) else {
                    return Response::html(404, html::rejected(lang));
                };
                let result = media::channel_dir(&self.config.media_root, &channel.folder)
                    .and_then(|dir| media::delete(&dir, field(form, "film")));
                let back = format!("/channels/{}", channel.number);
                match result {
                    Ok(()) => {
                        eprintln!(
                            "dede-tv-admin: film deleted in channel {} from {}",
                            channel.number, request.remote
                        );
                        self.send_films(channel.number)
                    }
                    Err(_) => Response::redirect(&format!("{back}?n=failed")),
                }
            }
            _ => Response::html(404, html::rejected(lang)),
        }
    }

    fn post_devmode(
        &mut self,
        request: &Request,
        lang: Lang,
        csrf: &str,
        form: &[(String, String)],
        what: &[&str],
    ) -> Response {
        let state = &self.config.state_dir;
        match what {
            ["on"] => {
                let now = Instant::now();
                if !self.throttle.allowed(request.remote, now) {
                    return self.system_page(
                        request,
                        lang,
                        csrf,
                        Some(Notice::Error(Text::TooManyAttempts)),
                    );
                }
                if !self.passwords.verify(field(form, "password")) {
                    self.throttle.failed(request.remote, now);
                    eprintln!(
                        "dede-tv-admin: developer mode refused (password) from {}",
                        request.remote
                    );
                    return self.system_page(
                        request,
                        lang,
                        csrf,
                        Some(Notice::Error(Text::WrongPassword)),
                    );
                }
                self.throttle.succeeded(request.remote);
                self.queued(
                    apply::submit_devmode(state, "devmode-on"),
                    "/system",
                    request,
                    "developer mode",
                )
            }
            ["off"] => self.queued(
                apply::submit_devmode(state, "devmode-off"),
                "/system",
                request,
                "developer mode off",
            ),
            ["key", id] => {
                let Some(key) = apply::dev_key(state, id) else {
                    return Response::redirect("/system?n=dev-key-gone");
                };
                if let Err(e) = apply::forget_dev_key(state, id) {
                    eprintln!("dede-tv-admin: cannot delete the developer key: {e}");
                    return Response::redirect("/system?n=save-failed");
                }
                eprintln!(
                    "dede-tv-admin: developer key downloaded from {}",
                    request.remote
                );
                Response {
                    status: 200,
                    headers: vec![
                        ("Content-Type", "application/octet-stream".into()),
                        (
                            "Content-Disposition",
                            r#"attachment; filename="dede-tv-dev.key""#.into(),
                        ),
                        ("Cache-Control", "no-store".into()),
                    ],
                    body: key.into_bytes(),
                }
            }
            _ => Response::html(404, html::rejected(lang)),
        }
    }

    fn post_setup(&mut self, request: &Request, lang: Lang, now: Instant) -> Response {
        if self.passwords.is_set() {
            return Response::redirect("/");
        }
        let form = parse_form(&request.body);
        let Some(token) = form_token(request, &form) else {
            return Response::html(403, html::rejected(lang));
        };
        let again =
            |message| Response::html(200, html::setup(lang, &token, Some(Notice::Error(message))));
        if !self.throttle.allowed(request.remote, now) {
            return again(Text::TooManyAttempts);
        }
        let expired = self.setup_code.as_ref().is_none_or(|c| c.expired(now));
        if expired {
            self.refresh_setup_code(now);
            return again(Text::CodeExpired);
        }
        let code_ok = self
            .setup_code
            .as_ref()
            .is_some_and(|c| c.matches(field(&form, "code"), now));
        if !code_ok {
            self.throttle.failed(request.remote, now);
            return again(Text::WrongCode);
        }
        if let Err(problem) = check_new_password(field(&form, "password"), field(&form, "repeat")) {
            return again(match problem {
                PasswordProblem::TooShort => Text::PasswordTooShort,
                PasswordProblem::TooLong => Text::PasswordTooLong,
                PasswordProblem::Mismatch => Text::PasswordMismatch,
            });
        }
        if let Err(error) = self.passwords.set(field(&form, "password")) {
            eprintln!("dede-tv-admin: cannot store password: {error}");
            return again(Text::SavingFailed);
        }
        eprintln!(
            "dede-tv-admin: administrator password set from {}",
            request.remote
        );
        self.throttle.succeeded(request.remote);
        self.refresh_setup_code(now);
        self.sessions.clear();
        let session = self.sessions.create(now);
        let csrf = self.sessions.get(&session, now).unwrap().csrf.clone();
        Response::html(
            200,
            html::home(lang, &csrf, Some(Notice::Ok(Text::PasswordSaved))),
        )
        .cookie(SESSION_COOKIE, &session, crate::auth::SESSION_TTL.as_secs())
        .cookie(FORM_COOKIE, "", 0)
    }

    fn post_login(&mut self, request: &Request, lang: Lang, now: Instant) -> Response {
        if !self.passwords.is_set() {
            return Response::redirect("/setup");
        }
        let form = parse_form(&request.body);
        let Some(token) = form_token(request, &form) else {
            return Response::html(403, html::rejected(lang));
        };
        if !self.throttle.allowed(request.remote, now) {
            return Response::html(
                200,
                html::login(lang, &token, Some(Notice::Error(Text::TooManyAttempts))),
            );
        }
        if !self.passwords.verify(field(&form, "password")) {
            self.throttle.failed(request.remote, now);
            eprintln!("dede-tv-admin: failed sign-in from {}", request.remote);
            return Response::html(
                200,
                html::login(lang, &token, Some(Notice::Error(Text::WrongPassword))),
            );
        }
        self.throttle.succeeded(request.remote);
        eprintln!("dede-tv-admin: signed in from {}", request.remote);
        let session = self.sessions.create(now);
        Response::redirect("/")
            .cookie(SESSION_COOKIE, &session, crate::auth::SESSION_TTL.as_secs())
            .cookie(FORM_COOKIE, "", 0)
    }
}

/// Notices after a redirect, chosen by a fixed code (never echoed text).
fn notice_from_query(query: &str) -> Option<Notice> {
    match query_value(query, "n")?.as_str() {
        "uploaded" => Some(Notice::Ok(Text::UploadDone)),
        "film-deleted" => Some(Notice::Ok(Text::FilmDeleted)),
        "bad-name" => Some(Notice::Error(Text::UploadBadName)),
        "exists" => Some(Notice::Error(Text::UploadExists)),
        "failed" => Some(Notice::Error(Text::UploadFailed)),
        "needs-install" => Some(Notice::Error(Text::UploadNeedsInstall)),
        "save-failed" => Some(Notice::Error(Text::SavingFailed)),
        "tv-offline" => Some(Notice::Error(Text::TvOffline)),
        "order-saved" => Some(Notice::Ok(Text::OrderSaved)),
        "restore-bad" => Some(Notice::Error(Text::RestoreBad)),
        "restore-needs-install" => Some(Notice::Error(Text::RestoreNeedsInstall)),
        "dev-key-gone" => Some(Notice::Error(Text::DevKeyGone)),
        "audio-test" => Some(Notice::Ok(Text::AudioTestPlayed)),
        "cam-invalid" => Some(Notice::Error(Text::CamInvalid)),
        "fetch-invalid" => Some(Notice::Error(Text::CamFetchInvalid)),
        "fetch-queued" => Some(Notice::Ok(Text::CamFetchQueued)),
        "place-invalid" => Some(Notice::Error(Text::PrayerPlaceInvalid)),
        "ezan-test" => Some(Notice::Ok(Text::PrayerTestPlayed)),
        "ezan-saved" => Some(Notice::Ok(Text::PrayerEzanSaved)),
        "ezan-bad" => Some(Notice::Error(Text::PrayerEzanBad)),
        "spot-deleted" => Some(Notice::Ok(Text::AdsDeleted)),
        "ads-invalid" => Some(Notice::Error(Text::AdsInvalid)),
        _ => None,
    }
}

/// Address for the SSH hint: the console's host without its port.
fn ssh_host(host: Option<&str>) -> String {
    let host = host.unwrap_or_default();
    let bare = match host.strip_prefix('[') {
        Some(rest) => rest.split(']').next().unwrap_or_default(),
        None => host.split(':').next().unwrap_or_default(),
    };
    if !bare.is_empty()
        && bare
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || ".-:".contains(c))
    {
        bare.to_string()
    } else {
        "dede-tv".to_string()
    }
}

pub fn query_value(query: &str, name: &str) -> Option<String> {
    parse_form(query.as_bytes())
        .into_iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v)
}

/// POSTs must come from a page of this server (browser-set Origin).
pub fn same_origin(request: &Request) -> bool {
    match (&request.origin, &request.host) {
        (Some(origin), Some(host)) => {
            origin == &format!("http://{host}") || origin == &format!("https://{host}")
        }
        // Browsers always send Origin on form POSTs; refuse otherwise.
        _ => false,
    }
}

/// The browser's form cookie, or a new one. Browsers may load a page twice
/// (prerendering, reloads in other tabs); a new token on every load would
/// leave the shown form with a token that no longer matches the cookie.
fn reusable_form_token(request: &Request) -> String {
    cookie(request, FORM_COOKIE)
        .filter(|t| t.len() == 64 && t.bytes().all(|b| b.is_ascii_hexdigit()))
        .unwrap_or_else(random_token)
}

/// Pre-login forms: the hidden field must equal the form cookie.
fn form_token(request: &Request, form: &[(String, String)]) -> Option<String> {
    let cookie = cookie(request, FORM_COOKIE)?;
    let submitted = field(form, "form");
    (cookie.len() == 64 && constant_time_eq(cookie.as_bytes(), submitted.as_bytes()))
        .then_some(cookie)
}

fn cookie(request: &Request, name: &str) -> Option<String> {
    request
        .cookie
        .as_deref()?
        .split(';')
        .filter_map(|part| part.trim().split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value.to_string())
        .filter(|value| !value.is_empty())
}

fn field<'a>(form: &'a [(String, String)], name: &str) -> &'a str {
    form.iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
        .unwrap_or("")
}

pub fn parse_form(body: &[u8]) -> Vec<(String, String)> {
    if body.len() > MAX_FORM_BYTES {
        return Vec::new();
    }
    body.split(|b| *b == b'&')
        .filter(|pair| !pair.is_empty())
        .filter_map(|pair| {
            let mut parts = pair.splitn(2, |b| *b == b'=');
            let key = percent_decode(parts.next()?)?;
            let value = percent_decode(parts.next().unwrap_or(b""))?;
            Some((key, value))
        })
        .take(32)
        .collect()
}

fn percent_decode(input: &[u8]) -> Option<String> {
    let mut out = Vec::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        match input[i] {
            b'+' => out.push(b' '),
            b'%' => {
                let hex = input.get(i + 1..i + 3)?;
                out.push(u8::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok()?);
                i += 2;
            }
            byte => out.push(byte),
        }
        i += 1;
    }
    String::from_utf8(out).ok()
}

/// The last channel start measurement (plain text, bounded).
fn measure_report(path: &std::path::Path) -> Option<Vec<u8>> {
    let report = fs::read(path).ok()?;
    (!report.is_empty() && report.len() <= 256 * 1024).then_some(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture {
        app: App,
        dir: PathBuf,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    fn fixture() -> Fixture {
        let dir = std::env::temp_dir().join(format!("dede-app-{}", random_token()));
        fs::create_dir_all(dir.join("state")).unwrap();
        fs::create_dir_all(dir.join("run")).unwrap();
        fs::create_dir_all(dir.join("media")).unwrap();
        let app = App::new(Config {
            state_dir: dir.join("state"),
            runtime_dir: dir.join("run"),
            ui_config: dir.join("ui.conf"),
            timezone_config: dir.join("timezone"),
            ads_config: dir.join("ads.json"),
            channels_config: dir.join("virtual-channels.conf"),
            iptv_config: dir.join("iptv.conf"),
            remote_config: dir.join("remote.conf"),
            remote_control_config: dir.join("remote-control.conf"),
            ipv6_config: dir.join("ipv6.conf"),
            if_inet6: dir.join("if_inet6"),
            dyndns_status: dir.join("dyndns-status.json"),
            tailscale_config: dir.join("tailscale.conf"),
            update_state: dir.join("update.conf"),
            version_file: dir.join("version"),
            install_state: dir.join("install.conf"),
            sys_block: dir.join("sys-block"),
            mounts: dir.join("mounts"),
            media_root: dir.join("media"),
            press_socket: dir.join("press.sock"),
            live_socket: dir.join("live.sock"),
            devmode_until: dir.join("devmode-until"),
            asound: dir.join("asound"),
            audio_config: dir.join("audio.conf"),
            measure_report: dir.join("measure.txt"),
            lineup_dir: dir.join("lineup"),
            stats_dir: dir.join("stats"),
            media_status: dir.join("media-status.json"),
            camera_public: dir.join("cameras-public.json"),
            camera_status: dir.join("camera-status.json"),
            camera_root: dir.join("cameras"),
            prayer_config: dir.join("prayer.json"),
            prayer_dir: dir.join("prayer"),
        });
        Fixture { app, dir }
    }

    fn get(app: &mut App, path: &str, cookie: Option<&str>) -> Response {
        app.handle(&Request {
            method: "GET".into(),
            path: path.split('?').next().unwrap().into(),
            query: path
                .split_once('?')
                .map(|(_, q)| q.to_string())
                .unwrap_or_default(),
            host: Some("tv:8080".into()),
            origin: None,
            cookie: cookie.map(String::from),
            remote: "192.168.1.5".parse().unwrap(),
            body: Vec::new(),
        })
    }

    fn post(app: &mut App, path: &str, cookie: &str, body: &str) -> Response {
        app.handle(&Request {
            method: "POST".into(),
            path: path.split('?').next().unwrap().into(),
            query: path
                .split_once('?')
                .map(|(_, q)| q.to_string())
                .unwrap_or_default(),
            host: Some("tv:8080".into()),
            origin: Some("http://tv:8080".into()),
            cookie: Some(cookie.into()),
            remote: "192.168.1.5".parse().unwrap(),
            body: body.as_bytes().to_vec(),
        })
    }

    fn set_cookie(response: &Response, name: &str) -> Option<String> {
        response
            .headers
            .iter()
            .filter(|(k, _)| *k == "Set-Cookie")
            .filter_map(|(_, v)| v.strip_prefix(&format!("{name}=")))
            .map(|v| v.split(';').next().unwrap().to_string())
            .next()
    }

    fn text(response: &Response) -> String {
        String::from_utf8(response.body.clone()).unwrap()
    }

    fn header<'a>(response: &'a Response, name: &str) -> Option<&'a str> {
        response
            .headers
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.as_str())
    }

    fn complete_setup(f: &mut Fixture) -> String {
        let page = get(&mut f.app, "/setup", None);
        let token = set_cookie(&page, FORM_COOKIE).unwrap();
        let code = f.app.current_setup_code().unwrap();
        let reply = post(
            &mut f.app,
            "/setup",
            &format!("{FORM_COOKIE}={token}"),
            &format!("form={token}&code={code}&password=Mein+Passwort%21&repeat=Mein+Passwort%21"),
        );
        assert!(text(&reply).contains("Das Passwort ist gespeichert."));
        set_cookie(&reply, SESSION_COOKIE).unwrap()
    }

    #[test]
    fn referrer_policy_keeps_the_origin_of_form_posts() {
        // With "no-referrer" browsers send `Origin: null`, and every form
        // would be rejected by same_origin().
        let reply = Response::redirect("/").with_security_headers();
        let policy = header(&reply, "Referrer-Policy").unwrap();
        assert!(
            policy == "same-origin" || policy == "strict-origin",
            "{policy}"
        );
    }

    #[test]
    fn reloading_a_form_keeps_its_token() {
        let mut f = fixture();
        let first = get(&mut f.app, "/setup", None);
        let token = set_cookie(&first, FORM_COOKIE).unwrap();
        let again = get(
            &mut f.app,
            "/setup",
            Some(&format!("{FORM_COOKIE}={token}")),
        );
        assert_eq!(
            set_cookie(&again, FORM_COOKIE).as_deref(),
            Some(token.as_str())
        );
        assert!(text(&again).contains(&token));
        let forged = get(&mut f.app, "/setup", Some(&format!("{FORM_COOKIE}=kurz")));
        assert_ne!(set_cookie(&forged, FORM_COOKIE).as_deref(), Some("kurz"));
    }

    #[test]
    fn first_start_publishes_a_code_and_requires_setup() {
        let mut f = fixture();
        let published = fs::read_to_string(f.dir.join("run/setup-code")).unwrap();
        assert_eq!(Some(published), f.app.current_setup_code());
        let reply = get(&mut f.app, "/", None);
        assert_eq!(reply.status, 303);
        assert_eq!(header(&reply, "Location"), Some("/setup"));
        assert_eq!(
            header(&get(&mut f.app, "/login", None), "Location"),
            Some("/setup")
        );
    }

    #[test]
    fn setup_sets_password_signs_in_and_retires_the_code() {
        let mut f = fixture();
        let session = complete_setup(&mut f);
        assert!(!f.dir.join("run/setup-code").exists());
        assert!(f.app.current_setup_code().is_none());
        let home = get(
            &mut f.app,
            "/",
            Some(&format!("{SESSION_COOKIE}={session}")),
        );
        assert_eq!(home.status, 200);
        assert!(text(&home).contains("Verwaltung"));
        // A second setup is impossible once a password exists.
        assert_eq!(
            header(&get(&mut f.app, "/setup", None), "Location"),
            Some("/")
        );
    }

    #[test]
    fn wrong_code_and_weak_passwords_are_refused() {
        let mut f = fixture();
        let token = set_cookie(&get(&mut f.app, "/setup", None), FORM_COOKIE).unwrap();
        let cookie = format!("{FORM_COOKIE}={token}");
        let code = f.app.current_setup_code().unwrap();
        let wrong = if code == "00000000" {
            "11111111"
        } else {
            "00000000"
        };
        let reply = post(
            &mut f.app,
            "/setup",
            &cookie,
            &format!("form={token}&code={wrong}&password=langes-passwort&repeat=langes-passwort"),
        );
        assert!(text(&reply).contains("Der Code stimmt nicht."));
        let reply = post(
            &mut f.app,
            "/setup",
            &cookie,
            &format!("form={token}&code={code}&password=kurz&repeat=kurz"),
        );
        assert!(text(&reply).contains("zu kurz"));
        let reply = post(
            &mut f.app,
            "/setup",
            &cookie,
            &format!("form={token}&code={code}&password=langes-passwort&repeat=anderes-passwort"),
        );
        assert!(text(&reply).contains("nicht gleich"));
        assert!(!f.app.passwords.is_set());
    }

    #[test]
    fn setup_code_guessing_is_throttled() {
        let mut f = fixture();
        let token = set_cookie(&get(&mut f.app, "/setup", None), FORM_COOKIE).unwrap();
        let cookie = format!("{FORM_COOKIE}={token}");
        let code = f.app.current_setup_code().unwrap();
        let wrong = if code == "00000000" {
            "11111111"
        } else {
            "00000000"
        };
        for _ in 0..5 {
            post(
                &mut f.app,
                "/setup",
                &cookie,
                &format!(
                    "form={token}&code={wrong}&password=langes-passwort&repeat=langes-passwort"
                ),
            );
        }
        let reply = post(
            &mut f.app,
            "/setup",
            &cookie,
            &format!("form={token}&code={code}&password=langes-passwort&repeat=langes-passwort"),
        );
        assert!(text(&reply).contains("Zu viele Versuche"));
        assert!(!f.app.passwords.is_set());
    }

    #[test]
    fn login_and_logout() {
        let mut f = fixture();
        complete_setup(&mut f);
        let token = set_cookie(&get(&mut f.app, "/login", None), FORM_COOKIE).unwrap();
        let cookie = format!("{FORM_COOKIE}={token}");
        let wrong = post(
            &mut f.app,
            "/login",
            &cookie,
            &format!("form={token}&password=falsch"),
        );
        assert!(text(&wrong).contains("Das Passwort stimmt nicht."));
        assert!(set_cookie(&wrong, SESSION_COOKIE).is_none());
        let ok = post(
            &mut f.app,
            "/login",
            &cookie,
            &format!("form={token}&password=Mein+Passwort%21"),
        );
        assert_eq!(header(&ok, "Location"), Some("/"));
        let session = set_cookie(&ok, SESSION_COOKIE).unwrap();
        let session_cookie = format!("{SESSION_COOKIE}={session}");
        let home = text(&get(&mut f.app, "/", Some(&session_cookie)));
        let csrf = home
            .split(r#"name="csrf" value=""#)
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        // Logout without the CSRF token is refused.
        assert_eq!(
            post(&mut f.app, "/logout", &session_cookie, "csrf=nope").status,
            403
        );
        let out = post(
            &mut f.app,
            "/logout",
            &session_cookie,
            &format!("csrf={csrf}"),
        );
        assert_eq!(header(&out, "Location"), Some("/login"));
        assert_eq!(
            header(&get(&mut f.app, "/", Some(&session_cookie)), "Location"),
            Some("/login")
        );
    }

    #[test]
    fn cross_site_and_tokenless_posts_are_refused() {
        let mut f = fixture();
        let token = set_cookie(&get(&mut f.app, "/setup", None), FORM_COOKIE).unwrap();
        let code = f.app.current_setup_code().unwrap();
        let body =
            format!("form={token}&code={code}&password=langes-passwort&repeat=langes-passwort");
        let mut foreign = Request {
            method: "POST".into(),
            path: "/setup".into(),
            query: String::new(),
            host: Some("tv:8080".into()),
            origin: Some("http://evil.example".into()),
            cookie: Some(format!("{FORM_COOKIE}={token}")),
            remote: "192.168.1.5".parse().unwrap(),
            body: body.into_bytes(),
        };
        assert_eq!(f.app.handle(&foreign).status, 403);
        foreign.origin = None;
        assert_eq!(f.app.handle(&foreign).status, 403);
        // Same origin, but the form token does not match the cookie.
        let reply = post(
            &mut f.app,
            "/setup",
            &format!("{FORM_COOKIE}={}", "a".repeat(64)),
            &format!("form={token}&code={code}&password=langes-passwort&repeat=langes-passwort"),
        );
        assert_eq!(reply.status, 403);
        assert!(!f.app.passwords.is_set());
    }

    #[test]
    fn interface_follows_the_configured_language() {
        let mut f = fixture();
        fs::write(f.dir.join("ui.conf"), "LANGUAGE=tr\n").unwrap();
        assert!(text(&get(&mut f.app, "/setup", None)).contains("Kurulum"));
        fs::write(f.dir.join("ui.conf"), "LANGUAGE=en\n").unwrap();
        assert!(text(&get(&mut f.app, "/setup", None)).contains("Setup code from the TV"));
    }

    fn signed_in(f: &mut Fixture) -> (String, String) {
        let session = complete_setup(f);
        let cookie = format!("{SESSION_COOKIE}={session}");
        let home = text(&get(&mut f.app, "/", Some(&cookie)));
        let csrf = home
            .split(r#"name="csrf" value=""#)
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap()
            .to_string();
        (cookie, csrf)
    }

    fn pending_request(f: &Fixture) -> serde_json::Value {
        let dir = f.dir.join("state/requests");
        let entry = fs::read_dir(&dir).unwrap().next().unwrap().unwrap();
        let value = serde_json::from_slice(&fs::read(entry.path()).unwrap()).unwrap();
        fs::remove_file(entry.path()).unwrap();
        value
    }

    #[test]
    fn developer_mode_needs_the_password_and_its_key_downloads_once() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        let refused = post(
            &mut f.app,
            "/system/devmode/on",
            &cookie,
            &format!("csrf={csrf}&password=falsch"),
        );
        assert!(
            text(&refused).contains(&html::escape(crate::i18n::t(Lang::De, Text::WrongPassword)))
        );
        assert!(
            !f.dir.join("state/requests").exists()
                || fs::read_dir(f.dir.join("state/requests"))
                    .unwrap()
                    .next()
                    .is_none()
        );
        let on = post(
            &mut f.app,
            "/system/devmode/on",
            &cookie,
            &format!("csrf={csrf}&password=Mein+Passwort%21"),
        );
        assert!(header(&on, "Location").unwrap().ends_with("?back=/system"));
        let request = pending_request(&f);
        assert_eq!(request["kind"], "devmode-on");
        // The helper answers with the key and the end time.
        let id = request["id"].as_str().unwrap().to_string();
        fs::create_dir_all(f.dir.join("state/results")).unwrap();
        let key = "-----BEGIN OPENSSH PRIVATE KEY-----\nabc\n-----END OPENSSH PRIVATE KEY-----\n";
        fs::write(
            f.dir.join(format!("state/results/{id}.json")),
            serde_json::json!({"id": id, "ok": true, "key": key}).to_string(),
        )
        .unwrap();
        let until = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
            + 8 * 3600;
        fs::write(f.dir.join("devmode-until"), format!("{until}\n")).unwrap();
        let page = text(&get(&mut f.app, &format!("/apply/{id}"), Some(&cookie)));
        assert!(page.contains(&format!(r#"action="/system/devmode/key/{id}""#)));
        assert!(page.contains(r#"<p class="devmode">"#));
        assert!(!page.contains("PRIVATE KEY"));
        let download = post(
            &mut f.app,
            &format!("/system/devmode/key/{id}"),
            &cookie,
            &format!("csrf={csrf}"),
        );
        assert_eq!(text(&download), key);
        assert!(header(&download, "Content-Disposition")
            .unwrap()
            .contains("dede-tv-dev.key"));
        let again = post(
            &mut f.app,
            &format!("/system/devmode/key/{id}"),
            &cookie,
            &format!("csrf={csrf}"),
        );
        assert_eq!(header(&again, "Location"), Some("/system?n=dev-key-gone"));
        assert!(
            !fs::read_to_string(f.dir.join(format!("state/results/{id}.json")))
                .unwrap()
                .contains("PRIVATE")
        );
        // While on: the system page says how to sign in and offers "off".
        let system = text(&get(&mut f.app, "/system", Some(&cookie)));
        assert!(system.contains("8 Std. 0 Min."));
        assert!(system.contains("root@tv"));
        assert!(system.contains(r#"action="/system/devmode/off""#));
        post(
            &mut f.app,
            "/system/devmode/off",
            &cookie,
            &format!("csrf={csrf}"),
        );
        assert_eq!(pending_request(&f)["kind"], "devmode-off");
        fs::remove_file(f.dir.join("devmode-until")).unwrap();
        let system = text(&get(&mut f.app, "/system", Some(&cookie)));
        assert!(!system.contains(r#"class="devmode""#));
        assert!(system.contains(r#"action="/system/devmode/on""#));
    }

    #[test]
    fn sound_output_choice_and_test_tone() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        let card = f.dir.join("asound/card0");
        fs::create_dir_all(&card).unwrap();
        fs::write(card.join("id"), "PCH\n").unwrap();
        fs::write(
            card.join("eld#3.0"),
            "monitor_present\t\t1\neld_valid\t\t1\nmonitor_name\t\tBeyond TV\n",
        )
        .unwrap();
        let page = text(&get(&mut f.app, "/controls", Some(&cookie)));
        assert!(page.contains(r#"name="output" value="auto" checked"#));
        assert!(page.contains(r#"value="hdmi:PCH:0"> Fernseher: Beyond TV (Ausgang 1)"#));
        assert!(page.contains(r#"name="output" value="internal""#));
        let bad = post(
            &mut f.app,
            "/controls/audio",
            &cookie,
            &format!("csrf={csrf}&output=hdmi%3A..%3A0"),
        );
        assert_eq!(header(&bad, "Location"), Some("/controls"));
        let saved = post(
            &mut f.app,
            "/controls/audio",
            &cookie,
            &format!("csrf={csrf}&output=hdmi%3APCH%3A0"),
        );
        assert!(header(&saved, "Location").unwrap().starts_with("/apply/"));
        let request = pending_request(&f);
        assert_eq!(
            (request["kind"].as_str(), request["output"].as_str()),
            (Some("audio"), Some("hdmi:PCH:0"))
        );
        fs::write(f.dir.join("audio.conf"), "AUDIO_OUTPUT=internal\n").unwrap();
        let page = text(&get(&mut f.app, "/controls", Some(&cookie)));
        assert!(page.contains(r#"value="internal" checked"#));
        let test = post(
            &mut f.app,
            "/controls/audio/test",
            &cookie,
            &format!("csrf={csrf}"),
        );
        assert_eq!(header(&test, "Location"), Some("/controls?n=audio-test"));
        assert!(f.dir.join("run/audio-test").exists());
    }

    #[test]
    fn ssh_hint_uses_the_console_address() {
        assert_eq!(ssh_host(Some("192.168.178.20:8080")), "192.168.178.20");
        assert_eq!(ssh_host(Some("[fd00::5]:8080")), "fd00::5");
        assert_eq!(ssh_host(Some("<script>")), "dede-tv");
        assert_eq!(ssh_host(None), "dede-tv");
    }

    #[test]
    fn channel_pages_require_a_session() {
        let mut f = fixture();
        complete_setup(&mut f);
        for path in ["/channels", "/channels/new", "/channels/5", "/apply/00"] {
            assert_eq!(
                header(&get(&mut f.app, path, None), "Location"),
                Some("/login"),
                "{path}"
            );
        }
    }

    #[test]
    fn creating_a_channel_makes_its_folder_and_requests_the_change() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        let page = text(&get(&mut f.app, "/channels/new", Some(&cookie)));
        assert!(page.contains(r#"name="number" value="5""#));
        let reply = post(
            &mut f.app,
            "/channels/new",
            &cookie,
            &format!("csrf={csrf}&name=%C3%87izgi+Film&number=7"),
        );
        let location = header(&reply, "Location").unwrap().to_string();
        assert!(
            location.starts_with("/apply/") && location.ends_with("?back=/channels/7"),
            "{location}"
        );
        assert!(f.dir.join("media/cizgi-film").is_dir());
        let request = pending_request(&f);
        assert_eq!(request["kind"], "virtual-channels");
        assert_eq!(
            request["channels"],
            serde_json::json!([{"name": "Çizgi Film", "number": 7, "folder": "cizgi-film"}])
        );
        // Pending until the root helper answers, then done.
        let status = text(&get(&mut f.app, &location, Some(&cookie)));
        assert!(status.contains(r#"http-equiv="refresh""#));
        let id = location[7..39].to_string();
        fs::create_dir_all(f.dir.join("state/results")).unwrap();
        fs::write(
            f.dir.join(format!("state/results/{id}.json")),
            r#"{"ok":true}"#,
        )
        .unwrap();
        let status = text(&get(&mut f.app, &location, Some(&cookie)));
        assert!(status.contains("Fertig.") && !status.contains("refresh"));
    }

    #[test]
    fn invalid_or_duplicate_channels_are_refused() {
        let mut f = fixture();
        fs::write(
            f.dir.join("virtual-channels.conf"),
            "[Dede Film]\nnumber = 5\nfolder = film\n",
        )
        .unwrap();
        let (cookie, csrf) = signed_in(&mut f);
        for (body, expected) in [
            ("name=Neu&number=5", "schon ein anderer"),
            ("name=Dede+Film&number=6", "neuen Namen"),
            ("name=A%5B1%5D&number=6", "neuen Namen"),
            ("name=Neu&number=0", "1 bis 9999"),
        ] {
            let reply = text(&post(
                &mut f.app,
                "/channels/new",
                &cookie,
                &format!("csrf={csrf}&{body}"),
            ));
            assert!(reply.contains(expected), "{body}");
        }
        assert!(!f.dir.join("state/requests").exists());
        // Without the CSRF token nothing happens.
        assert_eq!(
            post(&mut f.app, "/channels/new", &cookie, "name=Neu&number=6").status,
            403
        );
    }

    #[test]
    fn channel_page_lists_films_and_deletes_them() {
        let mut f = fixture();
        fs::write(
            f.dir.join("virtual-channels.conf"),
            "[Dede Film]\nnumber = 5\nfolder = film\n",
        )
        .unwrap();
        fs::create_dir_all(f.dir.join("media/film")).unwrap();
        fs::write(f.dir.join("media/film/a.mp4"), b"x").unwrap();
        fs::write(f.dir.join("media/film/notes.txt"), b"x").unwrap();
        let (cookie, csrf) = signed_in(&mut f);
        let page = text(&get(&mut f.app, "/channels/5", Some(&cookie)));
        assert!(page.contains("a.mp4") && !page.contains("notes.txt"));
        assert!(page.contains(r#"enctype="multipart/form-data""#));
        // Started from a CD: films would only live in memory.
        assert!(page.contains("bis 60 MB") && !f.app.media_kept());
        // The console's sandbox bind-mounts the media folder from memory.
        fs::write(
            f.dir.join("mounts"),
            "overlay / overlay rw 0 0\noverlay /srv/dede-tv/media overlay rw 0 0\n",
        )
        .unwrap();
        assert!(!f.app.media_kept());
        fs::write(
            f.dir.join("mounts"),
            "overlay / overlay rw 0 0\n/dev/sda4 /srv/dede-tv ext4 rw,relatime 0 0\n\
             /dev/sda4 /srv/dede-tv/media ext4 rw,relatime 0 0\n",
        )
        .unwrap();
        assert!(f.app.media_kept());
        let page = text(&get(&mut f.app, "/channels/5", Some(&cookie)));
        assert!(!page.contains(r#"role="alert""#));
        let reply = post(
            &mut f.app,
            "/channels/5/films/delete",
            &cookie,
            &format!("csrf={csrf}&film=a.mp4"),
        );
        // The TV learns about it right away.
        assert!(header(&reply, "Location")
            .unwrap()
            .ends_with("?back=/channels/5"));
        assert_eq!(pending_request(&f)["refresh"], true);
        assert!(!f.dir.join("media/film/a.mp4").exists());
        let reply = post(
            &mut f.app,
            "/channels/5/films/delete",
            &cookie,
            &format!("csrf={csrf}&film=..%2Fx.mp4"),
        );
        assert_eq!(header(&reply, "Location"), Some("/channels/5?n=failed"));
        // "Send to the TV" re-applies the unchanged list.
        let reply = post(
            &mut f.app,
            "/apply",
            &cookie,
            &format!("csrf={csrf}&back=/channels/5"),
        );
        assert!(header(&reply, "Location")
            .unwrap()
            .ends_with("?back=/channels/5"));
        let request = pending_request(&f);
        assert_eq!(request["channels"][0]["number"], 5);
        assert_eq!(request["refresh"], true);
        // Deleting the channel keeps its films' folder.
        let reply = post(
            &mut f.app,
            "/channels/5/delete",
            &cookie,
            &format!("csrf={csrf}"),
        );
        assert!(header(&reply, "Location").unwrap().starts_with("/apply/"));
        assert_eq!(pending_request(&f)["channels"], serde_json::json!([]));
        assert!(f.dir.join("media/film").is_dir());
    }

    #[test]
    fn upload_target_and_session_lookup() {
        let mut f = fixture();
        fs::write(
            f.dir.join("virtual-channels.conf"),
            "[Dede Film]\nnumber = 5\nfolder = film\n",
        )
        .unwrap();
        fs::create_dir_all(f.dir.join("media/film")).unwrap();
        let (cookie, csrf) = signed_in(&mut f);
        assert_eq!(f.app.session_csrf(Some(&cookie)), Some(csrf));
        assert_eq!(f.app.session_csrf(Some("dede_session=nope")), None);
        assert_eq!(f.app.upload_target(5), Some(f.dir.join("media/film")));
        assert_eq!(f.app.upload_target(6), None);
    }

    #[test]
    fn ipv6_router_name_and_dyndns() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        fs::write(
            f.dir.join("if_inet6"),
            "2a0212340000000002112233fe445566 02 40 00 00   enp0s3\n",
        )
        .unwrap();
        let page = text(&get(&mut f.app, "/remote/ipv6", Some(&cookie)));
        assert!(page.contains("2a02:1234::211:2233:fe44:5566"));
        assert!(page.contains(r#"value="vodafone" checked"#) && page.contains("Host Exposure"));
        assert!(text(&get(&mut f.app, "/remote", Some(&cookie))).contains(r#"href="/remote/ipv6""#));

        post(
            &mut f.app,
            "/remote/ipv6",
            &cookie,
            &format!("csrf={csrf}&router=fritzbox&name=Dede-TV.abc.myfritz.net"),
        );
        let request = pending_request(&f);
        assert_eq!(
            (
                request["kind"].as_str(),
                request["router"].as_str(),
                request["name"].as_str()
            ),
            (
                Some("ipv6"),
                Some("fritzbox"),
                Some("dede-tv.abc.myfritz.net")
            )
        );
        fs::write(
            f.dir.join("ipv6.conf"),
            "ROUTER=fritzbox\nNAME=dede-tv.abc.myfritz.net\nDYNDNS=off\n",
        )
        .unwrap();
        assert!(text(&get(&mut f.app, "/remote/ipv6", Some(&cookie))).contains("MyFRITZ!"));
        // New WireGuard devices get the name as their suggested address,
        // also over an address used for earlier devices.
        fs::write(
            f.dir.join("remote.conf"),
            "WG_ENDPOINT=old.example.org:51820\n",
        )
        .unwrap();
        assert!(text(&get(&mut f.app, "/remote", Some(&cookie)))
            .contains(r#"value="dede-tv.abc.myfritz.net:51820""#));

        for body in ["router=speedport&name=", "router=vodafone&name=bad+name"] {
            let page = text(&post(
                &mut f.app,
                "/remote/ipv6",
                &cookie,
                &format!("csrf={csrf}&{body}"),
            ));
            assert!(page.contains("role=\"alert\""), "{body}");
        }
        let page = text(&post(
            &mut f.app,
            "/remote/ipv6/dyndns",
            &cookie,
            &format!("csrf={csrf}&url=http%3A%2F%2Fx.de%2F%3Cipv6%3E"),
        ));
        assert!(page.contains("role=\"alert\""));
        assert!(!f
            .dir
            .join("state/requests")
            .read_dir()
            .unwrap()
            .any(|_| true));
        post(
            &mut f.app,
            "/remote/ipv6/dyndns",
            &cookie,
            &format!("csrf={csrf}&url=https%3A%2F%2Fo.dedyn.io%3At%40update.dedyn.io%2F%3Fmyipv6%3D%3Cipv6%3E"),
        );
        assert_eq!(
            pending_request(&f)["url"].as_str(),
            Some("https://o.dedyn.io:t@update.dedyn.io/?myipv6=<ipv6>")
        );
        post(
            &mut f.app,
            "/remote/ipv6/dyndns-off",
            &cookie,
            &format!("csrf={csrf}"),
        );
        assert_eq!(pending_request(&f)["url"].as_str(), Some(""));
    }

    #[test]
    fn controls_learn_keys_and_set_the_volume() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        fs::write(
            f.dir.join("remote-control.conf"),
            "VOLUME_START=30\nVOLUME_MAX=70\nDEVICE=1d57:ad03\nKEY_115=volume-up\n",
        )
        .unwrap();
        let page = text(&get(&mut f.app, "/controls", Some(&cookie)));
        assert!(
            page.contains("Vol +") && page.contains(r#"value="70""#) && page.contains("1d57:ad03")
        );
        assert!(text(&get(&mut f.app, "/", Some(&cookie))).contains(r#"href="/controls""#));

        let reply = post(
            &mut f.app,
            "/controls/learn",
            &cookie,
            &format!("csrf={csrf}&action=channel-up"),
        );
        let location = header(&reply, "Location").unwrap().to_string();
        assert!(location.ends_with("?back=/controls"));
        let request = pending_request(&f);
        assert_eq!(
            (request["kind"].as_str(), request["action"].as_str()),
            (Some("remote-learn"), Some("channel-up"))
        );
        let id = request["id"].as_str().unwrap();
        let results = f.dir.join("state/results");
        fs::create_dir_all(&results).unwrap();
        fs::write(
            results.join(format!("{id}.json")),
            serde_json::json!({"id": id, "ok": true, "key": "KEY_PAGEUP", "device_name": "G10S <b>"}).to_string(),
        )
        .unwrap();
        let shown = text(&get(&mut f.app, &location, Some(&cookie)));
        assert!(shown.contains("KEY_PAGEUP") && shown.contains("G10S &lt;b&gt;"));

        // Unknown actions are not queued.
        post(
            &mut f.app,
            "/controls/learn",
            &cookie,
            &format!("csrf={csrf}&action=reboot"),
        );
        assert!(!f
            .dir
            .join("state/requests")
            .read_dir()
            .unwrap()
            .any(|_| true));

        post(
            &mut f.app,
            "/controls/volume",
            &cookie,
            &format!("csrf={csrf}&start=20&max=60"),
        );
        let request = pending_request(&f);
        assert_eq!(
            (
                request["kind"].as_str(),
                request["start"].as_u64(),
                request["max"].as_u64()
            ),
            (Some("volume"), Some(20), Some(60))
        );
        let refused = text(&post(
            &mut f.app,
            "/controls/volume",
            &cookie,
            &format!("csrf={csrf}&start=80&max=60"),
        ));
        assert!(refused.contains("role=\"alert\""));
        assert!(!f
            .dir
            .join("state/requests")
            .read_dir()
            .unwrap()
            .any(|_| true));
    }

    #[test]
    fn ad_spots_page_saves_settings_and_deletes() {
        let mut f = fixture();
        fs::write(
            f.dir.join("virtual-channels.conf"),
            "[Kara Murat TV]\nnumber = 3\nfolder = film\n",
        )
        .unwrap();
        let (cookie, csrf) = signed_in(&mut f);
        let page = text(&get(&mut f.app, "/ads", Some(&cookie)));
        assert!(page.contains(r#"value="Kara Murat TV""#) && page.contains(r#"value="15""#));
        let spots = f.dir.join("media/werbung");
        assert!(spots.is_dir());
        fs::write(spots.join("Bäcker.mp4"), b"x").unwrap();
        fs::write(spots.join("Auto.mkv"), b"x").unwrap();
        let page = text(&get(&mut f.app, "/ads", Some(&cookie)));
        assert!(
            page.contains(r#"name="prio_0""#) && page.contains(r#"<option value="5" selected>"#)
        );
        assert_eq!(
            post(
                &mut f.app,
                "/ads",
                &cookie,
                &format!("csrf={csrf}&interval=0")
            )
            .status,
            303
        );
        let body = format!(
            "csrf={csrf}&interval=20&channel=Kara+Murat+TV&spot_0=Auto.mkv&prio_0=9&spot_1=B%C3%A4cker.mp4&prio_1=2"
        );
        let reply = post(&mut f.app, "/ads", &cookie, &body);
        assert!(header(&reply, "Location").unwrap().ends_with("?back=/ads"));
        let request = pending_request(&f);
        assert_eq!(request["kind"], "ads");
        assert_eq!(request["interval_min"], 20);
        assert_eq!(request["channels"], serde_json::json!(["Kara Murat TV"]));
        assert_eq!(
            request["priorities"],
            serde_json::json!({"Auto": 9, "Bäcker": 2})
        );
        fs::remove_dir_all(f.dir.join("state/requests")).unwrap();
        assert_eq!(
            post(&mut f.app, "/ads/delete", &cookie, "name=Auto.mkv").status,
            403
        );
        let reply = post(
            &mut f.app,
            "/ads/delete",
            &cookie,
            &format!("csrf={csrf}&name=Auto.mkv"),
        );
        assert!(header(&reply, "Location").unwrap().ends_with("?back=/ads"));
        assert!(!spots.join("Auto.mkv").exists());
        assert_eq!(pending_request(&f)["kind"], "ads");
        let reply = post(
            &mut f.app,
            "/ads/delete",
            &cookie,
            &format!("csrf={csrf}&name=..%2Fx.mp4"),
        );
        assert_eq!(header(&reply, "Location").unwrap(), "/ads?n=save-failed");
        // After an upload the saved settings go to the TV again.
        fs::write(
            f.dir.join("ads.json"),
            r#"{"interval_min":12,"channels":["Kara Murat TV"],"priorities":{"Bäcker":7}}"#,
        )
        .unwrap();
        let envelope = Request {
            method: "POST".into(),
            path: "/ads/upload".into(),
            query: String::new(),
            host: Some("tv:8080".into()),
            origin: Some("http://tv:8080".into()),
            cookie: Some(cookie.clone()),
            remote: "192.168.1.5".parse().unwrap(),
            body: Vec::new(),
        };
        let reply = f.app.send_ads(&envelope, "ad spot upload");
        assert!(header(&reply, "Location").unwrap().ends_with("?back=/ads"));
        let request = pending_request(&f);
        assert_eq!(
            (request["kind"].as_str(), request["interval_min"].as_u64()),
            (Some("ads"), Some(12))
        );
        assert_eq!(request["priorities"], serde_json::json!({"Bäcker": 7}));
    }

    #[test]
    fn time_zone_is_offered_and_requested() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        let page = text(&get(&mut f.app, "/language", Some(&cookie)));
        assert!(page.contains(r#"<option value="Europe/Berlin" selected>"#));
        assert!(page.contains(r#"action="/timezone""#));
        for bad in ["Mars/Olympus", "Europe%2F..%2Fetc", ""] {
            let body = format!("csrf={csrf}&zone={bad}");
            assert_eq!(post(&mut f.app, "/timezone", &cookie, &body).status, 400);
        }
        assert_eq!(
            post(&mut f.app, "/timezone", &cookie, "zone=Europe%2FIstanbul").status,
            403
        );
        let reply = post(
            &mut f.app,
            "/timezone",
            &cookie,
            &format!("csrf={csrf}&zone=Europe%2FIstanbul"),
        );
        assert!(header(&reply, "Location")
            .unwrap()
            .ends_with("?back=/language"));
        let request = pending_request(&f);
        assert_eq!(request["kind"], "timezone");
        assert_eq!(request["zone"], "Europe/Istanbul");
        fs::write(f.dir.join("timezone"), "Europe/Istanbul\n").unwrap();
        let page = text(&get(&mut f.app, "/language", Some(&cookie)));
        assert!(page.contains(r#"<option value="Europe/Istanbul" selected>"#));
    }

    #[test]
    fn language_page_requests_the_change() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        let page = text(&get(&mut f.app, "/language", Some(&cookie)));
        assert!(page.contains(r#"value="de" checked"#) && page.contains("Türkçe"));
        let reply = post(
            &mut f.app,
            "/language",
            &cookie,
            &format!("csrf={csrf}&language=tr"),
        );
        assert!(header(&reply, "Location")
            .unwrap()
            .ends_with("?back=/language"));
        let request = pending_request(&f);
        assert_eq!(request["kind"], "language");
        assert_eq!(request["language"], "tr");
        assert_eq!(
            post(
                &mut f.app,
                "/language",
                &cookie,
                &format!("csrf={csrf}&language=fr")
            )
            .status,
            400
        );
        assert!(!f
            .dir
            .join("state/requests")
            .read_dir()
            .unwrap()
            .any(|_| true));
        // Once applied, the console itself speaks Turkish.
        fs::write(f.dir.join("ui.conf"), "LANGUAGE=tr\n").unwrap();
        assert!(
            text(&get(&mut f.app, "/language", Some(&cookie))).contains(r#"value="tr" checked"#)
        );
        assert!(text(&get(&mut f.app, "/", Some(&cookie))).contains("Yönetim"));
    }

    #[test]
    fn legacy_compression_requires_csrf_confirmation_and_new_service() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        let path = "/channels/recompress";
        let body = format!("csrf={csrf}&confirm=yes");
        let marker = f.dir.join("media/.dede-recompress");
        assert_eq!(post(&mut f.app, path, &cookie, &body).status, 400);
        fs::write(
            f.dir.join("media-status.json"),
            r#"{"target":"hevc","legacy_saved_bytes":3145728}"#,
        )
        .unwrap();
        assert_eq!(post(&mut f.app, path, &cookie, "confirm=yes").status, 403);
        assert_eq!(
            post(&mut f.app, path, &cookie, &format!("csrf={csrf}")).status,
            400
        );
        assert!(!marker.exists());
        let page = text(&get(&mut f.app, "/channels", Some(&cookie)));
        assert!(page.contains("Bestehende Filme komprimieren") && page.contains("3 MiB"));
        for _ in 0..2 {
            let reply = post(&mut f.app, path, &cookie, &body);
            assert_eq!(header(&reply, "Location").unwrap(), "/channels");
            assert!(marker.is_file());
        }
        let page = text(&get(&mut f.app, "/channels", Some(&cookie)));
        assert!(!page.contains(path));
        assert!(page.contains("Auftrag"));
    }

    #[test]
    fn channels_page_shows_how_far_the_films_are() {
        let mut f = fixture();
        let (cookie, _) = signed_in(&mut f);
        assert!(!text(&get(&mut f.app, "/channels", Some(&cookie))).contains("Filme aufbereiten"));
        fs::write(
            f.dir.join("media-status.json"),
            r#"{"target": "h264", "encoder": "vaapi", "films": 4, "ready": 1, "failed": [],
                "current": {"name": "film/<Ders>.mkv", "progress": 0.5}, "paused": true}"#,
        )
        .unwrap();
        let page = text(&get(&mut f.app, "/channels", Some(&cookie)));
        assert!(page.contains("H.264 über die Grafikkarte"));
        assert!(page.contains("1 / 4 Filme fertig"));
        assert!(page.contains("&lt;Ders&gt;.mkv – 50.0 % (pausiert"));
    }

    #[test]
    fn stats_page_sums_the_log_and_offers_it() {
        let mut f = fixture();
        let (cookie, _) = signed_in(&mut f);
        assert!(text(&get(&mut f.app, "/stats", Some(&cookie))).contains("Noch keine Aufzeichnung"));
        fs::create_dir_all(f.dir.join("stats")).unwrap();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        fs::write(
            f.dir.join("stats/viewing-2026-12.csv"),
            format!(
                "start,start_utc,seconds,number,key,name\n{},x,5400,1,iptv:trt1,TRT 1\n{},x,60,7,own:F,<F>\n",
                now - 7200,
                now - 40 * 86400
            ),
        )
        .unwrap();
        let page = text(&get(&mut f.app, "/stats", Some(&cookie)));
        assert!(page.contains("<td>TRT 1</td><td>1:30</td><td>1:30</td><td>1:30</td><td>1:30</td>"));
        assert!(
            page.contains("<td>&lt;F&gt;</td><td>0:00</td><td>0:00</td><td>0:00</td><td>0:01</td>")
        );
        let csv = get(&mut f.app, "/stats/viewing.csv", Some(&cookie));
        assert!(header(&csv, "Content-Disposition")
            .unwrap()
            .contains("attachment"));
        assert!(text(&csv).contains("iptv:trt1,TRT 1"));
        assert_ne!(get(&mut f.app, "/stats/viewing.csv", None).status, 200);
    }

    #[test]
    fn prayer_page_shows_times_chooses_places_and_saves() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        let dir = f.dir.join("prayer");
        fs::create_dir_all(dir.join("places")).unwrap();
        fs::write(
            dir.join("places/ulkeler.json"),
            r#"[{"id": "13", "name": "ALMANYA"}]"#,
        )
        .unwrap();
        fs::write(
            dir.join("places/sehirler-13.json"),
            r#"[{"id": "859", "name": "NORDRHEIN-WESTFALEN"}]"#,
        )
        .unwrap();
        fs::write(
            dir.join("places/ilceler-859.json"),
            r#"[{"id": "11007", "name": "DUISBURG"}, {"id": "33305", "name": "AACHEN"}]"#,
        )
        .unwrap();
        let today = prayer::local_today();
        fs::write(
            dir.join("times.json"),
            format!(
                r#"{{"place_id": "11007", "days": {{"{today}": {{"imsak": "06:24", "gunes": "08:20",
                   "ogle": "12:31", "ikindi": "14:12", "aksam": "16:31", "yatsi": "18:14"}}}}}}"#
            ),
        )
        .unwrap();
        fs::write(
            f.dir.join("prayer.json"),
            r#"{"place_id": "11007", "place_name": "DUISBURG", "ezan": {"ogle": true}}"#,
        )
        .unwrap();
        let page = text(&get(&mut f.app, "/prayer?ulke=13&sehir=859", Some(&cookie)));
        assert!(page.contains("DUISBURG (11007)") && page.contains("<td>14:12</td>"));
        assert!(page.contains(r#"<option value="11007" selected>DUISBURG</option>"#));
        assert!(page.contains(r#"<option value="859" selected>"#));
        assert!(page.contains(r#"name="ezan_ogle" value="1" checked"#));
        assert!(page.contains(r#"<input type="hidden" name="ulke" value="13">"#));

        let bad = post(
            &mut f.app,
            "/prayer",
            &cookie,
            &format!("csrf={csrf}&place_id=1x"),
        );
        assert!(header(&bad, "Location")
            .unwrap()
            .ends_with("n=place-invalid"));
        let saved = post(
            &mut f.app,
            "/prayer",
            &cookie,
            &format!("csrf={csrf}&place_id=33305&ezan_ikindi=1&ezan_yatsi=1"),
        );
        assert!(header(&saved, "Location")
            .unwrap()
            .ends_with("?back=/prayer"));
        let request = pending_request(&f);
        assert_eq!(request["kind"], "prayer");
        assert_eq!(request["place_name"], "AACHEN");
        assert_eq!(
            request["ezan"],
            serde_json::json!({"imsak": false, "ogle": false, "ikindi": true, "aksam": false, "yatsi": true})
        );
        let test = post(&mut f.app, "/prayer/test", &cookie, &format!("csrf={csrf}"));
        assert!(header(&test, "Location").unwrap().ends_with("n=ezan-test"));
        assert!(f.dir.join("run/ezan-test").exists());
    }

    #[test]
    fn camera_page_saves_settings_fetches_and_serves_recordings() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        let page = text(&get(&mut f.app, "/cameras", Some(&cookie)));
        assert!(page.contains("Noch kein Bericht") && !page.contains("/cameras/fetch"));
        let bad = post(
            &mut f.app,
            "/cameras",
            &cookie,
            &format!("csrf={csrf}&nc_url=http%3A%2F%2Fnc&cam_name_0=Hof&cam_host_0=10.0.0.5"),
        );
        assert!(header(&bad, "Location").unwrap().ends_with("n=cam-invalid"));
        let saved = post(
            &mut f.app,
            "/cameras",
            &cookie,
            &format!(
                "csrf={csrf}&enabled=1&nc_url=https%3A%2F%2Fnc.example&nc_user=opa&nc_password=geheim\
                 &nc_folder=Kameras&cam_name_0=Hof&cam_host_0=192.168.1.20&cam_password_0=pw\
                 &cam_name_1=&cam_host_1=x"
            ),
        );
        assert!(header(&saved, "Location")
            .unwrap()
            .ends_with("?back=/cameras"));
        let request = pending_request(&f);
        assert_eq!(request["kind"], "cameras");
        assert_eq!(request["enabled"], true);
        assert_eq!(request["nextcloud"]["password"], "geheim");
        assert_eq!(
            request["cameras"],
            serde_json::json!([{"name": "Hof", "host": "192.168.1.20", "password": "pw"}])
        );

        fs::write(
            f.dir.join("cameras-public.json"),
            r#"{"enabled": true, "nextcloud": {"url": "https://nc.example", "user": "opa",
                "folder": "Kameras", "password_set": true},
                "cameras": [{"name": "Hof", "host": "192.168.1.20", "password_set": true}]}"#,
        )
        .unwrap();
        fs::write(
            f.dir.join("camera-status.json"),
            r#"{"at": 1, "utc_offset": 3600, "cameras": [{"name": "Hof", "capacity": 1000000000,
                "free": 100000000, "buffered": 0, "limit": 150000000, "unsent": 0}]}"#,
        )
        .unwrap();
        fs::create_dir_all(f.dir.join("cameras/Hof")).unwrap();
        fs::create_dir_all(f.dir.join("cameras/requests")).unwrap();
        fs::write(f.dir.join("cameras/Hof/20251206-060000Z-66s.mp4"), "mp4").unwrap();
        let page = text(&get(&mut f.app, "/cameras", Some(&cookie)));
        assert!(page.contains("Karte frei: 10 %") && page.contains("06.12.2025 07:00 · 2 min"));
        assert!(page.contains("/cameras/fetch") && !page.contains("geheim"));
        let clip = "camera=Hof&name=20251206-060000Z-66s.mp4";
        assert!(f.app.camera_clip(Some(&cookie), clip).is_some());
        assert!(f.app.camera_clip(None, clip).is_none());
        assert!(f
            .app
            .camera_clip(
                Some(&cookie),
                "camera=Hof&name=..%2F..%2Fcameras-public.json"
            )
            .is_none());

        let fetch = |f: &mut Fixture, body: &str| {
            let reply = post(
                &mut f.app,
                "/cameras/fetch",
                &cookie,
                &format!("csrf={csrf}&{body}"),
            );
            header(&reply, "Location").unwrap().to_string()
        };
        assert!(fetch(
            &mut f,
            "camera=Hof&date=2026-12-10&time=07%3A05&minutes=500"
        )
        .ends_with("n=fetch-invalid"));
        assert!(
            fetch(&mut f, "camera=Tor&date=2026-12-10&time=07%3A05&minutes=5")
                .ends_with("n=fetch-invalid")
        );
        assert!(
            fetch(&mut f, "camera=Hof&date=2026-12-10&time=07%3A05&minutes=5")
                .ends_with("n=fetch-queued")
        );
        let asked = fs::read_dir(f.dir.join("cameras/requests"))
            .unwrap()
            .flatten()
            .next()
            .unwrap();
        let asked: serde_json::Value =
            serde_json::from_slice(&fs::read(asked.path()).unwrap()).unwrap();
        assert_eq!(asked["local"], "2026-12-10T07:05");
    }

    #[test]
    fn lineup_page_moves_blocks_saves_and_releases() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        assert!(text(&get(&mut f.app, "/lineup", Some(&cookie))).contains("noch nicht gemeldet"));
        fs::create_dir_all(f.dir.join("lineup")).unwrap();
        fs::write(
            f.dir.join("lineup/channels.json"),
            r#"{"channels": [{"key": "iptv:trt1", "name": "TRT 1", "number": 1},
                {"key": "iptv:k7", "name": "Kanal <7>", "number": null},
                {"key": "own:Film", "name": "Film", "number": 2}]}"#,
        )
        .unwrap();
        fs::write(f.dir.join("lineup/dead.json"), r#"{"iptv:trt1": 1}"#).unwrap();
        let page = text(&get(&mut f.app, "/lineup", Some(&cookie)));
        assert!(page.contains("Kanal &lt;7&gt;") && page.contains("gestört"));
        assert!(page.contains(r#"name="release" value="iptv:trt1""#));
        assert!(page.contains(r#"name="blocked" value="1""#));
        // Moving only changes the draft; nothing is sent to the TV yet.
        let moved = text(&post(
            &mut f.app,
            "/lineup",
            &cookie,
            &format!("csrf={csrf}&order=0%2C1%2C2&blocked=1&act=up%3A2"),
        ));
        assert!(moved.contains(r#"name="order" value="0,2,1""#));
        assert!(moved.contains("Noch nicht gespeichert"));
        assert!(!f.dir.join("state/requests").exists());
        let toggled = text(&post(
            &mut f.app,
            "/lineup",
            &cookie,
            &format!("csrf={csrf}&order=0%2C2%2C1&blocked=1&act=toggle%3A2"),
        ));
        assert!(toggled.contains(r#"name="blocked" value="""#));
        let saved = post(
            &mut f.app,
            "/lineup",
            &cookie,
            &format!("csrf={csrf}&order=2%2C0%2C1&blocked=1&act=save"),
        );
        assert!(header(&saved, "Location")
            .unwrap()
            .ends_with("?back=/lineup"));
        let request = pending_request(&f);
        assert_eq!(request["kind"], "lineup");
        assert_eq!(
            request["order"],
            serde_json::json!(["own:Film", "iptv:trt1", "iptv:k7"])
        );
        assert_eq!(request["blocked"], serde_json::json!(["iptv:k7"]));
        fs::remove_dir_all(f.dir.join("state/requests")).unwrap();
        // Same length, different order since the GET.
        fs::write(
            f.dir.join("lineup/channels.json"),
            r#"{"channels":[{"key":"iptv:k7"},{"key":"iptv:trt1"},{"key":"own:Film"}]}"#,
        )
        .unwrap();
        post(
            &mut f.app,
            "/lineup",
            &cookie,
            &format!("csrf={csrf}&order=0%2C1%2C2&blocked=&release=iptv%3Atrt1"),
        );
        let request = pending_request(&f);
        assert_eq!(request["kind"], "dead-release");
        assert_eq!(request["key"], "iptv:trt1");
    }

    #[test]
    fn lineup_drafts_that_no_longer_fit_are_refused() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        fs::create_dir_all(f.dir.join("lineup")).unwrap();
        fs::write(
            f.dir.join("lineup/channels.json"),
            r#"{"channels": [{"key": "iptv:a", "name": "A", "number": 1},
                {"key": "iptv:b", "name": "B", "number": 2}]}"#,
        )
        .unwrap();
        for body in [
            "order=0%2C1%2C2&blocked=&act=save",
            "order=0%2C0&blocked=&act=save",
            "order=0%2C1&blocked=5&act=save",
        ] {
            let page = text(&post(
                &mut f.app,
                "/lineup",
                &cookie,
                &format!("csrf={csrf}&{body}"),
            ));
            assert!(page.contains("inzwischen geändert"), "{body}");
        }
        for body in [
            "order=0%2C1&blocked=&act=up%3A9",
            "order=0%2C1&blocked=&release=7",
        ] {
            let reply = post(
                &mut f.app,
                "/lineup",
                &cookie,
                &format!("csrf={csrf}&{body}"),
            );
            assert_eq!(reply.status, 400, "{body}");
        }
        assert!(!f.dir.join("state/requests").exists());
    }

    #[test]
    fn iptv_page_requests_the_change_without_echoing_addresses() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        assert!(text(&get(&mut f.app, "/iptv", Some(&cookie))).contains("Noch keine Senderliste"));
        let reply = post(
            &mut f.app,
            "/iptv",
            &cookie,
            &format!(
                "csrf={csrf}&m3u_url=https%3A%2F%2Ftv.example%2Fx.m3u%3Ftoken%3Dgeheim&epg_url="
            ),
        );
        assert!(header(&reply, "Location").unwrap().ends_with("?back=/iptv"));
        let request = pending_request(&f);
        assert_eq!(request["kind"], "iptv");
        assert_eq!(request["m3u_url"], "https://tv.example/x.m3u?token=geheim");
        let bad = text(&post(
            &mut f.app,
            "/iptv",
            &cookie,
            &format!("csrf={csrf}&m3u_url=ftp%3A%2F%2Fx"),
        ));
        assert!(bad.contains("http:// oder https://") && !bad.contains("ftp://x"));
        fs::write(
            f.dir.join("iptv.conf"),
            "M3U_URL=https://tv.example/x.m3u?token=geheim\n",
        )
        .unwrap();
        let page = text(&get(&mut f.app, "/iptv", Some(&cookie)));
        assert!(page.contains("tv.example") && !page.contains("geheim"));
    }

    #[test]
    fn remote_access_adds_shows_once_and_removes_devices() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        let page = text(&get(&mut f.app, "/remote", Some(&cookie)));
        assert!(page.contains("Noch kein Gerät") && page.contains("http://10.77.0.1:8080"));
        let bad = text(&post(
            &mut f.app,
            "/remote/add",
            &cookie,
            &format!("csrf={csrf}&name=%3Cx%3E&endpoint=haus.example.org"),
        ));
        assert!(bad.contains("role=\"alert\"") && !bad.contains("<x>"));
        assert!(fs::read_dir(f.dir.join("state/requests")).is_err());

        let reply = post(
            &mut f.app,
            "/remote/add",
            &cookie,
            &format!("csrf={csrf}&name=Handy+Mikail&endpoint=haus.example.org"),
        );
        let location = header(&reply, "Location").unwrap().to_string();
        assert!(location.ends_with("?back=/remote"));
        let request = pending_request(&f);
        assert_eq!(request["kind"], "wireguard-add");
        assert_eq!(request["name"], "Handy Mikail");
        assert_eq!(request["endpoint"], "haus.example.org");

        let id = request["id"].as_str().unwrap();
        let results = f.dir.join("state/results");
        fs::create_dir_all(&results).unwrap();
        let peer = "[Interface]\nPrivateKey = geheim=\nAddress = 10.77.0.2/32\n";
        fs::write(
            results.join(format!("{id}.json")),
            serde_json::json!({"id": id, "ok": true, "peer": peer}).to_string(),
        )
        .unwrap();
        let shown = text(&get(&mut f.app, &location, Some(&cookie)));
        assert!(shown.contains("geheim=") && shown.contains("<svg class=\"qr\""));
        let forget = post(
            &mut f.app,
            &format!("/apply/{id}/forget"),
            &cookie,
            &format!("csrf={csrf}"),
        );
        assert_eq!(header(&forget, "Location"), Some("/remote"));
        let after = text(&get(&mut f.app, &location, Some(&cookie)));
        assert!(!after.contains("geheim") && after.contains("role=\"status\""));

        fs::write(
            f.dir.join("remote.conf"),
            "WG_ENDPOINT=haus.example.org:51820\nWG_DEVICE=10.77.0.2 key= Handy Mikail\n",
        )
        .unwrap();
        let page = text(&get(&mut f.app, "/remote", Some(&cookie)));
        assert!(page.contains("Handy Mikail") && page.contains("value=\"haus.example.org:51820\""));
        let unknown = post(
            &mut f.app,
            "/remote/remove",
            &cookie,
            &format!("csrf={csrf}&address=10.77.0.9"),
        );
        assert_eq!(header(&unknown, "Location"), Some("/remote"));
        assert!(fs::read_dir(f.dir.join("state/requests"))
            .unwrap()
            .next()
            .is_none());
        post(
            &mut f.app,
            "/remote/remove",
            &cookie,
            &format!("csrf={csrf}&address=10.77.0.2"),
        );
        let request = pending_request(&f);
        assert_eq!(request["kind"], "wireguard-remove");
        assert_eq!(request["address"], "10.77.0.2");
    }

    #[test]
    fn tailscale_sign_in_shows_the_link_and_the_address() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        let page = text(&get(&mut f.app, "/remote", Some(&cookie)));
        assert!(page.contains("Nicht verbunden") && page.contains("/remote/tailscale/login"));
        let reply = post(
            &mut f.app,
            "/remote/tailscale/login",
            &cookie,
            &format!("csrf={csrf}"),
        );
        let location = header(&reply, "Location").unwrap().to_string();
        let request = pending_request(&f);
        assert_eq!(request["kind"], "tailscale-login");
        let id = request["id"].as_str().unwrap();
        let results = f.dir.join("state/results");
        fs::create_dir_all(&results).unwrap();
        let link = "https://login.tailscale.com/a/1a2b3c4d";
        fs::write(
            results.join(format!("{id}.json")),
            serde_json::json!({"id": id, "ok": true, "login": link}).to_string(),
        )
        .unwrap();
        let shown = text(&get(&mut f.app, &location, Some(&cookie)));
        assert!(shown.contains(&format!("href=\"{link}\"")) && shown.contains("<svg class=\"qr\""));

        fs::write(
            f.dir.join("tailscale.conf"),
            "TS_STATE=Running\nTS_ADDRESS=100.101.102.103\n",
        )
        .unwrap();
        let page = text(&get(&mut f.app, "/remote", Some(&cookie)));
        assert!(
            page.contains("http://100.101.102.103:8080")
                && page.contains("/remote/tailscale/logout")
        );
        post(
            &mut f.app,
            "/remote/tailscale/logout",
            &cookie,
            &format!("csrf={csrf}"),
        );
        assert_eq!(pending_request(&f)["kind"], "tailscale-logout");
        let unknown = post(
            &mut f.app,
            "/remote/tailscale/reset",
            &cookie,
            &format!("csrf={csrf}"),
        );
        assert_eq!(unknown.status, 404);
    }

    #[test]
    fn channel_start_measurement_runs_and_downloads() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        let page = text(&get(&mut f.app, "/system", Some(&cookie)));
        assert!(page.contains("/system/measure") && !page.contains("/system/measure.txt"));
        let missing = get(&mut f.app, "/system/measure.txt", Some(&cookie));
        assert_eq!(header(&missing, "Location"), Some("/system"));
        post(
            &mut f.app,
            "/system/measure",
            &cookie,
            &format!("csrf={csrf}"),
        );
        assert_eq!(pending_request(&f)["kind"], "measure");
        fs::write(f.dir.join("measure.txt"), "Senderstart: TRT 1\n").unwrap();
        let page = text(&get(&mut f.app, "/system", Some(&cookie)));
        assert!(page.contains("href=\"/system/measure.txt\""));
        let download = get(&mut f.app, "/system/measure.txt", Some(&cookie));
        assert_eq!(download.status, 200);
        assert!(header(&download, "Content-Disposition")
            .unwrap()
            .contains("dede-tv-messung.txt"));
        assert_eq!(download.body, b"Senderstart: TRT 1\n");
        let signed_out = get(&mut f.app, "/system/measure.txt", None);
        assert_ne!(signed_out.status, 200);
    }

    #[test]
    fn system_page_requests_diagnostics_and_restarts() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        assert!(text(&get(&mut f.app, "/", Some(&cookie))).contains("href=\"/system\""));
        let page = text(&get(&mut f.app, "/system", Some(&cookie)));
        assert!(page.contains("/system/restart-tv") && page.contains("/system/reboot"));
        for kind in ["restart-tv", "reboot"] {
            post(
                &mut f.app,
                &format!("/system/{kind}"),
                &cookie,
                &format!("csrf={csrf}"),
            );
            assert_eq!(pending_request(&f)["kind"], kind);
        }
        let reply = post(
            &mut f.app,
            "/system/diagnostics",
            &cookie,
            &format!("csrf={csrf}"),
        );
        let location = header(&reply, "Location").unwrap().to_string();
        assert!(location.ends_with("?back=/system"));
        let request = pending_request(&f);
        let id = request["id"].as_str().unwrap();
        let results = f.dir.join("state/results");
        fs::create_dir_all(&results).unwrap();
        let report = serde_json::json!({"units": {"tv": "active", "guard": "failed",
            "console": "active", "tailscale": "inactive", "wireguard": "<b>"},
            "failed": ["dede-tv-guard.service"], "uptime_s": 7384,
            "media_free_mb": 20480, "media_total_mb": 51200, "system": "Debian <13>",
            "boot": {"version": "0.1.0-test.2", "medium": "cd", "kept": false},
            "films": [{"file": "dedeneu/Test <Film>.mp4", "seconds": 7.5}],
            "log": ["[ 12.5] tv dede-kodi: started", "<script>x</script>"]});
        fs::write(
            results.join(format!("{id}.json")),
            serde_json::json!({"id": id, "ok": true, "report": report}).to_string(),
        )
        .unwrap();
        let shown = text(&get(&mut f.app, &location, Some(&cookie)));
        for expected in [
            "Fernsehbild",
            "läuft",
            "Fehler",
            "unbekannt",
            "2 Std. 3 Min.",
            "20.0 GB frei von 50.0 GB",
            "Debian &lt;13&gt;",
            "dede-tv-guard.service",
            "0.1.0-test.2",
            "nichts wird dauerhaft gespeichert",
            "dedeneu/Test &lt;Film&gt;.mp4",
            "7.5 Sekunden",
            "dede-kodi: started",
            "&lt;script&gt;",
        ] {
            assert!(shown.contains(expected), "{expected}");
        }
        let unknown = post(&mut f.app, "/system/wipe", &cookie, &format!("csrf={csrf}"));
        assert_eq!(unknown.status, 404);
    }

    #[test]
    fn updates_page_checks_installs_and_explains_failures() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        fs::write(f.dir.join("version"), "0.1.0-test.1\n").unwrap();
        assert!(text(&get(&mut f.app, "/", Some(&cookie))).contains("href=\"/updates\""));
        let page = text(&get(&mut f.app, "/updates", Some(&cookie)));
        assert!(page.contains("0.1.0-test.1") && page.contains("/updates/check"));
        assert!(!page.contains("/updates/install") && !page.contains("refresh"));
        let reply = post(
            &mut f.app,
            "/updates/check",
            &cookie,
            &format!("csrf={csrf}"),
        );
        assert_eq!(header(&reply, "Location"), Some("/updates?n=started"));
        assert_eq!(pending_request(&f)["kind"], "update-check");
        assert!(text(&get(&mut f.app, "/updates?n=started", Some(&cookie))).contains("refresh"));

        fs::write(
            f.dir.join("update.conf"),
            "UPDATE_STATE=available\nUPDATE_CURRENT=0.1.0-test.1\nUPDATE_AVAILABLE=0.2.0\n",
        )
        .unwrap();
        let page = text(&get(&mut f.app, "/updates", Some(&cookie)));
        assert!(page.contains("0.2.0") && page.contains("/updates/install"));
        post(
            &mut f.app,
            "/updates/install",
            &cookie,
            &format!("csrf={csrf}"),
        );
        assert_eq!(pending_request(&f)["kind"], "update-install");

        fs::write(
            f.dir.join("update.conf"),
            "UPDATE_STATE=downloading\nUPDATE_PROGRESS=40\n",
        )
        .unwrap();
        let page = text(&get(&mut f.app, "/updates", Some(&cookie)));
        assert!(
            page.contains("40 %") && page.contains("refresh") && !page.contains("/updates/check")
        );
        fs::write(
            f.dir.join("update.conf"),
            "UPDATE_STATE=failed\nUPDATE_MESSAGE=update-did-not-start\n",
        )
        .unwrap();
        let page = text(&get(&mut f.app, "/updates", Some(&cookie)));
        assert!(page.contains("vorherigen Version") && page.contains("role=\"alert\""));
        let unknown = post(
            &mut f.app,
            "/updates/delete",
            &cookie,
            &format!("csrf={csrf}"),
        );
        assert_eq!(unknown.status, 404);
    }

    #[test]
    fn install_page_offers_free_disks_and_needs_confirmation() {
        let mut f = fixture();
        let (cookie, csrf) = signed_in(&mut f);
        let disk = f.dir.join("sys-block/sda/device");
        fs::create_dir_all(&disk).unwrap();
        fs::write(f.dir.join("sys-block/sda/size"), "62914560\n").unwrap();
        fs::write(disk.join("model"), "VBOX HARDDISK").unwrap();
        fs::write(
            f.dir.join("mounts"),
            "/dev/sr0 /run/live/medium iso9660 ro 0 0\n",
        )
        .unwrap();
        assert!(text(&get(&mut f.app, "/system", Some(&cookie))).contains("href=\"/install\""));
        let page = text(&get(&mut f.app, "/install", Some(&cookie)));
        assert!(page.contains("value=\"sda\"") && page.contains("VBOX HARDDISK (32 GB)"));
        let refused = text(&post(
            &mut f.app,
            "/install",
            &cookie,
            &format!("csrf={csrf}&disk=sda"),
        ));
        assert!(refused.contains("role=\"alert\""));
        let unknown = text(&post(
            &mut f.app,
            "/install",
            &cookie,
            &format!("csrf={csrf}&disk=sdb&confirm=1"),
        ));
        assert!(unknown.contains("role=\"alert\""));
        assert!(fs::read_dir(f.dir.join("state/requests")).is_err());
        let reply = post(
            &mut f.app,
            "/install",
            &cookie,
            &format!("csrf={csrf}&disk=sda&confirm=1"),
        );
        assert_eq!(header(&reply, "Location"), Some("/install?n=started"));
        let request = pending_request(&f);
        assert_eq!(
            (request["kind"].as_str(), request["disk"].as_str()),
            (Some("install"), Some("sda"))
        );

        fs::write(
            f.dir.join("install.conf"),
            "INSTALL_STATE=copying\nINSTALL_PROGRESS=35\n",
        )
        .unwrap();
        let page = text(&get(&mut f.app, "/install", Some(&cookie)));
        assert!(
            page.contains("35 %")
                && page.contains("refresh")
                && !page.contains("<form method=\"post\" action=\"/install\"")
        );
        fs::write(f.dir.join("install.conf"), "INSTALL_STATE=done\n").unwrap();
        let page = text(&get(&mut f.app, "/install", Some(&cookie)));
        assert!(page.contains("entfernen") && page.contains("/system/reboot"));
        fs::write(
            f.dir.join("install.conf"),
            "INSTALL_STATE=failed\nINSTALL_MESSAGE=target-too-small\n",
        )
        .unwrap();
        assert!(text(&get(&mut f.app, "/install", Some(&cookie))).contains("zu klein"));
    }

    #[test]
    fn form_parsing() {
        assert_eq!(
            parse_form(b"a=1&b=%C5%9Fifre+x&c"),
            vec![
                ("a".into(), "1".into()),
                ("b".into(), "şifre x".into()),
                ("c".into(), "".into())
            ]
        );
        assert!(parse_form(b"a=%ZZ").is_empty());
        assert!(parse_form(&vec![b'a'; MAX_FORM_BYTES + 1]).is_empty());
    }
    #[test]
    fn tv_remote_presses_keys_and_needs_a_session() {
        let mut f = fixture();
        assert_eq!(get(&mut f.app, "/tv", None).status, 303);
        let (cookie, csrf) = signed_in(&mut f);
        let page = text(&get(&mut f.app, "/tv", Some(&cookie)));
        assert!(page.contains(r#"action="/tv/key""#) && page.contains(r#"src="/tv/frame.jpg""#));
        assert!(page.contains(r#"<script src="/tv.js" defer></script>"#));
        assert!(text(&get(&mut f.app, "/", Some(&cookie))).contains(r#"href="/tv""#));
        let script = get(&mut f.app, "/tv.js", None).with_security_headers();
        assert_eq!(
            header(&script, "Content-Type"),
            Some("text/javascript; charset=utf-8")
        );
        assert!(header(&script, "Content-Security-Policy")
            .unwrap()
            .contains("script-src 'self'; connect-src 'self'"));

        // dede-remote not running: the page says so.
        let reply = post(
            &mut f.app,
            "/tv/key",
            &cookie,
            &format!("csrf={csrf}&action=ok"),
        );
        assert_eq!(header(&reply, "Location"), Some("/tv?n=tv-offline"));
        let reply = post(
            &mut f.app,
            "/tv/key",
            &cookie,
            &format!("csrf={csrf}&action=ok&js=1"),
        );
        assert_eq!(reply.status, 503);

        let receiver = std::os::unix::net::UnixDatagram::bind(f.dir.join("press.sock")).unwrap();
        let reply = post(
            &mut f.app,
            "/tv/key",
            &cookie,
            &format!("csrf={csrf}&action=channel-up&js=1"),
        );
        assert_eq!(reply.status, 204);
        let reply = post(
            &mut f.app,
            "/tv/key",
            &cookie,
            &format!("csrf={csrf}&action=digit-0"),
        );
        assert_eq!(header(&reply, "Location"), Some("/tv"));
        let mut buffer = [0; 64];
        let n = receiver.recv(&mut buffer).unwrap();
        assert_eq!(&buffer[..n], b"channel-up");
        let n = receiver.recv(&mut buffer).unwrap();
        assert_eq!(&buffer[..n], b"digit-0");
        assert_eq!(
            post(
                &mut f.app,
                "/tv/key",
                &cookie,
                &format!("csrf={csrf}&action=reboot")
            )
            .status,
            400
        );
        assert_eq!(
            post(&mut f.app, "/tv/key", &cookie, "csrf=wrong&action=ok&js=1").status,
            403
        );
        assert_eq!(f.app.live_socket(), f.dir.join("live.sock"));
    }

    #[test]
    fn channel_edit_and_film_order() {
        let mut f = fixture();
        fs::write(
            f.dir.join("virtual-channels.conf"),
            "[Dede Film]\nnumber = 5\nfolder = film\n\n[Kinder]\nnumber = 8\nfolder = kinder\n",
        )
        .unwrap();
        fs::create_dir_all(f.dir.join("media/film")).unwrap();
        for name in ["a.mp4", "b.mp4"] {
            fs::write(f.dir.join("media/film").join(name), b"x").unwrap();
        }
        let (cookie, csrf) = signed_in(&mut f);
        let list = text(&get(&mut f.app, "/channels", Some(&cookie)));
        assert!(list.contains("2 Filme") && list.contains("0 Filme"));

        let reply = post(
            &mut f.app,
            "/channels/5/films/move",
            &cookie,
            &format!("csrf={csrf}&film=b.mp4&to=up"),
        );
        assert_eq!(
            header(&reply, "Location"),
            Some("/channels/5?n=order-saved")
        );
        let page = text(&get(&mut f.app, "/channels/5?n=order-saved", Some(&cookie)));
        assert!(page.find("b.mp4").unwrap() < page.find("a.mp4").unwrap());
        assert!(page.contains("Reihenfolge gespeichert"));
        assert_eq!(
            fs::read_to_string(f.dir.join("media/film/.dede-order")).unwrap(),
            "b.mp4\na.mp4\n"
        );

        let page = text(&post(
            &mut f.app,
            "/channels/5/edit",
            &cookie,
            &format!("csrf={csrf}&name=Kinder&number=5"),
        ));
        assert!(page.contains(r#"role="alert""#));
        let page = text(&post(
            &mut f.app,
            "/channels/5/edit",
            &cookie,
            &format!("csrf={csrf}&name=Filme&number=8"),
        ));
        assert!(page.contains(r#"role="alert""#));
        let reply = post(
            &mut f.app,
            "/channels/5/edit",
            &cookie,
            &format!("csrf={csrf}&name=Filme&number=6"),
        );
        assert!(header(&reply, "Location")
            .unwrap()
            .ends_with("?back=/channels/6"));
        let request = pending_request(&f);
        assert_eq!(request["channels"][0]["name"], "Filme");
        assert_eq!(request["channels"][0]["number"], 6);
        assert_eq!(request["channels"][0]["folder"], "film");
    }

    #[test]
    fn backup_and_restore_with_preview() {
        use std::io::Write;
        let mut f = fixture();
        fs::write(
            f.dir.join("virtual-channels.conf"),
            "[Dede Film]\nnumber = 5\nfolder = film\n",
        )
        .unwrap();
        fs::create_dir_all(f.dir.join("media/film")).unwrap();
        fs::write(f.dir.join("media/film/a.mp4"), b"film").unwrap();
        fs::write(
            f.dir.join("iptv.conf"),
            "M3U_URL=https://iptv.example/l.m3u?token=s\n",
        )
        .unwrap();
        fs::write(
            f.dir.join("remote-control.conf"),
            "DEVICE=1d57:ad03\nKEY_115=volume-up\nVOLUME_START=30\nVOLUME_MAX=70\n",
        )
        .unwrap();
        let (cookie, csrf) = signed_in(&mut f);
        fs::write(f.dir.join("ui.conf"), "LANGUAGE=tr\n").unwrap();
        assert!(
            text(&get(&mut f.app, "/system", Some(&cookie))).contains(r#"action="/system/backup""#)
        );

        let (manifest, films) = f.app.backup_plan(true).unwrap();
        assert_eq!(films.len(), 1);
        let settings: serde_json::Value = serde_json::from_slice(&manifest).unwrap();
        assert_eq!(settings["language"], "tr");
        assert_eq!(settings["remote"]["keys"]["volume-up"], 115);
        assert_eq!(settings["ipv6"], serde_json::Value::Null);
        let mut tar = Vec::new();
        backup::write(&mut tar, &manifest, &films).unwrap();
        assert!(f.app.backup_plan(false).unwrap().1.is_empty());

        // Restore into an emptied TV: nothing changes before the confirmation.
        fs::remove_file(f.dir.join("media/film/a.mp4")).unwrap();
        let (token, stage) = f.app.new_stage().unwrap();
        let mut restore = backup::Restore::new(stage.clone());
        restore.write_all(&tar).unwrap();
        assert!(restore.finish().is_some());
        let page = text(&get(
            &mut f.app,
            &format!("/system/restore/{token}"),
            Some(&cookie),
        ));
        assert!(
            page.contains("Türkçe")
                && page.contains("05 Dede Film")
                && page.contains("iptv.example")
        );
        assert!(!page.contains("token=s"));
        assert!(!f.dir.join("media/film/a.mp4").exists());
        let reply = post(
            &mut f.app,
            &format!("/system/restore/{token}"),
            &cookie,
            &format!("csrf={csrf}"),
        );
        assert!(header(&reply, "Location").unwrap().starts_with("/apply/"));
        assert_eq!(fs::read(f.dir.join("media/film/a.mp4")).unwrap(), b"film");
        assert!(!stage.exists());
        let request = pending_request(&f);
        assert_eq!(request["kind"], "restore");
        assert_eq!(
            request["channels"][0],
            serde_json::json!({"name": "Dede Film", "number": 5, "folder": "film"})
        );
        assert_eq!(
            request["iptv"]["m3u_url"],
            "https://iptv.example/l.m3u?token=s"
        );

        // Cancel removes the stage; unknown tokens lead back.
        let (token, stage) = f.app.new_stage().unwrap();
        let reply = post(
            &mut f.app,
            &format!("/system/restore/{token}/cancel"),
            &cookie,
            &format!("csrf={csrf}"),
        );
        assert_eq!(header(&reply, "Location"), Some("/system"));
        assert!(!stage.exists());
        let reply = get(
            &mut f.app,
            &format!("/system/restore/{}", "0".repeat(64)),
            Some(&cookie),
        );
        assert_eq!(header(&reply, "Location"), Some("/system"));
    }
}
