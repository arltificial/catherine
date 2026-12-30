//! Purpose: the CAA amendment-agreement fixture pair's kernel-slice
//! contract (bead `catherine-6j4`; the sheaf-software-survey meta census
//! §6 smallest-executable-next-step, issue-review ALIGN-001).
//!
//! The pair: `tests/fixtures/caa_916bis_observed.ct.json` (side A, the
//! observed print witness) against `tests/fixtures/caa_916bis_citation.ct.json`
//! (side B, the generated second-route citation). The hand-checked chain
//! both encode: CAA (Ley 18.284) Capítulo XI, artículo 916 bis, rewritten
//! by Resolución Conjunta 34/2025 (RESFC-2025-34-APN-SGS#MS; InfoLeg
//! id-norma 414492), published in BO N° 35.694, 2025-06-26, primera
//! sección, p. 74 — alongside the same resolution's derogation of
//! artículo 911 tris. Source rows: bogart `operation_rows` key
//! `part:bfc:15b05e5120885cd2b8cffc5d0e637ce2d0e928fb4e993163c4682bcb340bfa1e:0041:2726`
//! (lane `nacional/primera`, layer `amendment-ops-2026-12-28-v1`, verb
//! `Sustitúyese`, `replacement_presence: none`, `evidence_date`
//! 2025-06-26) and `infoleg/nacional:414492:0` (layer
//! `amendment-ops-2026-12-01-v4`, verb `SUSTITUYESE`).
//!
//! The known disagreement the pair encodes: bogart's reconciliation
//! design (`docs/amendment-reconciliation-design-2026-12-29.md` in the
//! bogart repo) cites the amending edition as BO 2025-06-27 — one day
//! off the landed edition date the witness carries (2025-06-26,
//! byte-anchored by the carrier capture and corroborated by InfoLeg's
//! fecha-boletin). The citation side carries the drifted date; the
//! observed side carries the landed one.
//!
//! Responsibilities: `agree` over the pair emits the witnessed
//! disagreement naming the drift, the witnessed absence naming the
//! operation the citation lacks (the 911 tris derogation; side B
//! declares its cited operation set complete), and the graded
//! consistency radius over the near-match date field (one day over the
//! 1000 divisor, format 1.11's `scales`); `distinguish` tells the
//! observed from the generated spelling by query. The negative
//! controls — one mechanism stripped at a time, the targeted finding
//! class going silent — live in `caa_amendment_agreement_controls.rs`.
//!
//! Rationale: the census's meta acceptance, kernel-slice — catches ≥1
//! known disagreement, non-zero radius on a near-match field, generated
//! vs observed distinguishable by query — each against a hand-checked
//! chain, with the corpus's exact-agreement under-report as the finding.
//! The bogart/aleandro-side steps (amendment_operations derivation,
//! priority resolution) are their repos' work: anti-goal here, as is
//! any new dependency or serving-layer work. Assertions are structural:
//! whole-payload `json!` equality, so a shape drift fails with both
//! sides spelled, and panics carry their context inline (the house
//! unwrap discipline — no bare `expect`/`unwrap` in test code).

mod common;

use common::{code, parse_json, run, stdout};
use serde_json::{json, Value};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

fn observed() -> String {
    format!("{FIXTURES}/caa_916bis_observed.ct.json")
}

fn citation() -> String {
    format!("{FIXTURES}/caa_916bis_citation.ct.json")
}

/// The meta acceptance's first two clauses over the committed pair, on
/// both output surfaces: the known disagreement reproduces as a
/// witness, the near-match field carries a non-zero graded radius, the
/// citation's complete set lacks the derogation the observed carrier
/// names, and the §5 human lines name the drift with its argmax field.
/// Human mode stays outside [`agree_envelope`]: its assertions read the
/// raw stream, not the envelope.
#[test]
fn agree_reports_the_drift_on_both_surfaces() {
    let out = run(&["agree", &observed(), &citation(), "--json"]);
    assert_eq!(code(&out), 3, "the violation class");
    let envelope = parse_json(&stdout(&out), "agree envelope");
    let data = &envelope["data"];
    assert_eq!(
        data["disagreements"],
        json!([{
            "entity": "AmendmentOperation",
            "key": "res34_2025_916bis",
            "arrow": "evidence_date",
            "value_a": "d20250626",
            "value_b": "d20250627"
        }]),
        "the known mismatch"
    );
    assert_eq!(
        data["absences"],
        json!([{
            "entity": "AmendmentOperation",
            "key": "res34_2025_911tris",
            "declaring_side": "b"
        }]),
        "the citation's complete set lacks the derogation"
    );
    assert_eq!(
        data["consistency_radius"],
        json!(0.001),
        "one day over the 1000 divisor"
    );
    assert_eq!(
        data["radius_breakdown"],
        json!([{"arrow": "evidence_date", "radius": 0.001}]),
        "the near-match field is the argmax"
    );

    let human = run(&["agree", &observed(), &citation()]);
    assert_eq!(code(&human), 3, "{}", common::stderr(&human));
    let text = stdout(&human);
    assert!(
        text.contains("disagreement: AmendmentOperation.res34_2025_916bis evidence_date"),
        "{text}"
    );
    assert!(text.contains("d20250626"), "{text}");
    assert!(text.contains("d20250627"), "{text}");
    assert!(
        text.contains("consistency radius: 0.001000 (max field: evidence_date)"),
        "{text}"
    );
}

/// The meta acceptance's third clause: the generated citation is
/// distinguishable from the observed witness by query. The observation
/// is the derogation's evidence date: the observed witness resolves it,
/// the citation — which names no 911 tris operation — cannot resolve it
/// at all (`Some` vs `None`), the documented honest no-value reading.
#[test]
fn distinguish_tells_the_observed_witness_from_the_generated_citation() {
    let out = run(&[
        "distinguish",
        &observed(),
        &citation(),
        "--observe",
        "evidence_date@AmendmentOperation#1",
        "--json",
    ]);
    assert_eq!(code(&out), 0, "{}", common::stderr(&out));
    let envelope = parse_json(&stdout(&out), "distinguish envelope");
    assert_eq!(envelope["data"]["outcome"], "distinguishable");
    assert_eq!(
        envelope["data"]["difference"]["observation"]["object"],
        "AmendmentOperation"
    );
    assert_eq!(envelope["data"]["difference"]["left"], json!(0));
    assert!(
        envelope["data"]["difference"]["right"].is_null(),
        "the citation cannot resolve the derogation: {}",
        envelope["data"]["difference"]
    );
}
