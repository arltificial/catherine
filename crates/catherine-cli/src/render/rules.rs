//! Purpose: the rule-lens payload (`catherine rules`, task 8) — the
//! envelope's `data` and the one-line-per-finding human rendering.
//!
//! Responsibilities: build the one rules-envelope path (the Decision-1
//! findings verbatim under `data.findings`, the outcome state, and the
//! exact scope of a bounded non-answer) and render each finding on one
//! line as kind + witness summary, resolving rule indices to their
//! declared names.
//!
//! Rationale: the kernel's `Finding` serialization is the contract — the
//! CLI prints it, never re-serializes it (the `findings_envelope`
//! precedent). The human line is deliberately one line per finding (the
//! rules surface is a table review, not the §5 equation transcript), and
//! every witness shape has an arm — including a programmatically
//! assembled pullback, which names its declaration index and offender
//! instead of panicking — so the lens is total over the taxonomy. A
//! bounded non-answer keeps its own honest line: `UNKNOWN` is never
//! rendered as clean.

use super::CLI_VERSION;
use catherine_core::findings::{
    ContradictionWitness, DomainQuestion, Finding, FindingKind, GranularityCase, PullbackWitness,
    ViolationWitness,
};
use catherine_core::model::{Arrow, Ident, RulePresentation};
use catherine_core::rule_lens::RuleScope;
use genesis::envelope::{Envelope, EnvelopeKind, Warning};
use serde::Serialize;
use std::collections::BTreeMap;

/// The exact scope a budget-bounded non-answer explored: declared value
/// counts per column and the candidate count materialized.
#[derive(Serialize)]
pub struct RuleScopeView {
    pub columns: BTreeMap<String, usize>,
    pub candidates_explored: usize,
}

impl RuleScopeView {
    pub fn of(scope: &RuleScope) -> Self {
        Self {
            columns: scope
                .columns
                .iter()
                .map(|(column, &size)| (column.0.clone(), size))
                .collect(),
            candidates_explored: scope.candidates_explored,
        }
    }
}

/// The rules payload: the epistemic outcome (`"analyzed"` or
/// `"unknown"`), the explored scope only for a non-answer, and the
/// kernel's findings verbatim.
#[derive(Serialize)]
pub struct RulesData<'a> {
    pub outcome: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<RuleScopeView>,
    pub findings: &'a [Finding],
}

/// The one rules-envelope path: kind `Check` (the payload carries
/// findings), empty hints, the caller's warnings alongside the data.
pub fn rules_envelope<'a>(
    findings: &'a [Finding],
    scope: Option<&RuleScope>,
    warnings: Vec<Warning>,
) -> Envelope<RulesData<'a>> {
    let (outcome, scope) = match scope {
        Some(scope) => ("unknown", Some(RuleScopeView::of(scope))),
        None => ("analyzed", None),
    };
    Envelope::success(
        CLI_VERSION,
        EnvelopeKind::Check,
        RulesData {
            outcome,
            scope,
            findings,
        },
        warnings,
        Vec::new(),
    )
}

/// The human lines: one line per finding (kind + witness summary), or
/// the honest clean line when the analysis completed with no findings.
pub fn render_rules(
    findings: &[Finding],
    presentation: &RulePresentation,
    arrows: &BTreeMap<Ident, Arrow>,
) -> Vec<String> {
    let mut lines: Vec<String> = findings
        .iter()
        .map(|finding| finding_line(finding, presentation, arrows))
        .collect();
    if lines.is_empty() {
        lines.push("rules: clean — no findings over the declared domain".to_string());
    }
    lines
}

/// One finding as a single line: the kind, the witness facts, and the
/// non-default epistemic label.
fn finding_line(
    finding: &Finding,
    presentation: &RulePresentation,
    arrows: &BTreeMap<Ident, Arrow>,
) -> String {
    let head = match &finding.kind {
        FindingKind::Violation(witness) => violation_head(witness, presentation),
        FindingKind::Underconstraint(witness) => underconstraint_head(&witness.case, arrows),
        FindingKind::Redundant(witness) => format!(
            "redundant: {} derives from {}",
            super::side_string(&witness.derivable, &witness.reducing, arrows),
            super::side_string(&witness.reducing, &witness.derivable, arrows)
        ),
        FindingKind::Contradiction(witness) => contradiction_head(witness),
        FindingKind::Dangling(witness) => format!(
            "dangling: arrow {} at row #{}",
            witness.arrow.0, witness.src.0
        ),
        FindingKind::Granularity(witness) => granularity_head(&witness.case, witness.arrows.len()),
    };
    format!("{head}{}", label_suffix(finding))
}

