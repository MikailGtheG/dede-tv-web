//! HTTP front end for the administration console.
//!
//! Each request runs in its own thread; the app state sits behind a mutex.
//! Film uploads stream to disk without holding the lock.
use dede_tv_admin::app::{
    same_origin, App, Config, Request, Response, LIVE_UPLOAD_MAX, MAX_FORM_BYTES,
};
use dede_tv_admin::{backup, channels, html, media, prayer, tv};
use std::env;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const MAX_THREADS: usize = 16;

fn setting(name: &str, default: &str) -> String {
    env::var(name).unwrap_or_else(|_| default.to_string())
}

fn header(request: &tiny_http::Request, name: &'static str) -> Option<String> {
    request
        .headers()
        .iter()
        .find(|h| h.field.equiv(name))
        .map(|h| h.value.as_str().to_string())
}

fn respond(request: tiny_http::Request, reply: Response) {
    let reply = reply.with_security_headers();
    let mut response = tiny_http::Response::from_data(reply.body).with_status_code(reply.status);
    for (name, value) in reply.headers {
        if let Ok(h) = tiny_http::Header::from_bytes(name.as_bytes(), value.as_bytes()) {
            response.add_header(h);
        }
    }
    let _ = request.respond(response);
}

fn redirect(to: String) -> Response {
    Response {
        status: 303,
        headers: vec![("Location", to)],
        body: Vec::new(),
    }
}

/// `/channels/<n>/upload` → n
fn upload_channel(path: &str) -> Option<u32> {
    let rest = path.strip_prefix("/channels/")?.strip_suffix("/upload")?;
    channels::parse_number(rest)
}

fn upload(app: &Mutex<App>, mut request: tiny_http::Request, envelope: Request, number: u32) {
    let (csrf, dir, lang, kept) = {
        let app = app.lock().unwrap();
        let lang = app.lang_now();
        let csrf = app.session_csrf(envelope.cookie.as_deref());
        (csrf, app.upload_target(number), lang, app.media_kept())
    };
    let back = format!("/channels/{number}");
    // The page's script uploads one film per request and sends them to the
    // TV once at the end; it gets a status and a short reason, no page.
    let deferred = envelope.query == "defer=1";
    let failed = |code: &str| {
        if deferred {
            Response {
                status: 422,
                headers: vec![("Content-Type", "text/plain".into())],
                body: code.as_bytes().to_vec(),
            }
        } else {
            redirect(format!("{back}?n={code}"))
        }
    };
    let (Some(csrf), true) = (csrf, same_origin(&envelope)) else {
        return respond(request, Response::forbidden(html::rejected(lang)));
    };
    let Some(dir) = dir else {
        return respond(request, failed("failed"));
    };
    if !kept
        && request
            .body_length()
            .is_none_or(|n| n as u64 > LIVE_UPLOAD_MAX)
    {
        // Read the body first: closing a connection with unread data resets it,
        // and the browser would show an error instead of the hint.
        let _ = std::io::copy(request.as_reader(), &mut std::io::sink());
        return respond(request, failed("needs-install"));
    }
    let Some(boundary) = header(&request, "Content-Type").and_then(|t| media::boundary(&t)) else {
        return respond(request, Response::forbidden(html::rejected(lang)));
    };
    let result = media::receive(request.as_reader(), &boundary, &csrf, &dir);
    let code = match &result {
        Ok(stored) => {
            eprintln!(
                "dede-tv-admin: {} film(s) uploaded to channel {number} from {}",
                stored.len(),
                envelope.remote
            );
            if deferred {
                return respond(request, Response::empty(204));
            }
            return respond(request, app.lock().unwrap().send_films(number));
        }
        Err(media::UploadError::Forbidden) => {
            return respond(request, Response::forbidden(html::rejected(lang)))
        }
        Err(media::UploadError::BadName) => "bad-name",
        Err(media::UploadError::Exists) => "exists",
        Err(e) => {
            eprintln!("dede-tv-admin: upload to channel {number} failed: {e:?}");
            "failed"
        }
    };
    respond(request, failed(code));
}

