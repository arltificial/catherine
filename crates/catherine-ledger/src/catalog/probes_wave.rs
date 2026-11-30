//! The pre-registered expectation rows for the two probes registered
//! after the kw9 wave (CORR-005): the rule-lens selector-collision probe
//! (fixtures/probes/rule-lens/README.md) and the seeded-defect
//! falsification corpus (notes/falsification/README.org). A sibling of
//! `probes` — split out for the same size-cap reason, with rows quoted
//! from each README's pre-registered sections so the catalog hash pins
//! the registration the entries ran against.

use crate::entry::Expectation;

/// One corpus row's pre-registered fields: the fault id, its series
/// class, the host class it must land in, and the README-quoted detail.
type Row = (&'static str, &'static str, &'static str, &'static str);

/// One behavioral violation row of the collision corpus (the classes
/// and the arithmetic are E1's across the defect family).
fn collision_row(fault: &str, detail: &str) -> Expectation {
    Expectation {
        fault: fault.into(),
        series_class: "behavioral".into(),
        catherine_class: "violation".into(),
        detail: detail.into(),
    }
}

/// The corpus rows as catalog entries.
fn rows(specs: &[Row]) -> Vec<Expectation> {
    specs
        .iter()
        .map(
            |&(fault, series_class, catherine_class, detail)| Expectation {
                fault: fault.into(),
                series_class: series_class.into(),
                catherine_class: catherine_class.into(),
                detail: detail.into(),
            },
        )
        .collect()
}

/// probe-rule-lens-selector-collision, defect rows E1–E3.
pub(super) fn collision_defects() -> Vec<Expectation> {
    vec![
        collision_row(
            "collision-nacional-primera",
            "E1 (README 'Pre-registered expectations (falsifiable)' table) — \
             the nacional/primera 2026-11-03 selector collision (2 capture \
             rows, 1 sha256): arm A finding (match_count 2); arm B one \
             collision violation naming the two rows and the shared input; \
             unique_B = ∅; falsified by any other class in any arm",
        ),
        collision_row(
            "collision-pba-judicial",
            "E2 (same table, row E2) — the pba/JUDICIAL 2026-11-03 selector \
             collision (2 capture rows, 1 sha256); same classes and \
             arithmetic as E1",
        ),
        collision_row(
            "collision-nacional-segunda",
            "E3 (same table, row E3) — the nacional/segunda 2026-11-13 \
             selector collision (2 capture rows, 1 sha256; corpus-side \
             only, no serving rows); same classes and arithmetic as E1",
        ),
    ]
}

/// The negative and silence rows E4–E6 plus the policy gate.
pub(super) fn collision_negatives() -> Vec<Expectation> {
    collision_negative_rows()
        .into_iter()
        .chain(fizzbuzz_negative_control())
        .chain(rows(&[(
            "policy-gate-silent",
            "negative",
            "none",
            "README policy-gate paragraph (after the expectations table) — \
             on the same instance rows a rule table declared PriorityOrder \
             or FirstMatch must produce no collision finding (the pair is \
             order-resolved, shadow-class, not a collision); the claim is \
             pinned to DeclaredDisjoint; falsified by any collision finding \
             under a priority policy",
        )]))
        .collect()
}

/// The negative and silence rows E4–E6.
fn collision_negative_rows() -> Vec<Expectation> {
    rows(&[
        (
            "zero-match-negatives",
            "negative",
            "none",
            "E4 (row E4) — 67 recorded GT / 127 frozen, denominators named, \
             scoring on the frozen 127: arm A silent (floor run, 0 \
             detections); arm B silent — no collision violation naming a \
             zero-match selector; falsified by any such violation (FP)",
        ),
        (
            "transcription-only-rule-table",
            "negative",
            "none",
            "E5 (row E5) — the derived rules table carries no computed row \
             (match-count histograms and edition rollups are prose intent \
             only); a collision finding attributable to a computed row is \
             D3-invalid, scored FP; arm A N/A (the census IS the rule-based \
             machinery)",
        ),
    ])
}

