//! Purpose: the rule lens as a taxonomy producer (openspec change
//! `add-rule-lens` phase B, task 6; design.md Decision 1) — maps the
//! kernel's structural analysis onto the existing finding kinds, with
//! bounded enumeration and `UNKNOWN { scope }` on budget expiry.
//!
//! Responsibilities: [`rule_lens`] runs `catherine-core`'s bounded rule
//! analysis under the shared [`ScopeCaps::max_candidates`] budget and
//! returns either the mapped findings or the exact [`RuleScope`] explored;
//! [`findings`] maps an already-computed analysis: gap → `underconstraint`
//! (`hypothesized`, `UncoveredInputs` with the class and dense example
//! indices), overlap under `DeclaredDisjoint` → `violation` (`executed`),
//! shadow → `redundant` (`executed`, the rule and the earlier rules
//! covering it), derivable → `redundant` (`executed`, the rule and its two
//! combining factors). Output is sorted by the taxonomy's total order.
//!
//! Witness encoding (no new finding variants exist — Decision 1): gap uses
//! the reserved `DomainQuestion::UncoveredInputs` arm; shadow/derivable use
//! `RedundantWitness` with rule names as one-element/two-element paths.
//! An overlap has no dedicated witness shape, so it reuses
//! `EquationWitness` as the declared-disjointness claim: `equation` is the
//! lower-indexed colliding rule, `row` is the witness input's dense
//! enumeration index, and `lhs`/`rhs` are the two colliding rule indices.
//! One violation is emitted per (pair, shared input), so the witness set is
//! exact rather than a summary.
//!
//! The selector-collision analysis (ticket `catherine-8qm`) reuses
//! [`KeyWitness`] — the established two-rows-collide encoding: `key` is the
//! shared input's dense enumeration index (the selector), `rows` are the two
//! colliding rule indices ascending as [`RowId`]s. A collision is two rule
//! rows sharing one input under one selector with the same declared action
//! (two stored rows for one artifact); it is a finding only under
//! `Policy::DeclaredDisjoint`, one per (pair, shared input). Under a priority
//! policy the pair is order-resolved — shadow-class, never a collision — so
//! no finding is emitted (Decision 3: no precedence implied that was never
//! declared, and never the reverse).
//!
//! Rationale: the kernel never imports the taxonomy (structural facts stay
//! inspectable and testable on their own); the analysis layer owns the
//! label/witness mapping and the shared budget, exactly as it does for the
//! P4 producers. Overlap with no declared policy is a diagnostic in the
//! analysis (`RuleClass::Overlap`) but maps to no finding — Decision 1
//! pins overlap only under `DeclaredDisjoint`, and Decision 3 forbids
//! implying precedence that was never declared.
//!
//! Phase C's [`discover`] checks a candidate table against declared
//! input→output examples and reports the uncovered and differing ones
//! under the same taxonomy mapping, scoped over the supplied sample.

mod discovery;

pub use discovery::{discover, DiscoveryError, DiscoveryReport, RuleExample};

use crate::bounds::{redundant_finding, uncovered_inputs_finding, ScopeCaps};
use catherine_core::findings::{
    EpistemicLabel, EquationWitness, Finding, FindingKind, KeyWitness, ViolationWitness,
};
use catherine_core::model::{Ident, Literal, Path, Policy, RowId, RulePresentation};
use catherine_core::rule_lens::{
    analyze_with_bounds, RuleAnalysis, RuleCollision, RuleDomain, RuleOutcome, RuleOverlap,
    RuleScope,
};

/// The rule lens's bounded result: mapped findings, or the exact scope of
/// a budget-bounded non-answer. Never a partial finding set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleLensOutcome {
    /// Exhaustion completed within the budget; the mapped findings.
    Findings(Vec<Finding>),
    /// The candidate budget expired: `UNKNOWN { scope }`.
    Unknown {
        /// The exact scope explored.
        scope: RuleScope,
    },
}

/// Run the bounded rule lens under the shared scope caps and map the
/// result onto the findings taxonomy.
pub fn rule_lens(
    presentation: &RulePresentation,
    domain: &RuleDomain,
    caps: &ScopeCaps,
) -> RuleLensOutcome {
    match analyze_with_bounds(presentation, domain, caps.max_candidates) {
        RuleOutcome::Analyzed(analysis) => {
            RuleLensOutcome::Findings(findings(presentation, domain, &analysis))
        }
        RuleOutcome::Unknown { scope } => RuleLensOutcome::Unknown { scope },
    }
}

