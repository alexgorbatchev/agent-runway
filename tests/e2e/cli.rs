use crate::world::{DAY, HOUR, World, failure, now, ok, rfc3339};
use serde_json::json;
use std::fs;

#[test]
fn shows_when_each_provider_runs_out() {
    let world = World::new();
    let text = ok(&world.run(&["usage", "show"]));
    // Two of seven days gone with 60% used: 1.25% an hour leaves 32 hours.
    assert!(
        text.contains("Codex: Runs out in 1d 7h") || text.contains("Codex: Runs out in 1d 8h"),
        "{text}"
    );
    assert!(text.contains("60%"), "{text}");
    assert!(text.contains("1.2%/h"), "{text}");
    assert!(
        text.contains("Claude: Lasts until reset (5-hour limit, 88% unused at reset)"),
        "{text}"
    );
    assert!(
        text.contains("Antigravity: No data. Antigravity is not installed here."),
        "{text}"
    );

    let report = world.json(&["usage", "show", "--json"]);
    assert_eq!(report["schema_version"], 1);
    let codex = &report["providers"][0];
    assert_eq!(codex["first_to_run_out"], "codex-weekly");
    assert_eq!(codex["runs_out_at"], codex["limits"][0]["runs_out_at"]);
    assert_eq!(codex["limits"][0]["state"], "runs_out");
    assert_eq!(codex["limits"][0]["projected_unused_percent_at_reset"], 0.0);
    // Even use would have reached two sevenths by now.
    let value = |key: &str| codex["limits"][0][key].as_f64().unwrap();
    let (even, difference) = (value("even_pace_percent"), value("pace_difference_percent"));
    assert!((even - 200.0 / 7.0).abs() < 0.1, "{even}");
    assert!((difference - (60.0 - even)).abs() < 0.01, "{difference}");
    assert!(text.contains("31% ahead"), "{text}");
    assert_eq!(
        report["providers"][2]["error"]["code"],
        "provider_not_found"
    );

    let lines = ok(&world.agent(&["usage", "show", "codex"]));
    assert!(
        lines.starts_with("provider:codex status:available"),
        "{lines}"
    );
    assert!(
        lines.contains("limit:codex-weekly state:runs_out used_percent:60 even_pace_percent:28.5"),
        "{lines}"
    );
    assert!(lines.contains(" pace_difference_percent:31.4"), "{lines}");
    assert!(!lines.contains("claude"), "{lines}");
    let missing = ok(&world.agent(&["usage", "show", "antigravity"]));
    assert!(missing.contains("status:error"), "{missing}");
    assert!(missing.contains("error:provider_not_found"), "{missing}");
}

#[test]
fn predicts_from_recorded_history() {
    let world = World::new();
    ok(&world.run(&["usage", "show", "codex"]));
    let (now, reset) = (now(), now() + 5 * DAY);
    // Nothing used during the last day.
    world.history(&[(now - 26 * HOUR, 0.6, reset), (now, 0.6, reset)]);
    let limit = &world.json(&["usage", "show", "codex", "--json"])["providers"][0]["limits"][0];
    assert_eq!(limit["burn_rate"], 0.0);
    assert_eq!(limit["state"], "lasts");
    assert_eq!(limit["runs_out_at"], json!(null));

    // Half of the limit in the last twelve hours.
    world.history(&[
        (now - 26 * HOUR, 0.1, reset),
        (now - 12 * HOUR, 0.1, reset),
        (now, 0.6, reset),
    ]);
    let limit = &world.json(&["usage", "show", "codex", "--json"])["providers"][0]["limits"][0];
    let rate = limit["burn_rate"].as_f64().unwrap();
    assert!((rate - 50.0 / 24.0).abs() < 0.01, "{rate}");

    let table = ok(&world.run(&["usage", "history", "codex", "--since", "7d"]));
    assert_eq!(table.matches("Weekly limit").count(), 3, "{table}");
    let lines = ok(&world.agent(&["usage", "history", "codex"]));
    assert_eq!(lines.lines().count(), 3, "{lines}");
    assert!(lines.ends_with("\t60\n"), "{lines}");
    let json = world.json(&["usage", "history", "codex", "--json"]);
    assert_eq!(json["limits"][0]["readings"][1]["used_percent"], 60.0);
    let empty = ok(&world.run(&["usage", "history", "claude"]));
    assert!(empty.starts_with("No readings since"), "{empty}");
}

#[test]
fn checks_again_only_when_figures_are_old_or_on_request() {
    let world = World::new();
    let used = |args: &[&str]| {
        let report = world.json(args);
        report["providers"][0]["limits"][0]["used_percent"]
            .as_f64()
            .unwrap()
    };
    let show = ["usage", "show", "codex", "--json"];
    assert_eq!(used(&show), 60.0);
    world.codex(70.0, now() + 5 * DAY);
    assert_eq!(used(&show), 60.0);
    assert_eq!(
        used(&["usage", "show", "codex", "--json", "--refresh"]),
        70.0
    );
    world.codex(80.0, now() + 5 * DAY);
    world.age_last_check("codex", 7 * 60);
    assert_eq!(used(&show), 80.0);
}

