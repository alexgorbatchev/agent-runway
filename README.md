`agent-runway` tells people who work with Codex, Claude Code and Antigravity how much of each usage limit is left, how fast they are using it, and when it runs out. It is a command-line tool with an optional background service that serves a dashboard and a JSON endpoint.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/dashboard-dark.png">
  <img alt="Dashboard with the outlook for Codex, Claude and Antigravity, and a chart of when the Codex weekly limit runs out" src="docs/screenshots/dashboard-light.png">
</picture>

The same figures in a terminal:

![Output of agent-runway usage show with a table of limits for each provider](docs/screenshots/terminal.png)

# What It Does

- **Shows limits:** Reports the used share and reset time of every limit, including five-hour, weekly and per-model limits.
- **Measures the burn rate:** Works out how much of a limit you use per hour from recorded readings.
- **Predicts the end:** Gives the time a limit runs out, or how much of it will be left unused at its reset.
- **Compares your pace:** Shows how far your use is ahead of or under an even pace since the last reset.
- **Suggests a rate:** Shows the sustainable rate that would last exactly until the reset.
- **Answers scripts and agents:** Provides the same figures as JSON, over HTTP, and in a compact form with `AGENT=1`.

# How It Works

- `agent-runway` asks the provider CLIs you are already signed in to for their current limits.
- It records each reading, so it knows how quickly the numbers move.
- It extends the recent burn rate to the next reset and tells you whether the limit lasts.
- The background service repeats this every five minutes and keeps the dashboard current.

# How it Really Works

