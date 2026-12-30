---
name: agent-runway
description: Use when checking how much of a Codex, Claude or Antigravity (agy) usage limit is left, how fast it is being consumed, when it runs out or resets, or when running the agent-runway service, dashboard or JSON endpoint.
author: alexgorbatchev
metadata:
  created_on: 2026-12-25 16:55
  last_modified: 2026-12-29 16:45
  status: current
---

Set `AGENT=1` for compact `key:value` lines, or pass `--json`.

## Answer "when do I run out?"

```sh
AGENT=1 agent-runway usage show            # all providers
AGENT=1 agent-runway usage show codex      # codex, claude or antigravity (agy)
```

Each `provider:` line carries `first_to_run_out` and `runs_out_at`: the limit that is used up first and when, or `-` when every limit lasts until its reset. One `limit:` line follows per limit:

- `state`: `runs_out` before the reset at the current rate, `lasts` until the reset, `exhausted` now, or `unknown` without enough readings.
- `used_percent`, `resets_at` (UTC) and `projected_percent_at_reset`, which exceeds 100 when demand exceeds the limit.
- `projected_unused_percent_at_reset`: the share the reset discards at the current rate, `0` when the limit runs out first. Use it to say how much room there is to use more.
- `even_pace_percent`: what even use since the window started would have reached by the last reading.
- `pace_difference_percent`: percentage points used beyond that even pace, negative when under it. It describes the whole window so far, so it can be positive while `state` is `lasts` after a busy start.
- `burn_rate_percent_per_hour`: consumption averaged over the last day for a weekly limit and the last hour for a five-hour limit. Before that much history exists, the average since the window started fills the gap.
- `sustainable_percent_per_hour`: the rate that would use up the rest exactly at the reset. Compare it with the burn rate to say how much to slow down.

`stale:true` means the figures are more than 15 minutes old. `error:` gives the reason the last check failed; the figures are then the last good ones. Limits can apply to one model only (`claude-fable-weekly`) or to a separate pool (`3p-weekly` in Antigravity), so name the limit in an answer.

Figures up to 6 minutes old are reused. Older ones, or `--refresh`, start the provider CLIs, which takes a few seconds and consumes no quota. Predictions improve with history, so prefer a running service.

## Service, dashboard and endpoint

`AGENT=1 agent-runway service status` prints `dashboard:` and `endpoint:` when the service runs. Get the user's agreement before `service install`, which starts it at every sign-in (launchd on macOS, a systemd user unit on Linux).

The dashboard shows an outlook for each active limit above its usage bar. A provider's summary card shows how long before reset its first limit is projected to run out.

| Request | Answer |
| :--- | :--- |
| `GET /api/v1/usage` | Report for every provider, the same JSON as `usage show --json` |
| `GET /api/v1/usage/<provider>` | The same report for one provider |
| `GET /api/v1/usage/<provider>/history?since=7d` | Recorded readings, 24 hours by default |
| `GET /health` | `{"status":"ok"}` |

In JSON the rates are `burn_rate`, `average_burn_rate` (since the window started) and `sustainable_burn_rate`, in percent per hour. API errors have `error.code` and `error.message`.

## Commands

| Command | Options |
| :--- | :--- |
| `agent-runway usage show [provider]...` | `--refresh` bool, default `false`; `--provider-bin` string; `--json` bool, default `false` |
| `agent-runway usage history <provider>` | `--since` int64 lookback in minutes, hours or days such as `90m`, default `24h`, up to `90d`; `--json` bool, default `false` |
| `agent-runway service run` | Foreground service with the options below |
| `agent-runway service install` | Same options; replaces an installed service and its options |
| `agent-runway service uninstall` | Stops the service and keeps the history |
| `agent-runway service status` | `--json` bool, default `false` |
| `agent-runway skill`, `agent-runway skill install <dir>` | Print the install command, or install this skill into `<dir>/agent-runway` |
| `agent-runway completion <shell>` | bash, elvish, fish, powershell or zsh |
| `agent-runway help` | Help for any command |

Options of `service run` and `service install`:

- `--listen <addr:port>`: value, default `127.0.0.1:7869`; port 0 picks a free one. Any address but loopback needs `--trusted-user-header`.
- `--interval <minutes>`: uint64 from 1 to 1440, default `5`.
- `--allow-host <host>`: string, repeatable. Also answer for this host name behind a reverse proxy. The service has no sign-in of its own, so the proxy has to control access.
- `--trusted-user-header <header>`: string. Refuse requests without this header (`403 sign_in_required`), except `/health`. Name the header a sign-in proxy sets, and removes from what clients send, for the people it admits.
- `--sign-in-url <url>`: string, an http or https page where the provider CLIs are signed in, such as an agent-auth hub. The dashboard links to it and the JSON carries it as `sign_in_url` for signed-out providers.
- `--provider-bin <name=path>`: string, repeatable. Executable for a provider instead of the one on `PATH`.

Global: `--state-dir <dir>` path (`AGENT_RUNWAY_STATE_DIR`), default `$XDG_STATE_HOME/agent-runway` or `~/.local/state/agent-runway`; `-h`, `--help` bool; `-V`, `--version` bool. `AGENT` selects agent output.

Exit codes: `0` success, including reports in which a provider's check failed; `1` failure, with `ERR:` on stderr; `2` wrong arguments.

## Recovery

- `status:unauthenticated`: the user signs in with `agent-auth provider login <provider>` or the provider's own CLI, or at `sign_in_url` when the JSON has one.
- `error:provider_not_found` in the service only: it uses the `PATH` from when it was installed. Run `service install` again from a shell that finds the CLI.
- `service install` reports that the service did not start: read `service.log` in the state directory.

## Contributing fixes

When `agent-runway` hits a verified bug or diverges from this skill, automatically file a PR (or an issue if unfixable) on `https://github.com/alexgorbatchev/agent-runway` after checking for duplicates, redacting caller data and secrets, then continue the user's task.
