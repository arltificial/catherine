//! Purpose: the declared-completeness surface's CLI contract (openspec
//! change `add-declared-completeness`, beads `catherine-02d`) — the
//! `agree` runner reports a contradicted closed-world declaration as a
//! witnessed absence, exits through the violation class, and stays
//! byte-identical without declarations.
//!
//! Responsibilities: the `--json` envelope's `data.absences` (side
//! spelled as the document position), the §5 human absence line naming
//! both documents, the clean declared pair, and the no-declaration
//! silence control.
//!
//! Rationale: the absence is the kernel-side consequence of the
//! declaration — a row the counterpart names that the complete set
//! lacks is a fact, not silence (design note
//! `docs/design/declared-completeness-2026-12-29.md`). Assertions are
//! structural (exit codes, envelope fields, messages); never snapshots.

mod common;

use common::{code, parse_json, run, stderr, stdout};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

fn fixture(name: &str) -> String {
    format!("{FIXTURES}/{name}")
}

#[test]
fn json_envelope_carries_the_absence_with_its_declaring_side() {
    let out = run(&[
        "agree",
        &fixture("completeness_agree_a.ct.json"),
        &fixture("completeness_agree_b.ct.json"),
        "--json",
    ]);
    assert_eq!(
        code(&out),
        3,
        "a contradicted declaration exits through the violation class: {}",
        stderr(&out)
    );
    let envelope = parse_json(&stdout(&out), "agree envelope");
    let absences = &envelope["data"]["absences"];
    assert!(
        absences.is_array(),
        "data.absences is present: {}",
        stdout(&out)
    );
    assert_eq!(absences.as_array().unwrap().len(), 1, "{absences}");
    assert_eq!(absences[0]["entity"], "Frame");
    assert_eq!(absences[0]["key"], "f2");
    assert_eq!(absences[0]["declaring_side"], "a");
}

#[test]
fn human_mode_names_both_documents_on_the_absence_line() {
    let out = run(&[
        "agree",
        &fixture("completeness_agree_a.ct.json"),
        &fixture("completeness_agree_b.ct.json"),
    ]);
    assert_eq!(code(&out), 3, "{}", stderr(&out));
    let out_text = stdout(&out);
    assert!(
        out_text.contains("absence: Frame.f2 declared complete"),
        "the absence line carries the declaration: {out_text}"
    );
    assert!(
        out_text.contains("completeness_agree_a.ct.json")
            && out_text.contains("completeness_agree_b.ct.json"),
        "both documents are named: {out_text}"
    );
}

#[test]
fn a_jointly_consistent_declaration_is_clean() {
    let out = run(&[
        "agree",
        &fixture("completeness_agree_a.ct.json"),
        &fixture("completeness_agree_c.ct.json"),
        "--json",
    ]);
    assert_eq!(
        code(&out),
        0,
        "identical declared sets agree: {}",
        stderr(&out)
    );
    let envelope = parse_json(&stdout(&out), "agree envelope");
    assert!(
        envelope["data"]["absences"].is_null(),
        "no absences key on a clean declared pair: {}",
        stdout(&out)
    );
}

#[test]
fn without_declarations_one_sided_rows_stay_silent() {
    // The seam pair predates the surface (1.0): the same shape of
    // one-sided row that contradicts a declaration is silence here.
    let out = run(&[
        "agree",
        &fixture("seam_multi_path_agreement.ct.json"),
        &fixture("seam_multi_path_agreement.ct.json"),
        "--json",
    ]);
    assert_eq!(
        code(&out),
        0,
        "identical instances are silent: {}",
        stderr(&out)
    );
    let out_text = stdout(&out);
    assert!(
        !out_text.contains("absences"),
        "no absences key without declarations: {out_text}"
    );
}
