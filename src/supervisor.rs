//! Keeps the service running after sign-in, through launchd on macOS and systemd on Linux.

use anyhow::{Context, Result, bail};
use std::{
    env, fs,
    io::ErrorKind,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const LABEL: &str = "com.alexgorbatchev.agent-runway";
const UNIT: &str = "agent-runway.service";
const STOP_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Launchd,
    Systemd,
}

pub struct Supervisor {
    kind: Kind,
    definition: PathBuf,
    uid: u32,
}

/// The command to keep running.
pub struct Job {
    pub program: PathBuf,
    pub args: Vec<String>,
    /// Search path for the provider CLIs. A background service does not get the shell's.
    pub path: String,
    pub log: PathBuf,
}

impl Supervisor {
    pub fn for_user(home: &Path) -> Result<Self> {
        let kind = if cfg!(target_os = "macos") {
            Kind::Launchd
        } else {
            Kind::Systemd
        };
        let uid = fs::metadata(home)
            .context("could not read the home directory")?
            .uid();
        let config = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .unwrap_or_else(|| home.join(".config"));
        Ok(Self::new(kind, home, &config, uid))
    }

    fn new(kind: Kind, home: &Path, config: &Path, uid: u32) -> Self {
        let definition = match kind {
            Kind::Launchd => home.join(format!("Library/LaunchAgents/{LABEL}.plist")),
            Kind::Systemd => config.join("systemd/user").join(UNIT),
        };
        Self {
            kind,
            definition,
            uid,
        }
    }

    pub fn definition(&self) -> &Path {
        &self.definition
    }

    pub fn installed(&self) -> bool {
        self.definition.is_file()
    }

    /// Write the definition and start the job, replacing a running one.
    pub fn install(&self, job: &Job) -> Result<()> {
        let text = match self.kind {
            Kind::Launchd => plist(job),
            Kind::Systemd => unit(job)?,
        };
        self.stop()?;
        let write = || {
            if let Some(directory) = self.definition.parent() {
                fs::create_dir_all(directory)?;
            }
            fs::write(&self.definition, text)?;
            fs::set_permissions(&self.definition, fs::Permissions::from_mode(0o600))
        };
        write().with_context(|| format!("could not write {}", self.definition.display()))?;
        match self.kind {
            Kind::Launchd => {
                let definition = self.definition.display().to_string();
                control("launchctl", &["enable", &self.target()])?;
                control("launchctl", &["bootstrap", &self.domain(), &definition])
            }
            Kind::Systemd => {
                control("systemctl", &["--user", "daemon-reload"])?;
                control("systemctl", &["--user", "enable", "--now", UNIT])
            }
        }
    }

