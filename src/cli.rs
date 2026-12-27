use crate::{
    collect::{self, Collector, PROVIDERS, Provider},
    render, report,
    server::{self, Settings},
    store::Store,
    supervisor::{Job, Supervisor},
};
use anyhow::{Context, Result, bail};
use axum::http::{HeaderName, Uri};
use chrono::Utc;
use clap::{Arg, ArgAction, ArgMatches, Command, error::ErrorKind, value_parser};
use cli_command_kit::{
    HelpOptions, Mode, SkillSource, Spec, TechInfo, display_path, setup, write_completion,
    write_skill,
};
use serde_json::json;
use std::{
    env,
    ffi::OsString,
    io::{self, Write},
    net::SocketAddr,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const NAME: &str = "agent-runway";
const NOOP_OPENER: &str = "__noop-opener";
const DEFAULT_LISTEN: &str = "127.0.0.1:7869";
/// Readings older than this are taken again by `usage show`. It is one minute more than the
/// service's default interval, so a running service answers without another check.
const FRESH_SECS: i64 = 6 * 60;
const START_TIMEOUT: Duration = Duration::from_secs(8);

pub fn command() -> Command {
    Command::new(NAME)
        .version(env!("CARGO_PKG_VERSION"))
        .about("Forecast when Codex, Claude and Antigravity usage limits run out")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .arg(
            Arg::new("state-dir")
                .long("state-dir")
                .value_name("dir")
                .global(true)
                .env("AGENT_RUNWAY_STATE_DIR")
                .value_parser(value_parser!(PathBuf))
                .help("Directory for the usage history (default: ~/.local/state/agent-runway)"),
        )
        .subcommand(
            Command::new("usage")
                .about("Usage limits, burn rates and run-out times")
                .subcommand_required(true)
                .arg_required_else_help(true)
                .subcommand(
                    Command::new("show")
                        .about("Show how much of each limit is used and when it runs out")
                        .arg(
                            Arg::new("provider")
                                .value_name("provider")
                                .num_args(0..)
                                .value_parser(parse_provider)
                                .help("Only show codex, claude or antigravity (agy)"),
                        )
                        .arg(flag(
                            "refresh",
                            "Check the providers now, even if recent figures exist",
                        ))
                        .arg(binaries())
                        .arg(flag("json", "Print the report as JSON")),
                )
                .subcommand(
                    Command::new("history")
                        .about("List recorded readings of a provider's limits")
                        .arg(
                            Arg::new("provider")
                                .value_name("provider")
                                .required(true)
                                .value_parser(parse_provider)
                                .help("codex, claude or antigravity (agy)"),
                        )
                        .arg(
                            Arg::new("since")
                                .long("since")
                                .value_name("lookback")
                                .default_value("24h")
                                .value_parser(report::parse_lookback)
                                .help("How far back to go in minutes, hours or days, up to 90d"),
                        )
                        .arg(flag("json", "Print the readings as JSON")),
                ),
        )
        .subcommand(
            Command::new("service")
                .about("Background tracking, dashboard and JSON endpoint")
                .subcommand_required(true)
                .arg_required_else_help(true)
                .subcommand(service_options(
                    Command::new("run")
                        .about("Track usage and serve the dashboard until interrupted"),
                ))
                .subcommand(service_options(
                    Command::new("install").about("Start the service now and at every sign-in"),
                ))
                .subcommand(
                    Command::new("uninstall").about("Stop the service and keep its history"),
                )
                .subcommand(
                    Command::new("status")
                        .about("Show whether the service runs, its dashboard and its endpoint")
                        .arg(flag("json", "Print the status as JSON")),
                ),
        )
        .subcommand(
            // The provider sandbox calls this instead of opening a browser.
            Command::new(NOOP_OPENER).hide(true).arg(
                Arg::new("args")
                    .num_args(0..)
                    .trailing_var_arg(true)
                    .allow_hyphen_values(true)
                    .value_parser(value_parser!(OsString)),
            ),
        )
}

fn flag(name: &'static str, help: &'static str) -> Arg {
    Arg::new(name)
        .long(name)
        .action(ArgAction::SetTrue)
        .help(help)
}

fn binaries() -> Arg {
    Arg::new("provider-bin")
        .long("provider-bin")
        .value_name("name=path")
        .action(ArgAction::Append)
        .help("Use this executable for a provider instead of the one on PATH (repeatable)")
}

fn service_options(command: Command) -> Command {
    command
        .arg(
            Arg::new("listen")
                .long("listen")
                .value_name("addr:port")
                .default_value(DEFAULT_LISTEN)
                .value_parser(value_parser!(SocketAddr))
                .help("Address for the dashboard and endpoint; anything but loopback needs --trusted-user-header"),
        )
        .arg(
            Arg::new("interval")
                .long("interval")
                .value_name("minutes")
                .default_value("5")
                .value_parser(value_parser!(u64).range(1..=1_440))
                .help("Minutes between checks"),
        )
        .arg(
            Arg::new("allow-host")
                .long("allow-host")
                .value_name("host")
                .action(ArgAction::Append)
                .help("Also answer requests for this host name, for a reverse proxy (repeatable)"),
        )
        .arg(
            Arg::new("trusted-user-header")
                .long("trusted-user-header")
                .value_name("header")
                .value_parser(value_parser!(HeaderName))
                .help("Refuse requests without this header, which a sign-in proxy sets for the people it admits"),
        )
        .arg(
            Arg::new("sign-in-url")
                .long("sign-in-url")
                .value_name("url")
                .value_parser(parse_web_address)
                .help("Page where the provider CLIs are signed in, such as an agent-auth hub, for the dashboard to link to"),
        )
        .arg(binaries())
}

fn parse_provider(name: &str) -> Result<Provider, String> {
    collect::provider(name).ok_or_else(|| "use codex, claude or antigravity".into())
}

fn parse_web_address(text: &str) -> Result<String, String> {
    let address: Uri = text.parse().map_err(|_| "not a web address")?;
    match address.scheme_str() {
        Some("http" | "https") => Ok(text.to_owned()),
        _ => Err("use an http or https address".into()),
    }
}

pub fn help_options() -> Result<HelpOptions> {
    let env = [
        ("AGENT", "1, true or yes switches to compact agent output"),
        (
            "XDG_STATE_HOME",
            "Base directory of the usage history, defaulting to ~/.local/state",
        ),
    ]
    .map(|(name, description)| Spec {
        name: name.into(),
        description: description.into(),
    });
    let info = TechInfo {
        env: env.into(),
        ..Default::default()
    };
    Ok(HelpOptions {
        catalog: [(NAME.into(), info)].into(),
        skill: Some(SkillSource::new("alexgorbatchev/agent-runway", "main")?),
        ..Default::default()
    })
}

/// Run the command line. Returns the exit code for outcomes that are not errors.
pub async fn run(
    argv: impl IntoIterator<Item = OsString>,
    mode: Mode,
    mut out: &mut dyn Write,
) -> Result<u8> {
    let options = help_options()?;
    let mut root = setup(command(), mode, &options)?;
    let matches = match root.try_get_matches_from_mut(argv) {
        Ok(matches) => matches,
        Err(error) => {
            if error.use_stderr() {
                eprint!("{error}");
                return Ok(2);
            }
            write!(out, "{error}")?;
            // Help shown because a command is missing is still a usage error.
            let missing = error.kind() == ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand;
            return Ok(if missing { 2 } else { 0 });
        }
    };
    if write_completion(&root, &matches, &mut out)?
        || write_skill(&root, &matches, &options, &mut out)?
    {
        return Ok(0);
    }
    if let Some((NOOP_OPENER, args)) = matches.subcommand() {
        let args: Vec<_> = args
            .get_many("args")
            .into_iter()
            .flatten()
            .cloned()
            .collect();
        agent_auth_cli::sandbox::run_noop_opener(&args);
        return Ok(0);
    }
    let state_dir = state_dir(&matches)?;
    let Some((group, matches)) = matches.subcommand() else {
        return Ok(2);
    };
    match (group, matches.subcommand()) {
        ("usage", Some(("show", args))) => show(args, &state_dir, mode, out).await?,
        ("usage", Some(("history", args))) => history(args, &state_dir, mode, out)?,
        ("service", Some(("run", args))) => serve(args, state_dir, mode, out).await?,
        ("service", Some(("install", args))) => install(args, &state_dir, mode, out).await?,
        ("service", Some(("uninstall", _))) => uninstall(mode, out)?,
        ("service", Some(("status", args))) => status(args, &state_dir, mode, out)?,
        _ => return Ok(2),
    }
    Ok(0)
}

fn home() -> Result<PathBuf> {
    dirs::home_dir().context("could not find the home directory")
}

fn state_dir(matches: &ArgMatches) -> Result<PathBuf> {
    if let Some(dir) = matches.get_one::<PathBuf>("state-dir") {
        return std::path::absolute(dir).context("could not resolve --state-dir");
    }
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute());
    Ok(match base {
        Some(base) => base,
        None => home()?.join(".local/state"),
    }
    .join(NAME))
}

