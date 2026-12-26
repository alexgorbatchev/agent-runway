//! The background service: checks limits on a schedule and serves the dashboard and JSON API.

use crate::{
    collect::{self, Collector, PROVIDERS, Provider},
    page,
    report::{self, Report},
    store::Store,
};
use agent_auth_cli::protocol::ProviderUsageState;
use anyhow::{Context, Result, bail};
use axum::{
    Json, Router,
    extract::{Path, Query, Request, State},
    http::{HeaderName, HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    fs::{self, File, TryLockError},
    net::{Ipv4Addr, SocketAddr},
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};
use tokio::{
    net::TcpListener,
    signal::unix::{SignalKind, signal},
};

const CONTENT_SECURITY_POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; \
    img-src 'self' data:; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";
const SHUTDOWN_GRACE: Duration = Duration::from_secs(3);

pub struct Settings {
    pub listen: SocketAddr,
    pub interval: Duration,
    /// Host names a reverse proxy may pass on, besides the loopback names.
    pub allowed_hosts: Vec<String>,
    /// The header in which an authenticating proxy names the person it let through.
    pub trusted_user_header: Option<HeaderName>,
    /// Where people sign the provider CLIs in, when that is not this computer's terminal.
    pub sign_in_url: Option<String>,
    pub state_dir: PathBuf,
}

/// What a running service writes down so that other commands can find it.
#[derive(Debug, Deserialize, Serialize)]
pub struct Running {
    pub pid: u32,
    pub url: String,
    pub interval_minutes: u64,
}

struct App {
    store: Mutex<Store>,
    allowed_hosts: Vec<String>,
    trusted_user_header: Option<HeaderName>,
    sign_in_url: Option<String>,
}

impl App {
    fn store(&self) -> MutexGuard<'_, Store> {
        self.store.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn report(&self, store: &Store, providers: &[Provider]) -> Result<Report> {
        let mut report = report::build(store, providers, Utc::now().timestamp())?;
        for provider in &mut report.providers {
            if provider.status == ProviderUsageState::Unauthenticated.as_str() {
                provider.sign_in_url.clone_from(&self.sign_in_url);
            }
        }
        Ok(report)
    }
}

/// Read what the running service wrote. The lock, not the file, tells whether it is running.
pub fn running(state_dir: &std::path::Path) -> Result<Option<Running>> {
    let Ok(lock) = File::open(state_dir.join("service.lock")) else {
        return Ok(None);
    };
    match lock.try_lock_shared() {
        Ok(()) => return Ok(None),
        Err(TryLockError::WouldBlock) => {}
        Err(TryLockError::Error(error)) => {
            return Err(error).context("could not check the service");
        }
    }
    let text = fs::read_to_string(state_dir.join("service.json"))
        .context("the service is still starting; try again in a moment")?;
    Ok(Some(serde_json::from_str(&text)?))
}

/// Run until interrupted. `ready` receives the dashboard address once it accepts connections.
pub async fn run(
    settings: Settings,
    collector: Collector,
    ready: impl FnOnce(&Running) -> Result<()>,
) -> Result<()> {
    let store = Store::open(&settings.state_dir)?;
    let lock = File::create(settings.state_dir.join("service.lock"))?;
    match lock.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => bail!("the service is already running"),
        Err(TryLockError::Error(error)) => return Err(error).context("could not lock the service"),
    }
    let details = settings.state_dir.join("service.json");
    let _ = fs::remove_file(&details);
    let listener = TcpListener::bind(settings.listen)
        .await
        .with_context(|| format!("could not listen on {}", settings.listen))?;
    let mut address = listener.local_addr()?;
    if address.ip().is_unspecified() {
        address.set_ip(Ipv4Addr::LOCALHOST.into());
    }
    let running = Running {
        pid: std::process::id(),
        url: format!("http://{address}"),
        interval_minutes: settings.interval.as_secs() / 60,
    };
    fs::write(&details, serde_json::to_vec(&running)?)?;

    let app = Arc::new(App {
        store: Mutex::new(store),
        allowed_hosts: settings.allowed_hosts,
        trusted_user_header: settings.trusted_user_header,
        sign_in_url: settings.sign_in_url,
    });
    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    let (stop, mut stopped) = tokio::sync::watch::channel(false);
    let server =
        axum::serve(listener, router(Arc::clone(&app))).with_graceful_shutdown(async move {
            let _ = stopped.changed().await;
        });
    let mut server = tokio::spawn(server.into_future());
    ready(&running)?;

    let result = tokio::select! {
        result = &mut server => result.context("the web server stopped")?.context("the web server failed"),
        result = poll(&app, &collector, settings.interval) => result,
        _ = terminate.recv() => Ok(()),
        _ = interrupt.recv() => Ok(()),
    };
    let _ = stop.send(true);
    if !server.is_finished()
        && tokio::time::timeout(SHUTDOWN_GRACE, &mut server)
            .await
            .is_err()
    {
        server.abort();
    }
    let _ = fs::remove_file(&details);
    result
}

