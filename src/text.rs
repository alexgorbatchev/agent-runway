//! Wording shared by the terminal output and the dashboard.

use crate::{
    forecast::State,
    report::{Limit, ProviderReport},
};
use chrono::{DateTime, Utc};

/// `2d 4h`, `3h 20m`, `12m` or `under a minute`.
pub fn duration(seconds: i64) -> String {
    let minutes = seconds.max(0) / 60;
    let (days, hours, rest) = (minutes / 1_440, minutes / 60 % 24, minutes % 60);
    match (days, hours, rest) {
        (0, 0, 0) => "under a minute".into(),
        (0, 0, m) => format!("{m}m"),
        (0, h, 0) => format!("{h}h"),
        (0, h, m) => format!("{h}h {m}m"),
        (d, 0, _) => format!("{d}d"),
        (d, h, _) => format!("{d}d {h}h"),
    }
}

pub fn until(time: DateTime<Utc>, now: DateTime<Utc>) -> String {
    format!("in {}", duration((time - now).num_seconds()))
}

pub fn ago(time: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let seconds = (now - time).num_seconds();
    if seconds < 60 {
        "just now".into()
    } else {
        format!("{} ago", duration(seconds))
    }
}

/// Whole percents where that is precise enough, one decimal for small values.
pub fn percent(value: f64) -> String {
    if value > 0.0 && value < 0.1 {
        "<0.1%".into()
    } else if value < 10.0 && (value - value.round()).abs() >= 0.05 {
        format!("{value:.1}%")
    } else {
        format!("{value:.0}%")
    }
}

pub fn rate(value: Option<f64>) -> String {
    value.map_or_else(|| "measuring".into(), |rate| format!("{}/h", percent(rate)))
}

/// Why a provider has no limits to show.
pub fn problem(provider: &ProviderReport) -> Option<String> {
    if let Some(error) = &provider.error {
        return Some(if error.code == "provider_not_found" {
            format!("{} is not installed here.", provider.name)
        } else {
            format!("The last check failed: {}", error.message)
        });
    }
    match provider.status {
        "pending" => Some("Waiting for the first check.".into()),
        "unauthenticated" if provider.sign_in_url.is_some() => Some("Signed out.".into()),
        "unauthenticated" => Some(format!(
            "Signed out. Run `agent-auth provider login {}`.",
            provider.provider
        )),
        "unavailable" => Some("This account does not report usage limits.".into()),
        _ if provider.limits.is_empty() => Some("The provider reported no limits.".into()),
        _ => None,
    }
}

/// The prediction for one limit.
pub fn outlook(limit: &Limit, now: DateTime<Utc>) -> String {
    match (limit.state, limit.runs_out_at) {
        (State::Exhausted, _) => "Used up".into(),
        (State::RunsOut, Some(at)) => format!("Runs out {}", until(at, now)),
        (State::Lasts, _) if limit.used_percent <= 0.0 || limit.resets_at.is_none() => {
            "Not being used".into()
        }
        (State::Lasts, _) => "Lasts until reset".into(),
        _ if limit.resets_at.is_some_and(|at| at <= now) => "Reset since last check".into(),
        _ => "Measuring".into(),
    }
}

/// The share of a limit in use that will be left over when it resets, unless it runs out first.
pub fn unused_at_reset(limit: &Limit) -> Option<String> {
    limit
        .projected_unused_percent_at_reset
        .filter(|_| limit.state == State::Lasts && limit.used_percent > 0.0)
        .map(percent)
}

/// What the next reset gives back and when, such as `+40% in 6d 8h`. Absent for a limit nobody is
/// using, and when the reset is unknown or has passed.
pub fn refill(limit: &Limit, now: DateTime<Utc>) -> Option<String> {
    let at = limit
        .resets_at
        .filter(|at| *at > now && limit.used_percent > 0.0)?;
    Some(format!(
        "+{} {}",
        percent(limit.used_percent),
        until(at, now)
    ))
}

/// How the use so far compares with even use, such as `11% ahead of pace`. Absent for a limit
/// nobody is using, and for one whose window is not known.
pub fn pace(limit: &Limit) -> Option<String> {
    pace_with(limit, "ahead of pace", "under pace")
}

/// The same for a table column, such as `11% ahead`.
pub fn short_pace(limit: &Limit) -> Option<String> {
    pace_with(limit, "ahead", "under")
}

fn pace_with(limit: &Limit, ahead: &str, under: &str) -> Option<String> {
    let difference = limit
        .pace_difference_percent
        .filter(|_| limit.used_percent > 0.0)?;
    // Providers round to whole percents, so a smaller difference says nothing.
    Some(if difference.abs() < 1.0 {
        "On pace".into()
    } else {
        let side = if difference > 0.0 { ahead } else { under };
        format!("{:.0}% {side}", difference.abs())
    })
}

