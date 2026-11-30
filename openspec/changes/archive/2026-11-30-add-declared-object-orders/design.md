# Design: add-declared-object-orders

## Decisions

**Decision 1 — an order is a declared FAMILY of predicates, not one
subobject.** The obvious encoding (an arrow `le: O→O` per row) explodes
the instance and makes the order itself unverifiable. A single subobject
is not enough either: it names one fixed subset, while an order needs,
for *each* row, the set of rows above it. The encoding is therefore a
family of predicates `P₁…Pₙ` (the `keys`/predicate grammar, reused via
`canonical/predicate.rs`), giving

  `x ≤ y  ⟺  ∀ i. Pᵢ(x) ⟹ Pᵢ(y)`

— the standard point-free order from a predicate family. This is what
makes a per-row upset expressible without putting the order in the
instance.

**Decision 2 — three separate findings, not one "closure" finding.**
Idempotence, extensiveness, and monotonicity fail for different reasons
and get different fixes: a non-idempotent generator, a lossy truncation,
an order-destroying merge. Collapsing them would reproduce the
granularity mistake the domain-probe ledgers warn about.

**Decision 3 — extensiveness is `x ≤ cl(x)` for every row, checked
through the predicate family.** Extensiveness says the closure lands at
or above its input: for **every** row `x` (not only already-closed
ones), `∀ i. Pᵢ(x) ⟹ Pᵢ(cl(x))`. The witness is the row `x` and the
predicate `Pᵢ` it satisfied but `cl(x)` did not. Two things this
explicitly is *not*: it is not "rows already inside a subobject stay
inside" (that is preservation of a fixed subset, a different and weaker
property), and it is not an equality with a core map (the stand-in the
corpus used, which cannot express an inequality).

The fixture set therefore needs a row that is **not** closed — a row
outside the fixed-point set — or extensiveness is never actually
exercised.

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
