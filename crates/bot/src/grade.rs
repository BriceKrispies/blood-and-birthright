//! Offline grading. It reads a finished run folder and checks the outcome against the event trace and the files
//! that were written. It never runs the game and the bot's decision loop never reads its output.

use crate::Res;
use serde_json::{Value, json};
use std::path::Path;

pub fn grade(dir: &Path) -> Res<(bool, Value)> {
    let outcome: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("outcome.json"))?)?;
    let trace_text = std::fs::read_to_string(dir.join("trace.jsonl"))?;
    let events: Vec<Value> = trace_text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?;
    let mut checks: Vec<Value> = Vec::new();
    let mut check = |name: &str, ok: bool, detail: String| {
        checks.push(json!({"check": name, "ok": ok, "detail": detail}))
    };

    let kinds = |k: &str| events.iter().filter(|e| e["kind"] == k).count();
    let status = outcome["status"].as_str().unwrap_or("");
    check("outcome_present", !status.is_empty(), format!("status={status}"));

    let times: Vec<u64> = events.iter().filter_map(|e| e["t_ms"].as_u64()).collect();
    check(
        "trace_timestamps_ordered",
        times.windows(2).all(|w| w[0] <= w[1]) && !times.is_empty(),
        format!("{} events", times.len()),
    );

    let decisions = kinds("decision");
    let decision_pictures = std::fs::read_dir(dir.join("decisions"))
        .map(|d| d.flatten().count())
        .unwrap_or(0);
    check(
        "decision_frames_match_decisions",
        decisions == decision_pictures,
        format!("{decisions} decisions, {decision_pictures} frames"),
    );

    let video_bytes = outcome["video_bytes"].as_u64().unwrap_or(0);
    let video_frames = outcome["video_frames"].as_u64().unwrap_or(0);
    check(
        "video_written_when_frames_seen",
        video_frames == 0 || video_bytes > 0,
        format!("{video_frames} frames, {video_bytes} bytes"),
    );

    if outcome["scenario"] == "opening" && status == "success" {
        check(
            "letter_confirmed_by_ocr",
            kinds("letter_text_confirmed") == 1,
            format!("{}", kinds("letter_text_confirmed")),
        );
        check(
            "returned_to_street",
            kinds("returned_to_street") == 1,
            format!("{}", kinds("returned_to_street")),
        );
        check(
            "card_was_tapped",
            decisions >= 3,
            format!("{decisions} decisions"),
        );
    }
    if outcome["scenario"] == "defeat" && status == "success" {
        for kind in [
            "vote_lost",
            "lands_kept_after_defeat",
            "heir_page",
            "heard_holt",
            "chronicle",
            "credits_shown",
            "returned_to_title",
        ] {
            check(kind, kinds(kind) >= 1, format!("{}", kinds(kind)));
        }
        check(
            "opposition_matters_answered",
            kinds("matter_answered") >= 1,
            format!("{}", kinds("matter_answered")),
        );
    }
    let goals = match outcome["scenario"].as_str() {
        Some("bargain") => Some((5, ["council_won", "tolls_reopened", "bridge_figures"])),
        Some("family") => Some((6, ["council_won", "reserve_funded", "first_winter"])),
        _ => None,
    };
    if let Some((count, own)) = goals.filter(|_| status == "success") {
        check(
            "every_goal_met",
            kinds("goal_met") == count,
            format!("{} of {count}", kinds("goal_met")),
        );
        for kind in own.into_iter().chain([
            "heir_page",
            "heard_holt",
            "chronicle",
            "credits_shown",
            "returned_to_title",
        ]) {
            check(kind, kinds(kind) >= 1, format!("{}", kinds(kind)));
        }
    }
    if outcome["scenario"] == "bargain" && status == "success" {
        let strides = events
            .iter()
            .filter(|e| e["kind"] == "walked" && e["data"]["strides"].as_u64() > Some(0))
            .count();
        let reached = events
            .iter()
            .filter(|e| e["kind"] == "walked" && e["data"]["reached"] == true)
            .count();
        check(
            "went_on_foot",
            strides >= 2 && reached >= 1,
            format!("{strides} stretches walked with keys and mouse, {reached} ending at the person"),
        );
        check(
            "contact_sheet",
            dir.join("key-moments.jpg").is_file(),
            "key-moments.jpg".into(),
        );
    }
    if outcome["scenario"] == "family" && status == "success" {
        check(
            "no_hunger_in_the_first_winter",
            events
                .iter()
                .any(|e| e["kind"] == "first_winter" && e["data"]["hungry"] == false),
            "read on the page between the seasons".into(),
        );
    }
    if status == "success" {
        let stuck = kinds("stuck");
        check(
            "no_unrecovered_stuck_state",
            stuck == 0,
            format!("{stuck} stuck notes"),
        );
    }
    let all_ok = checks.iter().all(|c| c["ok"] == true);
    let pass = all_ok && status == "success";
    let report = json!({
        "grade": if pass { "pass" } else { "fail" },
        "outcome_status": status,
        "outcome_reason": outcome["reason"],
        "checks": checks,
    });
    Ok((pass, report))
}
