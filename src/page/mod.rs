//! The dashboard page. It works without scripts; `app.js` adds refresh, hover and the theme.

use crate::{
    collect::PROVIDERS,
    forecast::{self, State},
    report::{Limit, ProviderReport, Report},
    store::Store,
    text,
};
use anyhow::Result;
use chrono::{DateTime, Local, Utc};
use maud::{DOCTYPE, Html, html};
use std::fmt::Write;

pub const CSS: &str = include_str!("app.css");
pub const JS: &str = include_str!("app.js");
const MAX_POINTS: usize = 240;
const TABLE_ROWS: usize = 24;
/// The chart's own coordinates. CSS stretches it to the space available.
const WIDTH: f64 = 1_000.0;
const HEIGHT: f64 = 100.0;

/// Readings of the current window, as Unix seconds and percent used.
pub struct Chart {
    provider: &'static str,
    limit: String,
    points: Vec<(i64, f64)>,
}

/// Load what the page draws: every limit in use whose window is known.
pub fn charts(store: &Store, report: &Report) -> Result<Vec<Chart>> {
    let mut charts = Vec::new();
    for provider in &report.providers {
        for limit in &provider.limits {
            let (Some(start), Some(_)) = (limit.window_started_at, limit.resets_at) else {
                continue;
            };
            if limit.used_percent <= 0.0 {
                continue;
            }
            let samples = store.samples(provider.provider, &limit.id, start.timestamp())?;
            let points: Vec<_> = forecast::current_window(&samples)
                .iter()
                .map(|sample| (sample.at, sample.used * 100.0))
                .collect();
            charts.push(Chart {
                provider: provider.provider,
                limit: limit.id.clone(),
                points: thin(&points, MAX_POINTS),
            });
        }
    }
    Ok(charts)
}

/// Keep at most `most` evenly spaced points, always including the last.
fn thin(points: &[(i64, f64)], most: usize) -> Vec<(i64, f64)> {
    let step = points.len().div_ceil(most).max(1);
    let mut kept: Vec<_> = points.iter().rev().step_by(step).copied().collect();
    kept.reverse();
    kept
}

pub fn render(report: &Report, charts: &[Chart]) -> Html {
    let now = report.generated_at;
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { "Agent runway" }
                link rel="stylesheet" href="/app.css";
                script src="/app.js" defer {}
            }
            body {
                header {
                    h1 { "Agent runway" }
                    label.theme {
                        "Theme "
                        select #theme {
                            option value="system" { "System" }
                            option value="light" { "Light" }
                            option value="dark" { "Dark" }
                        }
                    }
                }
                p #offline .notice role="status" hidden {
                    "The service is not responding. These figures are from the last update."
                }
                main {
                    section.tiles aria-label="Summary" {
                        @for provider in &report.providers { (tile(provider, now)) }
                    }
                    @if !charts.is_empty() { (legend()) }
                    @for provider in &report.providers {
                        (section(provider, charts, now))
                    }
                }
                (explanation())
            }
        }
    }
}

fn state_class(state: State) -> &'static str {
    match state {
        State::Exhausted => "critical",
        State::RunsOut => "warning",
        State::Lasts => "good",
        State::Unknown => "unknown",
    }
}

fn tile(provider: &ProviderReport, now: DateTime<Utc>) -> Html {
    let headline = text::headline(provider, now);
    html! {
        a.tile href={ "#" (provider.provider) } {
            span.name { (provider.name) }
            strong { span class={ "dot " (state_class(headline.state)) } {} (headline.title) }
            span.detail { (headline.detail) }
        }
    }
}

fn section(provider: &ProviderReport, charts: &[Chart], now: DateTime<Utc>) -> Html {
    html! {
        section.provider id=(provider.provider) {
            div.heading {
                h2 { (provider.name) }
                @if let Some(plan) = &provider.plan { span.plan { (plan) " plan" } }
                @if let Some(checked) = provider.checked_at {
                    span.checked { "Checked " (text::ago(checked, now)) }
                }
            }
            @if let Some(problem) = text::problem(provider) {
                p.notice {
                    (problem)
                    @if !provider.limits.is_empty() { " Showing the last known figures." }
                }
            } @else if provider.stale {
                p.notice { "These figures are out of date." }
            }
            @for limit in &provider.limits {
                @let chart = charts.iter()
                    .find(|chart| chart.provider == provider.provider && chart.limit == limit.id);
                (limit_row(limit, chart, now))
            }
        }
    }
}

fn limit_row(limit: &Limit, chart: Option<&Chart>, now: DateTime<Utc>) -> Html {
    let dot = if limit.used_percent > 0.0 {
        state_class(limit.state)
    } else {
        "unused"
    };
    html! {
        article.limit {
            div.facts {
                h3 { (limit.name) }
                p.outlook {
                    span class={ "dot " (dot) } {}
                    (text::outlook(limit, now))
                }
                dl {
                    (fact(html! { "Used" }, html! { (text::percent(limit.used_percent)) }))
                    @if limit.used_percent > 0.0 {
                        (fact(html! { a href="#terms" { "Burn rate" } }, html! { (text::rate(limit.burn_rate)) }))
                        @if let Some(rate) = limit.sustainable_burn_rate {
                            (fact(html! { a href="#terms" { "Sustainable rate" } }, html! { (text::rate(Some(rate))) }))
                        }
                    }
                    @if let Some(at) = limit.runs_out_at { (fact(html! { "Runs out" }, moment(at))) }
                    @if let Some(at) = limit.resets_at.filter(|_| limit.used_percent > 0.0) {
                        (fact(html! { "Resets" }, moment(at)))
                    }
                }
            }
            @if let Some(chart) = chart { (draw(limit, chart, now)) }
        }
    }
}

