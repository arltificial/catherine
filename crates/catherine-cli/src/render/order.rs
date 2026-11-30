//! Purpose: the order/connection violation block (design Decision 3 and
//! openspec change `add-declared-object-orders` plus its Galois-connection
//! extension) — the order declaration's head line and the verdict's
//! offender.
//!
//! Responsibilities: render the §5 order block —
//! `violation: order-<index> <object> closure <arrow>` (or the
//! bare-index fallback) then the witness line for the failed law:
//! extensiveness names the row whose image lost a predicated property,
//! monotonicity names the ordered pair and both images, and the
//! connection implication names the row pair and both composed values
//! with the peer object resolved from the declaration's connection.
//!
//! Rationale: the three witness shapes share one head, so the block is
//! split head-per-declaration / detail-per-verdict — the same shape the
//! pullback block uses. The declaration and row objects come from the
//! same schema the kernel checked, so the lookups are total for every
//! kernel-emitted witness; the bare-number fallbacks exist for totality
//! under programmatically assembled input.

use super::text::{arrows_string, row_at};
use catherine_core::findings::{ConnectionWitness, OrderWitness};
use catherine_core::model::{Order, Schema};

/// The order violation block: the declaration's canonical index and its
/// closure endomorphism, then the verdict's offender.
pub(super) fn render_order_violation(
    w: &OrderWitness,
    schema: &Schema,
    label: &str,
) -> Vec<String> {
    let index = w.order();
    let order = schema.orders.get(index);
    let object = order.map(|order| order.object.0.as_str());
    vec![
        order_head(index, order, label),
        order_detail(w, index, object, schema),
    ]
}

/// The head line: the declaration's canonical index, its object, and the
/// closure endomorphism; the bare-index fallback when the declaration is
/// missing.
fn order_head(index: usize, order: Option<&Order>, label: &str) -> String {
    match order {
        Some(order) => format!(
            "violation: order-{} {} closure {}{}",
            index, order.object.0, order.closure.0, label
        ),
        None => format!("violation: order-{index}{label}"),
    }
}

/// The witness line, one shape per verdict, over the object names the
/// declaration supplies.
fn order_detail(w: &OrderWitness, index: usize, object: Option<&str>, schema: &Schema) -> String {
    match w {
        OrderWitness::Extensive {
            row,
            predicate,
            image,
            ..
        } => format!(
            "  at row {}: predicate {} lost on the image {}",
            row_at(object, *row),
            arrows_string(predicate),
            row_at(object, *image)
        ),
        OrderWitness::Monotone { rows, images, .. } => format!(
            "  at rows {}, {}: images {}, {} are unordered",
            row_at(object, rows[0]),
            row_at(object, rows[1]),
            row_at(object, images[0]),
            row_at(object, images[1])
        ),
        OrderWitness::Connection(witness) => connection_detail(witness, index, object, schema),
    }
}

/// The connection implication's witness line: the direction's side, the
/// row pair, and both composed values across the connection's two
/// objects (the owner and its declared peer).
fn connection_detail(
    witness: &ConnectionWitness,
    index: usize,
    object: Option<&str>,
    schema: &Schema,
) -> String {
    let peer = schema
        .orders
        .get(index)
        .and_then(|order| order.connection.as_ref())
        .map(|connection| connection.peer.0.as_str());
    let side = match witness {
        ConnectionWitness::Forward { .. } => "forward",
        ConnectionWitness::Converse { .. } => "converse",
    };
    let (a, b, f_a, g_b) = match witness {
        ConnectionWitness::Forward { a, b, f_a, g_b, .. }
        | ConnectionWitness::Converse { a, b, f_a, g_b, .. } => (a, b, f_a, g_b),
    };
    format!(
        "  {} implication at rows {} and {} fails the equivalence: f(a) = {}, g(b) = {}",
        side,
        row_at(object, *a),
        row_at(peer, *b),
        row_at(peer, *f_a),
        row_at(object, *g_b)
    )
}