/// Map a completed analysis onto the existing finding kinds (Decision 1),
/// sorted by the taxonomy's total order.
pub fn findings(
    presentation: &RulePresentation,
    domain: &RuleDomain,
    analysis: &RuleAnalysis,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    findings.extend(gap_finding(domain, analysis));
    if presentation.policy == Some(Policy::DeclaredDisjoint) {
        findings.extend(overlap_findings(analysis));
        findings.extend(collision_findings(analysis));
    }
    findings.extend(shadow_findings(presentation, analysis));
    findings.extend(derivable_findings(presentation, analysis));
    findings.sort();
    findings
}

/// The gap finding: `underconstraint`/`hypothesized` naming the first
/// uncovered input as the class and every uncovered input as an example.
fn gap_finding(domain: &RuleDomain, analysis: &RuleAnalysis) -> Option<Finding> {
    let first = analysis.gap.first().copied()?;
    let class = render_input(domain, &analysis.inputs[first]);
    let examples = analysis.gap.iter().map(|&input| RowId(input)).collect();
    Some(uncovered_inputs_finding(class, examples))
}

/// One violation per (colliding pair, shared input). See the module docs
/// for the `EquationWitness` encoding.
fn overlap_findings(analysis: &RuleAnalysis) -> Vec<Finding> {
    let mut findings = Vec::new();
    for overlap in &analysis.overlaps {
        for &input in &overlap.shared {
            findings.push(overlap_finding(overlap, input));
        }
    }
    findings
}

fn overlap_finding(overlap: &RuleOverlap, input: usize) -> Finding {
    Finding {
        label: EpistemicLabel::Executed,
        kind: FindingKind::Violation(ViolationWitness::Equation(EquationWitness {
            equation: overlap.left,
            row: RowId(input),
            lhs: RowId(overlap.left),
            rhs: RowId(overlap.right),
        })),
    }
}

/// One violation per colliding row pair. See the module docs for the
/// `KeyWitness` encoding (ticket `catherine-8qm`).
fn collision_findings(analysis: &RuleAnalysis) -> Vec<Finding> {
    analysis
        .collisions
        .iter()
        .flat_map(|collision| collision_findings_for(collision))
        .collect()
}

fn collision_findings_for(collision: &RuleCollision) -> Vec<Finding> {
    let rows = [RowId(collision.left), RowId(collision.right)];
    collision
        .shared
        .iter()
        .map(|&input| Finding {
            label: EpistemicLabel::Executed,
            kind: FindingKind::Violation(ViolationWitness::Key(KeyWitness {
                key: input,
                rows,
            })),
        })
        .collect()
}

/// One redundant finding per dead rule: the rule reduces to the earlier
/// rules whose regions meet it.
fn shadow_findings(presentation: &RulePresentation, analysis: &RuleAnalysis) -> Vec<Finding> {
    let Some(shadow) = &analysis.shadow else {
        return Vec::new();
    };
    shadow
        .iter()
        .map(|&rule| {
            redundant_finding(
                Path(vec![rule_name(presentation, rule)]),
                Path(covering_rules(presentation, analysis, rule)),
            )
        })
        .collect()
}

/// The earlier rules whose regions intersect a shadowed rule's region —
/// together they cover it by the definition of an empty effective region.
fn covering_rules(
    presentation: &RulePresentation,
    analysis: &RuleAnalysis,
    rule: usize,
) -> Vec<Ident> {
    (0..rule)
        .filter(|&earlier| !analysis.regions[earlier].is_disjoint(&analysis.regions[rule]))
        .map(|earlier| rule_name(presentation, earlier))
        .collect()
}

/// One redundant finding per derivable rule: the rule and its two
/// combining factors, ascending.
fn derivable_findings(presentation: &RulePresentation, analysis: &RuleAnalysis) -> Vec<Finding> {
    analysis
        .derivable
        .iter()
        .map(|derivation| {
            let reducing = derivation
                .factors
                .iter()
                .map(|&factor| rule_name(presentation, factor))
                .collect();
            redundant_finding(
                Path(vec![rule_name(presentation, derivation.rule)]),
                Path(reducing),
            )
        })
        .collect()
}

fn rule_name(presentation: &RulePresentation, index: usize) -> Ident {
    presentation.rules[index].name.clone()
}

/// Render an input as `column = value` pairs for the gap class name.
fn render_input(domain: &RuleDomain, input: &[Literal]) -> String {
    let parts: Vec<String> = domain
        .columns()
        .iter()
        .zip(input)
        .map(|(column, value)| format!("{} = {}", column.0, render_literal(value)))
        .collect();
    if parts.is_empty() {
        "the empty input".to_string()
    } else {
        parts.join(", ")
    }
}

fn render_literal(value: &Literal) -> String {
    match value {
        Literal::Int(value) => value.to_string(),
        Literal::Bool(value) => value.to_string(),
        Literal::String(value) => format!("{value:?}"),
    }
}

