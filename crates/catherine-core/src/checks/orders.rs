//! The declared-order closure verdicts — extensiveness and monotonicity
//! executed over a declared predicate family (format 1.8, openspec
//! change `add-declared-object-orders`; design Decisions 2 and 3).
//!
//! Responsibilities: for each declared order, evaluate its family's
//! predicates on the typed instance's rows and emit one violation per
//! failed verdict with its witness: extensiveness (`x ≤ cl(x)` for
//! every row — the witness names the row, the lost predicate, and both
//! sides), and monotonicity (`x ≤ y ⟹ cl(x) ≤ cl(y)` — the witness
//! names the ordered pair and both images). Idempotence is deliberately
//! absent: it is an ordinary path equation (`cl;cl = cl`) the equation
//! family already executes.
//!
//! Rationale: the verdicts are one closure-verdict function per law,
//! defined here and nowhere else (task 2.3) — the corpus fixtures
//! reuse this surface, and the weaker "already-closed rows stay closed"
//! preservation reading is not a verdict: extensiveness ranges over
//! every row, closed or not (design Decision 3). A predicate's truth at
//! a row is the arrow-agreement reading the parser validated: all the
//! member's cells resolved and equal; an unresolved cell is not a
//! satisfied predicate, and an unresolved closure cell leaves the
//! verdict undecided — the dangling family already reports that cell,
//! so no order finding double-reports it.
//!
//! The order family runs in `catherine-core` beside the taxonomy (not
//! in the interned engine): its verdicts are over concrete rows and
//! predicate arrows, and the verification lane's walker set is
//! deliberately unchanged this wave.

use crate::findings::{
    ConnectionWitness, EpistemicLabel, Finding, FindingKind, OrderWitness, ViolationWitness,
};
use crate::instance::TypedInstance;
use crate::model::{Ident, Order, RowId, Schema};
use std::collections::BTreeMap;

/// Execute every declared order's extensiveness and monotonicity
/// verdicts — and every declared Galois connection's two implications —
/// over the typed instance. The one closure/connection-verdict surface
/// (tasks 2.3 and 3.2). Returned unsorted; the caller merges with the
/// engine's sorted families under the taxonomy's total order.
pub(crate) fn order_findings(schema: &Schema, typed: &TypedInstance) -> Vec<Finding> {
    let mut out = Vec::new();
    for (index, order) in schema.orders.iter().enumerate() {
        let label = catherine_engine::findings::label_for(order.status);
        let Some(walk) = Walk::compile(order, typed) else {
            continue; // vacuous: no row space, or a missing table
        };
        out.extend(extensive_findings(index, order, &walk, label));
        out.extend(monotone_findings(index, order, &walk, label));
        if let Some(connection) = &order.connection {
            out.extend(connection_findings(&ConnectionCtx {
                index,
                order,
                connection,
                schema,
                typed,
                label,
            }));
        }
    }
    out
}

/// One object's compiled fiber: the family's truth lookups over the
/// object's row space — the `≤` reading every order verdict (and every
/// connection implication, task 3.2) shares. No third copy.
struct Fiber<'a> {
    /// Per family member: `P(x)` — every member cell at `x` is resolved
    /// and all equal (the arrow-agreement reading).
    holds: Vec<Box<dyn Fn(RowId) -> bool + 'a>>,
    rows: usize,
}

impl<'a> Fiber<'a> {
    /// Compile one object's predicate family over the typed instance;
    /// `None` when the object carries no row space (the vacuous
    /// instance).
    fn compile(
        object: &Ident,
        predicates: &[Vec<Ident>],
        typed: &'a TypedInstance,
    ) -> Option<Self> {
        let tables = typed.tables();
        let rows = typed.rows().get(object)?.len();
        let holds = predicates
            .iter()
            .map(|member| holds_at(member, tables))
            .collect();
        Some(Fiber { holds, rows })
    }

    /// `x ≤ y` under the family: every predicate `x` satisfies, `y` does
    /// too — the point-free order from the predicate family (design
    /// Decision 1).
    fn ordered(&self, x: RowId, y: RowId) -> bool {
        self.holds.iter().all(|holds| !holds(x) || holds(y))
    }
}