- Readings come from the installed `codex`, `claude` and `agy` programs, through the same code as [agent-auth](https://github.com/alexgorbatchev/agent-auth-cli). `agent-runway` never reads or stores credentials, and a check sends no prompt.
- Providers report a percentage, not a number of tokens, so burn rates are in percent of the limit per hour. Codex and Claude round to whole percents.
- The burn rate covers the last 24 hours for a weekly limit, so nights and breaks count, and the last hour for a five-hour limit. Until that much history exists, the average since the window started fills the gap. A prediction early in a window is therefore a rough one.
- A reset, an early reset by the provider, or a switch to another account starts a new measurement.
- The history is a SQLite file in `~/.local/state/agent-runway` that only your user can read. Readings are kept for 90 days.
- `usage show` reuses figures up to 6 minutes old. Otherwise it starts the provider CLIs, which takes a few seconds.
- When a check fails, the last good figures stay visible with the reason. After 15 minutes they are marked as out of date.
- The service listens on this computer only, unless a sign-in proxy guards it, and has no sign-in of its own. It refuses requests for host names it does not know, so websites cannot read it through your browser.
- Results go to stdout and errors to stderr. Exit code 1 is a failure and 2 means wrong arguments. A report in which one provider failed still exits with 0.

# Installation

Download the prebuilt archive for macOS or Linux from the [latest release](https://github.com/alexgorbatchev/agent-runway/releases/latest), replacing `X.X.X` with the version shown on that page.

```sh
# macOS (Apple Silicon)
curl -sSL https://github.com/alexgorbatchev/agent-runway/releases/latest/download/agent-runway_X.X.X_darwin_arm64.tar.gz \
  | tar -xz -C ~/.local/bin agent-runway
```

# Setup

- [Codex CLI](https://github.com/openai/codex), signed in with a ChatGPT account, for Codex limits.
- [Claude Code](https://claude.com/claude-code), signed in with a Claude subscription, for Claude limits.
- [Antigravity](https://antigravity.google) CLI (`agy`), signed in, for Antigravity limits.

Each one is optional. A missing CLI only leaves its own section empty.

# Quick Start

```sh
# Show every limit
agent-runway usage show

# Keep tracking in the background, now and after every sign-in
agent-runway service install

# Ask the endpoint
curl http://127.0.0.1:7869/api/v1/usage/codex
```

Sample Output:

```text
Codex: Runs out in 1d 8h (Weekly limit, resets in 2d 5h)
┌──────────────┬──────┬───────────┬───────────┬─────────────┬──────────────────────────────┬───────────────────┐
│ Limit        ┆ Used ┆ Pace      ┆ Burn rate ┆ Sustainable ┆ Runs out                     ┆ Resets            │
╞══════════════╪══════╪═══════════╪═══════════╪═════════════╪══════════════════════════════╪═══════════════════╡
│ Weekly limit ┆ 78%  ┆ 10% ahead ┆ 0.7%/h    ┆ 0.4%/h      ┆ in 1d 8h (Sun 27 Dec, 01:11) ┆ Sun 27 Dec, 23:01 │
└──────────────┴──────┴───────────┴───────────┴─────────────┴──────────────────────────────┴───────────────────┘
Checked just now

Claude: Lasts until reset (Weekly limit, 27% unused at reset)
┌──────────────┬──────┬───────────┬───────────┬─────────────┬────────────────────────────┬───────────────────┐
│ Limit        ┆ Used ┆ Pace      ┆ Burn rate ┆ Sustainable ┆ Runs out                   ┆ Resets            │
╞══════════════╪══════╪═══════════╪═══════════╪═════════════╪════════════════════════════╪═══════════════════╡
│ 5-hour limit ┆ 46%  ┆ 22% under ┆ 13%/h     ┆ 34%/h       ┆ Lasts, 33% unused at reset ┆ Fri 25 Dec, 18:36 │
│ Weekly limit ┆ 41%  ┆ 15% under ┆ 0.4%/h    ┆ 0.8%/h      ┆ Lasts, 27% unused at reset ┆ Mon 28 Dec, 19:01 │
└──────────────┴──────┴───────────┴───────────┴─────────────┴────────────────────────────┴───────────────────┘
Checked just now
```

# Dashboard and Endpoint

`agent-runway service status` prints both addresses. The dashboard is at `http://127.0.0.1:7869` by default. It follows the light or dark setting of your system and also fits a phone. Each active limit shows its outlook above the usage bar. The bar shows the used share, a mark for the even pace, and what the next reset gives back, such as `+78% in 2d 6h`. Aim for the filled bar to end just left of the mark if you want to use most of the quota with room for busier days. "How to read the bars" at the end of the page explains each part.

When a provider is projected to run out, its summary card shows when that will happen and how much earlier it is than the reset.

Select **View readings** beside **Checked** to expand the first chart's usage table. Additional charts have their own button above the plot.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/phone-dark.png">
  <img alt="The dashboard on a phone" src="docs/screenshots/phone-light.png" width="300">
</picture>

| Request | Answer |
| :--- | :--- |
| `GET /api/v1/usage` | Limits, burn rates and predictions for every provider, as printed by `usage show --json` |
| `GET /api/v1/usage/<provider>` | The same for `codex`, `claude` or `antigravity` |
| `GET /api/v1/usage/<provider>/history?since=7d` | Recorded readings; the last 24 hours without `since` |
| `GET /health` | `{"status":"ok"}` while the service runs |

Times are UTC. `runs_out_at` is `null` when the limit lasts until its reset, and `projected_unused_percent_at_reset` is the share left over then. `even_pace_percent` is what even use since the window started would have reached by the last reading, and `pace_difference_percent` is how many percentage points your use is above it, or below it when negative. `state` is `runs_out`, `lasts`, `exhausted`, or `unknown` when there are too few readings.

To open the dashboard from another device, put a reverse proxy that handles sign-in in front of it and pass the proxy's host name with `--allow-host`.

When the proxy runs on another host or in another container, the service has to listen on a network address. It does so only with `--trusted-user-header`, naming the header in which the proxy passes on who signed in. Requests without that header are refused, except for `/health`. The proxy must set or remove the header on every request, so that nobody can send their own.

```sh
agent-runway service run --listen 0.0.0.0:7869 \
  --allow-host runway.example.com \
  --trusted-user-header X-Forwarded-User \
  --sign-in-url https://agent-auth.example.com
```

`--sign-in-url` suits a server where nobody uses a terminal. When a provider is signed out, the dashboard links to that page, for example an [agent-auth hub](https://github.com/alexgorbatchev/agent-auth-cli), and the endpoint returns it as `sign_in_url`.

# Options & Flags

| Flag | Short | Default | Description |
| :--- | :--- | :--- | :--- |
| `--state-dir <dir>` | | `~/.local/state/agent-runway` | Directory for the usage history. `AGENT_RUNWAY_STATE_DIR` sets it too, and `XDG_STATE_HOME` moves the default. |
| `--help` | `-h` | `false` | Print help |
| `--version` | `-V` | `false` | Print the version |

`agent-runway usage show [provider...]`

| Flag | Short | Default | Description |
| :--- | :--- | :--- | :--- |
| `--refresh` | | `false` | Check the providers now, even if recent figures exist |
| `--provider-bin <name=path>` | | | Use this executable for a provider instead of the one on `PATH`. Repeatable. |
| `--json` | | `false` | Print the report as JSON |

`agent-runway usage history <provider>`

| Flag | Short | Default | Description |
| :--- | :--- | :--- | :--- |
| `--since <lookback>` | | `24h` | How far back to go in minutes, hours or days, up to `90d` |
| `--json` | | `false` | Print the readings as JSON |

`agent-runway service run` and `agent-runway service install`

| Flag | Short | Default | Description |
| :--- | :--- | :--- | :--- |
| `--listen <addr:port>` | | `127.0.0.1:7869` | Address for the dashboard and endpoint. Anything but a loopback address needs `--trusted-user-header`. |
| `--interval <minutes>` | | `5` | Minutes between checks, from 1 to 1440 |
| `--allow-host <host>` | | | Also answer requests for this host name. Repeatable. |
| `--trusted-user-header <header>` | | | Refuse requests without this header, which a sign-in proxy sets for the people it admits |
| `--sign-in-url <url>` | | | Page where the provider CLIs are signed in, for the dashboard to link to |
| `--provider-bin <name=path>` | | | Use this executable for a provider instead of the one on `PATH`. Repeatable. |

`service install` uses launchd on macOS and a systemd user unit on Linux, and remembers the current `PATH` to find the provider CLIs. Run it again to change its options. `service uninstall` stops the service and keeps the history. `service status` accepts `--json`.

`agent-runway skill` prints how to install the skill for coding agents, and `agent-runway completion <shell>` prints a completion script.

# License

[MIT](LICENSE), copyright 2026 Alex Gorbatchev.
