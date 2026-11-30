//! Purpose: equation checking — path elements as declared arrows, shared
//! endpoint typing, constraint status, and the canonical equation order.
//! Split out of `parse/schema.rs` so both files stay under the size gate;
//! bodies moved verbatim, no behavior change.
//!
//! Responsibilities: the equation list check (sorted by sort key,
//! presentation order preserved as design Decision 4), the per-equation
//! path/endpoint/status checks, and the path walker behind them.
//!
//! Rationale: an equation is well typed exactly when both composed paths
//! map the same source object to the same target object; the endpoint
//! comparison is the whole typing rule.

use super::schema::{check_ident, check_status, ArrowTable, RawEquation, StatusCheck};
use super::spans::Spans;
use crate::error::ErrorCode;
use crate::model::{Arrow, Equation, Ident, Path};
use std::collections::BTreeMap;

/// One equation path under validation: its raw elements, its pointer
/// base, and the declared arrow table.
struct EqCheck<'a> {
    base: &'a str,
    path: &'a [String],
    table: &'a ArrowTable<'a>,
}

/// Equations: path idents, declared arrows, endpoint typing, status.
pub(super) fn check_equations(
    raw_equations: &[RawEquation],
    arrows: &BTreeMap<Ident, Arrow>,
    spans: &Spans,
) -> Result<Vec<Equation>, crate::error::ParseError> {
    let table = ArrowTable { arrows, spans };
    let mut equations = Vec::with_capacity(raw_equations.len());
    for (i, raw) in raw_equations.iter().enumerate() {
        let base = format!("/schema/equations/{i}");
        equations.push(check_equation(raw, &base, &table)?);
    }
    // Canonical order: equation list order in the file is presentation
    // (design Decision 4).
    equations.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    Ok(equations)
}

/// One equation: path idents, endpoint typing, status.
fn check_equation(
    raw: &RawEquation,
    base: &str,
    table: &ArrowTable,
) -> Result<Equation, crate::error::ParseError> {
    let lhs = check_path(&EqCheck {
        base: &format!("{base}/lhs"),
        path: &raw.lhs,
        table,
    })?;
    let rhs = check_path(&EqCheck {
        base: &format!("{base}/rhs"),
        path: &raw.rhs,
        table,
    })?;
    check_same_endpoints(&lhs, &rhs, &EquationRef { raw, base, table })?;
    let status = check_status(&StatusCheck {
        status: raw.status.as_deref(),
        base,
        spans: table.spans,
        subject: "equation",
    })?;
    Ok(Equation {
        lhs,
        rhs,
        rationale: raw.rationale.clone(),
        status,
    })
}

/// The equation a check reports on: its raw declaration, pointer base,
/// and the declared arrow table.
struct EquationRef<'a> {
    raw: &'a RawEquation,
    base: &'a str,
    table: &'a ArrowTable<'a>,
}

/// The equation's typing rule (openspec change `add-identity-arrows`,
/// design Decision 3): each side's endpoint pair is `Some` for a
/// non-empty path, `None` for the empty path — the explicit identity.
/// Both `Some` and equal → ok; exactly one `Some` → its pair is the
/// equation's, and the empty side is the identity on that source object
/// — which requires the non-empty side to be an endomorphism, else
/// ill-typed at the equation's node (CORR-001); both `None` → ill-typed
/// at the equation's node (an equation with no object is never defaulted
/// to a vacuous identity).
fn check_same_endpoints(
    lhs: &Path,
    rhs: &Path,
    equation: &EquationRef<'_>,
) -> Result<(), crate::error::ParseError> {
    let lhs_end = side_endpoints(lhs, equation.table.arrows);
    let rhs_end = side_endpoints(rhs, equation.table.arrows);
    match (lhs_end, rhs_end) {
        (Some(lhs), Some(rhs)) if lhs == rhs => Ok(()),
        (Some(lhs), Some(rhs)) => Err(mismatched(lhs, rhs, equation)),
        (None, None) => Err(equation.table.spans.semantic(
            equation.base,
            ErrorCode::IllTypedEquation,
            "both sides are the identity path — the equation has no object; state the identity on one side".to_string(),
        )),
        // Exactly one non-empty side: the empty side is the identity on
        // that side's source object — which must be an endomorphism.
        (Some(_), None) => require_endomorphism(lhs, equation),
        (None, Some(_)) => require_endomorphism(rhs, equation),
    }
}

