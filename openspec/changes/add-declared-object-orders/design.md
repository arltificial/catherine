# Design: add-declared-object-orders

## Decisions

**Decision 1 — an order is a subobject, not an adjacency.** The obvious
encoding (an arrow `le: O→O` per row) explodes the instance and makes
the order itself unverifiable. Instead an order declares, per object,
the subobject that is "above" the object's default element: a predicate
(or arrow-set agreement, the `keys` grammar) that a row satisfies when
it is a refinement. `x ≤ y` then reads: `y` satisfies the subobject
that `x` demands. This reuses `canonical/predicate.rs` and keeps rows
as data.

**Decision 2 — three separate findings, not one "closure" finding.**
Idempotence, extensiveness, and monotonicity fail for different reasons
and get different fixes: a non-idempotent generator, a lossy truncation,
an order-destroying merge. Collapsing them would reproduce the
granularity mistake the domain-probe ledgers warn about.

**Decision 3 — extensiveness is reported against the declared
subobject.** For closure `cl: O→O` and declared subobject `P` of `O`,
extensiveness means every row of `P` maps into `P`. The witness is the
row that leaves. This is the executable shadow of `x ≤ cl(x)`, and it
is the shape the corpus's `spec_core`/`impl_core` stand-in equations
were reaching for.

**Decision 4 — a Galois connection is declared, and both implications
are checked separately.** Declaring `f ⊣ g` yields two obligations
(`f(a) ≤ b ⟹ a ≤ g(b)` and its converse). Each is checked over the
instance with its own witness, because a one-sided failure means a
different repair than a both-sided one.

**Decision 5 — additive surface, no version bump required for absent
documents.** `schema.orders` is optional and additive (the
`keys`/`coproducts`/`pullbacks` precedent). Documents that do not
declare it keep byte-identical canonical bytes and hashes.

## Open questions (for design review, not for implementation)

- Should the order be per-object or per-arrow? Per-object matches the
  closure use case; per-arrow would let a single object carry several
  refinements, at the cost of a less obvious instance story.
- Does monotonicity need the order to be a *partial* order (antisymmetry
  checked) or is a preorder enough? A preorder is cheaper and matches
  Galois theory; antisymmetry would let the checker report
  indistinguishable-but-distinct rows, which is a `distinguish` job.

## Risks

- Predicate-based orders can be as expressive as a rule engine, and
  that is the failure mode to avoid: an order that encodes business
  logic would make `check` a general Datalog. Mitigation: the declared
  order is structural (subobject membership, arrow agreement), never
  arithmetic.
- Declaring an order and a closure together can make a document
  self-consistent but domain-wrong. Mitigation: the gap suite keeps a
  negative control where the order is deliberately the wrong one, and
  the checker must still report extensiveness faithfully against what
  was declared.