async fn poll(app: &App, collector: &Collector, interval: Duration) -> Result<()> {
    let mut timer = tokio::time::interval(interval);
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut problems = [const { None }; PROVIDERS.len()];
    loop {
        timer.tick().await;
        let results = collector.check(&PROVIDERS).await?;
        collect::record(&mut app.store(), &results)?;
        for (provider, result) in results {
            let index = PROVIDERS.iter().position(|known| *known == provider);
            let Some(last) = index.and_then(|index| problems.get_mut(index)) else {
                continue;
            };
            // Say it once: a signed-out provider would otherwise fill the log.
            let problem = result.err().map(|error| error.message);
            if problem != *last {
                let text = problem.as_deref().unwrap_or("working again");
                eprintln!("{} {}: {text}", Utc::now().format("%FT%TZ"), provider.id);
                *last = problem;
            }
        }
    }
}

fn router(app: Arc<App>) -> Router {
    Router::new()
        .route("/", get(|| async { Html(page::HTML) }))
        .route(
            "/assets/app.css",
            get(|| async { asset("text/css", page::CSS) }),
        )
        .route(
            "/assets/app.js",
            get(|| async { asset("text/javascript", page::JS) }),
        )
        .route(
            "/assets/favicon.svg",
            get(|| async { asset("image/svg+xml", page::FAVICON) }),
        )
        .route("/dashboard.json", get(dashboard))
        .route("/health", get(|| async { Json(json!({"status": "ok"})) }))
        .route("/api/v1/usage", get(usage))
        .route("/api/v1/usage/{provider}", get(provider_usage))
        .route("/api/v1/usage/{provider}/history", get(history))
        .fallback(|| async { failure(StatusCode::NOT_FOUND, "not_found", "No such page.") })
        .layer(middleware::from_fn_with_state(Arc::clone(&app), guard))
        .with_state(app)
}

/// Refuse foreign host names, so a website cannot point its own name at this address and read
/// the answers. Behind an authenticating proxy, also refuse requests that did not pass it. Then
/// add the response headers every page needs.
async fn guard(State(app): State<Arc<App>>, request: Request, next: Next) -> Response {
    let host = request
        .headers()
        .get(header::HOST)
        .and_then(|value| value.to_str().ok());
    // A proxy adds the header to every request it admits. Health checks do not go through it.
    let identified = app.trusted_user_header.as_ref().is_none_or(|name| {
        let user = request.headers().get(name);
        request.uri().path() == "/health" || user.is_some_and(|user| !user.is_empty())
    });
    let mut response = if !host.is_some_and(|host| host_allowed(host, &app.allowed_hosts)) {
        failure(
            StatusCode::MISDIRECTED_REQUEST,
            "host_not_allowed",
            "This host name is not allowed. Start the service with --allow-host to add it.",
        )
    } else if !identified {
        failure(
            StatusCode::FORBIDDEN,
            "sign_in_required",
            "This request did not come through the sign-in proxy.",
        )
    } else {
        next.run(request).await
    };
    let headers = response.headers_mut();
    for (name, value) in [
        (header::CONTENT_SECURITY_POLICY, CONTENT_SECURITY_POLICY),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::CACHE_CONTROL, "no-store"),
    ] {
        headers.insert(name, HeaderValue::from_static(value));
    }
    response
}