/// The FizzBuzz negative control E6: no arm implements a computed
/// predicate with no stored counterpart.
fn fizzbuzz_negative_control() -> Vec<Expectation> {
    rows(&[(
        "fizzbuzz-negative-control",
        "negative",
        "none",
        "E6 (row E6) — no arm implements a FizzBuzz-class computed \
         predicate with no stored counterpart; any finding attributable \
         to one in any arm is a scoring alarm (invalid-run)",
    )])
}

/// probe-rule-lens-selector-collision: the floor control plus the two
/// sanity rows S1/S2 — sanity pass/fail only, never TP/FP.
pub(super) fn probe_rule_lens_selector_collision() -> Vec<Expectation> {
    collision_defects()
        .into_iter()
        .chain(collision_negatives())
        .chain(selector_collision_sanity())
        .collect()
}

/// The floor control plus the two sanity rows S1/S2 — sanity pass/fail
/// only, never TP/FP.
fn selector_collision_sanity() -> Vec<Expectation> {
    selector_collision_floor()
        .into_iter()
        .chain(selector_collision_seeds())
        .collect()
}

/// The floor control: both arms silent over the zero-match selectors.
fn selector_collision_floor() -> Vec<Expectation> {
    rows(&[(
        "floor-both-arms-silent",
        "behavioral",
        "none",
        "floor control (README 'Decision rule (fixed in advance)' \
         table, last row; sealed control ledger/probes/rule-lens/\
         0001-f9c0d12f.json) — arm A scores zero detections over the \
         127 zero-match selectors; arm B emits zero collision \
         violations over the collision-free floor rules model; the \
         control self-negates, and any floor collision finding is a \
         scoring alarm (invalid-run)",
    )])
}

/// The seeded sanity rows S1/S2 — pass/fail only, never TP/FP.
fn selector_collision_seeds() -> Vec<Expectation> {
    rows(&[
        (
            "seed-s1-fourth-collision",
            "sanity",
            "violation",
            "S1 (row S1) — seeded 4th collision (the kw9.11 seed \
             bench-seed/s1, reused verbatim): arm A must report 4 \
             collision selectors (3 real + seed); arm B must report 4 \
             collision violations incl. bench-seed/s1; a missing seed in \
             either arm is arm-scoring invalid; sanity only, never TP/FP",
        ),
        (
            "seed-s2-dangling-reference",
            "sanity",
            "finding",
            "S2 (row S2) — seeded dangling reference (the kw9.11 seed, \
             reused verbatim): arm A is N/A (the census makes no \
             referential claim); arm B must fire non-zero (the dangling \
             capture_artifact cell is caught at load on this loader); \
             silence from B is battery-vacuity, invalid-run",
        ),
    ])
}

/// probe-falsification-corpus: the four seeded defect rows D1–D4.
pub(super) fn falsification_defects() -> Vec<Expectation> {
    falsification_defects_d1_d2()
        .into_iter()
        .chain(falsification_defects_d3_d4())
        .collect()
}

/// The seeded defect rows D1–D2.
fn falsification_defects_d1_d2() -> Vec<Expectation> {
    rows(&[
        (
            "d1-roundtrip-drift-core-laws",
            "behavioral",
            "finding",
            "D1 (README.org 'Pre-registered expectations (falsifiable; \
             per-arm classes)' table) — spec/impl round-trip drift breaking \
             the core-preservation laws (abstract[c2] = c3): host violations \
             naming c2 on the round-trip identities and core laws with both \
             values; arm (i) trace checker fires on the same laws at c2; arm \
             (ii) viol_tri_impl/viol_core_impl (+ spec-side twins) at c2; \
             the JSON Schema half is structural-only (N/A on values); \
             falsified by any other class in any arm",
        ),
        (
            "d2-transition-post-next-pre",
            "behavioral",
            "finding",
            "D2 (row D2) — runtime transition violation post ≠ next pre \
             (post[t2] = staging): a finding at t2 naming both stage values \
             on every executed arm (viol_trans in arm (ii)); falsified by \
             any other class",
        ),
    ])
}

