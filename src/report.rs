//! The usage report: the one shape behind the CLI, the JSON API and the dashboard.

use crate::{
    collect::Provider,
    forecast::{self, Forecast, Sample, State},
    store::Store,
};
use agent_auth_cli::protocol::{ErrorDetail, ExtraUsageInfo, ProviderUsageState, UsageBucket};
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::Serialize;

pub const SCHEMA_VERSION: u32 = 1;
/// Figures older than this are marked stale. It covers three checks at the default interval.
const STALE_SECS: i64 = 15 * 60;
/// Longest window a provider reports is about a month. Older readings cannot affect a forecast.
const FORECAST_HISTORY_SECS: i64 = 32 * 24 * 3_600;

#[derive(Debug, Serialize)]
pub struct Report {
    pub schema_version: u32,
    pub generated_at: DateTime<Utc>,
    pub providers: Vec<ProviderReport>,
}

#[derive(Debug, Serialize)]
pub struct ProviderReport {
    pub provider: &'static str,
    pub name: &'static str,
    /// `available`, `unauthenticated`, `unavailable`, `error`, or `pending` before any check.
    pub status: &'static str,
    pub plan: Option<String>,
    /// When the figures below were read.
    pub checked_at: Option<DateTime<Utc>>,
    /// The figures are old, usually because newer checks failed.
    pub stale: bool,
    pub error: Option<ErrorDetail>,
    /// ID of the limit that runs out first, when one does before its reset.
    pub first_to_run_out: Option<String>,
    pub runs_out_at: Option<DateTime<Utc>>,
    pub limits: Vec<Limit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_usage: Option<ExtraUsageInfo>,
    /// Where to sign in, when signed out and the service was told.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sign_in_url: Option<String>,
}