/// The answer for a whole provider: what happens first, and to which limit.
#[derive(Debug, Eq, PartialEq)]
pub struct Headline {
    pub state: State,
    pub title: String,
    pub detail: String,
    pub before_reset: Option<String>,
}

pub fn headline(provider: &ProviderReport, now: DateTime<Utc>) -> Headline {
    let of = |state| {
        provider
            .limits
            .iter()
            .filter(move |limit| limit.state == state)
    };
    let projected = |limit: &&Limit| {
        limit
            .projected_percent_at_reset
            .unwrap_or(limit.used_percent)
    };
    if let Some(limit) = of(State::Exhausted).max_by_key(|limit| limit.resets_at) {
        let reset = limit
            .resets_at
            .map_or_else(String::new, |at| format!(", resets {}", until(at, now)));
        return Headline {
            state: State::Exhausted,
            title: "Used up".into(),
            detail: format!("{}{reset}", limit.name),
            before_reset: None,
        };
    }
    if let Some(limit) = of(State::RunsOut).min_by_key(|limit| limit.runs_out_at) {
        return Headline {
            state: State::RunsOut,
            title: outlook(limit, now),
            detail: match limit.resets_at {
                Some(at) => format!("{}, resets {}", limit.name, until(at, now)),
                None => limit.name.clone(),
            },
            before_reset: limit
                .resets_at
                .zip(limit.runs_out_at)
                .filter(|(reset, run_out)| reset > run_out)
                .map(|(reset, run_out)| {
                    format!("{} before reset", duration((reset - run_out).num_seconds()))
                }),
        };
    }
    if let Some(limit) = of(State::Lasts).max_by(|a, b| projected(a).total_cmp(&projected(b))) {
        return Headline {
            state: State::Lasts,
            title: "Lasts until reset".into(),
            detail: match unused_at_reset(limit) {
                _ if limit.used_percent <= 0.0 => "No limit is being used".into(),
                Some(unused) => format!("{}, {unused} unused at reset", limit.name),
                None => limit.name.clone(),
            },
            before_reset: None,
        };
    }
    Headline {
        state: State::Unknown,
        title: if provider.limits.is_empty() {
            "No data"
        } else {
            "Measuring"
        }
        .into(),
        detail: problem(provider).unwrap_or_else(|| "The burn rate needs more readings".into()),
        before_reset: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::time;

    #[test]
    fn durations_keep_two_units() {
        for (seconds, expected) in [
            (-5, "under a minute"),
            (59, "under a minute"),
            (720, "12m"),
            (7_200, "2h"),
            (12_000, "3h 20m"),
            (86_400, "1d"),
            (187_200, "2d 4h"),
        ] {
            assert_eq!(duration(seconds), expected);
        }
        assert_eq!(until(time(720), time(0)), "in 12m");
        assert_eq!(ago(time(0), time(30)), "just now");
        assert_eq!(ago(time(0), time(720)), "12m ago");
    }

    #[test]
    fn percentages_are_rounded_for_reading() {
        for (value, expected) in [
            (0.0, "0%"),
            (0.02, "<0.1%"),
            (0.94, "0.9%"),
            (2.0, "2%"),
            (24.4, "24%"),
            (100.0, "100%"),
        ] {
            assert_eq!(percent(value), expected);
        }
        assert_eq!(rate(None), "measuring");
        assert_eq!(rate(Some(1.25)), "1.2%/h");
    }

    fn provider() -> ProviderReport {
        ProviderReport {
            provider: "codex",
            name: "Codex",
            status: "pending",
            plan: None,
            checked_at: None,
            stale: false,
            error: None,
            first_to_run_out: None,
            runs_out_at: None,
            limits: Vec::new(),
            extra_usage: None,
            sign_in_url: None,
        }
    }

    fn limit(state: State, resets_at: Option<i64>) -> Limit {
        Limit {
            id: "x".into(),
            name: "X".into(),
            window: None,
            used_percent: 50.0,
            remaining_percent: 50.0,
            window_started_at: None,
            resets_at: resets_at.map(time),
            state,
            runs_out_at: Some(time(7_200)),
            burn_rate: None,
            burn_rate_hours: 24.0,
            average_burn_rate: None,
            sustainable_burn_rate: None,
            even_pace_percent: None,
            pace_difference_percent: None,
            projected_percent_at_reset: None,
            projected_unused_percent_at_reset: None,
        }
    }

    #[test]
    fn outlooks_name_what_happens_next() {
        for (state, reset, expected) in [
            (State::Exhausted, Some(9_000), "Used up"),
            (State::RunsOut, Some(9_000), "Runs out in 2h"),
            (State::Lasts, Some(9_000), "Lasts until reset"),
            (State::Lasts, None, "Not being used"),
            (State::Unknown, Some(0), "Reset since last check"),
            (State::Unknown, None, "Measuring"),
        ] {
            assert_eq!(outlook(&limit(state, reset), time(0)), expected);
        }
    }

    #[test]
    fn unused_share_is_shown_only_for_limits_in_use_that_last() {
        let mut limit = limit(State::Lasts, Some(9_000));
        assert_eq!(unused_at_reset(&limit), None);
        limit.projected_unused_percent_at_reset = Some(24.7);
        assert_eq!(unused_at_reset(&limit).as_deref(), Some("25%"));
        limit.state = State::RunsOut;
        assert_eq!(unused_at_reset(&limit), None);
        limit.state = State::Lasts;
        limit.used_percent = 0.0;
        assert_eq!(unused_at_reset(&limit), None);
    }

    #[test]
    fn refill_names_the_share_and_the_wait() {
        let mut limit = limit(State::Lasts, Some(9_000));
        assert_eq!(refill(&limit, time(0)).as_deref(), Some("+50% in 2h 30m"));
        assert_eq!(refill(&limit, time(9_000)), None);
        limit.used_percent = 0.0;
        assert_eq!(refill(&limit, time(0)), None);
        limit.used_percent = 50.0;
        limit.resets_at = None;
        assert_eq!(refill(&limit, time(0)), None);
    }

    #[test]
    fn pace_names_the_side_and_the_distance() {
        let mut limit = limit(State::Lasts, Some(9_000));
        assert_eq!(pace(&limit), None);
        for (difference, long, short) in [
            (11.4, "11% ahead of pace", "11% ahead"),
            (1.0, "1% ahead of pace", "1% ahead"),
            (0.9, "On pace", "On pace"),
            (-0.9, "On pace", "On pace"),
            (-14.6, "15% under pace", "15% under"),
        ] {
            limit.pace_difference_percent = Some(difference);
            assert_eq!(pace(&limit).as_deref(), Some(long));
            assert_eq!(short_pace(&limit).as_deref(), Some(short));
        }
        limit.used_percent = 0.0;
        assert_eq!(pace(&limit), None);
    }

    #[test]
    fn headlines_name_the_most_pressing_limit() {
        let mut provider = provider();
        let now = time(0);
        let title = |provider: &ProviderReport| headline(provider, now).title;
        assert_eq!(title(&provider), "No data");
        provider.limits.push(limit(State::Unknown, Some(9_000)));
        assert_eq!(title(&provider), "Measuring");

        let mut unused = limit(State::Lasts, None);
        unused.used_percent = 0.0;
        provider.limits.push(unused);
        assert_eq!(headline(&provider, now).detail, "No limit is being used");
        let mut busy = limit(State::Lasts, Some(9_000));
        busy.projected_percent_at_reset = Some(81.0);
        provider.limits.push(busy);
        assert_eq!(headline(&provider, now).detail, "X");
        provider.limits[2].projected_unused_percent_at_reset = Some(19.0);
        assert_eq!(headline(&provider, now).detail, "X, 19% unused at reset");

        provider.limits.push(limit(State::RunsOut, None));
        assert_eq!(headline(&provider, now).detail, "X");
        assert_eq!(headline(&provider, now).before_reset, None);
        let mut sooner = limit(State::RunsOut, Some(9_000));
        sooner.runs_out_at = Some(time(3_600));
        provider.limits.push(sooner);
        assert_eq!(title(&provider), "Runs out in 1h");
        assert_eq!(headline(&provider, now).detail, "X, resets in 2h 30m");
        assert_eq!(
            headline(&provider, now).before_reset.as_deref(),
            Some("1h 30m before reset")
        );

        provider.limits.push(limit(State::Exhausted, Some(9_000)));
        assert_eq!(title(&provider), "Used up");
        assert_eq!(headline(&provider, now).before_reset, None);
    }

    #[test]
    fn problems_explain_missing_limits() {
        let mut provider = provider();
        assert!(problem(&provider).unwrap().contains("first check"));
        provider.status = "unauthenticated";
        assert!(problem(&provider).unwrap().contains("provider login codex"));
        provider.sign_in_url = Some("https://hub.example".into());
        assert_eq!(problem(&provider).unwrap(), "Signed out.");
        provider.status = "unavailable";
        assert!(problem(&provider).unwrap().contains("does not report"));
        provider.status = "available";
        assert!(problem(&provider).unwrap().contains("no limits"));
        provider.limits.push(limit(State::Lasts, None));
        assert_eq!(problem(&provider), None);
    }
}
