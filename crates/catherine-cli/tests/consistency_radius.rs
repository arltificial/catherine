//! Purpose: the consistency radius's CLI contract (beads `catherine-s3t`,
//! design note `docs/design/consistency-radius-2026-12-30.md`) — the
//! `agree` runner carries the measurement beside the witnesses, in both
//! output modes, and the radius never gates the exit code.
//!
//! Responsibilities: the `--json` envelope's `data.consistency_radius`
//! (number or null) and `data.radius_breakdown` (skipped when empty);
//! the §5 human radius line naming the argmax field; the clean declared
//! pair; and the exit-code control — a graded near-match still exits 3
//! because its witness fires.
//!
//! Rationale: the radius measures distance to agreement while the
//! disagreement witnesses name the disagreements — the fixture pair's
//! one-day drift over a 1000 divisor is the near-match case the corpus
//! said exact-only agreement under-reports. Assertions are structural.

mod common;

use common::{code, parse_json, run, stderr, stdout};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

fn fixture(name: &str) -> String {
    format!("{FIXTURES}/{name}")
}

#[test]
fn json_envelope_carries_the_graded_radius_beside_the_witness() {
    let out = run(&[
        "agree",
        &fixture("scales_agree_a.ct.json"),
        &fixture("scales_agree_b.ct.json"),
        "--json",
    ]);
    assert_eq!(
        code(&out),
        3,
        "the near-match's witness still exits through the violation class: {}",
        stderr(&out)
    );
    let envelope = parse_json(&stdout(&out), "agree envelope");
    let measured = envelope["data"]["consistency_radius"]
        .as_f64()
        .expect("consistency_radius is a number");
    assert!(
        (measured - 0.001).abs() < 1e-9,
        "one day over the 1000 divisor: {measured}"
    );
    let breakdown = envelope["data"]["radius_breakdown"]
        .as_array()
        .expect("radius_breakdown is present");
    assert_eq!(breakdown.len(), 1, "{breakdown:?}");
    assert_eq!(breakdown[0]["arrow"], "signing_date");
}

#[test]
fn human_mode_prints_the_radius_line_with_its_argmax_field() {
    let out = run(&[
        "agree",
        &fixture("scales_agree_a.ct.json"),
        &fixture("scales_agree_b.ct.json"),
    ]);
    assert_eq!(code(&out), 3, "{}", stderr(&out));
    let out_text = stdout(&out);
    assert!(
        out_text.contains("consistency radius: 0.001000 (max field: signing_date)"),
        "the radius line names the argmax field: {out_text}"
    );
}

#[test]
fn a_clean_declared_pair_reads_zero_without_breakdown() {
    let out = run(&[
        "agree",
        &fixture("scales_agree_a.ct.json"),
        &fixture("scales_agree_c.ct.json"),
        "--json",
    ]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    let envelope = parse_json(&stdout(&out), "agree envelope");
    assert_eq!(envelope["data"]["consistency_radius"], 0.0);
    assert!(
        envelope["data"]["radius_breakdown"].is_null(),
        "no breakdown on a clean sweep: {}",
        stdout(&out)
    );
}

#[test]
fn an_undeclared_arrow_reads_discrete_one() {
    // The completeness fixture pair has no scales declaration: its shared
    // cells all agree, and the radius is a plain zero measurement.
    let out = run(&[
        "agree",
        &fixture("completeness_agree_a.ct.json"),
        &fixture("completeness_agree_c.ct.json"),
        "--json",
    ]);
    assert_eq!(code(&out), 0, "{}", stderr(&out));
    let envelope = parse_json(&stdout(&out), "agree envelope");
    assert_eq!(envelope["data"]["consistency_radius"], 0.0);
}