/// One or more ad spots into the shared folder; back to the ads page.
fn ads_upload(app: &Mutex<App>, mut request: tiny_http::Request, envelope: Request) {
    let (csrf, dir, lang, kept) = {
        let app = app.lock().unwrap();
        let lang = app.lang_now();
        let csrf = app.session_csrf(envelope.cookie.as_deref());
        (csrf, app.ads_target(), lang, app.media_kept())
    };
    let (Some(csrf), true) = (csrf, same_origin(&envelope)) else {
        return respond(request, Response::forbidden(html::rejected(lang)));
    };
    let Some(dir) = dir else {
        return respond(request, redirect("/ads?n=failed".into()));
    };
    if !kept
        && request
            .body_length()
            .is_none_or(|n| n as u64 > LIVE_UPLOAD_MAX)
    {
        let _ = std::io::copy(request.as_reader(), &mut std::io::sink());
        return respond(request, redirect("/ads?n=needs-install".into()));
    }
    let Some(boundary) = header(&request, "Content-Type").and_then(|t| media::boundary(&t)) else {
        return respond(request, Response::forbidden(html::rejected(lang)));
    };
    let code = match media::receive(request.as_reader(), &boundary, &csrf, &dir) {
        Ok(stored) => {
            eprintln!(
                "dede-tv-admin: {} ad spot(s) uploaded from {}",
                stored.len(),
                envelope.remote
            );
            // Without this the TV would only play new spots after a restart.
            let reply = app.lock().unwrap().send_ads(&envelope, "ad spot upload");
            return respond(request, reply);
        }
        Err(media::UploadError::Forbidden) => {
            return respond(request, Response::forbidden(html::rejected(lang)))
        }
        Err(media::UploadError::BadName) => "bad-name",
        Err(media::UploadError::Exists) => "exists",
        Err(e) => {
            eprintln!("dede-tv-admin: ad spot upload failed: {e:?}");
            "failed"
        }
    };
    respond(request, redirect(format!("/ads?n={code}")));
}