/// The rule-lens line's granularity head (ticket `catherine-kw9.3`):
/// the calibrated shape facts, so the line stays total over every
/// finding kind the shared path can deliver.
fn granularity_head(case: &GranularityCase, arrows: usize) -> String {
    match case {
        GranularityCase::OverCap { cap, rows } => {
            format!("granularity: {arrows} arrows over {rows} rows exceeds the cap {cap}")
        }
        GranularityCase::Unnamed { stored } => format!(
            "granularity: {arrows} of {} arrows declare no stored column",
            arrows + stored
        ),
    }
}

/// One violation's line head: an arm per witness shape. The rule lens
/// emits equation witnesses only; the key, naturality, coproduct, and
/// pullback arms keep the line total for programmatically assembled
/// witnesses — the pullback arm names the declaration's index and the
/// verdict's offender.
fn violation_head(witness: &ViolationWitness, presentation: &RulePresentation) -> String {
    match witness {
        ViolationWitness::Equation(witness) => format!(
            "violation: rules `{}` and `{}` disagree on input #{}",
            rule_name(presentation, witness.lhs.0),
            rule_name(presentation, witness.rhs.0),
            witness.row.0
        ),
        ViolationWitness::Key(witness) => format!(
            "violation: key-{} collides on rows #{} and #{}",
            witness.key, witness.rows[0].0, witness.rows[1].0
        ),
        ViolationWitness::Pullback(witness) => format!(
            "violation: pullback-{} {}",
            witness.pullback(),
            pullback_offender(witness)
        ),
        witness => simple_head(witness).expect("every witness shape has a total head"),
    }
}

/// The naturality, coproduct, and migration-naturality heads: the rule
/// lens never emits these shapes, but the line stays total for
/// programmatically assembled witnesses.
fn simple_head(witness: &ViolationWitness) -> Option<String> {
    Some(match witness {
        ViolationWitness::Naturality(witness) => format!(
            "violation: naturality of {} at row #{}",
            witness.arrow.0, witness.source_row.0
        ),
        ViolationWitness::Coproduct(witness) => format!(
            "violation: coproduct-{} at row #{}",
            witness.coproduct, witness.row.0
        ),
        // Interim honest arm (see render.rs's matching arm).
        ViolationWitness::MigrationNaturality(witness) => format!(
            "violation: migration naturality {} ; migrate",
            witness.operation.0
        ),
        _ => return None,
    })
}

/// The pullback verdict's offender in text: the failed row, the
/// uncovered pair, or the duplicate-projecting row pair.
fn pullback_offender(witness: &PullbackWitness) -> String {
    match witness {
        PullbackWitness::Commutes { row, .. } => format!("at row #{}", row.0),
        PullbackWitness::Covers { pair, .. } => {
            format!("uncovered pair #{}, #{}", pair[0].0, pair[1].0)
        }
        PullbackWitness::Unique { rows, .. } => {
            format!(
                "duplicate projection at rows #{}, #{}",
                rows[0].0, rows[1].0
            )
        }
    }
}

