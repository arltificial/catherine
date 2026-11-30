# Design: extend-lean-twin-format19

Grounded in the landed code: the twin's contract is unchanged
(`add-lean-kernel-model` design Decision 2 — Rust emits the trusted
mirror projection, Lean consumes it, parse never enters the twin); this
change widens the mirrored surface to the three minors and keeps every
gate (`lean-parity`, `--check-build`, the axiom audit) authoritative.

## Decision 1: the mirror projection owns `schema.orders`

`Mirror.projectDocument` already projects each schema section with the
Rust parser's canonical order. Orders join it the same way: read the
optional `schema.orders` array (absent → empty, so pre-1.8 documents
project unchanged), per entry `{object, closure, predicates,
status, connection?}`; canonical order is the Rust `Order::sort_key` —
`(object, closure, predicates, connection, status)` with `none <
some` on the connection — and the mirror JSON carries an `orders`
array between `pullbacks` and the instance (order-serializing after
pullbacks, matching the Rust serializer's defensive emission).
`Connection {peer, f, g}` mirrors verbatim. No validation: the parser
guarantees the shapes for accepted documents, and a presentation-
rejected document's projection only feeds the presentation-route
comparison (a missing required field stays a harness error, like keys).

## Decision 2: the order walk mirrors `orders.rs` 1:1

One `holdsAt` (a member's truth at a row: every cell resolved and
equal; missing table → false everywhere), one fiber (`≤` = every
predicate `x` satisfies, `y` satisfies), one walk per order:
extensiveness per row whose resolved image loses a satisfied predicate,
monotonicity per ordered pair whose resolved images are unordered,
connections per resolved `(a, b)` pair — forward then converse, each
its own finding. Unresolved cells leave verdicts undecided (the
dangling family owns them). Findings join `check`'s list before the
taxonomy sort; the witness shapes and the sort order mirror
`findings/order.rs` exactly (field names, the `implication` tag, and
the variant ranks: extensive < monotone < connection, forward <
converse, the order family last among violation witnesses).

## Decision 3: the equation domain follows the kernel's rule

`equationFindings` derives the domain from `equationLead` — the first
non-empty side's lead arrow (`Check.equationLead`, mirroring
`compile_equations`' `lhs.chain(rhs).find_map`): an empty side is the
explicit identity (`EvalPath.compose [] row = some row` already), so
execution is unchanged once the domain is right. Both-empty never
reaches the twin (parse rejects it), and the `none` lead guard keeps
the lookup total. The corpus's identity spellings are all empty-RHS
(already agreeing); the divergence closed is empty-LHS, pinned by a
new endomorphic fixture (`[] = ["neg","neg"]`).

## Decision 4: proof scope

- **In**: `soundness` gains a sixth disjunct — the order witness's
  semantic reading (`OrderExtensiveFailure`/`OrderMonotoneFailure`/
  `ConnectionImplicationFailure` over the same fiber predicates) —
  because adding a violation variant to the taxonomy makes the
  five-way statement false; the exclusion theorems keep holding.
  `EquationApplies` restates over `equationLead`; `equation_completeness`
  is proved against the new guard.
- **Out (explicit note, the keys/coproduct completeness precedent)**:
  orders/connection *completeness* theorems (every semantic order
  failure is reported) wait for a follow-up — the row-pair
  quantification is proof-heavy and the family is fixture-pinned
  through parity.
- The axiom audit's list grows for any new public theorem.

## Decision 5: fixtures are the red gate

Red-first, one arc per minor: add the fixtures
(`identity_arrow`, `orders_clean`, `order_extensive`,
`order_monotone`, `connection_forward`, `connection_converse`,
`connection_lawful`), run `just lean`, observe the divergence (or
the un-mirrored witness aborting the oracle), then implement to
green. A divergence is never silenced; if one attributes to the Rust
kernel, the divergence protocol (add-lean-kernel-model Decision 4)
applies unchanged.

## Risks

| Risk | Mitigation |
|------|-----------|
| The order walk double-reports dangling cells | The walk mirrors the Rust guards (`continue` on unresolved cells); parity fixtures cover the resolved cases, the discipline lemmas cover the unresolved |
| The taxonomy sort drifts on the new witness ranks | The compare functions mirror `findings/order.rs` field order; the parity oracle's normalized multisets are byte-level on the rendering |
| Proof burden balloons on the pair quantification | Completeness is explicitly out of scope (Decision 4); soundness follows the pullback membership-bridge pattern |
