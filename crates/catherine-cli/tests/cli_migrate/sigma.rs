//! The Σ direction's acceptance tests (openspec change
//! `add-sigma-pi-migration`, tasks 1.1–1.2): the fan-out fixture pins the
//! two target-side findings — one `undelivered_target_row` for the
//! target row no source row delivers, exactly one `duplicated_source_row`
//! for the source row reaching three targets, naming the source and all
//! three targets — plus the lost-data exit (8) and the summary counts.
//! The default (no `--direction`) run on the same fixture is the Δ
//! migration it always was, byte-identical with the explicit
//! `--direction delta` spelling; an unknown direction (including `pi`,
//! a later ticket's surface) is the labeled error path, exit 1.

use super::common::{code, envelope, lost, stderr, stdout, try_run};
use std::error::Error;

/// The Σ fan-out fixture: `Config` (four rows, the target skeleton) and
/// `Repo` (two rows) both map to the target's `Config`; `Repo#0` reaches
/// `Config#0/#1/#2` through `pin1/pin2/pin3` and `Repo#1` reaches only
/// `Config#0`. `Config#3` is reached by nothing.
const FANOUT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/migrate_sigma_fanout.ct.json"
);

#[test]
fn sigma_reports_the_undelivered_row_and_the_single_fanout_finding() -> Result<(), Box<dyn Error>> {
    let out = try_run(&["migrate", FANOUT, "--direction", "sigma", "--json"])?;
    assert_eq!(code(&out), 8, "an undelivered target row is lost data");

    let v = envelope("stdout", &stdout(&out))?;
    sigma_payload_is_the_union(&v)?;
    let lost = lost(&v);
    assert_eq!(lost.len(), 2, "one undelivered target row + one fan-out");

    assert_eq!(
        lost[0],
        serde_json::json!({
            "label": "executed",
            "kind": "undelivered_target_row",
            "witness": {"object": "Config", "row": 3}
        }),
        "the target row no source row reaches, named"
    );
    assert_eq!(
        lost[1],
        serde_json::json!({
            "label": "executed",
            "kind": "duplicated_source_row",
            "witness": {
                "object": "Repo",
                "row": 0,
                "targets": [
                    {"object": "Config", "row": 0},
                    {"object": "Config", "row": 1},
                    {"object": "Config", "row": 2}
                ]
            }
        }),
        "the fanning-out source row, once, naming all three targets"
    );
    Ok(())
}

/// The Σ payload IS the union (CORR-003): the target row set is the
/// reached images (`Config#3`, reached by nothing, is out of it and
/// reported), and the correspondence is Σ's own, not Δ's — Δ on the
/// same fixture keeps all four rows and maps `Config#1` to itself.
fn sigma_payload_is_the_union(v: &serde_json::Value) -> Result<(), Box<dyn Error>> {
    let delta = try_run(&["migrate", FANOUT, "--json"])?;
    let delta_v = envelope("stdout", &stdout(&delta))?;
    assert_eq!(
        delta_v["data"]["rows"],
        serde_json::json!({"Config": 4}),
        "Δ keeps every base row"
    );
    assert_eq!(
        delta_v["data"]["row_map"],
        serde_json::json!({"Config": {"0": 0, "1": 0, "2": 2, "3": 3}}),
        "Δ's correspondence, verbatim"
    );
    assert_eq!(
        v["data"]["rows"],
        serde_json::json!({"Config": 3}),
        "Σ's row set is the union of the reached images"
    );
    assert_eq!(
        v["data"]["row_map"],
        serde_json::json!({"Config": {"0": 0, "1": 0, "2": 2}}),
        "Σ's correspondence: the undelivered row has no image"
    );
    Ok(())
}

#[test]
fn sigma_human_lines_print_both_counts() -> Result<(), Box<dyn Error>> {
    let out = try_run(&["migrate", FANOUT, "--direction", "sigma"])?;
    let text = stdout(&out);
    assert!(
        text.contains("1 undelivered target row(s)") && text.contains("1 duplicated source row(s)"),
        "the summary prints both Σ counts: {text}"
    );
    assert!(
        text.contains("duplicated-source-row: Repo#0"),
        "the human line names the fanning-out source row: {text}"
    );
    assert!(
        text.contains("undelivered-target-row: Config#3"),
        "the human line names the undelivered target row: {text}"
    );
    Ok(())
}

/// The default (no flag) run is the Δ migration — lossless here — and
/// the explicit `--direction delta` spelling is byte-identical with it.
#[test]
fn the_default_run_is_delta_and_explicit_delta_matches_byte_for_byte() -> Result<(), Box<dyn Error>>
{
    let default = try_run(&["migrate", FANOUT, "--json"])?;
    assert_eq!(code(&default), 0, "Δ on the fan-out fixture is lossless");
    let explicit = try_run(&["migrate", FANOUT, "--direction", "delta", "--json"])?;
    assert_eq!(
        stdout(&default),
        stdout(&explicit),
        "--direction delta keeps the default run's bytes"
    );
    assert_eq!(code(&explicit), code(&default));
    let v = envelope("stdout", &stdout(&default))?;
    assert!(
        lost(&v).is_empty(),
        "Δ keeps its own taxonomy on the default run"
    );
    Ok(())
}

/// Any spelling outside the three executable directions is the
/// unknown-direction labeled error, never a clean run and never a stub.
#[test]
fn an_unknown_direction_is_the_labeled_error() -> Result<(), Box<dyn Error>> {
    let direction = "sideways";
    let out = try_run(&["migrate", FANOUT, "--direction", direction])?;
    assert_eq!(code(&out), 1, "`{direction}` is a labeled error");
    assert!(
        stderr(&out).contains("unknown_direction"),
        "the error names the code: {}",
        stderr(&out)
    );
    Ok(())
}