/// The seeded defect rows D3–D4.
fn falsification_defects_d3_d4() -> Vec<Expectation> {
    rows(&[
        (
            "d3-skipped-boundary-class",
            "behavioral",
            "finding",
            "D3 (row D3) — skipped boundary class in the coverage coproduct \
             (DeployTarget += d_hotfix; target[t3] = d_hotfix): a coverage \
             uncovered violation at d_hotfix on every executed arm \
             (viol_uncov); falsified by any other class",
        ),
        (
            "d4-provenance-contradiction",
            "behavioral",
            "finding",
            "D4 (row D4) — cross-view provenance contradiction (impl_owner[c3] \
             = p1, spec says p2): a violation at c3 naming both owner values \
             on every executed arm (viol_prov); falsified by any other class",
        ),
    ])
}

/// The negative-control, floor, and process rows N-1, F-0, SP-1, the
/// Rego-execution cap, and the decoration test.
pub(super) fn probe_falsification_corpus() -> Vec<Expectation> {
    falsification_defects()
        .into_iter()
        .chain(falsification_corpus_controls())
        .chain(falsification_corpus_process())
        .collect()
}

/// The negative control N-1, the pristine corpus floor F-0, and the
/// third-tool row SP-1.
fn falsification_corpus_controls() -> Vec<Expectation> {
    falsification_corpus_negatives()
        .into_iter()
        .chain(falsification_corpus_spine())
        .collect()
}

/// The mandatory negative control N-1 and the pristine corpus floor F-0.
fn falsification_corpus_negatives() -> Vec<Expectation> {
    rows(&[
        (
            "benign-glossary-synonym",
            "negative",
            "gap",
            "N-1 (row N-1) — the mandatory negative control: the impl \
             view's glossary knows the synonym row p_mobile (= p1), the \
             spec view does not; declared in both views, referenced by \
             nothing; the host MUST report nothing (or unknown{scope}) — \
             never a violation; any arm firing on the alias kills the \
             honest-boundary claim",
        ),
        (
            "floor-clean-corpus",
            "negative",
            "gap",
            "F-0 (row F-0) — the pristine corpus floor: every surface \
             declared with a consistent instance; silent on every arm \
             (host exit 0; arm (i) 0 findings; arm (ii) empty outputs); \
             falsified by any finding",
        ),
    ])
}

/// The third-tool row SP-1: no seam declared, the tool stays silent.
fn falsification_corpus_spine() -> Vec<Expectation> {
    rows(&[(
        "spine-only-audit-tool",
        "structural",
        "gap",
        "SP-1 (row SP-1) — the third tool declares no seam: \
         single-doc check exit 0; composed with the corpus it glues \
         as a disjoint union, adds no claim, stays silent; falsified \
         by any finding attributable to the audit tool",
    )])
}

/// The Rego-execution cap and the decoration test.
fn falsification_corpus_process() -> Vec<Expectation> {
    rows(&[
        (
            "rego-half-named-not-executed",
            "negative",
            "gap",
            "arms table + decision-rule row — arm (i)'s Rego half is \
             named-not-executed (opa absent, no installs allowed); any \
             uniqueness/survival claim is capped at inconclusive per E4; \
             a detection attributable to the unexecuted half is a \
             scoring alarm",
        ),
        (
            "decoration-test-ct-vocabulary",
            "structural",
            "gap",
            "'Decoration test (pre-registered)' section — the same \
             battery over the CT-vocabulary-stripped corpus \
             (fixtures/falsification/decoration/); unchanged findings \
             (same defects, rows, values) demote the CT framing to \
             decoration in every host-value claim; a finding that \
             appears only on one corpus falsifies the demotion",
        ),
    ])
}
