//! Purpose: the RED GATE for beads `catherine-vgp` — the authority-rule
//! acceptance surface (design note
//! `docs/design/authority-rules-2026-12-29.md`) pinned before it exists.
//! Both tests are `#[ignore]`d at HEAD and compile against the stub
//! signatures in `rule_lens::authority`, so the tree stays green while
//! the gate stays red by intent; un-ignoring them runs the stubs'
//! `todo!`s. Ignoring is the gate, not a skip: the implementing change
//! removes the attributes and makes these pass.
//!
//! Responsibilities: pin the majority-vote counterexample — two
//! majority-approved claims whose conjunction lacks majority support is
//! REJECTED, breaking the acceptance law (design note §The majority
//! counterexample) — and pin the sound family: an all-must-confirm rule
//! accepts exactly the named-source intersection (outside support never
//! contributes) and marks everything else Untested, with a recorded
//! denial of a named source rejecting (design note §API shape).
//!
//! Rationale: acceptance must distribute over conjunction —
//! accept(A AND B) = accept(A) AND accept(B) — or per-claim and joint
//! verdicts disagree. The exhaustive check over 3 sources leaves only
//! the named-source all-must-confirm rules as sound; these two tests are
//! the concrete faces of that theorem and its unique failure mode.

use catherine_core::model::Ident;
use catherine_core::rule_lens::{
    accept, accept_majority, conjunction, AuthorityRule, ClaimSupport, Decision, MajorityRule,
    SourceId,
};
use std::collections::BTreeSet;

/// The three-source pool {s1, s2, s3} of the design note's counterexample.
fn sid(name: &str) -> SourceId {
    SourceId(name.to_string())
}

fn sources(names: &[&str]) -> BTreeSet<SourceId> {
    names.iter().map(|n| sid(n)).collect()
}

/// A claim support from (confirmed, denied) source-name lists.
fn support(confirmed: &[&str], denied: &[&str]) -> ClaimSupport {
    ClaimSupport {
        confirmed: sources(confirmed),
        denied: sources(denied),
    }
}

/// The majority fixture of the counterexample: pool {s1, s2, s3},
/// quorum 2.
fn majority_rule() -> MajorityRule {
    MajorityRule {
        name: Ident("joint-majority".to_string()),
        pool: sources(&["s1", "s2", "s3"]),
        quorum: 2,
    }
}

/// The all-must-confirm rule over the named sources {s1, s2}.
fn named_rule() -> AuthorityRule {
    AuthorityRule {
        name: Ident("two-named-sources".to_string()),
        requires_sources: sources(&["s1", "s2"]),
    }
}

/// Majority-approved pair whose conjunction lacks majority support is
/// REJECTED — the acceptance law's counterexample. A: s1, s2 confirm, s3
/// denies (2 ≥ 2). B: s1, s3 confirm, s2 denies (2 ≥ 2). A∧B: confirmed
/// = {s1}, denied = {s2, s3}, silent = ∅ → quorum unreachable.
#[test]
#[ignore = "RED GATE catherine-vgp: authority rule API unbuilt (docs/design/authority-rules-2026-12-29.md)"]
fn majority_approved_pair_with_unsupported_conjunction_rejects() {
    let rule = majority_rule();
    let a = support(&["s1", "s2"], &["s3"]);
    let b = support(&["s1", "s3"], &["s2"]);
    assert_eq!(accept_majority(&rule, &a), Decision::Accepted);
    assert_eq!(accept_majority(&rule, &b), Decision::Accepted);
    let a_and_b = conjunction(&a, &b);
    assert_eq!(
        a_and_b,
        support(&["s1"], &["s2", "s3"]),
        "conjunction support composes pointwise: confirmed intersects, denied unions"
    );
    assert_eq!(
        accept_majority(&rule, &a_and_b),
        Decision::Rejected,
        "majority of both conjuncts, yet the conjunction lacks majority support"
    );
    assert_eq!(
        accept_majority(&rule, &support(&[], &[])),
        Decision::Untested,
        "quorum still reachable via silent pool members: an explicit non-answer"
    );
}

/// The all-must-confirm rule accepts exactly the named-source
/// intersection and marks the rest Untested: outside support never
/// contributes, a silent named source leaves the claim Untested, and a
/// recorded denial of a named source rejects even with others silent.
#[test]
#[ignore = "RED GATE catherine-vgp: authority rule API unbuilt (docs/design/authority-rules-2026-12-29.md)"]
fn all_must_confirm_accepts_exactly_the_named_source_intersection() {
    let rule = named_rule();
    assert_eq!(
        accept(&rule, &support(&["s1", "s2"], &[])),
        Decision::Accepted,
        "every named source confirmed"
    );
    assert_eq!(
        accept(&rule, &support(&["s1", "s2", "s3"], &[])),
        Decision::Accepted,
        "support outside requires_sources never changes the verdict"
    );
    assert_eq!(
        accept(&rule, &support(&["s1"], &[])),
        Decision::Untested,
        "s2 has no recorded stance: an explicit non-answer, not an accept"
    );
    assert_eq!(
        accept(&rule, &support(&["s3"], &[])),
        Decision::Untested,
        "no named stance on record at all"
    );
    assert_eq!(
        accept(&rule, &support(&["s1"], &["s2"])),
        Decision::Rejected,
        "a recorded denial of a named source sinks the claim even with others silent"
    );
}
