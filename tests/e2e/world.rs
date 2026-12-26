//! An isolated home directory with stand-in provider CLIs.

use rusqlite::{Connection, params};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};
use tempfile::TempDir;

pub const HOUR: i64 = 3_600;
pub const DAY: i64 = 24 * HOUR;

pub fn now() -> i64 {
    let elapsed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    i64::try_from(elapsed.as_secs()).unwrap()
}

pub struct World {
    root: TempDir,
}

impl World {
    /// Codex runs out before its weekly reset, Claude lasts, Antigravity is not installed.
    pub fn new() -> Self {
        let world = Self {
            root: tempfile::tempdir().unwrap(),
        };
        fs::create_dir_all(world.home()).unwrap();
        fs::create_dir(world.bin()).unwrap();
        for name in ["codex", "claude"] {
            world.install(name);
        }
        world.codex(60.0, now() + 5 * DAY);
        world.write(
            "claude.json",
            &json!({
                "five_hour": {"utilization": 10.0, "resets_at": rfc3339(now() + HOUR)},
                "seven_day": {"utilization": 0.0, "resets_at": null},
            }),
        );
        world
    }

    pub fn install(&self, name: &str) {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        // `cp` rather than fs::copy: a file this process holds open for writing can be inherited
        // by another test's child, and running it then fails with "Text file busy".
        let copied = Command::new("cp")
            .arg(source.join(name))
            .arg(self.bin())
            .status()
            .unwrap();
        assert!(copied.success());
    }

    pub fn write(&self, name: &str, value: &Value) {
        fs::write(self.bin().join(name), value.to_string()).unwrap();
    }

    pub fn codex(&self, used: f64, resets_at: i64) {
        self.write(
            "codex.json",
            &json!({"rateLimits": {
                "limitId": "codex",
                "primary": {"usedPercent": used, "windowDurationMins": 10_080, "resetsAt": resets_at},
            }}),
        );
    }

    pub fn home(&self) -> PathBuf {
        self.root.path().join("home")
    }

    pub fn bin(&self) -> PathBuf {
        self.root.path().join("bin")
    }

    pub fn state(&self) -> PathBuf {
        self.home().join(".local/state/agent-runway")
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_agent-runway"));
        command
            .args(args)
            .env("HOME", self.home())
            .env("PATH", format!("{}:/usr/bin:/bin", self.bin().display()))
            .env("TZ", "UTC")
            .env("COLUMNS", "200")
            .env("AGENT", "0")
            .env_remove("AGENT_RUNWAY_STATE_DIR")
            .env_remove("XDG_STATE_HOME")
            .env_remove("XDG_CONFIG_HOME");
        command
    }

    pub fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    pub fn agent(&self, args: &[&str]) -> Output {
        self.command(args).env("AGENT", "1").output().unwrap()
    }

    pub fn json(&self, args: &[&str]) -> Value {
        serde_json::from_str(&ok(&self.run(args))).unwrap()
    }

    /// Replace the recorded history of the Codex weekly limit.
    pub fn history(&self, samples: &[(i64, f64, i64)]) {
        let db = Connection::open(self.state().join("history.sqlite")).unwrap();
        db.execute("DELETE FROM samples WHERE provider = 'codex'", [])
            .unwrap();
        for (at, used, reset) in samples {
            db.execute(
                "INSERT INTO samples VALUES ('codex', 'codex-weekly', ?1, ?2, ?3)",
                params![at, used, reset],
            )
            .unwrap();
        }
    }

    pub fn age_last_check(&self, provider: &str, seconds: i64) {
        let db = Connection::open(self.state().join("history.sqlite")).unwrap();
        let changed = db
            .execute(
                "UPDATE providers SET attempted_at = attempted_at - ?2, checked_at = checked_at - ?2
                 WHERE provider = ?1",
                params![provider, seconds],
            )
            .unwrap();
        assert_eq!(changed, 1);
    }
}

pub fn ok(output: &Output) -> String {
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout.clone()).unwrap()
}

pub fn failure(output: &Output) -> String {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    String::from_utf8(output.stderr.clone()).unwrap()
}

pub fn rfc3339(seconds: i64) -> String {
    chrono::DateTime::from_timestamp(seconds, 0)
        .unwrap()
        .to_rfc3339()
}
