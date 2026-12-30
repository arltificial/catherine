//! Purpose: the RED GATE for beads `catherine-25y` — the claim status
//! triad (design note
//! `docs/design/claim-status-quad-2026-12-29.md`) pinned before it
//! exists. All tests are `#[ignore]`d at HEAD and compile against the
//! stub signature in `rule_lens::authority`, so the tree stays green
//! while the gate stays red by intent; un-ignoring them runs the
//! stub's `todo!`. Ignoring is the gate, not a skip: the implementing
//! change removes the attributes and makes these pass.
//!
//! Responsibilities: pin the classification law as one table —
//! Established ⇔ `accept == Accepted` (the empty-required vacuous rule
//! included, outside-required denial never contributing), Conflict ⇔
//! `accept == Rejected` with some required source confirmed, Unknown
//! otherwise (a denial without confirmation is an open question, never
//! refutation; silence is `accept == Untested`) — and pin the
//! composition semantics: conflict does not distribute over
//! [`conjunction`], establishment does.
//!
//! Rationale: the serving quad's refuted arm is deliberately absent
//! from the type, so the kernel cannot fabricate exhaustion from
//! silence; the gate pins what IS constructible and the one bit of
//! record (`accept == Rejected` with a required confirmation) that
//! separates disagreement from a settled negative.

use catherine_core::model::Ident;
use catherine_core::rule_lens::{
    accept, conjunction, status, AuthorityRule, ClaimStatus, ClaimSupport, Decision, SourceId,
};
use std::collections::BTreeSet;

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

/// An authority rule requiring exactly the named sources.
fn rule_for(required: &[&str]) -> AuthorityRule {
    AuthorityRule {
        name: Ident("law-row".to_string()),
        requires_sources: sources(required),
    }
}

/// One classification-law row: (requires_sources, confirmed, denied) →
/// (accept verdict, status verdict).
type LawRow = (
    &'static [&'static str],
    &'static [&'static str],
    &'static [&'static str],
    Decision,
    ClaimStatus,
);

/// The classification law, row by row. Row 5 is the design note's
/// vacuous coordinator — nothing required, so an outside denial never
/// contributes and the claim is established.
#[test]
#[ignore = "RED GATE catherine-25y: claim status triad unbuilt (docs/design/claim-status-quad-2026-12-29.md)"]
fn classification_law_holds_row_by_row() {
    let law: &[LawRow] = &[
        (
            &["s1", "s2"],
            &["s1", "s2"],
            &[],
            Decision::Accepted,
            ClaimStatus::Established,
        ),
        (
            &["s1", "s2"],
            &["s1"],
            &["s2"],
            Decision::Rejected,
            ClaimStatus::Conflict,
        ),
        (
            &["s1", "s2"],
            &[],
            &["s2"],
            Decision::Rejected,
            ClaimStatus::Unknown,
        ),
        (
            &["s1", "s2"],
            &["s1"],
            &[],
            Decision::Untested,
            ClaimStatus::Unknown,
        ),
        (
            &[],
            &[],
            &["s1"],
            Decision::Accepted,
            ClaimStatus::Established,
        ),
    ];
    for (required, confirmed, denied, decision, expected) in law {
        let rule = rule_for(required);
        let s = support(confirmed, denied);
        assert_eq!(
            accept(&rule, &s),
            *decision,
            "accept({required:?}, confirmed={confirmed:?}, denied={denied:?})"
        );
        assert_eq!(
            status(&rule, &s),
            *expected,
            "status({required:?}, confirmed={confirmed:?}, denied={denied:?})"
        );
    }
}

/// Conflict does not distribute over conjunction: A conflicts (s1
/// confirmed, s2 denied), B confirms s2 only; the composed record
/// denies without any confirmation — Unknown, not Conflict.
#[test]
#[ignore = "RED GATE catherine-25y: claim status triad unbuilt (docs/design/claim-status-quad-2026-12-29.md)"]
fn conflict_does_not_distribute_over_conjunction() {
    let rule = rule_for(&["s1", "s2"]);
    let a = support(&["s1"], &["s2"]);
    let b = support(&["s2"], &[]);
    let ab = conjunction(&a, &b);
    assert_eq!(status(&rule, &a), ClaimStatus::Conflict);
    assert_eq!(status(&rule, &ab), ClaimStatus::Unknown);
}

/// Establishment distributes — the acceptance law restated at status
/// level: two established claims compose into an established claim.
#[test]
#[ignore = "RED GATE catherine-25y: claim status triad unbuilt (docs/design/claim-status-quad-2026-12-29.md)"]
fn establishment_distributes_over_conjunction() {
    let rule = rule_for(&["s1", "s2"]);
    let a = support(&["s1"], &[]);
    let b = support(&["s2"], &[]);
    let ab = conjunction(&a, &b);
    assert_eq!(status(&rule, &a), ClaimStatus::Established);
    assert_eq!(status(&rule, &b), ClaimStatus::Established);
    assert_eq!(status(&rule, &ab), ClaimStatus::Established);
}