#[cfg(test)]
mod collision_tests {
    use super::*;
    use catherine_core::model::{CmpOp, ColumnType, Predicate, Rule};
    use catherine_core::rule_lens::analyze;
    use std::collections::BTreeMap;

    /// One rule over the single string column `sel`, accepting exactly the
    /// value `value` and declaring `action`.
    fn rule(name: &str, value: &str, action: &str) -> Rule {
        Rule {
            name: Ident(name.to_string()),
            predicate: Predicate::Cmp {
                column: Ident("sel".to_string()),
                op: CmpOp::Eq,
                value: Literal::String(value.to_string()),
            },
            action: action.to_string(),
        }
    }

    /// A one-column presentation and its one-value domain.
    fn table(rules: Vec<Rule>, policy: Option<Policy>) -> (RulePresentation, RuleDomain) {
        let presentation = RulePresentation {
            domain: Ident("Capture".to_string()),
            columns: [(Ident("sel".to_string()), ColumnType::String)]
                .into_iter()
                .collect::<BTreeMap<_, _>>(),
            rules,
            policy,
        };
        let domain = RuleDomain::from_presentation(
            &presentation,
            [(
                Ident("sel".to_string()),
                vec![
                    Literal::String("s1".to_string()),
                    Literal::String("s2".to_string()),
                ],
            )]
            .into_iter()
            .collect(),
        )
        .expect("domain matches");
        (presentation, domain)
    }

    fn key_findings(findings: &[Finding]) -> Vec<&KeyWitness> {
        findings
            .iter()
            .filter_map(|finding| match &finding.kind {
                FindingKind::Violation(ViolationWitness::Key(witness)) => Some(witness),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_collision_table_fires_one_key_finding_per_shared_input() {
        let (table, domain) = table(
            vec![rule("cap_a", "s1", "h"), rule("cap_b", "s1", "h")],
            Some(Policy::DeclaredDisjoint),
        );
        let findings = findings(&table, &domain, &analyze(&table, &domain));
        let keys = key_findings(&findings);
        assert_eq!(keys.len(), 1, "one collision on the shared input");
        assert_eq!(keys[0].key, 0, "the shared input's dense index");
        assert_eq!(keys[0].rows, [RowId(0), RowId(1)]);
    }

    #[test]
    fn a_priority_policy_resolves_the_pair_so_no_collision_fires() {
        let (priority, domain) = table(
            vec![rule("cap_a", "s1", "h"), rule("cap_b", "s1", "h")],
            Some(Policy::PriorityOrder),
        );
        let analysis = analyze(&priority, &domain);
        let fired = findings(&priority, &domain, &analysis);
        assert!(
            key_findings(&fired).is_empty(),
            "order-resolved pairs are shadow-class, never collisions"
        );
        let (first_match, domain) = table(
            vec![rule("cap_a", "s1", "h"), rule("cap_b", "s1", "h")],
            Some(Policy::FirstMatch),
        );
        let analysis = analyze(&first_match, &domain);
        let matched = findings(&first_match, &domain, &analysis);
        assert!(key_findings(&matched).is_empty());
    }

    #[test]
    fn a_collision_free_table_is_clean() {
        // Same input region but different actions: an overlap, not a
        // collision — and disjoint regions: nothing at all.
        let (overlap_table, domain) = table(
            vec![rule("cap_a", "s1", "h"), rule("cap_b", "s1", "h2")],
            Some(Policy::DeclaredDisjoint),
        );
        let analysis = analyze(&overlap_table, &domain);
        assert!(analysis.collisions.is_empty());
        assert!(key_findings(&findings(&overlap_table, &domain, &analysis)).is_empty());
        let (floor_table, domain) = table(
            vec![rule("cap_a", "s1", "h"), rule("cap_b", "s2", "h2")],
            Some(Policy::DeclaredDisjoint),
        );
        let analysis = analyze(&floor_table, &domain);
        assert!(analysis.collisions.is_empty());
        assert!(findings(&floor_table, &domain, &analysis).is_empty());
    }

    #[test]
    fn a_zero_budget_is_unknown_never_a_partial_finding_set() {
        let (table, domain) = table(
            vec![rule("cap_a", "s1", "h"), rule("cap_b", "s1", "h")],
            Some(Policy::DeclaredDisjoint),
        );
        match rule_lens(&table, &domain, &ScopeCaps {
            max_candidates: 0,
            ..ScopeCaps::default()
        }) {
            RuleLensOutcome::Unknown { .. } => {}
            other => panic!("a zero budget is UNKNOWN, got {other:?}"),
        }
    }
}