fn fact(name: Html, value: Html) -> Html {
    html! { div { dt { (name) } dd { (value) } } }
}

fn moment(at: DateTime<Utc>) -> Html {
    html! {
        time datetime=(at.to_rfc3339()) {
            (at.with_timezone(&Local).format("%a %-d %b, %H:%M"))
        }
    }
}

fn draw(limit: &Limit, chart: &Chart, now: DateTime<Utc>) -> Html {
    let (Some(start), Some(reset)) = (limit.window_started_at, limit.resets_at) else {
        return html! {};
    };
    let (Some(first), Some(last)) = (chart.points.first(), chart.points.last()) else {
        return html! {};
    };
    let (start, reset) = (start.timestamp(), reset.timestamp());
    let x = |at: i64| ((at - start) as f64 / (reset - start) as f64).clamp(0.0, 1.0) * WIDTH;
    let y = |percent: f64| HEIGHT - percent.clamp(0.0, 100.0);

    let mut line = String::new();
    for (at, used) in &chart.points {
        let _ = write!(line, "{:.1},{:.1} ", x(*at), y(*used));
    }
    let area = format!("{line}{:.1},{HEIGHT} {:.1},{HEIGHT}", x(last.0), x(first.0));
    // The projection ends where the limit is reached, or at the reset.
    let end = match (limit.runs_out_at, limit.projected_percent_at_reset) {
        (Some(at), _) => Some((at.timestamp(), 100.0)),
        (None, Some(used)) if limit.state == State::Lasts => Some((reset, used)),
        _ => None,
    };
    let percent_across = |at: i64| x(at) / WIDTH * 100.0;
    let label = format!(
        "{}: {} used. {}.",
        limit.name,
        text::percent(limit.used_percent),
        text::outlook(limit, now)
    );
    let step = chart.points.len().div_ceil(TABLE_ROWS).max(1);
    html! {
        div.chart {
            div.plot tabindex="0" role="img" aria-label=(label)
                data-start=(start) data-reset=(reset)
                data-points=(serde_json::json!(chart.points))
                data-end=[end.map(|end| serde_json::json!(end).to_string())] {
                span.tick.top { "100%" }
                span.tick.middle { "50%" }
                span.tick.bottom { "0%" }
                svg viewBox={ "0 0 " (WIDTH) " " (HEIGHT) } preserveAspectRatio="none" aria-hidden="true" {
                    line.grid x1="0" x2=(WIDTH) y1="50" y2="50" {}
                    line.axis x1="0" x2=(WIDTH) y1=(HEIGHT) y2=(HEIGHT) {}
                    line.cap x1="0" x2=(WIDTH) y1="0" y2="0" {}
                    @if first.0 > start {
                        line.before x1="0" y1=(HEIGHT)
                            x2={ (format!("{:.1}", x(first.0))) } y2={ (format!("{:.1}", y(first.1))) } {}
                    }
                    polygon.area points=(area) {}
                    polyline.used points=(line.trim_end()) {}
                    @if let Some((at, used)) = end {
                        line.projected x1={ (format!("{:.1}", x(last.0))) } y1={ (format!("{:.1}", y(last.1))) }
                            x2={ (format!("{:.1}", x(at))) } y2={ (format!("{:.1}", y(used))) } {}
                    }
                }
                span.mark.now style={ "left:" (format!("{:.2}", percent_across(last.0))) "%;top:" (format!("{:.2}", y(last.1))) "%" } {}
                @if let Some(at) = limit.runs_out_at {
                    span.mark.out style={ "left:" (format!("{:.2}", percent_across(at.timestamp()))) "%;top:0%" } {}
                }
                span.crosshair hidden {}
                output.tooltip hidden {}
            }
            div.range {
                span { "Started " (moment(crate::report::time(start))) }
                span { "Resets " (moment(crate::report::time(reset))) }
            }
            details {
                summary { "Readings" }
                table {
                    thead { tr { th { "Time" } th { "Used" } } }
                    tbody {
                        @for (at, used) in chart.points.iter().rev().step_by(step) {
                            tr { td { (moment(crate::report::time(*at))) } td { (text::percent(*used)) } }
                        }
                    }
                }
            }
        }
    }
}

fn legend() -> Html {
    html! {
        ul.legend aria-label="Chart legend" {
            li { span.key.used {} "Used" }
            li { span.key.before {} "Estimated, before tracking began" }
            li { span.key.now {} "Latest reading" }
            li { span.key.projected {} "Projected at the current burn rate" }
            li { span.key.out {} "Expected to run out" }
            li { span.key.cap {} "Limit, 100%" }
        }
    }
}

fn explanation() -> Html {
    let names: Vec<_> = PROVIDERS.iter().map(|provider| provider.name).collect();
    html! {
        footer #terms {
            dl {
                div {
                    dt { "Burn rate" }
                    dd { "Share of the limit used per hour, averaged over the last day for weekly limits and the last hour for 5-hour limits." }
                }
                div {
                    dt { "Sustainable rate" }
                    dd { "The burn rate that would use up the limit exactly at its reset." }
                }
            }
            p {
                "Limits as reported by " (names.join(", ")) ". The same figures as JSON: "
                a href="/api/v1/usage" { "/api/v1/usage" }
            }
        }
    }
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
