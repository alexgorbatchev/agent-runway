use crate::world::{World, failure, now, ok};
use serde_json::Value;
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    path::Path,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

/// A service process that never outlives its test.
struct Service {
    child: Child,
    address: String,
}

impl Service {
    fn start(world: &World, extra: &[&str]) -> Self {
        Self::listen(world, "127.0.0.1:0", extra)
    }

    fn listen(world: &World, address: &str, extra: &[&str]) -> Self {
        let mut child = world
            .command(&["service", "run", "--listen", address])
            .args(extra)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut line = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        let address = line.trim().strip_prefix("Dashboard: http://").unwrap();
        Self {
            address: address.to_owned(),
            child,
        }
    }

    fn get(&self, path: &str, host: &str) -> (u16, String) {
        self.get_as(path, host, "")
    }

    /// `headers` are whole lines, each with its line ending.
    fn get_as(&self, path: &str, host: &str, headers: &str) -> (u16, String) {
        let mut stream = TcpStream::connect(&self.address).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: {host}\r\n{headers}Connection: close\r\n\r\n"
        )
        .unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        let status = response[9..12].parse().unwrap();
        (status, response)
    }

    fn json(&self, path: &str) -> (u16, Value) {
        let (status, response) = self.get(path, "localhost");
        let body = response.split_once("\r\n\r\n").unwrap().1;
        (status, serde_json::from_str(body).unwrap())
    }

    /// Wait for the first check of every provider.
    fn wait_for_figures(&self) {
        wait_until("the first check", || {
            let report = self.json("/api/v1/usage").1;
            report["providers"]
                .as_array()
                .unwrap()
                .iter()
                .all(|provider| provider["status"] != "pending")
        });
    }

    fn stop(mut self, signal: &str) -> String {
        let pid = self.child.id().to_string();
        assert!(
            Command::new("kill")
                .args([signal, &pid])
                .status()
                .unwrap()
                .success()
        );
        let mut log = String::new();
        self.child
            .stderr
            .take()
            .unwrap()
            .read_to_string(&mut log)
            .unwrap();
        assert!(self.child.wait().unwrap().success(), "{log}");
        log
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !done() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn keeps_serving_when_nothing_reads_its_address() {
    let world = World::new();
    let mut child = world
        .command(&["service", "run", "--listen", "127.0.0.1:0"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Closed before the service announces itself, as when its output goes to `head -n 0`.
    drop(child.stdout.take());
    let mut service = Service {
        child,
        address: String::new(),
    };
    let details = world.state().join("service.json");
    wait_until("the service address", || {
        let Ok(text) = fs::read(&details) else {
            return false;
        };
        let Ok(running) = serde_json::from_slice::<Value>(&text) else {
            return false;
        };
        let url = running["url"].as_str().unwrap();
        service.address = url.strip_prefix("http://").unwrap().to_owned();
        true
    });
    service.wait_for_figures();
    assert_eq!(service.json("/health").1["status"], "ok");
    service.stop("-TERM");
}

#[test]
fn serves_the_dashboard_and_the_endpoint() {
    let world = World::new();
    let service = Service::start(&world, &["--allow-host", "runway.example"]);
    service.wait_for_figures();

    let (status, report) = service.json("/api/v1/usage");
    assert_eq!(status, 200);
    assert_eq!(report["providers"].as_array().unwrap().len(), 3);
    let (_, codex) = service.json("/api/v1/usage/codex");
    assert_eq!(codex["providers"][0]["first_to_run_out"], "codex-weekly");
    let (_, history) = service.json("/api/v1/usage/codex/history?since=1h");
    assert_eq!(history["limits"][0]["readings"][0]["used_percent"], 60.0);
    assert_eq!(service.json("/api/v1/usage/codex/history").0, 200);
    let (status, error) = service.json("/api/v1/usage/codex/history?since=x");
    assert_eq!(
        (status, &error["error"]["code"]),
        (400, &"invalid_lookback".into())
    );
    let (status, error) = service.json("/api/v1/usage/pi");
    assert_eq!(
        (status, &error["error"]["code"]),
        (404, &"unknown_provider".into())
    );
    assert_eq!(service.json("/missing").0, 404);
    assert_eq!(service.json("/health").1["status"], "ok");

    let (status, page) = service.get("/", "runway.example");
    assert_eq!(status, 200);
    assert!(
        page.contains("content-security-policy: default-src 'none'"),
        "{page}"
    );
    for (path, kind) in [
        ("/assets/app.css", "text/css"),
        ("/assets/app.js", "text/javascript"),
        ("/assets/favicon.svg", "image/svg+xml"),
    ] {
        assert!(page.contains(&format!("\"{path}\"")), "{page}");
        let (status, asset) = service.get(path, "localhost");
        assert_eq!(status, 200);
        assert!(asset.contains(&format!("content-type: {kind}")), "{path}");
    }
    let (_, dashboard) = service.json("/dashboard.json");
    let codex = &dashboard["providers"][0];
    let headline = codex["headline"].as_str().unwrap();
    assert!(headline.starts_with("Runs out in 1d"), "{headline}");
    assert!(
        codex["before_reset"]
            .as_str()
            .unwrap()
            .ends_with(" before reset")
    );
    let pace = &codex["limits"][0]["pace"];
    assert_eq!(pace["label"], "31% ahead of pace");
    assert_eq!(pace["used_percent"], 60.0);
    let refill = pace["refill"].as_str().unwrap();
    assert!(refill.starts_with("+60% in "), "{refill}");
    let chart = &codex["limits"][0]["chart"];
    assert_eq!(chart["points"][0][1], 60.0);
    assert_eq!(chart["projection"][1], 100.0);
    assert_eq!(
        dashboard["providers"][2]["notice"],
        "Antigravity is not installed here."
    );
    assert_eq!(service.get("/", "attacker.example").0, 421);

    let status = ok(&world.run(&["service", "status"]));
    assert!(
        status.contains(&format!("http://{}/api/v1/usage", service.address)),
        "{status}"
    );
    assert!(ok(&world.agent(&["service", "status"])).starts_with("running:true installed:false"));
    let json = world.json(&["service", "status", "--json"]);
    assert_eq!(json["dashboard"], format!("http://{}", service.address));
    let second = failure(&world.run(&["service", "run", "--listen", "127.0.0.1:0"]));
    assert!(second.contains("already running"), "{second}");
    let install = failure(&world.run(&["service", "install"]));
    assert!(
        install.contains("already running in a terminal"),
        "{install}"
    );

    let log = service.stop("-TERM");
    assert_eq!(log.matches("agy: ").count(), 1, "{log}");
    assert!(ok(&world.run(&["service", "status"])).contains("not running"));
    assert_eq!(
        world.json(&["service", "status", "--json"])["running"],
        false
    );
}

#[test]
fn reports_failures_without_details_and_stops_on_interrupt() {
    let world = World::new();
    let service = Service::start(&world, &[]);
    service.wait_for_figures();
    let db = rusqlite::Connection::open(world.state().join("history.sqlite")).unwrap();
    db.execute("DROP TABLE providers", []).unwrap();
    let (status, error) = service.json("/api/v1/usage");
    assert_eq!((status, &error["error"]["code"]), (500, &"internal".into()));
    let log = service.stop("-INT");
    assert!(log.contains("request failed: no such table"), "{log}");
}

#[test]
fn a_sign_in_proxy_guards_other_addresses() {
    let world = World::new();
    fs::remove_file(world.bin().join("claude.json")).unwrap();
    let error = failure(&world.run(&["service", "run", "--listen", "0.0.0.0:0"]));
    assert!(error.contains("--trusted-user-header"), "{error}");
    let service = Service::listen(
        &world,
        "0.0.0.0:0",
        &[
            "--allow-host",
            "runway.example",
            "--trusted-user-header",
            "X-Forwarded-User",
            "--sign-in-url",
            "https://hub.example",
        ],
    );
    assert!(service.address.starts_with("127.0.0.1:"));
    let user = "X-Forwarded-User: sam\r\n";
    for path in ["/", "/assets/app.js", "/dashboard.json", "/api/v1/usage"] {
        for headers in ["", "X-Forwarded-User: \r\n"] {
            let (status, body) = service.get_as(path, "runway.example", headers);
            assert_eq!(status, 403, "{path}");
            assert!(body.contains("sign_in_required"), "{body}");
        }
        assert_eq!(service.get_as(path, "runway.example", user).0, 200);
        assert_eq!(service.get_as(path, "attacker.example", user).0, 421);
    }
    assert_eq!(service.json("/health").0, 200);

    let mut claude = Value::Null;
    wait_until("the first check", || {
        let response = service.get_as("/dashboard.json", "runway.example", user).1;
        let body = response.split_once("\r\n\r\n").unwrap().1;
        claude = serde_json::from_str::<Value>(body).unwrap()["providers"][1].take();
        claude["notice"] == "Signed out."
    });
    assert_eq!(claude["sign_in_url"], "https://hub.example");
    let codex = service.get_as("/api/v1/usage/codex", "runway.example", user);
    assert!(!codex.1.contains("sign_in_url"), "{}", codex.1);
}

#[test]
fn needs_a_free_address() {
    let world = World::new();
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = taken.local_addr().unwrap().to_string();
    let error = failure(&world.run(&["service", "run", "--listen", &address]));
    assert!(
        error.contains(&format!("could not listen on {address}")),
        "{error}"
    );
}

/// Stand-ins for launchctl and systemctl that start and stop the job for real.
const CONTROL: &str = r#"#!/bin/sh
home=$(dirname "$0")/../home
pid=$home/pid
echo "$@" >>"$home/control.log"
start() {
    "$RUNWAY" service run --state-dir "$home/.local/state/agent-runway" --listen 127.0.0.1:0 >/dev/null 2>&1 &
    echo $! >"$pid"
}
stop() {
    kill "$(cat "$pid")"
    rm "$pid"
}
case "$*" in
    print*) [ -f "$pid" ] ;;
    bootstrap*|*'enable --now'*) [ -f "$home/broken" ] || start ;;
    bootout*|*stop*) stop ;;
