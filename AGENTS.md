# agent-runway

Rust service and CLI that forecast when Codex, Claude and Antigravity usage limits run out.

## Commands

- Setup: `just setup`
- Service and dashboard with a development history: `just run`; the CLI: `just cli usage show`, or `just cli-ai usage show` in agent mode
- Format: `just fmt`; lint: `just lint`; tests: `just test`, or `just test-affected`
- Dashboard page alone: `just web check`, `just web fmt`, `just web storybook`; list the rest with `just --list web`
- Full read-only validation: `just check`, which includes the 90% line and function coverage gate over `src/` and over the page's code and components
- README screenshots: `just screenshots` (needs `sqlite3`, `agent-browser` and `termctrl`; uses made-up data). Retake them in the same change as a visible change to the dashboard or to `usage show`.

Development requires Rust 1.89 or newer, Bun 1.5 or newer, `just`, and `cargo-llvm-cov` with the `llvm-tools-preview` component.

## Contracts

- **Provider access**: Talk to providers only through the `agent-auth-cli` crate. Fix probe defects in that repository and pin the pushed commit here. Keep `default-features = false`, because its dashboard bundle is not in Git.
- **Forecasts**: `src/forecast.rs` is pure and takes the time as an argument. Every surface shows the report from `src/report.rs`, so the CLI, API and dashboard cannot disagree. Add a case to its tests for each change to window or rate handling.
- **Unknown stays unknown**: Never present an old or missing reading as a current figure or as zero use.
- **Dashboard page**: `web/` is a React page built on `@alexgorbatchev/shadcn`. Rust decides every figure and all wording and returns them from `/dashboard.json`, which is private to the page; the page only draws them. Read `web/node_modules/@alexgorbatchev/shadcn/llms.txt` before adding a component, and use a library component where one exists.
- **Embedded bundle**: The binary embeds `web/dist/`, which is not in Git. Build it with `just web build` before running `cargo` directly; the root recipes already do.
- **Page checks**: `@alexgorbatchev/typescript-ai-policy` and `ts-unused` gate `web/`. Fix the code instead of disabling a rule. Every component needs a story with a `play` test.
- **Owner's packages**: Pin `@alexgorbatchev/*` and `ts-unused` to full commit SHAs of their `package` branches.
- **Network**: The service has no authentication. Listen beyond loopback only with `--trusted-user-header`, and refuse every request without that header except `/health`. Keep the host name check and the content security policy, which allows scripts only from the service itself.
- **Skill and README**: Update `skills/agent-runway/SKILL.md` (with `last_modified`) and `README.md` in the same change as any command, option, default, environment variable, output or API change.
- **Tests**: Use the stand-in CLIs in `tests/fixtures` and an isolated home directory. Never run a test against a real account, launchd or systemd.
- **Public repository**: Keep ticket numbers, private host names, account details and real usage data out of commits and tracked files.

## Releases

Bump `version` in `Cargo.toml`, commit, and push an annotated `v<version>` tag whose message holds the release notes, starting with `## Summary`. The release workflow checks, builds and publishes the archives.