    /// Stop the job and remove its definition. Returns whether there was one.
    pub fn uninstall(&self) -> Result<bool> {
        self.stop()?;
        if self.kind == Kind::Systemd && self.installed() {
            control("systemctl", &["--user", "disable", UNIT])?;
        }
        match fs::remove_file(&self.definition) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
            Err(error) => {
                return Err(error)
                    .with_context(|| format!("could not remove {}", self.definition.display()));
            }
        }
        if self.kind == Kind::Systemd {
            control("systemctl", &["--user", "daemon-reload"])?;
        }
        Ok(true)
    }

    fn stop(&self) -> Result<()> {
        match self.kind {
            Kind::Systemd if self.installed() => control("systemctl", &["--user", "stop", UNIT]),
            Kind::Systemd => Ok(()),
            Kind::Launchd => {
                if !self.loaded()? {
                    return Ok(());
                }
                control("launchctl", &["bootout", &self.target()])?;
                // launchd refuses to load a job again until the old one is gone.
                let deadline = Instant::now() + STOP_TIMEOUT;
                while self.loaded()? {
                    if Instant::now() > deadline {
                        bail!("the running service did not stop in time; try again");
                    }
                    thread::sleep(Duration::from_millis(50));
                }
                Ok(())
            }
        }
    }

    fn loaded(&self) -> Result<bool> {
        Ok(Command::new("launchctl")
            .args(["print", &self.target()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .context("could not run launchctl")?
            .success())
    }

    fn domain(&self) -> String {
        format!("gui/{}", self.uid)
    }

    fn target(&self) -> String {
        format!("gui/{}/{LABEL}", self.uid)
    }
}

fn control(program: &str, args: &[&str]) -> Result<()> {
    let output = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .with_context(|| format!("could not run {program}"))?;
    if output.status.success() {
        return Ok(());
    }
    let detail = String::from_utf8_lossy(&output.stderr);
    bail!("{program} {} failed: {}", args.join(" "), detail.trim());
}

fn plist(job: &Job) -> String {
    let string = |value: &str| format!("<string>{}</string>", escape_xml(value));
    let program = string(&job.program.display().to_string());
    let args: String = job.args.iter().map(|arg| string(arg)).collect();
    let log = string(&job.log.display().to_string());
    let path = string(&job.path);
    let label = string(LABEL);
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
<key>Label</key>{label}
<key>ProgramArguments</key><array>{program}{args}</array>
<key>EnvironmentVariables</key><dict><key>PATH</key>{path}</dict>
<key>RunAtLoad</key><true/>
<key>KeepAlive</key><true/>
<key>ThrottleInterval</key><integer>30</integer>
<key>ProcessType</key><string>Background</string>
<key>StandardErrorPath</key>{log}
</dict>
</plist>
"#
    )
}

fn escape_xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn unit(job: &Job) -> Result<String> {
    let mut command = quote(&job.program.display().to_string())?;
    for arg in &job.args {
        command.push(' ');
        command.push_str(&quote(arg)?);
    }
    let path = quote(&format!("PATH={}", job.path))?;
    Ok(format!(
        "[Unit]
Description=Track coding agent usage limits

[Service]
ExecStart={command}
Environment={path}
Restart=on-failure
RestartSec=30

[Install]
WantedBy=default.target
"
    ))
}

/// Quote a value for a systemd unit, where `%` and `$` would otherwise be expanded.
fn quote(value: &str) -> Result<String> {
    if value.contains(['\n', '\r']) {
        bail!("a service setting cannot contain a line break: {value:?}");
    }
    let value = value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('%', "%%")
        .replace('$', "$$");
    Ok(format!("\"{value}\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job() -> Job {
        Job {
            program: "/opt/a & b/agent-runway".into(),
            args: vec!["service".into(), "100%".into()],
            path: "/usr/bin:/opt/$x".into(),
            log: "/state/service.log".into(),
        }
    }

    #[test]
    fn definitions_escape_their_values() {
        let plist = plist(&job());
        assert!(plist.contains(
            "<array><string>/opt/a &amp; b/agent-runway</string><string>service</string>"
        ));
        assert!(plist.contains("<key>PATH</key><string>/usr/bin:/opt/$x</string>"));

        let unit = unit(&job()).unwrap();
        assert!(unit.contains(r#"ExecStart="/opt/a & b/agent-runway" "service" "100%%""#));
        assert!(unit.contains(r#"Environment="PATH=/usr/bin:/opt/$$x""#));
        assert!(quote("a\nb").is_err());
    }

    #[test]
    fn definitions_live_where_each_system_looks() {
        let home = Path::new("/home/dana");
        let config = Path::new("/home/dana/.config");
        assert_eq!(
            Supervisor::new(Kind::Launchd, home, config, 501).definition(),
            Path::new("/home/dana/Library/LaunchAgents/com.alexgorbatchev.agent-runway.plist")
        );
        assert_eq!(
            Supervisor::new(Kind::Systemd, home, config, 1000).definition(),
            Path::new("/home/dana/.config/systemd/user/agent-runway.service")
        );
    }

    #[test]
    fn control_failures_carry_the_reason() {
        let error = control("sh", &["-c", "echo no bus >&2; exit 1"]).unwrap_err();
        assert!(error.to_string().ends_with("failed: no bus"));
        assert!(control("agent-runway-no-such-program", &[]).is_err());
    }
}