esac
"#;

fn control(world: &World) -> String {
    let name = if cfg!(target_os = "macos") {
        "launchctl"
    } else {
        "systemctl"
    };
    let script = world.home().join("control");
    fs::write(&script, CONTROL).unwrap();
    // A separate process writes the executable, so no other test's child holds it open.
    let target = world.bin().join(name);
    let status = Command::new("install")
        .args(["-m", "755"])
        .args([&script, &target])
        .status()
        .unwrap();
    assert!(status.success());
    name.to_owned()
}

fn with_control(world: &World, args: &[&str]) -> std::process::Output {
    world
        .command(args)
        .env("RUNWAY", env!("CARGO_BIN_EXE_agent-runway"))
        .stderr(Stdio::piped())
        .output()
        .unwrap()
}

/// Stops the job the stand-in started, also when a test fails.
struct Stopped<'a>(&'a World);

impl Drop for Stopped<'_> {
    fn drop(&mut self) {
        if let Ok(pid) = fs::read_to_string(self.0.home().join("pid")) {
            let _ = Command::new("kill").arg(pid.trim()).status();
        }
    }
}

fn definition(world: &World) -> std::path::PathBuf {
    let path = if cfg!(target_os = "macos") {
        "Library/LaunchAgents/com.alexgorbatchev.agent-runway.plist"
    } else {
        ".config/systemd/user/agent-runway.service"
    };
    world.home().join(path)
}