/// Today's date (UTC) as YYYY-MM-DD, for the backup's file name.
fn today() -> String {
    let days = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400) as i64;
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// The backup as a download, written by its own thread while it is sent.
fn backup_download(app: &Mutex<App>, request: tiny_http::Request, envelope: &Request) {
    let plan = {
        let app = app.lock().unwrap();
        match app.session_csrf(envelope.cookie.as_deref()) {
            None => Err(()),
            Some(_) => Ok(app.backup_plan(envelope.query == "films=1")),
        }
    };
    let (manifest, films) = match plan {
        Err(()) => return respond(request, redirect("/login".into())),
        Ok(None) => return respond(request, redirect("/system?n=save-failed".into())),
        Ok(Some(plan)) => plan,
    };
    let length = backup::size(&manifest, &films);
    let Ok((reader, mut writer)) = std::os::unix::net::UnixStream::pair() else {
        return respond(request, redirect("/system?n=save-failed".into()));
    };
    let count = films.len();
    std::thread::spawn(move || {
        let mut out = std::io::BufWriter::with_capacity(256 * 1024, &mut writer);
        if let Err(e) = backup::write(&mut out, &manifest, &films).and_then(|_| out.flush()) {
            eprintln!("dede-tv-admin: backup download stopped: {e}");
        }
    });
    eprintln!(
        "dede-tv-admin: backup ({count} films) for {}",
        envelope.remote
    );
    let headers = [
        ("Content-Type", "application/x-tar".to_string()),
        (
            "Content-Disposition",
            format!(r#"attachment; filename="dede-tv-backup-{}.tar""#, today()),
        ),
    ];
    let mut response =
        tiny_http::Response::new(200.into(), Vec::new(), reader, Some(length as usize), None);
    for (name, value) in headers
        .into_iter()
        .chain(Response::empty(200).with_security_headers().headers)
    {
        if let Ok(h) = tiny_http::Header::from_bytes(name.as_bytes(), value.as_bytes()) {
            response.add_header(h);
        }
    }
    let _ = request.respond(response);
}

/// A backup to restore: unpacked into a staging folder while it arrives,
/// then the owner sees what would change.
fn restore_upload(app: &Mutex<App>, mut request: tiny_http::Request, envelope: Request) {
    let (csrf, lang, kept, stage) = {
        let app = app.lock().unwrap();
        let csrf = app.session_csrf(envelope.cookie.as_deref());
        let stage = csrf.as_ref().and_then(|_| app.new_stage());
        (csrf, app.lang_now(), app.media_kept(), stage)
    };
    let (Some(csrf), true) = (csrf, same_origin(&envelope)) else {
        return respond(request, Response::forbidden(html::rejected(lang)));
    };
    let Some((token, stage)) = stage else {
        return respond(request, redirect("/system?n=save-failed".into()));
    };
    let fail = |request: tiny_http::Request, code: &str| {
        let _ = std::fs::remove_dir_all(&stage);
        respond(request, redirect(format!("/system?n={code}")));
    };
    if !kept
        && request
            .body_length()
            .is_none_or(|n| n as u64 > LIVE_UPLOAD_MAX)
    {
        let _ = std::io::copy(request.as_reader(), &mut std::io::sink());
        return fail(request, "restore-needs-install");
    }
    let Some(boundary) = header(&request, "Content-Type").and_then(|t| media::boundary(&t)) else {
        return fail(request, "restore-bad");
    };
    let mut restore = backup::Restore::new(stage.clone());
    let result = backup::receive(request.as_reader(), &boundary, &csrf, &mut restore);
    match (result, restore.finish()) {
        (Ok(()), Some(_)) => respond(request, redirect(format!("/system/restore/{token}"))),
        (Err(media::UploadError::Forbidden), _) => {
            let _ = std::fs::remove_dir_all(&stage);
            respond(request, Response::forbidden(html::rejected(lang)))
        }
        (Err(media::UploadError::Io), _) => fail(request, "failed"),
        _ => fail(request, "restore-bad"),
    }
}

/// The Ezan file (MP3), replaced only once it arrived whole.
fn ezan_upload(app: &Mutex<App>, mut request: tiny_http::Request, envelope: Request) {
    let (csrf, lang, dir) = {
        let app = app.lock().unwrap();
        (
            app.session_csrf(envelope.cookie.as_deref()),
            app.lang_now(),
            app.prayer_dir(),
        )
    };
    let (Some(csrf), true) = (csrf, same_origin(&envelope)) else {
        return respond(request, Response::forbidden(html::rejected(lang)));
    };
    let Some(boundary) = header(&request, "Content-Type").and_then(|t| media::boundary(&t)) else {
        return respond(request, redirect("/prayer?n=ezan-bad".into()));
    };
    let part = dir.join(".ezan.part");
    let result = std::fs::File::create(&part)
        .map_err(|_| media::UploadError::Io)
        .and_then(|file| {
            let mut sink = prayer::Limited {
                inner: std::io::BufWriter::new(file),
                written: 0,
            };
            media::receive_part(request.as_reader(), &boundary, &csrf, "ezan", &mut sink)?;
            sink.inner.flush().map_err(|_| media::UploadError::Io)
        });
    let mut head = [0u8; 4];
    let complete = result.is_ok()
        && std::fs::File::open(&part)
            .and_then(|mut f| std::io::Read::read_exact(&mut f, &mut head))
            .is_ok()
        && prayer::looks_like_mp3(&head)
        && std::fs::rename(&part, prayer::ezan_file(&dir)).is_ok();
    let _ = std::fs::remove_file(&part);
    match result {
        Err(media::UploadError::Forbidden) => {
            respond(request, Response::forbidden(html::rejected(lang)))
        }
        _ if complete => {
            eprintln!("dede-tv-admin: Ezan file uploaded from {}", envelope.remote);
            respond(request, redirect("/prayer?n=ezan-saved".into()))
        }
        _ => respond(request, redirect("/prayer?n=ezan-bad".into())),
    }
}

/// A camera recording, streamed from disk.
fn camera_clip(app: &Mutex<App>, request: tiny_http::Request, envelope: &Request) {
    let path = app
        .lock()
        .unwrap()
        .camera_clip(envelope.cookie.as_deref(), &envelope.query);
    let file = path.as_ref().and_then(|p| std::fs::File::open(p).ok());
    let (Some(path), Some(file)) = (path, file) else {
        return respond(request, Response::empty(404));
    };
    let Ok(length) = file.metadata().map(|m| m.len()) else {
        return respond(request, Response::empty(404));
    };
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let headers = [
        ("Content-Type", "video/mp4".to_string()),
        (
            "Content-Disposition",
            format!(r#"attachment; filename="{name}""#),
        ),
    ];
    let mut response =
        tiny_http::Response::new(200.into(), Vec::new(), file, Some(length as usize), None);
    for (name, value) in headers
        .into_iter()
        .chain(Response::empty(200).with_security_headers().headers)
    {
        if let Ok(h) = tiny_http::Header::from_bytes(name.as_bytes(), value.as_bytes()) {
            response.add_header(h);
        }
    }
    let _ = request.respond(response);
}

/// The next frame of the TV picture; waits for dede-live without the lock.
fn live_frame(app: &Mutex<App>, request: tiny_http::Request, envelope: &Request) {
    let socket = {
        let app = app.lock().unwrap();
        app.session_csrf(envelope.cookie.as_deref())
            .map(|_| app.live_socket())
    };
    let Some(socket) = socket else {
        return respond(request, Response::empty(403));
    };
    let reply = match tv::frame(&socket) {
        Ok(jpeg) => Response {
            status: 200,
            headers: vec![("Content-Type", "image/jpeg".into())],
            body: jpeg,
        },
        Err(_) => Response::empty(503),
    };
    respond(request, reply);
}

fn serve(app: &Mutex<App>, mut request: tiny_http::Request) {
    let Some(remote) = request.remote_addr().map(|a| a.ip()) else {
        return;
    };
    let (path, query) = match request.url().split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (request.url().to_string(), String::new()),
    };
    let mut envelope = Request {
        method: request.method().as_str().to_string(),
        path,
        query,
        host: header(&request, "Host"),
        origin: header(&request, "Origin"),
        cookie: header(&request, "Cookie"),
        remote,
        body: Vec::new(),
    };
    if envelope.method == "GET" && envelope.path == "/system/backup" {
        return backup_download(app, request, &envelope);
    }
    if envelope.method == "POST" && envelope.path == "/system/restore" {
        return restore_upload(app, request, envelope);
    }
    if envelope.method == "POST" && envelope.path == "/prayer/ezan" {
        return ezan_upload(app, request, envelope);
    }
    if envelope.method == "POST" && envelope.path == "/ads/upload" {
        return ads_upload(app, request, envelope);
    }
    if envelope.method == "GET" && envelope.path == "/cameras/clip" {
        return camera_clip(app, request, &envelope);
    }
    if envelope.method == "GET" && envelope.path == "/tv/frame.jpg" {
        return live_frame(app, request, &envelope);
    }
    if envelope.method == "POST" {
        if let Some(number) = upload_channel(&envelope.path) {
            return upload(app, request, envelope, number);
        }
    }
    let too_large = request.body_length().is_some_and(|n| n > MAX_FORM_BYTES);
    if !too_large {
        let _ = request
            .as_reader()
            .take(MAX_FORM_BYTES as u64 + 1)
            .read_to_end(&mut envelope.body);
    }
    if too_large || envelope.body.len() > MAX_FORM_BYTES {
        let _ = request.respond(tiny_http::Response::empty(413));
        return;
    }
    let reply = app.lock().unwrap().handle(&envelope);
    respond(request, reply);
}

fn main() {
    let listen = setting("DEDE_ADMIN_LISTEN", "0.0.0.0:8080");
    let app = Arc::new(Mutex::new(App::new(Config {
        state_dir: PathBuf::from(setting("DEDE_ADMIN_STATE", "/var/lib/dede-tv-admin")),
        runtime_dir: PathBuf::from(setting("DEDE_ADMIN_RUNTIME", "/run/dede-tv-admin")),
        ui_config: PathBuf::from(setting("DEDE_UI_CONFIG", "/etc/dede-tv/ui.conf")),
        ads_config: PathBuf::from(setting("DEDE_ADS_CONFIG", "/etc/dede-tv/ads.json")),
        timezone_config: PathBuf::from(setting("DEDE_TIMEZONE_CONFIG", "/etc/dede-tv/timezone")),
        channels_config: PathBuf::from(setting(
            "DEDE_CHANNELS_CONFIG",
            "/etc/dede-tv/virtual-channels.conf",
        )),
        media_root: PathBuf::from(setting("DEDE_MEDIA_ROOT", "/srv/dede-tv/media")),
        iptv_config: PathBuf::from(setting("DEDE_IPTV_CONFIG", "/etc/dede-tv/iptv.conf")),
        tailscale_config: PathBuf::from(setting("DEDE_TS_CONFIG", "/etc/dede-tv/tailscale.conf")),
        update_state: PathBuf::from(setting("DEDE_UPDATE_STATE", "/etc/dede-tv/update.conf")),
        version_file: PathBuf::from(setting("DEDE_VERSION_FILE", "/usr/share/dede-tv/version")),
        install_state: PathBuf::from(setting("DEDE_INSTALL_STATE", "/run/dede-tv/install.conf")),
        sys_block: PathBuf::from(setting("DEDE_SYS_BLOCK", "/sys/block")),
        mounts: PathBuf::from(setting("DEDE_MOUNTS", "/proc/self/mounts")),
        remote_config: PathBuf::from(setting("DEDE_REMOTE_CONFIG", "/etc/dede-tv/remote.conf")),
        ipv6_config: PathBuf::from(setting("DEDE_IPV6_CONFIG", "/etc/dede-tv/ipv6.conf")),
        if_inet6: PathBuf::from(setting("DEDE_IF_INET6", "/proc/net/if_inet6")),
        dyndns_status: PathBuf::from(setting(
            "DEDE_DYNDNS_STATUS",
            "/run/dede-dyndns/status.json",
        )),
        remote_control_config: PathBuf::from(setting(
            "DEDE_REMOTE_CONTROL_CONFIG",
            "/etc/dede-tv/remote-control.conf",
        )),
        press_socket: PathBuf::from(setting("DEDE_REMOTE_PRESS", "/run/dede-remote/press.sock")),
        live_socket: PathBuf::from(setting("DEDE_LIVE_SOCKET", "/run/dede-live/live.sock")),
        devmode_until: PathBuf::from(setting("DEDE_DEVMODE_UNTIL", "/run/dede-devmode/until")),
        asound: PathBuf::from(setting("DEDE_ASOUND", "/proc/asound")),
        audio_config: PathBuf::from(setting("DEDE_AUDIO_CONFIG", "/etc/dede-tv/audio.conf")),
        measure_report: PathBuf::from(setting(
            "DEDE_MEASURE_REPORT",
            "/run/dede-measure/report.txt",
        )),
        lineup_dir: PathBuf::from(setting("DEDE_LINEUP_DIR", "/srv/dede-tv/lineup")),
        stats_dir: PathBuf::from(setting("DEDE_STATS_DIR", "/srv/dede-tv/stats")),
        media_status: PathBuf::from(setting("DEDE_MEDIA_STATUS", "/run/dede-media/status.json")),
        camera_public: PathBuf::from(setting(
            "DEDE_CAMERA_PUBLIC",
            "/etc/dede-tv/cameras-public.json",
        )),
        camera_status: PathBuf::from(setting(
            "DEDE_CAMERA_STATUS",
            "/run/dede-camera/status.json",
        )),
        camera_root: PathBuf::from(setting("DEDE_CAMERA_ROOT", "/srv/dede-tv/cameras")),
        prayer_config: PathBuf::from(setting("DEDE_PRAYER_CONFIG", "/etc/dede-tv/prayer.json")),
        prayer_dir: PathBuf::from(setting("DEDE_PRAYER_DIR", "/srv/dede-tv/prayer")),
    })));
    let server = match tiny_http::Server::http(&listen) {
        Ok(server) => Arc::new(server),
        Err(error) => {
            eprintln!("dede-tv-admin: cannot listen on {listen}: {error}");
            std::process::exit(1);
        }
    };
    eprintln!("dede-tv-admin: listening on {listen}");
    let workers: Vec<_> = (0..MAX_THREADS)
        .map(|_| {
            let (server, app) = (Arc::clone(&server), Arc::clone(&app));
            std::thread::spawn(move || {
                for request in server.incoming_requests() {
                    serve(&app, request);
                }
            })
        })
        .collect();
    for worker in workers {
        let _ = worker.join();
    }
}