fn collector(args: &ArgMatches, state_dir: &Path) -> Result<Collector> {
    let values = args
        .get_many::<String>("provider-bin")
        .into_iter()
        .flatten();
    Ok(Collector::new(collect::parse_binaries(values)?, state_dir))
}

async fn show(args: &ArgMatches, state_dir: &Path, mode: Mode, out: &mut dyn Write) -> Result<()> {
    let named: Vec<Provider> = args
        .get_many("provider")
        .into_iter()
        .flatten()
        .copied()
        .collect();
    let providers: Vec<Provider> = PROVIDERS
        .into_iter()
        .filter(|provider| named.is_empty() || named.contains(provider))
        .collect();
    let collector = collector(args, state_dir)?;
    let mut store = Store::open(state_dir)?;
    let now = Utc::now().timestamp();
    let mut due = Vec::new();
    for provider in &providers {
        let attempted = store.latest(provider.id)?.attempted_at;
        if args.get_flag("refresh") || attempted.is_none_or(|at| now - at > FRESH_SECS) {
            due.push(*provider);
        }
    }
    if !due.is_empty() {
        let results = collector.check(&due).await?;
        collect::record(&mut store, &results)?;
    }
    let report = report::build(&store, &providers, Utc::now().timestamp())?;
    if args.get_flag("json") {
        return json(out, &report);
    }
    render::usage(out, &report, mode)
}

