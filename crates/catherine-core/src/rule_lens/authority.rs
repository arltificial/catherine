//! Purpose: acceptance rules over source-tagged claims (beads
//! `catherine-vgp`; design note `docs/design/authority-rules-2026-12-29.md`)
//! — the one sound rule family, named-source all-must-confirm, plus the
//! majority-style counterexample fixture that proves every other family
//! unsound.
//!
//! Responsibilities: [`SourceId`] (a source of evidence), [`ClaimSupport`]
//! (the partial per-source stance record: confirmed, denied, or silent),
//! [`AuthorityRule`] + [`accept`] (accepted iff every named source
//! confirmed; a recorded denial of a named source rejects; otherwise
//! untested), [`conjunction`] (the pointwise composition law
//! confirmed(A∧B) = confirmed(A) ∩ confirmed(B), denied(A∧B) =
//! denied(A) ∪ denied(B)), [`MajorityRule`] + [`accept_majority`] (the
//! counterexample fixture — never a sound acceptance rule), and
//! [`Decision`] (the three arms Accepted/Rejected/Untested) — plus
//! [`ClaimStatus`] + [`status`] (the claim-status triad established /
//! unknown / conflict over the same record, refuted deliberately
//! unrepresentable: beads `catherine-25y`, design note
//! `docs/design/claim-status-quad-2026-12-29.md`).
//!
//! Rationale: acceptance must distribute over conjunction —
//! accept(A AND B) = accept(A) AND accept(B) — or per-claim and joint
//! verdicts disagree. Over a three-source pool the exhaustive check
//! leaves exactly the coordinate conjunctions (the design note's §The
//! exhaustive check): the only non-degenerate distributors are the
//! named-source all-must-confirm rules, and the majority fixture shows
//! the failure concretely (two majority-approved claims whose
//! conjunction lacks majority support). No sheaf/site machinery is
//! added: the expressibility row `sheaf-site-machinery` stays `gap`.
//! This is a stub surface: every body is `todo!`, red-gated by
//! `tests/authority_rule_red.rs` and `tests/claim_status_red.rs`
//! until the kernel implements them.

use crate::model::Ident;
use std::collections::BTreeSet;

/// A source whose recorded stance backs or sinks a claim.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceId(pub String);

/// A claim's stance record: which sources confirmed it, which denied
/// it, and (by absence from both sets) which have no recorded stance.
/// Composition under [`conjunction`] is the design note's formal law.
///
/// Constructors must enforce `confirmed ∩ denied = ∅` — a source in
/// both sets is a fourth stance the design excludes; if one ever occurs
/// it counts as unconfirmed (neither), and accept_majority must not
/// count it as a confirmation vote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimSupport {
    /// Sources that confirmed the claim.
    pub confirmed: BTreeSet<SourceId>,
    /// Sources that denied the claim.
    pub denied: BTreeSet<SourceId>,
}

/// The sound acceptance rule: all named sources must have confirmed.
/// Support from sources outside `requires_sources` never contributes —
/// the accepted set is exactly the named-source intersection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorityRule {
    /// The rule's declared name.
    pub name: Ident,
    /// The sources whose unanimous confirmation the claim needs.
    pub requires_sources: BTreeSet<SourceId>,
}

/// The counterexample fixture, never a sound acceptance rule: a quorum
/// of a declared source pool must confirm. It exists so the red test
/// can pin the violation of the acceptance law — two majority-approved
/// claims whose conjunction lacks majority support (design note §The
/// majority counterexample).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MajorityRule {
    /// The rule's declared name.
    pub name: Ident,
    /// The pool over which the quorum counts.
    pub pool: BTreeSet<SourceId>,
    /// The minimum confirmation count that accepts.
    pub quorum: usize,
}

/// The verdict of an acceptance rule over one claim record. `Untested`
/// is an explicit non-answer (a required source has no recorded
/// stance), never a silent accept or reject.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Every required source confirmed (all-must-confirm), or the
    /// quorum is met (majority fixture).
    Accepted,
    /// A required source is recorded denied (all-must-confirm), or the
    /// quorum is unreachable even if every silent pool member
    /// confirmed (majority fixture).
    Rejected,
    /// No recorded denial, but not every required stance is on record
    /// (all-must-confirm), or the quorum is still reachable
    /// (majority fixture).
    Untested,
}