fn host_allowed(host: &str, allowed: &[String]) -> bool {
    let name = match host.rsplit_once(':') {
        Some((name, port)) if port.bytes().all(|b| b.is_ascii_digit()) => name,
        _ => host,
    };
    ["localhost", "127.0.0.1", "[::1]"].contains(&name)
        || allowed.iter().any(|host| host.eq_ignore_ascii_case(name))
}

/// The page's own data. Scripts should use `/api/v1/usage`, whose shape is stable.
async fn dashboard(State(app): State<Arc<App>>) -> Result<Response, Failure> {
    let store = app.store();
    let report = app.report(&store, &PROVIDERS)?;
    Ok(Json(page::build(&store, &report)?).into_response())
}

async fn usage(State(app): State<Arc<App>>) -> Result<Response, Failure> {
    let report = app.report(&app.store(), &PROVIDERS)?;
    Ok(Json(report).into_response())
}

async fn provider_usage(
    State(app): State<Arc<App>>,
    Path(name): Path<String>,
) -> Result<Response, Failure> {
    let provider = find(&name)?;
    let report = app.report(&app.store(), &[provider])?;
    Ok(Json(report).into_response())
}

#[derive(Deserialize)]
struct HistoryQuery {
    since: Option<String>,
}

async fn history(
    State(app): State<Arc<App>>,
    Path(name): Path<String>,
    Query(query): Query<HistoryQuery>,
) -> Result<Response, Failure> {
    let provider = find(&name)?;
    let lookback = report::parse_lookback(query.since.as_deref().unwrap_or("24h"))
        .map_err(|error| Failure(StatusCode::BAD_REQUEST, "invalid_lookback", error))?;
    let since = Utc::now().timestamp() - lookback;
    Ok(Json(report::history(&app.store(), provider, since)?).into_response())
}

fn find(name: &str) -> Result<Provider, Failure> {
    collect::provider(name).ok_or_else(|| {
        Failure(
            StatusCode::NOT_FOUND,
            "unknown_provider",
            "Unknown provider. Use codex, claude or antigravity.".into(),
        )
    })
}

fn asset(kind: &'static str, body: &'static str) -> impl IntoResponse {
    ([(header::CONTENT_TYPE, kind)], body)
}

struct Failure(StatusCode, &'static str, String);

impl From<anyhow::Error> for Failure {
    fn from(error: anyhow::Error) -> Self {
        eprintln!("{} request failed: {error:#}", Utc::now().format("%FT%TZ"));
        Self(
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal",
            "Could not read the usage history. The service log has the details.".into(),
        )
    }
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        failure(self.0, self.1, &self.2)
    }
}

fn failure(status: StatusCode, code: &str, message: &str) -> Response {
    let body = json!({
        "schema_version": report::SCHEMA_VERSION,
        "error": {"code": code, "message": message},
    });
    (status, Json(body)).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_loopback_and_listed_hosts_are_served() {
        let allowed = ["Runway.localhost".to_owned()];
        for host in [
            "localhost:7869",
            "127.0.0.1",
            "[::1]:7869",
            "[::1]",
            "runway.localhost",
        ] {
            assert!(host_allowed(host, &allowed), "{host}");
        }
        for host in [
            "example.com",
            "example.com:7869",
            "localhost.example.com",
            "",
        ] {
            assert!(!host_allowed(host, &allowed), "{host}");
        }
    }
}