fn history(args: &ArgMatches, state_dir: &Path, mode: Mode, out: &mut dyn Write) -> Result<()> {
    let (Some(provider), Some(lookback)) = (
        args.get_one::<Provider>("provider"),
        args.get_one::<i64>("since"),
    ) else {
        bail!("a provider is required");
    };
    let store = Store::open(state_dir)?;
    let history = report::history(&store, *provider, Utc::now().timestamp() - lookback)?;
    if args.get_flag("json") {
        return json(out, &history);
    }
    render::history(out, &history, mode)
}

fn json(out: &mut dyn Write, value: &impl serde::Serialize) -> Result<()> {
    writeln!(out, "{}", serde_json::to_string(value)?)?;
    Ok(())
}

fn settings(args: &ArgMatches, state_dir: PathBuf) -> Result<Settings> {
    let (Some(listen), Some(minutes)) = (
        args.get_one::<SocketAddr>("listen"),
        args.get_one::<u64>("interval"),
    ) else {
        bail!("the service needs an address and an interval");
    };
    let trusted_user_header = args.get_one::<HeaderName>("trusted-user-header").cloned();
    if !listen.ip().is_loopback() && trusted_user_header.is_none() {
        bail!(
            "the service has no sign-in, so --listen must be a loopback address unless --trusted-user-header names the header of a sign-in proxy in front of it"
        );
    }
    Ok(Settings {
        listen: *listen,
        interval: Duration::from_secs(minutes * 60),
        allowed_hosts: args
            .get_many("allow-host")
            .into_iter()
            .flatten()
            .cloned()
            .collect(),
        trusted_user_header,
        sign_in_url: args.get_one::<String>("sign-in-url").cloned(),
        state_dir,
    })
}

async fn serve(
    args: &ArgMatches,
    state_dir: PathBuf,
    mode: Mode,
    out: &mut dyn Write,
) -> Result<()> {
    let collector = collector(args, &state_dir)?;
    server::run(settings(args, state_dir)?, collector, |running| {
        let announced = if mode == Mode::Agent {
            writeln!(out, "dashboard:{} endpoint:{0}/api/v1/usage", running.url)
        } else {
            writeln!(
                out,
                "Dashboard: {}\nEndpoint:  {0}/api/v1/usage",
                running.url
            )
        };
        match announced.and_then(|()| out.flush()) {
            // The service outlives whoever read its address, such as `head`.
            Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
            result => Ok(result?),
        }
    })
    .await
}