/// Compose the support of two atomic claims into the support of their
/// conjunction, per the design note's formal statement: confirmation
/// intersects, denial unions, silence on either conjunct is silence on
/// the conjunction.
///
/// todo: implement per docs/design/authority-rules-2026-12-29.md §Formal
/// statement; the red tests pin the law accept(A∧B) = accept(A) ∧
/// accept(B) for the all-must-confirm rule only.
pub fn conjunction(left: &ClaimSupport, right: &ClaimSupport) -> ClaimSupport {
    let _ = (left, right);
    todo!("docs/design/authority-rules-2026-12-29.md §Formal statement")
}

/// Decide a claim under the named-source all-must-confirm rule:
/// `Rejected` when some named source is recorded denied (one recorded
/// refusal of a required source sinks the claim even if others are
/// silent), `Accepted` when every named source is confirmed, `Untested`
/// otherwise. Outside support never contributes.
///
/// todo: implement per docs/design/authority-rules-2026-12-29.md §API
/// shape; the soundness theorem (acceptance distributes over
/// conjunction) is the design note's exhaustive check over 3 sources.
pub fn accept(rule: &AuthorityRule, claim_support: &ClaimSupport) -> Decision {
    let _ = (rule, claim_support);
    todo!("docs/design/authority-rules-2026-12-29.md §API shape")
}

/// Decide a claim under the majority-style fixture rule. This family
/// violates the acceptance law — the red test's counterexample — and is
/// part of the surface as a fixture, never as a sound acceptance rule.
///
/// todo: implement per docs/design/authority-rules-2026-12-29.md §The
/// majority counterexample: `Accepted` when |confirmed ∩ pool| ≥
/// quorum, `Rejected` when quorum is unreachable even if every silent
/// pool member confirmed, `Untested` otherwise.
pub fn accept_majority(rule: &MajorityRule, claim_support: &ClaimSupport) -> Decision {
    let _ = (rule, claim_support);
    todo!("docs/design/authority-rules-2026-12-29.md §The majority counterexample")
}

/// The status of a claim record under an authority rule: the serving
/// quad (established/refuted/unknown/conflict — Claude session 98fe9118
/// t3) mapped onto what the kernel can honestly name. Exactly three
/// variants are constructible — `Refuted` does not exist and must
/// never: refuting requires declared-complete sources, the kernel
/// declares no source complete, and `Decision::Rejected` is one
/// recorded refusal with the others possibly silent — incomplete
/// negative evidence, not exhaustion. Silence never counts as a
/// negative (beads `catherine-25y`, design note
/// `docs/design/claim-status-quad-2026-12-29.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimStatus {
    /// Every required source confirmed (`accept == Accepted`, the
    /// empty-required vacuous rule included).
    Established,
    /// No denial with a required stance missing (`accept == Untested`),
    /// or a denial with no confirmation on record — an open question,
    /// never a settled negative.
    Unknown,
    /// The required sources disagree: at least one required source
    /// confirmed and at least one required source denied, so `accept`
    /// returns `Rejected` for a reason the acceptance arm alone hides.
    Conflict,
}

/// Classify a claim record under the named-source all-must-confirm
/// rule: `accept` refined by one recorded bit (design note §The
/// classification law). `Established` ⇔ `accept == Accepted`;
/// `Conflict` ⇔ `accept == Rejected` ∧ some required source confirmed;
/// `Unknown` otherwise — a denial without any confirmation is not
/// refutation, it is an open question. Conflict is a property of the
/// record, evaluated before acceptance, scoped to `requires_sources`;
/// it does not distribute over [`conjunction`] (statuses classify
/// records; acceptance composes them).
///
/// todo: implement per
/// docs/design/claim-status-quad-2026-12-29.md §The classification
/// law; the red tests pin the law rows and the non-distribution of
/// conflict.
pub fn status(rule: &AuthorityRule, claim_support: &ClaimSupport) -> ClaimStatus {
    let _ = (rule, claim_support);
    todo!("docs/design/claim-status-quad-2026-12-29.md §The classification law")
}