/// One order's compiled walk: the object's fiber plus the closure's
/// resolved-image lookup. A missing table for a declared arrow means no
/// cell of it can resolve, so the predicate is false everywhere (or the
/// closure dangles everywhere) — the walk still runs, never guesses.
struct Walk<'a> {
    fiber: Fiber<'a>,
    /// The closure's table over its source rows, `None` cells dangling
    /// (the dangling family reports those; no order finding
    /// double-reports them).
    closure: &'a [Option<RowId>],
}

impl<'a> Walk<'a> {
    /// Compile one order over the typed instance; `None` when the
    /// order's object carries no row space or the closure carries no
    /// table (an object with no declared rows is the vacuous instance).
    fn compile(order: &Order, typed: &'a TypedInstance) -> Option<Self> {
        let tables = typed.tables();
        let closure = tables.get(&order.closure)?;
        Some(Walk {
            fiber: Fiber::compile(&order.object, &order.predicates, typed)?,
            closure: closure.as_slice(),
        })
    }

    /// The closure's resolved image of a row index.
    fn image(&self, row: usize) -> Option<RowId> {
        self.closure.get(row).copied().flatten()
    }
    /// The object's fiber order, by row index.
    fn ordered(&self, x: usize, y: usize) -> bool {
        self.fiber.ordered(RowId(x), RowId(y))
    }
}

/// The declared orders' extensiveness findings: one per row whose image
/// loses a predicate the row satisfied (design Decision 3 — every row,
/// closed or not).
fn extensive_findings(
    index: usize,
    order: &Order,
    walk: &Walk<'_>,
    label: EpistemicLabel,
) -> Vec<Finding> {
    let mut out = Vec::new();
    for row in 0..walk.fiber.rows {
        let Some(image) = walk.image(row) else {
            continue; // the dangling family reports the cell
        };
        for (pi, holds) in walk.fiber.holds.iter().enumerate() {
            if holds(RowId(row)) && !holds(image) {
                out.push(Finding {
                    label,
                    kind: FindingKind::Violation(ViolationWitness::Order(
                        OrderWitness::Extensive {
                            order: index,
                            closure: order.closure.clone(),
                            row: RowId(row),
                            predicate: order.predicates[pi].clone(),
                            image,
                        },
                    )),
                });
            }
        }
    }
    out
}

/// The declared orders' monotonicity findings: one per ordered pair
/// whose images are unordered.
fn monotone_findings(
    index: usize,
    order: &Order,
    walk: &Walk<'_>,
    label: EpistemicLabel,
) -> Vec<Finding> {
    let mut out = Vec::new();
    for x in 0..walk.fiber.rows {
        for y in 0..walk.fiber.rows {
            if x == y {
                continue;
            }
            let (Some(clx), Some(cly)) = (walk.image(x), walk.image(y)) else {
                continue; // the dangling family reports the cell
            };
            if walk.ordered(x, y) && !walk.ordered(clx.0, cly.0) {
                out.push(Finding {
                    label,
                    kind: FindingKind::Violation(ViolationWitness::Order(OrderWitness::Monotone {
                        order: index,
                        closure: order.closure.clone(),
                        rows: [RowId(x), RowId(y)],
                        images: [clx, cly],
                    })),
                });
            }
        }
    }
    out
}

/// The declared Galois connection's two implication verdicts: for every
/// pair of rows `(a, b)`, `f(a) ≤_B b ⟹ a ≤_A g(b)` and its converse,
/// each checked separately with its own witness — a one-sided failure
/// means a different repair than a both-sided one (design Decision 4).
/// An unresolved `f` or `g` cell leaves both implications undecided for
/// that pair: the dangling family already reports the cell, and no
/// connection finding double-reports it.
fn connection_findings(context: &ConnectionCtx<'_>) -> Vec<Finding> {
    // An unordered peer (the parser rejects one), a vacuous row space
    // on one side, or a fully dangling `f`/`g` leaves every implication
    // undecided — the reporting families already name those cells.
    ConnectionPair::compile(context)
        .map(|pair| pair.findings())
        .unwrap_or_default()
}

/// One declared Galois connection's verdict pass: the declaring order's
/// index, the connection's declared arrows, and the compiled fibers and
/// arrow tables both implications walk.
struct ConnectionCtx<'a> {
    index: usize,
    order: &'a Order,
    connection: &'a crate::model::Connection,
    schema: &'a Schema,
    typed: &'a TypedInstance,
    label: EpistemicLabel,
}

