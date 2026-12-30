//! What the dashboard shows. Rust decides the figures and the wording; the page in `web/` only
//! draws them, so it cannot disagree with the command line.

use crate::{
    forecast::{self, State},
    report::{Limit, ProviderReport, Report},
    store::Store,
    text,
};
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::Serialize;

/// Built by `just web build`.
pub const HTML: &str = include_str!("../web/dist/index.html");
pub const CSS: &str = include_str!("../web/dist/assets/app.css");
pub const JS: &str = include_str!("../web/dist/assets/app.js");
pub const FAVICON: &str = include_str!("../web/dist/assets/favicon.svg");
const MAX_POINTS: usize = 240;

#[derive(Debug, Serialize)]
pub struct Dashboard {
    pub generated_at: DateTime<Utc>,
    pub providers: Vec<Provider>,
}

#[derive(Debug, Serialize)]
pub struct Provider {
    pub id: &'static str,
    pub name: &'static str,
    pub plan: Option<String>,
    pub checked_at: Option<DateTime<Utc>>,
    pub state: State,
    pub headline: String,
    pub detail: String,
    pub before_reset: Option<String>,
    /// Why the figures are missing or old.
    pub notice: Option<String>,
    /// Where the page's button for signing in leads.
    pub sign_in_url: Option<String>,
    pub limits: Vec<Row>,
}

#[derive(Debug, Serialize)]
pub struct Row {
    pub id: String,
    pub name: String,
    pub state: State,
    pub outlook: String,
    pub used: String,
    pub pace: Option<Pace>,
    /// The figures below are absent for a limit nobody is using.
    pub burn_rate: Option<String>,
    pub sustainable_rate: Option<String>,
    /// The share left over at the reset, for a limit that lasts.
    pub unused_at_reset: Option<String>,
    pub runs_out_at: Option<DateTime<Utc>>,
    pub resets_at: Option<DateTime<Utc>>,
    pub chart: Option<Chart>,
}

/// The bar of a limit in use whose window is known.
#[derive(Debug, Serialize)]
pub struct Pace {
    pub label: String,
    pub used_percent: f64,
    /// Where the bar would end after even use since the last reset.
    pub even_percent: f64,
    /// What the next reset gives back and when.
    pub refill: Option<String>,
}

/// Points are Unix seconds and percent used.
#[derive(Debug, Serialize)]
pub struct Chart {
    pub starts_at: i64,
    pub resets_at: i64,
    pub points: Vec<(i64, f64)>,
    /// Where the current burn rate leads: the moment the limit runs out, or its use at the reset.
    pub projection: Option<(i64, f64)>,
}

pub fn build(store: &Store, report: &Report) -> Result<Dashboard> {
    let now = report.generated_at;
    let providers = report
        .providers
        .iter()
        .map(|provider| {
            let headline = text::headline(provider, now);
            Ok(Provider {
                id: provider.provider,
                name: provider.name,
                plan: provider.plan.clone(),
                checked_at: provider.checked_at,
                state: headline.state,
                headline: headline.title,
                detail: headline.detail,
                before_reset: headline.before_reset,
                notice: notice(provider),
                sign_in_url: provider.sign_in_url.clone(),
                limits: provider
                    .limits
                    .iter()
                    .map(|limit| row(store, provider.provider, limit, now))
                    .collect::<Result<_>>()?,
            })
        })
        .collect::<Result<_>>()?;
    Ok(Dashboard {
        generated_at: now,
        providers,
    })
}

fn notice(provider: &ProviderReport) -> Option<String> {
    match text::problem(provider) {
        Some(problem) if provider.limits.is_empty() => Some(problem),
        Some(problem) => Some(format!("{problem} Showing the last known figures.")),
        None => provider
            .stale
            .then(|| "These figures are out of date.".into()),
    }
}

fn row(store: &Store, provider: &str, limit: &Limit, now: DateTime<Utc>) -> Result<Row> {
    let in_use = limit.used_percent > 0.0;
    Ok(Row {
        id: limit.id.clone(),
        name: limit.name.clone(),
        state: limit.state,
        outlook: text::outlook(limit, now),
        used: text::percent(limit.used_percent),
        pace: text::pace(limit)
            .zip(limit.even_pace_percent)
            .map(|(label, even_percent)| Pace {
                label,
                used_percent: limit.used_percent,
                even_percent,
                refill: text::refill(limit, now),
            }),
        burn_rate: in_use.then(|| text::rate(limit.burn_rate)),
        sustainable_rate: limit
            .sustainable_burn_rate
            .filter(|_| in_use)
            .map(|rate| text::rate(Some(rate))),
        unused_at_reset: text::unused_at_reset(limit),
        runs_out_at: limit.runs_out_at,
        resets_at: limit.resets_at.filter(|_| in_use),
        chart: if in_use {
            chart(store, provider, limit)?
        } else {
            None
        },
    })
}

fn chart(store: &Store, provider: &str, limit: &Limit) -> Result<Option<Chart>> {
    let (Some(start), Some(reset)) = (limit.window_started_at, limit.resets_at) else {
        return Ok(None);
    };
    let (starts_at, resets_at) = (start.timestamp(), reset.timestamp());
    let samples = store.samples(provider, &limit.id, starts_at)?;
    let points: Vec<_> = forecast::current_window(&samples)
        .iter()
        .map(|sample| (sample.at, sample.used * 100.0))
        .collect();
    Ok(Some(Chart {
        starts_at,
        resets_at,
        points: thin(&points, MAX_POINTS),
        projection: match (limit.runs_out_at, limit.projected_percent_at_reset) {
            (Some(at), _) => Some((at.timestamp(), 100.0)),
            (None, Some(used)) if limit.state == State::Lasts => Some((resets_at, used)),
            _ => None,
        },
    }))
}

/// Keep at most `most` evenly spaced points, always including the last.
fn thin(points: &[(i64, f64)], most: usize) -> Vec<(i64, f64)> {
    let step = points.len().div_ceil(most).max(1);
    let mut kept: Vec<_> = points.iter().rev().step_by(step).copied().collect();
    kept.reverse();
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thinning_keeps_the_newest_reading() {
        let points: Vec<_> = (0..1_000).map(|at| (at, 1.0)).collect();
        let kept = thin(&points, 240);
        assert_eq!(kept.len(), 200);
        assert_eq!(kept.last(), points.last());
        assert_eq!(thin(&points[..3], 240), &points[..3]);
        assert!(thin(&[], 240).is_empty());
    }
}
