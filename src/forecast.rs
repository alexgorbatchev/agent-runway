//! Burn rate and run-out prediction for one usage limit.
//!
//! Providers report how much of a limit is used, usually rounded to a whole percent, and when it
//! resets. Everything here is derived from a series of those readings.

use serde::Serialize;

const HOUR: i64 = 3_600;
const DAY: i64 = 24 * HOUR;
/// A reset time that moves by less than this is the same window reported with jitter.
const RESET_TOLERANCE: i64 = 15 * 60;
/// Usage is reported in whole percents, so a smaller drop is noise.
const DROP_TOLERANCE: f64 = 0.005;
const FULL: f64 = 0.999_5;

/// One reading of a limit. Times are Unix seconds and `used` is a fraction from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub at: i64,
    pub used: f64,
    pub reset_at: Option<i64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// The limit is used up now.
    Exhausted,
    /// At the current burn rate the limit runs out before it resets.
    RunsOut,
    /// At the current burn rate the limit resets first.
    Lasts,
    /// There is not enough history, or the window has reset since the last reading.
    Unknown,
}

/// Rates are fractions of the limit per hour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Forecast {
    pub state: State,
    pub window_started_at: Option<i64>,
    /// Consumption over the recent past, the rate the prediction uses.
    pub burn_rate: Option<f64>,
    /// Consumption since the window started.
    pub average_rate: Option<f64>,
    /// The rate that would use up exactly what is left by the reset.
    pub sustainable_rate: Option<f64>,
    /// Use at the last reading if the limit were used evenly from the window's start to its reset.
    pub even_use: Option<f64>,
    pub runs_out_at: Option<i64>,
    /// Expected use at the reset. Above 1 when demand exceeds the limit.
    pub used_at_reset: Option<f64>,
}

/// Length in seconds of a window named by agent-auth: `5h`, `weekly`, `daily`, `30d` or `90m`.
pub fn window_seconds(name: &str) -> Option<i64> {
    match name {
        "daily" => return Some(DAY),
        "weekly" => return Some(7 * DAY),
        _ => {}
    }
    let unit = match name.chars().last()? {
        'm' => 60,
        'h' => HOUR,
        'd' => DAY,
        _ => return None,
    };
    let count: i64 = name[..name.len() - 1].parse().ok()?;
    count.checked_mul(unit).filter(|seconds| *seconds > 0)
}

/// How far back the burn rate looks: a day for a weekly limit, so nights count as well as working
/// hours, and an hour for a five-hour limit.
pub fn lookback_seconds(window: Option<i64>) -> i64 {
    window.map_or(DAY, |window| (window / 7).clamp(HOUR, DAY))
}

/// The part of `samples` that belongs to the same window as the last one.
pub fn current_window(samples: &[Sample]) -> &[Sample] {
    let start = samples
        .windows(2)
        .rposition(|pair| is_reset(pair[0], pair[1]))
        .map_or(0, |index| index + 1);
    &samples[start..]
}

fn is_reset(before: Sample, after: Sample) -> bool {
    let dropped = after.used < before.used - DROP_TOLERANCE;
    match (before.reset_at, after.reset_at) {
        (Some(reset), _) if reset <= after.at => true,
        // An untouched window can report a reset time that slides along with the clock.
        (Some(old), Some(new)) => {
            (new - old).abs() > RESET_TOLERANCE && (before.used > 0.0 || dropped)
        }
        _ => dropped,
    }
}

/// Predict from readings in time order. `now` is the present, which may be later than the last
/// reading. Returns `None` without readings.
pub fn forecast(samples: &[Sample], window: Option<i64>, now: i64) -> Option<Forecast> {
    let last = *samples.last()?;
    let current = current_window(samples);
    let lookback = lookback_seconds(window);
    // A shorter span would turn one rounding step into an alarming rate.
    let shortest = lookback / 4;
    let started = window
        .zip(last.reset_at)
        .map(|(window, reset)| reset - window)
        .filter(|start| *start <= last.at);

    let rate_since = |from: i64| {
        if last.used <= 0.0 {
            return Some(0.0);
        }
        let (from, used) = used_at(current, started, from);
        let span = last.at - from;
        if span < shortest && started.is_none() {
            return None;
        }
        let hours = span.max(shortest) as f64 / HOUR as f64;
        Some((last.used - used).max(0.0) / hours)
    };
    let recent = (last.at - lookback).max(started.unwrap_or(i64::MIN));
    let mut result = Forecast {
        state: State::Unknown,
        window_started_at: started,
        burn_rate: rate_since(recent),
        average_rate: started.and_then(rate_since),
        sustainable_rate: None,
        even_use: None,
        runs_out_at: None,
        used_at_reset: None,
    };
    if last.reset_at.is_some_and(|reset| reset <= now) {
        return Some(result);
    }

    let left = (1.0 - last.used).max(0.0);
    let hours_to_reset = last
        .reset_at
        .map(|reset| (reset - last.at) as f64 / HOUR as f64);
    result.sustainable_rate = hours_to_reset.map(|hours| left / hours);
    result.even_use = started
        .zip(last.reset_at)
        .map(|(start, reset)| (last.at - start) as f64 / (reset - start) as f64);
    if last.used >= FULL {
        result.state = State::Exhausted;
        result.used_at_reset = last.reset_at.map(|_| last.used);
        return Some(result);
    }
    let Some(rate) = result.burn_rate else {
        return Some(result);
    };
    result.used_at_reset = hours_to_reset.map(|hours| last.used + rate * hours);
    result.state = State::Lasts;
    if rate > 0.0 {
        let runs_out = last
            .at
            .saturating_add((left / rate * HOUR as f64).round() as i64);
        if runs_out <= now {
            // The reading is too old to say what happened since.
            result.state = State::Unknown;
        } else if last.reset_at.is_none_or(|reset| runs_out < reset) {
            result.state = State::RunsOut;
            result.runs_out_at = Some(runs_out);
        }
    }
    Some(result)
}

