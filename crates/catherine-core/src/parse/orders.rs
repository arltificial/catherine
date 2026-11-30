//! The declared-order parse pass (additive 1.8, openspec change
//! `add-declared-object-orders`). A sibling of the keys pass, split out
//! so both stay under the size gate.
//!
//! Responsibilities: validate `schema.orders` — the object's ident and
//! declaredness, the closure arrow's declaredness and endomorphism
//! typing at the object, a non-empty predicate family each of whose
//! members is a keys-grammar arrow set sharing a target, and the shared
//! status enum — and store the orders in canonical
//! `(object, closure, predicates, status)` order. Every defect is
//! `invalid_order` at its offending node; a malformed order is never
//! repaired or dropped (the keys' design Decision 6 discipline).
//!
//! Rationale: the order reuses the existing arrow-agreement grammar
//! (design Decision 1) — the predicate members run the shared
//! `subobject` validator beside `keys`, never a third copy.

use super::schema::{check_ident, check_status, StatusCheck};
use super::spans::Spans;
use super::subobject::{check_arrow_set, check_shared_target, ArrowSetCheck};
use crate::error::ErrorCode;
use crate::model::{Arrow, Ident, Order};
use serde::Deserialize;
use std::collections::BTreeMap;

/// One raw order declaration (format 1.8): the object, the closure
/// endomorphism whose laws are executed, the predicate family (each
/// member a bare arrow list), the optional status (absent means
/// accepted — the equation rule), and the optional Galois connection
/// (additive 1.9).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawOrder {
    pub(super) object: String,
    pub(super) closure: String,
    pub(super) predicates: Vec<Vec<String>>,
    #[serde(default)]
    pub(super) status: Option<String>,
    #[serde(default)]
    pub(super) connection: Option<RawConnection>,
}

/// One raw connection declaration (additive 1.9): the ordered peer
/// object and the two arrows `f: A→B`, `g: B→A`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawConnection {
    pub(super) peer: String,
    pub(super) f: String,
    pub(super) g: String,
}

/// What one order declaration is checked against: the declared objects
/// and arrows plus the span index.
pub(super) struct OrderCtx<'a> {
    pub(super) objects: &'a BTreeMap<Ident, ()>,
    pub(super) arrows: &'a BTreeMap<Ident, Arrow>,
    pub(super) spans: &'a Spans,
}

impl<'a> OrderCtx<'a> {
    pub(super) fn of(decl: &Decl<'a>) -> Self {
        Self {
            objects: decl.objects,
            arrows: decl.arrows,
            spans: decl.spans,
        }
    }
}

/// Declared orders (additive 1.8): validated at their nodes and stored
/// in canonical order (file order is presentation). A connection's peer
/// must carry its own order entry — checked here, where every entry is
/// in scope (task 3.2's third defect class).
pub(super) fn check_orders(
    schema: &super::schema::RawSchema,
    ctx: OrderCtx<'_>,
) -> Result<Vec<Order>, crate::error::ParseError> {
    let mut orders = Vec::new();
    for (i, raw) in schema.orders.iter().enumerate() {
        orders.push(check_order(&format!("/schema/orders/{i}"), raw, &ctx)?);
    }
    for (i, order) in orders.iter().enumerate() {
        let Some(connection) = &order.connection else {
            continue;
        };
        let base = format!("/schema/orders/{i}/connection");
        let peer_ordered = orders.iter().any(|other| other.object == connection.peer);
        if !peer_ordered {
            return Err(ctx.spans.semantic(
                &base,
                ErrorCode::InvalidOrder,
                format!(
                    "connection peer `{}` declares no order: both sides of `f ⊣ g` need a predicate family to be comparable",
                    connection.peer.0
                ),
            ));
        }
    }
    orders.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    Ok(orders)
}

/// One order at its node: object, closure endomorphism, predicate
/// family, and status.
fn check_order(
    base: &str,
    raw: &RawOrder,
    ctx: &OrderCtx<'_>,
) -> Result<Order, crate::error::ParseError> {
    let object = order_object(base, raw, ctx)?;
    let closure = order_closure(base, raw, ctx, &object)?;
    let predicates = order_predicates(base, raw, ctx, &object)?;
    let status = check_status(&StatusCheck {
        status: raw.status.as_deref(),
        base,
        spans: ctx.spans,
        subject: "order",
    })?;
    let connection = match &raw.connection {
        Some(raw) => Some(order_connection(base, raw, ctx, &object)?),
        None => None,
    };
    Ok(Order {
        object,
        closure,
        predicates,
        status,
        connection,
    })
}

/// The order's Galois connection at its own node: the peer declared (and
/// distinct enough to type the arrows), each arrow declared and typed —
/// `f: A→B`, `g: B→A` (design Decision 4). The peer's own order entry is
/// checked once every entry is in scope, in [`check_orders`].
fn order_connection(
    base: &str,
    raw: &RawConnection,
    ctx: &OrderCtx<'_>,
    object: &Ident,
) -> Result<crate::model::Connection, crate::error::ParseError> {
    let peer = connection_peer(base, raw, ctx)?;
    let f = connection_arrow(
        ctx,
        &format!("{base}/f"),
        ArrowSpec {
            side: "f",
            name: &raw.f,
            source: object,
            target: &peer,
        },
    )?;
    let g = connection_arrow(
        ctx,
        &format!("{base}/g"),
        ArrowSpec {
            side: "g",
            name: &raw.g,
            source: &peer,
            target: object,
        },
    )?;
    Ok(crate::model::Connection { peer, f, g })
}

