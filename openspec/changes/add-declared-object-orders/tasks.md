# Tasks: add-declared-object-orders

Three tickets (split so none exceeds the one-session ceiling):

- `catherine-di7` — order encoding + extensiveness/monotonicity (sections 1-2)
- `catherine-4zc` — Galois connection; its triangle-law sub-task is
  conditional on `add-identity-arrows` (`catherine-1bs`) having landed

Meter: `just ci`, `ah check --run-tests`.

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

- [ ] 2.1 RED: a fixture with a **non-closed** row whose closure loses a
      predicated property fails extensiveness naming the row and the
      lost predicate; a closure that maps a ≤ b to an unordered pair
      fails monotonicity naming the pair; a lawful closure exits 0; and
      a closure that merely keeps an already-closed set closed but is
      not extensive is still caught (the guard against the weaker
      preservation reading).
- [ ] 2.2 GREEN: both verdicts in the checks lane; witnesses per
      Decision 3.
- [ ] 2.3 Refactor: one closure-verdict function reused by the
      corpus fixtures (`closures.ct.json` in `charly/eco-views`).

## 3. Galois connection is declarable

- [ ] 3.1 RED: declared `f ⊣ g` with one implication violated over the
      instance; each implication reports its own witness. **Conditional
      sub-task:** the triangle-law half requires `add-identity-arrows`
      to have landed; if it has not, skip 3.1b and leave the change
      merged with the Galois obligations only.
- [ ] 3.1b RED (only when `add-identity-arrows` is landed): the induced
      triangle laws are stated as equations and execute.
- [ ] 3.2 GREEN: connection declaration + two obligations.
- [ ] 3.3 Docs: `docs/USING.md` recipe "normalize without losing
      information" and a note renaming the corpus's law set from
      adjunction to Galois/lens where the order is absent.
- [ ] 3.4 Gap suite: flip the rows that cite the missing order as the
      blocker, with the new fixtures as their executable cases.
