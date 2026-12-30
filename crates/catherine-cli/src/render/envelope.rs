//! Purpose: the deduplicated genesis-vibes envelope construction — one
//! path per envelope shape for every subcommand.
//!
//! Responsibilities: build the findings envelope (the kernel's
//! `Vec<Finding>` under `data.findings`, no reshaping), the error
//! envelope (the kernel's labeled error data under the envelope's
//! `ErrorResult` form), and the config-loading warning.
//!
//! Rationale: one envelope shape — the genesis `Check`/`List` kinds
//! over the same envelope, no second shape; Invariant 3.2.5 keeps
//! remediation non-empty by construction.

use super::errors::LabeledError;
use super::CLI_VERSION;
use catherine_analysis::obstructions::Family;
use catherine_core::checks::ExecutionScope;
use catherine_core::findings::Finding;
use catherine_core::model::Ident;
use genesis::envelope::{Envelope, EnvelopeKind, ErrorResult, RemediationEntry, Warning};
use serde::Serialize;

/// The findings payload: P2's serialization verbatim — the kernel's
/// `Vec<Finding>` under `data.findings`, no reshaping — plus the
/// additive `data.scope` (openspec change `add-execution-scope`): what
/// the producing walk actually executed. Present on every check/findings
/// payload (zeros are the honest empty scope); absent only for the
/// findings-bearing lenses that execute no accepted constraints over an
/// instance (the naturality lens), whose bytes stay frozen.
#[derive(Serialize)]
pub struct FindingsData<'a> {
    pub findings: &'a [Finding],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<&'a ExecutionScope>,
}

/// The one findings-envelope path both subcommands share: kind `Check`,
/// empty hints, the caller's warnings carried alongside the data.
pub fn findings_envelope<'a>(
    findings: &'a [Finding],
    scope: Option<&'a ExecutionScope>,
    warnings: Vec<Warning>,
) -> Envelope<FindingsData<'a>> {
    Envelope::success(
        CLI_VERSION,
        EnvelopeKind::Check,
        FindingsData { findings, scope },
        warnings,
        Vec::new(),
    )
}

/// One finding with its composition source attribution: the finding's
/// fields flattened verbatim (the single-document encoding is unchanged),
/// plus an additive `source` list naming the documents that declared the
/// violated constraint and its referenced paths. Absent for
/// single-document runs.
#[derive(Clone, Serialize)]
pub struct SourcedFinding {
    #[serde(flatten)]
    pub finding: Finding,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<Vec<String>>,
}

/// The multi-document findings payload (the same `data.findings` array,
/// each element carrying the additive `source` field, plus the joint
/// walk's `scope` — the composition's totals, always present on the
/// check/findings composition; the underconstraint lens composition
/// executes no accepted constraints over an instance and stays
/// scope-free).
#[derive(Serialize)]
pub struct SourcedFindingsData {
    pub findings: Vec<SourcedFinding>,
    /// The failed-gluing families over the anchored findings (beads
    /// `catherine-gfp` convention, `catherine-svn` surface) — skipped
    /// when empty, so every pre-existing envelope stays byte-identical.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub obstructions: Vec<FamilyDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<ExecutionScope>,
}

/// The wire shape of one family over the composition's findings: the
/// shared object the conflicts cluster on, the member count, the
/// distinct arrows involved, and the member findings in walk order.
#[derive(Serialize)]
pub struct FamilyDto {
    pub entity: String,
    pub count: usize,
    pub arrows: Vec<String>,
    pub members: Vec<SourcedFinding>,
}

impl FamilyDto {
    /// The DTO for each family, entities and arrows copied out of the
    /// schema borrows, members cloned (the findings are small).
    pub fn vec<'a>(families: &[Family<'a, Ident, SourcedFinding>]) -> Vec<FamilyDto> {
        families
            .iter()
            .map(|family| FamilyDto {
                entity: family.entity.0.clone(),
                count: family.count,
                arrows: family.arrows.iter().map(|arrow| arrow.0.clone()).collect(),
                members: family
                    .members
                    .iter()
                    .map(|member| (*member).clone())
                    .collect(),
            })
            .collect()
    }
}