/// One connection's compiled verdict inputs: both sides' fibers and the
/// resolved `f`/`g` tables.
struct ConnectionPair<'a> {
    index: usize,
    connection: &'a crate::model::Connection,
    label: EpistemicLabel,
    fiber_a: Fiber<'a>,
    fiber_b: Fiber<'a>,
    f_table: &'a [Option<RowId>],
    g_table: &'a [Option<RowId>],
}

impl<'a> ConnectionPair<'a> {
    /// Compile the connection's verdict inputs; `None` when the peer
    /// carries no order, a side's row space is vacuous, or `f`/`g`
    /// carry no table.
    fn compile(context: &ConnectionCtx<'a>) -> Option<Self> {
        let peer_order = context
            .schema
            .orders
            .iter()
            .find(|other| other.object == context.connection.peer)?;
        let fiber_a = Fiber::compile(
            &context.order.object,
            &context.order.predicates,
            context.typed,
        )?;
        let fiber_b = Fiber::compile(&peer_order.object, &peer_order.predicates, context.typed)?;
        let tables = context.typed.tables();
        Some(ConnectionPair {
            index: context.index,
            connection: context.connection,
            label: context.label,
            fiber_a,
            fiber_b,
            f_table: tables.get(&context.connection.f)?.as_slice(),
            g_table: tables.get(&context.connection.g)?.as_slice(),
        })
    }

    /// Every implication verdict, row pair by row pair, forward first.
    fn findings(&self) -> Vec<Finding> {
        let mut out = Vec::new();
        for a in 0..self.fiber_a.rows {
            let Some(f_a) = self.f_table.get(a).copied().flatten() else {
                continue;
            };
            for b in 0..self.fiber_b.rows {
                out.extend(self.one_pair(a, b, f_a));
            }
        }
        out
    }

    /// One row pair's implication verdicts: the forward implication,
    /// then the converse, each its own finding.
    fn one_pair(&self, a: usize, b: usize, f_a: RowId) -> Vec<Finding> {
        let Some(g_b) = self.g_table.get(b).copied().flatten() else {
            return Vec::new();
        };
        let forward = self.fiber_b.ordered(f_a, RowId(b)) && !self.fiber_a.ordered(RowId(a), g_b);
        let converse = self.fiber_a.ordered(RowId(a), g_b) && !self.fiber_b.ordered(f_a, RowId(b));
        let mut out = Vec::new();
        if forward {
            out.push(self.finding(true, (a, b, f_a, g_b)));
        }
        if converse {
            out.push(self.finding(false, (a, b, f_a, g_b)));
        }
        out
    }

    /// One connection finding: the forward or converse implication's
    /// witness naming the ordered pair and both images.
    fn finding(&self, forward: bool, cell: (usize, usize, RowId, RowId)) -> Finding {
        let (a, b, f_a, g_b) = cell;
        let witness = match forward {
            true => ConnectionWitness::Forward {
                order: self.index,
                f: self.connection.f.clone(),
                g: self.connection.g.clone(),
                a: RowId(a),
                b: RowId(b),
                f_a,
                g_b,
            },
            false => ConnectionWitness::Converse {
                order: self.index,
                f: self.connection.f.clone(),
                g: self.connection.g.clone(),
                a: RowId(a),
                b: RowId(b),
                f_a,
                g_b,
            },
        };
        Finding {
            label: self.label,
            kind: FindingKind::Violation(ViolationWitness::Order(OrderWitness::Connection(
                witness,
            ))),
        }
    }
}

/// One predicate member's truth lookup over the instance's tables:
/// `P(x)` — every member cell at `x` is resolved and all equal. A
/// missing table for a declared arrow means no cell can resolve, so the
/// predicate is false everywhere.
fn holds_at<'a>(
    member: &[Ident],
    tables: &'a BTreeMap<Ident, Vec<Option<RowId>>>,
) -> Box<dyn Fn(RowId) -> bool + 'a> {
    let cells: Vec<Option<&Vec<Option<RowId>>>> =
        member.iter().map(|arrow| tables.get(arrow)).collect();
    Box::new(move |row: RowId| {
        let mut first: Option<RowId> = None;
        for cell in cells.iter().flatten() {
            let Some(value) = cell.get(row.0).copied().flatten() else {
                return false;
            };
            match first {
                None => first = Some(value),
                Some(seen) if seen == value => {}
                Some(_) => return false,
            }
        }
        first.is_some()
    })
}
