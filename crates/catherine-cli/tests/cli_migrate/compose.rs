//! Acceptance tests for the migration composition law (`--compose`,
//! add-sigma-pi-migration task 3, beads `catherine-aci`): with
//! `f: A->B`, `g: B->C` and the composite `h: A->C`, migrating through
//! `f` then `g` MUST equal migrating through `h`.
//!
//! Purpose: pin the law end to end through the real binary — the
//! divergent two-hop fails as a violation naming the differing row and
//! both composed values (exit 3); the agreeing pipeline is clean; the
//! budget that expires reports `unknown` with the exact scope explored,
//! never clean; the schema-shape refusal is a labeled error.
//!
//! Rationale: the compose fixtures form two pipelines against one
//! middle (`g`) document — the divergent pair drifts on one cell (Δ_h
//! keeps `r` at A2#0, Δ_g∘Δ_f loses it), the agreeing pair travels the
//! same route and agrees on every row and cell.
use crate::common::{code, envelope, parse_json, run, stderr, stdout, try_run};
use serde_json::json;

const DIVERGENT_F: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/gap_suite/migrate_compose_divergent_f.ct.json"
);
const DIVERGENT_H: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/gap_suite/migrate_compose_divergent_h.ct.json"
);
const AGREEING_F: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/gap_suite/migrate_compose_agreeing_f.ct.json"
);
const AGREEING_H: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/gap_suite/migrate_compose_agreeing_h.ct.json"
);
const G: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/gap_suite/migrate_compose_g.ct.json"
);
const EXTRA_F: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/gap_suite/migrate_compose_extra_f.ct.json"
);
const EXTRA_PIPELINE_G: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/gap_suite/migrate_compose_extra_pipeline_g.ct.json"
);
const EXTRA_PIPELINE_H: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/gap_suite/migrate_compose_extra_pipeline_h.ct.json"
);
const EXTRA_ONE_HOP_G: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/gap_suite/migrate_compose_extra_one_hop_g.ct.json"
);
const EXTRA_ONE_HOP_H: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/gap_suite/migrate_compose_extra_one_hop_h.ct.json"
);

#[test]
fn a_divergent_two_hop_is_a_violation_naming_row_and_values(
) -> Result<(), Box<dyn std::error::Error>> {
    let out = try_run(&[
        "migrate",
        DIVERGENT_F,
        "--compose",
        G,
        DIVERGENT_H,
        "--json",
    ])?;
    assert_eq!(code(&out), 3, "a violation is the highest-severity class");
    let v = envelope("stdout", &stdout(&out))?;
    assert_eq!(v["data"]["outcome"], json!("violation"));
    let d = &v["data"]["disagreement"];
    assert_eq!(d["arrow"], json!("r"));
    assert_eq!(d["object"], json!("A2"));
    assert_eq!(d["row"], json!(0));
    assert_eq!(d["value_object"], json!("A2"));
    assert_eq!(
        d["one_hop"],
        json!({"object": "A2", "row": 1}),
        "Δ_h keeps r@A2#0"
    );
    assert_eq!(
        d["two_hop"],
        json!({"object": "A2"}),
        "Δ_g∘Δ_f loses the cell — the honest absence"
    );
    Ok(())
}

#[test]
fn the_divergent_human_line_names_both_values() -> Result<(), Box<dyn std::error::Error>> {
    let out = run(&["migrate", DIVERGENT_F, "--compose", G, DIVERGENT_H]);
    let text = stdout(&out);
    assert!(text.contains("compose: g∘f ≠ h"), "{text}");
    assert!(text.contains("r at A2#0"), "{text}");
    assert!(text.contains("one-hop A2#1"), "{text}");
    assert!(text.contains("two-hop absent"), "{text}");
    Ok(())
}

#[test]
fn the_agreeing_pipeline_is_clean() -> Result<(), Box<dyn std::error::Error>> {
    let out = try_run(&["migrate", AGREEING_F, "--compose", G, AGREEING_H, "--json"])?;
    assert_eq!(code(&out), 0);
    let v = envelope("stdout", &stdout(&out))?;
    assert_eq!(v["data"]["outcome"], json!("agree"));
    assert!(v["data"]["disagreement"].is_null());
    Ok(())
}

#[test]
fn the_agreeing_human_line_says_agree() -> Result<(), Box<dyn std::error::Error>> {
    let out = run(&["migrate", AGREEING_F, "--compose", G, AGREEING_H]);
    let text = stdout(&out);
    assert!(text.contains("compose: agree"), "{text}");
    Ok(())
}

#[test]
fn budget_expiry_is_unknown_with_the_explored_scope() -> Result<(), Box<dyn std::error::Error>> {
    let out = try_run(&[
        "migrate",
        DIVERGENT_F,
        "--compose",
        G,
        DIVERGENT_H,
        "--max-candidates",
        "0",
        "--json",
    ])?;
    assert_eq!(code(&out), 0, "unknown is not a finding-bearing run");
    let v = parse_json(&stdout(&out), "stdout");
    assert_eq!(v["data"]["outcome"], json!("unknown"));
    assert_eq!(
        v["data"]["scope"],
        json!({"rows_compared": 0, "cells_compared": 0})
    );
    Ok(())
}