/// The multi-document findings envelope: the same kind and warnings
/// channels as [`findings_envelope`], with source attribution added to
/// every finding the glue can attribute.
pub fn sourced_findings_envelope(
    findings: Vec<SourcedFinding>,
    obstructions: Vec<FamilyDto>,
    scope: Option<ExecutionScope>,
    warnings: Vec<Warning>,
) -> Envelope<SourcedFindingsData> {
    Envelope::success(
        CLI_VERSION,
        EnvelopeKind::Check,
        SourcedFindingsData {
            findings,
            obstructions,
            scope,
        },
        warnings,
        Vec::new(),
    )
}

/// The disjoint-union warning: two or more jointly checked documents share
/// no declared name, so the run is a union, never a seam check. Named on
/// the envelope's warnings channel instead of a signal-free clean exit.
pub fn empty_composition_warning(documents: &[String]) -> Warning {
    Warning {
        rule_name: "empty_composition_interface".to_string(),
        entity_id: None,
        message: format!(
            "the composition of {} shares no declared names; this is a disjoint union, not a seam check",
            documents.join(", ")
        ),
        suggested_remediation: Some(
            "check that the interface names are spelled identically across the documents, or run each document alone"
                .to_string(),
        ),
    }
}

/// A repeated-input warning: the same document path was passed more than
/// once (canonicalized, or byte-identical when canonicalization fails).
/// The repetition is preserved — the documented multiset rule still counts
/// every occurrence — so this names the duplicate instead of deduplicating
/// it silently.
pub fn duplicate_document_warning(path: &str) -> Warning {
    Warning {
        rule_name: "duplicate_document_input".to_string(),
        entity_id: None,
        message: format!(
            "document path `{path}` was passed more than once; each occurrence is still checked and findings are not deduplicated"
        ),
        suggested_remediation: Some(
            "remove the repeated document path unless the repetition is intentional".to_string(),
        ),
    }
}

/// The one error-envelope path: the envelope's error form with the
/// kernel's labeled error data under it — stable code, message with
/// position, remediation hint (Invariant 3.2.5: remediation non-empty).
pub fn error_envelope(err: &LabeledError, warnings: Vec<Warning>) -> Envelope<ErrorResult> {
    // Invariant 3.2.5 holds by construction: exactly one remediation entry.
    let result = ErrorResult {
        code: err.code.clone(),
        message: err.positioned_message(),
        rule_name: None,
        spec_ref: None,
        entity_id: None,
        unmet_clauses: Vec::new(),
        remediation: vec![RemediationEntry {
            command: "catherine check <model.ct.json>".to_string(),
            description: err.hint.to_string(),
        }],
    };
    Envelope::error(CLI_VERSION, result, warnings)
}

/// A config-loading warning, ruled under `config`.
pub fn config_warning(message: &str) -> Warning {
    Warning {
        rule_name: "config".to_string(),
        entity_id: None,
        message: message.to_string(),
        suggested_remediation: None,
    }
}

/// A search-bound warning: an `--rows` spec naming an undeclared object
/// (catherine-0kw) — the bound is ignored, so the typo is named on the
/// warnings channel instead of silently vanishing.
pub fn unknown_rows_warning(object: &str) -> Warning {
    Warning {
        rule_name: "rows".to_string(),
        entity_id: None,
        message: format!("--rows names undeclared object `{object}`; the bound is ignored"),
        suggested_remediation: Some(format!(
            "spell the bound over a declared object, or declare `{object}` in the schema"
        )),
    }
}

/// A naturality warning: the source document declares no `instance_map`,
/// so there is no claim to execute. Named on the warnings channel instead
/// of returning a silent clean run (the negative matrix's never-silence
/// rule); exit semantics are unchanged.
pub fn missing_instance_map_warning() -> Warning {
    Warning {
        rule_name: "naturality".to_string(),
        entity_id: None,
        message: "the source document declares no `instance_map`; there is no claimed mapping to verify"
            .to_string(),
        suggested_remediation: Some(
            "add an `instance_map` section to the source document (format 1.4), or use `catherine distinguish` for an observational comparison"
                .to_string(),
        ),
    }
}

