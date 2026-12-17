//! Server-rendered pages. Every dynamic value goes through `escape`.
use crate::i18n::{t, Lang, Text};
use std::fmt::Write;

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

pub enum Notice {
    Error(Text),
    Ok(Text),
}

fn notice(lang: Lang, notice: Option<Notice>) -> String {
    match notice {
        Some(Notice::Error(text)) => {
            format!(
                r#"<p class="msg" role="alert">{}</p>"#,
                escape(t(lang, text))
            )
        }
        Some(Notice::Ok(text)) => {
            format!(
                r#"<p class="msg ok" role="status">{}</p>"#,
                escape(t(lang, text))
            )
        }
        None => String::new(),
    }
}

fn page(lang: Lang, title: Text, header_extra: &str, body: &str) -> String {
    format!(
        r##"<!DOCTYPE html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<title>{title} – Dede TV</title>
<meta name="theme-color" content="#f2f2f7" media="(prefers-color-scheme: light)">
<meta name="theme-color" content="#000000" media="(prefers-color-scheme: dark)">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="stylesheet" href="/style.css">
</head>
<body>
<header><strong>{logo}<span><b>Dede</b> TV</span></strong>{header_extra}</header>
<main>
{body}
</main>
</body>
</html>
"##,
        lang = lang.code(),
        title = escape(t(lang, title)),
        logo = logo("logo"),
    )
}