#[test]
fn unknown_is_never_rendered_clean() -> Result<(), Box<dyn std::error::Error>> {
    let out = run(&[
        "migrate",
        DIVERGENT_F,
        "--compose",
        G,
        DIVERGENT_H,
        "--max-candidates",
        "0",
    ]);
    let text = stdout(&out);
    assert!(
        text.contains("compose: unknown — compared 0 row(s) and 0 cell(s) within bounds"),
        "{text}"
    );
    assert!(!text.contains("agree"), "{text}");
    Ok(())
}

#[test]
fn a_pipeline_only_object_is_a_violation_not_agree() -> Result<(), Box<dyn std::error::Error>> {
    // f keeps Q and g keeps C2, so the two-hop pipeline produces C2's
    // rows; h drops Q, so Δ_h never carries C2. The row-space diff must
    // walk the union of both instances' objects — a missing object
    // compares as empty — so the object only the pipeline produced is
    // compared and the run is a violation, never agree.
    let out = try_run(&[
        "migrate",
        EXTRA_F,
        "--compose",
        EXTRA_PIPELINE_G,
        EXTRA_PIPELINE_H,
        "--json",
    ])?;
    assert_eq!(code(&out), 3, "a violation is the highest-severity class");
    let v = envelope("stdout", &stdout(&out))?;
    assert_eq!(v["data"]["outcome"], json!("violation"));
    let d = &v["data"]["disagreement"];
    assert_eq!(
        d["arrow"],
        json!(null),
        "a row-space difference names no arrow"
    );
    assert_eq!(d["object"], json!("C2"));
    assert_eq!(d["row"], json!(0));
    assert_eq!(
        d["one_hop"],
        json!({"object": "C2"}),
        "Δ_h dropped Q — the honest absence"
    );
    assert_eq!(
        d["two_hop"],
        json!({"object": "C2", "row": 0}),
        "Δ_g∘Δ_f keeps C2's row"
    );
    Ok(())
}

#[test]
fn a_one_hop_only_object_is_a_violation_not_agree() -> Result<(), Box<dyn std::error::Error>> {
    // h keeps Q (so Δ_h produces C2's rows) while g drops C2, so the
    // pipeline never produces C2. The row-space diff must compare the
    // object only Δ_h produced — the union, not one side's objects —
    // and report the violation, never agree.
    let out = try_run(&[
        "migrate",
        EXTRA_F,
        "--compose",
        EXTRA_ONE_HOP_G,
        EXTRA_ONE_HOP_H,
        "--json",
    ])?;
    assert_eq!(code(&out), 3, "a violation is the highest-severity class");
    let v = envelope("stdout", &stdout(&out))?;
    assert_eq!(v["data"]["outcome"], json!("violation"));
    let d = &v["data"]["disagreement"];
    assert_eq!(
        d["arrow"],
        json!(null),
        "a row-space difference names no arrow"
    );
    assert_eq!(d["object"], json!("C2"));
    assert_eq!(d["row"], json!(0));
    assert_eq!(
        d["one_hop"],
        json!({"object": "C2", "row": 0}),
        "Δ_h keeps Q's row"
    );
    assert_eq!(
        d["two_hop"],
        json!({"object": "C2"}),
        "Δ_g∘Δ_f dropped C2 — the honest absence"
    );
    Ok(())
}

#[test]
fn the_combined_budget_expires_during_cells_after_rows() -> Result<(), Box<dyn std::error::Error>> {
    // The agreeing trio needs 2 row comparisons and 2 cell comparisons
    // — 4 candidates in walk order. With --max-candidates 3 the third
    // candidate is the first cell and the fourth must stop the walk as
    // unknown with the exact explored scope; the bound is row and cell
    // comparisons TOGETHER, never twice the requested candidates.
    let out = try_run(&[
        "migrate",
        AGREEING_F,
        "--compose",
        G,
        AGREEING_H,
        "--max-candidates",
        "3",
        "--json",
    ])?;
    assert_eq!(code(&out), 0, "unknown is not a finding-bearing run");
    let v = envelope("stdout", &stdout(&out))?;
    assert_eq!(v["data"]["outcome"], json!("unknown"));
    assert_eq!(
        v["data"]["scope"],
        json!({"rows_compared": 2, "cells_compared": 1})
    );

    // Exactly at the combined bound the whole walk fits: agree.
    let out = try_run(&[
        "migrate",
        AGREEING_F,
        "--compose",
        G,
        AGREEING_H,
        "--max-candidates",
        "4",
        "--json",
    ])?;
    assert_eq!(code(&out), 0);
    let v = envelope("stdout", &stdout(&out))?;
    assert_eq!(v["data"]["outcome"], json!("agree"));
    Ok(())
}

#[test]
fn a_three_map_shape_refusal_is_labeled() -> Result<(), Box<dyn std::error::Error>> {
    // g's schema is not f's target (the h document is not even reached):
    // the maps do not meet, a labeled error naming the shapes.
    let out = run(&["migrate", DIVERGENT_H, "--compose", G, DIVERGENT_F]);
    assert_eq!(code(&out), 1);
    let text = stderr(&out);
    assert!(text.contains("compose_schema_mismatch"), "{text}");
    Ok(())
}

#[test]
fn compose_takes_exactly_two_documents() {
    let out = run(&["migrate", DIVERGENT_F, "--compose", G]);
    assert_eq!(
        code(&out),
        2,
        "clap usage error: --compose takes <G_DOCUMENT> <H_DOCUMENT>"
    );
    assert!(
        !stdout(&out).contains("compose"),
        "a usage error is never a JSON envelope"
    );
}
