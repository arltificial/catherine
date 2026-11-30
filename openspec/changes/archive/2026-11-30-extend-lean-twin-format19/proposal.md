# Change: Extend the Lean twin to formats 1.7–1.9

## Why

The Lean assurance twin (`lean/`) landed at kernel formats through 1.6.
Since then the Rust kernel shipped three format minors the twin does not
mirror: 1.7 identity arrows (one-sided-empty equations), 1.8 declared
object orders, and 1.9 Galois connections. `just lean` still passes only
because the corpus predates the minors; a document using them diverges
silently or (for empty-`lhs` equations) is dropped as inapplicable while
the kernel executes it. The parity oracle's green must keep meaning
"same semantics" over the whole check surface, not a frozen slice of it.

## What Changes

- **1.7 — equation domain rule**: `Check.equationFindings` derives the
  domain from the first non-empty side's lead arrow (the empty side is
  the explicit identity); a both-empty equation never reaches the twin
  (parse rejects it). A new parity fixture pins the empty-`lhs`
  endomorphic case. The completeness theorem's `EquationApplies`
  guard and the soundness equation disjunct follow the new rule.
- **1.8/1.9 — orders and connections**: the twin mirrors
  `schema.orders` (object, closure, predicate family, status, optional
  `connection: {peer, f, g}`) through the mirror projection, encoding,
  and decoding, and `check` grows an order family: extensiveness
  (non-closed row naming the lost predicate), monotonicity (an ordered
  pair whose images are unordered), and both connection implications
  (`f(a) ≤_B b`, `a ≤_A g(b)`), each with the Rust witness's exact
  field set and the canonical order — absent section stays inert.
  Parity fixtures cover clean/extensive/monotone and
  forward/converse/lawful.
- **Proofs**: soundness gains the order disjunct (semantic
  extensiveness/monotonicity/connection predicates); equation
  completeness is restated over the new domain rule. Orders
  *completeness* is an explicit out-of-scope note (the keys/coproduct
  precedent). The axiom audit covers any new public theorems.
- **Oracle**: the parity harness normalizes the three new witness
  shapes from the Rust `check --json` envelope.

## Impact

- Affected specs: `lean-kernel-model` (delta — the twin's mirrored
  surface and the soundness disjunction widen to the 1.7–1.9 families).
  No Rust code changes: the kernel is already correct per
  `add-declared-object-orders`/`add-identity-arrows`.
- Affected code: `lean/Catherine/{Schema,Findings,Mirror,Check,Parity}.lean`,
  `lean/Catherine/Proofs/*`, `lean/Catherine/Axioms.lean`, new
  `fixtures/parity/` documents, `lean/README.md`.
- Beads: tracked as `catherine-cmk`.
