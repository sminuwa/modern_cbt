use axum::{
    extract::State,
    http::StatusCode,
    response::Html,
    Json,
};
use centre_core::{ComponentHealth, PublicStatus, ReadyStatus, PHASE_LABEL, SERVICE_NAME};
use serde_json::{json, Value};

use crate::state::AppState;

pub async fn liveness() -> &'static str {
    "ok"
}

/// Friendly page when someone opens http://<lan-ip>:9080 in a browser.
pub async fn landing(State(state): State<AppState>) -> Html<String> {
    let beacon = state.discovery_beacon().await;
    let creds = state.sync_credentials().await;
    let fingerprint = html_escape(&beacon.identity_fingerprint);
    let venue = html_escape(&beacon.centre_name);
    let host = html_escape(&beacon.api_host);
    let port = beacon.api_port;
    let join = html_escape(&format!("http://{}:{}", beacon.api_host, beacon.api_port));
    let college = creds
        .college_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(html_escape);
    let college_code = creds
        .college_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(html_escape);
    let venue_code = creds
        .centre_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(html_escape);
    let linked = creds.is_configured();
    let title = college
        .as_deref()
        .unwrap_or(venue.as_str());
    let college_block = match (&college, &college_code) {
        (Some(name), Some(code)) => format!(
            r#"<p class="eyebrow">{code}</p><h1>{name}</h1>"#
        ),
        (Some(name), None) => format!(r#"<p class="eyebrow">Examination centre</p><h1>{name}</h1>"#),
        _ => format!(r#"<p class="eyebrow">Examination centre</p><h1>{venue}</h1>"#),
    };
    let venue_row = if college.is_some() {
        let code_html = venue_code
            .as_deref()
            .map(|c| format!(r#" <span class="chip">{c}</span>"#))
            .unwrap_or_default();
        format!(
            r#"<div class="fact">
          <span class="fact-label">Venue</span>
          <strong>{venue}{code_html}</strong>
        </div>"#
        )
    } else if let Some(code) = venue_code.as_deref() {
        format!(
            r#"<div class="fact">
          <span class="fact-label">Venue code</span>
          <strong class="mono">{code}</strong>
        </div>"#
        )
    } else {
        String::new()
    };
    let link_note = if linked {
        "This centre is linked to headquarters."
    } else {
        "This centre is reachable on the local network."
    };

    Html(format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>{title} — CBT Centre</title>
  <link rel="preconnect" href="https://fonts.googleapis.com" />
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin />
  <link href="https://fonts.googleapis.com/css2?family=IBM+Plex+Mono:wght@500;600&family=IBM+Plex+Sans:wght@400;500;600;700&display=swap" rel="stylesheet" />
  <style>
    :root {{
      --navy-950: #050f26;
      --navy-900: #0b1e4b;
      --azure-600: #0a6bff;
      --azure-500: #2f82ff;
      --azure-50: #f1f7ff;
      --canvas: #e8eef6;
      --panel: #ffffff;
      --line: #e2e9f2;
      --ink: #0b1e4b;
      --muted: #5b6b8c;
      --ok: #0f7b4a;
      --ok-soft: #e7f6ee;
      --font: "IBM Plex Sans", "Segoe UI", sans-serif;
      --mono: "IBM Plex Mono", ui-monospace, monospace;
    }}
    * {{ box-sizing: border-box; }}
    body {{
      margin: 0;
      min-height: 100vh;
      font-family: var(--font);
      color: var(--ink);
      background:
        radial-gradient(1000px 480px at 100% -10%, rgba(10, 107, 255, 0.12), transparent 55%),
        radial-gradient(800px 420px at -8% 110%, rgba(11, 30, 75, 0.08), transparent 50%),
        linear-gradient(165deg, #dfe8f5, var(--canvas) 42%, #edf2f8);
      display: grid;
      place-items: center;
      padding: 1.5rem;
    }}
    .shell {{
      width: min(34rem, 100%);
      background: var(--panel);
      border: 1px solid var(--line);
      border-radius: 18px;
      box-shadow: 0 1px 2px rgba(5, 15, 38, 0.04), 0 18px 40px rgba(5, 15, 38, 0.08);
      overflow: hidden;
    }}
    .hero {{
      padding: 1.35rem 1.45rem 1.2rem;
      background:
        linear-gradient(165deg, rgba(10, 107, 255, 0.18), transparent 48%),
        linear-gradient(180deg, var(--navy-900), var(--navy-950));
      color: #e8eefc;
    }}
    .brand {{
      display: flex;
      align-items: center;
      gap: 0.7rem;
      margin-bottom: 1.1rem;
    }}
    .mark {{
      width: 2.4rem;
      height: 2.4rem;
      border-radius: 0.7rem;
      display: grid;
      place-items: center;
      font-size: 0.68rem;
      font-weight: 700;
      letter-spacing: 0.04em;
      background: linear-gradient(145deg, var(--azure-500), var(--azure-600));
      box-shadow: 0 8px 18px rgba(10, 107, 255, 0.28);
    }}
    .brand strong {{
      display: block;
      font-size: 0.92rem;
      letter-spacing: -0.02em;
    }}
    .brand span {{
      display: block;
      margin-top: 0.1rem;
      font-size: 0.72rem;
      color: color-mix(in srgb, #e8eefc 62%, transparent);
    }}
    .status {{
      display: inline-flex;
      align-items: center;
      gap: 0.45rem;
      margin-bottom: 0.85rem;
      padding: 0.28rem 0.65rem;
      border-radius: 999px;
      background: rgba(15, 123, 74, 0.18);
      border: 1px solid rgba(53, 194, 122, 0.35);
      color: #9af0c0;
      font-size: 0.75rem;
      font-weight: 600;
    }}
    .status i {{
      width: 0.5rem;
      height: 0.5rem;
      border-radius: 999px;
      background: #35c27a;
      box-shadow: 0 0 0 0 rgba(53, 194, 122, 0.45);
      animation: pulse 1.8s ease-out infinite;
    }}
    @keyframes pulse {{
      0% {{ box-shadow: 0 0 0 0 rgba(53, 194, 122, 0.45); }}
      70% {{ box-shadow: 0 0 0 8px rgba(53, 194, 122, 0); }}
      100% {{ box-shadow: 0 0 0 0 rgba(53, 194, 122, 0); }}
    }}
    .eyebrow {{
      margin: 0 0 0.35rem;
      font-size: 0.72rem;
      font-weight: 600;
      letter-spacing: 0.06em;
      text-transform: uppercase;
      color: color-mix(in srgb, #e8eefc 58%, transparent);
    }}
    h1 {{
      margin: 0;
      font-size: clamp(1.35rem, 4vw, 1.75rem);
      letter-spacing: -0.03em;
      line-height: 1.2;
    }}
    .hero-note {{
      margin: 0.65rem 0 0;
      font-size: 0.88rem;
      color: color-mix(in srgb, #e8eefc 72%, transparent);
      line-height: 1.45;
    }}
    .body {{
      padding: 1.15rem 1.45rem 1.35rem;
    }}
    .facts {{
      display: grid;
      gap: 0.7rem;
      margin: 0 0 1rem;
    }}
    .fact {{
      padding: 0.85rem 0.95rem;
      border: 1px solid var(--line);
      border-radius: 12px;
      background: color-mix(in srgb, var(--azure-50) 70%, white);
    }}
    .fact-label {{
      display: block;
      margin-bottom: 0.28rem;
      font-size: 0.68rem;
      font-weight: 700;
      letter-spacing: 0.05em;
      text-transform: uppercase;
      color: #8a9bb8;
    }}
    .fact strong {{
      display: inline;
      font-size: 0.95rem;
      font-weight: 600;
      word-break: break-word;
    }}
    .mono, code {{
      font-family: var(--mono);
      font-size: 0.86rem;
    }}
    .chip {{
      display: inline-block;
      margin-left: 0.35rem;
      padding: 0.12rem 0.45rem;
      border-radius: 999px;
      background: #e5efff;
      color: var(--azure-600);
      font-family: var(--mono);
      font-size: 0.72rem;
      font-weight: 600;
      vertical-align: middle;
    }}
    .select-all {{
      user-select: all;
      -webkit-user-select: all;
    }}
    .safety {{
      border-color: color-mix(in srgb, #9a6700 25%, var(--line));
      background: #fff8e8;
    }}
    .safety .fact-label {{ color: #9a6700; }}
    .hint {{
      margin: 0 0 1rem;
      font-size: 0.84rem;
      color: var(--muted);
      line-height: 1.5;
    }}
    .links {{
      display: flex;
      flex-wrap: wrap;
      gap: 0.55rem;
      margin: 0;
      padding: 0;
      list-style: none;
    }}
    .links a {{
      display: inline-flex;
      align-items: center;
      padding: 0.45rem 0.75rem;
      border-radius: 8px;
      border: 1px solid var(--line);
      background: white;
      color: var(--azure-600);
      font-size: 0.82rem;
      font-weight: 600;
      text-decoration: none;
    }}
    .links a:hover {{ background: var(--azure-50); }}
    .foot {{
      margin: 1rem 0 0;
      font-size: 0.78rem;
      color: #8a9bb8;
      line-height: 1.45;
    }}
    @media (prefers-reduced-motion: reduce) {{
      .status i {{ animation: none; }}
    }}
  </style>
</head>
<body>
  <main class="shell">
    <header class="hero">
      <div class="brand">
        <div class="mark">CBT</div>
        <div>
          <strong>Centre Runtime</strong>
          <span>Exam centre server</span>
        </div>
      </div>
      <div class="status"><i aria-hidden="true"></i> Centre is online</div>
      {college_block}
      <p class="hero-note">{link_note} Student devices can join at the address below.</p>
    </header>
    <div class="body">
      <div class="facts">
        {venue_row}
        <div class="fact">
          <span class="fact-label">Join address</span>
          <strong class="mono select-all">{join}</strong>
        </div>
        <div class="fact">
          <span class="fact-label">Server</span>
          <strong class="mono select-all">{host}:{port}</strong>
        </div>
        <div class="fact safety">
          <span class="fact-label">Safety code</span>
          <strong class="mono select-all">{fingerprint}</strong>
        </div>
      </div>
      <p class="hint">Compare this safety code with Centre Manager before trusting this server on exam day.</p>
      <ul class="links">
        <li><a href="/v1/discovery">Discovery JSON</a></li>
        <li><a href="/v1/health">Health check</a></li>
        <li><a href="/v1/status">Status</a></li>
      </ul>
      <p class="foot">Candidate software discovers this centre automatically on the local network. This page only confirms the server is reachable.</p>
    </div>
  </main>
</body>
</html>"#
    ))
}

fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub async fn status(State(state): State<AppState>) -> Json<PublicStatus> {
    Json(PublicStatus {
        service: SERVICE_NAME.into(),
        status: "ok".into(),
        instance_id: state.instance_id,
        phase: PHASE_LABEL.into(),
        version: state.version.into(),
        uptime_secs: state.started_at.elapsed().as_secs(),
        bind: state.bind.clone(),
    })
}

pub async fn ready(State(state): State<AppState>) -> (StatusCode, Json<ReadyStatus>) {
    let database = check_database(&state.pool).await;
    let ready = database.ok;
    let code = if ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (code, Json(ReadyStatus { ready, database }))
}

pub async fn check_database(pool: &sqlx::PgPool) -> ComponentHealth {
    match sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(pool)
        .await
    {
        Ok(_) => ComponentHealth {
            ok: true,
            detail: "connected".into(),
        },
        Err(e) => ComponentHealth {
            ok: false,
            detail: format!("database unreachable: {e}"),
        },
    }
}

/// Kept for Phase 03 contract smoke.
#[allow(dead_code)]
pub async fn error_example() -> Json<Value> {
    Json(json!({
        "error": {
            "code": "answer_key_forbidden",
            "message": "Candidate APIs never expose examination answer keys"
        }
    }))
}
