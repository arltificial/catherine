//! Purpose: the §5 pullback violation block — the head naming the
//! declaration (index, apex, legs, cospan) and the witness line naming
//! only the verdict's offender. Split out of `render.rs` under the
//! size gate; verbatim, no behavior change.
//!
//! Responsibilities: the pullback branch of the §5 violation block over
//! the kernel's `PullbackWitness`; the object lookups are total for
//! every kernel-emitted witness, with the bare-number fallbacks kept
//! for programmatically assembled input.

use super::text::{arrow_list, row_at};
use catherine_core::findings::PullbackWitness;
use catherine_core::model::{Pullback, Schema};

/// The pullback violation block: the declaration's canonical index, its
/// apex and arrow lists, then the verdict's offender — the apex row and
/// both composed values (commutes), the uncovered fiber pair (covers),
/// or the two apex rows projecting to one pair (unique). The objects on
/// the witness line come from the declaration's apex and its cospan
/// arrows, so a kernel-emitted witness always spells `Object#n`; a
/// programmatically assembled witness whose declaration is missing falls
/// back to bare row numbers.
pub(super) fn render_pullback_violation(
    w: &PullbackWitness,
    schema: &Schema,
    label: &str,
) -> Vec<String> {
    let pullback = schema.pullbacks.get(w.pullback());
    let head = match pullback {
        Some(pullback) => format!(
            "violation: pullback-{} {}({} → {}){}",
            w.pullback(),
            pullback.apex.0,
            arrow_list(&pullback.legs),
            arrow_list(&pullback.cospan),
            label
        ),
        None => format!("violation: pullback-{}{}", w.pullback(), label),
    };
    vec![head, pullback_detail(w, pullback, schema)]
}

/// The pullback witness line: one shape per verdict, over the object
/// names the declaration supplies.
fn pullback_detail(w: &PullbackWitness, pullback: Option<&Pullback>, schema: &Schema) -> String {
    let apex = pullback.map(|pullback| pullback.apex.0.as_str());
    let (a, c_left) = cospan_ends(schema, pullback, 0);
    let (b, c_right) = cospan_ends(schema, pullback, 1);
    let c = c_left.or(c_right);
    match w {
        PullbackWitness::Commutes { row, lhs, rhs, .. } => format!(
            "  at row {}: lhs={} rhs={}",
            row_at(apex, *row),
            row_at(c, *lhs),
            row_at(c, *rhs),
        ),
        PullbackWitness::Covers { pair, .. } => format!(
            "  uncovered pair {}, {}",
            row_at(a, pair[0]),
            row_at(b, pair[1])
        ),
        PullbackWitness::Unique { rows, .. } => format!(
            "  at rows {}, {}: both project to one pair",
            row_at(apex, rows[0]),
            row_at(apex, rows[1])
        ),
    }
}

/// The `index`-th cospan arrow's source and target objects, read from the
/// declaration and the schema; absent when either lookup fails (the
/// totality fallback).
fn cospan_ends<'a>(
    schema: &'a Schema,
    pullback: Option<&Pullback>,
    index: usize,
) -> (Option<&'a str>, Option<&'a str>) {
    let arrow = pullback
        .and_then(|pullback| pullback.cospan.get(index))
        .and_then(|name| schema.arrows.get(name));
    match arrow {
        Some(arrow) => (Some(arrow.src.0.as_str()), Some(arrow.tgt.0.as_str())),
        None => (None, None),
    }
}
