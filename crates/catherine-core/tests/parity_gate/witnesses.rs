//! Purpose: the vendored-parity witness parsers for the check findings
//! gate — turn one `expected.json` outcome object into a
//! `ViolationWitness`, dispatching on the outcome's serialized field
//! set (`pullback`, `implication`, `predicate`/`images`, equation). The
//! field sets are disjoint, so the dispatch needs no schema.
//!
//! Responsibilities: one parser per witness family plus the two row-id
//! helpers; all shape violations panic with the fixture name, never
//! default silently. Shared by `parity_gate.rs` so each file stays
//! within the line cap.

use catherine_core::findings::{
    ConnectionWitness, EquationWitness, KeyWitness, OrderWitness, PullbackWitness,
    ViolationWitness,
};
use catherine_core::model::{Ident, RowId};
use serde_json::Value;

use super::common::Insist;

/// The vendored outcome's violation witness: `pullback` its own family,
/// `implication` the connection, `predicate`/`images` the order
/// verdicts, `key` the declarative-key injectivity verdict, else an
/// equation — the field sets are disjoint.
pub(crate) fn violation_witness(name: &str, o: &Value) -> ViolationWitness {
    if o.get("pullback").is_some() {
        ViolationWitness::Pullback(pullback_witness(name, o))
    } else if o.get("implication").is_some() {
        ViolationWitness::Order(OrderWitness::Connection(connection_witness(name, o)))
    } else {
        key_or_equation_order(name, o)
    }
}

/// The key-or-check-order dispatch: `key` the declarative-key verdict,
/// else the order-or-equation families.
fn key_or_equation_order(name: &str, o: &Value) -> ViolationWitness {
    if o.get("key").is_some() {
        ViolationWitness::Key(key_witness(o))
    } else {
        order_or_equation(name, o)
    }
}

/// A vendored key witness: the key's canonical index and both rows.
pub(crate) fn key_witness(o: &Value) -> KeyWitness {
    let row = |v: &Value| RowId(v.as_u64().insist("key row") as usize);
    KeyWitness {
        key: o["key"].as_u64().insist("key") as usize,
        rows: [
            row(o["rows"].get(0).insist("key rows")),
            row(o["rows"].get(1).insist("key rows")),
        ],
    }
}

/// The order-or-equation dispatch: `predicate` extensive, `images` monotone.
pub fn order_or_equation(name: &str, o: &Value) -> ViolationWitness {
    if o.get("predicate").is_some() {
        ViolationWitness::Order(extensive_witness(o))
    } else if o.get("images").is_some() {
        ViolationWitness::Order(monotone_witness(name, o))
    } else {
        ViolationWitness::Equation(equation_witness(o))
    }
}

/// A vendored extensiveness witness: closure, row, predicate, sides.
pub fn extensive_witness(o: &Value) -> OrderWitness {
    let arrows = |v: &Value| Ident(v.as_str().insist("predicate arrow").to_string());
    OrderWitness::Extensive {
        order: o["order"].as_u64().insist("order") as usize,
        closure: Ident(o["closure"].as_str().insist("closure").to_string()),
        row: RowId(o["row"].as_u64().insist("row") as usize),
        predicate: o["predicate"]
            .as_array()
            .insist("predicate array")
            .iter()
            .map(arrows)
            .collect(),
        image: RowId(o["image"].as_u64().insist("image") as usize),
    }
}

/// A vendored monotonicity witness: closure, pair, both images.
pub fn monotone_witness(name: &str, o: &Value) -> OrderWitness {
    OrderWitness::Monotone {
        order: o["order"].as_u64().insist("order") as usize,
        closure: Ident(o["closure"].as_str().insist("closure").to_string()),
        rows: row_pair(name, o["rows"].as_array().insist("rows array")),
        images: row_pair(name, o["images"].as_array().insist("images array")),
    }
}

/// A vendored equation witness.
pub fn equation_witness(o: &Value) -> EquationWitness {
    let num = |key: &str| o[key].as_u64().insist(key) as usize;
    let row = |key: &str| RowId(num(key));
    EquationWitness {
        equation: num("equation"),
        row: row("row"),
        lhs: row("lhs"),
        rhs: row("rhs"),
    }
}

/// A vendored connection witness: the tag names the arm.
pub fn connection_witness(name: &str, o: &Value) -> ConnectionWitness {
    let fields = (
        o["order"].as_u64().insist("order") as usize,
        Ident(o["f"].as_str().insist("f").to_string()),
        Ident(o["g"].as_str().insist("g").to_string()),
        row_id(name, &o["a"]),
        row_id(name, &o["b"]),
        row_id(name, &o["f_a"]),
        row_id(name, &o["g_b"]),
    );
    let witness = |imp: &str| match imp {
        "forward" => {
            let (order, f, g, a, b, f_a, g_b) = fields;
            ConnectionWitness::Forward {
                order,
                f,
                g,
                a,
                b,
                f_a,
                g_b,
            }
        }
        "converse" => {
            let (order, f, g, a, b, f_a, g_b) = fields;
            ConnectionWitness::Converse {
                order,
                f,
                g,
                a,
                b,
                f_a,
                g_b,
            }
        }
        other => panic!("[{name}] unknown connection implication {other:?}"),
    };
    witness(o["implication"].as_str().insist("implication"))
}

/// One vendored witness row id: a number, else the set is broken.
pub fn row_id(name: &str, v: &Value) -> RowId {
    RowId(v.as_u64().unwrap_or_else(|| panic!("[{name}] row id")) as usize)
}

/// The two row ids of a vendored witness's array field.
pub fn row_pair(name: &str, cells: &[Value]) -> [RowId; 2] {
    [row_id(name, &cells[0]), row_id(name, &cells[1])]
}

/// A vendored pullback witness: `pair` covers, `rows` unique, else
/// commutes with `row`/`lhs`/`rhs`.
pub fn pullback_witness(name: &str, o: &Value) -> PullbackWitness {
    let pullback = o["pullback"].as_u64().insist("pullback") as usize;
    let pair = o.get("pair").map(|p| p.as_array().insist("pair array"));
    let rows = o.get("rows").map(|r| r.as_array().insist("rows array"));
    match (pair, rows) {
        (Some(pair), _) => PullbackWitness::Covers {
            pullback,
            pair: row_pair(name, pair),
        },
        (_, Some(rows)) => PullbackWitness::Unique {
            pullback,
            rows: row_pair(name, rows),
        },
        _ => PullbackWitness::Commutes {
            pullback,
            row: row_id(name, &o["row"]),
            lhs: row_id(name, &o["lhs"]),
            rhs: row_id(name, &o["rhs"]),
        },
    }
}