#[test]
fn a_failed_check_keeps_the_last_figures() {
    let world = World::new();
    ok(&world.run(&["usage", "show"]));
    fs::remove_file(world.bin().join("codex")).unwrap();
    world.age_last_check("codex", 20 * 60);
    let text = ok(&world.run(&["usage", "show", "codex"]));
    assert!(text.contains("[WARN]"), "{text}");
    assert!(text.contains("60%"), "{text}");
    assert!(text.contains("Checked 20m ago"), "{text}");
    let provider = &world.json(&["usage", "show", "codex", "--json"])["providers"][0];
    assert_eq!(provider["status"], "error");
    assert_eq!(provider["stale"], true);

    // Signing out is an answer, not a failure: the old limits no longer apply.
    fs::remove_file(world.bin().join("claude.json")).unwrap();
    let text = ok(&world.run(&["usage", "show", "claude", "--refresh"]));
    assert!(text.contains("Signed out"), "{text}");
    assert!(!text.contains("limit"), "{text}");
}

#[test]
fn reads_antigravity_from_a_named_executable() {
    let world = World::new();
    world.install("agy");
    world.write(
        "agy.json",
        &json!({"status": "SUCCESS", "command": {"data": {"groups": [{
            "name": "Gemini Models",
            "buckets": [{
                "id": "gemini-weekly", "name": "Weekly Limit Remaining", "window": "weekly",
                "remaining_fraction": 0.0, "reset_time": rfc3339(now() + 2 * HOUR + 30),
            }],
        }]}}}),
    );
    let moved = world.home().join("agy");
    fs::rename(world.bin().join("agy"), &moved).unwrap();
    fs::rename(world.bin().join("agy.json"), world.home().join("agy.json")).unwrap();
    let option = format!("antigravity={}", moved.display());
    let text = ok(&world.run(&["usage", "show", "agy", "--provider-bin", &option]));
    assert!(
        text.contains("Antigravity: Used up (Gemini weekly limit, resets in 2h)"),
        "{text}"
    );
}

#[test]
fn state_lives_where_it_is_told_to() {
    let world = World::new();
    ok(&world.run(&["usage", "show", "codex"]));
    assert!(world.state().join("history.sqlite").is_file());
    let xdg = world.home().join("xdg");
    ok(&world
        .command(&["usage", "show", "codex"])
        .env("XDG_STATE_HOME", &xdg)
        .output()
        .unwrap());
    assert!(xdg.join("agent-runway/history.sqlite").is_file());
    let named = world.home().join("named");
    ok(&world.run(&[
        "usage",
        "show",
        "codex",
        "--state-dir",
        named.to_str().unwrap(),
    ]));
    assert!(named.join("history.sqlite").is_file());

    fs::write(world.home().join("file"), "").unwrap();
    let error = failure(&world.run(&[
        "usage",
        "show",
        "--state-dir",
        world.home().join("file").to_str().unwrap(),
    ]));
    assert!(
        error.contains("[ERROR] could not open the usage history in ~/file"),
        "{error}"
    );
}

#[test]
fn explains_wrong_arguments() {
    let world = World::new();
    for args in [
        &["usage"][..],
        &["usage", "show", "gemini"],
        &["usage", "history", "codex", "--since", "yesterday"],
        &["service", "run", "--interval", "0"],
        &["service", "run", "--listen", "nowhere"],
        &["service", "run", "--sign-in-url", "javascript:alert(1)"],
        &["service", "run", "--sign-in-url", "hub.example"],
        &["service", "run", "--trusted-user-header", "not a header"],
        &["unknown"],
    ] {
        let output = world.run(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
    }
    for args in [
        &["usage", "show", "--provider-bin", "codex"][..],
        &["service", "run", "--listen", "0.0.0.0:0"],
        &["service", "install", "--listen", "0.0.0.0:0"],
    ] {
        assert!(failure(&world.run(args)).starts_with("[ERROR]"), "{args:?}");
        assert!(failure(&world.agent(args)).starts_with("ERR:"), "{args:?}");
    }
    assert!(ok(&world.run(&["--help"])).contains("usage"));
    assert_eq!(
        ok(&world.run(&["--version"])).trim(),
        format!("agent-runway {}", env!("CARGO_PKG_VERSION"))
    );
    assert!(ok(&world.run(&["completion", "zsh"])).contains("#compdef agent-runway"));
    ok(&world.run(&["__noop-opener", "https://example.com"]));
}

#[test]
fn stops_quietly_when_the_reader_leaves() {
    let world = World::new();
    ok(&world.run(&["usage", "show"]));
    let mut child = world
        .command(&["usage", "show"])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[test]
fn prints_the_same_skill_instructions_in_both_modes() {
    let world = World::new();
    let text = ok(&world.run(&["skill"]));
    assert!(text.contains("npx skills add alexgorbatchev/agent-runway --skill agent-runway"));
    assert_eq!(text, ok(&world.agent(&["skill"])));
    assert_eq!(world.run(&["skill", "extra"]).status.code(), Some(2));
    for args in [
        &["--help"][..],
        &["usage", "show", "--help"],
        &["help", "service"],
    ] {
        assert!(
            ok(&world.agent(args)).starts_with("ALERT: Agents must read"),
            "{args:?}"
        );
    }
}