fn contains(path: &Path, text: &str) -> bool {
    fs::read_to_string(path).unwrap().contains(text)
}

#[test]
fn installs_replaces_and_removes_the_service() {
    let world = World::new();
    control(&world);
    let _stopped = Stopped(&world);
    let codex = format!("codex={}", world.bin().join("codex").display());
    let started = now();
    let text = ok(&with_control(
        &world,
        &[
            "service",
            "install",
            "--interval",
            "7",
            "--allow-host",
            "runway.example",
            "--trusted-user-header",
            "X-Forwarded-User",
            "--sign-in-url",
            "https://hub.example",
            "--provider-bin",
            &codex,
        ],
    ));
    assert!(text.contains("[OK] The service is running"), "{text}");
    assert!(text.contains("Starts at sign-in: yes"), "{text}");
    let definition = definition(&world);
    for expected in [
        "--interval",
        "7",
        "runway.example",
        "x-forwarded-user",
        "https://hub.example",
        &codex,
        &world.bin().display().to_string(),
    ] {
        assert!(contains(&definition, expected), "{expected}");
    }
    assert!(now() - started < 15);

    // Installing again replaces the running job.
    let first = fs::read_to_string(world.home().join("pid")).unwrap();
    ok(&with_control(&world, &["service", "install"]));
    assert_ne!(fs::read_to_string(world.home().join("pid")).unwrap(), first);
    assert!(!contains(&definition, "runway.example"));

    let text = ok(&with_control(&world, &["service", "uninstall"]));
    assert!(text.contains("stopped and removed"), "{text}");
    assert!(!definition.exists());
    assert!(world.state().join("history.sqlite").is_file());
    let text = ok(&with_control(&world, &["service", "uninstall"]));
    assert!(text.contains("not installed"), "{text}");
}

#[test]
fn says_when_an_installed_service_does_not_start() {
    let world = World::new();
    let name = control(&world);
    fs::write(world.home().join("broken"), "").unwrap();
    let error = failure(&with_control(&world, &["service", "install"]));
    assert!(
        error.contains("see ~/.local/state/agent-runway/service.log"),
        "{error}"
    );
    let status = ok(&with_control(&world, &["service", "status"]));
    assert!(status.contains("installed but not running"), "{status}");

    let failing = world.bin().join(&name);
    fs::remove_file(&failing).unwrap();
    std::os::unix::fs::symlink("/usr/bin/false", &failing).unwrap();
    let error = failure(&with_control(&world, &["service", "install"]));
    assert!(error.contains(&name), "{error}");
}