/// Percentages are of the whole limit, and rates are percent per hour.
#[derive(Debug, Serialize)]
pub struct Limit {
    pub id: String,
    pub name: String,
    pub window: Option<String>,
    pub used_percent: f64,
    pub remaining_percent: f64,
    pub window_started_at: Option<DateTime<Utc>>,
    pub resets_at: Option<DateTime<Utc>>,
    pub state: State,
    pub runs_out_at: Option<DateTime<Utc>>,
    pub burn_rate: Option<f64>,
    /// Hours of history the burn rate looks back on.
    pub burn_rate_hours: f64,
    pub average_burn_rate: Option<f64>,
    pub sustainable_burn_rate: Option<f64>,
    /// What even use since the window started would have reached by the last reading.
    pub even_pace_percent: Option<f64>,
    /// Percentage points used beyond the even pace. Negative when less is used.
    pub pace_difference_percent: Option<f64>,
    pub projected_percent_at_reset: Option<f64>,
    /// What the reset will discard at the current burn rate. Zero when the limit runs out first.
    pub projected_unused_percent_at_reset: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct History {
    pub schema_version: u32,
    pub provider: &'static str,
    pub since: DateTime<Utc>,
    pub limits: Vec<LimitHistory>,
}

#[derive(Debug, Serialize)]
pub struct LimitHistory {
    pub id: String,
    pub name: String,
    pub readings: Vec<Reading>,
}

#[derive(Debug, Serialize)]
pub struct Reading {
    pub at: DateTime<Utc>,
    pub used_percent: f64,
    pub resets_at: Option<DateTime<Utc>>,
}

pub fn build(store: &Store, providers: &[Provider], now: i64) -> Result<Report> {
    Ok(Report {
        schema_version: SCHEMA_VERSION,
        generated_at: time(now),
        providers: providers
            .iter()
            .map(|provider| provider_report(store, *provider, now))
            .collect::<Result<_>>()?,
    })
}

fn provider_report(store: &Store, provider: Provider, now: i64) -> Result<ProviderReport> {
    let latest = store.latest(provider.id)?;
    let status = match (&latest.report, &latest.error) {
        (_, Some(_)) => ProviderUsageState::Error.as_str(),
        (Some(report), None) => report.status.as_str(),
        (None, None) => "pending",
    };
    let mut result = ProviderReport {
        provider: provider.id,
        name: provider.name,
        status,
        plan: None,
        checked_at: latest.checked_at.map(time),
        stale: latest.checked_at.is_some_and(|at| now - at > STALE_SECS),
        error: latest.error,
        first_to_run_out: None,
        runs_out_at: None,
        limits: Vec::new(),
        extra_usage: None,
        sign_in_url: None,
    };
    let Some(report) = latest.report else {
        return Ok(result);
    };
    for bucket in &report.buckets {
        let samples = store.samples(provider.id, &bucket.id, now - FORECAST_HISTORY_SECS)?;
        result.limits.extend(limit(bucket, &samples, now));
    }
    let first = result
        .limits
        .iter()
        .filter(|limit| limit.runs_out_at.is_some())
        .min_by_key(|limit| limit.runs_out_at);
    result.first_to_run_out = first.map(|limit| limit.id.clone());
    result.runs_out_at = first.and_then(|limit| limit.runs_out_at);
    result.plan = report.plan;
    result.extra_usage = report.extra_usage;
    Ok(result)
}

fn limit(bucket: &UsageBucket, samples: &[Sample], now: i64) -> Option<Limit> {
    let last = samples.last()?;
    let window = bucket.window.as_deref().and_then(forecast::window_seconds);
    let Forecast {
        state,
        window_started_at,
        burn_rate,
        average_rate,
        sustainable_rate,
        even_use,
        runs_out_at,
        used_at_reset,
    } = forecast::forecast(samples, window, now)?;
    Some(Limit {
        id: bucket.id.clone(),
        name: limit_name(bucket),
        window: bucket.window.clone(),
        used_percent: percent(last.used),
        remaining_percent: percent(1.0 - last.used),
        window_started_at: window_started_at.map(time),
        resets_at: last.reset_at.map(time),
        state,
        runs_out_at: runs_out_at.map(time),
        burn_rate: burn_rate.map(percent),
        burn_rate_hours: forecast::lookback_seconds(window) as f64 / 3_600.0,
        average_burn_rate: average_rate.map(percent),
        sustainable_burn_rate: sustainable_rate.map(percent),
        even_pace_percent: even_use.map(percent),
        pace_difference_percent: even_use.map(|even| percent(last.used - even)),
        projected_percent_at_reset: used_at_reset.map(percent),
        projected_unused_percent_at_reset: used_at_reset.map(|used| percent((1.0 - used).max(0.0))),
    })
}

/// Providers label limits in different ways: `codex (weekly)`, `Fable Weekly Limit`, or
/// `Weekly Limit Remaining` in the group `Gemini Models`. Name the window once, consistently.
fn limit_name(bucket: &UsageBucket) -> String {
    let window = match bucket.window.as_deref() {
        Some("5h") => "5-hour",
        Some(window) => window,
        None => return bucket.label.clone().unwrap_or_else(|| bucket.id.clone()),
    };
    let label = bucket.label.as_deref().unwrap_or_default();
    let group = bucket.group.as_deref().unwrap_or_default();
    let subject = if label.ends_with("Remaining") {
        group
            .trim_end_matches(" Models")
            .trim_end_matches(" models")
    } else if let Some(name) = label.strip_suffix(&format!(" ({})", window_label(bucket))) {
        if name == "codex" { "" } else { name }
    } else {
        ["Weekly Limit", "Five Hour Limit"]
            .iter()
            .find_map(|suffix| label.strip_suffix(suffix))
            .unwrap_or(label)
            .trim()
    };
    if subject.is_empty() {
        let mut name = format!("{window} limit");
        name[..1].make_ascii_uppercase();
        name
    } else {
        format!("{subject} {window} limit")
    }
}

fn window_label(bucket: &UsageBucket) -> &str {
    bucket.window.as_deref().unwrap_or_default()
}

pub fn history(store: &Store, provider: Provider, since: i64) -> Result<History> {
    let buckets = store
        .latest(provider.id)?
        .report
        .map(|report| report.buckets)
        .unwrap_or_default();
    let limits = buckets
        .iter()
        .map(|bucket| {
            let samples = store.samples(provider.id, &bucket.id, since)?;
            Ok(LimitHistory {
                id: bucket.id.clone(),
                name: limit_name(bucket),
                readings: samples
                    .iter()
                    .map(|sample| Reading {
                        at: time(sample.at),
                        used_percent: percent(sample.used),
                        resets_at: sample.reset_at.map(time),
                    })
                    .collect(),
            })
        })
        .collect::<Result<_>>()?;
    Ok(History {
        schema_version: SCHEMA_VERSION,
        provider: provider.id,
        since: time(since),
        limits,
    })
}

/// Parse a lookback such as `90m`, `24h` or `7d` into seconds.
pub fn parse_lookback(value: &str) -> Result<i64, String> {
    forecast::window_seconds(value.trim())
        .filter(|seconds| *seconds <= 90 * 24 * 3_600)
        .ok_or_else(|| {
            format!("invalid lookback {value:?}; use minutes, hours or days up to 90d, such as 24h")
        })
}

pub fn time(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(seconds, 0).unwrap_or_default()
}

/// A fraction as a percentage with three decimals.
fn percent(fraction: f64) -> f64 {
    (fraction * 100_000.0).round() / 1_000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bucket(label: Option<&str>, group: Option<&str>, window: Option<&str>) -> UsageBucket {
        UsageBucket {
            id: "limit-id".into(),
            group: group.map(str::to_owned),
            label: label.map(str::to_owned),
            window: window.map(str::to_owned),
            used_fraction: None,
            remaining_fraction: None,
            reset_time: None,
        }
    }

    #[test]
    fn names_limits_consistently_across_providers() {
        for (label, group, window, expected) in [
            (
                Some("codex (weekly)"),
                Some("codex"),
                Some("weekly"),
                "Weekly limit",
            ),
            (
                Some("codex (5h)"),
                Some("codex"),
                Some("5h"),
                "5-hour limit",
            ),
            (
                Some("Spark (5h)"),
                Some("Spark"),
                Some("5h"),
                "Spark 5-hour limit",
            ),
            (
                Some("Weekly Limit"),
                Some("claude"),
                Some("weekly"),
                "Weekly limit",
            ),
            (
                Some("Five Hour Limit"),
                Some("claude"),
                Some("5h"),
                "5-hour limit",
            ),
            (
                Some("Fable Weekly Limit"),
                Some("claude"),
                Some("weekly"),
                "Fable weekly limit",
            ),
            (
                Some("Five Hour Limit Remaining"),
                Some("Gemini Models"),
                Some("5h"),
                "Gemini 5-hour limit",
            ),
            (
                Some("Weekly Limit Remaining"),
                Some("Claude and GPT models"),
                Some("weekly"),
                "Claude and GPT weekly limit",
            ),
            (Some("Monthly credits"), None, None, "Monthly credits"),
            (None, None, None, "limit-id"),
            (None, None, Some("30d"), "30d limit"),
        ] {
            assert_eq!(limit_name(&bucket(label, group, window)), expected);
        }
    }

    #[test]
    fn lookbacks_are_bounded() {
        assert_eq!(parse_lookback("24h"), Ok(86_400));
        assert_eq!(parse_lookback(" 90d "), Ok(90 * 86_400));
        assert!(parse_lookback("91d").is_err());
        assert!(parse_lookback("yesterday").is_err());
    }
}