/// Use at `at`, interpolated between readings. A window starts empty, so its start serves as a
/// reading when nothing was recorded then. Before the first known point, returns that point.
fn used_at(samples: &[Sample], started: Option<i64>, at: i64) -> (i64, f64) {
    let start = started
        .filter(|start| samples.first().is_some_and(|first| *start < first.at))
        .map(|start| (start, 0.0));
    let points = start
        .into_iter()
        .chain(samples.iter().map(|sample| (sample.at, sample.used)));
    let mut before: Option<(i64, f64)> = None;
    for (time, used) in points {
        if time >= at {
            return match before {
                Some((earlier, base)) if time > earlier => {
                    let share = (at - earlier) as f64 / (time - earlier) as f64;
                    (at, base + (used - base) * share)
                }
                _ => (time, used),
            };
        }
        before = Some((time, used));
    }
    before.unwrap_or((at, 0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_800_000_000;
    const WEEK: i64 = 7 * DAY;

    fn sample(at: i64, used: f64, reset_at: i64) -> Sample {
        Sample {
            at,
            used,
            reset_at: Some(reset_at),
        }
    }

    fn close(actual: Option<f64>, expected: f64) {
        let actual = actual.expect("a value");
        assert!(
            (actual - expected).abs() < 1e-6,
            "{actual} is not {expected}"
        );
    }

    #[test]
    fn names_windows_the_way_agent_auth_does() {
        for (name, expected) in [
            ("5h", Some(5 * HOUR)),
            ("daily", Some(DAY)),
            ("weekly", Some(WEEK)),
            ("30d", Some(30 * DAY)),
            ("90m", Some(90 * 60)),
            ("0h", None),
            ("primary", None),
            ("", None),
            ("é", None),
        ] {
            assert_eq!(window_seconds(name), expected, "{name}");
        }
        assert_eq!(lookback_seconds(Some(5 * HOUR)), HOUR);
        assert_eq!(lookback_seconds(Some(WEEK)), DAY);
        assert_eq!(lookback_seconds(Some(30 * DAY)), DAY);
        assert_eq!(lookback_seconds(None), DAY);
    }

    #[test]
    fn predicts_from_the_window_average_after_a_single_reading() {
        // Two days into a weekly window with 60% used: 1.25% an hour, 32 hours left.
        let reset = NOW + 5 * DAY;
        let result = forecast(&[sample(NOW, 0.6, reset)], Some(WEEK), NOW).unwrap();
        close(result.burn_rate, 0.0125);
        close(result.average_rate, 0.0125);
        close(result.sustainable_rate, 0.4 / 120.0);
        close(result.used_at_reset, 0.6 + 0.0125 * 120.0);
        close(result.even_use, 2.0 / 7.0);
        assert_eq!(result.state, State::RunsOut);
        assert_eq!(result.runs_out_at, Some(NOW + 32 * HOUR));
        assert_eq!(result.window_started_at, Some(NOW - 2 * DAY));
    }

    #[test]
    fn recent_consumption_outweighs_a_slow_start() {
        let reset = NOW + 4 * HOUR;
        let samples = [
            sample(NOW - HOUR, 0.0, reset),
            sample(NOW - HOUR / 2, 0.2, reset),
            sample(NOW, 0.4, reset),
        ];
        let result = forecast(&samples, Some(5 * HOUR), NOW).unwrap();
        close(result.burn_rate, 0.4);
        assert_eq!(result.runs_out_at, Some(NOW + 90 * 60));

        // The same window after a busy start and an idle last hour.
        let samples = [
            sample(NOW - 2 * HOUR, 0.4, NOW + 2 * HOUR),
            sample(NOW, 0.4, NOW + 2 * HOUR),
        ];
        let result = forecast(&samples, Some(5 * HOUR), NOW).unwrap();
        close(result.burn_rate, 0.0);
        close(result.average_rate, 0.4 / 3.0);
        close(result.used_at_reset, 0.4);
        assert_eq!(result.state, State::Lasts);
        assert_eq!(result.runs_out_at, None);
    }

    #[test]
    fn one_rounding_step_in_a_new_window_is_not_an_alarm() {
        let reset = NOW + 5 * HOUR - 60;
        let result = forecast(&[sample(NOW, 0.01, reset)], Some(5 * HOUR), NOW).unwrap();
        close(result.burn_rate, 0.04);
        assert_eq!(result.state, State::Lasts);
    }

    #[test]
    fn a_reset_starts_a_new_history() {
        let old = NOW - HOUR;
        let new = old + 5 * HOUR;
        // The old window passed its reset time, even though more is used now than before.
        let passed = [sample(NOW - 2 * HOUR, 0.1, old), sample(NOW, 0.3, new)];
        assert_eq!(current_window(&passed), &passed[1..]);
        close(
            forecast(&passed, Some(5 * HOUR), NOW).unwrap().burn_rate,
            0.3,
        );

        // The provider reset the limit early, or another account signed in.
        let early = [
            sample(NOW - HOUR, 0.8, NOW + DAY),
            sample(NOW, 0.9, NOW + 6 * DAY),
        ];
        assert_eq!(current_window(&early), &early[1..]);

        // Jitter, a correction and an untouched sliding window stay in one history.
        let same = [
            sample(NOW - 3 * HOUR, 0.0, NOW + 2 * HOUR),
            sample(NOW - 2 * HOUR, 0.0, NOW + 3 * HOUR),
            sample(NOW - HOUR, 0.12, NOW + 3 * HOUR + 20),
            sample(NOW, 0.11, NOW + 3 * HOUR),
        ];
        assert_eq!(current_window(&same).len(), 4);
    }

    #[test]
    fn works_without_a_reset_time() {
        let at = |at, used| Sample {
            at,
            used,
            reset_at: None,
        };
        let unused = forecast(&[at(NOW, 0.0)], Some(WEEK), NOW).unwrap();
        assert_eq!(unused.state, State::Lasts);
        close(unused.burn_rate, 0.0);

        let single = forecast(&[at(NOW, 0.5)], None, NOW).unwrap();
        assert_eq!(single.state, State::Unknown);
        assert_eq!(single.burn_rate, None);

        let samples = [
            at(NOW - 20 * HOUR, 0.9),
            at(NOW - 10 * HOUR, 0.2),
            at(NOW, 0.4),
        ];
        let result = forecast(&samples, None, NOW).unwrap();
        close(result.burn_rate, 0.02);
        assert_eq!(result.state, State::RunsOut);
        assert_eq!(result.runs_out_at, Some(NOW + 30 * HOUR));
        assert_eq!(result.sustainable_rate, None);
        assert_eq!(result.even_use, None);
        assert_eq!(result.used_at_reset, None);
    }

    #[test]
    fn reports_used_up_and_outdated_limits() {
        let reset = NOW + HOUR;
        let full = forecast(&[sample(NOW, 1.0, reset)], Some(5 * HOUR), NOW).unwrap();
        assert_eq!(full.state, State::Exhausted);
        assert_eq!(full.runs_out_at, None);
        close(full.sustainable_rate, 0.0);
        close(full.even_use, 0.8);

        let outdated = forecast(&[sample(NOW, 1.0, reset)], Some(5 * HOUR), reset).unwrap();
        assert_eq!(outdated.state, State::Unknown);
        assert_eq!(outdated.used_at_reset, None);
        assert_eq!(outdated.even_use, None);

        // Even use belongs to the reading, not to the present.
        let old = forecast(&[sample(NOW, 0.5, reset)], Some(5 * HOUR), NOW + HOUR / 2).unwrap();
        close(old.even_use, 0.8);

        let overdue = forecast(&[sample(NOW, 0.9, NOW + DAY)], Some(WEEK), NOW + 20 * HOUR);
        assert_eq!(overdue.unwrap().state, State::Unknown);

        assert_eq!(forecast(&[], None, NOW), None);
    }

    #[test]
    fn interpolates_use_between_readings() {
        let samples = [sample(100, 0.2, 1_000), sample(200, 0.4, 1_000)];
        assert_eq!(used_at(&samples, Some(0), 50), (50, 0.1));
        assert_eq!(used_at(&samples, None, 50), (100, 0.2));
        assert_eq!(used_at(&samples, None, 200), (200, 0.4));
        assert_eq!(used_at(&samples, None, 300), (200, 0.4));
        assert_eq!(used_at(&[], None, 300), (300, 0.0));
    }
}
