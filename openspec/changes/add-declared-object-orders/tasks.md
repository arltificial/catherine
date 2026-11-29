# Tasks: add-declared-object-orders

Depends on `add-identity-arrows` for the triangle-law half; the closure
laws themselves are independent. Three cycles. Meter: `just ci`,
`ah check --run-tests`.

## 1. Declared orders parse and are inert until used

- [ ] 1.1 RED: `schema.orders` section parses (object declared, subobject
      predicate or arrow-set well-typed); a malformed entry is a labeled
      error at its node; a document without the section is byte-identical
      and hash-neutral (golden pin).
- [ ] 1.2 GREEN: parse + build; canonical writer emits the section only
      when declared.
- [ ] 1.3 Refactor: share the predicate/arrow-set validation with `keys`
      and `pullbacks` rather than a third copy.

## 2. Extensiveness and monotonicity are executable

- [ ] 2.1 RED: closure whose image of a subobject row lands outside the
      subobject fails with one finding naming the row; closure that maps
      a ≤ b to an unordered pair fails monotonicity naming the pair; a
      lawful closure exits 0.
- [ ] 2.2 GREEN: both verdicts in the checks lane; witnesses per
      Decision 3.
- [ ] 2.3 Refactor: one closure-verdict function reused by the
      corpus fixtures (`closures.ct.json` in `charly/eco-views`).

## 3. Galois connection is declarable

- [ ] 3.1 RED: declared `f ⊣ g` with one implication violated over the
      instance; each implication reports its own witness; with
      `add-identity-arrows` landed, the induced triangle laws are stated
      as equations and execute.
- [ ] 3.2 GREEN: connection declaration + two obligations.
- [ ] 3.3 Docs: `docs/USING.md` recipe "normalize without losing
      information" and a note renaming the corpus's law set from
      adjunction to Galois/lens where the order is absent.
- [ ] 3.4 Gap suite: flip the rows that cite the missing order as the
      blocker, with the new fixtures as their executable cases.
