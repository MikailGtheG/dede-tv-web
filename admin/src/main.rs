//! HTTP front end for the administration console.
//!
//! Each request runs in its own thread; the app state sits behind a mutex.
//! Film uploads stream to disk without holding the lock.
use dede_tv_admin::app::{
    same_origin, App, Config, Request, Response, LIVE_UPLOAD_MAX, MAX_FORM_BYTES,
};
use dede_tv_admin::{channels, html, media, tv};
use std::env;
use std::io::Read;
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
    let (Some(csrf), true) = (csrf, same_origin(&envelope)) else {
        return respond(request, Response::forbidden(html::rejected(lang)));
    };
    let Some(dir) = dir else {
        return respond(request, redirect(format!("{back}?n=failed")));
    };
    if !kept
        && request
            .body_length()
            .is_none_or(|n| n as u64 > LIVE_UPLOAD_MAX)
    {
        // Read the body first: closing a connection with unread data resets it,
        // and the browser would show an error instead of the hint.
        let _ = std::io::copy(request.as_reader(), &mut std::io::sink());
        return respond(request, redirect(format!("{back}?n=needs-install")));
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
    respond(request, redirect(format!("{back}?n={code}")));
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