/// The lion, inline so it takes the text colour (`currentColor`).
fn logo(class: &str) -> String {
    const LOGO: &str = include_str!("../static/logo.svg");
    LOGO.trim()
        .replacen(
            "<svg ",
            &format!(r#"<svg class="{class}" aria-hidden="true" "#),
            1,
        )
        .replacen(r#" role="img" aria-label="Dede TV""#, "", 1)
}

fn hidden(name: &str, value: &str) -> String {
    format!(
        r#"<input type="hidden" name="{}" value="{}">"#,
        escape(name),
        escape(value)
    )
}

pub fn setup(lang: Lang, form_token: &str, message: Option<Notice>) -> String {
    let body = format!(
        r#"{logo}
<h1 class="center">{title}</h1>
<p>{intro}</p>
{notice}
<form method="post" action="/setup">
{token}
<label for="code">{code}</label>
<input id="code" name="code" inputmode="numeric" autocomplete="one-time-code" maxlength="12" required autofocus>
<label for="password">{new}</label>
<input id="password" name="password" type="password" autocomplete="new-password" minlength="10" required>
<p class="hint">{hint}</p>
<label for="repeat">{repeat}</label>
<input id="repeat" name="repeat" type="password" autocomplete="new-password" minlength="10" required>
<button type="submit">{save}</button>
</form>"#,
        logo = logo("logo large"),
        title = escape(t(lang, Text::SetupTitle)),
        intro = escape(t(lang, Text::SetupIntro)),
        notice = notice(lang, message),
        token = hidden("form", form_token),
        code = escape(t(lang, Text::SetupCode)),
        new = escape(t(lang, Text::NewPassword)),
        hint = escape(t(lang, Text::PasswordHint)),
        repeat = escape(t(lang, Text::RepeatPassword)),
        save = escape(t(lang, Text::Save)),
    );
    page(lang, Text::SetupTitle, "", &body)
}

pub fn login(lang: Lang, form_token: &str, message: Option<Notice>) -> String {
    let body = format!(
        r#"{logo}
<h1 class="center">{title}</h1>
{notice}
<form method="post" action="/login">
{token}
<label for="password">{password}</label>
<input id="password" name="password" type="password" autocomplete="current-password" required autofocus>
<button type="submit">{login}</button>
</form>"#,
        logo = logo("logo large"),
        title = escape(t(lang, Text::LoginTitle)),
        notice = notice(lang, message),
        token = hidden("form", form_token),
        password = escape(t(lang, Text::Password)),
        login = escape(t(lang, Text::LogIn)),
    );
    page(lang, Text::LoginTitle, "", &body)
}

fn logout_form(lang: Lang, csrf: &str) -> String {
    format!(
        r#"<form method="post" action="/logout">{}<button class="link" type="submit">{}</button></form>"#,
        hidden("csrf", csrf),
        escape(t(lang, Text::LogOut))
    )
}

fn post_button(
    action: &str,
    csrf: &str,
    extra: &[(&str, &str)],
    label: &str,
    class: &str,
) -> String {
    let fields: String = extra.iter().map(|(k, v)| hidden(k, v)).collect();
    format!(
        r#"<form method="post" action="{}">{}{}<button class="{}" type="submit">{}</button></form>"#,
        escape(action),
        hidden("csrf", csrf),
        fields,
        class,
        escape(label)
    )
}

pub fn channels(
    lang: Lang,
    csrf: &str,
    list: &[crate::channels::Channel],
    films: &[usize],
    media: Option<&crate::optimize::Status>,
    message: Option<Notice>,
) -> String {
    let mut rows = String::new();
    for (i, c) in list.iter().enumerate() {
        let count = films
            .get(i)
            .map(|n| {
                format!(
                    r#"<span class="size">{n} {}</span>"#,
                    escape(t(lang, Text::FilmCount))
                )
            })
            .unwrap_or_default();
        rows.push_str(&format!(
            r#"<a class="row" href="/channels/{n}"><span class="num">{n:02}</span><span>{name}</span>{count}</a>"#,
            n = c.number,
            name = escape(&c.name)
        ));
    }
    if rows.is_empty() {
        rows = format!(
            r#"<p class="empty">{}</p>"#,
            escape(t(lang, Text::NoChannels))
        );
    }
    let body = format!(
        r#"<p><a href="/">← {back}</a></p>
<h1>{title}</h1>
{notice}<p>{intro}</p>
<nav class="rows">{rows}</nav>
<a class="button" href="/channels/new">+ {new}</a>
{media}"#,
        back = escape(t(lang, Text::Back)),
        title = escape(t(lang, Text::ChannelsTitle)),
        notice = notice(lang, message),
        intro = escape(t(lang, Text::ChannelsIntro)),
        new = escape(t(lang, Text::NewChannel)),
        media = media
            .map(|m| media_status(lang, csrf, m))
            .unwrap_or_default(),
    );
    page(lang, Text::ChannelsTitle, &logout_form(lang, csrf), &body)
}

/// All channels of the TV: move, block and save; dead ones can be released.
/// `order` and `blocked` are positions into `list` (the draft).
#[allow(clippy::too_many_arguments)]
pub fn lineup(
    lang: Lang,
    csrf: &str,
    list: &[crate::lineup::Entry],
    order: &[usize],
    blocked: &std::collections::HashSet<usize>,
    dead: &std::collections::HashSet<String>,
    changed: bool,
    message: Option<Notice>,
) -> String {
    let numbers = crate::lineup::numbers(order, blocked);
    let button = |act: &str, row: usize, label: Text, text: &str, class: &str, disabled: bool| {
        format!(
            r#"<button class="{class}" type="submit" name="act" value="{act}:{row}" aria-label="{l}" title="{l}"{}>{text}</button>"#,
            if disabled { " disabled" } else { "" },
            l = escape(t(lang, label)),
            text = escape(text),
        )
    };
    let mut rows = String::new();
    for (row, &i) in order.iter().enumerate() {
        let entry = &list[i];
        let is_blocked = blocked.contains(&i);
        let state = if is_blocked {
            format!(
                r#"<span class="size">{}</span>"#,
                escape(t(lang, Text::LineupBlocked))
            )
        } else if dead.contains(&entry.key) {
            format!(
                r#"<span class="size dead">{}</span><button class="link" type="submit" name="release" value="{}" data-index="{i}">{}</button>"#,
                escape(t(lang, Text::LineupDead)),
                escape(&entry.key),
                escape(t(lang, Text::LineupRelease))
            )
        } else {
            String::new()
        };
        let toggle = if is_blocked {
            button(
                "toggle",
                row,
                Text::LineupUnblock,
                t(lang, Text::LineupUnblock),
                "link",
                false,
            )
        } else {
            button(
                "toggle",
                row,
                Text::LineupBlock,
                t(lang, Text::LineupBlock),
                "link",
                false,
            )
        };
        let _ = write!(
            rows,
            r#"<div class="row film{grey}"><span class="num">{num}</span><span class="title">{name}<span class="size">{kind}</span>{state}</span><span class="actions">{up}{down}{toggle}</span></div>"#,
            grey = if is_blocked { " blocked" } else { "" },
            num = numbers[row].map_or("–".to_string(), |n| format!("{n:02}")),
            name = escape(&entry.name),
            kind = escape(t(
                lang,
                if entry.own {
                    Text::LineupOwn
                } else {
                    Text::LineupInternet
                }
            )),
            up = button("up", row, Text::MoveUp, "↑", "round", row == 0),
            down = button(
                "down",
                row,
                Text::MoveDown,
                "↓",
                "round",
                row + 1 == order.len()
            ),
        );
    }
    let content = if list.is_empty() {
        format!(
            r#"<p class="empty">{}</p>"#,
            escape(t(lang, Text::LineupEmpty))
        )
    } else {
        format!(
            r#"<form method="post" action="/lineup">{token}{order}{blocked}
<div class="rows films">{rows}</div>
{unsaved}<p class="hint">{hint}</p>
<button type="submit" name="act" value="save">{save}</button>
</form>"#,
            token = hidden("csrf", csrf),
            order = hidden("order", &crate::lineup::join(order.iter().copied())),
            blocked = hidden("blocked", &{
                let mut b: Vec<usize> = blocked.iter().copied().collect();
                b.sort_unstable();
                crate::lineup::join(b)
            }),
            unsaved = if changed {
                format!(
                    r#"<p class="msg warn" role="status">{}</p>"#,
                    escape(t(lang, Text::LineupUnsaved))
                )
            } else {
                String::new()
            },
            hint = escape(t(lang, Text::LineupHint)),
            save = escape(t(lang, Text::LineupSave)),
        )
    };
    let body = format!(
        r#"<p><a href="/">← {back}</a></p>
<h1>{title}</h1>
{notice}<p>{intro}</p>
{content}"#,
        back = escape(t(lang, Text::Back)),
        title = escape(t(lang, Text::LineupTitle)),
        notice = notice(lang, message),
        intro = escape(t(lang, Text::LineupIntro)),
    );
    page(lang, Text::LineupTitle, &logout_form(lang, csrf), &body)
}

/// The camera module: settings, the service's report, buffered recordings
/// and fetching a recording from a camera.
pub fn cameras(
    lang: Lang,
    csrf: &str,
    settings: &crate::cameras::Settings,
    status: Option<&crate::cameras::Status>,
    clips: &[(String, Vec<crate::cameras::Clip>)],
    message: Option<Notice>,
) -> String {
    use crate::cameras::{clip_time, local_label, MAX_CAMERAS, MAX_MINUTES};
    let tx = |text| escape(t(lang, text));
    let keep = tx(Text::CamKeep);
    let mut rows = String::new();
    let shown = (settings.cameras.len() + 1).min(MAX_CAMERAS);
    for i in 0..shown {
        let camera = settings.cameras.get(i).cloned().unwrap_or_default();
        let placeholder = if camera.password_set {
            " placeholder=\"••••••••\""
        } else {
            ""
        };
        let _ = write!(
            rows,
            r#"<fieldset><label for="cn{i}">{name}</label>
<input id="cn{i}" name="cam_name_{i}" maxlength="40" autocomplete="off" value="{cname}">
<label for="ch{i}">{host}</label>
<input id="ch{i}" name="cam_host_{i}" maxlength="253" inputmode="url" autocomplete="off" value="{chost}">
<label for="cp{i}">{password}</label>
<input id="cp{i}" name="cam_password_{i}" type="password" maxlength="128" autocomplete="new-password"{placeholder}>
{keep_hint}</fieldset>
"#,
            name = tx(Text::CamName),
            cname = escape(&camera.name),
            host = tx(Text::CamHost),
            chost = escape(&camera.host),
            password = tx(Text::CamPassword),
            keep_hint = if camera.password_set {
                format!(r#"<p class="hint">{keep}</p>"#)
            } else {
                String::new()
            },
        );
    }
    let report = match status {
        None => format!(r#"<p class="empty">{}</p>"#, tx(Text::CamNoStatus)),
        Some(status) => {
            let mut out = String::from(r#"<div class="rows">"#);
            for state in &status.cameras {
                let mut parts = Vec::new();
                if let (Some(capacity), Some(free)) = (state.capacity, state.free) {
                    parts.push(format!(
                        "{} {} % ({} / {})",
                        tx(Text::CamCard),
                        free * 100 / capacity.max(1),
                        gigabytes(free),
                        gigabytes(capacity)
                    ));
                }
                if state.limit > 0 {
                    parts.push(format!(
                        "{} {} / {}",
                        tx(Text::CamBuffer),
                        gigabytes(state.buffered),
                        gigabytes(state.limit)
                    ));
                }
                if state.unsent > 0 {
                    parts.push(format!("{} {}", tx(Text::CamWaiting), state.unsent));
                }
                if state.full {
                    parts.push(tx(Text::CamFull));
                }
                let error = match state.error.as_deref() {
                    Some("sd") => Some(Text::CamErrSd),
                    Some("fetch") => Some(Text::CamErrFetch),
                    Some("upload") => Some(Text::CamErrUpload),
                    Some("delete") => Some(Text::CamErrDelete),
                    Some(_) => Some(Text::CamErrCamera),
                    None => None,
                };
                if let Some(error) = error {
                    parts.push(format!(r#"<strong class="warn">{}</strong>"#, tx(error)));
                }
                let _ = write!(
                    out,
                    r#"<div class="row"><span><b>{}</b><br><small>{}</small></span></div>"#,
                    escape(&state.name),
                    parts.join(" · ")
                );
            }
            out.push_str("</div>");
            out
        }
    };
    let offset = status.map_or(0, |s| s.utc_offset);
    let mut recordings = String::new();
    for (camera, list) in clips {
        let _ = write!(recordings, "<h2>{}</h2>", escape(camera));
        if list.is_empty() {
            let _ = write!(
                recordings,
                r#"<p class="empty">{}</p>"#,
                tx(Text::CamNoRecordings)
            );
            continue;
        }
        recordings.push_str(r#"<nav class="rows">"#);
        for clip in list {
            let Some((start, seconds)) = clip_time(&clip.name) else {
                continue;
            };
            let _ = write!(
                recordings,
                r#"<a class="row" href="/cameras/clip?camera={cam}&amp;name={name}{relay}" download><span>{when} · {minutes} min{asked}</span><span class="size">{size}</span></a>"#,
                cam = escape(&crate::cameras::slug(camera)),
                name = escape(&clip.name),
                relay = if clip.relay { "&amp;relay=1" } else { "" },
                when = local_label(start, offset),
                minutes = seconds.div_ceil(60),
                asked = if clip.relay {
                    format!(" ({})", tx(Text::CamAsked))
                } else {
                    String::new()
                },
                size = gigabytes(clip.bytes),
            );
        }
        recordings.push_str("</nav>");
    }
    let fetch = if settings.enabled && !settings.cameras.is_empty() {
        let mut options = String::new();
        for camera in &settings.cameras {
            let _ = write!(options, "<option>{}</option>", escape(&camera.name));
        }
        format!(
            r#"<h2>{title}</h2>
<form method="post" action="/cameras/fetch">
{token}
<label for="fc">{camera}</label>
<select id="fc" name="camera">{options}</select>
<label for="fd">{date}</label>
<input id="fd" name="date" type="date" required>
<label for="ft">{from}</label>
<input id="ft" name="time" type="time" required>
<label for="fm">{minutes}</label>
<input id="fm" name="minutes" type="number" min="1" max="{max}" value="10" required>
<p class="hint">{hint}</p>
<button type="submit">{title}</button>
</form>"#,
            title = tx(Text::CamFetch),
            token = hidden("csrf", csrf),
            camera = tx(Text::CamName),
            date = tx(Text::CamDate),
            from = tx(Text::CamFrom),
            minutes = tx(Text::CamMinutes),
            max = MAX_MINUTES,
            hint = tx(Text::CamFetchHint),
        )
    } else {
        String::new()
    };
    let body = format!(
        r#"<p><a href="/">← {back}</a></p>
<h1>{title}</h1>
{notice}<p>{intro}</p>
<p class="hint">{delete_hint}</p>
<h2>{status_title}</h2>
{report}
{recordings_title}
{recordings}
{fetch}
<form method="post" action="/cameras">
{token}
<label class="choice"><input type="checkbox" name="enabled" value="1"{checked}> {enabled}</label>
<h2>{nextcloud}</h2>
<label for="nu">{url}</label>
<input id="nu" name="nc_url" type="url" inputmode="url" maxlength="2048" autocomplete="off" value="{nc_url}">
<label for="nn">{user}</label>
<input id="nn" name="nc_user" maxlength="128" autocomplete="off" value="{nc_user}">
<label for="np">{app_password}</label>
<input id="np" name="nc_password" type="password" maxlength="128" autocomplete="new-password">
{nc_keep}<label for="nf">{folder}</label>
<input id="nf" name="nc_folder" maxlength="120" autocomplete="off" value="{nc_folder}">
<h2>{cameras_title}</h2>
<p class="hint">{row_hint}</p>
{rows}<button type="submit">{save}</button>
</form>"#,
        back = tx(Text::Back),
        title = tx(Text::CamTitle),
        notice = notice(lang, message),
        intro = tx(Text::CamIntro),
        delete_hint = tx(Text::CamDeleteHint),
        status_title = tx(Text::CamStatus),
        recordings_title = if clips.is_empty() {
            String::new()
        } else {
            format!("<h2>{}</h2>", tx(Text::CamRecordings))
        },
        token = hidden("csrf", csrf),
        checked = if settings.enabled { " checked" } else { "" },
        enabled = tx(Text::CamEnabled),
        nextcloud = tx(Text::CamNextcloud),
        url = tx(Text::CamUrl),
        nc_url = escape(&settings.url),
        user = tx(Text::CamUser),
        nc_user = escape(&settings.user),
        app_password = tx(Text::CamAppPassword),
        nc_keep = if settings.password_set {
            format!(r#"<p class="hint">{keep}</p>"#)
        } else {
            String::new()
        },
        folder = tx(Text::CamFolder),
        nc_folder = escape(&settings.folder),
        cameras_title = tx(Text::CamTitle),
        row_hint = tx(Text::CamRowHint),
        save = tx(Text::Save),
    );
    page(lang, Text::CamTitle, &logout_form(lang, csrf), &body)
}

/// Ad spots for own channels: interval, channels with ads, spots with
/// their priority, and the upload.
pub fn ads(
    lang: Lang,
    csrf: &str,
    settings: &crate::ads::Settings,
    channels: &[String],
    spots: &[crate::media::Film],
    message: Option<Notice>,
) -> String {
    let tx = |text| escape(t(lang, text));
    let mut choices = String::new();
    for name in channels {
        let _ = write!(
            choices,
            r#"<label class="choice"><input type="checkbox" name="channel" value="{v}"{c}> {v}</label>"#,
            v = escape(name),
            c = if settings.channels.contains(name) {
                " checked"
            } else {
                ""
            },
        );
    }
    if choices.is_empty() {
        choices = format!(r#"<p class="empty">{}</p>"#, tx(Text::NoChannels));
    }
    let mut rows = String::new();
    for (i, spot) in spots.iter().enumerate() {
        let current = settings
            .priorities
            .get(crate::ads::stem(&spot.name))
            .copied()
            .unwrap_or(crate::ads::DEFAULT_PRIORITY);
        let options = (1..=10u8).fold(String::new(), |mut out, p| {
            let _ = write!(
                out,
                r#"<option value="{p}"{}>{p}</option>"#,
                if p == current { " selected" } else { "" }
            );
            out
        });
        let _ = write!(
            rows,
            r#"<div class="row film"><span class="title">{name}<span class="size">{mb} MB</span></span><span class="actions">{spot}<select name="prio_{i}" aria-label="{prio}" title="{prio}">{options}</select><button class="link" type="submit" formaction="/ads/delete" name="name" value="{name}">{delete}</button></span></div>"#,
            name = escape(&spot.name),
            mb = spot.bytes.div_ceil(1024 * 1024),
            spot = hidden(&format!("spot_{i}"), &spot.name),
            prio = tx(Text::AdsPriority),
            delete = tx(Text::Delete),
        );
    }
    if rows.is_empty() {
        rows = format!(r#"<p class="empty">{}</p>"#, tx(Text::AdsNone));
    }
    let body = format!(
        r#"<p><a href="/">← {back}</a></p>
<h1>{title}</h1>
<p>{intro}</p>
{notice}
<form method="post" action="/ads">
{token}
<label for="interval">{interval}</label>
<input id="interval" name="interval" type="number" min="1" max="360" inputmode="numeric" value="{minutes}" required>
<h2>{channels_title}</h2>
{choices}
<h2>{spots_title}</h2>
<p class="hint">{prio_hint}</p>
<div class="rows films">{rows}</div>
<button type="submit">{save}</button>
</form>
<h2>{upload_title}</h2>
<form method="post" action="/ads/upload" enctype="multipart/form-data">
{token}
<label class="drop"><span class="drop-title">{drop}</span>
<input type="file" name="film" accept="video/*,.mkv,.ts,.m4v,.webm,.avi,.mov" multiple required></label>
<p class="hint">{upload_hint}</p>
<button type="submit">{upload}</button>
</form>"#,
        back = tx(Text::Back),
        title = tx(Text::AdsTitle),
        intro = tx(Text::AdsIntro),
        notice = notice(lang, message),
        token = hidden("csrf", csrf),
        interval = tx(Text::AdsInterval),
        minutes = settings.interval_min,
        channels_title = tx(Text::AdsChannels),
        spots_title = tx(Text::AdsSpots),
        prio_hint = tx(Text::AdsPriorityHint),
        save = tx(Text::Save),
        upload_title = tx(Text::AdsUpload),
        drop = tx(Text::AdsDrop),
        upload_hint = tx(Text::AdsUploadHint),
        upload = tx(Text::AdsUpload),
    );
    page(lang, Text::AdsTitle, &logout_form(lang, csrf), &body)
}

/// Prayer times: the place (id, or chosen from country, state and place
/// lists), the prayers with an Ezan, the Ezan file and the stored times.
#[allow(clippy::too_many_arguments)]
pub fn prayer(
    lang: Lang,
    csrf: &str,
    config: &crate::prayer::Config,
    chosen: (Option<&str>, Option<&str>),
    lists: &[(&str, Option<crate::prayer::Places>)],
    days: &[crate::prayer::Day],
    last: Option<&str>,
    ezan: Option<u64>,
    message: Option<Notice>,
) -> String {
    use crate::prayer::{NAMES, PRAYERS};
    let tx = |text| escape(t(lang, text));
    let place = if config.place_id.is_empty() {
        tx(Text::PrayerNoPlace)
    } else if config.place_name.is_empty() {
        format!(
            "{} {}",
            tx(Text::PrayerPlaceNumber),
            escape(&config.place_id)
        )
    } else {
        format!(
            "{} ({})",
            escape(&config.place_name),
            escape(&config.place_id)
        )
    };
    let mut table = String::new();
    if !days.is_empty() {
        table.push_str("<table class=\"stats\"><tr><th></th>");
        for (date, _) in days {
            let _ = write!(table, "<th>{}.{}.</th>", &date[8..10], &date[5..7]);
        }
        table.push_str("</tr>");
        for (i, (_, name)) in NAMES.iter().enumerate() {
            let _ = write!(table, "<tr><td>{name}</td>");
            for (_, times) in days {
                let _ = write!(table, "<td>{}</td>", escape(&times[i]));
            }
            table.push_str("</tr>");
        }
        table.push_str("</table>");
    }
    let stored = match last {
        Some(last) => format!(
            r#"<p class="hint">{} {}.{}.{}</p>"#,
            tx(Text::PrayerUntil),
            &last[8..10],
            &last[5..7],
            &last[..4]
        ),
        None if !config.place_id.is_empty() => {
            format!(r#"<p class="empty">{}</p>"#, tx(Text::PrayerNoTimes))
        }
        None => String::new(),
    };
    let mut switches = String::new();
    for (i, key) in PRAYERS.iter().enumerate() {
        let name = NAMES.iter().find(|(k, _)| k == key).map_or("", |(_, n)| n);
        let _ = write!(
            switches,
            r#"<label class="choice"><input type="checkbox" name="ezan_{key}" value="1"{checked}> {name}</label>"#,
            checked = if config.ezan[i] { " checked" } else { "" }
        );
    }
    let mut chooser = String::new();
    let mut carried = String::new();
    for (field, list) in lists {
        let selected = match *field {
            "ulke" => chosen.0,
            "sehir" => chosen.1,
            _ => None,
        };
        let title = match *field {
            "ulke" => Text::PrayerCountry,
            "sehir" => Text::PrayerState,
            _ => Text::PrayerDistrict,
        };
        let Some(list) = list else {
            let _ = write!(
                chooser,
                r#"<p class="empty">{}</p>"#,
                tx(Text::PrayerListMissing)
            );
            break;
        };
        let mut options = r#"<option value="">–</option>"#.to_string();
        for (id, name) in list {
            let mark =
                if Some(id.as_str()) == selected || (*field == "ilce" && *id == config.place_id) {
                    " selected"
                } else {
                    ""
                };
            let _ = write!(
                options,
                r#"<option value="{}"{mark}>{}</option>"#,
                escape(id),
                escape(name)
            );
        }
        if *field == "ilce" {
            let _ = write!(
                chooser,
                r#"<form method="post" action="/prayer">{token}<label for="pi">{title}</label><select id="pi" name="place_id">{options}</select>{keep}<button type="submit">{take}</button></form>"#,
                token = hidden("csrf", csrf),
                title = tx(title),
                keep = (0..PRAYERS.len())
                    .filter(|i| config.ezan[*i])
                    .map(|i| hidden(&format!("ezan_{}", PRAYERS[i]), "1"))
                    .collect::<String>(),
                take = tx(Text::PrayerTake),
            );
        } else {
            let _ = write!(
                chooser,
                r#"<form method="get" action="/prayer">{carried}<label for="p{field}">{title}</label><select id="p{field}" name="{field}">{options}</select><button type="submit">{next}</button></form>"#,
                title = tx(title),
                next = tx(Text::PrayerNext),
            );
            if let Some(selected) = selected {
                let _ = write!(
                    carried,
                    r#"<input type="hidden" name="{field}" value="{}">"#,
                    escape(selected)
                );
            }
        }
    }
    let ezan_state = match ezan {
        Some(bytes) => format!(
            "{} ({:.1} MB)",
            tx(Text::PrayerEzanStored),
            bytes as f64 / 1_048_576.0
        ),
        None => tx(Text::PrayerEzanMissing),
    };
    let body = format!(
        r#"<p><a href="/">← {back}</a></p>
<h1>{title}</h1>
{notice}<p>{intro}</p>
<h2>{place_title}</h2>
<p><b>{place}</b></p>
{stored}{table}
<form method="post" action="/prayer">
{token}
<label for="pid">{id_label}</label>
<input id="pid" name="place_id" inputmode="numeric" maxlength="6" autocomplete="off" value="{place_id}">
<p class="hint">{id_hint}</p>
<h2>{ezan_title}</h2>
{switches}
<button type="submit">{save}</button>
</form>
<h2>{choose_title}</h2>
{chooser}
<h2>{file_title}</h2>
<p>{ezan_state}</p>
<form method="post" action="/prayer/ezan" enctype="multipart/form-data">
{token}
<input type="file" name="ezan" accept="audio/mpeg,.mp3" required>
<button type="submit">{upload}</button>
</form>
<form method="post" action="/prayer/test">
{token}
<button type="submit">{test}</button>
</form>"#,
        back = tx(Text::Back),
        title = tx(Text::PrayerTitle),
        notice = notice(lang, message),
        intro = tx(Text::PrayerIntro),
        place_title = tx(Text::PrayerPlace),
        token = hidden("csrf", csrf),
        id_label = tx(Text::PrayerId),
        place_id = escape(&config.place_id),
        id_hint = tx(Text::PrayerIdHint),
        ezan_title = tx(Text::PrayerEzanAt),
        save = tx(Text::Save),
        choose_title = tx(Text::PrayerChoose),
        file_title = tx(Text::PrayerFile),
        upload = tx(Text::PrayerUpload),
        test = tx(Text::PrayerTest),
    );
    page(lang, Text::PrayerTitle, &logout_form(lang, csrf), &body)
}

/// Viewing time per channel (hours:minutes) over three windows and in all.
pub fn stats(lang: Lang, csrf: &str, rows: &[crate::stats::Row]) -> String {
    let mut table = String::new();
    for row in rows {
        let _ = write!(
            table,
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            escape(&row.name),
            crate::stats::hours(row.seconds[0]),
            crate::stats::hours(row.seconds[1]),
            crate::stats::hours(row.seconds[2]),
            crate::stats::hours(row.seconds[3]),
        );
    }
    let content = if rows.is_empty() {
        format!(
            r#"<p class="empty">{}</p>"#,
            escape(t(lang, Text::StatsEmpty))
        )
    } else {
        format!(
            r#"<table class="stats"><tr><th>{channel}</th><th>{day}</th><th>{week}</th><th>{month}</th><th>{all}</th></tr>{table}</table>
<p class="hint">{unit}</p>
<p><a class="row" href="/stats/viewing.csv" download>{download}</a></p>"#,
            channel = escape(t(lang, Text::StatsChannel)),
            day = escape(t(lang, Text::Stats24h)),
            week = escape(t(lang, Text::Stats7d)),
            month = escape(t(lang, Text::Stats30d)),
            all = escape(t(lang, Text::StatsAll)),
            unit = escape(t(lang, Text::StatsUnit)),
            download = escape(t(lang, Text::StatsDownload)),
        )
    };
    let body = format!(
        r#"<p><a href="/">← {back}</a></p>
<h1>{title}</h1>
<p>{intro}</p>
{content}"#,
        back = escape(t(lang, Text::Back)),
        title = escape(t(lang, Text::StatsTitle)),
        intro = escape(t(lang, Text::StatsIntro)),
    );
    page(lang, Text::StatsTitle, &logout_form(lang, csrf), &body)
}

/// Film optimiser: how far it is, what it does now.
fn media_status(lang: Lang, csrf: &str, m: &crate::optimize::Status) -> String {
    let how = format!(
        "{} {}",
        if m.target == "hevc" { "H.265" } else { "H.264" },
        t(
            lang,
            if m.gpu {
                Text::MediaGpu
            } else {
                Text::MediaCpu
            }
        )
    );
    let mut lines = vec![format!(
        "<p>{}</p>",
        escape(&t(lang, Text::MediaHint).replace("{how}", &how))
    )];
    lines.push(format!(
        r#"<p class="msg ok" role="status">{} / {} {}</p>"#,
        m.ready,
        m.films,
        escape(t(lang, Text::MediaReady))
    ));
    if let Some((name, progress)) = &m.current {
        let note = if m.paused {
            t(lang, Text::MediaPaused)
        } else {
            ""
        };
        lines.push(format!(
            r#"<p>{} {} – {:.0} % {}</p><progress max="100" value="{:.0}"></progress>"#,
            escape(t(lang, Text::MediaNow)),
            escape(name),
            progress * 100.0,
            escape(note),
            progress * 100.0
        ));
    }
    if m.failed > 0 {
        lines.push(format!(
            r#"<p class="hint">{}</p>"#,
            escape(&t(lang, Text::MediaFailed).replace("{n}", &m.failed.to_string()))
        ));
    }
    if let Some(bytes) = m.saved_bytes {
        lines.push(format!(
            "<p>{} {} MiB</p>",
            escape(t(lang, Text::MediaSaved)),
            bytes / 1_048_576
        ));
        if m.pending {
            lines.push(format!(
                r#"<p role="status">{}</p>"#,
                escape(t(lang, Text::MediaPending))
            ));
        } else {
            lines.push(format!(
                r#"<form method="post" action="/channels/recompress">{}<label class="choice"><input type="checkbox" name="confirm" value="yes" required> {}</label><button type="submit">{}</button></form>"#,
                hidden("csrf", csrf),
                escape(t(lang, Text::MediaWarning)),
                escape(t(lang, Text::MediaCompress))
            ));
        }
    }
    format!(
        "<h2>{}</h2>\n{}",
        escape(t(lang, Text::MediaTitle)),
        lines.join("\n")
    )
}

pub fn new_channel(
    lang: Lang,
    csrf: &str,
    name: &str,
    number: &str,
    message: Option<Notice>,
) -> String {
    let body = format!(
        r#"<p><a href="/channels">← {back}</a></p>
<h1>{title}</h1>
{notice}
<form method="post" action="/channels/new">
{token}
<label for="name">{name_label}</label>
<input id="name" name="name" value="{name}" maxlength="60" required autofocus>
<label for="number">{number_label}</label>
<input id="number" name="number" value="{number}" inputmode="numeric" maxlength="4" required>
<p class="hint">{hint}</p>
<button type="submit">{create}</button>
</form>"#,
        back = escape(t(lang, Text::Back)),
        title = escape(t(lang, Text::NewChannel)),
        notice = notice(lang, message),
        token = hidden("csrf", csrf),
        name_label = escape(t(lang, Text::ChannelName)),
        name = escape(name),
        number_label = escape(t(lang, Text::ChannelNumber)),
        number = escape(number),
        hint = escape(t(lang, Text::NumberHint)),
        create = escape(t(lang, Text::Create)),
    );
    page(lang, Text::NewChannel, &logout_form(lang, csrf), &body)
}

fn gigabytes(bytes: u64) -> String {
    if bytes < 1_000_000_000 {
        format!("{} MB", bytes.div_ceil(1_000_000))
    } else {
        format!("{:.1} GB", bytes as f64 / 1e9)
    }
}

pub fn channel(
    lang: Lang,
    csrf: &str,
    channel: &crate::channels::Channel,
    films: &[crate::media::Film],
    space: Option<(u64, u64)>,
    message: Option<Notice>,
) -> String {
    let base = format!("/channels/{}", channel.number);
    let mover = |film: &str, to: &str, label: Text, arrow: &str, disabled: bool| {
        format!(
            r#"<form method="post" action="{base}/films/move">{}{}{}<button class="round" type="submit" aria-label="{l}" title="{l}"{}>{arrow}</button></form>"#,
            hidden("csrf", csrf),
            hidden("film", film),
            hidden("to", to),
            if disabled { " disabled" } else { "" },
            base = escape(&base),
            l = escape(t(lang, label)),
        )
    };
    let mut rows = String::new();
    for (i, film) in films.iter().enumerate() {
        let _ = write!(
            rows,
            r#"<div class="row film"><span class="num">{pos}</span><span class="title">{name}<span class="size">{mb} MB</span></span><span class="actions">{up}{down}{delete}</span></div>"#,
            pos = i + 1,
            name = escape(&film.name),
            mb = film.bytes.div_ceil(1024 * 1024),
            up = mover(&film.name, "up", Text::MoveUp, "↑", i == 0),
            down = mover(
                &film.name,
                "down",
                Text::MoveDown,
                "↓",
                i + 1 == films.len()
            ),
            delete = post_button(
                &format!("{base}/films/delete"),
                csrf,
                &[("film", &film.name)],
                t(lang, Text::Delete),
                "link"
            ),
        );
    }
    if rows.is_empty() {
        rows = format!(r#"<p class="empty">{}</p>"#, escape(t(lang, Text::NoFilms)));
    }
    let free = space
        .map(|(free, total)| {
            format!(
                r#"<p class="hint">{} <b>{}</b> {} {}</p>"#,
                escape(t(lang, Text::FreeSpace)),
                gigabytes(free),
                escape(t(lang, Text::Of)),
                gigabytes(total)
            )
        })
        .unwrap_or_default();
    let body = format!(
        r#"<p><a href="/channels">← {back}</a></p>
<h1><span class="num">{n:02}</span> {name}</h1>
{notice}
<h2>{films_title}</h2>
<div class="rows films">{rows}</div>
<h2>{upload_title}</h2>
<form id="upload" method="post" action="{base}/upload" enctype="multipart/form-data" data-done="{all_done}" data-waiting="{waiting}" data-ok="{one_done}" data-skipped="{skipped}" data-exists="{exists}" data-bad-name="{bad_name}" data-failed="{failed}" data-needs-install="{needs_install}">
{token}
<label class="drop"><span class="drop-title">{drop_title}</span><span class="drop-or">{drop_or}</span>
<input type="file" name="film" accept="video/*,.mkv,.ts,.m4v,.webm,.avi,.mov" multiple required></label>
<label class="link folder" hidden>{folder}<input type="file" webkitdirectory multiple></label>
<ol class="queue" hidden></ol>
<p class="hint">{upload_hint}</p>
{free}
<button type="submit">{upload}</button>
</form>
<h2>{send_title}</h2>
<p>{send_hint}</p>
<form id="send" method="post" action="/apply">{token}{send_back}<button type="submit">{send_title}</button></form>
<h2>{edit_title}</h2>
<form method="post" action="{base}/edit">{token}
<label for="name">{name_label}</label><input id="name" name="name" value="{name}" maxlength="92" required>
<label for="number">{number_label}</label><input id="number" name="number" value="{n}" inputmode="numeric" pattern="[0-9]{{1,4}}" required>
<button type="submit">{save}</button>
</form>
<h2>{delete_title}</h2>
<p>{delete_hint}</p>
{delete}
<script src="/channels.js" defer></script>"#,
        back = escape(t(lang, Text::ChannelsTitle)),
        n = channel.number,
        name = escape(&channel.name),
        notice = notice(lang, message),
        films_title = escape(t(lang, Text::FilmsInOrder)),
        upload_title = escape(t(lang, Text::UploadFilms)),
        base = escape(&base),
        token = hidden("csrf", csrf),
        all_done = escape(t(lang, Text::UploadAllDone)),
        waiting = escape(t(lang, Text::UploadWaiting)),
        one_done = escape(t(lang, Text::UploadDoneOne)),
        skipped = escape(t(lang, Text::UploadSkipped)),
        exists = escape(t(lang, Text::UploadExists)),
        bad_name = escape(t(lang, Text::UploadBadName)),
        failed = escape(t(lang, Text::UploadFailed)),
        needs_install = escape(t(lang, Text::UploadNeedsInstall)),
        drop_title = escape(t(lang, Text::DropTitle)),
        drop_or = escape(t(lang, Text::DropOr)),
        folder = escape(t(lang, Text::PickFolder)),
        upload_hint = escape(t(lang, Text::UploadHint)),
        upload = escape(t(lang, Text::Upload)),
        send_title = escape(t(lang, Text::SendToTv)),
        send_hint = escape(t(lang, Text::SendToTvHint)),
        send_back = hidden("back", &base),
        edit_title = escape(t(lang, Text::EditChannel)),
        name_label = escape(t(lang, Text::ChannelName)),
        number_label = escape(t(lang, Text::ChannelNumber)),
        save = escape(t(lang, Text::Save)),
        delete_title = escape(t(lang, Text::DeleteChannel)),
        delete_hint = escape(t(lang, Text::DeleteChannelHint)),
        delete = post_button(
            &format!("{base}/delete"),
            csrf,
            &[],
            t(lang, Text::DeleteChannel),
            "danger"
        ),
    );
    page(lang, Text::ChannelsTitle, &logout_form(lang, csrf), &body)
}

pub fn language(lang: Lang, csrf: &str, zone: &str, clock: &str) -> String {
    let mut options = String::new();
    for option in [Lang::De, Lang::Tr, Lang::En] {
        options.push_str(&format!(
            r#"<label class="choice"><input type="radio" name="language" value="{code}"{checked}> {name}</label>"#,
            code = option.code(),
            checked = if option == lang { " checked" } else { "" },
            name = option.native_name(),
        ));
    }
    let body = format!(
        r#"<p><a href="/">← {back}</a></p>
<h1>{title}</h1>
<p>{intro}</p>
<form method="post" action="/language">
{token}
{options}
<button type="submit">{save}</button>
</form>
<h2>{zone_title}</h2>
<p>{zone_intro}</p>
<p>{now} <strong>{clock}</strong></p>
<form method="post" action="/timezone">
{token}
<label for="zone">{zone_title}</label>
<select id="zone" name="zone">{zones}</select>
<button type="submit">{save}</button>
</form>"#,
        back = escape(t(lang, Text::Back)),
        title = escape(t(lang, Text::LanguageTitle)),
        intro = escape(t(lang, Text::LanguageIntro)),
        token = hidden("csrf", csrf),
        save = escape(t(lang, Text::Save)),
        zone_title = escape(t(lang, Text::TimezoneTitle)),
        zone_intro = escape(t(lang, Text::TimezoneIntro)),
        now = escape(t(lang, Text::TimezoneNow)),
        clock = escape(clock),
        zones = crate::timezone::CHOICES
            .iter()
            .fold(String::new(), |mut out, (value, city)| {
                let _ = write!(
                    out,
                    r#"<option value="{value}"{selected}>{city} ({value})</option>"#,
                    value = escape(value),
                    selected = if *value == zone { " selected" } else { "" },
                    city = escape(city),
                );
                out
            }),
    );
    page(lang, Text::LanguageTitle, &logout_form(lang, csrf), &body)
}

pub fn iptv(lang: Lang, csrf: &str, host: Option<&str>, message: Option<Notice>) -> String {
    let current = match host {
        Some(host) => format!(
            "<p>{} <strong>{}</strong></p>",
            escape(t(lang, Text::IptvCurrent)),
            escape(host)
        ),
        None => format!("<p>{}</p>", escape(t(lang, Text::IptvNone))),
    };
    let body = format!(
        r#"<p><a href="/">← {back}</a></p>
<h1>{title}</h1>
{current}{notice}<p>{intro}</p>
<form method="post" action="/iptv">
{token}
<label for="m3u">{m3u}</label>
<input id="m3u" name="m3u_url" type="url" inputmode="url" autocomplete="off" maxlength="2048" required>
<label for="epg">{epg}</label>
<input id="epg" name="epg_url" type="url" inputmode="url" autocomplete="off" maxlength="2048">
<button type="submit">{save}</button>
</form>"#,
        back = escape(t(lang, Text::Back)),
        title = escape(t(lang, Text::IptvTitle)),
        notice = notice(lang, message),
        intro = escape(t(lang, Text::IptvIntro)),
        token = hidden("csrf", csrf),
        m3u = escape(t(lang, Text::IptvM3u)),
        epg = escape(t(lang, Text::IptvEpg)),
        save = escape(t(lang, Text::Save)),
    );
    page(lang, Text::IptvTitle, &logout_form(lang, csrf), &body)
}

pub enum ApplyState {
    Pending,
    Done,
    Failed(String),
}

pub fn applying(lang: Lang, csrf: &str, state: ApplyState, back: &str) -> String {
    let (refresh, content) = match state {
        ApplyState::Pending => (
            r#"<meta http-equiv="refresh" content="3">"#,
            format!("<p>{}</p>", escape(t(lang, Text::ApplyingHint))),
        ),
        ApplyState::Done => (
            "",
            format!(
                r#"<p class="msg ok" role="status">{}</p>"#,
                escape(t(lang, Text::Applied))
            ),
        ),
        ApplyState::Failed(code) if code == "no-key" => (
            "",
            format!(
                r#"<p class="msg" role="alert">{}</p>"#,
                escape(t(lang, Text::CtlNoKey))
            ),
        ),
        ApplyState::Failed(code) => (
            "",
            format!(
                r#"<p class="msg" role="alert">{} {}</p>"#,
                escape(t(lang, Text::ApplyFailed)),
                escape(&code)
            ),
        ),
    };
    let body = format!(
        r#"{refresh}<h1>{title}</h1>{content}<p><a class="button" href="{back}">{back_label}</a></p>"#,
        title = escape(t(lang, Text::Applying)),
        back = escape(back),
        back_label = escape(t(lang, Text::Back)),
    );
    page(lang, Text::Applying, &logout_form(lang, csrf), &body)
}

/// `home` is the address this page was opened with in the home network.
pub fn ipv6(lang: Lang, csrf: &str, state: &crate::ipv6::State, message: Option<Notice>) -> String {
    use crate::ipv6::Router;
    let address = match state.address {
        Some(a) => format!(
            "<p>{} <strong>{}</strong></p>",
            escape(t(lang, Text::V6Address)),
            a
        ),
        None => format!(
            r#"<p class="msg" role="alert">{}</p>"#,
            escape(t(lang, Text::V6NoAddress))
        ),
    };
    let radio = |router: Router, label: &str| {
        format!(
            r#"<label class="choice"><input type="radio" name="router" value="{key}"{checked}> {label}</label>"#,
            key = router.key(),
            checked = if state.router == router {
                " checked"
            } else {
                ""
            },
            label = escape(label)
        )
    };
    let steps: &[Text] = match state.router {
        Router::Vodafone => &[Text::V6Vf1, Text::V6Vf2, Text::V6Vf3, Text::V6Vf4],
        Router::Fritzbox => &[Text::V6Fb1, Text::V6Fb2, Text::V6Fb3, Text::V6Fb4],
    };
    let mut guide = String::from("<ol>");
    for step in steps {
        let _ = write!(guide, "<li>{}</li>", escape(t(lang, *step)));
    }
    guide.push_str("</ol>");
    if state.router == Router::Vodafone {
        let _ = write!(
            guide,
            r#"<p class="msg">{}</p>"#,
            escape(t(lang, Text::V6VfWarn))
        );
    }
    let dyndns_status = match &state.dyndns_state {
        _ if !state.dyndns => String::new(),
        Some((kind, answer)) => {
            let text = match kind.as_str() {
                "ok" => Text::V6DynOk,
                "no-ipv6" => Text::V6DynNoIpv6,
                _ => Text::V6DynFailed,
            };
            format!(
                "<p>{} <strong>{}</strong>{}</p>",
                escape(t(lang, Text::V6DynStatus)),
                escape(t(lang, text)),
                if answer.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", escape(answer))
                }
            )
        }
        None => format!(
            "<p>{} {}</p>",
            escape(t(lang, Text::V6DynStatus)),
            escape(t(lang, Text::V6DynPending))
        ),
    };
    let dyndns_off = if state.dyndns {
        post_button(
            "/remote/ipv6/dyndns-off",
            csrf,
            &[],
            t(lang, Text::V6DynOff),
            "danger",
        )
    } else {
        String::new()
    };
    let body = format!(
        r#"<p><a href="/remote">← {back}</a></p>
<h1>{title}</h1>
{notice}<p>{intro}</p>
{address}
<form method="post" action="/remote/ipv6">{csrf}
<fieldset><legend>{router}</legend>{vodafone}{fritzbox}</fieldset>
<label for="name">{name_label}</label>
<input id="name" name="name" maxlength="253" autocomplete="off" inputmode="url" value="{name}">
<p class="hint">{name_hint}</p>
<button type="submit">{save}</button></form>
<h2>{guide_title}</h2>
{guide}
<h2>{dyn_title}</h2>
<p>{dyn_hint}</p>
<p><code>https://NAME.dedyn.io:TOKEN@update.dedyn.io/?myipv6=&lt;ipv6&gt;&amp;myipv4=preserve</code></p>
{dyndns_status}
<form method="post" action="/remote/ipv6/dyndns">{csrf}
<label for="url">{url_label}</label>
<input id="url" name="url" type="password" maxlength="512" autocomplete="off" required>
<button type="submit">{save}</button></form>
{dyndns_off}"#,
        back = escape(t(lang, Text::Back)),
        title = escape(t(lang, Text::V6Title)),
        notice = notice(lang, message),
        intro = escape(t(lang, Text::V6Intro)),
        csrf = hidden("csrf", csrf),
        router = escape(t(lang, Text::V6Router)),
        vodafone = radio(Router::Vodafone, "Vodafone Station"),
        fritzbox = radio(Router::Fritzbox, "FRITZ!Box"),
        name_label = escape(t(lang, Text::V6Name)),
        name = escape(state.name.as_deref().unwrap_or("")),
        name_hint = escape(t(lang, Text::V6NameHint)),
        save = escape(t(lang, Text::CtlSave)),
        guide_title = escape(t(lang, Text::V6GuideTitle)),
        dyn_title = escape(t(lang, Text::V6DynTitle)),
        dyn_hint = escape(t(lang, Text::V6DynHint)),
        url_label = escape(t(lang, Text::V6DynUrl)),
    );
    page(lang, Text::V6Title, &logout_form(lang, csrf), &body)
}

pub fn remote(
    lang: Lang,
    csrf: &str,
    home: Option<&str>,
    state: &crate::remote::State,
    tailscale: &crate::remote::Tailscale,
    message: Option<Notice>,
) -> String {
    let mut rows = String::new();
    for device in &state.devices {
        rows.push_str(&format!(
            r#"<div class="row film"><span>{name}</span><span class="size">{address}</span>{remove}</div>"#,
            name = escape(&device.name),
            address = escape(&device.address),
            remove = post_button(
                "/remote/remove",
                csrf,
                &[("address", &device.address)],
                t(lang, Text::WgRemove),
                "link"
            ),
        ));
    }
    if rows.is_empty() {
        rows = format!("<p>{}</p>", escape(t(lang, Text::WgNone)));
    }
    let home = home
        .map(|h| {
            format!(
                "<p>{} <strong>http://{}</strong></p>",
                escape(t(lang, Text::RemoteHome)),
                escape(h)
            )
        })
        .unwrap_or_default();
    let ts_button = |action: &str, text: Text, class: &str| {
        post_button(
            &format!("/remote/tailscale/{action}"),
            csrf,
            &[],
            t(lang, text),
            class,
        )
    };
    let ts_state = match (&tailscale.address, tailscale.signed_in) {
        (Some(address), true) => format!(
            "<p>{} <strong>http://{}:8080</strong></p>",
            escape(t(lang, Text::TsOn)),
            escape(address)
        ),
        _ if tailscale.waiting_for_login => format!("<p>{}</p>", escape(t(lang, Text::TsWaiting))),
        _ => format!("<p>{}</p>", escape(t(lang, Text::TsOff))),
    };
    let ts_actions = if tailscale.signed_in {
        ts_button("status", Text::TsCheck, "") + &ts_button("logout", Text::TsDisconnect, "danger")
    } else if tailscale.waiting_for_login {
        ts_button("status", Text::TsCheck, "") + &ts_button("login", Text::TsConnect, "")
    } else {
        ts_button("login", Text::TsConnect, "")
    };
    let body = format!(
        r#"<p><a href="/">← {back}</a></p>
<h1>{title}</h1>
{notice}<p>{intro}</p>
{home}
<h2>Tailscale</h2>
<p>{ts_intro}</p>
{ts_state}{ts_actions}
<h2>WireGuard</h2>
<p>{away} <strong>http://10.77.0.1:8080</strong></p>
<p><a class="row" href="/remote/ipv6">{ipv6_link}</a></p>
<h2>{devices}</h2>
<div class="rows">{rows}</div>
<h2>{add_title}</h2>
<form method="post" action="/remote/add">
{token}
<label for="name">{name}</label>
<input id="name" name="name" maxlength="32" autocomplete="off" required>
<label for="endpoint">{endpoint}</label>
<input id="endpoint" name="endpoint" maxlength="260" inputmode="url" autocomplete="off" value="{current}" required>
<p class="hint">{router}</p>
<button type="submit">{add}</button>
</form>"#,
        back = escape(t(lang, Text::Back)),
        title = escape(t(lang, Text::RemoteTitle)),
        notice = notice(lang, message),
        intro = escape(t(lang, Text::RemoteIntro)),
        ts_intro = escape(t(lang, Text::TsIntro)),
        ipv6_link = escape(t(lang, Text::V6Link)),
        away = escape(t(lang, Text::RemoteAway)),
        devices = escape(t(lang, Text::WgDevices)),
        add_title = escape(t(lang, Text::WgAddTitle)),
        token = hidden("csrf", csrf),
        name = escape(t(lang, Text::WgName)),
        endpoint = escape(t(lang, Text::WgEndpoint)),
        current = escape(state.endpoint.as_deref().unwrap_or("")),
        router = escape(t(lang, Text::WgRouterHint)),
        add = escape(t(lang, Text::WgAdd)),
    );
    page(lang, Text::RemoteTitle, &logout_form(lang, csrf), &body)
}

/// Sign-in link for Tailscale, as link and QR code for the phone.
pub fn tailscale_login(lang: Lang, csrf: &str, link: &str) -> String {
    let body = format!(
        r#"<h1>{title}</h1>
<p class="msg ok" role="status">{hint}</p>
<p><a class="button" href="{link}" target="_blank" rel="noopener noreferrer">{open}</a></p>
{qr}
<p><a href="/remote">← {back}</a></p>"#,
        title = escape(t(lang, Text::TsLoginTitle)),
        hint = escape(t(lang, Text::TsLoginHint)),
        link = escape(link),
        open = escape(t(lang, Text::TsOpen)),
        qr = crate::remote::qr_svg(link).unwrap_or_default(),
        back = escape(t(lang, Text::RemoteTitle)),
    );
    page(lang, Text::TsLoginTitle, &logout_form(lang, csrf), &body)
}

/// The new device's configuration, once, as QR code and as text.
pub fn wireguard_peer(lang: Lang, csrf: &str, id: &str, config: &str) -> String {
    let body = format!(
        r#"<h1>{title}</h1>
<p class="msg ok" role="status">{done}</p>
<p>{hint}</p>
{qr}
<pre class="config">{config}</pre>
{dismiss}"#,
        title = escape(t(lang, Text::WgPeerTitle)),
        done = escape(t(lang, Text::WgPeerReady)),
        hint = escape(t(lang, Text::WgPeerHint)),
        qr = crate::remote::qr_svg(config).unwrap_or_default(),
        config = escape(config),
        dismiss = post_button(
            &format!("/apply/{id}/forget"),
            csrf,
            &[],
            t(lang, Text::WgPeerDone),
            ""
        ),
    );
    page(lang, Text::WgPeerTitle, &logout_form(lang, csrf), &body)
}

fn hours_minutes(lang: Lang, seconds: u64) -> String {
    let minutes = seconds.div_ceil(60);
    format!(
        "{} {} {} {}",
        minutes / 60,
        t(lang, Text::DiagHours),
        minutes % 60,
        t(lang, Text::DiagMinutes)
    )
}

pub fn devmode_banner(lang: Lang, left: u64) -> String {
    format!(
        r#"<p class="devmode"><a href="/system#devmode">{} {}</a></p>
"#,
        escape(t(lang, Text::DevActive)),
        escape(&hours_minutes(lang, left))
    )
}

/// Developer mode on the system page: on with the password, or how to
/// sign in and off while it runs.
fn devmode_section(lang: Lang, csrf: &str, devmode: Option<(u64, String)>) -> String {
    let state = match devmode {
        Some((left, host)) => format!(
            r#"<p class="msg warn" role="status">{active} {left}</p>
<p>{ssh}</p>
<pre class="config">ssh -i dede-tv-dev.key root@{host}</pre>
{off}"#,
            active = escape(t(lang, Text::DevActive)),
            left = escape(&hours_minutes(lang, left)),
            ssh = escape(t(lang, Text::DevSsh)),
            host = escape(&host),
            off = post_button("/system/devmode/off", csrf, &[], t(lang, Text::DevOff), ""),
        ),
        None => format!(
            r#"<form method="post" action="/system/devmode/on">{token}
<label for="dev-password">{password}</label>
<input id="dev-password" name="password" type="password" autocomplete="current-password" required>
<button class="danger" type="submit">{on}</button>
</form>"#,
            token = hidden("csrf", csrf),
            password = escape(t(lang, Text::DevPassword)),
            on = escape(t(lang, Text::DevOn)),
        ),
    };
    format!(
        r#"<h2 id="devmode">{title}</h2>
<p>{hint}</p>
{state}"#,
        title = escape(t(lang, Text::DevTitle)),
        hint = escape(t(lang, Text::DevHint)),
    )
}

/// The new developer key, downloadable once.
pub fn devmode_key(lang: Lang, csrf: &str, id: &str) -> String {
    let body = format!(
        r#"<h1>{title}</h1>
<p class="msg ok" role="status">{done}</p>
<p>{hint}</p>
{download}
<p><a href="/system">← {back}</a></p>"#,
        title = escape(t(lang, Text::DevKeyTitle)),
        done = escape(t(lang, Text::DevOnDone)),
        hint = escape(t(lang, Text::DevKeyHint)),
        download = post_button(
            &format!("/system/devmode/key/{id}"),
            csrf,
            &[],
            t(lang, Text::DevKeyDownload),
            ""
        ),
        back = escape(t(lang, Text::Back)),
    );
    page(lang, Text::DevKeyTitle, &logout_form(lang, csrf), &body)
}

pub fn system(
    lang: Lang,
    csrf: &str,
    film_bytes: u64,
    measured: bool,
    devmode: Option<(u64, String)>,
    message: Option<Notice>,
) -> String {
    let download = if measured {
        format!(
            r#"<p><a class="row" href="/system/measure.txt">{}</a></p>"#,
            escape(t(lang, Text::MeasureDownload))
        )
    } else {
        String::new()
    };
    let body = format!(
        r#"<p><a href="/">← {back}</a></p>
<h1>{title}</h1>
{notice}<p>{intro}</p>
<h2>{diag_title}</h2>
<p>{diag_hint}</p>
{diag}
<h2>{measure_title}</h2>
<p>{measure_hint}</p>
{measure}{download}
<h2>{restart}</h2>
<p>{restart_hint}</p>
{restart_button}
<h2>{backup_title}</h2>
<p>{backup_hint}</p>
<form method="get" action="/system/backup">
<label class="choice"><input type="checkbox" name="films" value="1"> {with_films} ({film_size})</label>
<button type="submit">{backup_download}</button>
</form>
<h2>{restore_title}</h2>
<p>{restore_hint}</p>
<form method="post" action="/system/restore" enctype="multipart/form-data">{token}
<input type="file" name="backup" accept=".tar,application/x-tar" required>
<button type="submit">{restore_upload}</button>
</form>
<h2>{install}</h2>
<p><a class="row" href="/install">{install}</a></p>
<h2>{reboot}</h2>
<p>{reboot_hint}</p>
{reboot_button}
{devmode}"#,
        back = escape(t(lang, Text::Back)),
        title = escape(t(lang, Text::SystemTitle)),
        notice = notice(lang, message),
        intro = escape(t(lang, Text::SystemIntro)),
        diag_title = escape(t(lang, Text::DiagTitle)),
        diag_hint = escape(t(lang, Text::DiagHint)),
        diag = post_button("/system/diagnostics", csrf, &[], t(lang, Text::DiagRun), ""),
        measure_title = escape(t(lang, Text::MeasureTitle)),
        measure_hint = escape(t(lang, Text::MeasureHint)),
        measure = post_button(
            "/system/measure",
            csrf,
            &[],
            t(lang, Text::MeasureRun),
            "link wide"
        ),
        restart = escape(t(lang, Text::RestartTv)),
        restart_hint = escape(t(lang, Text::RestartTvHint)),
        restart_button = post_button(
            "/system/restart-tv",
            csrf,
            &[],
            t(lang, Text::RestartTv),
            ""
        ),
        reboot = escape(t(lang, Text::Reboot)),
        backup_title = escape(t(lang, Text::BackupTitle)),
        backup_hint = escape(t(lang, Text::BackupHint)),
        with_films = escape(t(lang, Text::BackupWithFilms)),
        film_size = gigabytes(film_bytes),
        backup_download = escape(t(lang, Text::BackupDownload)),
        restore_title = escape(t(lang, Text::RestoreTitle)),
        restore_hint = escape(t(lang, Text::RestoreHint)),
        token = hidden("csrf", csrf),
        restore_upload = escape(t(lang, Text::RestoreUpload)),
        install = escape(t(lang, Text::InstTitle)),
        reboot_hint = escape(t(lang, Text::RebootHint)),
        reboot_button = post_button("/system/reboot", csrf, &[], t(lang, Text::Reboot), "danger"),
        devmode = devmode_section(lang, csrf, devmode),
    );
    page(lang, Text::SystemTitle, &logout_form(lang, csrf), &body)
}

/// What a staged backup would change, with confirm and cancel.
pub fn restore_preview(
    lang: Lang,
    csrf: &str,
    token: &str,
    settings: &crate::backup::Settings,
    films: (usize, u64),
) -> String {
    let none = || format!("<em>{}</em>", escape(t(lang, Text::RestoreNone)));
    let language = settings
        .language
        .as_deref()
        .and_then(Lang::parse)
        .map_or_else(none, |l| escape(l.native_name()));
    let channels = if settings.channels.is_empty() {
        none()
    } else {
        settings
            .channels
            .iter()
            .map(|c| format!("{:02} {}", c.number, escape(&c.name)))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let iptv = settings.iptv.as_ref().map_or_else(none, |(m3u, _)| {
        let host = m3u
            .split("://")
            .nth(1)
            .unwrap_or("")
            .split(['/', '?', '#'])
            .next()
            .unwrap_or("");
        escape(host.rsplit('@').next().unwrap_or(""))
    });
    let (keys, volume) = settings.remote.as_ref().map_or_else(
        || (none(), none()),
        |r| (r.keys.len().to_string(), format!("{} / {}", r.start, r.max)),
    );
    let router = settings.ipv6.as_ref().map_or_else(none, |(router, name)| {
        let label = if router == "fritzbox" {
            "FRITZ!Box"
        } else {
            "Vodafone Station"
        };
        if name.is_empty() {
            label.to_string()
        } else {
            format!("{label} ({})", escape(name))
        }
    });
    let mut rows = String::new();
    for (label, value) in [
        (Text::RestoreLanguage, language),
        (Text::RestoreChannels, channels),
        (Text::Films, format!("{} ({})", films.0, gigabytes(films.1))),
        (Text::RestoreIptv, iptv),
        (Text::RestoreKeys, keys),
        (Text::RestoreVolume, volume),
        (Text::RestoreRouter, router),
    ] {
        let _ = write!(
            rows,
            r#"<div class="row film"><span>{}</span><span class="size">{value}</span></div>"#,
            escape(t(lang, label))
        );
    }
    let body = format!(
        r#"<p><a href="/system">← {back}</a></p>
<h1>{title}</h1>
<div class="rows">{rows}</div>
<p class="msg">{replaces}</p>
{apply}
<form method="post" action="/system/restore/{token}/cancel">{csrf}<button class="link wide" type="submit">{cancel}</button></form>"#,
        back = escape(t(lang, Text::SystemTitle)),
        title = escape(t(lang, Text::RestorePreview)),
        replaces = escape(t(lang, Text::RestoreReplaces)),
        apply = post_button(
            &format!("/system/restore/{token}"),
            csrf,
            &[],
            t(lang, Text::RestoreApply),
            ""
        ),
        csrf = hidden("csrf", csrf),
        cancel = escape(t(lang, Text::RestoreCancel)),
    );
    page(lang, Text::RestoreTitle, &logout_form(lang, csrf), &body)
}

/// The root helper's report; only known fields are shown.
pub fn diagnostics(lang: Lang, csrf: &str, report: &serde_json::Value) -> String {
    let mut rows = String::new();
    let mut row = |label: &str, value: String| {
        rows.push_str(&format!(
            r#"<div class="row film"><span>{}</span><span class="size">{}</span></div>"#,
            escape(label),
            escape(&value)
        ));
    };
    for (key, label) in [
        ("tv", t(lang, Text::UnitTv)),
        ("guard", t(lang, Text::UnitGuard)),
        ("console", t(lang, Text::UnitConsole)),
        ("tailscale", "Tailscale"),
        ("wireguard", "WireGuard"),
    ] {
        let state = match report["units"][key].as_str() {
            Some("active") => Text::StateActive,
            Some("inactive") => Text::StateInactive,
            Some("failed") => Text::StateFailed,
            _ => Text::StateOther,
        };
        row(label, t(lang, state).to_string());
    }
    if let Some(seconds) = report["uptime_s"].as_u64() {
        row(
            t(lang, Text::DiagUptime),
            format!(
                "{} {} {} {}",
                seconds / 3600,
                t(lang, Text::DiagHours),
                seconds % 3600 / 60,
                t(lang, Text::DiagMinutes)
            ),
        );
    }
    if let (Some(free), Some(total)) = (
        report["media_free_mb"].as_u64(),
        report["media_total_mb"].as_u64(),
    ) {
        row(
            t(lang, Text::DiagMedia),
            format!(
                "{:.1} GB {} {:.1} GB",
                free as f64 / 1024.0,
                t(lang, Text::DiagFreeOf),
                total as f64 / 1024.0
            ),
        );
    }
    if let Some(system) = report["system"].as_str() {
        row(t(lang, Text::DiagSystem), system.chars().take(80).collect());
    }
    if let Some(version) = report["boot"]["version"].as_str() {
        row(
            t(lang, Text::DiagVersion),
            version.chars().take(40).collect(),
        );
    }
    match report["boot"]["medium"].as_str() {
        Some("cd" | "image-file") => row(
            t(lang, Text::DiagStartedFrom),
            t(lang, Text::DiagFromCd).into(),
        ),
        Some("disk") => row(
            t(lang, Text::DiagStartedFrom),
            t(lang, Text::DiagFromDisk).into(),
        ),
        _ => {}
    }
    if let Some(kept) = report["boot"]["kept"].as_bool() {
        row(
            t(lang, Text::DiagKept),
            t(lang, if kept { Text::Yes } else { Text::No }).into(),
        );
    }
    let failed: Vec<&str> = report["failed"]
        .as_array()
        .map(|list| list.iter().filter_map(|u| u.as_str()).take(20).collect())
        .unwrap_or_default();
    row(
        t(lang, Text::DiagFailed),
        if failed.is_empty() {
            t(lang, Text::DiagNone).to_string()
        } else {
            failed.join(", ")
        },
    );
    let mut films = String::new();
    for film in report["films"].as_array().into_iter().flatten().take(100) {
        if let (Some(file), Some(seconds)) = (film["file"].as_str(), film["seconds"].as_f64()) {
            films.push_str(&format!(
                r#"<div class="row film"><span>{}</span><span class="size">{:.1} {}</span></div>"#,
                escape(file),
                seconds,
                escape(t(lang, Text::DiagSeconds))
            ));
        }
    }
    if !films.is_empty() {
        films = format!(
            r#"<h2>{}</h2><div class="rows">{films}</div>"#,
            escape(t(lang, Text::DiagFilms))
        );
    }
    let log: Vec<&str> = report["log"]
        .as_array()
        .map(|lines| lines.iter().filter_map(|l| l.as_str()).take(300).collect())
        .unwrap_or_default();
    let log = if log.is_empty() {
        String::new()
    } else {
        format!(
            r#"<h2>{}</h2><p>{}</p><pre class="config">{}</pre>"#,
            escape(t(lang, Text::DiagLog)),
            escape(t(lang, Text::DiagLogHint)),
            escape(&log.join("\n"))
        )
    };
    let body = format!(
        r#"<p><a href="/system">← {back}</a></p>
<h1>{title}</h1>
<p class="msg ok" role="status">{done}</p>
<div class="rows">{rows}</div>
{films}{log}"#,
        back = escape(t(lang, Text::SystemTitle)),
        title = escape(t(lang, Text::DiagTitle)),
        done = escape(t(lang, Text::DiagDone)),
    );
    page(lang, Text::DiagTitle, &logout_form(lang, csrf), &body)
}

/// `started`: a request was just queued, so the page reloads once anyway.
pub fn updates(lang: Lang, csrf: &str, state: &crate::update::State, started: bool) -> String {
    let line = |text: Text, value: &str| {
        format!(
            "<p>{} <strong>{}</strong></p>",
            escape(t(lang, text)),
            escape(value)
        )
    };
    let mut status = line(Text::UpdCurrent, state.current.as_deref().unwrap_or("?"));
    let mut actions = post_button("/updates/check", csrf, &[], t(lang, Text::UpdCheck), "");
    match state.state.as_str() {
        "checking" => {
            status.push_str(&format!(
                r#"<p role="status">{}</p>"#,
                escape(t(lang, Text::UpdChecking))
            ));
            actions.clear();
        }
        "downloading" => {
            status.push_str(&format!(
                r#"<p role="status">{} {} %</p>"#,
                escape(t(lang, Text::UpdDownloading)),
                state.progress.unwrap_or(0)
            ));
            actions.clear();
        }
        "restarting" => {
            status.push_str(&format!(
                r#"<p class="msg ok" role="status">{}</p>"#,
                escape(t(lang, Text::UpdRestarting))
            ));
            actions.clear();
        }
        "available" => {
            if let Some(version) = &state.available {
                status.push_str(&line(Text::UpdAvailable, version));
                actions = format!(
                    "<p>{}</p>{}{}",
                    escape(t(lang, Text::UpdInstallHint)),
                    post_button("/updates/install", csrf, &[], t(lang, Text::UpdInstall), ""),
                    actions
                );
            }
        }
        "current" => status.push_str(&format!(
            r#"<p class="msg ok" role="status">{}</p>"#,
            escape(t(lang, Text::UpdUpToDate))
        )),
        "failed" => {
            let reason = match state.message.as_deref() {
                Some("unreachable" | "bad-source" | "bad-release") => Text::UpdErrUnreachable,
                Some("bad-image" | "download-failed") => Text::UpdErrBadImage,
                Some("no-space") => Text::UpdErrNoSpace,
                Some("no-update-partition") => Text::UpdErrNoPartition,
                Some("update-did-not-start") => Text::UpdErrDidNotStart,
                Some("needs-uefi") => Text::UpdErrNeedsUefi,
                _ => Text::UpdErrOther,
            };
            status.push_str(&format!(
                r#"<p class="msg error" role="alert">{} {}</p>"#,
                escape(t(lang, Text::UpdFailed)),
                escape(t(lang, reason))
            ));
        }
        _ => {}
    }
    if let Some(checked) = &state.checked {
        status.push_str(&line(Text::UpdLastCheck, &checked.replace('T', " ")));
    }
    let refresh = if started || crate::update::busy(state) {
        r#"<meta http-equiv="refresh" content="4;url=/updates">"#
    } else {
        ""
    };
    let body = format!(
        r#"{refresh}<p><a href="/">← {back}</a></p>
<h1>{title}</h1>
<p>{intro}</p>
{status}
{actions}"#,
        back = escape(t(lang, Text::Back)),
        title = escape(t(lang, Text::UpdTitle)),
        intro = escape(t(lang, Text::UpdIntro)),
    );
    page(lang, Text::UpdTitle, &logout_form(lang, csrf), &body)
}

pub fn install(
    lang: Lang,
    csrf: &str,
    disks: &[crate::install::Disk],
    state: &crate::install::State,
    started: bool,
    message: Option<Notice>,
) -> String {
    let busy = matches!(state.state.as_str(), "copying" | "partitioning");
    let content = match state.state.as_str() {
        "copying" => format!(
            r#"<p role="status">{} {} %</p>"#,
            escape(t(lang, Text::InstCopying)),
            state.progress.unwrap_or(0)
        ),
        "partitioning" => format!(
            r#"<p role="status">{}</p>"#,
            escape(t(lang, Text::InstPartitioning))
        ),
        "done" => format!(
            r#"<p class="msg ok" role="status">{}</p>{}"#,
            escape(t(lang, Text::InstDone)),
            post_button("/system/reboot", csrf, &[], t(lang, Text::Reboot), "")
        ),
        _ => {
            let failed = if state.state == "failed" {
                let reason = match state.message.as_deref() {
                    Some("target-too-small") => Text::InstErrSmall,
                    Some("target-in-use") => Text::InstErrInUse,
                    Some("no-boot-image") => Text::InstErrSource,
                    _ => Text::UpdErrOther,
                };
                format!(
                    r#"<p class="msg error" role="alert">{} {}</p>"#,
                    escape(t(lang, Text::InstFailed)),
                    escape(t(lang, reason))
                )
            } else {
                String::new()
            };
            if disks.is_empty() {
                format!("{failed}<p>{}</p>", escape(t(lang, Text::InstNone)))
            } else {
                let mut options = String::new();
                for d in disks {
                    let _ = write!(
                        options,
                        r#"<label class="choice"><input type="radio" name="disk" value="{name}" required> {name} – {model} ({size:.0} GB)</label>"#,
                        name = escape(&d.name),
                        model = escape(&d.model),
                        size = d.bytes as f64 / 1e9
                    );
                }
                format!(
                    r#"{failed}<form method="post" action="/install">{token}
<p>{choose}</p><div>{options}</div>
<label class="choice"><input type="checkbox" name="confirm" value="1" required> {confirm}</label>
<button type="submit" class="danger">{start}</button></form>"#,
                    token = hidden("csrf", csrf),
                    choose = escape(t(lang, Text::InstChoose)),
                    confirm = escape(t(lang, Text::InstConfirm)),
                    start = escape(t(lang, Text::InstStart)),
                )
            }
        }
    };
    let refresh = if busy || started {
        r#"<meta http-equiv="refresh" content="4;url=/install">"#
    } else {
        ""
    };
    let body = format!(
        r#"{refresh}<p><a href="/system">← {back}</a></p>
<h1>{title}</h1>
{notice}<p>{intro}</p>
{content}"#,
        back = escape(t(lang, Text::SystemTitle)),
        title = escape(t(lang, Text::InstTitle)),
        notice = notice(lang, message),
        intro = escape(t(lang, Text::InstIntro)),
    );
    page(lang, Text::InstTitle, &logout_form(lang, csrf), &body)
}

fn action_label(lang: Lang, action: &str) -> String {
    if let Some(digit) = action.strip_prefix("digit-") {
        return format!("{} {digit}", t(lang, Text::CtlDigit));
    }
    let text = match action {
        "volume-up" => Text::CtlVolUp,
        "volume-down" => Text::CtlVolDown,
        "mute" => Text::CtlMute,
        "channel-up" => Text::CtlChUp,
        "channel-down" => Text::CtlChDown,
        "up" => Text::CtlUp,
        "down" => Text::CtlDown,
        "left" => Text::CtlLeft,
        "right" => Text::CtlRight,
        "ok" => Text::CtlOk,
        _ => Text::CtlBack,
    };
    t(lang, text).to_string()
}

/// Sound output choice: automatic, each HDMI/DisplayPort output, built-in.
fn audio_section(lang: Lang, csrf: &str, outputs: &[crate::audio::Output], chosen: &str) -> String {
    let option = |value: &str, label: String| {
        format!(
            r#"<label class="choice"><input type="radio" name="output" value="{}"{}> {}</label>"#,
            escape(value),
            if value == chosen { " checked" } else { "" },
            escape(&label)
        )
    };
    let mut options = option("auto", t(lang, Text::AudioAuto).to_string());
    for (number, output) in outputs.iter().enumerate() {
        let label = match &output.name {
            Some(name) if !name.is_empty() => {
                format!(
                    "{}: {} ({} {})",
                    t(lang, Text::AudioTv),
                    name,
                    t(lang, Text::AudioOutput),
                    number + 1
                )
            }
            Some(_) => format!(
                "{} ({} {})",
                t(lang, Text::AudioTv),
                t(lang, Text::AudioOutput),
                number + 1
            ),
            None => format!(
                "{} {} – {}",
                t(lang, Text::AudioOutput),
                number + 1,
                t(lang, Text::AudioNotConnected)
            ),
        };
        options.push_str(&option(&output.key, label));
    }
    options.push_str(&option(
        "internal",
        t(lang, Text::AudioInternal).to_string(),
    ));
    format!(
        r#"<h2>{title}</h2>
<p>{hint}</p>
<form method="post" action="/controls/audio">{token}
{options}
<button type="submit">{save}</button></form>
{test}"#,
        title = escape(t(lang, Text::AudioTitle)),
        hint = escape(t(lang, Text::AudioHint)),
        token = hidden("csrf", csrf),
        save = escape(t(lang, Text::CtlSave)),
        test = post_button(
            "/controls/audio/test",
            csrf,
            &[],
            t(lang, Text::AudioTest),
            "link wide"
        ),
    )
}

pub fn controls(
    lang: Lang,
    csrf: &str,
    state: &crate::controls::State,
    audio: (&[crate::audio::Output], &str),
    message: Option<Notice>,
) -> String {
    let mut rows = String::new();
    for action in crate::controls::ACTIONS {
        let assigned = state.keys.get(*action);
        let key = assigned
            .map(|code| escape(&crate::controls::key_name(*code)))
            .unwrap_or_else(|| format!("<em>{}</em>", escape(t(lang, Text::CtlNone))));
        let clear = if assigned.is_some() {
            post_button(
                "/controls/clear",
                csrf,
                &[("action", action)],
                t(lang, Text::CtlClear),
                "link",
            )
        } else {
            String::new()
        };
        let _ = write!(
            rows,
            "<tr><td>{}</td><td>{}</td><td>{}{}</td></tr>",
            escape(&action_label(lang, action)),
            key,
            post_button(
                "/controls/learn",
                csrf,
                &[("action", action)],
                t(lang, Text::CtlLearn),
                ""
            ),
            clear
        );
    }
    let remote = state
        .device
        .as_deref()
        .map(|d| format!("<p>{} {}</p>", escape(t(lang, Text::CtlRemote)), escape(d)))
        .unwrap_or_default();
    let body = format!(
        r#"<p><a href="/">← {back}</a></p>
<h1>{title}</h1>
{notice}<p>{intro}</p>
<h2>{volume}</h2>
<p>{volume_hint}</p>
<form method="post" action="/controls/volume">{csrf}
<label>{start_label}<input type="number" name="start" min="0" max="100" value="{start}" required></label>
<label>{max_label}<input type="number" name="max" min="10" max="100" value="{max}" required></label>
<button type="submit">{save}</button></form>
{audio}
<h2>{keys}</h2>
<p>{learn_hint}</p>
{remote}<table class="keys">{rows}</table>
{clear_all}"#,
        back = escape(t(lang, Text::Back)),
        title = escape(t(lang, Text::CtlTitle)),
        notice = notice(lang, message),
        intro = escape(t(lang, Text::CtlIntro)),
        volume = escape(t(lang, Text::CtlVolumeTitle)),
        volume_hint = escape(t(lang, Text::CtlVolumeHint)),
        csrf = hidden("csrf", csrf),
        start_label = escape(t(lang, Text::CtlStart)),
        start = state.start,
        max_label = escape(t(lang, Text::CtlMax)),
        max = state.max,
        save = escape(t(lang, Text::CtlSave)),
        audio = audio_section(lang, csrf, audio.0, audio.1),
        keys = escape(t(lang, Text::CtlKeysTitle)),
        learn_hint = escape(t(lang, Text::CtlLearnHint)),
        clear_all = if state.keys.is_empty() {
            String::new()
        } else {
            post_button(
                "/controls/clear-all",
                csrf,
                &[],
                t(lang, Text::CtlClearAll),
                "danger",
            )
        },
    );
    page(lang, Text::CtlTitle, &logout_form(lang, csrf), &body)
}

pub fn control_learned(lang: Lang, csrf: &str, key: &str, device: &str) -> String {
    let body = format!(
        r#"<h1>{title}</h1><p class="msg ok" role="status">{learned} {key}{device}</p><p><a class="button" href="/controls">{back}</a></p>"#,
        title = escape(t(lang, Text::CtlTitle)),
        learned = escape(t(lang, Text::CtlLearned)),
        key = escape(key),
        device = if device.is_empty() {
            String::new()
        } else {
            format!(" ({})", escape(device))
        },
        back = escape(t(lang, Text::Back)),
    );
    page(lang, Text::CtlTitle, &logout_form(lang, csrf), &body)
}

/// Remote in the browser with the live picture. Works without the script
/// too (every button posts the form); /tv.js adds the moving picture, the
/// keyboard and presses without reloading the page.
pub fn tv(lang: Lang, csrf: &str, message: Option<Notice>) -> String {
    let key = |action: &str, class: &str, content: &str| {
        let label = escape(&action_label(lang, action));
        format!(
            r#"<button type="submit" name="action" value="{action}" class="{class}" aria-label="{label}" title="{label}">{content}</button>"#
        )
    };
    let arrow = r#"<span class="arrow" aria-hidden="true"></span>"#;
    let digits: String = (1..=9)
        .chain([0])
        .map(|n| key(&format!("digit-{n}"), "digit", &n.to_string()))
        .collect();
    let rocker = |up: &str, down: &str, title: Text| {
        format!(
            r#"<div class="rocker" role="group" aria-label="{t}">{}<span aria-hidden="true">{t}</span>{}</div>"#,
            key(up, "", "+"),
            key(down, "", "−"),
            t = escape(t(lang, title)),
        )
    };
    let body = format!(
        r#"<p><a href="/">← {back}</a></p>
<h1>{title}</h1>
{notice}<p>{intro}</p>
<div class="tv">
<div class="view">
<div class="screen">
<img id="live" src="/tv/frame.jpg" width="640" height="360" alt="{picture}">
<button type="button" class="screen-note" id="live-paused" hidden>{paused}</button>
<p class="screen-note" id="live-offline" role="status" hidden>{offline}</p>
</div>
<p class="hint keys-hint">{keys}</p>
</div>
<form class="remote" id="remote" method="post" action="/tv/key">{csrf}
<div class="dpad">{up}{left}{ok}{right}{down}</div>
<div class="pair">{back_key}{mute}</div>
<div class="pair">{volume}{channel}</div>
<div class="digits">{digits}</div>
</form>
</div>
<script src="/tv.js" defer></script>"#,
        back = escape(t(lang, Text::Back)),
        title = escape(t(lang, Text::TvTitle)),
        notice = notice(lang, message),
        intro = escape(t(lang, Text::TvIntro)),
        picture = escape(t(lang, Text::TvPicture)),
        paused = escape(t(lang, Text::TvPaused)),
        offline = escape(t(lang, Text::TvOffline)),
        csrf = hidden("csrf", csrf),
        up = key("up", "up", arrow),
        left = key("left", "left", arrow),
        ok = key("ok", "ok", "OK"),
        right = key("right", "right", arrow),
        down = key("down", "down", arrow),
        back_key = key("back", "wide", &escape(t(lang, Text::CtlBack))),
        mute = key("mute", "wide", &escape(t(lang, Text::CtlMute))),
        volume = rocker("volume-up", "volume-down", Text::TvVolume),
        channel = rocker("channel-up", "channel-down", Text::TvChannel),
        keys = escape(t(lang, Text::TvKeys)),
    );
    page(lang, Text::TvTitle, &logout_form(lang, csrf), &body)
}

pub fn home(lang: Lang, csrf: &str, message: Option<Notice>) -> String {
    let logout = format!(
        r#"<form method="post" action="/logout">{}<button class="link" type="submit">{}</button></form>"#,
        hidden("csrf", csrf),
        escape(t(lang, Text::LogOut))
    );
    let body = format!(
        "<h1>{}</h1>\n{}<p>{}</p>\n<nav class=\"rows\"><a class=\"row\" href=\"/tv\">{}</a><a class=\"row\" href=\"/lineup\">{}</a><a class=\"row\" href=\"/stats\">{}</a><a class=\"row\" href=\"/prayer\">{}</a><a class=\"row\" href=\"/ads\">{}</a><a class=\"row\" href=\"/cameras\">{}</a><a class=\"row\" href=\"/channels\">{}</a><a class=\"row\" href=\"/iptv\">{}</a><a class=\"row\" href=\"/remote\">{}</a><a class=\"row\" href=\"/controls\">{}</a><a class=\"row\" href=\"/language\">{}</a><a class=\"row\" href=\"/updates\">{}</a><a class=\"row\" href=\"/system\">{}</a></nav>",
        escape(t(lang, Text::HomeTitle)),
        notice(lang, message),
        escape(t(lang, Text::HomeIntro)),
        escape(t(lang, Text::TvTitle)),
        escape(t(lang, Text::LineupTitle)),
        escape(t(lang, Text::StatsTitle)),
        escape(t(lang, Text::PrayerTitle)),
        escape(t(lang, Text::AdsTitle)),
        escape(t(lang, Text::CamTitle)),
        escape(t(lang, Text::ChannelsTitle)),
        escape(t(lang, Text::IptvTitle)),
        escape(t(lang, Text::RemoteTitle)),
        escape(t(lang, Text::CtlTitle)),
        escape(t(lang, Text::LanguageTitle)),
        escape(t(lang, Text::UpdTitle)),
        escape(t(lang, Text::SystemTitle))
    );
    page(lang, Text::HomeTitle, &logout, &body)
}

pub fn rejected(lang: Lang) -> String {
    let body = format!(
        r#"<p class="msg" role="alert">{}</p><p><a href="/">Dede TV</a></p>"#,
        escape(t(lang, Text::RequestRejected))
    );
    page(lang, Text::AppName, "", &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_markup_and_attributes() {
        assert_eq!(
            escape(r#"<a href="x" onclick='y'>&</a>"#),
            "&lt;a href=&quot;x&quot; onclick=&#39;y&#39;&gt;&amp;&lt;/a&gt;"
        );
    }

    #[test]
    fn pages_carry_tokens_and_language() {
        let html = setup(Lang::Tr, "tok\"en", Some(Notice::Error(Text::WrongCode)));
        assert!(html.contains(r#"<html lang="tr">"#));
        assert!(html.contains(r#"value="tok&quot;en""#));
        assert!(html.contains("Kod yanlış"));
        let home_page = home(Lang::En, "abc", None);
        assert!(home_page.contains(r#"name="csrf" value="abc""#));
        assert!(!home_page.contains("<script"));
    }
}