/// The one-sided-empty typing rule (CORR-001): the empty path is the
/// identity on the non-empty side's source object, so that side must be
/// an endomorphism (`src == tgt`). A path `a -> b` paired with the
/// identity is ill-typed at the equation's node — never defaulted, and
/// never left to a check-time row comparison across different objects.
fn require_endomorphism(
    path: &Path,
    equation: &EquationRef<'_>,
) -> Result<(), crate::error::ParseError> {
    let (src, tgt) = path_endpoints(path, equation.table.arrows);
    if src == tgt {
        return Ok(());
    }
    let shown = path
        .0
        .iter()
        .map(|ident| ident.0.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    Err(equation.table.spans.semantic(
        equation.base,
        ErrorCode::IllTypedEquation,
        format!(
            "the empty path is the identity — it must be stated against an endomorphism; [{shown}] is {src} -> {tgt}"
        ),
    ))
}

/// One equation side's endpoints: `None` for the empty path (the
/// identity — no endpoints of its own), otherwise the src of the first
/// arrow and the tgt of the last.
fn side_endpoints(path: &Path, arrows: &BTreeMap<Ident, Arrow>) -> Option<(String, String)> {
    if path.0.is_empty() {
        return None;
    }
    Some(path_endpoints(path, arrows))
}

/// Two equation paths' endpoints, plus the pointer base the rejection
/// reports at.
struct EndpointMismatch<'a> {
    base: &'a str,
    lhs: &'a (String, String),
    rhs: &'a (String, String),
}

/// The labeled rejection of two paths spanning different src → tgt pairs.
fn mismatched_endpoints(
    raw: &RawEquation,
    ends: &EndpointMismatch,
    spans: &Spans,
) -> crate::error::ParseError {
    spans.semantic(
        ends.base,
        ErrorCode::IllTypedEquation,
        format!(
            "equation paths [{}] ({} -> {}) and [{}] ({} -> {}) have mismatched endpoints",
            raw.lhs.join(", "),
            ends.lhs.0,
            ends.lhs.1,
            raw.rhs.join(", "),
            ends.rhs.0,
            ends.rhs.1
        ),
    )
}

/// The both-non-empty mismatch: each side's endpoint pair reported.
fn mismatched(
    lhs: (String, String),
    rhs: (String, String),
    equation: &EquationRef<'_>,
) -> crate::error::ParseError {
    let endpoints = EndpointMismatch {
        base: equation.base,
        lhs: &lhs,
        rhs: &rhs,
    };
    mismatched_endpoints(equation.raw, &endpoints, equation.table.spans)
}

/// Validate one equation path: every element an ident naming a declared
/// arrow. The empty path is accepted — the explicit identity on the
/// equation's domain object (openspec change `add-identity-arrows`); the
/// both-sides-empty rejection lives in [`check_same_endpoints`]. The
/// unknown-arrow error names the whole path and points at the offending
/// element.
fn check_path(path: &EqCheck<'_>) -> Result<Path, crate::error::ParseError> {
    for (j, name) in path.path.iter().enumerate() {
        let node = format!("{}/{j}", path.base);
        check_ident(path.table.spans, &node, name)?;
        if !path.table.arrows.contains_key(&Ident(name.clone())) {
            return Err(path.table.spans.semantic(
                &node,
                ErrorCode::UnknownArrow,
                format!(
                    "equation path [{}] references undeclared arrow `{name}`",
                    path.path.join(", ")
                ),
            ));
        }
    }
    Ok(Path(path.path.iter().map(|s| Ident(s.clone())).collect()))
}

/// Path endpoints: the src of the first arrow and the tgt of the last.
/// Every element is declared by [`check_path`], so the lookups are total.
fn path_endpoints(path: &Path, arrows: &BTreeMap<Ident, Arrow>) -> (String, String) {
    let first = &arrows[&path.0[0]];
    let last = &arrows[&path.0[path.0.len() - 1]];
    (first.src.0.clone(), last.tgt.0.clone())
}