/// A naturality warning: an arrow's commutation square is undefined on
/// both sides (a dangling cell lies on each composition), so nothing was
/// verified there. Named on the warnings channel instead of reporting a
/// silent clean for an unexecuted square; exit semantics are unchanged.
pub fn unresolved_naturality_square_warning(arrow: &str, source_row: usize) -> Warning {
    Warning {
        rule_name: "unresolved_naturality_square".to_string(),
        entity_id: None,
        message: format!(
            "the commutation square for arrow `{arrow}` at source row {source_row} is undefined on both sides; it cannot be verified"
        ),
        suggested_remediation: Some(
            "declare the arrow's cell on both instances so the square composes, or adjust the instance map"
                .to_string(),
        ),
    }
}

/// A `--follow` warning: an arrow name matching no declared arrow
/// (catherine-348) — the name contributes no edges, so the typo is
/// named on the warnings channel instead of silently vanishing.
pub fn unknown_follow_warning(arrow: &str) -> Warning {
    Warning {
        rule_name: "follow".to_string(),
        entity_id: None,
        message: format!("--follow names undeclared arrow `{arrow}`; it contributes no edges"),
        suggested_remediation: Some(format!(
            "spell the traversal over a declared arrow, or declare `{arrow}` in the schema"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use catherine_core::findings::{
        EpistemicLabel, EquationWitness, Finding, FindingKind, ViolationWitness,
    };
    use catherine_core::model::RowId;

    fn violation() -> Finding {
        Finding {
            label: EpistemicLabel::Executed,
            kind: FindingKind::Violation(ViolationWitness::Equation(EquationWitness {
                equation: 0,
                row: RowId(3),
                lhs: RowId(1),
                rhs: RowId(2),
            })),
        }
    }

    #[test]
    fn findings_envelope_carries_the_suite_shape() {
        let findings = vec![violation()];
        let scope = ExecutionScope {
            constraints_checked: 2,
            rows_evaluated: 7,
            equations_over_zero_rows: 1,
        };
        let envelope = findings_envelope(&findings, Some(&scope), Vec::new());
        let v: serde_json::Value = serde_json::to_value(&envelope).expect("envelope serializes");
        for key in ["ok", "envelope_kind", "data", "warnings", "hints"] {
            assert!(v.get(key).is_some(), "envelope key `{key}` present");
        }
        assert_eq!(v["ok"], true);
        assert_eq!(v["data"]["findings"][0]["kind"], "violation");
        assert_eq!(v["data"]["findings"][0]["witness"]["equation"], 0);
        assert_eq!(
            v["data"]["scope"],
            serde_json::json!({
                "constraints_checked": 2,
                "rows_evaluated": 7,
                "equations_over_zero_rows": 1,
            }),
            "the scope rides on the payload with exactly its three keys"
        );
    }

    #[test]
    fn lens_payloads_stay_scope_free() {
        let findings = vec![violation()];
        let envelope = findings_envelope(&findings, None, Vec::new());
        let v: serde_json::Value = serde_json::to_value(&envelope).expect("envelope serializes");
        assert!(
            v["data"].get("scope").is_none(),
            "a lens that executed no constraints over an instance carries no scope"
        );
    }

    #[test]
    fn error_envelope_carries_code_position_and_hint() {
        let err = LabeledError {
            code: "duplicate_ident".to_string(),
            line: Some(14),
            column: Some(16),
            message: "duplicate arrow ident `in_section`".to_string(),
            hint: "idents must be unique within their collection — rename one of the duplicates",
        };
        let v: serde_json::Value =
            serde_json::to_value(error_envelope(&err, Vec::new())).expect("envelope serializes");
        assert_eq!(v["ok"], false);
        assert_eq!(v["envelope_kind"], "error");
        assert_eq!(v["data"]["code"], "duplicate_ident");
        let message = v["data"]["message"].as_str().expect("message");
        assert!(
            message.contains("line 14") && message.contains("column 16"),
            "{message}"
        );
        assert!(!v["data"]["remediation"]
            .as_array()
            .expect("remediation")
            .is_empty());
    }
}
