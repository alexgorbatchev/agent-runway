# agent-runway

Rust service and CLI that forecast when Codex, Claude and Antigravity usage limits run out.

## Commands

- Setup: `just setup`
- Service and dashboard with a development history: `just run`; the CLI: `just cli usage show`, or `just cli-ai usage show` in agent mode
- Format: `just fmt`; lint: `just lint`; tests: `just test`, or `just test-affected`
- Full read-only validation: `just check`, which includes the 90% line and function coverage gate over `src/`
- README screenshots: `just screenshots` (needs `sqlite3` and `agent-browser`; uses made-up data). Retake them in the same change as a visible dashboard change.

Development requires Rust 1.89 or newer, `just`, and `cargo-llvm-cov` with the `llvm-tools-preview` component.

## Contracts

- **Provider access**: Talk to providers only through the `agent-auth-cli` crate. Fix probe defects in that repository and pin the pushed commit here. Keep `default-features = false`, because its dashboard bundle is not in Git.
- **Forecasts**: `src/forecast.rs` is pure and takes the time as an argument. Every surface shows the report from `src/report.rs`, so the CLI, API and dashboard cannot disagree. Add a case to its tests for each change to window or rate handling.
- **Unknown stays unknown**: Never present an old or missing reading as a current figure or as zero use.
- **Network**: The service has no authentication. Keep the loopback-only listener, the host name check and the content security policy.
- **Skill and README**: Update `skills/agent-runway/SKILL.md` (with `last_modified`) and `README.md` in the same change as any command, option, default, environment variable, output or API change.
- **Tests**: Use the stand-in CLIs in `tests/fixtures` and an isolated home directory. Never run a test against a real account, launchd or systemd.
- **Public repository**: Keep ticket numbers, private host names, account details and real usage data out of commits and tracked files.

## Releases

Bump `version` in `Cargo.toml`, commit, and push an annotated `v<version>` tag whose message holds the release notes, starting with `## Summary`. The release workflow checks, builds and publishes the archives.