async fn install(
    args: &ArgMatches,
    state_dir: &Path,
    mode: Mode,
    out: &mut dyn Write,
) -> Result<()> {
    let settings = settings(args, state_dir.to_owned())?;
    let values = args
        .get_many::<String>("provider-bin")
        .into_iter()
        .flatten();
    let binaries = collect::parse_binaries(values)?;
    let supervisor = Supervisor::for_user(&home()?)?;
    if !supervisor.installed() && server::running(state_dir)?.is_some() {
        bail!("the service is already running in a terminal; stop it before installing");
    }
    // The log lives here, and launchd does not create its directory.
    Store::open(state_dir)?;

    let mut command = vec!["service".into(), "run".into()];
    let mut option = |name: &str, value: String| command.extend([name.to_owned(), value]);
    option("--state-dir", utf8(state_dir)?);
    option("--listen", settings.listen.to_string());
    option("--interval", (settings.interval.as_secs() / 60).to_string());
    for host in settings.allowed_hosts {
        option("--allow-host", host);
    }
    if let Some(name) = settings.trusted_user_header {
        option("--trusted-user-header", name.to_string());
    }
    if let Some(url) = settings.sign_in_url {
        option("--sign-in-url", url);
    }
    for (name, path) in &binaries {
        option("--provider-bin", format!("{name}={}", utf8(path)?));
    }
    supervisor.install(&Job {
        program: env::current_exe().context("could not find this program's own path")?,
        args: command,
        path: env::var("PATH").context("PATH is not set")?,
        log: state_dir.join("service.log"),
    })?;

    let deadline = Instant::now() + START_TIMEOUT;
    let running = loop {
        if let Ok(Some(running)) = server::running(state_dir) {
            break running;
        }
        if Instant::now() > deadline {
            bail!(
                "the service was installed but did not start; see {}",
                display_path(&state_dir.join("service.log"))
            );
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    };
    render::status(out, Some(&running), true, mode)
}

fn utf8(path: &Path) -> Result<String> {
    path.to_str()
        .map(str::to_owned)
        .with_context(|| format!("{} is not valid UTF-8", path.display()))
}

fn uninstall(mode: Mode, out: &mut dyn Write) -> Result<()> {
    let supervisor = Supervisor::for_user(&home()?)?;
    let removed = supervisor.uninstall()?;
    let definition = display_path(supervisor.definition());
    match (removed, mode) {
        (true, Mode::Agent) => writeln!(out, "OK: removed:{definition}")?,
        (true, Mode::Human) => writeln!(
            out,
            "[OK] The service is stopped and removed. The usage history is kept."
        )?,
        (false, Mode::Agent) => writeln!(out, "OK: not_installed")?,
        (false, Mode::Human) => writeln!(out, "The service is not installed.")?,
    }
    Ok(())
}

fn status(args: &ArgMatches, state_dir: &Path, mode: Mode, out: &mut dyn Write) -> Result<()> {
    let running = server::running(state_dir)?;
    let installed = Supervisor::for_user(&home()?)?.installed();
    if args.get_flag("json") {
        let endpoint = running
            .as_ref()
            .map(|running| format!("{}/api/v1/usage", running.url));
        return json(
            out,
            &json!({
                "schema_version": report::SCHEMA_VERSION,
                "running": running.is_some(),
                "installed": installed,
                "pid": running.as_ref().map(|running| running.pid),
                "dashboard": running.as_ref().map(|running| &running.url),
                "endpoint": endpoint,
                "interval_minutes": running.as_ref().map(|running| running.interval_minutes),
            }),
        );
    }
    render::status(out, running.as_ref(), installed, mode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_skill_describes_the_whole_interface() {
        let skill = include_str!("../skills/agent-runway/SKILL.md");
        assert!(skill.starts_with("---\nname: agent-runway\n"));
        let missing = cli_command_kit::skill_omissions(&command(), &help_options().unwrap(), skill);
        assert!(missing.is_empty(), "{missing:?}");
    }
}
