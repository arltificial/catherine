# Change: Declared orders on objects — the extensiveness half of every closure law

> Beads: `catherine-di7`
>
> Grounding: `add-identity-arrows` (the sibling change) makes
> `realize∘abstract = id_Spec` statable. That closes the *identity*
> half of an adjunction. It does not close the *order* half: an
> adjunction between preorders is a Galois connection `f(x) ≤ y ⟺ x ≤
> g(y)`, and every closure operator it induces has three laws —
> idempotent, **extensive**, monotone. Of those, catherine can state
> exactly one today (idempotence, as the equation `cl;cl = cl`).

## Why

The eco-views corpus declares closure operators as data
(`closures.ct.json`: a spec-side closure, an impl-side closure, one
naive generator) and checks their idempotence. Idempotence alone is a
weak guarantee: a closure that *shrinks* its input, or one that merges
unrelated rows, is idempotent and passes.

The two missing laws are the ones that carry meaning:

- **Extensive**: `x ≤ cl(x)` — closing never loses information. This is
  the law that says a normalizer is a *completion*, not a truncation.
  It is also the exact "the round trip lost something" claim the corpus
  tries to make with a core-preservation equation, which is a
  stand-in: an equality with a core map cannot express an inequality
  over an ordering that does not exist.
- **Monotone**: `x ≤ y ⟹ cl(x) ≤ cl(y)` — refinement is preserved.
  Without it, "spec A refines spec B" is not preserved by
  normalization, so two specs can be compared only before closing.

And without a declared order, the word *adjunction* cannot be earned:
the survey of prior art (`catitas/eco-formal-modeling-survey/`) found
that the corpus's round-trip laws are **lens / Galois-insertion laws**
and that calling them adjunctions is premature until unit and counit
have somewhere to live. An order is that somewhere.

## What Changes

- **A row order can be declared per object.** An additive
  `schema.orders` section names an object and the subobject (predicate
  or arrow set) whose members are "at or above" a row, giving a
  preorder on the object's rows without adding a new declaration
  dialect: orders reuse the existing predicate machinery.
- **Three closure laws become executable** over a declared order:
  idempotence (already expressible), extensiveness, and monotonicity.
  Each reports a witness row — for extensiveness, the row whose image
  falls outside the declared subobject; for monotonicity, the pair
  whose order is not preserved.
- **Galois-connection laws become expressible** for a declared pair:
  a document may declare `f: A→B`, `g: B→A` as a connection and state
  `f(a) ≤ b ⟺ a ≤ g(b)` as two implications, each with its own
  witness. With `add-identity-arrows` landed, the induced adjunction's
  triangle laws then follow as equations.
- **Absent declaration is silent and hash-neutral.** A document with no
  `schema.orders` keeps its exact bytes, its hash, and its findings.

## Out of scope

- Enriched orders (a declared order *value* rather than truth) — that
  is a later change; this one adds a preorder, not a metric.
- Automatic inference of orders from data: the order must be declared,
  for the same reason schemas are.
- Changing `distinguish` or `search`: they keep their own comparison
  notion.
