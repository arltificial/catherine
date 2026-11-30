//! The shared arrow-tuple validation behind the declarative constraint
//! sections (openspec change `add-declared-object-orders`, refactor
//! 1.3): one validator for the "non-empty, duplicate-free, declared,
//! source-typed arrow list" grammar that `schema.keys` (additive 1.3)
//! and `schema.orders`' predicate members (additive 1.8) both declare.
//!
//! Responsibilities: per-arrow ident well-formedness, declaredness,
//! source typing against the declaring object, and duplicate freedom,
//! each rejected at its own node with the section's own error code and
//! its subject spelled in the message. The empty-list case stays at the
//! call site's list node with a caller-supplied remediation hint, so
//! each section's hint names its own claim.
//!
//! Rationale: one declaration grammar means one validation path — a
//! third copy in the orders pass would drift from `keys` exactly the
//! way a second canonicalization would.

use super::schema::check_ident;
use super::spans::Spans;
use crate::error::ErrorCode;
use crate::model::{Arrow, Ident};
use std::collections::BTreeMap;

/// What one arrow-set member is checked against: the declared arrows,
/// the declaring object, the span source, the section's defect code, and
/// the subject the messages name (`"key"`, `"order predicate"`, …).
pub(super) struct ArrowSetCheck<'a> {
    pub(super) declared: &'a BTreeMap<Ident, Arrow>,
    pub(super) object: &'a Ident,
    pub(super) spans: &'a Spans,
    pub(super) code: ErrorCode,
    pub(super) subject: &'a str,
}

/// The arrow list is non-empty, then each element validated at its own
/// node. `hint` is the empty-list remediation (the section's own claim).
pub(super) fn check_arrow_set(
    ctx: &ArrowSetCheck<'_>,
    base: &str,
    arrows: &[String],
    hint: &str,
) -> Result<Vec<Ident>, crate::error::ParseError> {
    if arrows.is_empty() {
        return Err(ctx.spans.semantic(
            base,
            ctx.code,
            format!("{} declares no arrows: {hint}", ctx.subject),
        ));
    }
    arrows
        .iter()
        .enumerate()
        .map(|(j, name)| check_member_arrow(ctx, &format!("{base}/{j}"), name, &arrows[..j]))
        .collect()
}

/// One member arrow at its node: an ident naming a declared arrow
/// sourced at the declaring object, not repeated within the member.
/// `prior` is the member's earlier arrows — a repeat is the member's
/// duplicate defect.
fn check_member_arrow(
    ctx: &ArrowSetCheck<'_>,
    node: &str,
    name: &str,
    prior: &[String],
) -> Result<Ident, crate::error::ParseError> {
    check_ident(ctx.spans, node, name)?;
    let arrow = Ident(name.to_string());
    let definition = declared_member(ctx, node, &arrow)?;
    check_member_source(ctx, node, &arrow, &definition.src)?;
    if prior.iter().any(|seen| seen == name) {
        return Err(ctx.spans.semantic(
            node,
            ctx.code,
            format!("duplicate arrow `{name}` in one {}", ctx.subject),
        ));
    }
    Ok(arrow)
}

/// The member's declared arrow definition, or the undeclared-arrow
/// defect at its node.
fn declared_member<'a>(
    ctx: &ArrowSetCheck<'a>,
    node: &str,
    arrow: &Ident,
) -> Result<&'a Arrow, crate::error::ParseError> {
    ctx.declared.get(arrow).ok_or_else(|| {
        ctx.spans.semantic(
            node,
            ctx.code,
            format!("{} references undeclared arrow `{}`", ctx.subject, arrow.0),
        )
    })
}

/// The member arrow's source check: declared arrows must be sourced at
/// the declaring object.
fn check_member_source(
    ctx: &ArrowSetCheck<'_>,
    node: &str,
    arrow: &Ident,
    source: &Ident,
) -> Result<(), crate::error::ParseError> {
    if source == ctx.object {
        return Ok(());
    }
    Err(ctx.spans.semantic(
        node,
        ctx.code,
        format!(
            "{} arrow `{}` is sourced at `{}`, not at the {}'s object `{}`",
            ctx.subject, arrow.0, source.0, ctx.subject, ctx.object.0
        ),
    ))
}

/// A member's arrows all share a target — the arrow-agreement rule that
/// makes the member's cells comparable at one row. `base` is the
/// member's node.
pub(super) fn check_shared_target(
    ctx: &ArrowSetCheck<'_>,
    base: &str,
    arrows: &[Ident],
) -> Result<(), crate::error::ParseError> {
    let first = &ctx.declared[&arrows[0]].tgt;
    for arrow in arrows.iter().skip(1) {
        let target = &ctx.declared[arrow].tgt;
        if target != first {
            return Err(ctx.spans.semantic(
                base,
                ctx.code,
                format!(
                    "{} arrows must share a target: `{}` targets `{}`, `{}` targets `{}`",
                    ctx.subject, arrows[0].0, first.0, arrow.0, target.0
                ),
            ));
        }
    }
    Ok(())
}