/// The connection's peer object: ident well-formedness and
/// declaredness at the peer's node.
fn connection_peer(
    base: &str,
    raw: &RawConnection,
    ctx: &OrderCtx<'_>,
) -> Result<Ident, crate::error::ParseError> {
    check_ident(ctx.spans, &format!("{base}/peer"), &raw.peer)?;
    let peer = Ident(raw.peer.clone());
    if !ctx.objects.contains_key(&peer) {
        return Err(ctx.spans.semantic(
            &format!("{base}/peer"),
            ErrorCode::InvalidOrder,
            format!("connection names undeclared object `{}`", raw.peer),
        ));
    }
    Ok(peer)
}

/// One connection arrow's declared ends and its node-local spelling:
/// the side (`f` or `g`) the messages name, the arrow's declared name,
/// and the typed ends it must run between.
struct ArrowSpec<'a> {
    side: &'a str,
    name: &'a str,
    source: &'a Ident,
    target: &'a Ident,
}

/// One connection arrow at its own node: declared, and typed
/// `source → target`.
fn connection_arrow(
    ctx: &OrderCtx<'_>,
    node: &str,
    spec: ArrowSpec<'_>,
) -> Result<Ident, crate::error::ParseError> {
    check_ident(ctx.spans, node, spec.name)?;
    let arrow = Ident(spec.name.to_string());
    match ctx.arrows.get(&arrow) {
        None => Err(ctx.spans.semantic(
            node,
            ErrorCode::InvalidOrder,
            format!("connection references undeclared arrow `{}`", spec.name),
        )),
        Some(definition) if definition.src == *spec.source && definition.tgt == *spec.target => {
            Ok(arrow)
        }
        Some(definition) => Err(ends_mismatch(ctx, node, &spec, definition)),
    }
}

/// The typed-ends refusal: the arrow runs between the wrong objects,
/// naming both its declared ends and the required ones.
fn ends_mismatch(
    ctx: &OrderCtx<'_>,
    node: &str,
    spec: &ArrowSpec<'_>,
    definition: &crate::model::Arrow,
) -> crate::error::ParseError {
    ctx.spans.semantic(
        node,
        ErrorCode::InvalidOrder,
        format!(
            "connection arrow `{side}` must run `{}` -> `{}`: `{name}` runs `{} → {}`",
            spec.source.0,
            spec.target.0,
            definition.src.0,
            definition.tgt.0,
            side = spec.side,
            name = spec.name,
        ),
    )
}

/// The order's object at its own node: ident well-formedness and
/// declaredness.
fn order_object(
    base: &str,
    raw: &RawOrder,
    ctx: &OrderCtx<'_>,
) -> Result<Ident, crate::error::ParseError> {
    check_ident(ctx.spans, &format!("{base}/object"), &raw.object)?;
    let object = Ident(raw.object.clone());
    if !ctx.objects.contains_key(&object) {
        return Err(ctx.spans.semantic(
            &format!("{base}/object"),
            ErrorCode::InvalidOrder,
            format!("order names undeclared object `{}`", raw.object),
        ));
    }
    Ok(object)
}

/// The order's closure arrow at its own node: declared, and an
/// endomorphism on the order's object — extensiveness and monotonicity
/// compare rows to their images, so a closure over another object has
/// no declared reading.
fn order_closure(
    base: &str,
    raw: &RawOrder,
    ctx: &OrderCtx<'_>,
    object: &Ident,
) -> Result<Ident, crate::error::ParseError> {
    check_ident(ctx.spans, &format!("{base}/closure"), &raw.closure)?;
    let closure = Ident(raw.closure.clone());
    let Some(definition) = ctx.arrows.get(&closure) else {
        return Err(ctx.spans.semantic(
            &format!("{base}/closure"),
            ErrorCode::InvalidOrder,
            format!(
                "order references undeclared closure arrow `{}`",
                raw.closure
            ),
        ));
    };
    if definition.src != *object || definition.tgt != *object {
        return Err(ctx.spans.semantic(
            &format!("{base}/closure"),
            ErrorCode::InvalidOrder,
            format!(
                "order closure `{}` is not an endomorphism on `{}`: it runs `{} → {}`",
                raw.closure, object.0, definition.src.0, definition.tgt.0
            ),
        ));
    }
    Ok(closure)
}

/// The order's predicate family at the family's node: non-empty, then
/// each member validated through the shared arrow-set check (the keys
/// grammar) plus the shared-target rule that makes the member's cells
/// comparable at one row.
fn order_predicates(
    base: &str,
    raw: &RawOrder,
    ctx: &OrderCtx<'_>,
    object: &Ident,
) -> Result<Vec<Vec<Ident>>, crate::error::ParseError> {
    if raw.predicates.is_empty() {
        return Err(ctx.spans.semantic(
            &format!("{base}/predicates"),
            ErrorCode::InvalidOrder,
            "order declares no predicates: an order needs at least one subobject".to_string(),
        ));
    }
    let member = ArrowSetCheck {
        declared: ctx.arrows,
        object,
        spans: ctx.spans,
        code: ErrorCode::InvalidOrder,
        subject: "order predicate",
    };
    raw.predicates
        .iter()
        .enumerate()
        .map(|(j, member_arrows)| {
            let member_base = format!("{base}/predicates/{j}");
            predicate_member(&member, &member_base, member_arrows)
        })
        .collect()
}

/// One predicate member at its own node: the keys grammar's arrow set,
/// plus the shared-target rule that makes the member's cells comparable
/// at one row.
fn predicate_member(
    member: &ArrowSetCheck<'_>,
    base: &str,
    arrows: &[String],
) -> Result<Vec<Ident>, crate::error::ParseError> {
    let validated = check_arrow_set(member, base, arrows, "a subobject needs at least one arrow")?;
    check_shared_target(member, base, &validated)?;
    Ok(validated)
}
use super::Decl;