/// The underconstraint head: the uncovered input class or the parallel
/// paths, with the witness ids in text.
fn underconstraint_head(case: &DomainQuestion, arrows: &BTreeMap<Ident, Arrow>) -> String {
    match case {
        DomainQuestion::UncoveredInputs { class, examples } => {
            let rows = examples
                .iter()
                .map(|row| row.0.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            format!("underconstraint: uncovered inputs {class} (examples {rows})")
        }
        DomainQuestion::ParallelPaths { lhs, rhs } => format!(
            "underconstraint: parallel paths {} / {}",
            super::side_string(lhs, rhs, arrows),
            super::side_string(rhs, lhs, arrows)
        ),
    }
}

/// The contradiction head: the explicit scope in family order (`eq`,
/// `key`, `coproduct`, `pullback`); an empty scope names the accepted
/// constraints enforced.
pub(super) fn contradiction_head(witness: &ContradictionWitness) -> String {
    let mut named: Vec<String> = Vec::new();
    for (family, ids) in [
        ("eq", &witness.scope),
        ("key", &witness.keys),
        ("coproduct", &witness.coproducts),
        ("pullback", &witness.pullbacks),
    ] {
        named.extend(ids.iter().map(|index| format!("{family}-{index}")));
    }
    let scope = if named.is_empty() {
        "accepted constraints".to_string()
    } else {
        named.join(", ")
    };
    format!("contradiction: {scope} admit no instance")
}

/// The non-default epistemic weight as rendered text; `executed` stays
/// off the line (the §5 renderer's byte-reproducibility rule).
fn label_suffix(finding: &Finding) -> &'static str {
    match finding.label {
        catherine_core::findings::EpistemicLabel::Executed => "",
        catherine_core::findings::EpistemicLabel::Hypothesized => " (hypothesized)",
        catherine_core::findings::EpistemicLabel::Unknown => " (unknown)",
    }
}

/// A rule index as its declared name; the bare index is the totality
/// fallback for a programmatically assembled witness.
fn rule_name(presentation: &RulePresentation, index: usize) -> String {
    presentation
        .rules
        .get(index)
        .map(|rule| rule.name.0.clone())
        .unwrap_or_else(|| format!("#{index}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use catherine_core::findings::{EpistemicLabel, EquationWitness, ViolationWitness};
    use catherine_core::model::{Ident, Path, RowId, Rule};

    fn table() -> RulePresentation {
        RulePresentation {
            domain: Ident("Input".to_string()),
            columns: BTreeMap::new(),
            rules: vec![
                Rule {
                    name: Ident("small".to_string()),
                    predicate: catherine_core::model::Predicate::And(Vec::new()),
                    action: "small".to_string(),
                },
                Rule {
                    name: Ident("large".to_string()),
                    predicate: catherine_core::model::Predicate::And(Vec::new()),
                    action: "large".to_string(),
                },
            ],
            policy: None,
        }
    }

    #[test]
    fn each_finding_renders_on_one_line() {
        let findings = sample_findings();
        let lines = render_rules(&findings, &table(), &BTreeMap::new());
        assert_eq!(lines.len(), 3, "exactly one line per finding");
        assert_eq!(
            lines[0],
            "underconstraint: uncovered inputs age = 70 (examples 3) (hypothesized)"
        );
        assert_eq!(
            lines[1],
            "violation: rules `small` and `large` disagree on input #1"
        );
        assert_eq!(lines[2], "redundant: even derives from all");
    }

    /// One finding per rendered shape (the test's fixtures).
    fn sample_findings() -> Vec<Finding> {
        vec![
            uncovered_inputs_finding(),
            equation_violation_finding(),
            redundant_finding(),
        ]
    }

    fn finding(kind: FindingKind, label: EpistemicLabel) -> Finding {
        Finding { label, kind }
    }

    /// The underconstraint shape: an uncovered-input domain question.
    fn uncovered_inputs_finding() -> Finding {
        finding(
            FindingKind::Underconstraint(catherine_core::findings::UnderconstraintWitness {
                case: DomainQuestion::UncoveredInputs {
                    class: "age = 70".to_string(),
                    examples: vec![RowId(3)],
                },
                question: "which action applies?".to_string(),
            }),
            EpistemicLabel::Hypothesized,
        )
    }

    /// The violation shape: the two rules disagree on input #1.
    fn equation_violation_finding() -> Finding {
        finding(
            FindingKind::Violation(ViolationWitness::Equation(EquationWitness {
                equation: 0,
                row: RowId(1),
                lhs: RowId(0),
                rhs: RowId(1),
            })),
            EpistemicLabel::Executed,
        )
    }

    /// The redundant shape: one path derives from another.
    fn redundant_finding() -> Finding {
        finding(
            FindingKind::Redundant(catherine_core::findings::RedundantWitness {
                derivable: Path(vec![Ident("even".to_string())]),
                reducing: Path(vec![Ident("all".to_string())]),
            }),
            EpistemicLabel::Executed,
        )
    }

    #[test]
    fn a_clean_analysis_says_so() {
        assert_eq!(
            render_rules(&[], &table(), &BTreeMap::new()),
            vec!["rules: clean — no findings over the declared domain".to_string()]
        );
    }
}
