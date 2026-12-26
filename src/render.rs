//! Terminal output: tables for people, `key:value` lines for agents.

use crate::{
    report::{History, Limit, ProviderReport, Report},
    server::Running,
    text,
};
use anyhow::Result;
use chrono::{DateTime, Local, SecondsFormat, Utc};
use cli_command_kit::Mode;
use comfy_table::{ContentArrangement, Table, presets::UTF8_FULL_CONDENSED};
use std::io::Write;

fn table(headers: &[&str]) -> Table {
    let mut table = Table::new();
    table
        .load_style(UTF8_FULL_CONDENSED)
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(headers.iter().copied());
    table
}

fn local(time: DateTime<Utc>) -> String {
    time.with_timezone(&Local)
        .format("%a %-d %b, %H:%M")
        .to_string()
}

fn utc(time: Option<DateTime<Utc>>) -> String {
    time.map_or_else(
        || "-".into(),
        |time| time.to_rfc3339_opts(SecondsFormat::Secs, true),
    )
}

fn number(value: Option<f64>) -> String {
    value.map_or_else(|| "-".into(), |value| value.to_string())
}

pub fn usage(out: &mut dyn Write, report: &Report, mode: Mode) -> Result<()> {
    for (index, provider) in report.providers.iter().enumerate() {
        if mode == Mode::Agent {
            agent_usage(out, provider)?;
        } else {
            if index > 0 {
                writeln!(out)?;
            }
            human_usage(out, provider, report.generated_at)?;
        }
    }
    Ok(())
}

fn human_usage(out: &mut dyn Write, provider: &ProviderReport, now: DateTime<Utc>) -> Result<()> {
    let headline = text::headline(provider, now);
    write!(out, "{}: {}", provider.name, headline.title)?;
    if provider.limits.is_empty() {
        writeln!(out, ". {}", headline.detail)?;
        return Ok(());
    }
    writeln!(out, " ({})", headline.detail)?;
    if let Some(problem) = text::problem(provider) {
        writeln!(out, "[WARN] {problem} Showing the last known figures.")?;
    }
    let mut table = table(&[
        "Limit",
        "Used",
        "Pace",
        "Burn rate",
        "Sustainable",
        "Runs out",
        "Resets",
    ]);
    for limit in &provider.limits {
        let unused = limit.used_percent <= 0.0;
        table.add_row([
            limit.name.clone(),
            text::percent(limit.used_percent),
            text::short_pace(limit).unwrap_or_else(|| "-".into()),
            text::rate(limit.burn_rate),
            limit
                .sustainable_burn_rate
                .filter(|_| !unused)
                .map_or_else(|| "-".into(), |rate| text::rate(Some(rate))),
            runs_out(limit, now),
            limit
                .resets_at
                .filter(|_| !unused)
                .map_or_else(|| "-".into(), local),
        ]);
    }
    writeln!(out, "{table}")?;
    if let Some(checked) = provider.checked_at {
        writeln!(out, "Checked {}", text::ago(checked, now))?;
    }
    Ok(())
}

fn runs_out(limit: &Limit, now: DateTime<Utc>) -> String {
    match (limit.runs_out_at, text::unused_at_reset(limit)) {
        (Some(at), _) => format!("{} ({})", text::until(at, now), local(at)),
        (None, Some(unused)) => format!("Lasts, {unused} unused at reset"),
        (None, None) => text::outlook(limit, now),
    }
}

fn agent_usage(out: &mut dyn Write, provider: &ProviderReport) -> Result<()> {
    write!(
        out,
        "provider:{} status:{} checked_at:{} stale:{} first_to_run_out:{} runs_out_at:{}",
        provider.provider,
        provider.status,
        utc(provider.checked_at),
        provider.stale,
        provider.first_to_run_out.as_deref().unwrap_or("-"),
        utc(provider.runs_out_at),
    )?;
    if let Some(error) = &provider.error {
        write!(out, " error:{} message:{:?}", error.code, error.message)?;
    }
    writeln!(out)?;
    for limit in &provider.limits {
        writeln!(
            out,
            "limit:{} state:{} used_percent:{} even_pace_percent:{} pace_difference_percent:{} burn_rate_percent_per_hour:{} sustainable_percent_per_hour:{} runs_out_at:{} resets_at:{} projected_percent_at_reset:{} projected_unused_percent_at_reset:{}",
            limit.id,
            serde_json::to_value(limit.state)?.as_str().unwrap_or("-"),
            limit.used_percent,
            number(limit.even_pace_percent),
            number(limit.pace_difference_percent),
            number(limit.burn_rate),
            number(limit.sustainable_burn_rate),
            utc(limit.runs_out_at),
            utc(limit.resets_at),
            number(limit.projected_percent_at_reset),
            number(limit.projected_unused_percent_at_reset),
        )?;
    }
    Ok(())
}

pub fn history(out: &mut dyn Write, history: &History, mode: Mode) -> Result<()> {
    if mode == Mode::Agent {
        writeln!(out, "limit\tat\tused_percent")?;
        for limit in &history.limits {
            for reading in &limit.readings {
                writeln!(
                    out,
                    "{}\t{}\t{}",
                    limit.id,
                    utc(Some(reading.at)),
                    reading.used_percent
                )?;
            }
        }
        return Ok(());
    }
    let mut table = table(&["Limit", "Time", "Used"]);
    for limit in &history.limits {
        for reading in &limit.readings {
            table.add_row([
                limit.name.clone(),
                local(reading.at),
                text::percent(reading.used_percent),
            ]);
        }
    }
    if table.is_empty() {
        writeln!(out, "No readings since {}.", local(history.since))?;
    } else {
        writeln!(out, "{table}")?;
    }
    Ok(())
}

pub fn status(
    out: &mut dyn Write,
    running: Option<&Running>,
    installed: bool,
    mode: Mode,
) -> Result<()> {
    match (running, mode) {
        (Some(running), Mode::Agent) => writeln!(
            out,
            "running:true installed:{installed} pid:{} dashboard:{} endpoint:{}/api/v1/usage interval_minutes:{}",
            running.pid, running.url, running.url, running.interval_minutes
        )?,
        (None, Mode::Agent) => writeln!(out, "running:false installed:{installed}")?,
        (Some(running), Mode::Human) => writeln!(
            out,
            "[OK] The service is running and checks every {} minutes.\nDashboard: {}\nEndpoint:  {}/api/v1/usage\nStarts at sign-in: {}",
            running.interval_minutes,
            running.url,
            running.url,
            if installed { "yes" } else { "no" }
        )?,
        (None, Mode::Human) if installed => writeln!(
            out,
            "[WARN] The service is installed but not running. Run `agent-runway service install` to start it again."
        )?,
        (None, Mode::Human) => writeln!(
            out,
            "The service is not running. Run `agent-runway service install` to start it."
        )?,
    }
    Ok(())
}
